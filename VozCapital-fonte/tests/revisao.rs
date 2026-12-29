use vozcapital::*;
#[test]
fn preservar_intervalos(){
 let mut d=Data::default();d.add("original".into(),vec![]).unwrap();
 let e=&mut d.entries[0];
 let a="Microfone • Pessoa 1 [00:00–00:02]: Texto: um.";
 let b="Microfone • Pessoa 1 [00:03–00:06]: Dois.";
 e.turns=format!("{a}\n{b}");
 e.rename_speaker(speaker(a).unwrap(),"Ana").unwrap();
 assert!(e.turns.contains("Ana [00:03–00:06]: Dois."));
 assert_eq!(join_turns(a,b).unwrap(),"Microfone • Pessoa 1 [00:00–00:06]: Texto: um. Dois.");
 assert!(references("Microfone: original",&e.turns).contains("Ana [00:03–00:06]: Dois."));
}
