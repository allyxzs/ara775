//! Mala de demonstração determinística (dados fictícios fixos).

use crate::nucleo::{escanear, Pacote, Relatorio};

pub const IMAGEM_DEMO: &str = "loja/api:1.4.2 (fictícia)";

pub const JSON_DEMO: &str = r#"{
  "imagem": "loja/api:1.4.2 (fictícia)",
  "pacotes": [
    {"nome": "openssl", "versao": "3.0.8"},
    {"nome": "curl", "versao": "8.5.0"},
    {"nome": "zlib", "versao": "1.3.1"},
    {"nome": "libpng", "versao": "1.6.40"},
    {"nome": "sqlite", "versao": "3.45.2"},
    {"nome": "expat", "versao": "2.5.0"},
    {"nome": "busybox", "versao": "1.36.0"},
    {"nome": "nghttp2", "versao": "1.59.0"},
    {"nome": "musl", "versao": "1.2.5"},
    {"nome": "ca-certificates", "versao": "20240203"}
  ]
}"#;

pub fn pacotes_demo() -> Vec<Pacote> {
    let p = |n: &str, v: &str| Pacote { nome: n.to_string(), versao: v.to_string() };
    vec![
        p("openssl", "3.0.8"),
        p("curl", "8.5.0"),
        p("zlib", "1.3.1"),
        p("libpng", "1.6.40"),
        p("sqlite", "3.45.2"),
        p("expat", "2.5.0"),
        p("busybox", "1.36.0"),
        p("nghttp2", "1.59.0"),
        p("musl", "1.2.5"),
        p("ca-certificates", "20240203"),
    ]
}

pub fn relatorio_demo() -> Relatorio {
    escanear(IMAGEM_DEMO, &pacotes_demo())
}
