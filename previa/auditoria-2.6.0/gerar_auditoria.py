#!/usr/bin/env python3
"""Auditoria visual do Perin 2.6.0: reconstruções fiéis, NÃO capturas reais.

Desenha as 17 telas nos três idiomas em 2048x1360 (2x a janela lógica de
1024x680, menu lateral de 216 e conteúdo útil de 754), com os textos reais
de src/i18n.rs e as fontes Inter de ui/fonts/. Cada texto desenhado é
medido com PIL na fonte e no tamanho reais do app e comparado com a
largura do seu cartão/linha; estouros ganham moldura vermelha na imagem e
entram no AUDITORIA.md com as medidas. Somente leitura no código do app.
"""
import json
import os
import re
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(ROOT, "ui", "fonts")
S = 2                      # escala da imagem sobre o tamanho lógico
W, H = 1024, 680           # janela lógica
MENU = 216                 # menu lateral
CONTEUDO = 754             # 1024 - 216 - 24 - 24 - 6 (rolagem)
CX = MENU + 24             # x do conteúdo = 240

FUNDO = (7, 16, 24); LADO = (13, 22, 38); CARTAO = (16, 24, 39)
ALTO = (22, 32, 46); BORDA = (34, 48, 63); TEXTO = (238, 241, 255)
SUAVE = (139, 147, 184); ACENTO = (0, 191, 166); CLARO = (53, 224, 176)
VERDE_ESC = (18, 53, 46); AMARELO = (255, 209, 102); VERMELHO = (255, 92, 92)
AZUL = (77, 163, 255); ROXO = (192, 132, 252)

# ---------- textos reais de src/i18n.rs ----------
def carregar_i18n():
    src = open(os.path.join(ROOT, "src", "i18n.rs"), encoding="utf-8").read()
    a = src.index("pub const ENTRIES")
    b = src.index("\n];", a)
    lits = re.findall(r'"((?:[^"\\]|\\.)*)"', src[a:b])
    def dec(s):
        s = re.sub(r"\\u\{([0-9a-fA-F]+)\}", lambda m: chr(int(m.group(1), 16)), s)
        return json.loads('"' + s + '"')
    entradas = {}
    for i in range(0, len(lits), 3):
        pt, en, es = dec(lits[i]), dec(lits[i + 1]), dec(lits[i + 2])
        entradas[pt] = {"pt": pt, "en": en, "es": es}
    return entradas

I18N = carregar_i18n()
LANG = "pt"
FALTANDO = set()

def t(pt, *valores):
    """Mesma semântica de t()/tf() do app: chave em português."""
    e = I18N.get(pt)
    if pt == "Logitech":   # nome próprio, sem entrada no app também
        s = pt
        for v in valores:
            s = s.replace("{}", str(v), 1)
        return s
    if e is None:
        FALTANDO.add(pt)
        s = pt
    else:
        s = e[LANG]
    for v in valores:
        s = s.replace("{}", str(v), 1)
    return s

# ---------- fontes e medição ----------
_cache = {}
def fonte(tamanho, peso="regular"):
    chave = (round(tamanho * 4), peso)
    if chave not in _cache:
        nome = {"regular": "Inter-Regular.otf", "semibold": "Inter-SemiBold.otf",
                "bold": "Inter-Bold.otf"}[peso]
        _cache[chave] = ImageFont.truetype(os.path.join(FONTS, nome), chave[0])
    return _cache[chave]

_medidor = ImageDraw.Draw(Image.new("RGB", (8, 8)))
def largura(texto, tamanho, peso="regular"):
    """Largura real em px lógicos, medida com PIL a 4x."""
    if not texto:
        return 0.0
    return max(_medidor.textlength(parte, font=fonte(tamanho, peso))
               for parte in texto.split("\n")) / 4.0

def quebrar(texto, tamanho, peso, larg):
    linhas = []
    for parte in texto.split("\n"):
        atual = ""
        for palavra in parte.split(" "):
            teste = (atual + " " + palavra).strip()
            if largura(teste, tamanho, peso) <= larg or not atual:
                atual = teste
            else:
                linhas.append(atual)
                atual = palavra
        linhas.append(atual)
    return linhas

def maior_palavra(texto, tamanho, peso):
    palavras = re.split(r"[\s·]+", texto)
    return max((largura(p, tamanho, peso) for p in palavras if p), default=0.0)

# ---------- registro de medições ----------
REGISTRO = []      # dicts por texto medido
TELA_ATUAL = ["", ""]   # [id, nome]

def registrar(elemento, texto, tamanho, peso, container, modo):
    """modo: wrap | nowrap | botao | chip. Devolve (largura, linhas)."""
    w = largura(texto, tamanho, peso)
    linhas = quebrar(texto, tamanho, peso, container) if modo == "wrap" else [texto]
    mp = maior_palavra(texto, tamanho, peso)
    problema = None
    if modo in ("nowrap", "botao", "chip") and w > container + 0.5:
        problema = f"estouro de {w - container:.0f}px numa linha só"
    elif modo == "wrap" and mp > container + 0.5:
        problema = f"palavra maior ({mp:.0f}px) que o cartão ({container:.0f}px)"
    elif modo == "wrap" and container < 200 and len(linhas) >= 4 and len(texto) > 40:
        problema = f"coluna estreita: {len(linhas)} linhas em {container:.0f}px"
    REGISTRO.append(dict(tela=TELA_ATUAL[0], lang=LANG, elemento=elemento,
                         texto=texto.replace("\n", " / "), tamanho=tamanho,
                         peso=peso, container=round(container, 1),
                         largura=round(w, 1), linhas=len(linhas),
                         maior_palavra=round(mp, 1), modo=modo,
                         problema=problema))
    return w, linhas

def medir_variante(elemento, texto, tamanho, peso, container, modo="wrap"):
    """Texto de variante/estado que não está no desenho, só medido."""
    registrar(elemento + " (variante, só medida)", texto, tamanho, peso,
              container, modo)

# ---------- desenho em coordenadas lógicas ----------
_cache_desenho = {}
def fonte_desenho(tamanho, peso):
    chave = (round(tamanho * S), peso)
    if chave not in _cache_desenho:
        nome = {"regular": "Inter-Regular.otf", "semibold": "Inter-SemiBold.otf",
                "bold": "Inter-Bold.otf"}[peso]
        _cache_desenho[chave] = ImageFont.truetype(
            os.path.join(FONTS, nome), chave[0])
    return _cache_desenho[chave]

def rr(d, x, y, w, h, rad, fill=None, outline=None, width=1):
    rad = max(0, min(rad, w / 2 - 0.6, h / 2 - 0.6))
    d.rounded_rectangle((x * S, y * S, (x + w) * S, (y + h) * S), rad * S,
                        fill=fill, outline=outline, width=max(1, int(width * S)))

def texto(d, x, y, s, tamanho=12.5, cor=TEXTO, peso="regular", container=None,
          modo="wrap", elemento="texto", alinhar="left"):
    """Desenha e registra. Devolve a altura ocupada."""
    if container is None:
        container = CONTEUDO
    w, linhas = registrar(elemento, s, tamanho, peso, container, modo)
    f = fonte_desenho(tamanho, peso)
    lh = tamanho * 1.45
    for i, linha in enumerate(linhas):
        lw = largura(linha, tamanho, peso)
        lx = x + (container - lw) / 2 if alinhar == "center" else \
             x + container - lw if alinhar == "right" else x
        d.text((lx * S, (y + i * lh) * S), linha, font=f, fill=cor)
    # sinaliza estouro com moldura vermelha
    ultimo = REGISTRO[-1]
    if ultimo["problema"] and "coluna estreita" not in ultimo["problema"]:
        rr(d, x - 3, y - 2, container + 6, lh * len(linhas) + 4, 6,
           outline=VERMELHO, width=1.5)
    return lh * len(linhas)

def altura_texto(s, tamanho, peso, container, modo="wrap"):
    linhas = quebrar(s, tamanho, peso, container) if modo == "wrap" else [s]
    return len(linhas) * tamanho * 1.45

def botao_w(rotulo):
    return largura(rotulo, 13, "bold") + 32

def chip_w(rotulo):
    return largura(rotulo, 12.5, "regular") + 26

def desenhar_botao(d, x, y, rotulo, primario=False, container=CONTEUDO,
                   elemento="botão", desativado=False):
    w = botao_w(rotulo)
    registrar(elemento, rotulo, 13, "bold", container - 32, "botao")
    fill = ACENTO if primario else (20, 28, 42) if desativado else ALTO
    rr(d, x, y, w, 37, 18, fill=fill,
       outline=None if primario else BORDA, width=1)
    cor = (255, 255, 255) if primario else (91, 99, 120) if desativado else (219, 226, 255)
    f = fonte_desenho(13, "bold")
    d.text(((x + 16) * S, (y + 9) * S), rotulo, font=f, fill=cor)
    if w > container + 0.5:
        rr(d, x - 2, y - 2, w + 4, 41, 19, outline=VERMELHO, width=1.5)
    return w

def desenhar_chip(d, x, y, rotulo, ativo=False, container=CONTEUDO,
                  elemento="chip"):
    w = chip_w(rotulo)
    registrar(elemento, rotulo, 12.5, "bold" if ativo else "regular",
              container - 26, "chip")
    rr(d, x, y, w, 34, 17, fill=ACENTO if ativo else ALTO,
       outline=None if ativo else BORDA, width=1)
    f = fonte_desenho(12.5, "bold" if ativo else "regular")
    d.text(((x + 13) * S, (y + 8) * S), rotulo, font=f,
           fill=(255, 255, 255) if ativo else (219, 226, 255))
    if w > container + 0.5:
        rr(d, x - 2, y - 2, w + 4, 38, 18, outline=VERMELHO, width=1.5)
    return w

def linha_itens(d, x, y, itens, largura_linha, tipo="botao", elemento="linha"):
    """Linha flex_wrap de botões/chips: quebra para baixo, nunca corta.
    itens: lista de (rotulo, ativo/primario[, desativado])."""
    larg_fn = botao_w if tipo == "botao" else chip_w
    alt = 37 if tipo == "botao" else 34
    cx, cy, linhas = x, y, 1
    for item in itens:
        rotulo, ativo = item[0], item[1]
        desativado = item[2] if len(item) > 2 else False
        w = larg_fn(rotulo)
        if cx > x and cx + w > x + largura_linha:
            cx = x; cy += alt + 8; linhas += 1
        if tipo == "botao":
            desenhar_botao(d, cx, cy, rotulo, ativo, largura_linha,
                           elemento, desativado)
        else:
            desenhar_chip(d, cx, cy, rotulo, ativo, largura_linha, elemento)
        cx += w + 8
    return linhas * alt + (linhas - 1) * 8

def altura_linha_itens(itens, largura_linha, tipo="botao"):
    larg_fn = botao_w if tipo == "botao" else chip_w
    alt = 37 if tipo == "botao" else 34
    cx, linhas = 0, 1
    for item in itens:
        w = larg_fn(item[0])
        if cx > 0 and cx + w > largura_linha:
            cx = 0; linhas += 1
        cx += w + 8
    return linhas * alt + (linhas - 1) * 8

def interruptor(d, x, y, ligado=True):
    rr(d, x, y, 48, 27, 13, fill=ACENTO if ligado else (42, 52, 68))
    kx = x + 24 if ligado else x + 3
    d.ellipse((kx * S, (y + 3) * S, (kx + 21) * S, (y + 24) * S),
              fill=(255, 255, 255))

def barra(d, x, y, w, fracao, h=7):
    rr(d, x, y, w, h, h / 2, fill=(30, 42, 51))
    if fracao > 0:
        rr(d, x, y, max(h, w * min(1.0, fracao)), h, h / 2, fill=CLARO)

# ---------- cartões por elementos ----------
# Elemento: tupla (tipo, ...) com altura calculável antes de desenhar.
def elem_altura(el, larg):
    tipo = el[0]
    if tipo == "titulo":
        return altura_texto(el[1], 14, "bold", larg)
    if tipo == "corpo":
        return altura_texto(el[1], el[2] if len(el) > 2 else 12.5,
                            "regular", larg)
    if tipo == "forte":
        return altura_texto(el[1], el[2], "bold", larg)
    if tipo == "linha":      # item_linha: rótulo e valor, cada um metade
        metade = (larg - 24 - 12) / 2
        return max(altura_texto(el[1], 12.5, "regular", metade),
                   altura_texto(el[2], 12.5, "regular", metade)) + 20
    if tipo == "botoes":
        return altura_linha_itens(el[1], larg, "botao")
    if tipo == "chips":
        return altura_linha_itens(el[1], larg, "chip")
    if tipo == "cores":
        return 34
    if tipo == "passo":      # kb_passo: rótulo flex_1 + botões - valor +
        return altura_texto(el[1], 12.5, "regular", larg - 150) + 7 + 7
    if tipo == "interruptor":
        return max(altura_texto(el[1], 13.5, "bold", larg - 60) +
                   (altura_texto(el[2], 11.5, "regular", larg - 60) if el[2] else 0),
                   27)
    if tipo == "barra":
        return el[2] if len(el) > 2 else 7
    if tipo == "custom":
        return el[1]
    if tipo == "espaco":
        return el[1]
    raise ValueError(tipo)

