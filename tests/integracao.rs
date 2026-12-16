use ara775::exemplo::{pacotes_demo, relatorio_demo, JSON_DEMO};
use ara775::grafico::grafico_svg;
use ara775::nucleo::{comparar_versoes, escanear, ler_imagem, Pacote};
use ara775::web::rotear;
use std::cmp::Ordering;

fn p(n: &str, v: &str) -> Pacote {
    Pacote { nome: n.to_string(), versao: v.to_string() }
}

#[test]
fn compara_versoes_numericamente() {
    assert_eq!(comparar_versoes("3.0.9", "3.0.13"), Ordering::Less);
    assert_eq!(comparar_versoes("1.36.1", "1.36.1"), Ordering::Equal);
    assert_eq!(comparar_versoes("8.6.0", "8.5.9"), Ordering::Greater);
    assert_eq!(comparar_versoes("1.2", "1.2.0"), Ordering::Equal);
}

#[test]
fn demo_e_deterministica_e_conhecida() {
    let a = relatorio_demo();
    let b = relatorio_demo();
    assert_eq!(a, b);
    assert_eq!(a.total_pacotes, 10);
    // openssl×2, curl, libpng, expat, busybox, nghttp2
    assert_eq!(a.achados.len(), 7);
    assert_eq!(a.criticas, 2);
    assert_eq!(a.altas, 2);
    assert_eq!(a.medias, 2);
    assert_eq!(a.baixas, 1);
    assert_eq!(a.score, 100 - (25 + 25 + 12 + 12 + 5 + 5 + 2));
    assert!(a.veredito.contains("retida"));
    // ordenado por severidade: primeiro é crítico
    assert_eq!(a.achados[0].severidade, "critica");
}

#[test]
fn pacote_corrigido_nao_aparece() {
    let r = escanear("app:2", &[p("openssl", "3.0.13"), p("zlib", "1.3.1")]);
    assert!(r.achados.is_empty());
    assert_eq!(r.score, 100);
    assert!(r.veredito.contains("limpa"));
}

#[test]
fn pacote_desconhecido_e_ignorado() {
    let r = escanear("app:2", &[p("meu-pacote", "0.0.1")]);
    assert!(r.achados.is_empty());
    assert_eq!(r.total_pacotes, 1);
}

#[test]
fn le_json_da_imagem() {
    let (imagem, pacotes) = ler_imagem(JSON_DEMO).unwrap();
    assert!(imagem.contains("loja/api"));
    assert_eq!(pacotes, pacotes_demo());
    assert!(ler_imagem("{}").is_err());
    assert!(ler_imagem("{\"pacotes\":[{\"nome\":\"curl\"}]}").is_err());
}

#[test]
fn grafico_deterministico() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("raio-X da mala"));
    assert!(a.starts_with("<svg"));
}

#[test]
fn rotas_health_demo_scan_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara775\""));
    assert!(corpo.contains("\"porta\":7750"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"criticas\":2"));

    let (status, _, corpo) = rotear("POST", "/api/scan", JSON_DEMO);
    assert_eq!(status, 200);
    assert!(corpo.contains("ARA-CVE-2026-001"));

    let (status, _, _) = rotear("POST", "/api/scan", "lixo");
    assert_eq!(status, 400);

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("raio-X"));
    assert!(corpo.contains("esteira"));

    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}
