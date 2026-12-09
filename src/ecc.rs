//! Curvas elípticas: Weierstrass curta y² = x³ + ax + b sobre o corpo primo F_p.
//!
//! Curva brinquedo usada aqui e no demo: y² = x³ + 2x + 2 (mod 17),
//! com gerador G = (5, 1), de ordem 19. A curva tem 18 pontos finitos
//! mais o ponto no infinito (total 19 pontos — grupo cíclico de ordem 19).
//!
//! Múltiplos de G (verificados em Python):
//! 1G=(5,1)  2G=(6,3)  3G=(10,6)  4G=(3,1)  5G=(9,16)
//! 6G=(16,13)  7G=(0,6)  8G=(13,7)  9G=(7,6)  10G=(7,11)
//! 11G=(13,10)  12G=(0,11)  13G=(16,4)  14G=(9,1)  15G=(3,16)
//! 16G=(10,11)  17G=(6,14)  18G=(5,16)  19G=∞
//!
//! ECDH de exemplo: Alice a=3 → A=3G=(10,6); Bob b=5 → B=5G=(9,16);
//! segredo: 3B = 5A = (3,16).

/// Curva y² = x³ + a·x + b sobre F_p.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Curva {
    pub a: i128,
    pub b: i128,
    pub p: i128,
}

impl Curva {
    /// A curva brinquedo do demo: y² = x³ + 2x + 2 mod 17.
    pub fn exemplo() -> Curva {
        Curva { a: 2, b: 2, p: 17 }
    }

    /// Gerador G = (5, 1) da curva de exemplo.
    pub fn gerador() -> Ponto {
        Ponto::Finito(5, 1)
    }

    /// Verdadeiro se (x, y) satisfaz a equação da curva (mod p).
    pub fn na_curva(&self, x: i128, y: i128) -> bool {
        let p = self.p;
        let esq = (y * y).rem_euclid(p);
        let dir = (x * x * x + self.a * x + self.b).rem_euclid(p);
        esq == dir
    }

    /// Todos os pontos finitos da curva, em ordem crescente de (x, y).
    pub fn todos_os_pontos(&self) -> Vec<(i128, i128)> {
        let mut pontos = Vec::new();
        for x in 0..self.p {
            for y in 0..self.p {
                if self.na_curva(x, y) {
                    pontos.push((x, y));
                }
            }
        }
        pontos
    }

    fn inverso(&self, v: i128) -> Option<i128> {
        let (mdc, x, _) = crate::rsa::euclides_estendido(v.rem_euclid(self.p), self.p);
        if mdc != 1 {
            None
        } else {
            Some(x.rem_euclid(self.p))
        }
    }

    /// Soma de dois pontos da curva.
    pub fn somar(&self, p1: Ponto, p2: Ponto) -> Ponto {
        match (p1, p2) {
            (Ponto::Infinito, _) => p2,
            (_, Ponto::Infinito) => p1,
            (Ponto::Finito(x1, y1), Ponto::Finito(x2, y2)) => {
                let p = self.p;
                if x1 == x2 && (y1 + y2).rem_euclid(p) == 0 {
                    return Ponto::Infinito;
                }
                let lambda = if p1 == p2 {
                    // Dobra: λ = (3x² + a) / (2y)
                    let num = (3 * x1 * x1 + self.a).rem_euclid(p);
                    let den = (2 * y1).rem_euclid(p);
                    match self.inverso(den) {
                        Some(inv) => (num * inv).rem_euclid(p),
                        None => return Ponto::Infinito, // tangente vertical
                    }
                } else {
                    // Soma: λ = (y2 − y1) / (x2 − x1)
                    let num = (y2 - y1).rem_euclid(p);
                    let den = (x2 - x1).rem_euclid(p);
                    match self.inverso(den) {
                        Some(inv) => (num * inv).rem_euclid(p),
                        None => return Ponto::Infinito,
                    }
                };
                let x3 = (lambda * lambda - x1 - x2).rem_euclid(p);
                let y3 = (lambda * (x1 - x3) - y1).rem_euclid(p);
                Ponto::Finito(x3, y3)
            }
        }
    }

    /// Multiplicação escalar k·P por duplicações e adições.
    pub fn multiplicar(&self, mut k: u128, mut ponto: Ponto) -> Ponto {
        let mut resultado = Ponto::Infinito;
        while k > 0 {
            if k % 2 == 1 {
                resultado = self.somar(resultado, ponto);
            }
            ponto = self.somar(ponto, ponto);
            k /= 2;
        }
        resultado
    }