def elem_desenhar(d, el, x, y, larg, elemento="cartão"):
    tipo = el[0]
    if tipo == "titulo":
        return texto(d, x, y, el[1], 14, TEXTO, "bold", larg,
                     elemento=elemento + " · título")
    if tipo == "corpo":
        tam = el[2] if len(el) > 2 else 12.5
        cor = el[3] if len(el) > 3 else SUAVE
        return texto(d, x, y, el[1], tam, cor, "regular", larg,
                     elemento=elemento + " · texto")
    if tipo == "forte":
        return texto(d, x, y, el[1], el[2], el[3] if len(el) > 3 else TEXTO,
                     "bold", larg, elemento=elemento + " · valor")
    if tipo == "linha":
        metade = (larg - 24 - 12) / 2
        h = elem_altura(el, larg)
        rr(d, x, y, larg, h, 12, fill=(11, 21, 36), outline=BORDA)
        texto(d, x + 12, y + 10, el[1], 12.5, TEXTO, "regular", metade,
              elemento=elemento + " · linha rótulo")
        texto(d, x + 12 + metade + 12, y + 10, el[2], 12.5, SUAVE,
              "regular", metade, elemento=elemento + " · linha valor",
              alinhar="right")
        return h
    if tipo == "botoes":
        return linha_itens(d, x, y, el[1], larg, "botao",
                           elemento + " · botões")
    if tipo == "chips":
        return linha_itens(d, x, y, el[1], larg, "chip",
                           elemento + " · chips")
    if tipo == "cores":
        cores = [(0, 191, 166), (53, 224, 176), AZUL, ROXO, VERMELHO, AMARELO]
        cx = x
        for i, c in enumerate(cores):
            d.ellipse((cx * S, y * S, (cx + 30) * S, (y + 30) * S), fill=c,
                      outline=(255, 255, 255) if i == 1 else None, width=3)
            cx += 39
        desenhar_chip(d, cx, y - 2, t("Arco-íris"), False, larg,
                      elemento + " · chip arco-íris")
        return 34
    if tipo == "passo":
        rotulo, valor, fracao = el[1], el[2], el[3]
        cont_rot = larg - 150
        h_rot = texto(d, x, y + 8, rotulo, 12.5, SUAVE, "regular", cont_rot,
                      elemento=elemento + " · passo rótulo")
        bx = x + larg - 37
        desenhar_botao(d, bx, y, "+", False, larg, elemento + " · passo +")
        vw = largura(valor, 13, "bold")
        texto(d, bx - 8 - vw, y + 8, valor, 13, CLARO, "bold", vw + 1,
              "nowrap", elemento + " · passo valor")
        desenhar_botao(d, bx - 16 - vw - 37, y, "-", False, larg,
                       elemento + " · passo -")
        barra(d, x, y + 37 + 7, larg, fracao)
        return elem_altura(el, larg)
    if tipo == "interruptor":
        cont = larg - 60
        cy = y
        cy += texto(d, x, cy, el[1], 13.5, TEXTO, "bold", cont,
                    elemento=elemento + " · interruptor título")
        if el[2]:
            texto(d, x, cy, el[2], 11.5, SUAVE, "regular", cont,
                  elemento=elemento + " · interruptor sub")
        interruptor(d, x + larg - 48, y, el[3] if len(el) > 3 else True)
        return elem_altura(el, larg)
    if tipo == "barra":
        barra(d, x, y, larg, el[1], el[2] if len(el) > 2 else 7)
        return el[2] if len(el) > 2 else 7
    if tipo == "custom":
        el[2](d, x, y, larg)
        return el[1]
    if tipo == "espaco":
        return el[1]
    raise ValueError(tipo)

def cartao(d, x, y, w, elementos, pad=17, gap=11, elemento="cartão",
           fill=CARTAO, borda=BORDA):
    inner = w - 2 * pad
    alturas = [elem_altura(el, inner) for el in elementos]
    h = 2 * pad + sum(alturas) + gap * (len(elementos) - 1)
    rr(d, x, y, w, h, 18, fill=fill, outline=borda)
    cy = y + pad
    for el, ah in zip(elementos, alturas):
        elem_desenhar(d, el, x + pad, cy, inner, elemento)
        cy += ah + gap
    return h

def grade2_altura(esq, dir_, pad=17, gap=11):
    metade = (CONTEUDO - 14) / 2
    def alt(els):
        inner = metade - 2 * pad
        return 2 * pad + sum(elem_altura(e, inner) for e in els) + \
            gap * (len(els) - 1)
    return max(alt(esq), alt(dir_))

def grade2(d, x, y, esq, dir_, elemento="grade", pad=17, gap=11):
    metade = (CONTEUDO - 14) / 2
    cartao(d, x, y, metade, esq, pad, gap, elemento + " esquerdo")
    cartao(d, x + metade + 14, y, metade, dir_, pad, gap,
           elemento + " direito")
    return grade2_altura(esq, dir_, pad, gap)

def nota(d, x, y, s, elemento="nota"):
    inner = CONTEUDO - 28
    h = altura_texto(s, 12.5, "regular", inner) + 24
    rr(d, x, y, CONTEUDO, h, 14, fill=(12, 43, 38), outline=(46, 90, 82))
    texto(d, x + 14, y + 12, s, 12.5, (167, 243, 208), "regular", inner,
          elemento=elemento)
    return h

# ---------- desenhos de aparelho ----------
def desenho_mouse(d, x, y):
    rr(d, x, y, 104, 164, 52, fill=(18, 24, 48), outline=(94, 234, 212),
       width=1.5)
    d.line(((x + 52) * S, y * S, (x + 52) * S, (y + 60) * S),
           fill=(29, 58, 61), width=3)
    rr(d, x + 44, y + 19, 16, 33, 8, outline=ACENTO, width=1.5)
    rr(d, x + 37, y + 67, 30, 9, 4, fill=(0, 194, 168))
    d.ellipse(((x + 35) * S, (y + 99) * S, (x + 69) * S, (y + 133) * S),
              outline=ACENTO, width=3)
    d.ellipse(((x + 46) * S, (y + 110) * S, (x + 58) * S, (y + 122) * S),
              fill=(94, 234, 212))

