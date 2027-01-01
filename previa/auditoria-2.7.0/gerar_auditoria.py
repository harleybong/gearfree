#!/usr/bin/env python3
"""Auditoria visual do Perin 2.7.0: reconstruções rotuladas, NÃO capturas.

Telas novas e alteradas da rodada nos três idiomas: Sony nos três
modelos, Ajustes com Sony e atualização com progresso, K86 geral
com rótulo combinado e menu com pílula. Textos reais de
src/i18n.rs medidos com PIL nas fontes Inter do app, janela
lógica 1024x680, menu 216, conteúdo útil 754. Estouro vira
moldura vermelha e linha no AUDITORIA.md.
"""
import json
import os
import re
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(ROOT, "ui", "fonts")
S = 2
W, H = 1024, 680
MENU = 216
CONTEUDO = 754
CX = MENU + 24

FUNDO = (7, 16, 24); LADO = (13, 22, 38); CARTAO = (16, 24, 39)
BORDA = (34, 48, 63); TEXTO = (238, 241, 255); SUAVE = (139, 147, 184)
ACENTO = (0, 191, 166); VERMELHO = (255, 92, 92); AZUL = (77, 163, 255)


def carregar_i18n():
    src = open(os.path.join(ROOT, "src", "i18n.rs"), encoding="utf-8").read()
    a = src.index("pub const ENTRIES")
    b = src.index("\n];", a)
    lits = re.findall(r'"((?:[^"\\]|\\.)*)"', src[a:b])
    entradas = {}
    for i in range(0, len(lits), 3):
        pt, en, es = (json.loads('"' + lits[i + j] + '"') for j in range(3))
        entradas[pt] = {"pt": pt, "en": en, "es": es}
    return entradas


I18N = carregar_i18n()
LANG = "pt"
FALTANDO = set()
REGISTRO = []
TELA = [""]


def t(pt, *valores):
    e = I18N.get(pt)
    if pt in ("L1", "R1", "L2", "R2", "L3", "R3", "PS"):
        return pt
    if e is None:
        FALTANDO.add(pt)
        s = pt
    else:
        s = e[LANG]
    for v in valores:
        s = s.replace("{}", str(v), 1)
    return s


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
    if not texto:
        return 0.0
    return max(_medidor.textlength(p, font=fonte(tamanho, peso))
               for p in texto.split("\n")) / 4.0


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


def medir(elemento, texto, tamanho, peso, container, modo):
    w = largura(texto, tamanho, peso)
    linhas = quebrar(texto, tamanho, peso, container) if modo == "wrap" else [texto]
    problema = None
    if modo in ("nowrap", "botao", "chip") and w > container + 0.5:
        problema = f"estouro de {w - container:.0f}px numa linha só"
    REGISTRO.append(dict(tela=TELA[0], lang=LANG, elemento=elemento,
                         texto=texto, largura=round(w), container=container,
                         linhas=len(linhas), problema=problema))
    return linhas, problema


