#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 775 (raio-X de bagagem)."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")


def fonte(tamanho, bold=False):
    nome = "DejaVuSansMono-Bold.ttf" if bold else "DejaVuSansMono.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", ""):
        try:
            return ImageFont.truetype(base + nome, tamanho)
        except OSError:
            continue
    return ImageFont.load_default()


def cena(feixe_x=None):
    img = Image.new("RGB", (1200, 750), (4, 20, 28))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([30, 30, 1170, 650], 24, outline=(19, 78, 74), width=6)
    d.text((60, 56), "ARA 775 · Scanner de Containers", font=fonte(38, True), fill=(153, 246, 228))
    d.text((60, 108), "a mala passa pelo raio-X antes de embarcar", font=fonte(22), fill=(94, 234, 212))
    d.rounded_rectangle([60, 150, 250, 250], 10, outline=(45, 212, 191), width=3)
    d.text((82, 168), "score", font=fonte(20), fill=(94, 234, 212))
    d.text((82, 192), "14/100", font=fonte(40, True), fill=(153, 246, 228))
    # alça e mala
    d.arc([500, 150, 700, 260], 180, 360, fill=(45, 212, 191), width=8)
    d.rounded_rectangle([340, 230, 860, 560], 34, outline=(45, 212, 191), width=8)
    # itens dentro da mala
    d.ellipse([390, 290, 510, 410], outline=(229, 72, 77), width=7)
    d.text((386, 258), "openssl 3.0.8", font=fonte(20, True), fill=(254, 202, 202))
    d.ellipse([590, 420, 690, 520], outline=(247, 107, 21), width=7)
    d.text((578, 528), "curl 8.5.0", font=fonte(20, True), fill=(254, 215, 170))
    d.rectangle([700, 280, 820, 350], outline=(94, 234, 212), width=5)
    d.rectangle([540, 300, 680, 360], outline=(94, 234, 212), width=5)
    d.ellipse([730, 430, 820, 520], outline=(247, 107, 21), width=6)
    d.text((724, 528), "nghttp2", font=fonte(20, True), fill=(254, 215, 170))
    if feixe_x is not None:
        d.rectangle([feixe_x, 140, feixe_x + 6, 620], fill=(204, 251, 241))
        for i in range(1, 5):
            d.rectangle([feixe_x - i * 7, 140, feixe_x - i * 7 + 4, 620],
                        fill=(20 + i * 10, 90 + i * 20, 90 + i * 18))
    # esteira com roletes
    d.rectangle([30, 620, 1170, 700], fill=(31, 41, 55))
    for i in range(17):
        x = 70 + i * 66
        d.ellipse([x, 640, x + 36, 676], fill=(75, 85, 99), outline=(156, 163, 175), width=3)
    d.text((60, 712), "mala retida: há item crítico — não embarcar", font=fonte(22, True), fill=(253, 164, 175))
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(feixe_x=600).save(os.path.join(ASSETS, "print.png"))
    frames = [cena(feixe_x=180 + i * 72).resize((800, 500)) for i in range(13)]
    frames[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados em assets/")


if __name__ == "__main__":
    main()