FILEIRAS_KB = [
    ["Esc", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "⌫", "Del"],
    ["Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\", "PgUp"],
    ["Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter", "PgDn"],
    ["Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift", "↑", "End"],
    ["Ctrl", "Win", "Alt", "Space", "Alt", "Fn", "←", "↓", "→"],
]
def desenho_teclado(d, x, y, larg=CONTEUDO, pintar=False):
    """Cartão com o desenho do K86: teclas de 46 fixas e flexíveis."""
    pad = 16
    inner = larg - 2 * pad
    h = 2 * pad + 34 + 12 + 5 * 34 + 4 * 5
    rr(d, x, y, larg, h, 18, fill=CARTAO, outline=BORDA)
    # botão giratório no canto, como no desenho do app
    d.ellipse(((x + larg - pad - 34) * S, (y + pad) * S,
               (x + larg - pad) * S, (y + pad + 34) * S),
              fill=ALTO, outline=ACENTO, width=3)
    texto(d, x + pad, y + pad + 6, "Attack Shark K86", 13, SUAVE, "bold",
          inner - 46, "nowrap", "desenho teclado · nome")
    cy = y + pad + 46
    cores_pintura = [ACENTO, AZUL, ROXO, AMARELO, VERMELHO, CLARO]
    for fi, fileira in enumerate(FILEIRAS_KB):
        n = len(fileira)
        # teclas largas flexíveis: Space e Enter/Shift/Caps/Tab/⌫
        largas = {"Space": 5.2, "Enter": 1.9, "Shift": 1.7, "Caps": 1.5,
                  "Tab": 1.3, "⌫": 1.6, "Ctrl": 1.2, "Alt": 1.2}
        pesos = [largas.get(k, 1.0) for k in fileira]
        disp = inner - 5 * (n - 1)
        unidade = disp / sum(pesos)
        cx = x + pad
        for ki, tecla in enumerate(fileira):
            kw = unidade * pesos[ki]
            if pintar and (fi * 7 + ki) % 3 == 0:
                c = cores_pintura[(fi + ki) % len(cores_pintura)]
                fill = tuple(v // 3 for v in c); borda = c
            elif tecla in ("W", "A", "S", "D"):
                fill, borda = CLARO, CLARO
            elif tecla == "Esc":
                fill, borda = (59, 45, 92), BORDA
            else:
                fill, borda = ALTO, BORDA
            rr(d, cx, cy, kw, 34, 7, fill=fill, outline=borda)
            if tecla != "Space":
                cor = (7, 16, 24) if tecla in ("W", "A", "S", "D") and not pintar else TEXTO
                registrar("desenho teclado · tecla", tecla, 11, "regular",
                          kw, "nowrap")
                f = fonte_desenho(11, "regular")
                tw = largura(tecla, 11)
                d.text(((cx + (kw - tw) / 2) * S, (cy + 9) * S), tecla,
                       font=f, fill=cor)
            cx += kw + 5
        cy += 39
    return h

def desenho_controle(d, x, y, w, h):
    """Pro 3 simplificado no dock, à direita do painel."""
    cx, cy = x + w / 2, y + h / 2 - 30
    rr(d, cx - 190, cy - 105, 380, 190, 80, fill=(222, 228, 238),
       outline=(160, 170, 190))
    rr(d, cx - 150, cy - 128, 84, 34, 12, fill=(150, 160, 180))
    rr(d, cx + 66, cy - 128, 84, 34, 12, fill=(150, 160, 180))
    # direcional
    rr(d, cx - 150, cy - 62, 30, 84, 6, fill=(120, 130, 150))
    rr(d, cx - 177, cy - 35, 84, 30, 6, fill=(120, 130, 150))
    for bx, by, rot, cor in [(cx + 118, cy - 78, "Y", (120, 130, 150)),
                             (cx + 158, cy - 38, "X", (120, 130, 150)),
                             (cx + 118, cy + 2, "A", ACENTO),
                             (cx + 78, cy - 38, "B", VERMELHO)]:
        d.ellipse(((bx - 19) * S, (by - 19) * S, (bx + 19) * S, (by + 19) * S),
                  fill=(240, 244, 250), outline=cor, width=3)
        f = fonte_desenho(13, "bold")
        d.text(((bx - 8) * S, (by - 12) * S), rot, font=f, fill=cor)
    for ax in (cx - 78, cx + 34):
        d.ellipse(((ax - 36) * S, (cy + 6) * S, (ax + 36) * S, (cy + 78) * S),
                  fill=(30, 40, 56), outline=(120, 130, 150), width=3)
        d.ellipse(((ax - 17) * S, (cy + 25) * S, (ax + 17) * S, (cy + 59) * S),
                  fill=(52, 66, 88))
    texto(d, cx - 60, cy - 78, "8BitDo Pro 3", 11, (90, 100, 120), "bold",
          120, "nowrap", "desenho controle · nome", alinhar="center")
    # dock
    rr(d, cx - 160, cy + 92, 320, 62, 16, fill=(16, 24, 39), outline=BORDA)
    texto(d, cx - 60, cy + 108, "8BitDo", 17, CLARO, "bold", 120, "nowrap",
          "desenho controle · dock", alinhar="center")
    rr(d, cx - 70, cy + 138, 140, 5, 2, fill=CLARO)

# ---------- menu lateral e cabeçalho ----------
NAV = {
    "mouse": ["Início", "DPI e taxa", "Botões", "Perfis", "Ajustes"],
    "teclado": ["Visão geral", "Iluminação", "Cor por tecla", "Remapeamento",
                "Macros", "Tela TFT", "Ajustes"],
    "controle": ["Controle", "Ajustes"],
    "logitech": ["Logitech", "Ajustes"],
    "headset": ["Headset", "Ajustes"],
    "webcam": ["Webcam", "Ajustes"],
    "microfone": ["Microfone", "Ajustes"],
    "powerplay": ["Powerplay", "Ajustes"],
}

def aparelhos():
    return [
        ("mouse", "Darmoshark M3",
         t("Mouse · {} · carregando · {}%", t("receptor 2,4 GHz"), 86)),
        ("teclado", "Attack Shark K86", t("Teclado · cabo USB · {}%", 64)),
        ("controle", "8BitDo Pro 3", t("Controle · no dock · carregando")),
        ("logitech", "Logitech", t("{} · {} · {}%", t("Mouse"), t("Receptor"), 78)),
        ("headset", "Logitech G733", t("Headset · {}%", 72)),
        ("webcam", "Logitech Brio", t("Webcam · UVC pelo Windows")),
        ("microfone", "Blue Yeti X", t("Microfone · USB Audio pelo Windows")),
        ("powerplay", "Logitech Powerplay", t("Mousepad com carga · catalogado")),
    ]

def menu_lateral(img, aparelho_ativo, aba_ativa, incluir_logitech=False):
    camada = Image.new("RGB", (MENU * S, 1400 * S), LADO)
    d = ImageDraw.Draw(camada)
    x, w = 16, MENU - 32     # respiro 16, largura útil 184
    y = 20
    rr(d, x, y, 38, 38, 12, fill=(18, 58, 58), outline=ACENTO)
    try:
        icone = Image.open(os.path.join(ROOT, "assets", "icon.png")).convert("RGBA")
        icone = icone.resize((30 * S, 30 * S), Image.LANCZOS)
        camada.paste(icone, (int((x + 4) * S), int((y + 4) * S)), icone)
        d = ImageDraw.Draw(camada)
    except Exception:
        d.ellipse(((x + 11) * S, (y + 11) * S, (x + 27) * S, (y + 27) * S),
                  outline=CLARO, width=3)
    texto(d, x + 49, y - 2, "Perin", 20, TEXTO, "bold", w - 49, "nowrap",
          "menu · marca")
    texto(d, x + 49, y + 25, t("periféricos no PC"), 11, SUAVE, "regular",
          w - 49, "nowrap", "menu · subtítulo da marca")
    y += 38 + 14
    for chave, nome, sub in aparelhos():
        if chave == "logitech" and not incluir_logitech:
            continue
        if chave in ("headset", "webcam", "microfone", "powerplay") \
                and chave != aparelho_ativo:
            continue
        ativo = chave == aparelho_ativo
        sub_h = altura_texto(sub, 11, "regular", w - 24)
        h = 22 + 13 * 1.45 + 3 + sub_h
        rr(d, x, y, w, h, 14, fill=VERDE_ESC if ativo else CARTAO,
           outline=ACENTO if ativo else BORDA)
        d.ellipse(((x + 12) * S, (y + 16) * S, (x + 19) * S, (y + 23) * S),
                  fill=CLARO)
        texto(d, x + 26, y + 11, nome, 13, TEXTO, "bold", w - 24 - 14,
              "wrap", "menu · aparelho nome")
        texto(d, x + 12, y + 11 + 13 * 1.45 + 3, sub, 11, SUAVE, "regular",
              w - 24, "wrap", "menu · aparelho sub")
        y += h + 8
    y += 6
    for rotulo_pt in NAV[aparelho_ativo]:
        rotulo = t(rotulo_pt)
        ativo = rotulo_pt == aba_ativa
        h = 20 + 13 * 1.45
        if ativo:
            rr(d, x, y, w, h, 11, fill=(14, 74, 66))
        texto(d, x + 12, y + 10, rotulo, 13,
              (255, 255, 255) if ativo else (170, 178, 213),
              "bold" if ativo else "regular", w - 24, "wrap",
              "menu · aba")
        y += h + 5
    # rodapé depois do respiro flexível; se não couber, rola junto
    rodape_y = max(y + 14, H - 20 - 36 - 8 - 2 * 11 * 1.45)
    texto(d, x, rodape_y, t("Sem conta, sem nuvem.\nTudo fica no aparelho."),
          11, SUAVE, "regular", w, "wrap", "menu · rodapé")
    texto(d, x, rodape_y + 2 * 11 * 1.45 + 8, t("Apoie no Ko-fi"), 12.5,
          CLARO, "bold", w, "wrap", "menu · Ko-fi")
    total = rodape_y + 2 * 11 * 1.45 + 8 + 12.5 * 1.45 + 20
    img.paste(camada.crop((0, 0, MENU * S, H * S)), (0, 0))
    d2 = ImageDraw.Draw(img)
    d2.line((MENU * S, 0, MENU * S, H * S), fill=BORDA, width=2)
    if total > H:   # menu rola no app
        alt = H * H / total
        rr(d2, MENU - 7, 6, 4, alt, 2, fill=(70, 90, 110))
    return total

ROTULO_RECONSTRUCAO = {
    "pt": "RECONSTRUÇÃO · não é captura real",
    "en": "RECONSTRUCTION · not a real screenshot",
    "es": "RECONSTRUCCIÓN · no es captura real",
}

def selo_reconstrucao(img, y=None):
    d = ImageDraw.Draw(img)
    s = ROTULO_RECONSTRUCAO[LANG]
    w = largura(s, 10.5, "bold") + 20
    if y is None:
        y = H - 30
    rr(d, W - w - 10, y, w, 21, 10, fill=(43, 32, 12),
       outline=(140, 110, 40))
    texto(d, W - w, y + 4, s, 10.5, AMARELO, "bold", w - 20, "nowrap",
          "selo de reconstrução", alinhar="center")

def tela_base(aparelho, aba, titulo, subtitulo, pilula, desenhar_conteudo,
              incluir_logitech=False):
    """Janela 1024x680: menu, cabeçalho com pílula e conteúdo rolável."""
    img = Image.new("RGB", (W * S, H * S), FUNDO)
    d = ImageDraw.Draw(img)
    # brilho de fundo como no app
    d.ellipse(((W - 220) * S, -340 * S, (W + 250) * S, 170 * S),
              fill=(9, 30, 29))
    menu_lateral(img, aparelho, aba, incluir_logitech)
    d = ImageDraw.Draw(img)
    # pílula de ligação à direita do cabeçalho
    pil_w = largura(pilula, 12.5, "bold") + 42
    titulo_cont = CONTEUDO - 16 - pil_w
    y = 24
    h_tit = texto(d, CX, y, titulo, 25, TEXTO, "bold", titulo_cont, "wrap",
                  "cabeçalho · título")
    cy = y + h_tit
    if subtitulo:
        cy += 4 + texto(d, CX, cy + 4, subtitulo, 13, SUAVE, "regular",
                        titulo_cont, "wrap", "cabeçalho · subtítulo")
    px = CX + CONTEUDO - pil_w
    rr(d, px, y, pil_w, 34, 17, fill=VERDE_ESC, outline=(29, 92, 77))
    d.ellipse(((px + 13) * S, (y + 13) * S, (px + 21) * S, (y + 21) * S),
              fill=CLARO)
    texto(d, px + 29, y + 8, pilula, 12.5, (94, 234, 212), "bold",
          pil_w - 42, "nowrap", "cabeçalho · pílula")
    conteudo_y = max(cy, y + 34) + 14
    # conteúdo desenhado numa camada alta e recortado na janela
    camada = Image.new("RGBA", (CONTEUDO * S, 2600 * S), (0, 0, 0, 0))
    dc = ImageDraw.Draw(camada)
    total = desenhar_conteudo(dc, 0, 0)
    visivel = H - conteudo_y - 24
    recorte = camada.crop((0, 0, CONTEUDO * S, int(visivel * S)))
    img.paste(recorte, (CX * S, int(conteudo_y * S)), recorte)
    d = ImageDraw.Draw(img)
    if total > visivel:
        alt = max(40, visivel * visivel / total)
        rr(d, W - 16, conteudo_y + 4, 5, alt, 2, fill=(70, 90, 110))
    selo_reconstrucao(img)
    return img, total, visivel

# ---------- telas do mouse ----------
def niveis_dpi(d, x, y, ativo=2):
    valores = ["400", "800", "1600", "3200", "6400"]
    nomes = ["vermelho", "azul", "verde", "roxo", "amarelo"]
    cores = [VERMELHO, AZUL, (53, 208, 127), ROXO, AMARELO]
    w = (CONTEUDO - 4 * 8) / 5
    h = 12 * 2 + 10 + 5 + 17 * 1.45 + 5 + 12 * 1.45
    for i, (v, nome, cor) in enumerate(zip(valores, nomes, cores)):
        cx = x + i * (w + 8)
        sel = i == ativo
        rr(d, cx, y, w, h, 18, fill=(23, 53, 47) if sel else CARTAO,
           outline=cor if sel else BORDA, width=1.5 if sel else 1)
        d.ellipse(((cx + w / 2 - 5) * S, (y + 12) * S,
                   (cx + w / 2 + 5) * S, (y + 22) * S), fill=cor)
        texto(d, cx + 12, y + 27, v, 17, TEXTO, "bold", w - 24, "nowrap",
              "níveis DPI · valor", alinhar="center")
        texto(d, cx + 12, y + 27 + 17 * 1.45 + 5,
              t("ativo") if sel else t(nome), 12, SUAVE, "regular", w - 24,
              "nowrap", "níveis DPI · nome da cor", alinhar="center")
    return h

def conteudo_inicio(d, x, y):
    cy = y
    # hero
    hero_h = 212
    rr(d, x, cy, CONTEUDO, hero_h, 26, fill=(16, 42, 48), outline=(46, 90, 82))
    desenho_mouse(d, x + 24, cy + 24)
    tx = x + 24 + 104 + 28
    tw = CONTEUDO - 24 - 104 - 28 - 24
    texto(d, tx, cy + 34, "Darmoshark M3", 34, TEXTO, "bold", tw, "wrap",
          "início hero · nome")
    desc = t("Sensor PAW3395 · {}\nConfiguração salva na memória do mouse.",
             t("receptor 2,4 GHz, carregando pelo cabo"))
    texto(d, tx, cy + 34 + 34 * 1.45 + 9, desc, 14, (154, 163, 199),
          "regular", tw, "wrap", "início hero · descrição")
    tags = [("26000 DPI", False), ("1000 Hz", False),
            (t("Perfil {}", "").strip() + " Jogo", False),
            ("Firmware 1.4", False)]
    # tags do hero: pílulas próprias, texto forte 13 com respiro 13
    tag_y = cy + hero_h - 58
    cx = tx
    for rotulo, _ in tags:
        w = largura(rotulo, 13, "bold") + 26
        if cx > tx and cx + w > tx + tw:
            cx = tx; tag_y += 40
        registrar("início hero · tag", rotulo, 13, "bold", tw - 26, "chip")
        rr(d, cx, tag_y, w, 33, 10, fill=(11, 21, 36), outline=(29, 92, 77))
        f = fonte_desenho(13, "bold")
        d.text(((cx + 13) * S, (tag_y + 7) * S), rotulo, font=f, fill=TEXTO)
        cx += w + 8
    cy += hero_h + 14
    # quatro medidores
    medidores = [
        (t("BATERIA"), "86%", t("carregando, 100% em cerca de {}, aprendendo", "35 min"),
         t("última leitura às {}", "14:32")),
        (t("DPI ATUAL"), "1600", t("nível {} de 5", 3), None),
        (t("TAXA DE RESPOSTA"), "1000 Hz", t("{} ms entre relatórios", 1), None),
        (t("CONEXÃO"), t("Carregando"), t("leitura pelo receptor, carga pelo cabo"), None),
    ]
    mw = (CONTEUDO - 3 * 12) / 4
    inner = mw - 32
    def med_h(m):
        tam_valor = 20 if len(m[1]) > 7 else 27
        h = 32 + 11 * 1.45 + 4 + tam_valor * 1.45 + 4 + \
            altura_texto(m[2], 12.5, "regular", inner)
        if m[3]:
            h += 4 + altura_texto(m[3], 11.5, "regular", inner) + 6 + 7
        return h
    mh = max(med_h(m) for m in medidores)
    for i, m in enumerate(medidores):
        mx = x + i * (mw + 12)
        rr(d, mx, cy, mw, mh, 18, fill=CARTAO, outline=BORDA)
        texto(d, mx + 16, cy + 16, m[0], 11, SUAVE, "bold", inner, "wrap",
              "início medidor · rótulo")
        tam_valor = 20 if len(m[1]) > 7 else 27
        texto(d, mx + 16, cy + 16 + 11 * 1.45 + 4, m[1], tam_valor, TEXTO,
              "bold", inner, "nowrap", "início medidor · valor")
        sy = cy + 16 + 11 * 1.45 + 4 + tam_valor * 1.45 + 4
        sy += texto(d, mx + 16, sy, m[2], 12.5, SUAVE, "regular", inner,
                    "wrap", "início medidor · sub")
        if m[3]:
            sy += 4 + texto(d, mx + 16, sy + 4, m[3], 11.5, (107, 114, 136),
                            "regular", inner, "wrap",
                            "início medidor · última leitura")
            barra(d, mx + 16, sy + 6, inner, 0.86)
    cy += mh + 14
    cy += niveis_dpi(d, x, cy)
    # variantes de estado medidas sem desenho
    for chave in ["Receptor", "Dormindo", "Nenhuma", "sem leitura agora",
                  "ligue o receptor ou o cabo", "mova o mouse para acordar",
                  "2,4 GHz, sem fio", "na bateria, pelo cabo",
                  "sem leitura de bateria ainda", "previsão desligada nos Ajustes",
                  "carga completa"]:
        medir_variante("início medidor", t(chave), 12.5, "regular", inner)
    medir_variante("início medidor sub",
                   t("última leitura às {}, valor mantido", "14:32"),
                   11.5, "regular", inner)
    medir_variante("cabeçalho pílula", t("Receptor sem ligação, mova o mouse"),
                   12.5, "bold", 754, "nowrap")
    medir_variante("cabeçalho pílula", t("Mouse não encontrado"),
                   12.5, "bold", 754, "nowrap")
    return cy - y

def conteudo_dpi(d, x, y):
    cy = y
    cy += texto(d, x, cy,
                t("Toque num nível para deixar ativo. O ajuste fino muda o valor do nível selecionado."),
                13, SUAVE, "regular", CONTEUDO, "wrap", "DPI · intro") + 14
    cy += niveis_dpi(d, x, cy) + 14
    # cartão do ajuste fino: título flex_1 + valor fixo, barra
    cy += cartao(d, x, cy, CONTEUDO, [
        ("custom", 15 * 1.45, lambda d2, ex, ey, larg: (
            texto(d2, ex, ey, t("Ajuste fino do nível ativo"), 15, TEXTO,
                  "bold", larg - largura("26000 DPI", 15, "bold") - 8, "wrap",
                  "DPI ajuste fino · título"),
            texto(d2, ex + larg - largura("26000 DPI", 15, "bold"), ey,
                  "26000 DPI", 15, CLARO, "bold",
                  largura("26000 DPI", 15, "bold") + 1, "nowrap",
                  "DPI ajuste fino · valor"))),
        ("barra", 0.06, 8),
    ], pad=18, gap=10, elemento="DPI ajuste fino") + 14
    # linha dos passos: 4 botões fixos + texto flex_1 min_w 180.
    # É a linha da captura quebrada: medir o texto no espaço que sobra.
    botoes = [("- 400", False), ("- 50", False), ("+ 50", False), ("+ 400", False)]
    larg_botoes = sum(botao_w(b[0]) for b in botoes) + 4 * 8
    sobra = CONTEUDO - larg_botoes
    bx = x
    for rotulo, _ in botoes:
        bx += desenhar_botao(d, bx, cy, rotulo, False, CONTEUDO,
                             "DPI passos · botão") + 8
    texto(d, bx, cy + 8, t("de 100 a 26.000, em passos de 50"), 12, SUAVE,
          "regular", max(sobra, 180), "wrap",
          "DPI passos · texto ao lado dos botões (flex_1, min 180)")
    registrar("DPI passos · espaço que sobra na linha", f"{sobra:.0f}px",
              12, "regular", 180, "nowrap")
    cy += 37 + 14
    # cartão da taxa: chips fixos de 110 + botão salvar, flex_wrap
    taxas = [("125 Hz", False), ("500 Hz", False), ("1000 Hz", True)]
    def linha_taxa(d2, ex, ey, larg):
        cx = ex
        for rotulo, sel in taxas:
            rr(d2, cx, ey, 110, 40, 12,
               fill=(14, 74, 66) if sel else CARTAO,
               outline=ACENTO if sel else BORDA)
            texto(d2, cx, ey + 9, rotulo, 14,
                  (255, 255, 255) if sel else (170, 178, 213), "bold", 110,
                  "nowrap", "DPI taxa · opção fixa 110", alinhar="center")
            cx += 118
        salvar = t("Salvar no mouse")
        desenhar_botao(d2, ex + larg - botao_w(salvar), ey + 1, salvar, True,
                       larg, "DPI taxa · salvar")
        # soma da linha: 3x110 + gaps + botão contra o cartão interno
        registrar("DPI taxa · soma da linha (354 + botão)",
                  salvar, 13, "bold", larg - 354, "botao")
    cy += cartao(d, x, cy, CONTEUDO, [
        ("custom", 15 * 1.45, lambda d2, ex, ey, larg: texto(
            d2, ex, ey, t("Taxa de resposta"), 15, TEXTO, "bold", larg,
            "wrap", "DPI taxa · título")),
        ("custom", 40, linha_taxa),
    ], pad=18, gap=12, elemento="DPI taxa")
    medir_variante("DPI salvar", t("Salvando no mouse…"), 13, "bold",
                   CONTEUDO - 36 - 354 - 32, "botao")
    return cy - y

def conteudo_botoes(d, x, y):
    cy = y
    cy += texto(d, x, cy,
                t("Nesta versão os botões são só leitura dos padrões. O remapeamento entra depois de confirmar a leitura dos botões no seu M3."),
                13, SUAVE, "regular", CONTEUDO, "wrap", "botões · intro") + 12
    pares = [("Esquerdo", "Clique esquerdo"), ("Direito", "Clique direito"),
             ("Roda", "Clique do meio"), ("Botão de DPI", "Trocar nível de DPI"),
             ("Lateral frente", "Avançar"), ("Lateral trás", "Voltar")]
    for nome_pt, funcao_pt in pares:
        nome, funcao = t(nome_pt), t(funcao_pt)
        fw = largura(funcao, 13.5)
        h = max(14.5, 13.5) * 1.45 + 30
        rr(d, x, cy, CONTEUDO, h, 18, fill=CARTAO, outline=BORDA)
        texto(d, x + 18, cy + 15, nome, 14.5, TEXTO, "bold",
              CONTEUDO - 36 - 10 - fw, "wrap", "botões · nome")
        texto(d, x + CONTEUDO - 18 - fw, cy + 15, funcao, 13.5, SUAVE,
              "regular", fw + 1, "nowrap", "botões · função")
        cy += h + 12
    return cy - y - 12

def conteudo_perfis(d, x, y):
    cy = y
    cy += texto(d, x, cy, t("Perfis guardados na memória do mouse. Toque para trocar."),
                13, SUAVE, "regular", CONTEUDO, "wrap", "perfis · intro") + 14
    nomes = ["Trabalho", "Jogo", "Edição"]  # padrão salvo, não traduzido
    pw = (CONTEUDO - 2 * 12) / 3
    inner = pw - 44
    ph = 44 + 20 * 1.45 + 6 + 12.5 * 1.45
    for i, nome in enumerate(nomes):
        px = x + i * (pw + 12)
        ativo = i == 1
        rr(d, px, cy, pw, ph, 20, fill=(23, 53, 47) if ativo else ALTO,
           outline=ACENTO if ativo else BORDA)
        texto(d, px + 22, cy + 22, nome, 20, TEXTO, "bold", inner, "wrap",
              "perfis · nome", alinhar="center")
        texto(d, px + 22, cy + 22 + 20 * 1.45 + 6,
              t("ativo agora") if ativo else t("toque para usar"), 12.5,
              SUAVE, "regular", inner, "wrap", "perfis · estado",
              alinhar="center")
    cy += ph + 14
    cy += linha_itens(d, x, cy, [(t("Exportar perfil"), False),
                                 (t("Importar perfil"), False)],
                      CONTEUDO, "botao", "perfis · ações")
    for chave in ["Trocando de perfil…", "Esse arquivo não é um perfil do Perin.",
                  "Não consegui gravar o arquivo do perfil.",
                  "Perfil importado. Toque em Salvar no mouse para gravar."]:
        medir_variante("perfis aviso", t(chave), 13, "bold", CONTEUDO - 28)
    medir_variante("perfis aviso caminho longo",
                   t("Perfil exportado para {}.",
                     "C:\\Users\\harle\\Documentos\\perfil-perin.json"),
                   13, "bold", CONTEUDO - 28)
    return cy - y

# ---------- telas do teclado K86 ----------
def conteudo_kb_geral(d, x, y):
    cy = y
    cy += desenho_teclado(d, x, cy) + 14
    esq = [("titulo", t("Bateria")),
           ("forte", "64%", 38),
           ("barra", 0.64, 9),
           ("corpo", t("carregando, 100% em cerca de {}, aprendendo", "1 h"), 12),
           ("corpo", t("Carregando inferido pela presença do cabo USB. O percentual é o da última leitura pelo receptor 2,4 GHz."), 11.5, (107, 114, 136)),
           ("corpo", t("última leitura às {} pelo receptor 2,4 GHz", "14:32"), 11.5, (107, 114, 136))]
    dir_ = [("titulo", t("Conexão e modo")),
            ("linha", t("Conexão"), t("Cabo USB, carregando")),
            ("linha", t("Família do aparelho"), "YC3121"),
            ("linha", "Firmware", t("só pelo oficial")),
            ("linha", t("Perfil ativo"), t("{} de 3", 1))]
    cy += grade2(d, x, cy, esq, dir_, "K86 geral", gap=9) + 14
    luz = t("{}, brilho {}%, laterais {}.", t("Efeito {}", 3), 75, t("ligadas"))
    esq2 = [("titulo", t("Iluminação atual")),
            ("corpo", luz, 12.5),
            ("botoes", [(t("Abrir iluminação"), False)])]
    dir2 = [("titulo", t("Tela TFT")),
            ("corpo", t("Mostrando {}. Imagem e GIF na aba própria.",
                        t("relógio e bateria")), 12.5),
            ("botoes", [(t("Abrir tela TFT"), False)])]
    cy += grade2(d, x, cy, esq2, dir2, "K86 geral atalhos", gap=9) + 14
    cy += nota(d, x, cy, t("Configuração por cabo USB. Por 2,4 GHz e Bluetooth, o K86 continua digitando normal, mas configurar fica para depois. Firmware só pelo programa oficial."),
               "K86 geral · nota")
    metade_inner = (CONTEUDO - 14) / 2 - 34
    for chave in ["No cabo USB, sem leitura de bateria ainda. O percentual vem pelo receptor 2,4 GHz.",
                  "Teclado dormindo ou desligado no receptor. Acorde ele para ler a bateria.",
                  "Sem leitura ainda. A bateria vem pelo receptor 2,4 GHz, confira se ele está no USB e o teclado em 2,4 GHz.",
                  "última leitura: sem leitura ainda",
                  "sem leitura de iluminação ainda", "identificada na leitura"]:
        medir_variante("K86 geral bateria", t(chave), 12, "regular", metade_inner)
    for chave in ["receptor 2,4 GHz, carregando pelo cabo", "Cabo USB, carga completa",
                  "Receptor 2,4 GHz", "sem ligação"]:
        medir_variante("K86 geral conexão valor", t(chave), 12.5, "regular",
                       (metade_inner - 36) / 2)
    medir_variante("cabeçalho pílula", t("No cabo USB, carga completa"),
                   12.5, "bold", CONTEUDO, "nowrap")
    medir_variante("cabeçalho pílula", t("Teclado não encontrado"),
                   12.5, "bold", CONTEUDO, "nowrap")
    return cy - y

def conteudo_kb_luz(d, x, y):
    efeitos = [(t("Efeito {}", i), i == 3) for i in range(21)]
    esq = [("titulo", t("Efeito das teclas")),
           ("corpo", t("21 efeitos do aparelho, com cor ou arco-íris."), 12),
           ("chips", efeitos),
           ("passo", t("Brilho"), "75%", 0.75),
           ("passo", t("Velocidade"), "2", 0.5),
           ("passo", t("Opção do efeito"), "1", 0.07),
           ("botoes", [(t("Salvar iluminação"), True)])]
    dir_ = [("titulo", t("Cor")),
            ("corpo", t("Cor do efeito e das laterais."), 12),
            ("cores",),
            ("titulo", t("Laterais")),
            ("linha", t("Laterais"), t("{} · brilho {}%", t("Efeito {}", 2), 50)),
            ("passo", t("Efeito das laterais"), "2", 0.1),
            ("passo", t("Brilho das laterais"), "50%", 0.5),
            ("passo", t("Velocidade das laterais"), "1", 0.33),
            ("cores",),
            ("botoes", [(t("Salvar laterais"), True)])]
    cy = y + grade2(d, x, y, esq, dir_, "iluminação", gap=12) + 14
    cy += nota(d, x, cy, t("Salvar grava no teclado e lê de volta para confirmar. Sem confirmação, o Perin avisa em vez de fingir que salvou."),
               "iluminação · nota")
    metade_inner = (CONTEUDO - 14) / 2 - 34
    medir_variante("iluminação chip", t("Personalizado"), 12.5, "regular",
                   metade_inner - 26, "chip")
    medir_variante("iluminação botão", t("Iluminação salva"), 13, "bold",
                   metade_inner - 32, "botao")
    medir_variante("iluminação botão", t("Laterais salvas"), 13, "bold",
                   metade_inner - 32, "botao")
    return cy - y

def conteudo_kb_teclas(d, x, y):
    cy = y + desenho_teclado(d, x, y, pintar=True) + 14
    esq = [("titulo", t("Pintar teclas")),
           ("corpo", t("Toque nas teclas para pintar no efeito Personalizado."), 12.5),
           ("cores",)]
    dir_ = [("titulo", t("Aplicar")),
            ("corpo", t("{} teclas pintadas. Exemplo da prévia: WASD verde-água, setas azuis, Esc vermelho.", 9), 12.5),
            ("botoes", [(t("Aplicar no teclado"), True),
                        (t("Limpar pintura"), False)])]
    cy += grade2(d, x, cy, esq, dir_, "cor por tecla", gap=12) + 14
    cy += nota(d, x, cy, t("Aplicar troca a iluminação para o modo Personalizado e grava as cores com leitura de volta. As teclas fora do desenho lido continuam como estão no aparelho."),
               "cor por tecla · nota")
    return cy - y

def conteudo_kb_mapa(d, x, y):
    cy = y
    perfis = [(t("Perfil {}", i + 1), i == 0) for i in range(3)] + \
             [(t("Camada Fn"), False)]
    cy += linha_itens(d, x, cy, perfis, CONTEUDO, "chip",
                      "remapeamento · perfis") + 14
    cy += desenho_teclado(d, x, cy) + 14
    funcoes = [(r, False) for r in
               ["Esc", "Tab", "Caps", "Enter", "Space", "Backspace", "Del",
                "Home", "End", "PgUp", "PgDn", "Left", "Right", "Up", "Down",
                "LCtrl", "LShift", "LAlt", "LWin"]] + \
              [(chr(65 + i), False) for i in range(26)] + \
              [(t(r), False) for r in ["Volume mais", "Volume menos", "Mudo",
                                       "Tocar e pausar", "Próxima faixa",
                                       "Faixa anterior"]] + \
              [(t("Macro {}", 1), False), (t("Desligar tecla"), False)]
    esq = [("titulo", t("Teclas alteradas")),
           ("corpo", t("Nenhuma tecla alterada nesta camada, pela leitura atual."), 12.5)]
    dir_ = [("titulo", t("Trocar uma tecla")),
            ("corpo", t("Escolha a tecla no desenho, depois a função nova."), 12.5),
            ("corpo", t("Nenhuma função nova escolhida ainda."), 12.5),
            ("chips", funcoes),
            ("botoes", [(t("Aplicar no teclado"), True),
                        (t("Exportar perfil"), False),
                        (t("Importar"), False)])]
    cy += grade2(d, x, cy, esq, dir_, "remapeamento", gap=11) + 14
    cy += nota(d, x, cy, t("Três perfis salvos no teclado, com camada Fn própria. Trocar o perfil aqui muda o perfil ativo do aparelho e a leitura mostra a matriz dele."),
               "remapeamento · nota")
    metade_inner = (CONTEUDO - 14) / 2 - 34
    medir_variante("remapeamento escolhida",
                   t("Função nova escolhida: {}", t("Desligar tecla")),
                   12.5, "regular", metade_inner)
    medir_variante("remapeamento aviso",
                   t("Escolha a tecla e a função nova antes de aplicar."),
                   13, "bold", CONTEUDO - 28)
    medir_variante("remapeamento aviso",
                   t("Perfil importado e enviado tecla por tecla, com conferência em cada gravação."),
                   13, "bold", CONTEUDO - 28)
    return cy - y

def conteudo_kb_macros(d, x, y):
    cy = y
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", t("Macros salvas")),
        ("corpo", t("Gravar do teclado, editar eventos e ajustar as pausas entre eles."), 12.5),
        ("chips", [(str(i + 1), i == 0) for i in range(50)]),
    ], pad=17, gap=11, elemento="macros salvas") + 14
    eventos = [("linha", "A", t("pressiona")),
               ("linha", t("pausa de {} ms", 120), ""),
               ("linha", "A", t("solta"))]
    esq = [("titulo", t("Macro {}", 1))] + eventos + [
        ("custom", 37, lambda d2, ex, ey, larg: (
            texto(d2, ex, ey + 8, t("Repetições"), 12.5, SUAVE, "regular",
                  110, "wrap", "macros · repetições rótulo fixo 110"),
            desenhar_botao(d2, ex + 118, ey, "-", False, larg, "macros · -"),
            texto(d2, ex + 163, ey + 8, "1", 13, CLARO, "bold", 20, "nowrap",
                  "macros · repetições valor"),
            desenhar_botao(d2, ex + 191, ey, "+", False, larg, "macros · +")))]
    teclas = [(r, False) for r in ["Esc", "Tab", "Enter", "Space", "Backspace",
                                   "Shift", "Ctrl", "Alt"]] + \
             [(chr(65 + i), False) for i in range(12)]
    dir_ = [("titulo", t("Nova macro")),
            ("botoes", [(t("Gravar macro"), False),
                        (t("Apagar último evento"), False),
                        (t("Limpar eventos"), False)]),
            ("corpo", t("Montar pelos botões"), 12.5),
            ("chips", teclas),
            ("botoes", [(t("Salvar macro no teclado"), True),
                        (t("Ligar a uma tecla"), False)]),
            ("corpo", t("Escolha a tecla no desenho e aplique para ligar a macro."), 12.5)]
    cy += grade2(d, x, cy, esq, dir_, "macros", gap=11)
    metade_inner = (CONTEUDO - 14) / 2 - 34
    for chave in ["Nenhum evento nesta macro ainda. Grave pelo teclado do PC ou monte pelos botões.",
                  "Gravando: digite no teclado do PC e toque em Parar gravação.",
                  "Gravação parada. Salve a macro no teclado.",
                  "Lendo a macro do teclado…"]:
        medir_variante("macros texto", t(chave), 12.5, "regular", metade_inner)
    medir_variante("macros botão", t("Parar gravação"), 13, "bold",
                   metade_inner - 32, "botao")
    return cy - y