    /// ECDH de exemplo: devolve (A=3G, B=5G, segredo).
    pub fn ecdh_exemplo(&self) -> (Ponto, Ponto, Ponto) {
        let g = Curva::gerador();
        let a = self.multiplicar(3, g);
        let b = self.multiplicar(5, g);
        let segredo_a = self.multiplicar(3, b);
        let segredo_b = self.multiplicar(5, a);
        debug_assert_eq!(segredo_a, segredo_b);
        (a, b, segredo_a)
    }
}

/// Um ponto da curva: finito (x, y) ou o ponto no infinito (identidade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ponto {
    Infinito,
    Finito(i128, i128),
}

impl Ponto {
    /// Texto no formato "(x, y)" ou "∞".
    pub fn texto(&self) -> String {
        match self {
            Ponto::Infinito => "∞".to_string(),
            Ponto::Finito(x, y) => format!("({}, {})", x, y),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gerador_esta_na_curva() {
        let curva = Curva::exemplo();
        assert!(curva.na_curva(5, 1));
        assert!(!curva.na_curva(5, 2));
        assert!(!curva.na_curva(1, 1));
    }

    #[test]
    fn soma_e_dobra_conhecidas() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        assert_eq!(curva.somar(g, g), Ponto::Finito(6, 3)); // 2G
        assert_eq!(curva.somar(g, Ponto::Finito(6, 3)), Ponto::Finito(10, 6)); // 3G
    }

    #[test]
    fn multiplos_de_g() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        let esperados = [
            (5, 1),
            (6, 3),
            (10, 6),
            (3, 1),
            (9, 16),
            (16, 13),
            (0, 6),
            (13, 7),
            (7, 6),
            (7, 11),
            (13, 10),
            (0, 11),
            (16, 4),
            (9, 1),
            (3, 16),
            (10, 11),
            (6, 14),
            (5, 16),
        ];
        for (i, (x, y)) in esperados.iter().enumerate() {
            let k = (i + 1) as u128;
            assert_eq!(
                curva.multiplicar(k, g),
                Ponto::Finito(*x, *y),
                "falhou para {}G",
                k
            );
        }
        assert_eq!(curva.multiplicar(19, g), Ponto::Infinito);
        assert_eq!(curva.multiplicar(20, g), g);
    }

    #[test]
    fn ordem_do_gerador_e_19() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        for k in 1..19u128 {
            assert_ne!(curva.multiplicar(k, g), Ponto::Infinito);
        }
        assert_eq!(curva.multiplicar(19, g), Ponto::Infinito);
    }

    #[test]
    fn soma_com_infinito_e_inverso() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        assert_eq!(curva.somar(g, Ponto::Infinito), g);
        assert_eq!(curva.somar(Ponto::Infinito, g), g);
        // (5,1) + (5,16) = ∞, pois 1 + 16 = 17 ≡ 0 (mod 17).
        assert_eq!(
            curva.somar(g, Ponto::Finito(5, 16)),
            Ponto::Infinito
        );
    }

    #[test]
    fn todos_os_pontos_sao_18() {
        let curva = Curva::exemplo();
        let pontos = curva.todos_os_pontos();
        assert_eq!(pontos.len(), 18);
        assert!(pontos.contains(&(0, 6)));
        assert!(pontos.contains(&(16, 13)));
        for (x, y) in &pontos {
            assert!(curva.na_curva(*x, *y));
        }
    }

    #[test]
    fn ecdh_segredo_igual() {
        let curva = Curva::exemplo();
        let (a, b, segredo) = curva.ecdh_exemplo();
        assert_eq!(a, Ponto::Finito(10, 6));
        assert_eq!(b, Ponto::Finito(9, 16));
        assert_eq!(segredo, Ponto::Finito(3, 16));
        // Conferência direta: 3·B e 5·A.
        assert_eq!(curva.multiplicar(3, b), segredo);
        assert_eq!(curva.multiplicar(5, a), segredo);
    }

    #[test]
    fn ecdh_outros_pares() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        for (a, b) in [(1u128, 2u128), (4, 7), (11, 13), (18, 6)] {
            let sa = curva.multiplicar(a, curva.multiplicar(b, g));
            let sb = curva.multiplicar(b, curva.multiplicar(a, g));
            assert_eq!(sa, sb, "falhou para a={}, b={}", a, b);
        }
    }

    #[test]
    fn multiplicar_por_zero_e_um() {
        let curva = Curva::exemplo();
        let g = Curva::gerador();
        assert_eq!(curva.multiplicar(0, g), Ponto::Infinito);
        assert_eq!(curva.multiplicar(1, g), g);
    }

    #[test]
    fn texto_do_ponto() {
        assert_eq!(Ponto::Finito(5, 1).texto(), "(5, 1)");
        assert_eq!(Ponto::Infinito.texto(), "∞");
    }
}
