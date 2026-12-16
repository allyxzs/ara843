#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 843 (mesa de luz de
animador: acetatos empilhados, onion skin, régua de timeline). PIL only."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 1200, 760


def fonte(tamanho, negrito=False):
    nomes = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for nome in nomes:
        if os.path.exists(nome):
            return ImageFont.truetype(nome, tamanho)
    return ImageFont.load_default()


def back_out(t):
    s = 1.70158
    u = t - 1
    return 1 + (s + 1) * u ** 3 + s * u ** 2


def ease_out(t):
    return 1 - (1 - t) ** 3


def ease_in_out(t):
    return 4 * t ** 3 if t < 0.5 else 1 - (-2 * t + 2) ** 3 / 2


def bounce_out(t):
    n1, d1 = 7.5625, 2.75
    if t < 1 / d1:
        return n1 * t * t
    if t < 2 / d1:
        return n1 * (t - 1.5 / d1) ** 2 + 0.75
    if t < 2.5 / d1:
        return n1 * (t - 2.25 / d1) ** 2 + 0.9375
    return n1 * (t - 2.625 / d1) ** 2 + 0.984375


def entre(t, t0, t1, v0, v1, easing):
    if t <= t0:
        return v0
    if t >= t1:
        return v1
    return v0 + (v1 - v0) * easing((t - t0) / (t1 - t0))


def cena_em(t):
    """Mesma vinheta da demo Rust (4s), amostrada no instante t."""
    return {
        "circulo_x": entre(t, 0, 1.2, 120, 300, back_out),
        "circulo_e": entre(t, 0, 1.2, 0.2, 1.0, back_out),
        "circulo_o": entre(t, 0, 0.6, 0, 1, ease_out),
        "barra_e": entre(t, 0.8, 2.4, 0, 1, ease_in_out),
        "titulo_y": entre(t, 1.0, 2.2, 300, 240, ease_out),
        "titulo_o": entre(t, 1.0, 2.0, 0, 1, ease_out),
        "selo_rot": entre(t, 2.0, 3.6, -90, 12, bounce_out),
        "selo_y": entre(t, 2.0, 3.6, 40, 110, bounce_out),
        "selo_o": entre(t, 2.0, 2.4, 0, 1, lambda u: u),
    }


def desenhar_vinheta(base, t, alpha=255, dx=0, dy=0):
    """Desenha a vinheta (palco 800x450 -> caixa do acetato) numa camada."""
    camada = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(camada)
    ox, oy, escala = 150 + dx, 128 + dy, 1.125  # 800x450 -> 900x506 aprox.

    def px(x, y):
        return ox + x * escala, oy + y * escala * 0.92

    c = cena_em(t)
    cx, cy = px(c["circulo_x"], 225)
    r = 75 * escala * max(c["circulo_e"], 0.01)
    d.ellipse([cx - r, cy - r, cx + r, cy + r],
              fill=(228, 87, 46, int(alpha * c["circulo_o"])))
    bx, by = px(400, 300)
    largura = 280 * escala * c["barra_e"]
    if largura > 2:
        d.rounded_rectangle([bx, by, bx + largura, by + 16], 8,
                            fill=(29, 120, 116, alpha))
    tx, ty = px(400, c["titulo_y"])
    if c["titulo_o"] > 0.02:
        d.text((tx, ty - 72), "ARA", font=fonte(84, True),
               fill=(41, 50, 65, int(alpha * c["titulo_o"])))
    if c["selo_o"] > 0.02:
        sx, sy = px(692, c["selo_y"] + 32)
        lado = 36 * escala
        ang = math.radians(c["selo_rot"])
        pontos = []
        for a in (45, 135, 225, 315):
            rad = ang + math.radians(a)
            pontos.append((sx + lado * math.cos(rad), sy + lado * math.sin(rad)))
        d.polygon(pontos, fill=(242, 183, 5, int(alpha * c["selo_o"])))
    base.alpha_composite(camada)


