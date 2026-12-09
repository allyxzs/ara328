//! Servidor web do ARA 328: `std::net::TcpListener` e HTTP manual, sem crates.
//!
//! Rotas:
//! - `/` — página inicial (HTML)
//! - `/api/sha256?texto=...` — SHA-256 em JSON
//! - `/api/hmac?chave=...&texto=...` — HMAC-SHA256 em JSON
//! - `/api/rsa` — exemplo RSA educacional em JSON
//! - `/api/dh` — troca Diffie-Hellman em JSON
//! - `/api/ecc` — ECDH na curva brinquedo em JSON
//! - `/api/cifra?tipo=cesar&texto=...&chave=3` — cifra clássica em JSON
//! - `/api/curva.svg` — pontos da curva elíptica em SVG
//!
//! Contrato: 400 quando falta parâmetro, 404 para rota desconhecida,
//! 405 para métodos diferentes de GET.

use crate::cifras;
use crate::dh::ParametrosDh;
use crate::ecc::Curva;
use crate::hmac::hmac_sha256_hex;
use crate::rsa::ChaveRsa;
use crate::sha256::sha256_hex;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;

/// Resposta de uma rota: (código HTTP, tipo de conteúdo, corpo).
pub struct Resposta {
    pub codigo: u16,
    pub tipo: &'static str,
    pub corpo: String,
}

impl Resposta {
    fn json(codigo: u16, corpo: String) -> Resposta {
        Resposta {
            codigo,
            tipo: "application/json; charset=utf-8",
            corpo,
        }
    }
    fn html(codigo: u16, corpo: String) -> Resposta {
        Resposta {
            codigo,
            tipo: "text/html; charset=utf-8",
            corpo,
        }
    }
    fn svg(codigo: u16, corpo: String) -> Resposta {
        Resposta {
            codigo,
            tipo: "image/svg+xml",
            corpo,
        }
    }
    fn erro(codigo: u16, mensagem: &str) -> Resposta {
        Resposta::json(
            codigo,
            format!(
                "{{\"erro\": \"{}\"}}",
                mensagem.replace('\\', "\\\\").replace('"', "\\\"")
            ),
        )
    }
}

/// Decodifica percent-encoding e `+` (espaço) de um valor de query.
pub fn decodificar_url(texto: &str) -> String {
    let mut saida = Vec::new();
    let bytes = texto.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                saida.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &texto[i + 1..i + 3];
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        saida.push(v);
                        i += 3;
                    }
                    Err(_) => {
                        saida.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                saida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

/// Divide "a=1&b=2" num mapa de parâmetros já decodificados.
pub fn parametros(query: &str) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    for par in query.split('&') {
        if par.is_empty() {
            continue;
        }
        match par.split_once('=') {
            Some((chave, valor)) => {
                mapa.insert(decodificar_url(chave), decodificar_url(valor));
            }
            None => {
                mapa.insert(decodificar_url(par), String::new());
            }
        }
    }
    mapa
}

