
use ara1595::{grafico, json, nucleo, web};
#[test] fn demo_sorted_and_span() {
    let r = nucleo::analyze(&nucleo::demo_input());
    assert_eq!(r.total, 6); assert_eq!(r.span_days, 157);
    assert_eq!(r.timeline[0].date, "2026-01-12");
}
#[test] fn gaps_over_threshold() {
    let r = nucleo::analyze(&nucleo::demo_input());
    assert!(r.gaps.iter().all(|g| g.2 > 30)); assert_eq!(r.gaps.len(), 2);
}
#[test] fn kinds_and_evidence() {
    let r = nucleo::analyze(&nucleo::demo_input());
    assert_eq!(r.kinds.get("document"), Some(&3)); assert_eq!(r.with_evidence, 6);
}
#[test] fn custom_input() {
    let v = json::parse(r#"{"events":[{"date":"2026-01-02","title":"b","kind":"fact","evidence":""},{"date":"2026-01-01","title":"a","kind":"fact","evidence":"x"}]}"#).unwrap();
    let r = nucleo::analyze(&v); assert_eq!(r.timeline[0].title, "a"); assert_eq!(r.span_days, 1);
}
#[test] fn grafico_deterministic() {
    let r = nucleo::analyze(&nucleo::demo_input());
    assert_eq!(grafico::grafico(&r), grafico::grafico(&r));
}
#[test] fn i18n_selector_and_keys() {
    for s in ["data-l=\"en\"", "data-l=\"pt\"", "data-l=\"es\"", "localStorage"] { assert!(web::PAGINA.contains(s), "{}", s); }
    // same key set: count occurrences of each dictionary key label set
    for key in ["tagline", "run", "results", "disclaimer", "footer"] {
        assert_eq!(web::PAGINA.matches(&format!("\"{}\":", key)).count(), 3, "{}", key);
    }
}
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "demo.gif"] { assert!(t.contains(link), "{} {}", f, link); }
    }
}
