# ARA 775 · Scanner de Containers

![demo do raio-X de bagagem](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo do ARA 775: mala no raio-X com item circulado">

> **A mala passa pelo raio-X antes de embarcar: pacote vulnerável aparece circulado na tela.**

Scanner local de vulnerabilidades em imagens de container: você entrega o
JSON de pacotes da imagem, ele cruza com a base embutida, classifica por
severidade, mostra a versão corrigida e monta o plano de correção. A
interface é o **raio-X de bagagem de mão** — mala na esteira de roletes,
tela escura azul-esverdeada, feixe varrendo e itens suspeitos circulados
em vermelho e laranja com etiqueta.

> ⚠️ **Ressalva honesta:** a base `ARA-CVE-*` é **fictícia e local**, feita
> para demonstração. Não substitui um scanner com feed real de CVEs
> (Trivy, Grype etc.) nem decide sozinho se uma imagem pode ir a produção.

## O que faz

- Cruza cada pacote da imagem com a base fictícia embutida (12 entradas:
  openssl, curl, zlib, libpng, sqlite, expat, busybox, nghttp2, musl,
  libxml2, xz…), comparando versões numericamente (`3.0.9 < 3.0.13`).
- Classifica achados em **crítica / alta / média / baixa** com CVSS fictício,
  ordena do pior para o menor e calcula um **score 0–100** da mala.
- Veredito de embarque: mala limpa, com ressalvas, inspeção manual ou retida.
- **Plano de correção consolidado**: uma subida de versão por pacote resolve
  todos os itens dele (ex.: openssl 3.0.8 → 3.0.13 fecha 2 achados).
- CLI com código de saída 1 quando há achado crítico (útil em CI local),
  API JSON e página interativa — tudo **só em 127.0.0.1:7750**, sem rede,
  sem CDN, sem telemetria. Rust só com a biblioteca padrão, zero crates.

## Demo conferida

```text
$ ./bin/ara775 demo
ARA 775 · Scanner de Containers — inspeção de demonstração
Imagem: loja/api:1.4.2 (fictícia) (10 pacotes na mala)
Achados: 7 (2 críticas, 2 altas, 2 médias, 1 baixas) · score 14/100
Veredito do raio-X: mala retida: há item crítico — não embarcar

Itens destacados na tela (corrija subindo para a versão indicada):
  [CRITICA] nghttp2 1.59.0 → 1.61.0 · ARA-CVE-2026-009 (CVSS 9,4) — exaustão de memória por streams HTTP/2 (fictício)
  [CRITICA] openssl 3.0.8 → 3.0.13 · ARA-CVE-2026-001 (CVSS 9,1) — verificação de certificado contornável (fictício)
  [ALTA   ] curl 8.5.0 → 8.6.0 · ARA-CVE-2026-003 (CVSS 7,8) — vazamento de credencial em redirect (fictício)
  [ALTA   ] openssl 3.0.8 → 3.0.10 · ARA-CVE-2026-002 (CVSS 7,5) — negação de serviço no handshake (fictício)
  [MEDIA  ] libpng 1.6.40 → 1.6.43 · ARA-CVE-2026-005 (CVSS 6,2) — leitura fora dos limites em PNG interlaçado (fictício)
  [MEDIA  ] expat 2.5.0 → 2.6.2 · ARA-CVE-2026-007 (CVSS 5,5) — expansão exponencial de entidades XML (fictício)
  [BAIXA  ] busybox 1.36.0 → 1.36.1 · ARA-CVE-2026-008 (CVSS 3,7) — permissões frouxas em applet de rede (fictício)

Plano de correção (uma subida resolve todos os itens do pacote):
  busybox 1.36.0 → 1.36.1
  curl 8.5.0 → 8.6.0
  expat 2.5.0 → 2.6.2
  libpng 1.6.40 → 1.6.43
  nghttp2 1.59.0 → 1.61.0
  openssl 3.0.8 → 3.0.13
```


![print da cabine de raio-X](assets/print.png)

![gráfico de severidades](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo) instalado. Nenhuma crate é baixada.

```bash
./bin/ara775 demo                        # imagem de demonstração embutida
./bin/ara775 scan exemplo/imagem.json    # escaneia o seu JSON de pacotes
./bin/ara775 scan exemplo/imagem.json --json
./bin/ara775 grafico assets/grafico.svg  # regenera o gráfico (determinístico)
./bin/ara775 serve                       # raio-X em http://127.0.0.1:7750/
make check                               # testes + gráfico byte a byte + demo + scan
```

Formato do JSON de entrada:

```json
{"imagem": "app:1.0", "pacotes": [{"nome": "openssl", "versao": "3.0.8"}]}
```

## API local

| Rota | Método | Resposta |
|---|---|---|
| `/api/health` | GET | `{"ok":true,"agente":"ara775","nome":"Scanner de Containers","porta":7750}` |
| `/api/demo` | GET | relatório da imagem de demonstração em JSON |
| `/api/scan` | POST | corpo = JSON da imagem; devolve o relatório (400 se inválido) |
| `/` | GET | página do raio-X |

## Testes

```bash
cargo test   # 7 testes: versões, demo determinística, JSON, gráfico e rotas
```

## Privacidade

100% local e privado: o servidor escuta apenas em `127.0.0.1:7750`, nada é
enviado para a nuvem, não há contas, CDN nem telemetria. Os dados de
demonstração são fictícios e fixos.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