def conteudo_kb_tela(d, x, y):
    def previa(d2, ex, ey, larg):
        px = ex + (larg - 190) / 2
        rr(d2, px, ey, 190, 190, 20, fill=(18, 74, 66), outline=(2, 6, 11))
        texto(d2, px, ey + 62, "14:32", 27, (255, 255, 255), "bold", 190,
              "nowrap", "TFT prévia · relógio", alinhar="center")
        texto(d2, px + 10, ey + 62 + 27 * 1.45 + 5,
              t("K86 · {} · USB", t("relógio e bateria")), 12,
              (215, 255, 244), "regular", 170, "wrap",
              "TFT prévia · legenda na telinha 190", alinhar="center")
    esq = [("custom", 190, previa),
           ("corpo", t("Prévia da telinha com o relógio do PC."), 12)]
    dir_ = [("titulo", t("Imagem e GIF")),
            ("corpo", t("Enviar PNG, GIF animado ou BMP para a telinha, sincronizar o relógio ou mostrar uso e temperatura da CPU, memória, disco e rede, atualizando a cada 1 segundo."), 12),
            ("botoes", [(t("Enviar imagem"), True),
                        (t("Enviar GIF"), False),
                        (t("Sincronizar relógio"), False),
                        (t("Estatísticas do PC"), False, True),
                        (t("Apagar imagem"), False)]),
            ("linha", t("Mostrar na tela"), t("relógio e bateria")),
            ("linha", t("Estatísticas do PC"), t("Indisponível neste modelo"))]
    cy = y + grade2(d, x, y, esq, dir_, "tela TFT", gap=12) + 14
    cy += nota(d, x, cy, t("Neste modelo YC3121 não há como fazer a leitura de estatísticas do PC na tela do teclado, então esta opção fica desativada."),
               "tela TFT · nota desativada")
    metade_inner = (CONTEUDO - 14) / 2 - 34
    for chave in ["Parar estatísticas", "Cancelar envio"]:
        medir_variante("TFT botão", t(chave), 13, "bold",
                       metade_inner - 32, "botao")
    for chave in ["Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Neste modelo YC3121 o programa original não oferece estatísticas, então pode não aparecer na tela. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório.",
                  "Já há um envio de imagem em andamento. Cancele ou espere terminar.",
                  "O seletor de arquivos não abriu ou foi cancelado. Nenhuma imagem foi enviada.",
                  "Enviar imagem é pelo seletor de arquivos do Windows."]:
        medir_variante("TFT aviso", t(chave), 13, "bold", CONTEUDO - 28)
    medir_variante("TFT linha valor", t("estatísticas do PC"), 12.5, "regular",
                   (metade_inner - 36) / 2)
    return cy - y

