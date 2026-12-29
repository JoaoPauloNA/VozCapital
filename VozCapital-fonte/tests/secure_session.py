from pathlib import Path
import os
import tempfile,subprocess
tmp=tempfile.TemporaryDirectory(); q=Path(tmp.name);m=Path('src/mac.rs').read_text()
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
const INCOMPAT:&str="no";
static mut TRUST:bool=false;static mut FIELD:i32=5;static mut WIN:i32=4;static mut SECURE:bool=false;static mut DIRECT:bool=false;static mut TEXT:String=String::new();
static mut TARGET:bool=false;
fn target_access(_:i32)->Result<(),String>{unsafe{if TRUST && TARGET{Ok(())}else{Err("Acessibilidade".into())}}}
fn trusted()->bool{unsafe{TRUST}}fn front()->i32{10}
fn CFEqual(a:i32,b:i32)->u8{(a==b) as u8}
fn CFGetTypeID(_:i32)->i32{1}fn AXUIElementGetTypeID()->i32{1}
fn AXUIElementCreateApplication(_:i32)->i32{1}
fn AXUIElementSetMessagingTimeout(_:i32,_:f32){}
fn own(a:i32)->Result<Owned,String>{Ok(Owned(a))}
fn name(t:&str)->String{t.into()}
impl Owned{
fn subrole(&self)->Result<String,String>{self.get("AXSubrole")?.as_text()}
fn get(&self,k:&str)->Result<Self,String>{unsafe{Ok(Self(match k{"AXRole"=>2,"AXSubrole"=>3,"AXFocusedWindow"=>WIN,_=>FIELD}))}}
fn as_text(&self)->Result<String,String>{unsafe{Ok(if self.0==2{"AXTextArea"}else if SECURE{"AXSecureTextField"}else{"plain"}.into())}}
fn selection(&self)->Result<Range,String>{Ok(Range{start:self.count()? as isize,len:0})}
fn count(&self)->Result<usize,String>{unsafe{Ok(TEXT.len())}}
fn read(&self,r:Range)->Result<String,String>{unsafe{Ok(TEXT[r.start as usize..(r.start+r.len) as usize].into())}}
fn writable(&self,k:&str)->bool{unsafe{DIRECT||k=="AXValue"}}
fn put(&self,_:&str,t:String)->Result<(),String>{unsafe{TEXT=t;} Ok(())}
'''+s.rstrip()[:-1]+'''
pub unsafe fn run(){
assert!(Session::open(10,true).err().unwrap().contains("Acessibilidade"));
TRUST=true;assert!(Session::open(10,true).is_err(),"other app authorized");TARGET=true;
let mut session=Session::open(10,true).unwrap();TARGET=false;assert!(session.patch("abc").is_err());assert!(TEXT.is_empty());TARGET=true;SECURE=true;assert!(Session::open(10,true).is_err());SECURE=false;
assert!(Session::open(10,false).is_err());TEXT="not empty".into();assert!(Session::open(10,true).is_err());
DIRECT=true;assert!(Session::open(10,true).unwrap().test_empty().is_err());DIRECT=false;
TEXT=String::new(); let mut d=Session::open(10,true).unwrap();d.test_empty().unwrap();d.preview("Teste").unwrap();d.patch("Teste local.").unwrap();assert!(d.cancel().is_err());assert!(TEXT=="Teste local.");
TEXT=String::new();let mut d=Session::open(10,true).unwrap();d.preview("abc").unwrap();TEXT="xyz".into();assert!(d.patch("abcd").is_err());assert!(TEXT=="xyz");
TEXT=String::new();let mut d=Session::open(10,true).unwrap();FIELD+=1;assert!(!d.tick());FIELD-=1;assert!(d.patch("abc").is_err());let status=d.status();
let mut d=Session::open(10,true).unwrap();WIN+=1;assert!(d.patch("abc").is_err());WIN-=1;
let mut d=Session::open(10,true).unwrap();TRUST=false;assert!(d.patch("abc").is_err());TRUST=true;
println!("permission empty secure edit focus window cancel OK");
let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("abc").is_err(),"secure rename");assert!(status.contains("suspensa"));
SECURE=false;DIRECT=true;let mut d=Session::open(10,true).unwrap();SECURE=true;assert!(d.patch("direct").is_err());assert!(TEXT.is_empty());
}
}
fn main(){unsafe{ax::run()}}
''')

subprocess.run(["rustc","--edition=2021","-Awarnings",q/"mock.rs","-o",q/"mock"],check=True)
subprocess.run([q/"mock"],check=True)
