//! Deterministic demo chart.
use crate::nucleo::{demo_case, plan, ACCENT, CEILING_WAGES};

pub fn chart_svg() -> String {
    let p = plan(&demo_case()).unwrap();
    let rows = [("claim (wages)", p.wages), ("ceiling (wages)", CEILING_WAGES),
                ("readiness /4", p.readiness as f64 / 4.0)];
    let max = CEILING_WAGES;
    let h = 90 + rows.len() * 54;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\">", h);
    s += &format!("<rect width=\"760\" height=\"{}\" rx=\"18\" fill=\"#0b0f1a\"/>", h);
    s += "<text x=\"34\" y=\"44\" font-size=\"22\" font-weight=\"bold\" fill=\"#f4f6fb\">ARA 1503 — claim vs 40-wage ceiling (demo)</text>";
    for (i, (label, v)) in rows.iter().enumerate() {
        let y = 74 + i * 54;
        let w = ((430.0 * v / max) as i64).max(4);
        s += &format!("<text x=\"34\" y=\"{}\" font-size=\"15\" fill=\"#cbd5e1\">{}</text>", y + 20, label);
        s += &format!("<rect x=\"250\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"8\" fill=\"{}\"/>", y, w, ACCENT);
        s += &format!("<text x=\"{}\" y=\"{}\" font-size=\"15\" font-weight=\"bold\" fill=\"#f4f6fb\">{:.1} wages</text>", 262 + w, y + 19, v);
    }
    s += "</svg>\n";
    s
}