# ---------- Ajustes (variante mouse no desenho) ----------
def conteudo_ajustes(d, x, y):
    cy = y
    # levantamento: texto flex_1 + opções fixas de 76, linha flex_wrap
    def levantamento(d2, ex, ey, larg):
        cont = larg - 2 * 76 - 8 - 12
        texto(d2, ex, ey, t("Distância de levantamento"), 15, TEXTO, "bold",
              cont, "wrap", "ajustes levantamento · título")
        texto(d2, ex, ey + 15 * 1.45 + 2,
              t("altura em que o sensor para de rastrear"), 12.5, SUAVE,
              "regular", cont, "wrap", "ajustes levantamento · sub")
        ox = ex + larg - 2 * 76 - 8
        for i, rotulo_pt in enumerate(["Baixa", "Alta"]):
            sel = i == 0
            rr(d2, ox, ey + 4, 76, 38, 11, fill=ACENTO if sel else CARTAO,
               outline=None if sel else BORDA)
            texto(d2, ox, ey + 13, t(rotulo_pt), 13.5,
                  (255, 255, 255) if sel else (170, 178, 213), "bold", 76,
                  "nowrap", "ajustes levantamento · opção fixa 76",
                  alinhar="center")
            ox += 84
    cy += cartao(d, x, cy, CONTEUDO,
                 [("custom", 15 * 1.45 + 2 + 12.5 * 1.45, levantamento)],
                 pad=18, gap=10, elemento="ajustes levantamento") + 14
    # debounce: título + valor, botões - +, barra, nota
    def debounce_topo(d2, ex, ey, larg):
        texto(d2, ex, ey + 8, t("Tempo de debounce"), 15, TEXTO, "bold",
              larg - 220, "wrap", "ajustes debounce · título")
        bx = ex + larg - 37
        desenhar_botao(d2, bx, ey, "+", False, larg, "ajustes debounce · +")
        texto(d2, bx - 52, ey + 8, "8 ms", 15, CLARO, "bold", 44, "nowrap",
              "ajustes debounce · valor", alinhar="right")
        desenhar_botao(d2, bx - 97, ey, "-", False, larg, "ajustes debounce · -")
    cy += cartao(d, x, cy, CONTEUDO, [
        ("custom", 37, debounce_topo),
        ("barra", 0.4, 7),
        ("corpo", t("filtro contra clique duplo acidental, de 0 a 20 ms, padrão 8"), 12),
    ], pad=18, gap=10, elemento="ajustes debounce") + 14
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", t("Firmware do M3")),
        ("corpo", t("Sem firmware oficial do M3 original para baixar nem protocolo de gravação conhecido. Nada de atualizar firmware com chute: a página oficial da Darmoshark fica aqui."), 12.5),
        ("botoes", [(t("Página oficial da Darmoshark"), False)]),
    ], pad=18, gap=10, elemento="ajustes firmware") + 14
    # sistema
    def limite(d2, ex, ey, larg):
        texto(d2, ex, ey + 8, t("Limite do aviso"), 12.5, SUAVE, "regular",
              130, "wrap", "ajustes sistema · limite rótulo fixo 130")
        desenhar_botao(d2, ex + 138, ey, "-", False, larg, "ajustes limite · -")
        texto(d2, ex + 183, ey + 8, "20%", 13, CLARO, "bold", 40, "nowrap",
              "ajustes limite · valor")
        desenhar_botao(d2, ex + 231, ey, "+", False, larg, "ajustes limite · +")
    sistema = [
        ("interruptor", t("Aviso de bateria fraca"),
         t("notificação do Windows abaixo do limite"), True),
        ("custom", 37, limite),
        ("interruptor", t("Previsão de bateria aprendida"),
         t("tempo até acabar e até 100% pelo seu uso real"), True),
        ("interruptor", t("Iniciar minimizado com o Windows"),
         t("direto na bandeja, sem abrir janela"), False),
        ("interruptor", t("Fechar deixa na bandeja"),
         t("desligado, fechar encerra o Perin"), True),
        ("custom", 15 * 1.45, lambda d2, ex, ey, larg: texto(
            d2, ex, ey, t("Bateria na bandeja"), 15, TEXTO, "bold", larg,
            "wrap", "ajustes bandeja · título")),
        ("corpo", t("Ícone circular com o percentual, cor pelo nível e o aparelho no centro. Um interruptor por aparelho; o ícone do Perin fica sempre na bandeja para abrir e sair."), 12.5),
        ("interruptor", t("Mouse"), "Darmoshark M3", True),
        ("interruptor", t("Teclado"), "Attack Shark K86", True),
        ("interruptor", t("Controle"), "8BitDo Pro 3", True),
        ("interruptor", t("Logitech"), t("HID++ catalogado"), True),
        ("interruptor", t("Headset"), t("headset USB catalogado"), True),
        ("chips", [(t("Todas"), False), (t("Nenhuma"), False)]),
    ]
    cy += cartao(d, x, cy, CONTEUDO, sistema, pad=18, gap=10,
                 elemento="ajustes sistema") + 14
    # idioma: texto flex_1 + opções, flex_wrap
    def idioma(d2, ex, ey, larg):
        opcoes = [(t("Sistema"), True), ("Português", False),
                  ("English", False), ("Español", False)]
        larg_op = sum(largura(o[0], 13.5, "bold") + 28 for o in opcoes) + 24
        cont = larg - larg_op - 12
        texto(d2, ex, ey, t("Idioma"), 15, TEXTO, "bold", max(cont, 120),
              "wrap", "ajustes idioma · título")
        texto(d2, ex, ey + 15 * 1.45 + 2,
              t("segue o idioma do Windows ou o escolhido aqui"), 12.5, SUAVE,
              "regular", max(cont, 120), "wrap", "ajustes idioma · sub")
        registrar("ajustes idioma · espaço do texto na linha",
                  f"{cont:.0f}px", 12.5, "regular", 120, "nowrap")
        ox = ex + larg - larg_op
        for rotulo, sel in opcoes:
            w = largura(rotulo, 13.5, "bold") + 28
            rr(d2, ox, ey + 4, w, 38, 11, fill=ACENTO if sel else CARTAO,
               outline=None if sel else BORDA)
            texto(d2, ox, ey + 13, rotulo, 13.5,
                  (255, 255, 255) if sel else (170, 178, 213), "bold", w,
                  "nowrap", "ajustes idioma · opção", alinhar="center")
            ox += w + 8
    cy += cartao(d, x, cy, CONTEUDO,
                 [("custom", 15 * 1.45 + 2 + 12.5 * 1.45, idioma)],
                 pad=18, gap=10, elemento="ajustes idioma") + 14
    # três cartões de 48,5% em linha flex_wrap
    meio_w = CONTEUDO * 0.485
    cartoes = [
        [("custom", 15 * 1.45, lambda d2, ex, ey, larg: texto(
            d2, ex, ey, t("Apoie o projeto"), 15, TEXTO, "bold", larg,
            "wrap", "ajustes apoio · título")),
         ("corpo", t("gratuito e aberto; um café ajuda"), 12.5),
         ("botoes", [("Ko-fi", True)])],
        [("custom", 15 * 1.45, lambda d2, ex, ey, larg: texto(
            d2, ex, ey, t("Atualização"), 15, TEXTO, "bold", larg, "wrap",
            "ajustes atualização · título")),
         ("corpo", t("versão {}", "2.5.5"), 12.5),
         ("botoes", [(t("Verificar"), False)])],
        [("custom", 15 * 1.45, lambda d2, ex, ey, larg: texto(
            d2, ex, ey, t("Diagnóstico da leitura"), 15, TEXTO, "bold", larg,
            "wrap", "ajustes diagnóstico · título")),
         ("corpo", t("respostas cruas dos aparelhos"), 12.5),
         ("botoes", [(t("Copiar"), False)])],
    ]
    alturas = []
    for els in cartoes:
        inner = meio_w - 32
        alturas.append(32 + sum(elem_altura(e, inner) for e in els) +
                       8 * (len(els) - 1))
    cartao(d, x, cy, meio_w, cartoes[0], pad=16, gap=8, elemento="ajustes apoio")
    cartao(d, x + meio_w + 12, cy, meio_w, cartoes[1], pad=16, gap=8,
           elemento="ajustes atualização")
    cy += max(alturas[0], alturas[1]) + 12
    cy += cartao(d, x, cy, meio_w, cartoes[2], pad=16, gap=8,
                 elemento="ajustes diagnóstico") + 14
    cy += texto(d, x, cy,
                t("Fechar deixa o Perin na bandeja. Sair de vez: botão direito no ícone, Sair."),
                12, (107, 114, 136), "regular", CONTEUDO, "wrap",
                "ajustes · rodapé")
    # variantes por aparelho, só medidas
    metade_inner = (CONTEUDO - 14) / 2 - 34
    for chave in ["Previsão aprendida do seu uso, igual ao mouse. Aparelho com dock, como o controle, tem escolha própria de usar com dock ou não.",
                  "Suporte catalogado por descoberta HID++, não testado em aparelho real. Bateria, DPI, taxa, botões e iluminação vêm das capacidades que o aparelho declarar; escrita só experimental e reversível em DPI e taxa clássicos, com leitura de volta.",
                  "Com dock, a previsão de bateria não faz sentido: só percentual e carregando. Sem dock, previsão aprendida normal, de descarga e de carga até 100%.",
                  "Sem leitura dos tempos de sono ainda. Leia o teclado de novo antes de salvar."]:
        medir_variante("ajustes variante texto", t(chave), 12.5, "regular",
                       CONTEUDO - 36)
    for chave in ["Anti-ghosting", "Troca WASD", "Rapid trigger", "Baixo consumo",
                  "Família do aparelho", "Sono automático"]:
        medir_variante("ajustes teclado linha rótulo", t(chave), 12.5,
                       "regular", (metade_inner - 36) / 2)
    for chave in ["ligado", "desligado", "identificada na leitura",
                  "só pelo oficial", "sem leitura"]:
        medir_variante("ajustes teclado linha valor", t(chave), 12.5,
                       "regular", (metade_inner - 36) / 2)
    medir_variante("ajustes teclado chip", t("Previsão ligada"), 12.5,
                   "regular", metade_inner - 26, "chip")
    medir_variante("ajustes teclado chip", t("Aviso em {}%", 20), 12.5,
                   "regular", metade_inner - 26, "chip")
    medir_variante("ajustes teclado sono rótulo fixo 140",
                   t("Sono automático"), 13, "regular", 140)
    medir_variante("ajustes debounce teclado título", t("Debounce do teclado"),
                   15, "bold", CONTEUDO - 36 - 220)
    medir_variante("ajustes debounce teclado sub",
                   t("tempo de debounce lido do K86, em milissegundos"),
                   12.5, "regular", CONTEUDO - 36 - 220)
    medir_variante("ajustes dock interruptor", t("Uso o controle com dock"),
                   13.5, "bold", CONTEUDO - 36 - 60)
    medir_variante("ajustes dock sub",
                   t("ligado, sem previsão; desligado, previsão aprendida"),
                   11.5, "regular", CONTEUDO - 36 - 60)
    medir_variante("ajustes aviso", t("Início com o Windows ligado e conferido."),
                   13, "bold", CONTEUDO - 28)
    medir_variante("ajustes aviso", t("Diagnóstico copiado."), 13, "bold",
                   CONTEUDO - 28)
    medir_variante("ajustes atualização estado", t("verificando…"), 12.5,
                   "regular", meio_w - 32)
    return cy - y

