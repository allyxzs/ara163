#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif com PIL.

Cena: quadro de tarefas índigo/vidro como herói, colunas com cartões,
neon roxo e número grande — espelho da UI. Dados reais da demo.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1100, 640
FUNDO = (16, 12, 36)
VIDRO = (34, 26, 70)
BORDA = (110, 88, 200)
NEON = (167, 139, 250)
TEXTO = (241, 237, 255)
SUAVE = (165, 163, 199)

COLUNAS = [
    ("FAZER AGORA", ["Responder e-mail da contabilidade",
                     "Confirmar presença no almoço"]),
    ("AGENDA", ["Dentista — revisão", "Entregar relatório trimestral"]),
    ("PRÓXIMA AÇÃO", ["Revisar proposta do fornecedor",
                      "Ligar para a imobiliária"]),
    ("AGUARDANDO", ["Orçamento da reforma"]),
]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def quebrar(texto, limite=24):
    linhas, atual = [], ""
    for palavra in texto.split():
        if len(atual) + len(palavra) + 1 > limite and atual:
            linhas.append(atual)
            atual = palavra
        else:
            atual = f"{atual} {palavra}".strip()
    if atual:
        linhas.append(atual)
    return linhas


def cena(progresso):
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img, "RGBA")
    for i in range(40):
        r = 440 - i * 10
        dr.ellipse([L - r, -r // 2, L + r, r], fill=(59, 29, 143, 6))
    dr.rounded_rectangle([36, 30, 82, 76], 14, fill=(124, 58, 237))
    dr.text((44, 42), "163", font=fonte(20, True), fill=(23, 11, 56))
    dr.text((98, 32), "Organização Pessoal", font=fonte(26, True), fill=TEXTO)
    dr.text((98, 64), "tarefas, arquivos e tempo sob controle — 100% local",
            font=fonte(15), fill=SUAVE)
    total = min(11, progresso + 1)
    dr.text((952, 24), str(total), font=fonte(48, True), fill=NEON)
    dr.text((938, 80), "itens processados", font=fonte(13), fill=SUAVE)
    # caixa de entrada
    dr.rounded_rectangle([36, 104, 1064, 158], 18, fill=VIDRO, outline=BORDA)
    dr.text((58, 120), "Capture algo da cabeça: “ligar para…”, “contrato…”, “ideia…”",
            font=fonte(16), fill=SUAVE)
    dr.rounded_rectangle([902, 114, 1046, 148], 17, fill=(124, 58, 237))
    dr.text((926, 122), "Classificar", font=fonte(15, True), fill=(255, 255, 255))
    # quadro (herói): 4 colunas visíveis
    largura = 248
    for ci, (titulo, cartoes) in enumerate(COLUNAS):
        x = 36 + ci * (largura + 12)
        dr.rounded_rectangle([x, 178, x + largura, 486], 20, fill=VIDRO, outline=BORDA)
        dr.text((x + 18, 194), titulo, font=fonte(13, True), fill=SUAVE)
        dr.text((x + largura - 34, 188), str(len(cartoes)), font=fonte(22, True), fill=NEON)
        for ki, cartao in enumerate(cartoes):
            if ci * 2 + ki >= progresso + 2:
                continue
            y = 232 + ki * 108
            dr.rounded_rectangle([x + 14, y, x + largura - 14, y + 92], 14,
                                 fill=(16, 10, 42), outline=(90, 70, 160))
            for li, linha in enumerate(quebrar(cartao)):
                dr.text((x + 28, y + 14 + li * 22), linha, font=fonte(15), fill=TEXTO)
    dr.rounded_rectangle([36, 504, 1064, 562], 18, fill=(52, 32, 110), outline=BORDA)
    dr.text((58, 520), "Foco do dia: Dentista — revisão · Entregar relatório · Revisar proposta",
            font=fonte(16, True), fill=TEXTO)
    dr.rounded_rectangle([760, 592, 1064, 604], 6, fill=(34, 26, 70))
    dr.rounded_rectangle([760, 592, 760 + round(304 * (progresso + 1) / 12), 604], 6,
                         fill=NEON)
    dr.text((36, 592), "ARA 163 · 127.0.0.1:1630 · regra dos 2 minutos · nada sai da máquina",
            font=fonte(14), fill=SUAVE)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(11).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (1100x640, 12 quadros)")


if __name__ == "__main__":
    main()