class Tela:
    def __init__(self, nome, titulo, subtitulo, menu_ativo):
        TELA[0] = nome
        self.img = Image.new("RGB", (W * S, H * S), FUNDO)
        self.d = ImageDraw.Draw(self.img)
        self.y = 24
        self.menu(menu_ativo)
        self.texto(CX, self.y, titulo, 22, "bold", CONTEUDO, "nowrap")
        self.texto(CX, self.y + 30, subtitulo, 12.5, "regular", CONTEUDO, "nowrap")
        self.y += 64
        self.nome = nome

    def ret(self, x, y, w, h, cor, borda=None, raio=10):
        self.d.rounded_rectangle([x * S, y * S, (x + w) * S, (y + h) * S],
                                 radius=raio * S, fill=cor,
                                 outline=borda, width=S if borda else 1)

    def texto(self, x, y, texto, tamanho, peso, container, modo="wrap",
              cor=TEXTO, elemento="texto"):
        linhas, problema = medir(elemento, texto, tamanho, peso, container, modo)
        for i, linha in enumerate(linhas):
            self.d.text((x * S, (y + i * tamanho * 1.35) * S), linha,
                        font=fonte(tamanho * S, peso), fill=cor)
        if problema:
            self.d.rectangle([x * S, y * S, (x + container) * S,
                              (y + tamanho * 1.5) * S], outline=VERMELHO, width=2 * S)
        return len(linhas) * tamanho * 1.35

    def menu(self, ativo):
        self.d.rectangle([0, 0, MENU * S, H * S], fill=LADO)
        itens = [("Darmoshark M3", "receptor 2,4 GHz · 82%"),
                 ("Attack Shark K86", t("Teclado · {} · {}%",
                                        t("receptor 2,4 GHz carregando pelo cabo"), 71)),
                 ("DualSense", t("Controle Sony · {} · carregando · {}%", t("USB"), 75)),
                 (t("Ajustes"), "")]
        y = 70
        for nome, sub in itens:
            if nome == ativo:
                self.ret(12, y - 6, MENU - 24, 52, (22, 32, 46), BORDA)
            self.texto(24, y, nome, 14, "semibold", MENU - 48, "nowrap",
                        elemento="menu nome")
            if sub:
                # Subtítulo do cartão do menu quebra de linha no
                # app, texto w_full sem nowrap.
                self.texto(24, y + 20, sub, 11, "regular", MENU - 48, "wrap",
                            SUAVE, "menu sub")
            y += 62

    def cartao(self, titulo, linhas, altura=None):
        # linhas: (texto, tamanho, peso, modo, cor)
        alturas = []
        for texto, tamanho, peso, modo, cor in linhas:
            ls = quebrar(texto, tamanho, peso, CONTEUDO - 34) if modo == "wrap" else [texto]
            alturas.append(len(ls) * tamanho * 1.35 + 6)
        h = altura or (34 + sum(alturas) + 14)
        self.ret(CX, self.y, CONTEUDO, h, CARTAO, BORDA, 14)
        self.texto(CX + 17, self.y + 12, titulo, 15, "semibold",
                   CONTEUDO - 34, "nowrap", elemento="titulo cartão")
        yy = self.y + 40
        for (texto, tamanho, peso, modo, cor), alt in zip(linhas, alturas):
            self.texto(CX + 17, yy, texto, tamanho, peso, CONTEUDO - 34,
                        modo, cor, "linha cartão")
            yy += alt
        self.y += h + 12
        return h

    def chips(self, rotulos):
        x = CX + 17
        y = self.y
        for rotulo in rotulos:
            w = largura(rotulo, 12, "semibold") + 24
            medir("chip", rotulo, 12, "semibold", 220, "chip")
            if x + w > CX + CONTEUDO - 17:
                x = CX + 17
                y += 38
            self.ret(x, y, w, 30, (22, 32, 46), BORDA, 15)
            self.d.text(((x + 12) * S, (y + 7) * S), rotulo,
                        font=fonte(12 * S, "semibold"), fill=TEXTO)
            x += w + 8
        self.y = y + 44

    def salvar(self):
        pasta = os.path.join(OUT, LANG)
        os.makedirs(pasta, exist_ok=True)
        self.img.save(os.path.join(pasta, self.nome + ".png"))


def tela_sony(modelo):
    tela = Tela(f"sony-{modelo.lower().replace(' ', '-')}", modelo,
                t("Catalogado, não testado · {} · bateria do controle", t("USB")),
                "DualSense" if modelo == "DualSense" else "")
    tela.cartao(t("Aparelho"), [
        (t("Catalogado, não testado: nenhum controle Sony passou por aparelho real nesta rodada. Lightbar e gatilho adaptativo alteram o estado do controle sem leitura de volta e o Perin não restaura o anterior. Firmware sempre pelo programa oficial PlayStation Accessories."),
         12.5, "regular", "wrap", SUAVE),
        (f"{t('Agora')}: 75%", 13, "regular", "nowrap", TEXTO),
    ])
    tela.cartao(t("Bateria e previsão"), [
        (f"{t('Agora')}: 75%", 13, "regular", "nowrap", TEXTO),
        (f"{t('Previsão')}: {t('{}% · carregando', 75)}", 13, "regular", "nowrap", TEXTO),
    ])
    botoes = [t(x) for x in ["Triângulo", "Círculo", "Cruz", "Quadrado", "L1", "R1",
                             "L2", "R2", "Criar", "Opções", "L3", "R3", "PS",
                             "Touchpad"]]
    if modelo != "DualShock 4":
        botoes.append(t("Mudo"))
    if modelo == "DualSense Edge":
        botoes += [t("Fn esquerdo"), t("Fn direito"), t("Pá esquerda"), t("Pá direita")]
    tela.cartao(t("Teste ao vivo"), [
        (f"{t('Analógicos')}: E 128 127 · D 130 126", 13, "regular", "nowrap", TEXTO),
        (f"{t('Gatilhos')}: L2 0 · R2 255", 13, "regular", "nowrap", TEXTO),
        (f"{t('Touchpad')}: {t('sem toque')}", 13, "regular", "nowrap", TEXTO),
        (f"{t('Giroscópio')}: 0 0 0", 13, "regular", "nowrap", TEXTO),
        (f"{t('Acelerômetro')}: 0 0 0", 13, "regular", "nowrap", TEXTO),
    ])
    tela.chips(botoes)
    tela.cartao(t("Controles do aparelho"), [
        (t("Vibração curta de teste, com parada automática garantida na própria thread, mesmo fechando a tela."),
         12.5, "regular", "wrap", SUAVE),
        (f"{t('Lightbar')}: {t('cores e apagar')}", 13, "regular", "nowrap", TEXTO),
        (f"{t('Gatilhos adaptativos')}: {t('só DualSense e Edge')}",
         13, "regular", "nowrap", TEXTO),
        (t("Sem leitura de volta: lightbar e gatilho alteram o estado do controle e o Perin não restaura o anterior. Apagar e liberar voltam ao repouso."),
         12.5, "regular", "wrap", SUAVE),
    ])
    tela.cartao(t("Firmware e diagnóstico"), [
        (t("Firmware só pelo PlayStation Accessories oficial. O Perin nunca grava firmware."),
         12.5, "regular", "wrap", SUAVE),
    ])
    tela.salvar()


