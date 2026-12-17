
// Grief Support core: gentle daily check-ins. Not therapy or diagnosis.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry { pub intensity: f64, pub sleep_hours: f64, pub support: bool }
#[derive(Debug, PartialEq)]
pub struct Summary { pub count: usize, pub avg_intensity: f64, pub avg_sleep: f64,
  pub support_days: usize, pub trend: f64, pub suggestion: &'static str }
fn nums(json:&str,key:&str)->Vec<f64>{ let pat=format!("\"{}\"",key); let mut out=vec![]; let mut rest=json;
  while let Some(i)=rest.find(&pat){ rest=&rest[i+pat.len()..]; if let Some(c)=rest.find(':'){ let t=rest[c+1..].trim_start();
    let end=t.find(|ch:char| !(ch.is_ascii_digit()||ch=='.'||ch=='-')).unwrap_or(t.len());
    if let Ok(v)=t[..end].parse::<f64>(){out.push(v);} rest=&t[end..]; } else {break;} } out }
fn bools(json:&str,key:&str)->Vec<bool>{ let pat=format!("\"{}\"",key); let mut out=vec![]; let mut rest=json;
  while let Some(i)=rest.find(&pat){ rest=&rest[i+pat.len()..]; if let Some(c)=rest.find(':'){ let t=rest[c+1..].trim_start();
    out.push(t.starts_with("true")); rest=&t[4.min(t.len())..]; } else {break;} } out }
pub fn parse(json:&str)->Result<Vec<Entry>,String>{
  let inten=nums(json,"intensity"); let sleep=nums(json,"sleep_hours"); let sup=bools(json,"support_contacted");
  if inten.is_empty(){return Err("no entries: expected {\"entries\":[{\"intensity\":5,\"sleep_hours\":7,\"support_contacted\":true}]}".into());}
  let mut out=vec![]; for (i,&v) in inten.iter().enumerate(){
    if !(0.0..=10.0).contains(&v){return Err("intensity must be 0-10".into());}
    out.push(Entry{intensity:v,sleep_hours:*sleep.get(i).unwrap_or(&0.0),support:*sup.get(i).unwrap_or(&false)}); }
  Ok(out) }
pub fn summarize(e:&[Entry])->Summary{ let c=e.len().max(1) as f64;
  let avg=e.iter().map(|x|x.intensity).sum::<f64>()/c;
  let sl=e.iter().map(|x|x.sleep_hours).sum::<f64>()/c;
  let sup=e.iter().filter(|x|x.support).count();
  let trend=if e.len()>1{e[e.len()-1].intensity-e[0].intensity}else{0.0};
  let suggestion=if avg>=8.0{"Very heavy days: please consider reaching out today to a trusted person or a qualified professional."}
    else if sup==0{"No support contacted yet: one short message to someone you trust can be enough for today."}
    else if sl<6.0{"Sleep has been short: protect rest tonight, small and kind steps."}
    else{"Keep the gentle rhythm: one small caring step at a time."};
  Summary{count:e.len(),avg_intensity:(avg*10.0).round()/10.0,avg_sleep:(sl*10.0).round()/10.0,support_days:sup,trend,suggestion} }
pub fn demo_json()->String{ analyze_json(DEMO).unwrap() }
pub const DEMO:&str=r#"{"entries":[{"day":"2026-12-07","intensity":8,"sleep_hours":5,"support_contacted":true},{"day":"2026-12-08","intensity":7,"sleep_hours":5.5,"support_contacted":false},{"day":"2026-12-09","intensity":7,"sleep_hours":6,"support_contacted":true},{"day":"2026-12-10","intensity":6,"sleep_hours":6.5,"support_contacted":false},{"day":"2026-12-11","intensity":5,"sleep_hours":7,"support_contacted":true}]}"#;
pub fn analyze_json(json:&str)->Result<String,String>{ let e=parse(json)?; let s=summarize(&e);
  Ok(format!("{{\"agent\":\"ara1183\",\"check_ins\":{},\"avg_intensity\":{},\"avg_sleep_hours\":{},\"support_days\":{},\"trend\":{},\"suggestion\":\"{}\",\"disclaimer\":\"Not therapy or diagnosis; does not replace a qualified professional.\"}}",
   s.count,s.avg_intensity,s.avg_sleep,s.support_days,s.trend,s.suggestion)) }
