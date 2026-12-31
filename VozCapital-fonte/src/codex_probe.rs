//! Explicit diagnostic mode. Never attach to a non-Codex process and never
//! inspect a draft. The only permitted input is the bundled synthetic example.
use crate::{mac, model, permission};
const ID: &str = "com.openai.codex";

fn target() -> Result<i32, &'static str> {
    let pid = mac::front();
    if pid <= 0 || pid == std::process::id() as i32 || mac::bundle(pid) != ID {
        return Err("focus=wrong_target");
    }
    Ok(pid)
}
fn empty_editor() -> Result<mac::Session, String> {
    let pid = target()?;
    println!("stage=target_confirmed");
    let session = mac::Session::empty_only(pid)?;
    session.test_empty()?;
    if target()? != pid {
        return Err("focus=changed".into());
    }
    Ok(session)
}
fn probe(write: bool) -> Result<(), String> {
    let state = permission::status(ID)?;
    println!(
        "codex_permission={}",
        if state { "allowed" } else { "denied" }
    );
    if !state {
        return Err("stage=permission".into());
    }
    let mut field = empty_editor()?;
    println!("focus=confirmed empty=true editor={}", field.status());
    if !write {
        return Ok(());
    }
    let wav = std::env::current_exe()
        .map_err(|_| "stage=fixture")?
        .parent()
        .ok_or("stage=fixture")?
        .join("../Resources/Exemplo.wav");
    let pcm = voz_engine::read_audio(&wav).map_err(|_| "stage=fixture")?;
    if pcm.len() != 70932 {
        return Err("stage=fixture_length".into());
    }
    let mut last = String::new();
    for end in [24000, 48000, pcm.len()] {
        if !field.tick() {
            return Err("stage=lost_focus".into());
        }
        let text = voz_engine::transcribe(&model(), &pcm[..end], "pt", "")
            .map_err(|_| "stage=recognition")?;
        let text = text.trim();
        let expected = match end {
            24000 => "Hoje eu vou caminhar pela",
            48000 => "Hoje eu vou caminhar pela cidade e tomar um café.",
            _ => "Hoje eu vou caminhar pela cidade e tomar um café com meus amigos.",
        };
        if text != expected {
            return Err("stage=unexpected_synthetic_result".into());
        }
        if end == pcm.len() {
            println!("stage=final_requested");
            field.patch(text)?;
            field.wait_for_probe()?;
            println!("final=confirmed");
        } else {
            println!("stage=preview_requested");
            field.preview(text)?;
            field.wait_for_probe()?;
            if last != text {
                println!("partial=confirmed");
            }
            last = text.into();
        }
        std::thread::sleep(std::time::Duration::from_millis(350));
    }
    field.clear_probe()?;
    println!("cleanup=confirmed");
    Ok(())
}
pub fn dispatch() -> bool {
    let Some(command) = std::env::args_os().nth(1) else {
        return false;
    };
    if command == "--codex-status" {
        let state = match permission::status(ID) {
            Ok(true) => "allowed",
            Ok(false) => "denied",
            Err(_) => "unavailable",
        };
        println!("codex_permission={state}");
        return true;
    }
    if command != "--codex-field" && command != "--codex-live-test" {
        return false;
    }
    if std::env::args_os().len() != 2 {
        std::process::exit(2)
    }
    if let Err(error) = probe(command == "--codex-live-test") {
        eprintln!("stopped: {error}");
        std::process::exit(2);
    }
    true
}