def tela_ajustes():
    tela = Tela("ajustes-sony-atualizacao", t("Ajustes"),
                t("Controle Sony · {}", t("USB")), t("Ajustes"))
    tela.cartao("DualSense", [
        (t("Suporte catalogado, não testado em aparelho real. Leitura, teste ao vivo, lightbar e gatilho adaptativo sem leitura de volta, ditos na tela do aparelho. Firmware só pelo programa oficial PlayStation Accessories."),
         12.5, "regular", "wrap", SUAVE),
        (f"{t('Bateria') if 'Bateria' in I18N else 'Bateria'}: 75%",
         13, "regular", "nowrap", TEXTO),
    ])
    tela.cartao(t("Atualização"), [
        (t("baixando o instalador da versão {}: {}%", "2.7.0", 42),
         12.5, "regular", "wrap", SUAVE),
    ], altura=96)
    # Barra de progresso 42%
    tela.ret(CX + 17, tela.y - 40, CONTEUDO - 34, 7, (34, 48, 63), None, 3)
    tela.ret(CX + 17, tela.y - 40, (CONTEUDO - 34) * 0.42, 7, ACENTO, None, 3)
    tela.cartao(t("Iniciar minimizado com o Windows"), [
        (t("Tarefa PerinStartup da loja ligada: o Windows abre o Perin minimizado no logon."),
         12.5, "regular", "wrap", SUAVE),
        (t("Tarefa PerinStartup desativada por você em Configurações, Aplicativos, Inicialização. Ligue lá ou aqui nos Ajustes para voltar."),
         12.5, "regular", "wrap", SUAVE),
    ])
    tela.salvar()


def tela_k86():
    tela = Tela("k86-geral", "Attack Shark K86",
                t("Teclado · {} · {}%",
                  t("receptor 2,4 GHz carregando pelo cabo"), 71),
                "Attack Shark K86")
    for rotulo in ["receptor 2,4 GHz", "receptor 2,4 GHz carregando pelo cabo",
                   "receptor 2,4 GHz carga completa pelo cabo", "cabo USB",
                   "cabo USB carregando", "cabo USB carga completa",
                   "cabo presente, modo não confirmado",
                   "receptor presente, teclado dormindo",
                   "carregando, cabo não enumerado"]:
        medir("rótulo K86 menu", t("Teclado · {} · {}%", t(rotulo), 71),
              11, "regular", MENU - 48, "wrap")
        medir("rótulo K86 pílula", t(rotulo), 12.5, "semibold", 420, "nowrap")
    tela.cartao(t("Bateria e previsão") if "Bateria e previsão" in I18N else "Bateria", [
        (f"{t('receptor 2,4 GHz carregando pelo cabo')} · 71%",
         13, "regular", "nowrap", TEXTO),
    ])
    tela.salvar()


def main():
    global LANG
    for lang in ["pt", "en", "es"]:
        LANG = lang
        for modelo in ["DualSense", "DualSense Edge", "DualShock 4"]:
            tela_sony(modelo)
        tela_ajustes()
        tela_k86()
    problemas = [r for r in REGISTRO if r["problema"]]
    with open(os.path.join(OUT, "medicoes.json"), "w", encoding="utf-8") as f:
        json.dump(REGISTRO, f, ensure_ascii=False, indent=1)
    linhas = [
        "# Auditoria visual 2.7.0",
        "",
        "Reconstruções rotuladas, não capturas reais. Telas novas e",
        "alteradas da rodada nos três idiomas, textos reais de",
        "src/i18n.rs medidos com PIL nas fontes Inter do app,",
        "janela lógica 1024x680, menu 216, conteúdo útil 754.",
        "",
        f"Textos medidos: {len(REGISTRO)}.",
        f"Chaves sem entrada: {sorted(FALTANDO) if FALTANDO else 'nenhuma'}.",
        "",
    ]
    if problemas:
        linhas.append("## Problemas")
        for p in problemas:
            linhas.append(
                f"- {p['lang']} {p['tela']} {p['elemento']}: {p['problema']} "
                f"em {p['texto']!r} ({p['largura']}px em {p['container']}px)")
    else:
        linhas.append("Sem estouro de texto nas telas reconstruídas.")
    linhas += ["", "Limite: reconstrução por medida e código, sem captura",
               "real do Windows. Corte em tela real continua pedindo o",
               "teste dele."]
    with open(os.path.join(OUT, "AUDITORIA.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(linhas) + "\n")
    print(f"medidos {len(REGISTRO)}, problemas {len(problemas)}, "
          f"faltando {sorted(FALTANDO)}")


if __name__ == "__main__":
    main()
