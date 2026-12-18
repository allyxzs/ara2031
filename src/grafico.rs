//! Deterministic SVG bars from demo scores.
use crate::json::escape;
use crate::nucleo::Result;

pub fn chart_svg(r: &Result) -> String {
    let height = 90 + r.items.len() * 44;
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {height}\" font-family=\"sans-serif\">\n"));
    s.push_str(&format!("<rect width=\"760\" height=\"{height}\" rx=\"24\" fill=\"#0b0f1a\"/>\n"));
    s.push_str("<text x=\"28\" y=\"42\" font-size=\"24\" font-weight=\"bold\" fill=\"#f8fafc\">ARA 2031 — Sidewalk Delivery Robot Planner</text>\n");
    for (i, it) in r.items.iter().enumerate() {
        let y = 66 + i * 44;
        s.push_str(&format!("<text x=\"28\" y=\"{}\" font-size=\"14\" fill=\"#cbd5e1\">{}</text>\n", y + 16, escape(&it.name)));
        s.push_str(&format!("<rect x=\"250\" y=\"{y}\" width=\"420\" height=\"18\" rx=\"9\" fill=\"#1e293b\"/>\n"));
        s.push_str(&format!("<rect x=\"250\" y=\"{y}\" width=\"{:.1}\" height=\"18\" rx=\"9\" fill=\"#a3e635\"/>\n", it.score * 4.2));
        s.push_str(&format!("<text x=\"682\" y=\"{}\" font-size=\"14\" fill=\"#f8fafc\">{:.1}</text>\n", y + 16, it.score));
    }
    s.push_str("</svg>\n");
    s
}
