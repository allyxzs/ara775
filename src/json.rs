//! Serialização JSON manual (só stdlib).

use crate::nucleo::Relatorio;

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let achados: Vec<String> = r
        .achados
        .iter()
        .map(|a| {
            format!(
                "{{\"pacote\":{},\"versao\":{},\"cve\":{},\"severidade\":{},\"cvss\":{:.1},\"corrigida\":{},\"titulo\":{}}}",
                texto_json(&a.pacote),
                texto_json(&a.versao),
                texto_json(a.cve),
                texto_json(a.severidade),
                a.cvss,
                texto_json(a.corrigida),
                texto_json(a.titulo)
            )
        })
        .collect();
    format!(
        "{{\"imagem\":{},\"total_pacotes\":{},\"total_achados\":{},\"criticas\":{},\"altas\":{},\"medias\":{},\"baixas\":{},\"score\":{},\"veredito\":{},\"achados\":[{}]}}",
        texto_json(&r.imagem),
        r.total_pacotes,
        r.achados.len(),
        r.criticas,
        r.altas,
        r.medias,
        r.baixas,
        r.score,
        texto_json(r.veredito),
        achados.join(",")
    )
}
