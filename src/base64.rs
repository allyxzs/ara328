//! Base64 (RFC 4648), sem crates externos.

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Codifica bytes em Base64 (com `=` de preenchimento).
pub fn codificar(dados: &[u8]) -> String {
    let mut saida = String::new();
    for grupo in dados.chunks(3) {
        let b0 = grupo[0] as u32;
        let b1 = *grupo.get(1).unwrap_or(&0) as u32;
        let b2 = *grupo.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        saida.push(ALFABETO[((n >> 18) & 63) as usize] as char);
        saida.push(ALFABETO[((n >> 12) & 63) as usize] as char);
        if grupo.len() > 1 {
            saida.push(ALFABETO[((n >> 6) & 63) as usize] as char);
        } else {
            saida.push('=');
        }
        if grupo.len() > 2 {
            saida.push(ALFABETO[(n & 63) as usize] as char);
        } else {
            saida.push('=');
        }
    }
    saida
}

/// Decodifica Base64. Erro se houver caractere inválido ou tamanho errado.
pub fn decodificar(texto: &str) -> Result<Vec<u8>, String> {
    let limpo: Vec<u8> = texto.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if limpo.len() % 4 != 0 {
        return Err("Base64 com tamanho inválido (não é múltiplo de 4)".to_string());
    }
    let mut saida = Vec::new();
    for grupo in limpo.chunks(4) {
        let mut valores = [0u8; 4];
        let mut preenchimento = 0usize;
        for (i, &c) in grupo.iter().enumerate() {
            if c == b'=' {
                preenchimento += 1;
                valores[i] = 0;
            } else {
                if preenchimento > 0 {
                    return Err("Base64 com '=' fora do final".to_string());
                }
                valores[i] = match c {
                    b'A'..=b'Z' => c - b'A',
                    b'a'..=b'z' => c - b'a' + 26,
                    b'0'..=b'9' => c - b'0' + 52,
                    b'+' => 62,
                    b'/' => 63,
                    _ => return Err(format!("caractere Base64 inválido: '{}'", c as char)),
                };
            }
        }
        if preenchimento > 2 {
            return Err("Base64 com preenchimento inválido".to_string());
        }
        let n = ((valores[0] as u32) << 18)
            | ((valores[1] as u32) << 12)
            | ((valores[2] as u32) << 6)
            | (valores[3] as u32);
        saida.push((n >> 16) as u8);
        if preenchimento < 2 {
            saida.push((n >> 8) as u8);
        }
        if preenchimento < 1 {
            saida.push(n as u8);
        }
    }
    Ok(saida)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vetores_rfc4648() {
        assert_eq!(codificar(b""), "");
        assert_eq!(codificar(b"f"), "Zg==");
        assert_eq!(codificar(b"fo"), "Zm8=");
        assert_eq!(codificar(b"foo"), "Zm9v");
        assert_eq!(codificar(b"foob"), "Zm9vYg==");
        assert_eq!(codificar(b"fooba"), "Zm9vYmE=");
        assert_eq!(codificar(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn exemplos_do_demo() {
        assert_eq!(codificar(b"Man"), "TWFu");
        assert_eq!(codificar("Ola, ARA 328!".as_bytes()), "T2xhLCBBUkEgMzI4IQ==");
    }

    #[test]
    fn decodificar_vetores() {
        assert_eq!(decodificar("Zm9vYmFy").unwrap(), b"foobar");
        assert_eq!(decodificar("TWFu").unwrap(), b"Man");
        assert_eq!(decodificar("").unwrap(), Vec::<u8>::new());
        assert_eq!(decodificar("Zg==").unwrap(), b"f");
    }

    #[test]
    fn ida_e_volta() {
        for texto in ["", "a", "ab", "abc", "Ola, mundo!", "1234567890", "àéîõü"] {
            let cod = codificar(texto.as_bytes());
            assert_eq!(decodificar(&cod).unwrap(), texto.as_bytes());
        }
    }

    #[test]
    fn bytes_binarios_ida_e_volta() {
        let dados: Vec<u8> = (0u8..=255).collect();
        let cod = codificar(&dados);
        assert_eq!(decodificar(&cod).unwrap(), dados);
    }

    #[test]
    fn decodificar_invalido() {
        assert!(decodificar("Zm9v").is_ok());
        assert!(decodificar("Zg").is_err()); // tamanho não múltiplo de 4
        assert!(decodificar("Zm!v").is_err()); // caractere inválido
        assert!(decodificar("Z===").is_err()); // preenchimento demais
        assert!(decodificar("=Zm9").is_err()); // '=' fora do final
    }

    #[test]
    fn ignora_espacos_em_branco() {
        assert_eq!(decodificar("Zm9v\nYmFy").unwrap(), b"foobar");
    }
}
