//! Minimal JSON helpers (no external crates).
use crate::nucleo::Case;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn after_colon<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    obj[i..].trim_start().strip_prefix(':').map(|r| r.trim_start())
}

pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let rest = after_colon(obj, key)?;
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

pub fn field_bool(obj: &str, key: &str) -> bool {
    after_colon(obj, key).map(|r| r.starts_with("true")).unwrap_or(false)
}

/// Parse {"claim_brl":..,"minimum_wage_brl":..,"documents":{...},"evidence_items":..}
pub fn parse_case(input: &str) -> Result<Case, String> {
    let claim = field_num(input, "claim_brl").ok_or("missing claim_brl")?;
    let wage = field_num(input, "minimum_wage_brl").unwrap_or(1518.0);
    let docs = input.split("\"documents\"").nth(1).unwrap_or("");
    Ok(Case {
        claim_brl: claim,
        minimum_wage_brl: wage,
        has_id: field_bool(docs, "id"),
        has_proof: field_bool(docs, "proof"),
        has_evidence: field_bool(docs, "evidence"),
        settlement_attempt: field_bool(docs, "settlement_attempt"),
        witnesses: field_bool(docs, "witnesses"),
        evidence_items: field_num(input, "evidence_items").unwrap_or(0.0) as u32,
    })
}