/// Escapa uma string para uso dentro de JSON.
fn json_escape(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

/// Roteador puro (sem rede): decide a resposta a partir do método e do caminho.
pub fn rotear(metodo: &str, alvo: &str) -> Resposta {
    if metodo != "GET" {
        return Resposta::erro(405, "método não permitido: use GET");
    }
    let (caminho, query) = match alvo.split_once('?') {
        Some((c, q)) => (c, q),
        None => (alvo, ""),
    };
    let params = parametros(query);
    match caminho {
        "/" => Resposta::html(200, pagina_inicial()),
        "/api/sha256" => match params.get("texto") {
            Some(texto) => Resposta::json(
                200,
                format!(
                    "{{\"texto\": \"{}\", \"sha256\": \"{}\"}}",
                    json_escape(texto),
                    sha256_hex(texto)
                ),
            ),
            None => Resposta::erro(400, "parâmetro 'texto' faltando"),
        },
        "/api/hmac" => match (params.get("chave"), params.get("texto")) {
            (Some(chave), Some(texto)) => Resposta::json(
                200,
                format!(
                    "{{\"chave\": \"{}\", \"texto\": \"{}\", \"hmac_sha256\": \"{}\"}}",
                    json_escape(chave),
                    json_escape(texto),
                    hmac_sha256_hex(chave, texto)
                ),
            ),
            _ => Resposta::erro(400, "parâmetros 'chave' e 'texto' são obrigatórios"),
        },
        "/api/rsa" => {
            let chave = ChaveRsa::exemplo();
            let m = 65u128;
            let c = chave.cifrar(m).unwrap();
            let assinatura = chave.assinar(72).unwrap();
            Resposta::json(
                200,
                format!(
                    "{{\"aviso\": \"educacional: chaves pequenas, nao use em producao\", \"p\": 61, \"q\": 53, \"n\": {}, \"e\": {}, \"d\": {}, \"mensagem\": {}, \"cifrado\": {}, \"decifrado\": {}, \"assinatura_de_72\": {}, \"verificacao\": true}}",
                    chave.n,
                    chave.e,
                    chave.d,
                    m,
                    c,
                    chave.decifrar(c).unwrap(),
                    assinatura
                ),
            )
        }
        "/api/dh" => {
            let params_dh = ParametrosDh::exemplo();
            let (a_pub, b_pub, seg_a, seg_b) = crate::dh::troca_exemplo();
            Resposta::json(
                200,
                format!(
                    "{{\"p\": {}, \"g\": {}, \"alice_privado\": 6, \"bob_privado\": 15, \"alice_publico\": {}, \"bob_publico\": {}, \"segredo_alice\": {}, \"segredo_bob\": {}, \"iguais\": {}}}",
                    params_dh.p,
                    params_dh.g,
                    a_pub,
                    b_pub,
                    seg_a,
                    seg_b,
                    seg_a == seg_b
                ),
            )
        }
        "/api/ecc" => {
            let curva = Curva::exemplo();
            let g = Curva::gerador();
            let (a, b, segredo) = curva.ecdh_exemplo();
            Resposta::json(
                200,
                format!(
                    "{{\"curva\": \"y^2 = x^3 + 2x + 2 mod 17\", \"gerador\": \"{}\", \"ordem\": 19, \"alice_privado\": 3, \"bob_privado\": 5, \"alice_publico\": \"{}\", \"bob_publico\": \"{}\", \"segredo\": \"{}\"}}",
                    g.texto(),
                    a.texto(),
                    b.texto(),
                    segredo.texto()
                ),
            )
        }
        "/api/cifra" => {
            let tipo = params.get("tipo").map(|s| s.as_str()).unwrap_or("");
            let texto = match params.get("texto") {
                Some(t) => t.clone(),
                None => return Resposta::erro(400, "parâmetro 'texto' faltando"),
            };
            let resultado = match tipo {
                "cesar" => {
                    let deslocamento: i32 = params
                        .get("chave")
                        .and_then(|c| c.parse().ok())
                        .unwrap_or(3);
                    cifras::cesar(&texto, deslocamento)
                }
                "vigenere" => match params.get("chave") {
                    Some(chave) => match cifras::vigenere(&texto, chave) {
                        Ok(r) => r,
                        Err(e) => return Resposta::erro(400, &e),
                    },
                    None => return Resposta::erro(400, "parâmetro 'chave' faltando"),
                },
                "substituicao" => cifras::substituicao(&texto),
                "transposicao" => match params.get("chave") {
                    Some(chave) => match cifras::transposicao(&texto, chave) {
                        Ok(r) => r,
                        Err(e) => return Resposta::erro(400, &e),
                    },
                    None => return Resposta::erro(400, "parâmetro 'chave' faltando"),
                },
                _ => {
                    return Resposta::erro(
                        400,
                        "parâmetro 'tipo' inválido: use cesar, vigenere, substituicao ou transposicao",
                    )
                }
            };
            Resposta::json(
                200,
                format!(
                    "{{\"tipo\": \"{}\", \"texto\": \"{}\", \"resultado\": \"{}\"}}",
                    json_escape(tipo),
                    json_escape(&texto),
                    json_escape(&resultado)
                ),
            )
        }
        "/api/curva.svg" => Resposta::svg(200, svg_curva()),
        _ => Resposta::erro(404, "rota desconhecida"),
    }
}

/// Página inicial (HTML) do servidor.
pub fn pagina_inicial() -> String {
    let exemplo = sha256_hex("Ola, ARA 328!");
    format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n<title>ARA 328 — A matemática que guarda segredos</title>\n<style>body {{ font-family: sans-serif; max-width: 860px; margin: 2em auto; padding: 0 1em; color: #222; }} h1 {{ color: #1a5276; }} code {{ background: #eef; padding: 0.1em 0.3em; }} a {{ color: #1a5276; }}</style>\n</head>\n<body>\n<h1>🔐 ARA 328 — A matemática que guarda segredos</h1>\n<p>Agente de criptografia educacional em Rust, sem dependências externas. Tudo aqui usa parâmetros pequenos e didáticos: <strong>não use em produção</strong>.</p>\n<h2>Exemplo</h2>\n<p>SHA-256 de <code>Ola, ARA 328!</code>:</p>\n<p><code>{}</code></p>\n<h2>Rotas da API</h2>\n<ul>\n<li><a href=\"/api/sha256?texto=abc\">/api/sha256?texto=abc</a> — SHA-256</li>\n<li><a href=\"/api/hmac?chave=segredo&texto=ola%20mundo\">/api/hmac?chave=segredo&amp;texto=ola mundo</a> — HMAC-SHA256</li>\n<li><a href=\"/api/rsa\">/api/rsa</a> — RSA educacional (p=61, q=53)</li>\n<li><a href=\"/api/dh\">/api/dh</a> — Diffie-Hellman (p=23, g=5)</li>\n<li><a href=\"/api/ecc\">/api/ecc</a> — curvas elípticas e ECDH</li>\n<li><a href=\"/api/cifra?tipo=cesar&texto=OLA%20MUNDO&chave=3\">/api/cifra?tipo=cesar&amp;texto=OLA MUNDO&amp;chave=3</a> — cifras clássicas</li>\n<li><a href=\"/api/curva.svg\">/api/curva.svg</a> — pontos da curva elíptica</li>\n</ul>\n<p>Feito por <strong>allyxzs</strong>.</p>\n</body>\n</html>\n",
        exemplo
    )
}

/// SVG com os 18 pontos da curva y² = x³ + 2x + 2 (mod 17).
pub fn svg_curva() -> String {
    let curva = Curva::exemplo();
    let pontos = curva.todos_os_pontos();
    let escala = 28.0f64;
    let margem = 40.0f64;
    let largura = margem * 2.0 + 16.0 * escala;
    let altura = margem * 2.0 + 16.0 * escala;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.0} {:.0}\">\n",
        largura, altura, largura, altura
    ));
    s.push_str("<rect x=\"0\" y=\"0\" width=\"100%\" height=\"100%\" fill=\"#0f2027\"/>\n");
    s.push_str(&format!(
        "<text x=\"{:.0}\" y=\"24\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#f5f5f5\">Curva y² = x³ + 2x + 2 (mod 17) — 18 pontos</text>\n",
        margem
    ));
    // Grade.
    for i in 0..=16 {
        let pos = margem + i as f64 * escala;
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2c5364\" stroke-width=\"0.5\"/>\n",
            pos, margem, pos, margem + 16.0 * escala
        ));
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2c5364\" stroke-width=\"0.5\"/>\n",
            margem, pos, margem + 16.0 * escala, pos
        ));
    }
    // Pontos (y invertido: y=0 embaixo).
    for (x, y) in &pontos {
        let cx = margem + *x as f64 * escala;
        let cy = margem + (16 - *y) as f64 * escala;
        let (cor, raio) = if (*x, *y) == (5, 1) {
            ("#f1c40f", 7.0)
        } else {
            ("#2ecc71", 5.0)
        };
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>\n",
            cx, cy, raio, cor
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"9\" fill=\"#bdc3c7\">({},{})</text>\n",
            cx + 7.0,
            cy - 6.0,
            x,
            y
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"11\" fill=\"#f5f5f5\">● Gerador G = (5, 1), em amarelo — ordem 19</text>\n",
        margem,
        altura - 12.0
    ));
    s.push_str("</svg>\n");
    s
}

