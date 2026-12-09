//! Diffie-Hellman (troca de chaves) sobre um primo pequeno.
//!
//! Exemplo clássico usado aqui e no demo: p = 23, g = 5.
//! Alice escolhe a = 6 → A = 5^6 mod 23 = 8.
//! Bob escolhe b = 15 → B = 5^15 mod 23 = 19.
//! Segredo compartilhado: B^a = A^b = 2 (mod 23).
//!
//! ⚠️ Parâmetros minúsculos e didáticos — nunca use em produção.

use crate::rsa::modpow;

/// Parâmetros públicos de Diffie-Hellman: primo `p` e gerador `g`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParametrosDh {
    pub p: u128,
    pub g: u128,
}

impl ParametrosDh {
    /// O exemplo clássico: p=23, g=5.
    pub fn exemplo() -> ParametrosDh {
        ParametrosDh { p: 23, g: 5 }
    }

    /// Chave pública a partir do segredo privado: A = g^a mod p.
    pub fn chave_publica(&self, privado: u128) -> u128 {
        modpow(self.g, privado, self.p)
    }

    /// Segredo compartilhado: (chave pública do outro)^privado mod p.
    pub fn segredo(&self, privado: u128, publica_do_outro: u128) -> u128 {
        modpow(publica_do_outro, privado, self.p)
    }
}

/// Simula a troca completa e devolve (A, B, segredo_alice, segredo_bob).
pub fn troca_exemplo() -> (u128, u128, u128, u128) {
    let params = ParametrosDh::exemplo();
    let a = 6u128;
    let b = 15u128;
    let chave_a = params.chave_publica(a);
    let chave_b = params.chave_publica(b);
    let segredo_a = params.segredo(a, chave_b);
    let segredo_b = params.segredo(b, chave_a);
    (chave_a, chave_b, segredo_a, segredo_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemplo_classico() {
        let params = ParametrosDh::exemplo();
        assert_eq!(params.chave_publica(6), 8);
        assert_eq!(params.chave_publica(15), 19);
        assert_eq!(params.segredo(6, 19), 2);
        assert_eq!(params.segredo(15, 8), 2);
    }

    #[test]
    fn troca_completa_segredo_igual() {
        let (a_pub, b_pub, seg_a, seg_b) = troca_exemplo();
        assert_eq!((a_pub, b_pub), (8, 19));
        assert_eq!(seg_a, 2);
        assert_eq!(seg_b, 2);
        assert_eq!(seg_a, seg_b);
    }

    #[test]
    fn segredo_igual_para_varios_pares() {
        let params = ParametrosDh::exemplo();
        for (a, b) in [(1u128, 2u128), (3, 7), (10, 4), (22, 21)] {
            let sa = params.segredo(a, params.chave_publica(b));
            let sb = params.segredo(b, params.chave_publica(a));
            assert_eq!(sa, sb, "falhou para a={}, b={}", a, b);
        }
    }

    #[test]
    fn privado_zero_da_segredo_um() {
        let params = ParametrosDh::exemplo();
        assert_eq!(params.chave_publica(0), 1);
        assert_eq!(params.segredo(0, 19), 1);
    }

    #[test]
    fn outro_grupo_pequeno() {
        // p=11, g=2: 2^3=8, 2^5=10, segredo 10^3=8^5=10 mod 11.
        let params = ParametrosDh { p: 11, g: 2 };
        assert_eq!(params.chave_publica(3), 8);
        assert_eq!(params.chave_publica(5), 10);
        assert_eq!(params.segredo(3, 10), params.segredo(5, 8));
    }
}
