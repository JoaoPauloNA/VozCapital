use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn cmd(path: &std::path::Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vozcapital"));
    c.env("VOZ_DATA", path);
    c
}
#[test]
fn isolated() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path();
    let mut data = vozcapital::Data::default();
    data.add("Amostra sintética".into(), vec![0.1; 16000])
        .unwrap();
    data.entries[0].turns = "Fonte A".into();
    data.save(path).unwrap();
    assert!(!cmd(path).arg("history").output().unwrap().status.success());
    for args in [
        vec!["stats"],
        vec!["vocab", "add", "Lisboa"],
        vec!["vocab"],
        vec!["search", "amostra"],
        vec!["meetings", "read"],
        vec!["snippets", "set", "PT", "Portugal"],
        vec!["export"],
    ] {
        let out = cmd(path)
            .args(args)
            .arg("--allow-private")
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
    }
    let stored = vozcapital::Data::load(path).unwrap();
    assert!(stored.words.contains("Lisboa") && stored.replace.contains("Portugal"));
    let mut child = cmd(path)
        .args(["mcp", "--allow-history"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut writer = child.stdin.take().unwrap();
    writeln!(writer, "invalid").unwrap();
    for (i,(method,params)) in [
 ("tools/list",json!({})),
 ("initialize",json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}})),
 ("notifications/initialized",json!({})),
 ("ping",json!({})),
 ("tools/list",json!({})),
 ("tools/call",json!({"name":"search","arguments":{"query":"amostra"}})),
 ("tools/call",json!({"name":"vocab"})),
 ("tools/call",json!({"name":"history","arguments":{"path":"/"}})),
 ("unknown",json!({}))
 ].into_iter().enumerate(){
 let mut request=json!({"jsonrpc":"2.0","method":method,"params":params});
 if i!=2{request["id"]=json!(i);}
 writeln!(writer,"{request}").unwrap();
 }
    drop(writer);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let lines = String::from_utf8(out.stdout).unwrap();
    let values: Vec<Value> = lines
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(values.len(), 9);
    assert_eq!(values[0]["error"]["code"], -32700);
    assert!(values[1]["error"].is_object());
    assert_eq!(values[2]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(values[3]["result"], json!({}));
    assert!(!values[4].to_string().contains("vocab"));
    assert!(values[5].to_string().contains("Amostra"));
    assert!(!lines.contains("samples") && !lines.contains("Lisboa"));
    for i in 6..9 {
        assert!(values[i]["error"].is_object())
    }
}

#[test]
fn no_grants_no_access() {
    let tmp = tempfile::tempdir().unwrap();
    let mut child = cmd(tmp.path())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut writer = child.stdin.take().unwrap();
    for req in [
        json!({"jsonrpc":"2.0","method":"initialize","id":"a","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","method":"tools/list","id":"b"}),
        json!({"jsonrpc":"2.0","method":"tools/call","id":"c","params":{"name":"stats"}}),
    ] {
        writeln!(writer, "{req}").unwrap()
    }
    drop(writer);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let lines = String::from_utf8(output.stdout).unwrap();
    let replies: Vec<Value> = lines
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[1]["result"]["tools"], json!([]));
    assert_eq!(replies[2]["error"]["code"], -32602);
    assert!(!tmp.path().join("dados.json").exists());
}

#[test]
fn exclusive_writer() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let mut db = vozcapital::Data::default();
    db.words = "Existente".into();
    db.save(dir).unwrap();
    let lock = std::fs::File::create(dir.join(".writer.lock")).unwrap();
    lock.try_lock().unwrap();
    for args in [
        ["vocab", "add", "Conflito"],
        ["snippets", "remove", "Teste"],
    ] {
        assert!(!cmd(dir)
            .args(args)
            .arg("--allow-private")
            .output()
            .unwrap()
            .status
            .success());
    }
    assert_eq!(vozcapital::Data::load(dir).unwrap().words, "Existente");
    assert!(cmd(dir)
        .args(["show", "--allow-window"])
        .output()
        .unwrap()
        .status
        .success());
    assert!(dir.join(".show").exists());
    drop(lock);
    assert!(cmd(dir)
        .args(["vocab", "add", "Novo", "--allow-private"])
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(
        vozcapital::Data::load(dir).unwrap().words,
        "Existente\nNovo"
    );
}
#[test]
fn modes_and_meetings() {
    let tmp = tempfile::tempdir().unwrap();
    let mut db = vozcapital::Data::default();
    db.mode = "Nota".into();
    db.add("Conversa de teste".into(), vec![]).unwrap();
    db.entries[0].source = "Reunião".into();
    db.entries[0].summary = "Decisão ABC".into();
    db.entries[0].turns = "Fala reservada".into();
    db.mode = "Mensagem".into();
    db.add("Exemplo individual".into(), vec![]).unwrap();
    db.save(tmp.path()).unwrap();
    let query = |args: &[&str]| {
        let out = cmd(tmp.path())
            .args(args)
            .arg("--allow-private")
            .output()
            .unwrap();
        assert!(out.status.success());
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let modes = query(&["modes"]);
    assert_eq!(modes["Nota"], 1);
    assert_eq!(modes["Mensagem"], 1);
    let meetings = query(&["meetings", "search", "ABC"]);
    assert_eq!(meetings.as_array().unwrap().len(), 1);
    let read = query(&["meetings", "read"]);
    assert_eq!(read["summary"], "Decisão ABC");
    assert!(read.get("turns").is_none());
    assert_eq!(
        query(&["meetings", "read", "--transcript"])["turns"],
        "Fala reservada"
    );
}
