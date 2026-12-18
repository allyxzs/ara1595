
use crate::nucleo::Report;
pub fn grafico(r: &Report) -> String {
    let metrics = crate::nucleo::metrics(r);
    let mx = metrics.iter().map(|m| m.1).max().unwrap_or(1).max(1);
    let h = 110 + metrics.len() * 52;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{}\" viewBox=\"0 0 760 {}\"><rect width=\"100%\" height=\"100%\" fill=\"#0b1120\"/><text x=\"30\" y=\"40\" fill=\"#fff\" font-size=\"22\" font-family=\"sans-serif\">ARA 1595 — Case Chronology Builder</text>\n", h, h);
    for (i, (label, v)) in metrics.iter().enumerate() {
        let w = 420 * v / mx; let y = 70 + i * 52;
        s += &format!("<text x=\"30\" y=\"{}\" fill=\"#e2e8f0\" font-size=\"15\">{}</text><rect x=\"230\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#38bdf8\"/><text x=\"{}\" y=\"{}\" fill=\"#fff\" font-size=\"15\">{}</text>\n", y+18, label, y, w, 245+w, y+18, v);
    }
    s + "</svg>\n"
}
