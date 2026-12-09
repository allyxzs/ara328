//! RSA educacional com aritmética `u128` e primos pequenos.
//!
//! ⚠️ **Não use em produção.** As chaves são minúsculas de propósito, para
//! que cada passo caiba numa demonstração. Segurança real exige primos de
//! milhares de bits e preenchimento (OAEP/PSS).
//!
//! Exemplo clássico usado aqui e no demo:
//! p = 61, q = 53, n = 3233, φ(n) = 3120, e = 17, d = 2753.
//! Cifrar 65 ('A'): 65^17 mod 3233 = 2790; decifrar: 2790^2753 mod 3233 = 65.

/// Exponenciação modular (base^exp mod m) por quadrados sucessivos.
pub fn modpow(mut base: u128, mut exp: u128, modulo: u128) -> u128 {
    if modulo == 1 {
        return 0;
    }
    let mut resultado: u128 = 1;
    base %= modulo;
    while exp > 0 {
        if exp % 2 == 1 {
            resultado = (resultado * base) % modulo;
        }
        exp /= 2;
        base = (base * base) % modulo;
    }
    resultado
}

/// Algoritmo estendido de Euclides: devolve (mdc, x, y) com a·x + b·y = mdc.
pub fn euclides_estendido(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (mdc, x1, y1) = euclides_estendido(b, a % b);
        (mdc, y1, x1 - (a / b) * y1)
    }
}

/// Inverso modular de `a` módulo `m`, ou `None` se não existir.
pub fn inverso_modular(a: u128, m: u128) -> Option<u128> {
    let (mdc, x, _) = euclides_estendido(a as i128, m as i128);
    if mdc != 1 {
        return None;
    }
    let mut inv = x % m as i128;
    if inv < 0 {
        inv += m as i128;
    }
    Some(inv as u128)
}

/// Uma chave RSA pequena (n, e, d), gerada a partir de dois primos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChaveRsa {
    pub n: u128,
    pub e: u128,
    pub d: u128,
}

impl ChaveRsa {
    /// Gera a chave a partir de dois primos distintos e do expoente público.
    /// Devolve `None` se os primos forem iguais ou se `e` não for invertível.
    pub fn gerar(p: u128, q: u128, e: u128) -> Option<ChaveRsa> {
        if p == q || p < 3 || q < 3 {
            return None;
        }
        let n = p * q;
        let phi = (p - 1) * (q - 1);
        let d = inverso_modular(e, phi)?;
        Some(ChaveRsa { n, e, d })
    }

    /// A chave clássica do exemplo didático: p=61, q=53, e=17.
    pub fn exemplo() -> ChaveRsa {
        ChaveRsa::gerar(61, 53, 17).expect("parâmetros do exemplo são válidos")
    }

    /// Cifra um número `m < n`: c = m^e mod n.
    pub fn cifrar(&self, m: u128) -> Result<u128, String> {
        if m >= self.n {
            return Err(format!("mensagem {} maior ou igual ao módulo n={}", m, self.n));
        }
        Ok(modpow(m, self.e, self.n))
    }

    /// Decifra: m = c^d mod n.
    pub fn decifrar(&self, c: u128) -> Result<u128, String> {
        if c >= self.n {
            return Err(format!("cifra {} maior ou igual ao módulo n={}", c, self.n));
        }
        Ok(modpow(c, self.d, self.n))
    }

    /// Assina um resumo numérico: s = m^d mod n.
    pub fn assinar(&self, resumo: u128) -> Result<u128, String> {
        self.decifrar(resumo)
    }

    /// Verifica uma assinatura: s^e mod n deve ser o resumo original.
    pub fn verificar(&self, resumo: u128, assinatura: u128) -> bool {
        match self.cifrar(assinatura) {
            Ok(valor) => valor == resumo,
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modpow_basico() {
        assert_eq!(modpow(2, 10, 1000), 24);
        assert_eq!(modpow(5, 0, 23), 1);
        assert_eq!(modpow(7, 3, 1), 0);
        assert_eq!(modpow(3, 4, 5), 1);
    }

    #[test]
    fn inverso_modular_conhecido() {
        assert_eq!(inverso_modular(17, 3120), Some(2753));
        assert_eq!(inverso_modular(3, 11), Some(4));
        assert_eq!(inverso_modular(6, 12), None); // mdc(6,12)=6, sem inverso
        assert_eq!(inverso_modular(1, 7), Some(1));
    }

    #[test]
    fn euclides_estendido_identidade() {
        let (mdc, x, y) = euclides_estendido(240, 46);
        assert_eq!(mdc, 2);
        assert_eq!(240 * x + 46 * y, 2);
    }

    #[test]
    fn chave_exemplo_tem_valores_classicos() {
        let chave = ChaveRsa::exemplo();
        assert_eq!(chave.n, 3233);
        assert_eq!(chave.e, 17);
        assert_eq!(chave.d, 2753);
    }

    #[test]
    fn cifrar_decifrar_65() {
        let chave = ChaveRsa::exemplo();
        let c = chave.cifrar(65).unwrap();
        assert_eq!(c, 2790);
        assert_eq!(chave.decifrar(c).unwrap(), 65);
    }

    #[test]
    fn cifrar_decifrar_ida_e_volta_varios() {
        let chave = ChaveRsa::exemplo();
        for m in [0u128, 1, 2, 42, 100, 1000, 3232] {
            let c = chave.cifrar(m).unwrap();
            assert_eq!(chave.decifrar(c).unwrap(), m, "falhou para m={}", m);
        }
    }

    #[test]
    fn cifrar_rejeita_mensagem_maior_que_n() {
        let chave = ChaveRsa::exemplo();
        assert!(chave.cifrar(3233).is_err());
        assert!(chave.cifrar(99999).is_err());
        assert!(chave.decifrar(3233).is_err());
    }

    #[test]
    fn assinar_e_verificar() {
        let chave = ChaveRsa::exemplo();
        let s = chave.assinar(72).unwrap();
        assert_eq!(s, 1048);
        assert!(chave.verificar(72, s));
        assert!(!chave.verificar(73, s));
        assert!(!chave.verificar(72, s + 1));
    }

    #[test]
    fn gerar_outra_chave() {
        let chave = ChaveRsa::gerar(17, 19, 5).unwrap();
        assert_eq!(chave.n, 323);
        assert_eq!(chave.d, 173); // 5·173 = 865 = 1 mod 288
        assert_eq!(chave.decifrar(chave.cifrar(42).unwrap()).unwrap(), 42);
    }

    #[test]
    fn gerar_rejeita_primos_iguais() {
        assert!(ChaveRsa::gerar(61, 61, 17).is_none());
        assert!(ChaveRsa::gerar(61, 53, 12).is_none()); // mdc(12,3120)≠1
    }

    #[test]
    fn chave_e_d_sao_inversos() {
        let chave = ChaveRsa::exemplo();
        assert_eq!((chave.e * chave.d) % 3120, 1);
    }
}
