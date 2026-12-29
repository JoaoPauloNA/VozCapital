use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};
#[test]
fn frozen_sample() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sample.wav");
    let cmd = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vozcapital"));
        command
            .env("VOZ_DATA", temp.path())
            .env(
                "VOZ_MODEL",
                std::env::var_os("VOZ_MODEL")
                    .unwrap_or("../VozCapital.app/Contents/Resources/model".into()),
            )
            .arg("mcp");
        command
    };
    assert!(!cmd()
        .arg("--allow-transcribe")
        .output()
        .unwrap()
        .status
        .success());
    assert!(!cmd()
        .arg("--allow-transcribe")
        .arg(&path)
        .output()
        .unwrap()
        .status
        .success());
    std::fs::copy("../Exemplo.wav", &path).unwrap();
    for enabled in [false, true] {
        let mut c = cmd();
        if enabled {
            c.arg("--allow-transcribe").arg(&path);
        }
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut writer = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut call = |id, method: &str, params: Value| -> Value {
            writeln!(
                writer,
                "{}",
                json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
            )
            .unwrap();
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert!(!line.contains("sample.wav"));
            serde_json::from_str(&line).unwrap()
        };
        let init = call(
            1,
            "initialize",
            json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"qa","version":"1"}}),
        );
        assert!(init["result"].is_object());
        drop(call);
        writeln!(
            writer,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        if enabled {
            std::fs::write(&path, b"substituido").unwrap();
        }
        for (id, method, params) in [
            (2, "tools/list", json!({})),
            (
                3,
                "tools/call",
                json!({"name":"transcribe","arguments":{"path":"other.wav"}}),
            ),
            (
                4,
                "tools/call",
                json!({"name":"transcribe","arguments":{"language":"pt"}}),
            ),
        ] {
            writeln!(
                writer,
                "{}",
                json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
            )
            .unwrap();
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert!(!line.contains("sample.wav") && !line.contains("other.wav"));
            let r: Value = serde_json::from_str(&line).unwrap();
            if id == 2 {
                assert_eq!(
                    r["result"]["tools"].as_array().unwrap().len(),
                    enabled as usize
                );
            } else if id == 3 || !enabled {
                assert_eq!(r["error"]["code"], -32602)
            } else {
                let t = r["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap()
                    .to_lowercase();
                println!("{t}");
                assert!(t.contains("hoje") && t.contains("cidade"));
            }
        }
        drop(writer);
        assert!(child.wait().unwrap().success());
        assert!(!temp.path().join("dados.json").exists());
    }
}

#[test]
fn rejeita_entradas_nao_autorizadas() {
    let isolated = tempfile::tempdir().unwrap();
    let path = isolated.path().join("privado.wav");
    let run = |extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_vozcapital"))
            .env("VOZ_DATA", isolated.path())
            .args(["mcp", "--allow-transcribe"])
            .arg(&path)
            .args(extra)
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("privado.wav"));
    };
    std::fs::write(&path, b"sem cabecalho").unwrap();
    run(&[]);
    std::fs::File::create(&path)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    run(&[]);
    std::fs::copy("../Exemplo.wav", &path).unwrap();
    run(&["--allow-transcribe", "outro.wav"]);
    #[cfg(unix)]
    {
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(std::fs::canonicalize("../Exemplo.wav").unwrap(), &path)
            .unwrap();
        run(&[]);
    }
}