# ---------- Logitech ----------
def conteudo_logitech(d, x, y):
    cy = y
    cy += nota(d, x, cy, t("Suporte catalogado, não testado em aparelho real: a leitura segue as capacidades que o aparelho declarar por HID++. Escrita só experimental e reversível em DPI e taxa clássicos, com conferência na leitura de volta."),
               "logitech · nota de suporte") + 14
    def bateria_esq(d2, ex, ey, larg):
        texto(d2, ex, ey, t("Bateria"), 12.5, SUAVE, "regular", larg, "wrap",
              "logitech bateria · rótulo")
        texto(d2, ex, ey + 20, "78%", 38, TEXTO, "bold", larg, "nowrap",
              "logitech bateria · valor")
        barra(d2, ex, ey + 20 + 38 * 1.45 + 8, larg, 0.78, 9)
        texto(d2, ex, ey + 20 + 38 * 1.45 + 25,
              t("cerca de {} h pelo seu uso", 40), 12, SUAVE, "regular",
              larg, "wrap", "logitech bateria · previsão")
    esq = [("custom", 20 + 38 * 1.45 + 25 + 12 * 1.45, bateria_esq)]
    dir_ = [("titulo", t("Aparelho")),
            ("linha", t("Modelo"), "Logitech"),
            ("linha", t("Tipo"), t("Mouse")),
            ("linha", t("Conexão"), t("Receptor")),
            ("linha", t("Protocolo"), "HID++ 2.0"),
            ("linha", "Firmware", t("sem leitura")),
            ("linha", "USB", "046D:407B"),
            ("linha", t("Bateria"), "78%")]
    cy += grade2(d, x, cy, esq, dir_, "logitech", gap=9) + 14
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", "DPI"),
        ("linha", t("Atual"), "1600"),
        ("linha", t("Padrão do aparelho"), "1000"),
        ("linha", t("Faixa declarada"), "200 a 25600"),
        ("chips", [(v, v == "1600") for v in
                   ["400", "800", "1000", "1600", "3200", "6400"]]),
        ("corpo", t("Escrita experimental reversível: toque num valor da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar."), 12),
    ], pad=17, gap=11, elemento="logitech DPI") + 14
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", t("Taxa de resposta")),
        ("linha", t("Atual"), "1000 Hz"),
        ("chips", [(v, v == "1000 Hz") for v in ["125 Hz", "500 Hz", "1000 Hz"]]),
        ("corpo", t("Escrita experimental reversível: toque numa taxa da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar."), 12),
    ], pad=17, gap=11, elemento="logitech taxa") + 14
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", t("Botões e controles")),
        ("linha", t("Botão de DPI"), t("reprogramável")),
        ("linha", t("Roda"), t("virtual")),
        ("corpo", t("Listagem só de leitura nesta versão, sem remapear nem desviar botão."), 12),
    ], pad=17, gap=11, elemento="logitech botões") + 14
    cy += cartao(d, x, cy, CONTEUDO, [
        ("titulo", t("Capacidades declaradas")),
        ("linha", t("Iluminação"), t("nenhuma feature declarada")),
        ("corpo", t("Iluminação só como capacidade declarada nesta versão: sem formato de efeito provado para cada feature, nenhum efeito é gravado nem inventado."), 12),
        ("botoes", [(t("Ler de novo"), True), (t("Copiar diagnóstico"), False)]),
    ], pad=17, gap=11, elemento="logitech capacidades")
    metade_inner = (CONTEUDO - 14) / 2 - 34
    medir_variante("logitech vazio título", t("Nenhum Logitech encontrado"),
                   14, "bold", CONTEUDO - 36)
    medir_variante("logitech vazio texto",
                   t("Ligue o receptor Unifying, Bolt, Lightspeed ou Nano, conecte o cabo USB ou pareie por Bluetooth e leia de novo. Receptor fora da tabela entra pelo mesmo caminho."),
                   12.5, "regular", CONTEUDO - 36)
    for chave in ["Só leitura neste aparelho: sem lista clássica provada, nada é gravado.",
                  "Nenhum controle listado pelo aparelho nesta leitura.",
                  "Nenhuma feature lida ainda. Leia de novo com o aparelho acordado.",
                  "Outros Logitech enumerados"]:
        medir_variante("logitech texto", t(chave), 12, "regular", CONTEUDO - 34)
    for chave in ["Gravando o DPI e conferindo na leitura…",
                  "Gravando a taxa e conferindo na leitura…",
                  "Diagnóstico copiado."]:
        medir_variante("logitech aviso", t(chave), 13, "bold", CONTEUDO - 28)
    for chave in ["Receptor sem aparelho", "Enumerado, sem resposta",
                  "Logitech não encontrado", "Bluetooth ligado",
                  "Cabo USB ligado", "Receptor ligado"]:
        medir_variante("cabeçalho pílula", t(chave), 12.5, "bold", CONTEUDO,
                       "nowrap")
    return cy - y

# ---------- semana 1: headset, webcam, microfone, powerplay ----------
def desenho_semana1_pil(d, x, y, familia):
    """Desenho da família em 320x220, mesmo desenho da prévia e do app."""
    cx = x + 160
    def el(x0, y0, x1, y1, **kw):
        d.ellipse(((x + x0) * S, (y + y0) * S, (x + x1) * S, (y + y1) * S), **kw)
    def rc(x0, y0, x1, y1, r=8, **kw):
        d.rounded_rectangle(((x + x0) * S, (y + y0) * S, (x + x1) * S,
                             (y + y1) * S), radius=r * S, **kw)
    def ln(pontos, **kw):
        d.line([((x + px) * S, (y + py) * S) for px, py in pontos], **kw)
    if familia == "headset":
        d.arc(((x + 70) * S, (y + 30) * S, (x + 250) * S, (y + 190) * S),
              180, 360, fill=(29, 43, 66), width=14 * S)
        d.arc(((x + 70) * S, (y + 30) * S, (x + 250) * S, (y + 190) * S),
              180, 360, fill=(53, 224, 176), width=2 * S)
        for x0 in (52, 232):
            rc(x0, 108, x0 + 36, 182, 16, fill=(18, 28, 46),
               outline=(58, 82, 116), width=2)
            rc(x0 + 8, 120, x0 + 28, 170, 10, fill=(29, 43, 66))
            el(x0 + 13, 152, x0 + 23, 162, fill=(53, 224, 176))
        ln([(88, 172), (96, 196), (132, 200)], fill=(58, 82, 116), width=5 * S)
        el(128, 194, 140, 206, fill=(53, 224, 176))
    elif familia == "webcam":
        rc(80, 74, 240, 126, 16, fill=(18, 28, 46), outline=(58, 82, 116),
           width=2)
        el(136, 76, 184, 124, fill=(11, 20, 34), outline=(58, 82, 116),
           width=2)
        el(148, 88, 172, 112, fill=(18, 38, 58), outline=(53, 224, 176),
           width=2)
        el(156, 96, 164, 104, fill=(191, 242, 228))
        el(96, 92, 104, 100, fill=(53, 224, 176))
        rc(140, 126, 180, 140, 4, fill=(29, 43, 66))
        rc(104, 140, 216, 154, 6, fill=(18, 28, 46), outline=(58, 82, 116),
           width=2)
        ln([(96, 100), (64, 100), (52, 150)], fill=(58, 82, 116), width=4 * S)
    elif familia == "microfone":
        rc(132, 28, 188, 128, 28, fill=(18, 28, 46), outline=(58, 82, 116),
           width=2)
        for gy in range(44, 116, 10):
            ln([(140, gy), (180, gy)], fill=(42, 63, 95), width=2 * S)
        el(154, 102, 166, 114, fill=(53, 224, 176))
        ln([(132, 92), (112, 92), (112, 140), (146, 140)],
           fill=(58, 82, 116), width=5 * S)
        ln([(188, 92), (208, 92), (208, 140), (174, 140)],
           fill=(58, 82, 116), width=5 * S)
        rc(152, 128, 168, 156, 4, fill=(29, 43, 66))
        el(92, 156, 228, 178, fill=(18, 28, 46), outline=(58, 82, 116),
           width=2)
    else:  # powerplay
        rc(46, 66, 274, 176, 16, fill=(18, 28, 46), outline=(58, 82, 116),
           width=2)
        rc(58, 78, 262, 164, 12, outline=(42, 63, 95), width=2)
        el(138, 84, 182, 152, fill=(29, 43, 66), outline=(53, 224, 176),
           width=2)
        ln([(160, 92), (160, 108)], fill=(53, 224, 176), width=3 * S)
        rc(230, 46, 262, 74, 8, fill=(29, 43, 66), outline=(58, 82, 116),
           width=2)
        el(241, 55, 251, 65, fill=(53, 224, 176))

def conteudo_semana1(familia, nome, selo, bateria_txt, aparelho_linhas,
                     caps_titulo, caps_linhas, caps_texto):
    def conteudo(d, x, y):
        cy = y
        cy += nota(d, x, cy,
                   t("Suporte catalogado, não testado em aparelho real. "
                     "Reconhecimento e leitura primeiro; controle só onde "
                     "houver prova com leitura de volta, e firmware sempre "
                     "pelo programa oficial da marca."),
                   familia + " · nota de suporte") + 14
        def palco(d2, ex, ey, larg):
            desenho_semana1_pil(d2, ex + (larg - 320) / 2, ey, familia)
        esq = [("custom", 220, palco),
               ("forte", nome, 19),
               ("corpo", selo, 12)]
        if bateria_txt:
            esq += [("barra", 0.72, 9), ("corpo", bateria_txt, 12.5)]
        dir_ = [("titulo", t("Aparelho"))] + [
            ("linha", rot, val) for rot, val in aparelho_linhas]
        cy += grade2(d, x, cy, esq, dir_, familia, gap=9) + 14
        cy += cartao(d, x, cy, CONTEUDO, [
            ("titulo", caps_titulo),
        ] + [("linha", rot, val) for rot, val in caps_linhas] + [
            ("corpo", caps_texto, 12),
            ("botoes", [(t("Ler de novo"), True),
                        (t("Copiar diagnóstico"), False),
                        (t("Programa oficial da marca"), False)]),
        ], pad=17, gap=11, elemento=familia + " capacidades")
        # variantes só medidas: vazio, genérico, avisos, pílulas
        for chave in ["Nenhum aparelho encontrado",
                      "Conecte o aparelho por USB e leia de novo. Sem "
                      "aparelho conectado, ele some do menu.",
                      "Diagnóstico copiado."]:
            medir_variante(familia + " variante", t(chave), 12.5, "regular",
                           CONTEUDO - 36)
        return cy - y
    return conteudo

