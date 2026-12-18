
// Minimal JSON parser/escaper (stdlib only), enough for this agent's input shape.
#[derive(Debug, Clone, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> &str { if let Json::Str(s) = self { s } else { "" } }
    pub fn as_arr(&self) -> &[Json] { if let Json::Arr(v) = self { v } else { &[] } }
    pub fn as_num(&self) -> f64 { if let Json::Num(x) = self { *x } else { 0.0 } }
}
pub fn parse(input: &str) -> Result<Json, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let v = value(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos != chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn skip_ws(c: &[char], p: &mut usize) { while *p < c.len() && c[*p].is_whitespace() { *p += 1; } }
fn value(c: &[char], p: &mut usize) -> Result<Json, String> {
    skip_ws(c, p);
    match c.get(*p) {
        Some('{') => { *p += 1; let mut pairs = Vec::new(); skip_ws(c, p);
            if c.get(*p) == Some(&'}') { *p += 1; return Ok(Json::Obj(pairs)); }
            loop { let k = match value(c, p)? { Json::Str(s) => s, _ => return Err("key".into()) };
                skip_ws(c, p); if c.get(*p) != Some(&':') { return Err("colon".into()); } *p += 1;
                let v = value(c, p)?; pairs.push((k, v)); skip_ws(c, p);
                match c.get(*p) { Some(',') => { *p += 1; } Some('}') => { *p += 1; break; } _ => return Err("obj".into()) } }
            Ok(Json::Obj(pairs)) }
        Some('[') => { *p += 1; let mut items = Vec::new(); skip_ws(c, p);
            if c.get(*p) == Some(&']') { *p += 1; return Ok(Json::Arr(items)); }
            loop { items.push(value(c, p)?); skip_ws(c, p);
                match c.get(*p) { Some(',') => { *p += 1; } Some(']') => { *p += 1; break; } _ => return Err("arr".into()) } }
            Ok(Json::Arr(items)) }
        Some('"') => Ok(Json::Str(string(c, p)?)),
        Some('t') => { lit(c, p, "true")?; Ok(Json::Bool(true)) }
        Some('f') => { lit(c, p, "false")?; Ok(Json::Bool(false)) }
        Some('n') => { lit(c, p, "null")?; Ok(Json::Null) }
        Some(_) => { let start = *p;
            while *p < c.len() && (c[*p].is_ascii_digit() || "-+.eE".contains(c[*p])) { *p += 1; }
            let s: String = c[start..*p].iter().collect();
            s.parse::<f64>().map(Json::Num).map_err(|_| "number".to_string()) }
        None => Err("eof".into()),
    }
}
fn lit(c: &[char], p: &mut usize, word: &str) -> Result<(), String> {
    for ch in word.chars() { if c.get(*p) != Some(&ch) { return Err("literal".into()); } *p += 1; } Ok(())
}
fn string(c: &[char], p: &mut usize) -> Result<String, String> {
    *p += 1; let mut out = String::new();
    loop { match c.get(*p) {
        Some('"') => { *p += 1; return Ok(out); }
        Some('\\') => { *p += 1; match c.get(*p) {
            Some('n') => out.push('\n'), Some('t') => out.push('\t'), Some('r') => out.push('\r'),
            Some('u') => { let hex: String = c[*p+1..*p+5].iter().collect();
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap_or(63)).unwrap_or('?')); *p += 4; }
            Some(ch) => out.push(*ch), None => return Err("escape".into()) } *p += 1; }
        Some(ch) => { out.push(*ch); *p += 1; }
        None => return Err("string".into()), } }
}
pub fn esc(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() { match ch { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"), _ => out.push(ch) } }
    out.push('"'); out
}
