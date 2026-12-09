//! ARA 328 — agente de criptografia educacional (CLI).
//! Linguagem principal: Rust.
//!
//! Uso:
//!   ara328                  mostra o demo
//!   ara328 --version        mostra a versão
//!   ara328 demo             mostra o demo
//!   ara328 sha256 <texto>   SHA-256 do texto
//!   ara328 hmac <chave> <texto>  HMAC-SHA256
//!   ara328 rsa              exemplo RSA educacional
//!   ara328 dh               troca Diffie-Hellman
//!   ara328 ecc              curvas elípticas e ECDH
//!   ara328 cesar [texto] [deslocamento]    cifra de César
//!   ara328 vigenere [texto] [chave]        cifra de Vigenère
//!   ara328 base64 <texto>   codifica em Base64
//!   ara328 serve [--port 3280]  sobe o servidor web

use ara328::base64;
use ara328::cifras;
use ara328::dh::{troca_exemplo, ParametrosDh};
use ara328::ecc::Curva;
use ara328::hmac::hmac_sha256_hex;
use ara328::rsa::ChaveRsa;
use ara328::sha256::sha256_hex;
use ara328::web;
use std::process::ExitCode;

const AJUDA: &str = "ARA 328 — A matemática que guarda segredos

Uso:
  ara328                       mostra o demo
  ara328 --version             mostra a versão
  ara328 demo                  mostra o demo
  ara328 sha256 <texto>        SHA-256 do texto
  ara328 hmac <chave> <texto>  HMAC-SHA256
  ara328 rsa                   exemplo RSA educacional
  ara328 dh                    troca Diffie-Hellman
  ara328 ecc                   curvas elípticas e ECDH
  ara328 cesar [texto] [deslocamento]  cifra de César
  ara328 vigenere [texto] [chave]      cifra de Vigenère
  ara328 base64 <texto>        codifica em Base64
  ara328 serve [--port 3280]   sobe o servidor web

