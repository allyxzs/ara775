//! Núcleo do scanner: base fictícia de CVEs, comparação de versões,
//! cruzamento pacote × vulnerabilidade e relatório.

#[derive(Debug, Clone, PartialEq)]
pub struct Pacote {
    pub nome: String,
    pub versao: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Cve {
    pub id: &'static str,
    pub pacote: &'static str,
    /// Versões estritamente abaixo desta estão afetadas.
    pub corrigida: &'static str,
    pub severidade: &'static str,
    pub cvss: f64,
    pub titulo: &'static str,
}

/// Base embutida de vulnerabilidades FICTÍCIAS (prefixo ARA-CVE), só para
/// demonstração local — não é um feed real de CVEs.
pub const BASE: &[Cve] = &[
    Cve { id: "ARA-CVE-2026-001", pacote: "openssl", corrigida: "3.0.13", severidade: "critica", cvss: 9.1, titulo: "verificação de certificado contornável (fictício)" },
    Cve { id: "ARA-CVE-2026-002", pacote: "openssl", corrigida: "3.0.10", severidade: "alta", cvss: 7.5, titulo: "negação de serviço no handshake (fictício)" },
    Cve { id: "ARA-CVE-2026-003", pacote: "curl", corrigida: "8.6.0", severidade: "alta", cvss: 7.8, titulo: "vazamento de credencial em redirect (fictício)" },
    Cve { id: "ARA-CVE-2026-004", pacote: "zlib", corrigida: "1.3.1", severidade: "media", cvss: 5.9, titulo: "estouro de buffer em entrada forjada (fictício)" },
    Cve { id: "ARA-CVE-2026-005", pacote: "libpng", corrigida: "1.6.43", severidade: "media", cvss: 6.2, titulo: "leitura fora dos limites em PNG interlaçado (fictício)" },
    Cve { id: "ARA-CVE-2026-006", pacote: "sqlite", corrigida: "3.45.2", severidade: "alta", cvss: 8.1, titulo: "injeção via nome de tabela forjado (fictício)" },
    Cve { id: "ARA-CVE-2026-007", pacote: "expat", corrigida: "2.6.2", severidade: "media", cvss: 5.5, titulo: "expansão exponencial de entidades XML (fictício)" },
    Cve { id: "ARA-CVE-2026-008", pacote: "busybox", corrigida: "1.36.1", severidade: "baixa", cvss: 3.7, titulo: "permissões frouxas em applet de rede (fictício)" },
    Cve { id: "ARA-CVE-2026-009", pacote: "nghttp2", corrigida: "1.61.0", severidade: "critica", cvss: 9.4, titulo: "exaustão de memória por streams HTTP/2 (fictício)" },
    Cve { id: "ARA-CVE-2026-010", pacote: "musl", corrigida: "1.2.5", severidade: "baixa", cvss: 2.9, titulo: "vazamento de descritor em erro raro (fictício)" },
    Cve { id: "ARA-CVE-2026-011", pacote: "libxml2", corrigida: "2.12.5", severidade: "alta", cvss: 7.1, titulo: "use-after-free em validação XSD (fictício)" },
    Cve { id: "ARA-CVE-2026-012", pacote: "xz", corrigida: "5.4.6", severidade: "critica", cvss: 10.0, titulo: "backdoor em tarball de origem (fictício)" },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub pacote: String,
    pub versao: String,
    pub cve: &'static str,
    pub severidade: &'static str,
    pub cvss: f64,
    pub corrigida: &'static str,
    pub titulo: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub imagem: String,
    pub total_pacotes: usize,
    pub achados: Vec<Achado>,
    pub criticas: usize,
    pub altas: usize,
    pub medias: usize,
    pub baixas: usize,
    /// 100 = mala limpa; desconta por severidade.
    pub score: i32,
    pub veredito: &'static str,
}

/// Compara versões pontuadas numericamente ("3.0.9" < "3.0.13").
/// Sufixos não numéricos são ignorados por segmento.
pub fn comparar_versoes(a: &str, b: &str) -> std::cmp::Ordering {
    let seg = |v: &str| -> Vec<u64> {
        v.split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let (va, vb) = (seg(a), seg(b));
    for i in 0..va.len().max(vb.len()) {
        let (x, y) = (va.get(i).copied().unwrap_or(0), vb.get(i).copied().unwrap_or(0));
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => continue,
            outro => return outro,
        }
    }
    std::cmp::Ordering::Equal
}

fn peso(severidade: &str) -> i32 {
    match severidade {
        "critica" => 25,
        "alta" => 12,
        "media" => 5,
        _ => 2,
    }
}

fn ordem(severidade: &str) -> u8 {
    match severidade {
        "critica" => 0,
        "alta" => 1,
        "media" => 2,
        _ => 3,
    }
}

/// Cruza os pacotes da imagem com a base fictícia.
pub fn escanear(imagem: &str, pacotes: &[Pacote]) -> Relatorio {
    let mut achados: Vec<Achado> = Vec::new();
    for p in pacotes {
        for cve in BASE.iter().filter(|c| c.pacote == p.nome.to_lowercase()) {
            if comparar_versoes(&p.versao, cve.corrigida) == std::cmp::Ordering::Less {
                achados.push(Achado {
                    pacote: p.nome.clone(),
                    versao: p.versao.clone(),
                    cve: cve.id,
                    severidade: cve.severidade,
                    cvss: cve.cvss,
                    corrigida: cve.corrigida,
                    titulo: cve.titulo,
                });
            }
        }
    }
    achados.sort_by(|a, b| {
        ordem(a.severidade)
            .cmp(&ordem(b.severidade))
            .then(b.cvss.partial_cmp(&a.cvss).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.pacote.cmp(&b.pacote))
    });
    let conta = |s: &str| achados.iter().filter(|a| a.severidade == s).count();
    let (criticas, altas, medias, baixas) = (conta("critica"), conta("alta"), conta("media"), conta("baixa"));
    let desconto: i32 = achados.iter().map(|a| peso(a.severidade)).sum();
    let score = (100 - desconto).clamp(0, 100);
    let veredito = if criticas > 0 {
        "mala retida: há item crítico — não embarcar"
    } else if altas > 0 {
        "inspeção manual: corrigir os itens altos antes do embarque"
    } else if !achados.is_empty() {
        "embarque com ressalvas: itens menores na mala"
    } else {
        "mala limpa: pode embarcar"
    };
    Relatorio {
        imagem: imagem.to_string(),
        total_pacotes: pacotes.len(),
        achados,
        criticas,
        altas,
        medias,
        baixas,
        score,
        veredito,
    }
}

/// Lê `{"imagem":"...","pacotes":[{"nome":"...","versao":"..."},...]}`
/// com um parser mínimo (só stdlib), tolerante a espaços e ordem de campos
/// dentro de cada pacote.
pub fn ler_imagem(texto: &str) -> Result<(String, Vec<Pacote>), String> {
    let imagem = campo_apos(texto, "imagem", 0).map(|(v, _)| v).unwrap_or_else(|| "imagem-sem-nome".to_string());
    let mut pacotes = Vec::new();
    let mut pos = 0usize;
    loop {
        let nome = campo_apos(texto, "nome", pos);
        let versao = campo_apos(texto, "versao", pos);
        match (nome, versao) {
            (Some((n, fim_n)), Some((v, fim_v))) => {
                // o par precisa estar próximo (mesmo objeto)
                if fim_n.abs_diff(fim_v) > 200 {
                    return Err("pacote com nome/versao distantes demais — confira o JSON".to_string());
                }
                pacotes.push(Pacote { nome: n, versao: v });
                pos = fim_n.max(fim_v);
            }
            (None, None) => break,
            _ => return Err("cada pacote precisa de \"nome\" e \"versao\"".to_string()),
        }
    }
    if pacotes.is_empty() {
        return Err("nenhum pacote encontrado: esperado {\"imagem\":...,\"pacotes\":[{\"nome\":...,\"versao\":...}]}".to_string());
    }
    Ok((imagem, pacotes))
}

/// Extrai o valor string de `"campo": "..."` a partir de `inicio`;
/// devolve (valor, posição logo após o fechamento).
fn campo_apos(texto: &str, campo: &str, inicio: usize) -> Option<(String, usize)> {
    let chave = format!("\"{campo}\"");
    let pos = texto[inicio..].find(&chave)? + inicio + chave.len();
    let resto = &texto[pos..];
    let resto = resto.trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.char_indices();
    if chars.next()?.1 != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some((i, c)) = it.next() {
        match c {
            '"' => return Some((out, pos + (texto[pos..].len() - resto.len()) + i + 1)),
            '\\' => match it.next()?.1 {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn fmt1(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!("Imagem: {} ({} pacotes na mala)\n", r.imagem, r.total_pacotes));
    s.push_str(&format!(
        "Achados: {} ({} críticas, {} altas, {} médias, {} baixas) · score {}/100\n",
        r.achados.len(), r.criticas, r.altas, r.medias, r.baixas, r.score
    ));
    s.push_str(&format!("Veredito do raio-X: {}\n", r.veredito));
    if r.achados.is_empty() {
        s.push_str("Nenhum item suspeito na tela. Boa viagem!\n");
    } else {
        s.push_str("\nItens destacados na tela (corrija subindo para a versão indicada):\n");
        for a in &r.achados {
            s.push_str(&format!(
                "  [{:<7}] {} {} → {} · {} (CVSS {}) — {}\n",
                a.severidade.to_uppercase(),
                a.pacote,
                a.versao,
                a.corrigida,
                a.cve,
                fmt1(a.cvss),
                a.titulo
            ));
        }
        // correção consolidada: maior versão corrigida por pacote
        let mut pacotes: Vec<&str> = r.achados.iter().map(|a| a.pacote.as_str()).collect();
        pacotes.sort();
        pacotes.dedup();
        s.push_str("\nPlano de correção (uma subida resolve todos os itens do pacote):\n");
        for p in pacotes {
            let alvo = r
                .achados
                .iter()
                .filter(|a| a.pacote == p)
                .max_by(|a, b| comparar_versoes(a.corrigida, b.corrigida))
                .unwrap();
            s.push_str(&format!("  {} {} → {}\n", p, alvo.versao, alvo.corrigida));
        }
    }
    s.push_str("\nBase ARA-CVE-* fictícia e local, só para demonstração — não substitui um scanner com feed real.\n");
    s
}
