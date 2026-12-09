//! HMAC-SHA256 (RFC 2104), construído sobre o SHA-256 do módulo `sha256`.
//!
//! Vetor de referência (RFC 4231, caso 1):
//! chave = 0x0b × 20, mensagem = "Hi There"
//! → b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7

use crate::sha256::{para_hex, sha256};

/// HMAC-SHA256(chave, mensagem) em bytes.
pub fn hmac_sha256(chave: &[u8], mensagem: &[u8]) -> [u8; 32] {
    const BLOCO: usize = 64;
    let mut chave_ajustada: Vec<u8> = if chave.len() > BLOCO {
        sha256(chave).to_vec()
    } else {
        chave.to_vec()
    };
    chave_ajustada.resize(BLOCO, 0);

    let mut interno: Vec<u8> = chave_ajustada.iter().map(|b| b ^ 0x36).collect();
    interno.extend_from_slice(mensagem);
    let hash_interno = sha256(&interno);

    let mut externo: Vec<u8> = chave_ajustada.iter().map(|b| b ^ 0x5c).collect();
    externo.extend_from_slice(&hash_interno);
    sha256(&externo)
}

/// HMAC-SHA256 em hexadecimal minúsculo.
pub fn hmac_sha256_hex(chave: &str, mensagem: &str) -> String {
    para_hex(&hmac_sha256(chave.as_bytes(), mensagem.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::de_hex;

    #[test]
    fn rfc4231_caso1() {
        let chave = vec![0x0b; 20];
        let mac = hmac_sha256(&chave, b"Hi There");
        assert_eq!(
            para_hex(&mac),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn rfc4231_caso2() {
        // chave = "Jefe", mensagem = "what do ya want for nothing?"
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            para_hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn segredo_ola_mundo() {
        assert_eq!(
            hmac_sha256_hex("segredo", "ola mundo"),
            "5e8fa9d32e36e1dcddd2778aad1f2d9cba9fae2626e990b89ce052cdfb9f8921"
        );
    }

    #[test]
    fn chave_e_mensagem_vazias() {
        assert_eq!(
            hmac_sha256_hex("", ""),
            "b613679a0814d9ec772f95d778c35fc5ff1697c493715653c6c712144292c5ad"
        );
    }

    #[test]
    fn chave_longa_maior_que_o_bloco() {
        // Chave de 100 bytes (> 64) é reduzida com SHA-256 antes do uso.
        let chave = vec![0xaa; 100];
        let mac = hmac_sha256(&chave, b"mensagem");
        assert_eq!(mac.len(), 32);
        // O resultado muda se a chave mudar.
        assert_ne!(mac, hmac_sha256(&vec![0xab; 100], b"mensagem"));
    }

    #[test]
    fn determinismo_e_sensibilidade() {
        let a = hmac_sha256_hex("chave", "texto");
        assert_eq!(a, hmac_sha256_hex("chave", "texto"));
        assert_ne!(a, hmac_sha256_hex("chave", "textO"));
        assert_ne!(a, hmac_sha256_hex("chavE", "texto"));
    }

    #[test]
    fn hex_da_saida_tem_64_caracteres() {
        let mac = hmac_sha256(b"k", b"m");
        assert_eq!(para_hex(&mac).len(), 64);
        assert_eq!(de_hex(&para_hex(&mac)).unwrap(), mac);
    }
}
