
use crate::json::{esc, Json};
use std::collections::BTreeMap;
#[derive(Debug, Clone)]
pub struct Event { pub date: String, pub title: String, pub kind: String, pub evidence: String }
pub fn demo_input() -> Json {
    crate::json::parse(DEMO_JSON).expect("demo json")
}
pub const DEMO_JSON: &str = r#"{"gap_threshold_days":30,"events":[
 {"date":"2026-01-12","title":"Contract signed","kind":"document","evidence":"contract.pdf"},
 {"date":"2026-02-03","title":"First delivery","kind":"fact","evidence":"receipt 1042"},
 {"date":"2026-02-20","title":"Complaint sent","kind":"document","evidence":"email thread"},
 {"date":"2026-04-15","title":"Meeting with mediator","kind":"hearing","evidence":"meeting notes"},
 {"date":"2026-05-02","title":"Expert report filed","kind":"document","evidence":"report v2"},
 {"date":"2026-06-18","title":"Hearing scheduled","kind":"hearing","evidence":"court notice"}]}"#;
// Days since civil epoch (Howard Hinnant's algorithm).
pub fn days(date: &str) -> i64 {
    let p: Vec<i64> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 { return 0; }
    let (mut y, m, d) = (p[0], p[1], p[2]);
    if m <= 2 { y -= 1; }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub struct Report { pub total: usize, pub span_days: i64, pub gaps: Vec<(String, String, i64)>,
    pub kinds: BTreeMap<String, usize>, pub with_evidence: usize, pub timeline: Vec<Event>, pub threshold: i64 }
pub fn analyze(input: &Json) -> Report {
    let threshold = input.get("gap_threshold_days").map(|v| v.as_num() as i64).unwrap_or(30);
    let mut timeline: Vec<Event> = input.get("events").map(|v| v.as_arr()).unwrap_or(&[]).iter().map(|e| Event {
        date: e.get("date").map(|v| v.as_str().to_string()).unwrap_or_default(),
        title: e.get("title").map(|v| v.as_str().to_string()).unwrap_or_default(),
        kind: e.get("kind").map(|v| v.as_str().to_string()).unwrap_or_default(),
        evidence: e.get("evidence").map(|v| v.as_str().to_string()).unwrap_or_default(),
    }).collect();
    timeline.sort_by(|x, y| x.date.cmp(&y.date).then(x.title.cmp(&y.title)));
    let mut kinds = BTreeMap::new();
    for e in &timeline { *kinds.entry(e.kind.clone()).or_insert(0) += 1; }
    let mut gaps = Vec::new();
    for w in timeline.windows(2) {
        let g = days(&w[1].date) - days(&w[0].date);
        if g > threshold { gaps.push((w[0].date.clone(), w[1].date.clone(), g)); }
    }
    let span = if timeline.len() > 1 { days(&timeline[timeline.len()-1].date) - days(&timeline[0].date) } else { 0 };
    Report { total: timeline.len(), span_days: span, gaps, kinds,
        with_evidence: timeline.iter().filter(|e| !e.evidence.is_empty()).count(), timeline, threshold }
}
pub fn to_json(r: &Report) -> String {
    let timeline: Vec<String> = r.timeline.iter().map(|e| format!(
        "{{\"date\":{},\"title\":{},\"kind\":{},\"evidence\":{}}}", esc(&e.date), esc(&e.title), esc(&e.kind), esc(&e.evidence))).collect();
    let gaps: Vec<String> = r.gaps.iter().map(|(a, b, g)| format!(
        "{{\"from\":{},\"to\":{},\"days\":{}}}", esc(a), esc(b), g)).collect();
    let kinds: Vec<String> = r.kinds.iter().map(|(k, v)| format!("{}:{}", esc(k), v)).collect();
    format!("{{\"total\":{},\"span_days\":{},\"gap_threshold_days\":{},\"gap_count\":{},\"gaps\":[{}],\"kinds\":{{{}}},\"with_evidence\":{},\"timeline\":[{}]}}",
        r.total, r.span_days, r.threshold, r.gaps.len(), gaps.join(","), kinds.join(","), r.with_evidence, timeline.join(","))
}
pub fn metrics(r: &Report) -> Vec<(&'static str, i64)> {
    vec![("events", r.total as i64), ("span days", r.span_days), ("gaps", r.gaps.len() as i64), ("with evidence", r.with_evidence as i64)]
}
