from pathlib import Path
import tempfile,subprocess
src=Path("src/mac.rs").read_text()
with tempfile.TemporaryDirectory() as d:
 p=Path(d)/"access.rs"
 p.write_text('''
fn trusted()->bool{true}
mod permission {pub fn status(id:&str)->Result<bool,String>{Ok(id=="org.allowed")}}
fn bundle(pid:i32)->String{match pid{1=>"com.openai.codex",2=>"org.synthetic.other",3=>"org.allowed",_=>""}.into()}
'''+src[src.index("pub fn target_access"):src.index("mod dictation {")]+'''
fn main(){
 assert!(target_access(1).is_err());
 assert!(target_access(2).is_err(),"denied editor");
 assert!(target_access(3).is_ok());
 assert!(target_access(0).is_err());
 println!("target access OK");
}
''')
 subprocess.run(["rustc","--edition=2021","-Awarnings",p,"-o",p.with_suffix("")],check=True)
 subprocess.run([p.with_suffix("")],check=True)