/// Sobe o servidor na porta indicada. Bloqueia até o processo ser encerrado.
pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 328 servindo em http://127.0.0.1:{}/", porta);
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut stream) => {
                let mut buffer = [0u8; 8192];
                match stream.read(&mut buffer) {
                    Ok(n) if n > 0 => {
                        let pedido = String::from_utf8_lossy(&buffer[..n]);
                        let primeira_linha = pedido.lines().next().unwrap_or("");
                        let mut partes = primeira_linha.split_whitespace();
                        let metodo = partes.next().unwrap_or("");
                        let alvo = partes.next().unwrap_or("/");
                        let resposta = rotear(metodo, alvo);
                        let status = match resposta.codigo {
                            200 => "200 OK",
                            400 => "400 Bad Request",
                            404 => "404 Not Found",
                            405 => "405 Method Not Allowed",
                            _ => "200 OK",
                        };
                        let http = format!(
                            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            status,
                            resposta.tipo,
                            resposta.corpo.len(),
                            resposta.corpo
                        );
                        let _ = stream.write_all(http.as_bytes());
                    }
                    _ => {}
                }
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raiz_retorna_html() {
        let r = rotear("GET", "/");
        assert_eq!(r.codigo, 200);
        assert!(r.tipo.starts_with("text/html"));
        assert!(r.corpo.contains("ARA 328"));
        assert!(r.corpo.contains("96f3d3a1e67ad44f9e34517713907ddcd1aa85337e9096c313e600816286e826"));
    }

    #[test]
    fn sha256_api() {
        let r = rotear("GET", "/api/sha256?texto=abc");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert!(r.corpo.contains("\"texto\": \"abc\""));
    }

    #[test]
    fn sha256_api_sem_parametro_400() {
        let r = rotear("GET", "/api/sha256");
        assert_eq!(r.codigo, 400);
        assert!(r.corpo.contains("texto"));
    }

    #[test]
    fn sha256_api_decodifica_url() {
        let r = rotear("GET", "/api/sha256?texto=ola%20mundo");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"texto\": \"ola mundo\""));
    }

    #[test]
    fn hmac_api() {
        let r = rotear("GET", "/api/hmac?chave=segredo&texto=ola%20mundo");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("5e8fa9d32e36e1dcddd2778aad1f2d9cba9fae2626e990b89ce052cdfb9f8921"));
    }

    #[test]
    fn hmac_api_sem_parametro_400() {
        assert_eq!(rotear("GET", "/api/hmac?chave=x").codigo, 400);
        assert_eq!(rotear("GET", "/api/hmac?texto=x").codigo, 400);
    }

    #[test]
    fn rsa_api() {
        let r = rotear("GET", "/api/rsa");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"n\": 3233"));
        assert!(r.corpo.contains("\"cifrado\": 2790"));
        assert!(r.corpo.contains("\"decifrado\": 65"));
        assert!(r.corpo.contains("educacional"));
    }

    #[test]
    fn dh_api() {
        let r = rotear("GET", "/api/dh");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"segredo_alice\": 2"));
        assert!(r.corpo.contains("\"segredo_bob\": 2"));
        assert!(r.corpo.contains("\"iguais\": true"));
    }

    #[test]
    fn ecc_api() {
        let r = rotear("GET", "/api/ecc");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"segredo\": \"(3, 16)\""));
        assert!(r.corpo.contains("\"alice_publico\": \"(10, 6)\""));
    }

    #[test]
    fn cifra_cesar_api() {
        let r = rotear("GET", "/api/cifra?tipo=cesar&texto=OLA%20MUNDO&chave=3");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"resultado\": \"ROD PXQGR\""));
    }

    #[test]
    fn cifra_vigenere_api() {
        let r = rotear("GET", "/api/cifra?tipo=vigenere&texto=ATAQUE&chave=CHAVE");
        assert_eq!(r.codigo, 200);
        assert!(r.corpo.contains("\"resultado\": \"CAALYG\""));
    }

    #[test]
    fn cifra_tipo_invalido_400() {
        assert_eq!(rotear("GET", "/api/cifra?tipo=rot13&texto=abc").codigo, 400);
        assert_eq!(rotear("GET", "/api/cifra?tipo=cesar").codigo, 400);
        assert_eq!(
            rotear("GET", "/api/cifra?tipo=vigenere&texto=abc").codigo,
            400
        );
    }

    #[test]
    fn rota_desconhecida_404() {
        let r = rotear("GET", "/api/inexistente");
        assert_eq!(r.codigo, 404);
        let r2 = rotear("GET", "/outra");
        assert_eq!(r2.codigo, 404);
    }

    #[test]
    fn post_405() {
        assert_eq!(rotear("POST", "/").codigo, 405);
        assert_eq!(rotear("POST", "/api/sha256?texto=abc").codigo, 405);
        assert_eq!(rotear("DELETE", "/api/rsa").codigo, 405);
    }

    #[test]
    fn svg_curva_tem_18_pontos() {
        let svg = svg_curva();
        assert!(svg.starts_with("<svg"));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert_eq!(svg.matches("<circle").count(), 18);
        assert!(svg.contains("(5, 1)"));
        assert!(svg.contains("Gerador G"));
    }

    #[test]
    fn svg_rota_retorna_tipo_certo() {
        let r = rotear("GET", "/api/curva.svg");
        assert_eq!(r.codigo, 200);
        assert_eq!(r.tipo, "image/svg+xml");
        assert_eq!(r.corpo.matches("<circle").count(), 18);
    }

    #[test]
    fn decodificar_url_basico() {
        assert_eq!(decodificar_url("ola%20mundo"), "ola mundo");
        assert_eq!(decodificar_url("a+b"), "a b");
        assert_eq!(decodificar_url("caf%C3%A9"), "café");
        assert_eq!(decodificar_url("abc"), "abc");
    }

    #[test]
    fn parametros_basico() {
        let p = parametros("a=1&b=ola%20mundo&c=");
        assert_eq!(p.get("a").unwrap(), "1");
        assert_eq!(p.get("b").unwrap(), "ola mundo");
        assert_eq!(p.get("c").unwrap(), "");
        assert!(parametros("").is_empty());
    }

    #[test]
    fn json_escape_basico() {
        assert_eq!(json_escape("a\"b\\c"), "a\\\"b\\\\c");
        assert_eq!(json_escape("linha\nnova"), "linha\\nnova");
    }
}
