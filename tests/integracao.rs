use ara1503::grafico::chart_svg;
use ara1503::json::parse_case;
use ara1503::nucleo::{demo_case, plan, plan_json, plan_text, DISCLAIMER};
use ara1503::web::PAGE;

#[test]
fn demo_readiness_and_ceiling() {
    let p = plan(&demo_case()).unwrap();
    assert!(p.within_ceiling);
    assert_eq!(p.readiness, 68);
    assert_eq!(p.missing, vec!["settlement_attempt", "witnesses"]);
    assert!((p.wages - 4.28).abs() < 0.01);
}

#[test]
fn above_ceiling_flagged() {
    let mut c = demo_case();
    c.claim_brl = 100_000.0;
    let p = plan(&c).unwrap();
    assert!(!p.within_ceiling);
    assert!(p.readiness <= 80);
}

#[test]
fn parse_and_validation() {
    let c = parse_case(r#"{"claim_brl":6500,"minimum_wage_brl":1518,"documents":{"id":true,"proof":true,"evidence":true,"settlement_attempt":false,"witnesses":false},"evidence_items":6}"#).unwrap();
    assert_eq!(plan(&c).unwrap().readiness, 68);
    assert!(parse_case("{}").is_err());
    let mut bad = demo_case();
    bad.claim_brl = 0.0;
    assert!(plan(&bad).is_err());
}

#[test]
fn trilingual_page_and_disclaimer() {
    assert!(DISCLAIMER.contains("does not replace a lawyer"));
    assert!(plan_text(&plan(&demo_case()).unwrap(), "pt").contains("prontidão 68/100"));
    assert!(plan_json(&plan(&demo_case()).unwrap()).contains("\"readiness\":68"));
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage",
                   "does not replace a lawyer", "não substitui advogado", "no sustituye a un abogado"] {
        assert!(PAGE.contains(needle), "page missing {}", needle);
    }
    // each i18n key appears once per language (en/pt/es dictionaries)
    for key in ["\"title\":", "\"subtitle\":", "\"disclaimer\":", "\"run\":", "\"result\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {} not in 3 dictionaries", key);
    }
    assert_eq!(chart_svg(), chart_svg());
}

#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(s.contains(link), "{} missing {}", f, link);
        }
    }
    assert!(std::fs::read_to_string("README.md").unwrap().contains("does **not** replace a lawyer"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("**não** substitui advogado"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("**no** sustituye a un abogado"));
}
