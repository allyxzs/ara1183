
use ara1183::{nucleo,web};
#[test] fn demo_summary(){ let j=nucleo::demo_json(); assert!(j.contains("\"check_ins\":5")); assert!(j.contains("\"avg_intensity\":6.6")); assert!(j.contains("\"support_days\":3")); }
#[test] fn parse_and_errors(){ assert!(nucleo::parse("{}").is_err()); assert!(nucleo::parse("{\"entries\":[{\"intensity\":99}]}").is_err()); }
#[test] fn heavy_days_suggestion(){ let e=nucleo::parse("{\"entries\":[{\"intensity\":9,\"sleep_hours\":4,\"support_contacted\":false}]}").unwrap();
  assert!(nucleo::summarize(&e).suggestion.contains("trusted person")); }
#[test] fn health(){ assert_eq!(web::health(),"{\"ok\":true,\"agente\":\"ara1183\",\"porta\":11830}"); }
#[test] fn i18n_page(){ let p=web::PAGE;
  for k in ["\"en\"","\"pt\"","\"es\"","data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1183-lang","Apoio de Luto","Apoyo en el Duelo","Grief Support"]{ assert!(p.contains(k),"missing {}",k); }
  // same key set: each dictionary key appears exactly 3 times
  for k in ["title","subtitle","demo","analyze","disclaimer","footer"]{ assert_eq!(p.matches(&format!("\"{}\":",k)).count(),3,"key {}",k); } }
#[test] fn readmes_link(){ let en=std::fs::read_to_string("README.md").unwrap();
  assert!(en.contains("README.pt-BR.md")&&en.contains("README.es.md"));
  assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("README.md"));
  assert!(std::fs::read_to_string("README.es.md").unwrap().contains("README.md")); }
