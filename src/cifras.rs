//! Cifras clássicas: César, Vigenère, substituição, transposição colunar
//! e análise de frequência. Todas operam sobre letras A–Z (maiúsculas e
//! minúsculas) e preservam os demais caracteres.
//!
//! ⚠️ Cifras históricas e didáticas — não protegem nada de verdade.

/// Desloca cada letra de `deslocamento` posições no alfabeto (César).
/// Deslocamentos negativos ou maiores que 26 funcionam (módulo 26).
pub fn cesar(texto: &str, deslocamento: i32) -> String {
    let d = deslocamento.rem_euclid(26) as u8;
    texto
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
                let pos = c as u8 - base;
                (base + (pos + d) % 26) as char
            } else {
                c
            }
        })
        .collect()
}

/// Desfaz a cifra de César.
pub fn cesar_decifrar(texto: &str, deslocamento: i32) -> String {
    cesar(texto, -deslocamento)
}

/// Cifra de Vigenère com a `chave` (só letras; maiúsculas/minúsculas ignoradas).
/// Devolve `Err` se a chave for vazia ou não tiver letras.
pub fn vigenere(texto: &str, chave: &str) -> Result<String, String> {
    vigenere_com(texto, chave, false)
}

/// Desfaz a cifra de Vigenère.
pub fn vigenere_decifrar(texto: &str, chave: &str) -> Result<String, String> {
    vigenere_com(texto, chave, true)
}

fn vigenere_com(texto: &str, chave: &str, decifrar: bool) -> Result<String, String> {
    let chaves: Vec<u8> = chave
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| (c.to_ascii_uppercase() as u8) - b'A')
        .collect();
    if chaves.is_empty() {
        return Err("a chave de Vigenère precisa ter ao menos uma letra".to_string());
    }
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0usize;
    for c in texto.chars() {
        if c.is_ascii_alphabetic() {
            let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
            let pos = c as u8 - base;
            let d = chaves[i % chaves.len()];
            let nova = if decifrar {
                (pos + 26 - d) % 26
            } else {
                (pos + d) % 26
            };
            saida.push((base + nova) as char);
            i += 1;
        } else {
            saida.push(c);
        }
    }
    Ok(saida)
}

/// Alfabeto de substituição fixo (derivado da palavra-chave "CRIPT OGRA FIA").
pub const ALFABETO_SUBSTITUICAO: &str = "QWERTYUIOPASDFGHJKLZXCVBNM";

/// Cifra de substituição monoalfabética com o alfabeto fixo.
pub fn substituicao(texto: &str) -> String {
    substituir(texto, ALFABETO_SUBSTITUICAO, false)
}

/// Desfaz a substituição.
pub fn substituicao_decifrar(texto: &str) -> String {
    substituir(texto, ALFABETO_SUBSTITUICAO, true)
}

fn substituir(texto: &str, alfabeto: &str, decifrar: bool) -> String {
    let normal = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mapa: Vec<char> = alfabeto.chars().collect();
    texto
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let maiuscula = c.is_ascii_uppercase();
                let letra = c.to_ascii_uppercase();
                let (de, para): (Vec<char>, Vec<char>) = if decifrar {
                    (mapa.clone(), normal.chars().collect())
                } else {
                    (normal.chars().collect(), mapa.clone())
                };
                match de.iter().position(|&x| x == letra) {
                    Some(idx) => {
                        let achada = para[idx];
                        if maiuscula {
                            achada
                        } else {
                            achada.to_ascii_lowercase()
                        }
                    }
                    None => c,
                }
            } else {
                c
            }
        })
        .collect()
}

/// Transposição colunar com a palavra `chave` (a ordem das colunas segue a
/// ordem alfabética das letras da chave). Espaços são preservados no texto.
pub fn transposicao(texto: &str, chave: &str) -> Result<String, String> {
    let cols = chave.chars().count();
    if cols == 0 {
        return Err("a chave de transposição não pode ser vazia".to_string());
    }
    let letras: Vec<char> = texto.chars().collect();
    let mut ordem: Vec<usize> = (0..cols).collect();
    let chaves: Vec<char> = chave.chars().collect();
    ordem.sort_by_key(|&i| (chaves[i], i));
    let mut saida = String::new();
    for &col in &ordem {
        let mut i = col;
        while i < letras.len() {
            saida.push(letras[i]);
            i += cols;
        }
    }
    Ok(saida)
}

/// Desfaz a transposição colunar.
pub fn transposicao_decifrar(texto: &str, chave: &str) -> Result<String, String> {
    let cols = chave.chars().count();
    if cols == 0 {
        return Err("a chave de transposição não pode ser vazia".to_string());
    }
    let n = texto.chars().count();
    let linhas = n.div_ceil(cols);
    let resto = n % cols; // colunas com uma letra a menos (0 = todas cheias)
    let chaves: Vec<char> = chave.chars().collect();
    let mut ordem: Vec<usize> = (0..cols).collect();
    ordem.sort_by_key(|&i| (chaves[i], i));
    // Tamanho de cada coluna na ordem original.
    let mut tamanhos = vec![linhas; cols];
    if resto != 0 {
        for c in resto..cols {
            tamanhos[c] = linhas - 1;
        }
    }
    // Reparte o texto cifrado entre as colunas, na ordem da chave.
    let cifrado: Vec<char> = texto.chars().collect();
    let mut colunas: Vec<Vec<char>> = vec![Vec::new(); cols];
    let mut pos = 0usize;
    for &col in &ordem {
        let t = tamanhos[col];
        colunas[col] = cifrado[pos..pos + t].to_vec();
        pos += t;
    }
    // Lê linha por linha.
    let mut saida = String::new();
    for linha in 0..linhas {
        for col in 0..cols {
            if linha < colunas[col].len() {
                saida.push(colunas[col][linha]);
            }
        }
    }
    Ok(saida)
}

