//! CLI do ARA 775 · Scanner de Containers:
//! demo, scan, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara775::exemplo::relatorio_demo;
use ara775::grafico::grafico_svg;
use ara775::json::relatorio_json;
use ara775::nucleo::{escanear, ler_imagem, relatorio_texto};
use ara775::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 775 · Scanner de Containers — a mala passa pelo raio-X antes de embarcar
Cruza os pacotes de uma imagem (JSON local) com uma base fictícia de
vulnerabilidades (ARA-CVE-*), classifica por severidade e aponta a correção.

Uso:
  ara775 demo                       escaneia a imagem de demonstração embutida
  ara775 scan <imagem.json>         escaneia o JSON de pacotes da sua imagem
  ara775 scan <imagem.json> --json  relatório em JSON
  ara775 grafico [caminho]          gera o SVG do raio-X (padrão: assets/grafico.svg)
  ara775 serve [porta]              raio-X interativo em http://127.0.0.1:7750/
  ara775 --version                  versão
  ara775 --help                     esta ajuda

Formato do JSON: {\"imagem\":\"app:1.0\",\"pacotes\":[{\"nome\":\"openssl\",\"versao\":\"3.0.8\"}]}
`scan` sai com código 1 se houver achado crítico (útil em CI local).
Base fictícia e local: não substitui um scanner com feed real de CVEs.
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1, sem rede nem telemetria.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 775 · Scanner de Containers — inspeção de demonstração");
            print!("{}", relatorio_texto(&relatorio_demo()));
            ExitCode::SUCCESS
        }
        "scan" => scan_cli(&args[1..]),
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico do raio-X escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara775 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn scan_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara775 scan <imagem.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match ler_imagem(&texto) {
        Ok((imagem, pacotes)) => {
            let r = escanear(&imagem, &pacotes);
            if json {
                println!("{}", relatorio_json(&r));
            } else {
                println!("ARA 775 · Scanner de Containers");
                print!("{}", relatorio_texto(&r));
            }
            if r.criticas > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("JSON inválido em {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
