use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
/// Keep this file open while the UI owns the in-memory database.
/// A process crash releases the operating system lock.
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use vozcapital::Data;
pub fn lock_data() -> Result<std::fs::File, String> {
    #[cfg(unix)]
    #[cfg(unix)]
    use std::os::unix::fs::DirBuilderExt;
    let dir = super::folder();
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder
        .recursive(true)
        .create(&dir)
        .map_err(|e| e.to_string())?;
    let mut opts = std::fs::OpenOptions::new();
    #[cfg(unix)]
    opts.mode(0o600);
    let file = opts
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(".writer.lock"))
        .map_err(|e| e.to_string())?;
    file.try_lock().map_err(|_| {
        "Encerrar o VozCapital pelo menu antes de editar os dados em outro processo.".to_string()
    })?;
    Ok(file)
}
pub fn take_show_request(ctx: &eframe::egui::Context) -> bool {
    use std::sync::{OnceLock,atomic::{AtomicBool,Ordering}};
    static REQUEST:OnceLock<AtomicBool>=OnceLock::new();
    REQUEST.get_or_init(||{
        let handle=ctx.clone();
        let marker=super::folder().join(".show");
        std::thread::spawn(move || loop{
            std::thread::sleep(std::time::Duration::from_millis(300));
            if marker.is_file() && std::fs::remove_file(&marker).is_ok(){
                if let Some(request)=REQUEST.get(){
                    request.store(true,Ordering::Release);
                    handle.request_repaint();
                }
            }
        });
        AtomicBool::new(false)
    }).swap(false,Ordering::AcqRel)
}
pub fn dispatch() -> Option<eframe::Result> {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let first = args.first()?;
    if (first.contains('/') && std::path::Path::new(first).is_file())
        || matches!(
            first.as_str(),
            "--check" | "--transcribe" | "--fixture" | "--import"
        )
        || first.starts_with("-psn_")
    {
        return None;
    }
    if let Err(message) = run(args) {
        eprintln!("{message}");
        std::process::exit(2)
    }
    Some(Ok(()))
}
const HISTORY: &[&str] = &[
    "history",
    "search",
    "read",
    "meetings",
    "search_meetings",
    "read_meeting",
];
const STATS: &[&str] = &["stats", "modes"];
const WORDS: &[&str] = &["vocab", "snippets"];
const USAGE:&str="VozCapital history|search|read|meetings|stats|modes|export|vocab|snippets --allow-private\nVozCapital mcp [--allow-history] [--allow-stats] [--allow-vocab] [--allow-transcribe ARQUIVO]\nWAV PCM local até 60 s e 16 MiB, congelado ao iniciar. tools/call transcribe aceita somente language: pt (padrão) ou auto.\nVozCapital show --allow-window\nVozCapital transcribe ARQUIVO [IDIOMA] | doctor | --help";
fn run(mut args: Vec<String>) -> Result<(), String> {
    let mut command = args.remove(0);
    match command.as_str() {
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        "doctor" => {
            println!(
                "{}",
                json!({"version":env!("CARGO_PKG_VERSION"),"whisper":super::model().join("model.safetensors").is_file(),"qwen":super::studio::llm().join("model.gguf").is_file()})
            );
            return Ok(());
        }
        "transcribe" if (1..=2).contains(&args.len()) => {
            let samples = voz_engine::read_audio(args[0].as_ref())?;
            println!(
                "{}",
                voz_engine::transcribe(
                    &super::model(),
                    &samples,
                    args.get(1).map(String::as_str).unwrap_or("pt"),
                    ""
                )?
            );
            return Ok(());
        }
        "show" if args == ["--allow-window"] => {
            let dir = super::folder();
            let mut opts = std::fs::OpenOptions::new();
            #[cfg(unix)]
            opts.mode(0o600);
            let file = opts
                .read(true)
                .open(dir.join(".writer.lock"))
                .map_err(|_| "Abra o aplicativo primeiro.")?;
            match file.try_lock() {
                Err(std::fs::TryLockError::WouldBlock) => {
                    match std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(dir.join(".show"))
                    {
                        Ok(_) => (),
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                        Err(e) => return Err(e.to_string()),
                    }
                    return Ok(());
                }
                _ => return Err("Abra o aplicativo primeiro.".into()),
            }
        }
        "mcp" => {
            let mut tools = Vec::new();
            let mut sample = None;
            let mut flags = args.into_iter();
            while let Some(arg) = flags.next() {
                if arg == "--allow-transcribe" {
                    let path = flags
                        .next()
                        .filter(|v| {
                            !v.starts_with("--")
                                && !v.is_empty()
                                && !v.starts_with(r"\\")
                                && !v.starts_with("//")
                        })
                        .ok_or(USAGE)?;
                    if sample.is_some() {
                        return Err(USAGE.into());
                    }
                    sample = Some(voz_engine::freeze_wav(path.as_ref())?);
                    tools.push("transcribe");
                    continue;
                }
                let group = match arg.as_str() {
                    "--allow-history" => HISTORY,
                    "--allow-stats" => STATS,
                    "--allow-vocab" => WORDS,
                    _ => return Err(USAGE.into()),
                };
                for name in group {
                    if !tools.contains(name) {
                        tools.push(*name)
                    }
                }
            }
            return server(&tools, sample.as_deref());
        }
        _ => (),
    }
    if !args.iter().any(|s| s == "--allow-private") {
        return Err("A leitura local requer --allow-private.".into());
    }
    args.retain(|s| s != "--allow-private");
    let dir = super::folder();
    let editing = matches!(command.as_str(), "vocab" | "snippets") && !args.is_empty();
    let _guard = editing.then(lock_data).transpose()?;
    let mut db = Data::load(&dir)?;
    if editing {
        let terms = if command == "vocab" {
            &mut db.words
        } else {
            &mut db.replace
        };
        let mut lines: Vec<_> = terms.lines().map(str::to_owned).collect();
        let valid =
            |v: &str| !v.trim().is_empty() && !v.contains(['\n', '\r']) && !v.contains("=>");
        match args.as_slice() {
            [op, key] if op == "add" && command == "vocab" && valid(key) => {
                if !lines.iter().any(|v| v.trim() == key.trim()) {
                    lines.push(key.trim().into())
                }
            }
            [op, key, value]
                if op == "set" && command == "snippets" && valid(key) && valid(value) =>
            {
                lines.retain(|s| {
                    s.split_once("=>")
                        .is_none_or(|(k, _)| k.trim() != key.trim())
                });
                lines.push(format!("{} => {}", key.trim(), value.trim()))
            }
            [op, key] if op == "remove" && valid(key) => lines
                .retain(|s| s.split_once("=>").map_or(s.as_str(), |v| v.0).trim() != key.trim()),
            _ => {
                return Err(
                    "Use vocab add/remove TERMO ou snippets set CHAVE VALOR/remove CHAVE".into(),
                )
            }
        }
        *terms = lines.join("\n");
        db.save(&dir)?;
    } else {
        if command == "meetings"
            && args
                .first()
                .is_some_and(|s| matches!(s.as_str(), "search" | "read"))
        {
            command = if args.remove(0) == "read" {
                "read_meeting"
            } else {
                "search_meetings"
            }
            .into();
        }
        let mut options = json!({});
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--mode" | "--since" | "--before" | "--format" | "-f" => {
                    let key = if arg == "-f" { "format" } else { &arg[2..] };
                    options[key] = json!(iter.next().ok_or("Falta valor")?);
                }
                "--limit" => {
                    options["limit"] = json!(iter
                        .next()
                        .ok_or("Falta limite")?
                        .parse::<usize>()
                        .map_err(|_| "Limite inválido")?)
                }
                "--raw" | "--transcript" => options[&arg[2..]] = json!(true),
                _ if command.starts_with("search") && options["query"].is_null() => {
                    options["query"] = json!(arg)
                }
                _ if command.starts_with("read") && options["id"].is_null() => {
                    options["id"] = json!(arg)
                }
                _ => return Err(USAGE.into()),
            }
        }
        if command == "export" {
            let format = options
                .as_object_mut()
                .unwrap()
                .remove("format")
                .unwrap_or(json!("jsonl"));
            validate("history", &options)?;
            let rows = select(&db, "history", &options, true)?;
            for row in rows.iter().rev() {
                match format.as_str() {
                    Some("jsonl") => println!("{row}"),
                    Some("markdown") => println!(
                        "## {} · {}\n\n{}\n",
                        row["time"].as_str().unwrap_or_default(),
                        row["mode"].as_str().unwrap_or_default(),
                        row["text"].as_str().unwrap_or_default()
                    ),
                    _ => return Err("Use markdown ou jsonl".into()),
                }
            }
            return Ok(());
        }
        validate(&command, &options)?;
        println!("{}", query(&db, &command, &options)?);
        return Ok(());
    }
    println!("{}", query(&db, &command, &json!({}))?);
    Ok(())
}
fn schema(name: &str) -> Value {
    if name == "transcribe" {
        return json!({"type":"object","properties":{"language":{"type":"string","enum":["pt","auto"],"default":"pt"}},"additionalProperties":false});
    }
    let mut fields = json!({});
    let mut required = vec![];
    if HISTORY.contains(&name) {
        if name.starts_with("read") {
            fields["id"] = json!({"type":"string"});
            fields["raw"] = json!({"type":"boolean"});
            if name == "read_meeting" {
                fields["transcript"] = json!({"type":"boolean"})
            }
        } else {
            fields["limit"] = json!({"type":"integer","minimum":1,"maximum":100});
            if name.starts_with("search") {
                fields["query"] = json!({"type":"string","minLength":1});
                required.push("query");
            }
        }
        for field in ["mode", "since", "before"] {
            fields[field] = json!({"type":"string"});
        }
    }
    json!({"type":"object","properties":fields,"additionalProperties":false,"required":required})
}
fn validate(name: &str, opts: &Value) -> Result<(), String> {
    if ![HISTORY, STATS, WORDS]
        .iter()
        .any(|list| list.contains(&name))
    {
        return Err(USAGE.into());
    }
    let shape = schema(name);
    for (key, v) in opts.as_object().ok_or("Argumentos inválidos")? {
        let valid = match shape["properties"][key]["type"].as_str() {
            Some("integer") => v.as_u64().is_some_and(|n| (1..=100).contains(&n)),
            Some("boolean") => v.is_boolean(),
            Some("string") => v
                .as_str()
                .is_some_and(|s| !s.trim().is_empty() && s.len() <= 4096),
            _ => false,
        };
        if !valid {
            return Err("Argumento inválido".into());
        }
    }
    if name.starts_with("search") && opts["query"].is_null() {
        return Err("Informe a busca".into());
    }
    Ok(())
}
fn select(db: &Data, name: &str, o: &Value, all: bool) -> Result<Vec<Value>, String> {
    let date = |k: &str| {
        o[k].as_str()
            .map(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d"))
            .transpose()
            .map_err(|_| "Data inválida")
    };
    let (since, before) = (date("since")?, date("before")?);
    let limit = if all {
        usize::MAX
    } else if name.starts_with("read") {
        1
    } else {
        o["limit"].as_u64().unwrap_or(20) as usize
    };
    let mut rows = Vec::new();
    for e in db.find(o["query"].as_str().unwrap_or_default()) {
        if name.contains("meeting") && e.turns.is_empty() && e.source != "Reunião" {
            continue;
        }
        if o["id"].as_str().is_some_and(|id| id != e.id.to_string())
            || o["mode"].as_str().is_some_and(|mode| mode != e.mode)
        {
            continue;
        }
        if since.is_some() || before.is_some() {
            let Some(day) = e
                .time
                .split_whitespace()
                .next()
                .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%d/%m/%Y").ok())
            else {
                continue;
            };
            if since.is_some_and(|d| day < d) || before.is_some_and(|d| day >= d) {
                continue;
            }
        }
        let mut row = json!({"id":e.id.to_string(),"time":e.time,"mode":e.mode,"language":e.lang,"seconds":e.seconds,"text":e.text});
        if o["raw"] == true {
            row["raw"] = json!(e.raw)
        }
        if name == "read_meeting" {
            row["notes"] = json!(e.notes);
            row["summary"] = json!(e.summary);
            if o["transcript"] == true {
                row["turns"] = json!(e.turns)
            }
        }
        rows.push(row);
        if rows.len() >= limit {
            break;
        }
    }
    Ok(rows)
}
fn query(db: &Data, name: &str, o: &Value) -> Result<Value, String> {
    Ok(match name {
        "stats" => {
            json!({"count":db.entries.len(),"words":db.entries.iter().map(|e|e.text.split_whitespace().count()).sum::<usize>(),"seconds":db.entries.iter().map(|e|e.seconds as f64).sum::<f64>()})
        }
        "modes" => {
            let mut counts = std::collections::BTreeMap::new();
            for e in &db.entries {
                *counts.entry(&e.mode).or_insert(0usize) += 1
            }
            json!(counts)
        }
        "vocab" => json!(db.words.lines().collect::<Vec<_>>()),
        "snippets" => json!(db.replace.lines().collect::<Vec<_>>()),
        _ => {
            let rows = select(db, name, o, false)?;
            if name.starts_with("read") {
                rows.into_iter().next().ok_or("Registro ausente")?
            } else {
                json!(rows)
            }
        }
    })
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn server(tools: &[&str], sample: Option<&[f32]>) -> Result<(), String> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut state = 0;
    loop {
        let mut bytes = Vec::new();
        let n = std::io::Read::take(&mut input, 1_048_577)
            .read_until(b'\n', &mut bytes)
            .map_err(|_| "Erro de entrada")?;
        if n == 0 {
            return Ok(());
        }
        if n > 1_048_576 {
            return Err("Mensagem excessiva".into());
        }
        let reply = match serde_json::from_slice::<Value>(&bytes) {
            Err(_) => failure(&Value::Null, -32700, "Parse error"),
            Ok(r) => {
                let id = &r["id"];
                let notification = r.get("id").is_none();
                if r["jsonrpc"] != "2.0"
                    || !r["method"].is_string()
                    || !(id.is_string() || id.is_null() || id.is_number())
                {
                    failure(&Value::Null, -32600, "Invalid Request")
                } else if notification {
                    if r["method"] == "notifications/initialized" && state == 1 {
                        state = 2
                    }
                    continue;
                } else {
                    let ok = |value: Value| json!({"jsonrpc":"2.0","id":id,"result":value});
                    let invalid = || failure(id, -32602, "Invalid params");
                    let params = &r["params"];
                    match r["method"].as_str().unwrap_or_default() {
                        "initialize" if state == 0 => {
                            if let Some(requested) = params["protocolVersion"].as_str() {
                                let version = match requested {
                                    "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25" => {
                                        requested
                                    }
                                    _ => "2025-11-25",
                                };
                                state = 1;
                                ok(
                                    json!({"protocolVersion":version,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"vozcapital","version":env!("CARGO_PKG_VERSION")}}),
                                )
                            } else {
                                invalid()
                            }
                        }
                        "ping" => ok(json!({})),
                        _ if state != 2 => failure(id, -32002, "Not initialized"),
                        "tools/list" => ok(
                            json!({"tools":tools.iter().map(|name|json!({"name":name,"description":if *name=="transcribe" {"Transcreve somente a amostra congelada pelo operador.".to_string()}else{format!("Consulta local somente leitura: {name}")},"inputSchema":schema(name),"annotations":{"readOnlyHint":true,"openWorldHint":false}})).collect::<Vec<_>>()}),
                        ),
                        "tools/call" => {
                            let name = params["name"].as_str().unwrap_or_default();
                            let empty = json!({});
                            let options = params.get("arguments").unwrap_or(&empty);
                            if let ("transcribe", Some(audio)) = (name, sample) {
                                let language = options
                                    .get("language")
                                    .and_then(Value::as_str)
                                    .unwrap_or("pt");
                                if !options.as_object().is_some_and(|fields| {
                                    fields.iter().all(|(k, v)| {
                                        k == "language" && matches!(v.as_str(), Some("pt" | "auto"))
                                    })
                                }) || !params.as_object().is_some_and(|p| {
                                    p.keys().all(|k| {
                                        matches!(k.as_str(), "name" | "arguments" | "_meta")
                                    })
                                }) {
                                    invalid()
                                } else {
                                    match voz_engine::transcribe(
                                        &super::model(),
                                        audio,
                                        language,
                                        "",
                                    ) {
                                        Ok(text) => ok(
                                            json!({"content":[{"type":"text","text":text}],"isError":false}),
                                        ),
                                        Err(_) => ok(
                                            json!({"content":[{"type":"text","text":"Transcrição local indisponível."}],"isError":true}),
                                        ),
                                    }
                                }
                            } else if !tools.contains(&name) || validate(name, options).is_err() {
                                invalid()
                            } else {
                                match Data::load(&super::folder())
                                    .and_then(|db| query(&db, name, options))
                                {
                                    Ok(value) => ok(
                                        json!({"content":[{"type":"text","text":value.to_string()}],"isError":false}),
                                    ),
                                    Err(_) => ok(
                                        json!({"content":[{"type":"text","text":"Consulta indisponível"}],"isError":true}),
                                    ),
                                }
                            }
                        }
                        _ => failure(id, -32601, "Method not found"),
                    }
                }
            }
        };
        writeln!(output, "{reply}")
            .and_then(|_| output.flush())
            .map_err(|_| "Erro de saída")?;
    }
}
