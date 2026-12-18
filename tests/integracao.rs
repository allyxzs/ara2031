use ara2031::grafico::chart_svg;
use ara2031::nucleo::{analyze, demo, DEMO_INPUT};
use ara2031::web::PAGE;
use std::collections::HashMap;

#[test]
fn demo_route_has_one_blocker() {
    let d = demo();
    assert_eq!(d.items.len(), 5);
    assert_eq!(d.metric("blockers"), Some(1.0));
    assert_eq!(d.metric("distance_m"), Some(1050.0));
    assert!(d.items[0].detail.contains("BLOCKER"));
    assert_eq!(d.items[0].status, "critical");
}

#[test]
fn eta_includes_crossings_and_courtesy() {
    let d = demo();
    // 1050 m at 5.5 km/h = 11.45 min moving; crossings/yields add time.
    assert!(d.metric("eta_min").unwrap() > 11.45);
    assert!(d.metric("courtesy_stops").unwrap() >= 5.0);
    assert!(d.metric("battery_after_pct").unwrap() < 88.0);
}

#[test]
fn clean_route_scores_high() {
    let r = analyze(r#"{"robot":{"speed_kmh":5,"battery_pct":90,"payload_kg":5},
      "segments":[{"name":"Wide","distance_m":200,"width_m":3,"slope_pct":1,"crossings":1,"ramp":true,"pedestrians_per_hour":50}]}"#).unwrap();
    assert_eq!(r.metric("blockers"), Some(0.0));
    assert!(r.metric("route_score").unwrap() >= 95.0);
}

#[test]
fn invalid_inputs_rejected() {
    assert!(analyze("{}").is_err());
    assert!(analyze(r#"{"robot":{"speed_kmh":0,"battery_pct":90},"segments":[{"name":"A","distance_m":10,"width_m":2}]}"#).is_err());
    assert!(analyze(r#"{"robot":{"speed_kmh":5,"battery_pct":90},"segments":[]}"#).is_err());
}

#[test]
fn chart_deterministic_and_json_shape() {
    assert_eq!(chart_svg(&demo()), chart_svg(&demo()));
    let j = demo().to_json();
    assert!(j.contains("\"agent\":\"ara2031\""));
    assert!(j.contains("\"route_score\""));
    let _ = DEMO_INPUT;
}

#[test]
fn trilingual_page_and_readmes() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara2031-lang"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same i18n keys in en/pt/es: count quoted key occurrences.
    let mut counts: HashMap<String, usize> = HashMap::new();
    for key in ["title","subtitle","metrics","items","score","good","watch","critical","try","tryhint",
                "run","demo","limits","ok","err","local",
                "m_distance_m","m_eta_min","m_battery_after_pct","m_courtesy_stops","m_blockers","m_route_score"] {
        let pat = format!("\"{key}\":");
        *counts.entry(key.to_string()).or_default() = PAGE.matches(&pat).count();
    }
    for (k, c) in &counts {
        assert_eq!(*c, 3, "key {k} appears {c} times");
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(text.contains(link), "{f} missing {link}");
        }
    }
}
