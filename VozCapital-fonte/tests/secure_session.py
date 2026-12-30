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
s=s[:s.index('        fn replace(&mut self, at:')] + ' fn replace(&mut self,_:usize,_:&str,text:&str)->Result<(),String>{self.field.put("AXSelectedText",text.to_owned())} } '+s[s.index('    pub struct Session {'):]
s=s.replace('value.cast()', 'value').replace('let _: () = msg_send![value, release];','')
(q/'mock.rs').write_text('''#![allow(non_snake_case,unused_unsafe,dead_code)]
mod live{include!("'''+str(Path('src/live.rs').resolve())+'''");}
use live::{Dictation,Field};
mod ax {
use super::*;
#[derive(PartialEq,Eq,Copy,Clone)]struct Range{start:isize,len:isize}
struct Owned(i32);
type TreeLease=();
fn focused_field(app:&Owned,_:i32)->Result<(Owned,Option<TreeLease>),String>{Ok((app.get("AXFocusedUIElement")?,None))}
const INCOMPAT:&str="no";
static mut TRUST:bool=false;static mut FIELD:i32=5;static mut WIN:i32=4;static mut SECURE:bool=false;static mut DIRECT:bool=false;static mut TEXT:String=String::new();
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
fn selection(&self)->Result<Range,String>{Ok(Range{start:self.count()? as isize,len:0})}
fn count(&self)->Result<usize,String>{unsafe{Ok(TEXT.encode_utf16().count())}}
fn read(&self,r:Range)->Result<String,String>{unsafe{READS+=1;Ok(String::from_utf16(&TEXT.encode_utf16().collect::<Vec<_>>()[r.start as usize..(r.start+r.len) as usize]).unwrap())}}
fn writable(&self,k:&str)->bool{unsafe{DIRECT||k=="AXValue"}}
fn put(&self,_:&str,t:String)->Result<(),String>{unsafe{WRITES+=1;TEXT=t;} Ok(())}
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
println!("permission empty secure edit focus window cancel OK");
let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("abc").is_err(),"secure rename");assert!(status.contains("suspensa"));
SECURE=false;DIRECT=true;let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("direct").is_err());assert!(TEXT.is_empty());
}
}
fn main(){unsafe{ax::run()}}
''')

subprocess.run(["rustc","--edition=2021","-Awarnings",q/"mock.rs","-o",q/"mock"],check=True)
subprocess.run([q/"mock"],check=True)
