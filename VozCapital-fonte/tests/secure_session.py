from pathlib import Path
import os
import tempfile,subprocess
tmp=tempfile.TemporaryDirectory(); q=Path(tmp.name);m=Path('src/mac.rs').read_text()
# Exercise the actual button's constructor, including a selected draft.
main=Path('src/main.rs').read_text()
button=main.split('self.field_test = false;')[-1].split('.and_then(')[0].split('match mac::')[-1].strip()
assert button == 'Session::empty_only_with_mode(mac::front(), self.db.compatible)'
button=button.replace('mac::front()', '10').replace('self.db.compatible','COMPAT')
s=m[m.index('        fn editable(&self)'):m.index('pub use dictation::Session;')]
s=s[:s.index('        fn replace(&mut self, at:')] + ''' fn replace(&mut self,at:usize,old:&str,text:&str)->Result<(),String>{unsafe{
let mut units=TEXT.encode_utf16().collect::<Vec<_>>();
units.splice(at..at+old.encode_utf16().count(),text.encode_utf16());
self.field.put("AXSelectedText",String::from_utf16(&units).unwrap())
}} } '''+s[s.index('    impl Destination {', s.index('        fn replace(&mut self, at:')):]
s=s.replace('own(CGEventCreateKeyboardEvent','own_native(CGEventCreateKeyboardEvent')
s=s.replace('value.cast()' , 'value').replace('let _: () = msg_send![value, release];','')
(q/'mock.rs').write_text('''#![allow(non_snake_case,unused_unsafe,dead_code)]
mod native_text{include!("'''+str(Path('src/native_text.rs').resolve())+'''");}
mod live{include!("'''+str(Path('src/live.rs').resolve())+'''");}
use live::{Dictation,Field};
mod ax {
use super::*;
#[derive(PartialEq,Eq,Copy,Clone)]struct Range{start:isize,len:isize}
struct Owned(i32);
static mut OVERRIDE:Option<Range>=None;static mut DROP_EVENT:bool=false;static mut AUTH:bool=false;static mut MODS:u64=0;static mut SENT:usize=0;static mut BLOCK:String=String::new();
fn posting_allowed()->bool{unsafe{AUTH}}
fn CGEventSourceFlagsState(_:i32)->u64{unsafe{MODS}}
fn CGEventCreateKeyboardEvent(_:i32,_:u16,down:bool)->i32{if down{22}else{23}}
fn CGEventSetFlags(_:i32,_:u64){}
fn CGEventKeyboardSetUnicodeString(_:i32,n:usize,t:*const u16){unsafe{BLOCK=String::from_utf16(std::slice::from_raw_parts(t,n)).unwrap()}}
fn CGEventPostToPid(pid:i32,event:i32){assert_eq!(pid,10);unsafe{if event==22{SENT+=1;if !DROP_EVENT{TEXT.push_str(&BLOCK)}}}}
fn null_mut()->i32{0}
fn own_native(a:i32)->Result<Owned,String>{Ok(Owned(a))}
type TreeLease=();
fn focused_field(app:&Owned,_:i32)->Result<(Owned,Option<TreeLease>),String>{Ok((app.get("AXFocusedUIElement")?,None))}
const INCOMPAT:&str="no";
static mut TRUST:bool=false;static mut FIELD:i32=5;static mut WIN:i32=4;static mut SECURE:bool=false;static mut DIRECT:bool=false;static mut TEXT:String=String::new();
static mut METHOD:&str="";static mut LAG:i32=0;static mut NO_COUNT:bool=false;static mut NO_RANGE:bool=false;static mut SWAP:bool=false;
static mut OTHER:bool=false;static mut COMPAT:bool=false;static mut TARGET:bool=false;static mut READS:usize=0;static mut WRITES:usize=0;
fn target_access(_:i32)->Result<(),String>{unsafe{if TRUST && TARGET{Ok(())}else{Err("Acessibilidade".into())}}}
fn bundle(_:i32)->String{unsafe{if OTHER{"org.synthetic.other"}else{"com.openai.codex"}.into()}}
fn trusted()->bool{unsafe{TRUST}}fn front()->i32{10}
fn CFEqual(a:i32,b:i32)->u8{(a==b) as u8}
fn CFGetTypeID(_:i32)->i32{1}fn AXUIElementGetTypeID()->i32{1}
fn AXUIElementCreateApplication(_:i32)->i32{1}
fn AXUIElementSetMessagingTimeout(_:i32,_:f32){}
fn own(a:i32)->Result<Owned,String>{Ok(Owned(a))}
fn name(t:&str)->String{t.into()}
impl Owned{
fn belongs_to(&self,pid:i32)->bool{pid==10}
fn subrole(&self)->Result<String,String>{self.get("AXSubrole")?.as_text()}
fn get(&self,k:&str)->Result<Self,String>{unsafe{Ok(Self(match k{"AXRole"=>2,"AXSubrole"=>3,"AXFocusedWindow"=>WIN,_=>FIELD}))}}
fn as_text(&self)->Result<String,String>{unsafe{Ok(if self.0==2{"AXTextArea"}else if SECURE{"AXSecureTextField"}else{"plain"}.into())}}
fn selection(&self)->Result<Range,String>{unsafe{if let Some(r)=OVERRIDE{return Ok(r)}}Ok(Range{start:self.count()? as isize,len:0})}
fn count(&self)->Result<usize,String>{unsafe{
if NO_COUNT{return Err("indisponível".into())}
if LAG>0&&!TEXT.is_empty(){LAG-=1;return Ok(0)}
Ok(TEXT.encode_utf16().count())}}
fn read(&self,r:Range)->Result<String,String>{unsafe{if r.len>0&&NO_RANGE{return Err("sem intervalo".into())}READS+=1;Ok(String::from_utf16(&TEXT.encode_utf16().collect::<Vec<_>>()[r.start as usize..(r.start+r.len) as usize]).unwrap())}}
fn supports_range(&self)->bool{unsafe{!NO_RANGE}}
fn writable(&self,k:&str)->bool{unsafe{DIRECT||k=="AXValue"}}
fn put(&self,key:&str,t:String)->Result<(),String>{unsafe{METHOD=if key=="AXValue"{"value"}else{"selected"}; WRITES+=1;TEXT=t;if SWAP{FIELD+=1;}} Ok(())}
'''+s.rstrip()[:-1]+'''
pub unsafe fn run(){
assert!(Session::open(10,true).err().unwrap().contains("Acessibilidade"));
TRUST=true;assert!(Session::open(10,true).is_err(),"other app authorized");TARGET=true;
let mut session=Session::open(10,true).unwrap();TARGET=false;assert!(session.patch("abc").is_err());assert!(TEXT.is_empty());TARGET=true;SECURE=true;assert!(Session::open(10,true).is_err());SECURE=false;
OTHER=true;
assert!(Session::open(10,false).is_err());
READS=0; WRITES=0;
let probe=||('''+button+''').and_then(|mut x|{x.test_empty()?;x.preview("Teste")});
assert!(probe().is_err(),"BUG-QA65-01: respeitar opção desligada");
assert_eq!((READS,WRITES),(0,0));
COMPAT=true;
assert!(probe().is_ok());
assert_eq!(WRITES,1);
assert_eq!(TEXT,"Teste");
TEXT.clear(); COMPAT=false; OTHER=false;
assert!(probe().is_ok());
assert_eq!(TEXT,"Teste");
TEXT.clear();
assert!(Session::open(10,false).is_ok(),"Codex vazio por padrão");TEXT="not empty".into();assert!(Session::open(10,true).is_err());
DIRECT=true;
READS=0; WRITES=0;
assert!(('''+button+''').and_then(|mut x|{x.test_empty()?;x.preview("Teste")}).is_err());
assert_eq!((READS,WRITES),(0,0),"BUG-QA62-01");
READS=0;
assert!(Session::empty_only(10).is_err());
assert_eq!(READS,0,"Não ler rascunho no autoteste");
assert!(Session::open(10,true).unwrap().test_empty().is_err());DIRECT=false;
TEXT=String::new(); let mut d=Session::open(10,true).unwrap();d.test_empty().unwrap();d.preview("Teste").unwrap();d.patch("Teste local.").unwrap();assert!(d.cancel().is_err());assert!(TEXT=="Teste local.");
TEXT=String::new();let mut d=Session::open(10,true).unwrap();d.preview("abc").unwrap();TEXT="xyz".into();assert!(d.patch("abcd").is_err());assert!(TEXT=="xyz");
TEXT=String::new();let mut d=Session::open(10,true).unwrap();FIELD+=1;assert!(!d.tick());FIELD-=1;assert!(d.patch("abc").is_err());let status=d.status();
let mut d=Session::open(10,true).unwrap();WIN+=1;assert!(d.patch("abc").is_err());WIN-=1;
let mut d=Session::open(10,true).unwrap();TRUST=false;assert!(d.patch("abc").is_err());TRUST=true;
TEXT=String::new();
let mut c=Session::empty_only(10).unwrap();
// QA70: punctuation before speech must not confirm an empty insertion.
let baseline=WRITES;
c.preview("...").unwrap();
assert_eq!(WRITES,baseline,"QA70: nenhuma escrita vazia");
assert!(c.status().contains("aguardando prévia"));
assert!(TEXT.is_empty());
c.preview("amanha").unwrap();
let inserted=WRITES;
assert!(c.status().contains("Prévia confirmada"));
c.preview(" ?! ... ").unwrap();
assert_eq!(TEXT,"amanha","QA70: preservar prévia válida");
assert_eq!(WRITES,inserted);
assert!(c.status().contains("Prévia confirmada"));
c.patch("amanhã").unwrap();
assert_eq!(TEXT,"amanhã");
c.clear_probe().unwrap();
assert!(TEXT.is_empty());
let mut c=Session::empty_only(10).unwrap();
c.preview("A").unwrap();
TEXT="B".into();
assert!(c.clear_probe().is_err());
assert_eq!(TEXT,"B");
TEXT=String::new();
// BUG-CODEX-03: stable editor, delayed publication of UTF-16 position.
for direct in [true,false]{
 OTHER=direct;DIRECT=direct;TEXT.clear();WRITES=0;
 let mut dest=Session::open(10,true).unwrap();
 LAG=2;
 dest.preview("parcial").expect("BUSY-AX: confirmação assíncrona");
 assert_eq!(WRITES,1);
 assert!(dest.pending());
 assert!(dest.tick());
 assert!(!dest.pending());
 dest.patch("texto revisado").unwrap();
 assert_eq!(TEXT,"texto revisado");
 assert_eq!(METHOD,if direct{"selected"}else{"value"});
 assert_eq!(WRITES,2);
 TEXT.clear();WRITES=0;
 let mut other=Session::open(10,true).unwrap();
 SWAP=true;
 assert!(other.preview("minha").is_err());
 SWAP=false;FIELD-=1;
 assert!(other.patch("minha revisão").is_err());
 assert_eq!(WRITES,1);
 TEXT.clear();WRITES=0;
 let mut r=Session::open(10,true).unwrap();
 LAG=2;
 r.preview("parte").unwrap();
 assert!(r.pending());
 WIN+=1;assert!(!r.tick());WIN-=1;
 assert!(r.patch("fim").is_err());
 assert_eq!(WRITES,1);
 TEXT.clear();WRITES=0;
 let mut delayed=Session::open(10,true).unwrap();
 LAG=2;
 delayed.preview("texto").unwrap();
 TEXT="outra".into();
 assert!(delayed.tick());
 assert!(delayed.pending());
 std::thread::sleep(std::time::Duration::from_millis(380));
 assert!(!delayed.tick());
 assert!(delayed.patch("final").is_err());
 assert_eq!(TEXT,"outra");
 assert_eq!(WRITES,1);
 TEXT.clear();
 NO_COUNT=true;
 assert!(Session::empty_only(10).err().unwrap().contains("tamanho"));
 NO_COUNT=false;
 NO_RANGE=true;
 assert!(Session::empty_only(10).is_err());
 NO_RANGE=false;
 OTHER=false;DIRECT=true;
 let mut empty=Session::empty_only(10).unwrap();
 empty.preview("Teste").unwrap();
 assert_eq!(METHOD,"value","BUG-CODEX-03: zero comprovado com AXValue gravável");
 let prior=WRITES;
 empty.preview("Outra previsão").unwrap();
 assert_eq!(TEXT,"Outra previsão");
 empty.preview("Agora revisada").unwrap();
 assert_eq!(TEXT,"Agora revisada");
 empty.patch("Fim.").unwrap();
 assert_eq!(METHOD,"value");
 assert_eq!(TEXT,"Fim.");
 assert_eq!(WRITES,prior+3);
 TEXT.clear();
 OTHER=true;
 let mut plain=Session::open(10,false).unwrap();
 plain.preview("Teste").unwrap();
 assert_eq!(METHOD,"selected");
 OTHER=false;
 TEXT="\n".into();READS=0;
 assert!(Session::empty_only(10).err().unwrap().contains("1 unidade"));
 assert_eq!(READS,0);
 let mut normal=Session::open(10,false).unwrap();
 normal.preview("trecho").unwrap();
 assert_eq!(METHOD,"selected");
 assert_eq!(TEXT,"\ntrecho");
 TEXT.clear();
 assert!(Session::open_dictation(10,true,true).is_err());
 AUTH=true;
 TEXT="x".into();
 SENT=0;
 let mut native=Session::open_dictation(10,false,true).unwrap();
 assert!(native.native());
 assert!(native.preview("rascunho").is_err());
 assert_eq!(SENT,0);
 native.patch("Texto final em mais de um bloco").unwrap();
 assert_eq!(SENT,0);
 assert!(native.tick());
 assert_eq!(SENT,1);
 assert!(native.pending());
 assert!(native.tick());
 assert_eq!(SENT,2);
 assert_eq!(TEXT,"xTexto final em mais de um bloco");
 assert!(!native.pending());
 assert!(native.patch("segunda tentativa").is_err());
 assert_eq!(SENT,2);
 for issue in 0..6 {
    TEXT="m".into();
    let mut dest=Session::open_dictation(10,false,true).unwrap();
    dest.patch("mais longo que um bloco isolado").unwrap();
    assert!(dest.tick());assert!(dest.pending());
    let sent=SENT;
    match issue {0=>MODS=1<<20,1=>WIN+=1,2=>FIELD+=1,3=>AUTH=false,4=>TEXT.push('z'),_=>OTHER=true}
    assert!(!dest.tick());
    assert!(!dest.pending());
    MODS=0;WIN=4;FIELD=5;AUTH=true;OTHER=false;
    assert!(!dest.tick());
    assert_eq!(SENT,sent);
 }
 TEXT="a".into();
 OVERRIDE=Some(Range{start:0,len:1});
 assert!(Session::open_dictation(10,true,true).is_err());
 READS=0;
 let message=Session::empty_only(10).err().unwrap();
 assert!(message.contains("1 unidade") && message.contains("seleção=1"));
 assert_eq!(READS,0);
 OVERRIDE=None;
 let mut unconfirmed=Session::open_dictation(10,false,true).unwrap();
 DROP_EVENT=true;
 let attempts=SENT;
 unconfirmed.patch("teste sem confirmação").unwrap();
 assert!(unconfirmed.tick() && unconfirmed.pending());
 std::thread::sleep(std::time::Duration::from_millis(380));
 assert!(!unconfirmed.tick());
 assert!(!unconfirmed.tick());
 assert!(unconfirmed.failure().contains("Unicode PID"));
 assert_eq!(SENT,attempts+1);
 assert_eq!(TEXT,"a");
 DROP_EVENT=false;
 let mut abort=Session::open_dictation(10,true,true).unwrap();
 abort.patch("teste de cancelamento ativo").unwrap();
 let old=SENT;
 abort.cancel().unwrap();
 assert_eq!(SENT,old);
 assert_eq!(TEXT,"a");
 let mut changed=Session::open_dictation(10,true,true).unwrap();
 OVERRIDE=Some(Range{start:0,len:1});
 assert!(!changed.tick());
 OVERRIDE=None;
 assert!(changed.patch("fim").is_err());
 assert_eq!(SENT,old);
 AUTH=false;
 TEXT.clear();
}

DIRECT=false;
println!("permission empty secure edit focus window cancel OK");
let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("abc").is_err(),"secure rename");assert!(status.contains("suspensa"));
SECURE=false;DIRECT=true;let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("direct").is_err());assert!(TEXT.is_empty());
}
}
fn main(){unsafe{ax::run()}}
''')

subprocess.run(["rustc","--edition=2021","-Awarnings",q/"mock.rs","-o",q/"mock"],check=True)
subprocess.run([q/"mock"],check=True)