/// Frequência de cada letra A–Z em `texto`, em ordem decrescente de contagem.
/// Devolve pares (letra, contagem, porcentagem sobre o total de letras).
pub fn frequencia(texto: &str) -> Vec<(char, usize, f64)> {
    let mut contagem = [0usize; 26];
    let mut total = 0usize;
    for c in texto.chars() {
        if c.is_ascii_alphabetic() {
            contagem[(c.to_ascii_uppercase() as u8 - b'A') as usize] += 1;
            total += 1;
        }
    }
    let mut pares: Vec<(char, usize, f64)> = contagem
        .iter()
        .enumerate()
        .filter(|(_, &n)| n > 0)
        .map(|(i, &n)| {
            (
                (b'A' + i as u8) as char,
                n,
                if total > 0 { n as f64 * 100.0 / total as f64 } else { 0.0 },
            )
        })
        .collect();
    pares.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cesar_exemplo() {
        assert_eq!(cesar("OLA MUNDO", 3), "ROD PXQGR");
        assert_eq!(cesar_decifrar("ROD PXQGR", 3), "OLA MUNDO");
    }

    #[test]
    fn cesar_preserva_caixa_e_pontuacao() {
        assert_eq!(cesar("Ola, Mundo!", 1), "Pmb, Nvoep!");
        assert_eq!(cesar("xyz XYZ", 3), "abc ABC");
    }

    #[test]
    fn cesar_deslocamento_qualquer() {
        assert_eq!(cesar("ABC", 0), "ABC");
        assert_eq!(cesar("ABC", 26), "ABC");
        assert_eq!(cesar("ABC", 29), "DEF");
        assert_eq!(cesar("ABC", -1), "ZAB");
        assert_eq!(cesar("ABC", -27), "ZAB");
    }

    #[test]
    fn cesar_ida_e_volta() {
        for d in [-25, -3, 0, 1, 7, 13, 25] {
            let texto = "A criptografia guarda segredos!";
            assert_eq!(cesar_decifrar(&cesar(texto, d), d), texto);
        }
    }

    #[test]
    fn vigenere_exemplo() {
        assert_eq!(
            vigenere("ATAQUE AO AMANHECER", "CHAVE").unwrap(),
            "CAALYG HO VQCUHZGGY"
        );
        assert_eq!(
            vigenere_decifrar("CAALYG HO VQCUHZGGY", "CHAVE").unwrap(),
            "ATAQUE AO AMANHECER"
        );
    }

    #[test]
    fn vigenere_ida_e_volta() {
        let texto = "Encontro a meia noite, traga o mapa.";
        let chave = "segredo";
        let cifrado = vigenere(texto, chave).unwrap();
        assert_ne!(cifrado, texto);
        assert_eq!(vigenere_decifrar(&cifrado, chave).unwrap(), texto);
    }

    #[test]
    fn vigenere_chave_invalida() {
        assert!(vigenere("texto", "").is_err());
        assert!(vigenere("texto", "123").is_err());
        assert!(vigenere("texto", "A").is_ok()); // uma letra = César
    }

    #[test]
    fn substituicao_ida_e_volta() {
        let texto = "Ola Mundo, 123!";
        let cifrado = substituicao(texto);
        assert_ne!(cifrado, texto);
        assert_eq!(substituicao_decifrar(&cifrado), texto);
    }

    #[test]
    fn substituicao_exemplo() {
        assert_eq!(substituicao("ABCXYZ"), "QWEBNM");
        assert_eq!(substituicao_decifrar("QWEBNM"), "ABCXYZ");
    }

    #[test]
    fn transposicao_exemplo() {
        let cifrado = transposicao("ENCONTRO A MEIA NOITE", "CHAVE").unwrap();
        assert_eq!(cifrado, "COEOET  ENAATNRMNO II");
        assert_eq!(
            transposicao_decifrar(&cifrado, "CHAVE").unwrap(),
            "ENCONTRO A MEIA NOITE"
        );
    }

    #[test]
    fn transposicao_ida_e_volta_varios_tamanhos() {
        for texto in [
            "A",
            "AB",
            "OLA",
            "SEGREDO",
            "A criptografia e fascinante",
            "Encontro a meia noite",
        ] {
            for chave in ["A", "CHAVE", "ZEBRA", "K"] {
                let c = transposicao(texto, chave).unwrap();
                assert_eq!(
                    transposicao_decifrar(&c, chave).unwrap(),
                    texto,
                    "falhou para {:?} / {:?}",
                    texto,
                    chave
                );
            }
        }
    }

    #[test]
    fn transposicao_chave_vazia_erro() {
        assert!(transposicao("texto", "").is_err());
        assert!(transposicao_decifrar("texto", "").is_err());
    }

    #[test]
    fn frequencia_basica() {
        let f = frequencia("AAABBC");
        assert_eq!(f[0], ('A', 3, 50.0));
        assert_eq!(f[1], ('B', 2, 100.0 * 2.0 / 6.0));
        assert_eq!(f[2], ('C', 1, 100.0 / 6.0));
        assert_eq!(f.len(), 3);
    }

    #[test]
    fn frequencia_ignora_nao_letras_e_vazio() {
        assert!(frequencia("123 !?").is_empty());
        assert!(frequencia("").is_empty());
        let f = frequencia("aA bB");
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].1, 2);
    }

    #[test]
    fn frequencia_soma_100() {
        let f = frequencia("O rato roeu a roupa do rei de Roma");
        let soma: f64 = f.iter().map(|(_, _, p)| p).sum();
        assert!((soma - 100.0).abs() < 1e-9);
    }
}
