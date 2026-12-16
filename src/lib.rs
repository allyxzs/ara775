//! ARA 775 · Scanner de Containers — a mala passa pelo raio-X antes de embarcar.
//!
//! Cruza os pacotes de uma imagem (JSON local) com uma base de
//! vulnerabilidades fictícias rotuladas (ARA-CVE-*), classifica por
//! severidade e aponta a versão corrigida. Só stdlib do Rust, nenhuma
//! crate externa, nenhuma rede: o servidor escuta apenas em 127.0.0.1:7750.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
