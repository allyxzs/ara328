#!/usr/bin/env python3
"""Gera assets/demo.gif e assets/print.png do ARA 328.

O GIF mostra o demo da CLI passo a passo, num terminal simulado; o PNG é
um "print" do terminal com a saída completa do demo. O texto vem da saída
real do binário (``cargo run --release -- demo``), não de cópia manual.

Uso:  python3 tools/make_gifs.py
"""

import os
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
LARGURA, ALTURA = 820, 560
FUNDO = (15, 32, 39)          # #0f2027
VERDE = (46, 204, 113)        # #2ecc71
AMBAR = (241, 196, 15)        # #f1c40f
AZUL = (46, 134, 193)         # #2e86c1
CINZA = (189, 195, 199)       # #bdc3c7
BRANCO = (245, 245, 245)


def fonte(tamanho, negrito=False):
    caminho = FONTE.replace("DejaVuSansMono.ttf", "DejaVuSansMono-Bold.ttf") if negrito else FONTE
    return ImageFont.truetype(caminho, tamanho)


def obter_demo():
    """Roda o binário e devolve as linhas da saída do demo."""
    env = dict(os.environ)
    env["PATH"] = str(Path.home() / ".cargo" / "bin") + ":" + env.get("PATH", "")
    resultado = subprocess.run(
        ["cargo", "run", "--release", "--", "demo"],
        cwd=RAIZ, capture_output=True, text=True, check=True, env=env,
    )
    return resultado.stdout.splitlines()


def desenhar_terminal(linhas, titulo="$ ara328 demo"):
    """Desenha as linhas num terminal escuro e devolve a imagem."""
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, LARGURA, 34], fill=(26, 82, 118))
    d.text((14, 8), "● ● ●   " + titulo, font=fonte(14, True), fill=BRANCO)
    y = 52
    f = fonte(14)
    for linha in linhas:
        if not linha:
            y += 18
            continue
        cor = VERDE if linha.startswith("ARA 328") else (
            AMBAR if linha.startswith("=") else (
                AZUL if linha.startswith(("SHA-256", "HMAC", "RSA", "Diffie", "Curvas", "César", "Vigenère", "Base64", "Aviso", "Servidor")) else CINZA
            )
        )
        d.text((16, y), linha, font=f, fill=cor)
        y += 20
        if y > ALTURA - 40:
            break
    return img


def main():
    demo = obter_demo()
    # print.png: saída completa do demo.
    desenhar_terminal(demo).save(RAIZ / "assets" / "print.png")
    print("print.png gerado")

    # demo.gif: o terminal vai sendo preenchido, quadro a quadro.
    quadros = [
        demo[0:2],                       # título + comando
        demo[0:4],                       # + SHA-256
        demo[0:6],                       # + HMAC
        demo[0:9],                       # + RSA
        demo[0:11],                      # + Diffie-Hellman
        demo[0:13],                      # + curvas elípticas
        demo[0:15],                      # + cifras clássicas
        demo,                            # completo
    ]
    imagens = []
    for i, linhas in enumerate(quadros):
        img = desenhar_terminal(linhas, titulo=f"$ ara328 demo  ({i + 1}/8)")
        imagens.append(img)
    imagens[0].save(
        RAIZ / "assets" / "demo.gif",
        save_all=True, append_images=imagens[1:],
        duration=900, loop=0,
    )
    print(f"demo.gif gerado com {len(imagens)} quadros")


if __name__ == "__main__":
    sys.exit(main())