def quadro(t):
    img = Image.new("RGBA", (W, H), (43, 33, 24, 255))
    d = ImageDraw.Draw(img)
    # moldura de madeira
    d.rounded_rectangle([26, 22, W - 26, H - 22], 18, fill=(102, 69, 42),
                        outline=(60, 40, 18), width=6)
    d.text((56, 40), "Mesa de Luz · ARA 843", font=fonte(30, True), fill=(242, 227, 194))
    d.text((W - 330, 48), "motion graphics · 127.0.0.1:8430",
           font=fonte(17), fill=(217, 188, 138))
    # tampo luminoso (brilho concêntrico)
    for i in range(14, 0, -1):
        f = i / 14
        cor = (int(253 - 22 * f), int(243 - 28 * f), int(207 - 60 * f))
        d.rounded_rectangle([56 + i * 6, 92 + i * 4, W - 56 - i * 6, 618 - i * 3],
                            10, fill=cor)
    # pinos de registro
    for x in (W // 2 - 180, W // 2, W // 2 + 180):
        d.ellipse([x - 10, 104, x + 10, 124], fill=(154, 157, 163),
                  outline=(90, 92, 98), width=2)
        d.ellipse([x - 4, 107, x + 3, 114], fill=(244, 244, 246))
    # acetatos empilhados (fantasmas de onion skin por baixo)
    for dx, dy, rot in ((-12, 8, -1), (12, 12, 1)):
        folha = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        fd = ImageDraw.Draw(folha)
        fd.rounded_rectangle([128 + dx, 132 + dy, W - 128 + dx, 596 + dy], 6,
                             fill=(255, 255, 255, 46), outline=(255, 255, 255, 150), width=2)
        img.alpha_composite(folha.rotate(rot, resample=Image.BICUBIC, center=(W // 2, 360)))
    desenhar_vinheta(img, max(t - 0.55, 0), alpha=70, dx=-12, dy=8)
    desenhar_vinheta(img, max(t - 0.28, 0), alpha=120, dx=12, dy=12)
    folha = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    fd = ImageDraw.Draw(folha)
    fd.rounded_rectangle([128, 126, W - 128, 590], 6,
                         fill=(255, 255, 255, 30), outline=(255, 255, 255, 190), width=2)
    for x in (W // 2 - 180, W // 2, W // 2 + 180):
        fd.ellipse([x - 11, 103, x + 11, 125], outline=(138, 109, 47), width=2)
    img.alpha_composite(folha)
    desenhar_vinheta(img, t)
    d = ImageDraw.Draw(img)
    d.text((W - 250, 562), "acetato atual", font=fonte(15), fill=(138, 109, 47))
    # régua de timeline
    rx0, rx1, ry = 190, W - 80, 632
    d.rounded_rectangle([64, 624, W - 64, 716], 6, fill=(255, 248, 226),
                        outline=(203, 191, 159), width=2)
    trilhas = [
        ("circulo · x", (228, 87, 46), [0, 1.2, 4]),
        ("barra · escala", (29, 120, 116), [0.8, 2.4, 4]),
        ("titulo · y", (41, 50, 65), [1.0, 2.2, 4]),
        ("selo · rotacao", (217, 154, 6), [2.0, 3.6, 4]),
    ]
    for seg in range(5):
        x = rx0 + seg / 4 * (rx1 - rx0)
        d.line([x, ry + 14, x, 708], fill=(203, 191, 159))
        d.text((x - 8, ry - 2), f"{seg}s", font=fonte(14), fill=(138, 109, 47))
    for i, (nome, cor, kfs) in enumerate(trilhas):
        y = ry + 22 + i * 16
        d.text((76, y - 3), nome, font=fonte(13), fill=(107, 86, 54))
        d.line([rx0 + kfs[0] / 4 * (rx1 - rx0), y + 4,
                rx0 + kfs[-1] / 4 * (rx1 - rx0), y + 4], fill=cor + (90,), width=5)
        for kf in kfs:
            x = rx0 + kf / 4 * (rx1 - rx0)
            d.polygon([(x, y - 3), (x + 6, y + 4), (x, y + 11), (x - 6, y + 4)],
                      fill=(255, 253, 244), outline=cor, width=2)
    # playhead
    px_ = rx0 + (t / 4) * (rx1 - rx0)
    d.line([px_, 624, px_, 716], fill=(188, 75, 81), width=3)
    d.polygon([(px_ - 7, 624), (px_ + 7, 624), (px_, 638)], fill=(188, 75, 81))
    return img.convert("RGB")


def main():
    assets = os.path.join(RAIZ, "assets")
    os.makedirs(assets, exist_ok=True)
    quadro(2.9).save(os.path.join(assets, "print.png"))
    quadros = [quadro(4 * i / 28) for i in range(28)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
