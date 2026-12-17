
use ara1183::{grafico,nucleo,web};
fn main(){ let a:Vec<String>=std::env::args().skip(1).collect();
  let lang=a.windows(2).find(|w|w[0]=="--lang").map(|w|w[1].as_str()).unwrap_or("en");
  let cmd=if a.iter().any(|x|x=="--version"){"--version"}else{a.iter().find(|x|!x.starts_with('-')&&["en","pt","es"].contains(&x.as_str())==false).map(|s|s.as_str()).unwrap_or("demo")};
  match cmd{
   "--version"|"version"=>println!("ara1183 1.0.0"),
   "demo"=>{ let t=match lang{"pt"=>"ARA 1183 — Apoio de Luto","es"=>"ARA 1183 — Apoyo en el Duelo",_=>"ARA 1183 — Grief Support"};
     println!("{}",t); println!("{}",nucleo::demo_json()); }
   "analyze"=>{ let path=a.iter().find(|x|x.ends_with(".json")).expect("usage: analyze exemplo/dados.json");
     let txt=std::fs::read_to_string(path).expect("read input");
     match nucleo::analyze_json(&txt){Ok(j)=>println!("{}",j),Err(e)=>{eprintln!("error: {}",e);std::process::exit(1);}} }
   "grafico"=>{ let out=a.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
     std::fs::write(out,grafico::svg()).expect("write grafico"); println!("wrote {}",out); }
   "serve"=>web::serve().expect("serve"),
   _=>{ if a.iter().any(|x|x=="--version"){println!("ara1183 1.0.0");}
        else {eprintln!("usage: ara1183 [demo|analyze <file>|grafico [out]|serve|--version] [--lang en|pt|es]");std::process::exit(2);} }
  } }