Aviso: parâmetros pequenos e didáticos. Não use em produção.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("Erro: {}", mensagem);
            eprintln!("Use 'ara328 --help' para ver o uso.");
            ExitCode::from(2)
        }
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        demo();
        return Ok(());
    }
    match args[0].as_str() {
        "--version" | "-v" => {
            println!("{}", ara328::versao());
            Ok(())
        }
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            Ok(())
        }
        "demo" => {
            demo();
            Ok(())
        }
        "sha256" => {
            let texto = args.get(1).ok_or("falta o texto: uso 'ara328 sha256 <texto>'")?;
            println!("{}", sha256_hex(texto));
            Ok(())
        }
        "hmac" => {
            let chave = args.get(1).ok_or("falta a chave: uso 'ara328 hmac <chave> <texto>'")?;
            let texto = args.get(2).ok_or("falta o texto: uso 'ara328 hmac <chave> <texto>'")?;
            println!("{}", hmac_sha256_hex(chave, texto));
            Ok(())
        }
        "rsa" => {
            let chave = ChaveRsa::exemplo();
            println!("RSA educacional (p=61, q=53)");
            println!("  n = {}, e = {}, d = {}", chave.n, chave.e, chave.d);
            let m = 65u128;
            let c = chave.cifrar(m).unwrap();
            println!("  cifrar 65 ('A') -> {}", c);
            println!("  decifrar {} -> {}", c, chave.decifrar(c).unwrap());
            let s = chave.assinar(72).unwrap();
            println!("  assinar 72 -> {}", s);
            println!("  verificar assinatura: {}", chave.verificar(72, s));
            Ok(())
        }
        "dh" => {
            let params = ParametrosDh::exemplo();
            let (a_pub, b_pub, seg_a, seg_b) = troca_exemplo();
            println!("Diffie-Hellman (p={}, g={})", params.p, params.g);
            println!("  Alice (privado 6)  -> público {}", a_pub);
            println!("  Bob   (privado 15) -> público {}", b_pub);
            println!("  segredo de Alice: {}", seg_a);
            println!("  segredo de Bob:   {}", seg_b);
            println!("  segredos iguais: {}", seg_a == seg_b);
            Ok(())
        }
        "ecc" => {
            let curva = Curva::exemplo();
            let g = Curva::gerador();
            println!("Curva elíptica y² = x³ + 2x + 2 (mod 17)");
            println!("  gerador G = {}", g.texto());
            println!("  2G = {}", curva.multiplicar(2, g).texto());
            println!("  3G = {}", curva.multiplicar(3, g).texto());
            println!("  19G = {} (ordem do gerador)", curva.multiplicar(19, g).texto());
            let (a, b, segredo) = curva.ecdh_exemplo();
            println!("  ECDH: Alice 3G = {}, Bob 5G = {}", a.texto(), b.texto());
            println!("  segredo compartilhado = {}", segredo.texto());
            Ok(())
        }
        "cesar" => {
            let texto = args.get(1).map(|s| s.as_str()).unwrap_or("OLA MUNDO");
            let deslocamento: i32 = args
                .get(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or(3);
            println!("César (deslocamento {})", deslocamento);
            println!("  {:?} -> {:?}", texto, cifras::cesar(texto, deslocamento));
            println!(
                "  volta: {:?}",
                cifras::cesar_decifrar(&cifras::cesar(texto, deslocamento), deslocamento)
            );
            Ok(())
        }
        "vigenere" => {
            let texto = args.get(1).map(|s| s.as_str()).unwrap_or("ATAQUE AO AMANHECER");
            let chave = args.get(2).map(|s| s.as_str()).unwrap_or("CHAVE");
            match cifras::vigenere(texto, chave) {
                Ok(cifrado) => {
                    println!("Vigenère (chave {:?})", chave);
                    println!("  {:?} -> {:?}", texto, cifrado);
                    println!("  volta: {:?}", cifras::vigenere_decifrar(&cifrado, chave).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        "base64" => {
            let texto = args.get(1).ok_or("falta o texto: uso 'ara328 base64 <texto>'")?;
            let codificado = base64::codificar(texto.as_bytes());
            println!("{}", codificado);
            println!(
                "  volta: {}",
                String::from_utf8_lossy(&base64::decodificar(&codificado).unwrap())
            );
            Ok(())
        }
        "serve" => {
            let mut porta: u16 = 3280;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--port" {
                    let valor = args.get(i + 1).ok_or("falta o valor de --port")?;
                    porta = valor
                        .parse()
                        .map_err(|_| "porta inválida: use um número de 1 a 65535".to_string())?;
                    i += 2;
                } else {
                    return Err(format!("opção desconhecida para serve: '{}'", args[i]));
                }
            }
            web::servir(porta).map_err(|e| format!("não consegui subir o servidor: {}", e))?;
            Ok(())
        }
        outro => Err(format!("comando desconhecido: '{}'", outro)),
    }
}

/// Demonstração completa do agente (saída determinística).
pub fn demo() {
    println!("ARA 328 — A matemática que guarda segredos");
    println!("===========================================");
    println!("SHA-256 de \"abc\":");
    println!("  {}", sha256_hex("abc"));
    println!("HMAC-SHA256 (chave \"segredo\", texto \"ola mundo\"):");
    println!("  {}", hmac_sha256_hex("segredo", "ola mundo"));
    let chave = ChaveRsa::exemplo();
    let c = chave.cifrar(65).unwrap();
    println!("RSA educacional (p=61, q=53, n=3233, e=17, d=2753):");
    println!("  cifrar 65 -> {} -> decifrar {}", c, chave.decifrar(c).unwrap());
    println!("  assinar 72 -> {} (verificação: {})", chave.assinar(72).unwrap(), chave.verificar(72, chave.assinar(72).unwrap()));
    let (a_pub, b_pub, seg_a, _seg_b) = troca_exemplo();
    println!("Diffie-Hellman (p=23, g=5):");
    println!("  Alice A={}  Bob B={}  segredo={}", a_pub, b_pub, seg_a);
    let curva = Curva::exemplo();
    let g = Curva::gerador();
    let (_a, _b, segredo) = curva.ecdh_exemplo();
    println!("Curvas elípticas y² = x³ + 2x + 2 (mod 17):");
    println!("  G={}  3G={}  5G={}  segredo ECDH={}", g.texto(), curva.multiplicar(3, g).texto(), curva.multiplicar(5, g).texto(), segredo.texto());
    println!("César \"OLA MUNDO\" +3 = \"{}\"", cifras::cesar("OLA MUNDO", 3));
    println!(
        "Vigenère \"ATAQUE AO AMANHECER\" (chave CHAVE) = \"{}\"",
        cifras::vigenere("ATAQUE AO AMANHECER", "CHAVE").unwrap()
    );
    println!("Base64 \"Ola, ARA 328!\" = \"{}\"", base64::codificar("Ola, ARA 328!".as_bytes()));
    println!("Aviso: parâmetros pequenos e didáticos — não use em produção.");
    println!("Servidor web: ara328 serve --port 3280");
}
