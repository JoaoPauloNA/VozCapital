#[path="../src/native_text.rs"]
mod native_text;
use native_text::*;

#[test]
fn explicit_codex_only() {
    for invalid in 0..7 {
        let mut guard=Gate{enabled:true,codex:true,permission:true,focused:true,unchanged:true,modifiers:0,selection:0};
        match invalid {
            0=>guard.enabled=false,1=>guard.codex=false,2=>guard.permission=false,
            3=>guard.focused=false,4=>guard.unchanged=false,5=>guard.modifiers=1<<20,
            _=>guard.selection=1
        }
        assert!(!guard.allows());
    }
    for mask in [16,17,18,19,20,21,22,23] {
        assert!(!Gate{enabled:true,codex:true,permission:true,focused:true,unchanged:true,modifiers:1<<mask,selection:0}.allows());
    }
}

#[test]
fn only_printable_blocks_without_retry() {
    for invalid in ["a\nb","a\rb","\t","\u{001b}","\u{007f}","\u{f700}","\u{2029}","\u{2028}","\u{202e}","\u{0000}",""] {
        assert!(Chunks::new(invalid).is_err());
    }
    let text="Olá, revisão! 😊 Um café amanhã às três da tarde.";
    let mut chunks=Chunks::new(text).unwrap();
    let mut accepted=String::new();
    while chunks.more() {
        let block=chunks.consume().unwrap();
        assert!(block.encode_utf16().count()<=16);
        accepted.push_str(&block);
    }
    assert_eq!(text,accepted);
    assert!(chunks.consume().is_none());
}