conteudo_headset = conteudo_semana1(
    "headset", "Logitech G733",
    t("Catalogado, não testado · receptor ou cabo USB"),
    t("Bateria") + " 72% · " + t("cerca de {} h pelo seu uso", 30),
    [(t("Modelo"), "Logitech G733"), (t("Marca"), "Logitech"),
     ("USB", "046D:0B1F"), (t("Coleções HID"), "2"),
     (t("Produto declarado"), "G733 Gaming Headset"),
     (t("Bateria"), "72%"), (t("Conexão"), t("Receptor")),
     (t("Protocolo"), "HID++")],
    t("Áudio do headset"),
    [(t("Sidetone"),
      t("declarado pelo aparelho via HID++, sem controle nesta versão")),
     (t("Equalizador"),
      t("declarado pelo aparelho via HID++, sem controle nesta versão")),
     (t("ChatMix"),
      t("catalogado neste modelo, sem controle nesta versão")),
     (t("LED"),
      t("catalogado neste modelo, sem controle nesta versão")),
     (t("Tempo ocioso"),
      t("catalogado neste modelo, sem controle nesta versão"))],
    t("Sidetone, ChatMix, equalizador, LED e tempo ocioso só entram com "
      "prova por modelo e leitura de volta. Programa oficial aberto pode "
      "desfazer ajuste feito por fora em parte dos modelos."))

conteudo_webcam = conteudo_semana1(
    "webcam", "Logitech Brio",
    t("Catalogado, não testado · UVC pelo Windows, sem SDK da marca"),
    None,
    [(t("Modelo"), "Logitech Brio"), (t("Marca"), "Logitech"),
     ("USB", "046D:085E"), (t("Coleções HID"), "1"),
     (t("Produto declarado"), "Logitech BRIO")],
    t("Imagem"),
    [(t("Imagem"), t("exposição, foco e balanço de branco pelo UVC")),
     (t("Zoom e enquadramento"), t("só onde o UVC expuser")),
     ("Firmware", t("programa oficial da Logitech"))],
    t("Reconhecimento e desenho nesta versão. O ajuste fino UVC pelo "
      "Windows entra na semana própria da webcam, sem SDK da marca."))

conteudo_microfone = conteudo_semana1(
    "microfone", "Blue Yeti X",
    t("Catalogado, não testado · USB Audio pelo Windows"),
    None,
    [(t("Modelo"), "Blue Yeti X"), (t("Marca"), "Blue"),
     ("USB", "046D:0AD1"), (t("Coleções HID"), "1"),
     (t("Produto declarado"), "Yeti X")],
    t("Microfone"),
    [(t("Ganho e mudo"), t("padrão USB Audio do Windows")),
     (t("Padrão de captação"), t("só se o aparelho expuser")),
     ("Firmware", t("programa oficial da marca"))],
    t("Reconhecimento e desenho nesta versão. Ganho e mudo pelo Windows "
      "entram na semana própria dos microfones; padrão de captação segue "
      "no botão físico ou no programa oficial."))

conteudo_powerplay = conteudo_semana1(
    "powerplay", "Logitech Powerplay",
    t("Catalogado, não testado · mousepad com carga, sem promessa sem fonte"),
    None,
    [(t("Modelo"), "Logitech Powerplay"), (t("Marca"), "Logitech"),
     ("USB", "046D:C53A"), (t("Coleções HID"), "1"),
     (t("Produto declarado"), "Powerplay")],
    t("Estado"),
    [(t("Estado"),
      t("reconhecimento por USB, carga sem leitura provada nesta versão")),
     ("Firmware", t("programa oficial da Logitech"))],
    t("Sem fonte aberta forte para comando próprio do Powerplay nesta "
      "rodada: nada de comando chutado, e a tela diz catalogado."))

# ---------- Controle Pro 3 (layout próprio, sem cabeçalho global) ----------
def tela_controle():
    img = Image.new("RGB", (W * S, H * S), FUNDO)
    menu_lateral(img, "controle", "Controle")
    d = ImageDraw.Draw(img)
    x0 = MENU
    larg = W - MENU            # 808, respiro 22 de cada lado
    inner_x, inner_w = x0 + 22, larg - 44
    # abas no topo com pílula à direita
    abas = ["Controle", "Teste ao vivo", "Ajustes"]
    ax = inner_x
    for i, rotulo_pt in enumerate(abas):
        rotulo = t(rotulo_pt)
        # ícone da aba desenhado: glifo de emoji não existe na Inter
        d.ellipse(((ax + 1) * S, 24 * S, (ax + 11) * S, 34 * S),
                  outline=CLARO if i == 0 else SUAVE, width=3)
        w = largura(rotulo, 13.5, "bold" if i == 0 else "regular") + 18
        texto(d, ax + 16, 20, rotulo, 13.5,
              TEXTO if i == 0 else SUAVE, "bold" if i == 0 else "regular",
              w, "nowrap", "controle · aba")
        if i == 0:
            d.line((ax * S, 48 * S, (ax + w) * S, 48 * S), fill=CLARO, width=5)
        ax += w + 22
    pilula = t("No dock, carregando")
    pil_w = largura(pilula, 12.5, "bold") + 42
    px = inner_x + inner_w - pil_w
    rr(d, px, 12, pil_w, 34, 17, fill=VERDE_ESC, outline=(29, 92, 77))
    d.ellipse(((px + 13) * S, 25 * S, (px + 21) * S, 33 * S), fill=CLARO)
    texto(d, px + 29, 20, pilula, 12.5, (94, 234, 212), "bold", pil_w - 42,
          "nowrap", "controle · pílula")
    registrar("controle · abas + pílula na linha",
              f"{ax - inner_x - 22 + pil_w:.0f}px", 13.5, "regular",
              inner_w, "nowrap")
    d.line((inner_x * S, 56 * S, (inner_x + inner_w) * S, 56 * S),
           fill=BORDA, width=2)
    # corpo: painel de 250 à esquerda, desenho à direita
    corpo_y, corpo_h = 74, H - 74 - 62
    painel_w = 250
    py = corpo_y
    py += texto(d, inner_x, py, "8BitDo Pro 3", 19, TEXTO, "bold", painel_w,
                "wrap", "controle painel · nome") + 4
    py += 4 + texto(d, inner_x, py + 4,
                    t("Fase 1, só leitura. Firmware e perfis só pelo programa oficial."),
                    12.5, SUAVE, "regular", painel_w, "wrap",
                    "controle painel · sub") + 16
    texto(d, inner_x, py, t("Bateria"), 12.5, (198, 205, 217), "regular",
          painel_w - 60, "wrap", "controle painel · bateria rótulo")
    texto(d, inner_x + painel_w - 50, py, "86%", 12.5, TEXTO, "bold", 50,
          "nowrap", "controle painel · bateria valor", alinhar="right")
    py += 12.5 * 1.45 + 7
    barra(d, inner_x, py, painel_w, 0.86, 6)
    kx = inner_x + min(235, max(0, 250 * 0.86 - 7))
    d.ellipse((kx * S, (py - 4.5) * S, (kx + 15) * S, (py + 10.5) * S),
              fill=(232, 233, 235), outline=ACENTO, width=3)
    py += 6 + 8
    py += texto(d, inner_x, py, t("carregando · {}% · {}", 86, t("com dock, sem previsão")),
                12.5, SUAVE, "regular", painel_w, "wrap",
                "controle painel · bateria nota") + 18
    linhas = [(t("Conexão"), t("dock de carregamento")),
              (t("Modo"), t("no dock, carregando")),
              (t("Aparelho"), "8BitDo Pro 3"),
              (t("Índice XInput"), t("sem leitura"))]
    for rotulo, valor in linhas:
        metade = (painel_w - 12) / 2
        h = max(altura_texto(rotulo, 12.5, "regular", metade),
                altura_texto(valor, 12.5, "regular", metade))
        texto(d, inner_x, py, rotulo, 12.5, SUAVE, "regular", metade, "wrap",
              "controle painel · linha rótulo")
        texto(d, inner_x + metade + 12, py, valor, 12.5, TEXTO, "regular",
              metade, "wrap", "controle painel · linha valor", alinhar="right")
        py += h + 8
        d.line((inner_x * S, py * S, (inner_x + painel_w) * S, py * S),
               fill=BORDA, width=1)
        py += 8
    # uso com dock: título + sub + interruptor de 44
    cont_dock = painel_w - 44 - 12
    texto(d, inner_x, py, t("Uso com dock"), 13, TEXTO, "bold", cont_dock,
          "wrap", "controle painel · dock título")
    texto(d, inner_x, py + 13 * 1.45 + 2,
          t("ligado, sem previsão de bateria"), 11.5, SUAVE, "regular",
          cont_dock, "wrap", "controle painel · dock sub")
    interruptor(d, inner_x + painel_w - 48, py + 4, True)
    # desenho à direita
    desenho_x = inner_x + painel_w + 20
    desenho_w = inner_w - painel_w - 20
    desenho_controle(d, desenho_x, corpo_y, desenho_w, corpo_h - 40)
    texto(d, desenho_x, corpo_y + corpo_h - 34,
          t("No dock, carregando."), 12, SUAVE, "regular", desenho_w, "wrap",
          "controle desenho · estado", alinhar="center")
    # barra de baixo fixa
    barra_y = H - 62
    d.line((x0 * S, barra_y * S, W * S, barra_y * S), fill=BORDA, width=2)
    botoes_barra = [(t("Testar vibração"), False),
                    ("Ultimate Software V2", False),
                    (t("Teste ao vivo"), True)]
    larg_botoes = sum(largura(b[0], 12.5, "bold") + 26 for b in botoes_barra) + 16
    estado = "8BitDo Pro 3 · " + t("no dock, carregando")
    cont_estado = inner_w - larg_botoes - 10
    texto(d, inner_x, barra_y + 22, estado, 12.5, SUAVE, "regular",
          max(cont_estado, 260), "wrap",
          "controle barra · estado (flex_1, min 260)")
    registrar("controle barra · espaço do estado", f"{cont_estado:.0f}px",
              12.5, "regular", 260, "nowrap")
    bx = inner_x + inner_w - larg_botoes
    for rotulo, primario in botoes_barra:
        w = largura(rotulo, 12.5, "bold") + 26
        registrar("controle barra · botão", rotulo, 12.5, "bold",
                  inner_w - 26, "botao")
        rr(d, bx, barra_y + 13, w, 36, 8,
           fill=ACENTO if primario else ALTO,
           outline=ACENTO if primario else BORDA)
        f = fonte_desenho(12.5, "bold")
        d.text(((bx + 13) * S, (barra_y + 21) * S), rotulo, font=f,
               fill=(4, 36, 31) if primario else (219, 226, 255))
        bx += w + 8
    # variantes medidas
    for chave in ["Fase 1, só leitura. Firmware e perfis só pelo programa oficial.",
                  "Não achei o Pro 3. No Windows, use o receptor 2,4 GHz com a chave em X ou o cabo com a chave em D. A chave S é para Switch e Bluetooth no Windows não é caminho oficial do manual. Se ele estiver no dock, tire do dock ou aperte um botão para acordar.",
                  "Aperte os botões e mova analógicos e gatilhos. Só leitura, nada é gravado no controle.",
                  "Vibração de teste pelo receptor 2,4 GHz. No modo D ela entra depois da prova no aparelho real.",
                  "Dock, bandeja e programa oficial."]:
        medir_variante("controle texto", t(chave), 12.5, "regular", CONTEUDO - 44)
    for chave in ["Analógico esquerdo, horizontal", "Analógico esquerdo, vertical",
                  "Analógico direito, horizontal", "Analógico direito, vertical",
                  "Direcional"]:
        medir_variante("controle teste linha rótulo", t(chave), 12.5,
                       "regular", (CONTEUDO - 44 - 14) / 2 - 60)
    for chave in ["Receptor ligado, controle dormindo", "Controle não encontrado",
                  "Carregando"]:
        medir_variante("controle pílula", t(chave), 12.5, "bold", inner_w,
                       "nowrap")
    medir_variante("controle ajustes botão", t("Abrir o Ultimate Software V2"),
                   13, "bold", 460 - 32, "botao")
    medir_variante("controle ajustes título", t("Ajustes"), 19, "bold", 460)
    selo_reconstrucao(img, y=H - 92)
    return img, corpo_h, corpo_h

# ---------- telas ----------
def telas():
    return [
        ("01-inicio-mouse", "Início (mouse)", "mouse", "Início",
         "Darmoshark M3",
         t("Mouse do Perin, leitura e gravação conferidas no aparelho."),
         t("Carregando pelo cabo USB-C"), conteudo_inicio),
        ("02-dpi-e-taxa", "DPI e taxa", "mouse", "DPI e taxa",
         t("DPI e taxa"), "", t("Carregando pelo cabo USB-C"), conteudo_dpi),
        ("03-botoes", "Botões", "mouse", "Botões",
         t("Botões"), "", t("Carregando pelo cabo USB-C"), conteudo_botoes),
        ("04-perfis", "Perfis", "mouse", "Perfis",
         t("Perfis"), "", t("Carregando pelo cabo USB-C"), conteudo_perfis),
        ("05-k86-geral", "K86 visão geral", "teclado", "Visão geral",
         "Attack Shark K86",
         t("Leitura primeiro no teclado real antes de gravar."),
         t("Carregando pelo cabo USB"), conteudo_kb_geral),
        ("06-iluminacao", "Iluminação", "teclado", "Iluminação",
         t("Iluminação do K86"), "", t("Carregando pelo cabo USB"),
         conteudo_kb_luz),
        ("07-cor-por-tecla", "Cor por tecla", "teclado", "Cor por tecla",
         t("Cor por tecla"), "", t("Carregando pelo cabo USB"),
         conteudo_kb_teclas),
        ("08-remapeamento", "Remapeamento", "teclado", "Remapeamento",
         t("Remapeamento"), "", t("Carregando pelo cabo USB"),
         conteudo_kb_mapa),
        ("09-macros", "Macros", "teclado", "Macros",
         t("Macros"), "", t("Carregando pelo cabo USB"), conteudo_kb_macros),
        ("10-tela-tft", "Tela TFT", "teclado", "Tela TFT",
         t("Tela TFT"), "", t("Carregando pelo cabo USB"), conteudo_kb_tela),
        ("11-ajustes", "Ajustes", "mouse", "Ajustes",
         t("Ajustes"), "", t("Carregando pelo cabo USB-C"), conteudo_ajustes),
        ("12-logitech", "Logitech", "logitech", "Logitech",
         "Logitech",
         t("Suporte catalogado, não testado em aparelho real: a leitura segue as capacidades que o aparelho declarar por HID++. Escrita só experimental e reversível em DPI e taxa clássicos, com conferência na leitura de volta."),
         t("Receptor ligado"), conteudo_logitech),
        ("14-headset", "Headset USB", "headset", "Headset",
         "Logitech G733",
         t("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta."),
         t("Headset ligado"), conteudo_headset),
        ("15-webcam", "Webcam", "webcam", "Webcam",
         "Logitech Brio",
         t("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta."),
         t("Webcam ligada"), conteudo_webcam),
        ("16-microfone", "Microfone", "microfone", "Microfone",
         "Blue Yeti X",
         t("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta."),
         t("Microfone ligado"), conteudo_microfone),
        ("17-powerplay", "Powerplay", "powerplay", "Powerplay",
         "Logitech Powerplay",
         t("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta."),
         t("Powerplay enumerado"), conteudo_powerplay),
    ]

