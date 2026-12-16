//! Gráfico SVG determinístico: a tela do raio-X com barras por severidade.

use crate::exemplo::relatorio_demo;

pub fn grafico_svg() -> String {
    let r = relatorio_demo();
    let barras = [
        ("críticas", r.criticas, "#e5484d"),
        ("altas", r.altas, "#f76b15"),
        ("médias", r.medias, "#ffb224"),
        ("baixas", r.baixas, "#46a758"),
    ];
    let maximo = barras.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"420\" viewBox=\"0 0 760 420\">\n");
    s.push_str("<rect width=\"760\" height=\"420\" fill=\"#06202b\"/>\n");
    s.push_str("<rect x=\"24\" y=\"24\" width=\"712\" height=\"372\" rx=\"18\" fill=\"none\" stroke=\"#2dd4bf\" stroke-width=\"3\"/>\n");
    s.push_str("<text x=\"48\" y=\"66\" font-family=\"monospace\" font-size=\"24\" fill=\"#99f6e4\">ARA 775 · raio-X da mala</text>\n");
    s.push_str(&format!(
        "<text x=\"48\" y=\"94\" font-family=\"monospace\" font-size=\"15\" fill=\"#5eead4\">{} · {} pacotes · score {}/100</text>\n",
        r.imagem, r.total_pacotes, r.score
    ));
    // silhueta da mala
    s.push_str("<rect x=\"500\" y=\"120\" width=\"190\" height=\"140\" rx=\"16\" fill=\"none\" stroke=\"#2dd4bf\" stroke-width=\"4\"/>\n");
    s.push_str("<path d=\"M560 120 v-22 a35 22 0 0 1 70 0 v22\" fill=\"none\" stroke=\"#2dd4bf\" stroke-width=\"4\"/>\n");
    s.push_str("<circle cx=\"560\" cy=\"175\" r=\"17\" fill=\"none\" stroke=\"#e5484d\" stroke-width=\"4\"/>\n");
    s.push_str("<circle cx=\"632\" cy=\"218\" r=\"13\" fill=\"none\" stroke=\"#f76b15\" stroke-width=\"4\"/>\n");
    s.push_str("<rect x=\"585\" y=\"150\" width=\"52\" height=\"30\" fill=\"none\" stroke=\"#ffb224\" stroke-width=\"3\"/>\n");
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let y = 140 + i * 56;
        let largura = (*valor as f64 / maximo as f64 * 300.0).round() as i32;
        s.push_str(&format!(
            "<text x=\"48\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ccfbf1\">{}</text>\n",
            y + 18, rotulo
        ));
        s.push_str(&format!(
            "<rect x=\"140\" y=\"{y}\" width=\"{}\" height=\"24\" rx=\"4\" fill=\"{cor}\"/>\n",
            largura.max(4)
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ccfbf1\">{valor}</text>\n",
            150 + largura.max(4),
            y + 18
        ));
    }
    s.push_str(&format!(
        "<text x=\"48\" y=\"382\" font-family=\"monospace\" font-size=\"14\" fill=\"#5eead4\">{}</text>\n",
        r.veredito
    ));
    s.push_str("</svg>\n");
    s
}
