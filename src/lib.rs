//! ARA 328 — agente de criptografia educacional.
//!
//! Todos os algoritmos são implementados do zero, com a biblioteca padrão
//! do Rust e zero dependências externas. Os parâmetros são pequenos e
//! didáticos: o objetivo é mostrar *como* a matemática funciona, e não
//! proteger dados de verdade.

pub mod base64;
pub mod cifras;
pub mod dh;
pub mod ecc;
pub mod hmac;
pub mod rsa;
pub mod sha256;
pub mod web;

/// Versão do agente.
pub const VERSAO: &str = "1.0.0";

/// Texto de `--version`.
pub fn versao() -> String {
    format!("ARA 328 {}", VERSAO)
}