def gerar():
    global LANG
    resultados = {}   # (lang, id) -> dict
    for lang in ["pt", "en", "es"]:
        LANG = lang
        os.makedirs(os.path.join(OUT, lang), exist_ok=True)
        for tid, nome, aparelho, aba, titulo, subtitulo, pilula, fn in telas():
            TELA_ATUAL[0], TELA_ATUAL[1] = tid, nome
            img, total, visivel = tela_base(
                aparelho, aba, titulo, subtitulo, pilula, fn,
                incluir_logitech=(aparelho == "logitech"))
            caminho = os.path.join(OUT, lang, tid + "-reconstrucao.png")
            img.save(caminho)
            resultados[(lang, tid)] = dict(nome=nome, total=total,
                                           visivel=visivel, caminho=caminho)
            print(caminho, f"conteudo={total:.0f} visivel={visivel:.0f}")
        TELA_ATUAL[0], TELA_ATUAL[1] = "13-controle-pro3", "Controle Pro 3"
        img, total, visivel = tela_controle()
        caminho = os.path.join(OUT, lang, "13-controle-pro3-reconstrucao.png")
        img.save(caminho)
        resultados[(lang, "13-controle-pro3")] = dict(
            nome="Controle Pro 3", total=total, visivel=visivel,
            caminho=caminho)
        print(caminho)
    return resultados

def montagem(lang, resultados):
    ids = [t_[0] for t_ in telas()] + ["13-controle-pro3"]
    nomes = {t_[0]: t_[1] for t_ in telas()}
    nomes["13-controle-pro3"] = "Controle Pro 3"
    tw, th, rot_h, gap = 512, 340, 26, 10
    cols, rows = 3, (len(ids) + 2) // 3
    img = Image.new("RGB", (cols * tw + (cols + 1) * gap,
                            rows * (th + rot_h) + (rows + 1) * gap), FUNDO)
    d = ImageDraw.Draw(img)
    f = ImageFont.truetype(os.path.join(FONTS, "Inter-SemiBold.otf"), 17)
    for i, tid in enumerate(ids):
        cx = gap + (i % cols) * (tw + gap)
        cy = gap + (i // cols) * (th + rot_h + gap)
        thumb = Image.open(resultados[(lang, tid)]["caminho"]).resize(
            (tw, th), Image.LANCZOS)
        img.paste(thumb, (cx, cy + rot_h))
        d.text((cx + 2, cy + 4), f"{tid} · {nomes[tid]}", font=f, fill=TEXTO)
    caminho = os.path.join(OUT, f"contato-{lang}.png")
    img.save(caminho)
    print(caminho)
    return caminho

def relatorio(resultados):
    linhas = []
    linhas.append("# Auditoria visual do Perin 2.6.0\n")
    linhas.append("Reconstruções fiéis das 17 telas nos três idiomas, "
                  "**não são capturas reais do app**. Desenhadas em "
                  "2048x1360 (2x a janela lógica de 1024x680, menu lateral "
                  "de 216px e conteúdo útil de 754px), com os textos reais "
                  "de `src/i18n.rs` e as fontes Inter de `ui/fonts/`. Cada "
                  "imagem leva o selo de reconstrução no canto inferior "
                  "direito. Geradas por `gerar_auditoria.py` nesta pasta, "
                  "somente leitura no código do app.\n")
    linhas.append("## Método\n")
    linhas.append("- Cada texto desenhado foi medido com PIL na fonte e no "
                  "tamanho reais do app (largura em px lógicos) e comparado "
                  "com a largura do seu cartão ou linha: cartão cheio "
                  "interno 718 a 720px, metade da grade de dois cartões "
                  "336px internos, medidor do Início 147,5px, nível de DPI "
                  "120,4px, menu lateral 184px (cartão de aparelho 160px), "
                  "painel do Pro 3 250px.\n")
    linhas.append("- Texto que quebra: sinalizado se a maior palavra passa "
                  "do cartão, ou se vira coluna estreita (4 ou mais linhas "
                  "em menos de 200px). Texto de uma linha só (botão, chip, "
                  "valor, pílula): sinalizado se a largura passa do "
                  "espaço. Linhas flex_wrap de botões e chips quebram para "
                  "baixo por desenho, então só contam como problema se um "
                  "item sozinho não couber na linha.\n")
    linhas.append("- Estado de exemplo: mouse pelo receptor carregando a "
                  "86%, K86 pelo cabo a 64%, Pro 3 no dock a 86%, Logitech "
                  "conectado a 78%, headset G733 a 72% de exemplo, Brio, "
                  "Yeti X e Powerplay enumerados, cada um só na tela da "
                  "família dele, menu só com conectado. Ajustes desenhado "
                  "na variante do mouse; "
                  "as variantes de teclado, controle e Logitech entram "
                  "como textos medidos sem desenho, marcados "
                  "\"variante, só medida\". Textos de outros estados "
                  "(sem ligação, avisos, botões alternativos) também foram "
                  "medidos assim, tela a tela.\n")
    linhas.append("- Tela com conteúdo mais alto que a janela rola no app "
                  "(rolagem interna); a altura total do conteúdo e a parte "
                  "visível vão em cada linha da tabela. O menu lateral "
                  "cabe com 3 aparelhos e 7 abas do teclado; com um quarto "
                  "aparelho ele rola, como no app.\n")
    total_medidos = len(REGISTRO)
    problemas = [r for r in REGISTRO if r["problema"]]
    linhas.append(f"Total medido: **{total_medidos} textos** nas 51 imagens "
                  f"e variantes. Problemas sinalizados: "
                  f"**{len(problemas)}**.\n")
    if problemas:
        linhas.append("## Problemas encontrados\n")
        linhas.append("| Idioma | Tela | Elemento | Texto | Fonte | Largura | "
                      "Espaço | Problema |")
        linhas.append("|---|---|---|---|---|---|---|---|")
        for r in problemas:
            linhas.append(
                f"| {r['lang']} | {r['tela']} | {r['elemento']} | "
                f"\"{r['texto'][:80]}\" | {r['tamanho']}px | "
                f"{r['largura']:.0f}px | {r['container']:.0f}px | "
                f"{r['problema']} |")
        linhas.append("")
    else:
        linhas.append("## Problemas encontrados\n")
        linhas.append("Nenhum estouro, corte ou coluna estreita nas medidas "
                      "acima, nos três idiomas.\n")
    # pontos de atenção: maiores ocupações sem estourar
    linhas.append("## Pontos mais apertados (sem estourar)\n")
    linhas.append("Só contêineres de largura fixa (medidor, nível, opção "
                  "fixa, tecla do desenho, subtítulo da marca, legenda da "
                  "telinha) e maior palavra dos textos que quebram. "
                  "Botão, chip e pílula têm largura do próprio texto e "
                  "ficam fora desta tabela.\n")
    linhas.append("| Idioma | Tela | Elemento | Texto | Ocupa |")
    linhas.append("|---|---|---|---|---|")
    fixos = ["medidor · valor", "níveis DPI", "opção fixa",
             "desenho teclado · tecla", "subtítulo da marca", "TFT prévia",
             "desenho controle"]
    for lang in ["pt", "en", "es"]:
        regs = [r for r in REGISTRO if r["lang"] == lang
                and any(f in r["elemento"] for f in fixos)]
        vistos = set()
        regs.sort(key=lambda r: -r["largura"] / r["container"])
        mostrados = 0
        for r in regs:
            chave = (r["elemento"], r["texto"])
            if chave in vistos:
                continue
            vistos.add(chave)
            linhas.append(
                f"| {lang} | {r['tela']} | {r['elemento']} | "
                f"\"{r['texto'][:60]}\" | "
                f"{r['largura']:.0f}/{r['container']:.0f}px "
                f"({r['largura'] / r['container'] * 100:.0f}%) |")
            mostrados += 1
            if mostrados >= 5:
                break
        regs = [r for r in REGISTRO if r["lang"] == lang
                and r["modo"] == "wrap"]
        regs.sort(key=lambda r: -r["maior_palavra"] / r["container"])
        vistos = set()
        mostrados = 0
        for r in regs:
            chave = (r["elemento"], r["texto"])
            if chave in vistos:
                continue
            vistos.add(chave)
            linhas.append(
                f"| {lang} | {r['tela']} | {r['elemento']} (maior palavra) | "
                f"\"{r['texto'][:60]}\" | "
                f"{r['maior_palavra']:.0f}/{r['container']:.0f}px "
                f"({r['maior_palavra'] / r['container'] * 100:.0f}%), "
                f"{r['linhas']} linha(s) |")
            mostrados += 1
            if mostrados >= 3:
                break
    linhas.append("")
    ids = [t_[0] for t_ in telas()] + ["13-controle-pro3"]
    linhas.append("## Tela a tela\n")
    for lang in ["pt", "en", "es"]:
        linhas.append(f"### {lang}\n")
        linhas.append(f"Montagem: `contato-{lang}.png`\n")
        linhas.append("| Tela | Imagem | Conteúdo | Textos medidos | "
                      "Problemas |")
        linhas.append("|---|---|---|---|---|")
        for tid in ids:
            res = resultados[(lang, tid)]
            regs = [r for r in REGISTRO if r["lang"] == lang
                    and r["tela"] == tid]
            probs = [r for r in regs if r["problema"]]
            rola = (f"{res['total']:.0f}px, rola "
                    f"({res['visivel']:.0f}px visíveis)"
                    if res["total"] > res["visivel"] + 1 else
                    f"{res['total']:.0f}px, cabe")
            prob_txt = "; ".join(
                f"{p['elemento']}: {p['problema']}" for p in probs) or "nenhum"
            linhas.append(
                f"| {res['nome']} | `{lang}/{tid}-reconstrucao.png` | "
                f"{rola} | {len(regs)} | {prob_txt} |")
        linhas.append("")
    linhas.append("## Observações da conferência\n")
    linhas.append("- A linha dos passos de DPI (a da captura quebrada): os "
                  "quatro botões ocupam 289px com os vãos e sobram 466px "
                  "dos 754. O texto mede 195px em português, 192px em "
                  "inglês e 185px em espanhol, numa linha só dentro do "
                  "espaço que sobra, sem coluna estreita e sem invadir o "
                  "cartão seguinte.\n")
    linhas.append("- O ponto mais apertado é a legenda da telinha TFT em "
                  "inglês, 167px medidos contra 170px úteis conservadores "
                  "da prévia de 190px (88% dos 190px cheios), seguida do "
                  "subtítulo da marca em inglês no menu, 119px em 135px "
                  "com nowrap. Nenhum dos dois corta, mas tradução mais "
                  "longa cortaria.\n")
    linhas.append("- Botões e chips longos em espanhol e inglês quebram "
                  "para a linha de baixo nas linhas flex_wrap (macros, "
                  "remapeamento, TFT, ajustes), aumentando a altura do "
                  "cartão, sem corte na direita.\n")
    linhas.append("- Valores de uma linha só nos medidores do Início "
                  "(\"Carregando\", \"1000 Hz\") cabem nos 147,5px internos "
                  "com a fonte reduzida para 20px acima de 7 caracteres, "
                  "como o código já faz.\n")
    if FALTANDO:
        linhas.append("Chaves pedidas pela reconstrução e ausentes em "
                      "i18n.rs (caíram no português): " +
                      ", ".join(sorted(FALTANDO)) + "\n")
    caminho = os.path.join(OUT, "AUDITORIA.md")
    open(caminho, "w", encoding="utf-8").write("\n".join(linhas))
    print(caminho)
    # medições completas para conferência
    with open(os.path.join(OUT, "medicoes.json"), "w", encoding="utf-8") as f:
        json.dump(REGISTRO, f, ensure_ascii=False, indent=1)
    print(os.path.join(OUT, "medicoes.json"))

if __name__ == "__main__":
    resultados = gerar()
    for lang in ["pt", "en", "es"]:
        montagem(lang, resultados)
    relatorio(resultados)
    if FALTANDO:
        print("CHAVES FALTANDO:", sorted(FALTANDO))
    probs = [r for r in REGISTRO if r["problema"]]
    print(f"medidos={len(REGISTRO)} problemas={len(probs)}")
    for r in probs:
        print("PROBLEMA", r["lang"], r["tela"], r["elemento"],
              repr(r["texto"][:70]), r["largura"], "/", r["container"],
              r["problema"])
