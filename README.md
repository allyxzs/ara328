<div align="center">

![ARA 328](assets/logo.svg)

# 🔐 ARA 328 — A matemática que guarda segredos

**Agente de criptografia educacional em Rust — SHA-256, HMAC, RSA, Diffie-Hellman, curvas elípticas, cifras clássicas e Base64, tudo implementado do zero, sem nenhuma dependência externa.**

![Rust](https://img.shields.io/badge/Rust-1.100-blue?logo=rust)
![Testes](https://img.shields.io/badge/testes-82%20passando-brightgreen)
![Licença](https://img.shields.io/badge/licença-MIT-green)
![Dependências](https://img.shields.io/badge/dependências-zero-orange)

</div>

> ⚠️ **Aviso importante:** este agente é **educacional**. Todos os parâmetros são pequenos de propósito — primos de dois dígitos no RSA, curvas com 18 pontos — para que cada conta caiba numa demonstração. **Não use em produção.** Segurança de verdade exige primos de milhares de bits, curvas padronizadas (como a P-256) e bibliotecas auditadas.

## ✨ O que ele faz

| Módulo | O que acontece | Exemplo |
|---|---|---|
| **SHA-256** | Resumo criptográfico de 256 bits, feito do zero | `sha256("abc")` → `ba7816bf…20015ad` |
| **HMAC-SHA256** | Autenticação de mensagem com chave secreta | `hmac("segredo", "ola mundo")` → `5e8fa9d3…b9f8921` |
| **RSA** | Cifrar, decifrar, assinar e verificar (p=61, q=53) | `65 → 2790 → 65` |
| **Diffie-Hellman** | Dois lados chegam ao mesmo segredo sem se falar | `segredo = 2` |
| **Curvas elípticas** | Soma de pontos e ECDH em y² = x³ + 2x + 2 (mod 17) | `segredo = (3, 16)` |
| **Cifras clássicas** | César, Vigenère, substituição, transposição e frequência | `OLA MUNDO → ROD PXQGR` |
| **Base64** | Codificar e decodificar texto | `Ola, ARA 328! → T2xhLCBBUkEgMzI4IQ==` |

## 🚀 Instalação

Pré-requisito: Rust (cargo) instalado. Depois:

```bash
git clone https://github.com/allyxzs/ara328.git
cd ara328
cargo build --release
```

Ou use o lançador (compila sozinho na primeira vez):

```bash
bin/ara328
```

## 🖥️ Demonstração

```bash
$ ara328 demo
```

```
ARA 328 — A matemática que guarda segredos
===========================================
SHA-256 de "abc":
  ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
HMAC-SHA256 (chave "segredo", texto "ola mundo"):
  5e8fa9d32e36e1dcddd2778aad1f2d9cba9fae2626e990b89ce052cdfb9f8921
RSA educacional (p=61, q=53, n=3233, e=17, d=2753):
  cifrar 65 -> 2790 -> decifrar 65
  assinar 72 -> 1048 (verificação: true)
Diffie-Hellman (p=23, g=5):
  Alice A=8  Bob B=19  segredo=2
Curvas elípticas y² = x³ + 2x + 2 (mod 17):
  G=(5, 1)  3G=(10, 6)  5G=(9, 16)  segredo ECDH=(3, 16)
César "OLA MUNDO" +3 = "ROD PXQGR"
Vigenère "ATAQUE AO AMANHECER" (chave CHAVE) = "CAALYG HO VQCUHZGGY"
Base64 "Ola, ARA 328!" = "T2xhLCBBUkEgMzI4IQ=="
Aviso: parâmetros pequenos e didáticos — não use em produção.
Servidor web: ara328 serve --port 3280
```

![Demo do ARA 328](assets/demo.gif)

![Print do terminal](assets/print.png)

## ⌨️ Uso da CLI

```bash
ara328 --version          # ARA 328 1.0.0
ara328 demo               # demonstração completa
ara328 sha256 abc         # ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
ara328 hmac segredo "ola mundo"   # 5e8fa9d3...b9f8921
ara328 rsa                # exemplo RSA com p=61, q=53
ara328 dh                 # troca Diffie-Hellman
ara328 ecc                # curvas elípticas e ECDH
ara328 cesar "OLA MUNDO" 3        # "ROD PXQGR"
ara328 vigenere "ATAQUE" CHAVE   # "CAALYG"
ara328 base64 "Ola, ARA 328!"    # T2xhLCBBUkEgMzI4IQ==
ara328 serve --port 3280  # sobe o servidor web
```

Exemplos de saída real:

```bash
$ ara328 rsa
RSA educacional (p=61, q=53)
  n = 3233, e = 17, d = 2753
  cifrar 65 ('A') -> 2790
  decifrar 2790 -> 65
  assinar 72 -> 1048
  verificar assinatura: true

$ ara328 dh
Diffie-Hellman (p=23, g=5)
  Alice (privado 6)  -> público 8
  Bob   (privado 15) -> público 19
  segredo de Alice: 2
  segredo de Bob:   2
  segredos iguais: true

$ ara328 ecc
Curva elíptica y² = x³ + 2x + 2 (mod 17)
  gerador G = (5, 1)
  2G = (6, 3)
  3G = (10, 6)
  19G = ∞ (ordem do gerador)
  ECDH: Alice 3G = (10, 6), Bob 5G = (9, 16)
  segredo compartilhado = (3, 16)
```

## 🌐 Servidor web

```bash
ara328 serve --port 3280
# ARA 328 servindo em http://127.0.0.1:3280/
```

| Rota | O que devolve |
|---|---|
| `/` | Página inicial (HTML) |
| `/api/sha256?texto=abc` | SHA-256 em JSON |
| `/api/hmac?chave=segredo&texto=ola%20mundo` | HMAC-SHA256 em JSON |
| `/api/rsa` | Exemplo RSA em JSON |
| `/api/dh` | Troca Diffie-Hellman em JSON |
| `/api/ecc` | ECDH na curva brinquedo em JSON |
| `/api/cifra?tipo=cesar&texto=OLA%20MUNDO&chave=3` | Cifra clássica em JSON |
| `/api/curva.svg` | Pontos da curva elíptica em SVG |

```bash
$ curl "http://127.0.0.1:3280/api/sha256?texto=abc"
{"texto": "abc", "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}

$ curl "http://127.0.0.1:3280/api/dh"
{"p": 23, "g": 5, "alice_privado": 6, "bob_privado": 15, "alice_publico": 8, "bob_publico": 19, "segredo_alice": 2, "segredo_bob": 2, "iguais": true}
```

Erros seguem o contrato: **400** quando falta um parâmetro, **404** para rota desconhecida e **405** para métodos diferentes de GET.

### A curva elíptica

A curva brinquedo `y² = x³ + 2x + 2 (mod 17)` tem 18 pontos. O gerador `G = (5, 1)` tem ordem 19 — ou seja, `19G = ∞`, o ponto no infinito. O desenho abaixo é gerado pelo próprio servidor (`/api/curva.svg`):

![Pontos da curva elíptica](assets/curva.svg)

## 🧮 Como funciona — passo a passo

**SHA-256.** O texto é cortado em blocos de 64 bytes, cada bloco passa por 64 rodadas de mistura com constantes derivadas das raízes quadradas dos primeiros primos, e o resultado é um resumo de 32 bytes. Mudar uma só letra muda o resumo inteiro — é o chamado *efeito avalanche*. Vetores conferidos: `"" → e3b0c442…` e `"abc" → ba7816bf…`.

**HMAC.** Para autenticar uma mensagem com uma chave, o HMAC mistura a chave com dois blocos fixos (`0x36` por dentro, `0x5c` por fora) e aplica o SHA-256 duas vezes. Quem tem a chave confere; quem não tem, não consegue forjar. Vetor da RFC 4231 conferido: chave `0x0b × 20`, mensagem `"Hi There"` → `b0344c61…`.

**RSA.** Escolhem-se dois primos `p` e `q`; `n = p·q` é público e `φ(n) = (p−1)(q−1)` é secreto. O expoente público `e` precisa ter inverso módulo `φ(n)` — esse inverso é o `d` privado. Cifrar é `c = m^e mod n` e decifrar é `m = c^d mod n`, e a conta fecha porque `e·d ≡ 1 (mod φ(n))`. Assinar é "decifrar" o resumo; verificar é "cifrar" a assinatura e comparar. Com `p=61, q=53`: `n=3233`, `e=17`, `d=2753`, e `65 → 2790 → 65`.

**Diffie-Hellman.** Alice e Bob combinam um primo `p` e um gerador `g` em público. Cada um escolhe um segredo (`a`, `b`) e troca `g^a mod p` e `g^b mod p`. Os dois chegam ao mesmo número — `(g^b)^a = (g^a)^b = g^(ab) mod p` — mas quem só ouve a conversa não consegue descobrir o segredo sem resolver o logaritmo discreto. Com `p=23, g=5`: `A=8`, `B=19`, segredo `2`.

**Curvas elípticas.** Os pontos de `y² = x³ + ax + b` formam um grupo: somar dois pontos é traçar a reta por eles e espelhar o terceiro cruzamento; dobrar um ponto é usar a tangente. Multiplicar um ponto por um número (`k·G`) é repetir essa soma — fácil de fazer, difícil de desfazer. O ECDH usa isso: Alice manda `3G`, Bob manda `5G`, e os dois calculam `15G = (3, 16)`.

**Cifras clássicas.** César desloca o alfabeto; Vigenère desloca cada letra pela letra correspondente da chave; substituição troca o alfabeto inteiro por outro fixo; transposição embaralha as colunas do texto. A análise de frequência conta as letras e entrega o ranking — foi assim que cifras como essas caíram na história.

## ✅ Testes

```bash
cargo test
```

**82 testes**, cobrindo vetores conhecidos (SHA-256, HMAC da RFC 4231, Base64 da RFC 4648), ida e volta de cada cifra, RSA cifrar→decifrar e assinar→verificar, Diffie-Hellman com segredo igual, todos os múltiplos de `G` na curva, ECDH, erros de entrada e o contrato da API web (200/400/404/405).

## 🗂️ Estrutura do projeto

```
ara328/
├── Cargo.toml            # pacote, sem [dependencies] — só std
├── Makefile              # build, test, demo, serve, clean
├── README.md
├── LICENSE               # MIT
├── CHANGELOG.md
├── bin/
│   └── ara328            # lançador (compila e executa)
├── src/
│   ├── main.rs           # CLI e demo
│   ├── lib.rs            # módulos e versão
│   ├── sha256.rs         # SHA-256 do zero
│   ├── hmac.rs           # HMAC-SHA256
│   ├── rsa.rs            # RSA educacional (u128)
│   ├── dh.rs             # Diffie-Hellman
│   ├── ecc.rs            # curvas elípticas e ECDH
│   ├── cifras.rs         # César, Vigenère, substituição, transposição, frequência
│   ├── base64.rs         # Base64 (RFC 4648)
│   └── web.rs            # servidor HTTP em std puro + SVG da curva
├── tools/
│   └── make_gifs.py      # gera demo.gif e print.png a partir do demo real
├── assets/
│   ├── logo.svg          # cadeado e chave
│   ├── curva.svg         # pontos da curva elíptica
│   ├── demo.gif          # demo animado
│   └── print.png         # print do terminal
└── .github/workflows/ci.yml
```

## 📜 Licença

MIT — veja [LICENSE](LICENSE).

Feito por **allyxzs**. ARA 328 — *a matemática que guarda segredos.*
