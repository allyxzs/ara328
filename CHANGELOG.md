# Changelog — ARA 328

Todas as mudanças notáveis deste projeto serão documentadas aqui.

## [1.0.0] - 2026-12-09

### Adicionado

- SHA-256 implementado do zero, com vetores conhecidos ("", "abc", 1.000.000 de 'a')
- HMAC-SHA256 (RFC 2104), com vetores da RFC 4231
- RSA educacional com aritmética u128 (p=61, q=53, n=3233, e=17, d=2753): cifrar, decifrar, assinar e verificar
- Diffie-Hellman (p=23, g=5) com segredo compartilhado igual dos dois lados
- Curvas elípticas: Weierstrass curta y² = x³ + 2x + 2 (mod 17), soma, dobra, multiplicação escalar e ECDH
- Cifras clássicas: César, Vigenère, substituição, transposição colunar e análise de frequência
- Base64 (codificar/decodificar, RFC 4648)
- CLI completa (`demo`, `sha256`, `hmac`, `rsa`, `dh`, `ecc`, `cesar`, `vigenere`, `base64`, `serve`)
- Servidor web em Rust puro (std::net::TcpListener), com API JSON e SVG da curva elíptica
- 82 testes automatizados (`cargo test`), todos passando
- README em pt-BR com logo, prints e GIFs; Makefile; CI do GitHub Actions
