//! ARA 1503 — Small Claims Planner core. Educational planning aid:
//! this does not replace a lawyer, public defender or official court
//! guidance. Ceiling/fees/forms vary by state court.
use crate::json::escape;

pub const ACCENT: &str = "#fbbf24";
pub const DISCLAIMER: &str = "Educational plain-language information only — this does not replace a lawyer, public defender, Procon or official court guidance, and is not legal advice for your specific case.";
pub const CEILING_WAGES: f64 = 40.0;

#[derive(Debug, Clone)]
pub struct Case {
    pub claim_brl: f64,
    pub minimum_wage_brl: f64,
    pub has_id: bool,
    pub has_proof: bool,
    pub has_evidence: bool,
    pub settlement_attempt: bool,
    pub witnesses: bool,
    pub evidence_items: u32,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub claim_brl: f64,
    pub wages: f64,
    pub within_ceiling: bool,
    pub readiness: u32,
    pub missing: Vec<&'static str>,
    pub steps: Vec<(&'static str, &'static str, &'static str)>, // en, pt, es
    pub prep_days: u32,
}

pub fn demo_case() -> Case {
    Case { claim_brl: 6500.0, minimum_wage_brl: 1518.0, has_id: true,
           has_proof: true, has_evidence: true, settlement_attempt: false,
           witnesses: false, evidence_items: 6 }
}

pub fn plan(c: &Case) -> Result<Plan, String> {
    if c.claim_brl <= 0.0 {
        return Err("claim_brl must be > 0".into());
    }
    if c.minimum_wage_brl <= 0.0 {
        return Err("minimum_wage_brl must be > 0".into());
    }
    let wages = c.claim_brl / c.minimum_wage_brl;
    let within = wages <= CEILING_WAGES;
    let docs = [("id", c.has_id), ("proof", c.has_proof), ("evidence", c.has_evidence),
                ("settlement_attempt", c.settlement_attempt), ("witnesses", c.witnesses)];
    let mut readiness: u32 = docs.iter().filter(|(_, ok)| *ok).count() as u32 * 12; // 60
    readiness += c.evidence_items.min(10) * 2; // 20
    if within {
        readiness += 20;
    }
    let missing: Vec<&'static str> = docs.iter().filter(|(_, ok)| !*ok).map(|(k, _)| *k).collect();
    let mut steps: Vec<(&'static str, &'static str, &'static str)> = Vec::new();
    if !c.settlement_attempt {
        steps.push(("try a documented settlement attempt (message/Procon) and keep the protocol",
                    "tente um acordo documentado (mensagem/Procon) e guarde o protocolo",
                    "intente un acuerdo documentado (mensaje/organismo de consumo) y guarde el protocolo"));
    }
    if !c.has_proof {
        steps.push(("gather proof: receipt, contract, invoices",
                    "junte a prova: nota, contrato, faturas",
                    "reúna la prueba: recibo, contrato, facturas"));
    }
    if !c.has_evidence {
        steps.push(("organize evidence with dates (photos, messages, protocols)",
                    "organize as provas com datas (fotos, mensagens, protocolos)",
                    "organice las pruebas con fechas (fotos, mensajes, protocolos)"));
    }
    if !within {
        steps.push(("claim is above the 40-wage reference ceiling: ask a lawyer/defender about the right court and fees",
                    "pedido acima do teto de referência de 40 salários: pergunte a advogado/defensoria sobre juízo e custas",
                    "reclamo sobre el techo de referencia de 40 salarios: pregunte a un abogado/defensor sobre juzgado y costas"));
    }
    steps.push(("write a one-page story: who, what, when, how much, what you ask",
                "escreva uma página: quem, o quê, quando, quanto, o que pede",
                "escriba una página: quién, qué, cuándo, cuánto, qué pide"));
    steps.push(("file at the Juizado Especial (check your state court's site/forms) and calendar the hearing",
                "protocole no Juizado Especial (confira site/formulários do seu tribunal) e agende a audiência",
                "presente en el Juizado Especial (verifique sitio/formularios de su tribunal) y agende la audiencia"));
    let prep_days = 3 + missing.len() as u32 * 2;
    Ok(Plan { claim_brl: c.claim_brl, wages, within_ceiling: within,
              readiness: readiness.min(100), missing, steps, prep_days })
}

pub fn plan_json(p: &Plan) -> String {
    let missing = p.missing.iter().map(|m| format!("\"{}\"", m)).collect::<Vec<_>>().join(",");
    let steps = p.steps.iter().map(|(en, pt, es)| format!(
        "{{\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\"}}", escape(en), escape(pt), escape(es)))
        .collect::<Vec<_>>().join(",");
    format!("{{\"agente\":\"ara1503\",\"claim_brl\":{:.2},\"minimum_wages\":{:.2},\"ceiling_wages\":{:.0},\"within_ceiling\":{},\"readiness\":{},\"missing_documents\":[{}],\"next_steps\":[{}],\"prep_days_estimate\":{},\"disclaimer\":\"{}\"}}",
        p.claim_brl, p.wages, CEILING_WAGES, p.within_ceiling, p.readiness, missing, steps, p.prep_days, escape(DISCLAIMER))
}

pub fn titles(lang: &str) -> &'static str {
    match lang {
        "pt" => "ARA 1503 — Planejador de Pequenas Causas (demo, 2026-12-18)",
        "es" => "ARA 1503 — Planificador de Pequeñas Causas (demo, 2026-12-18)",
        _ => "ARA 1503 — Small Claims Planner (demo, 2026-12-18)",
    }
}

pub fn plan_text(p: &Plan, lang: &str) -> String {
    let idx = match lang { "pt" => 1, "es" => 2, _ => 0 };
    let (claim_w, wages_w, ready_w) = match lang {
        "pt" => ("pedido", "salários mínimos", "prontidão"),
        "es" => ("reclamo", "salarios mínimos", "preparación"),
        _ => ("claim", "minimum wages", "readiness"),
    };
    let mut out = format!("{}\n- {} R$ {:.2} = {:.2} {}, {} {}/100, within 40-wage ceiling: {}\n",
        titles(lang), claim_w, p.claim_brl, p.wages, wages_w, ready_w, p.readiness, p.within_ceiling);
    out += &format!("- missing: {}\n", if p.missing.is_empty() { "—".into() } else { p.missing.join(", ") });
    for (i, s) in p.steps.iter().enumerate() {
        let t = [s.0, s.1, s.2][idx];
        out += &format!("  {}. {}\n", i + 1, t);
    }
    out += &format!("- prep estimate: {} days\n! {}\n", p.prep_days, DISCLAIMER);
    out
}
