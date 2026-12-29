#!/usr/bin/env python3
"""Empacota e assina o MSIX do Perin sem Windows SDK.

Reproduz o que MakeAppx + SignTool fariam, so com a biblioteca
padrao do Python e o OpenSSL da linha de comando:

- ZIP64 no formato que o Windows espera de um pacote Appx: entradas
  do diretorio central marcadas como versao 4.5, sentinelas ZIP64 no
  EOCD classico, registro e localizador ZIP64, nenhum extra ZIP64
  por entrada.
- AppxBlockMap.xml com SHA-256 por bloco de 64 KiB de cada arquivo
  do payload e do manifesto. [Content_Types].xml, o proprio blockmap
  e a assinatura ficam fora, como no MakeAppx.
- AppxSignature.p7x: prefixo PKCX + PKCS#7 SignedData com
  SpcIndirectDataContent, cujo campo de digest carrega o blob
  "APPX" + AXPC/AXCD/AXCT/AXBM, assinado com RSA PKCS#1 v1.5
  SHA-256 pelo certificado de teste.

Compressao como no MakeAppx: executavel e XML em DEFLATE bloco a
bloco de 64 KiB com Z_FULL_FLUSH, para o Block/@Size do blockmap ser
o tamanho comprimido real de cada bloco, com o marcador final de
2 bytes fora dos blocos. PNG fica armazenado, e nesse caso o
Block/@Size e omitido, porque ele so existe para bloco comprimido.
Toda entrada leva data descriptor ZIP64, com CRC e tamanhos zerados
no cabecalho local e reais no diretorio central.

Uso:
  python3 empacotar.py            # gera unsigned + assinado de teste
  python3 empacotar.py --sem-assinar
  python3 empacotar.py --sem-assinar \
      --identity-name <Package/Identity/Name> \
      --publisher <Package/Identity/Publisher> \
      --publisher-display-name <Package/Properties/PublisherDisplayName>

Com os tres valores do Partner Center, gera o pacote final sem
assinatura para a Microsoft Store assinar na submissao.

O certificado de teste e gerado se nao existir
(Perin-teste-chave.pem + Perin-teste.cer, sujeito igual ao Publisher
do manifesto). E certificado de teste: nao serve para a Loja, que
assina na submissao, e nao deve ser confiado fora do teste.
"""

import base64
import hashlib
import os
import struct
import argparse
import re
import subprocess
import sys
import zlib
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape, quoteattr
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent
EXE = RAIZ / "dist" / "Perin.exe"
def versao_do_cargo():
    texto = (RAIZ / "Cargo.toml").read_text()
    m = re.search(r'^version\s*=\s*"([^"]+)"', texto, re.M)
    if not m:
        raise SystemExit("versao nao encontrada no Cargo.toml")
    return m.group(1)


VERSAO = versao_do_cargo()
BLOCO = 65536
# Data fixa para pacote reproduzivel.
DATA_DOS = (2026, 12, 24, 15, 10, 0)


def dos_datetime():
    ano, mes, dia, hora, minuto, seg = DATA_DOS
    data = ((ano - 1980) << 9) | (mes << 5) | dia
    tempo = (hora << 11) | (minuto << 5) | (seg // 2)
    return tempo, data


def crc32(dados):
    import binascii

    return binascii.crc32(dados) & 0xFFFFFFFF


class Entrada:
    def __init__(self, nome, dados, comprimir=False, no_blockmap=True):
        self.nome = nome  # com barras normais, como no ZIP
        self.dados = dados
        self.comprimir = comprimir
        self.no_blockmap = no_blockmap
        self.crc = crc32(dados)
        self.deslocamento = 0
        self.tamanhos_bloco = None  # so para comprimido
        if comprimir:
            comp = zlib.compressobj(9, zlib.DEFLATED, -15, 9)
            partes = []
            tamanhos = []
            for i in range(0, len(dados), BLOCO):
                saida = comp.compress(dados[i : i + BLOCO]) + comp.flush(zlib.Z_FULL_FLUSH)
                partes.append(saida)
                tamanhos.append(len(saida))
            partes.append(comp.flush(zlib.Z_FINISH))
            self.payload = b"".join(partes)
            self.tamanhos_bloco = tamanhos
        else:
            self.payload = dados

    @property
    def metodo(self):
        return 8 if self.comprimir else 0

    @property
    def lfh_size(self):
        return 30 + len(self.nome.encode())


def escrever_zip64(entradas):
    """ZIP64 do jeito Appx: sem extras por entrada, data descriptor
    ZIP64 em toda entrada, CRC e tamanhos zerados no cabecalho local."""
    tempo, data = dos_datetime()
    corpo = bytearray()
    for e in entradas:
        e.deslocamento = len(corpo)
        nome = e.nome.encode()
        corpo += struct.pack(
            "<IHHHHHIIIHH",
            0x04034B50,  # local file header
            45,  # versao necessaria (ZIP64)
            0x0008,  # data descriptor depois dos dados
            e.metodo,
            tempo,
            data,
            0,  # CRC e tamanhos vao no descriptor e no diretorio central
            0,
            0,
            len(nome),
            0,  # extra
        )
        corpo += nome
        corpo += e.payload
        corpo += struct.pack(
            "<IIQQ", 0x08074B50, e.crc, len(e.payload), len(e.dados)
        )
    inicio_cd = len(corpo)
    for e in entradas:
        nome = e.nome.encode()
        corpo += struct.pack(
            "<IHHHHHHIIIHHHHHII",
            0x02014B50,  # central directory
            45,  # versao feita por (4.5, sistema 0)
            45,  # versao necessaria
            0x0008,
            e.metodo,
            tempo,
            data,
            e.crc,
            len(e.payload),
            len(e.dados),
            len(nome),
            0,  # extra
            0,  # comentario
            0,  # disco inicial
            0,  # atributos internos
            0,  # atributos externos
            e.deslocamento,
        )
        corpo += nome
    tamanho_cd = len(corpo) - inicio_cd
    n = len(entradas)
    # Registro ZIP64 de fim de diretorio central.
    corpo += struct.pack(
        "<IQHHIIQQQQ",
        0x06064B50,
        44,  # tamanho do registro sem assinatura e tamanho
        45,
        45,
        0,
        0,
        n,
        n,
        tamanho_cd,
        inicio_cd,
    )
    # Localizador ZIP64.
    corpo += struct.pack(
        "<IIQI",
        0x07064B50,
        0,
        inicio_cd + tamanho_cd,
        1,
    )
    # EOCD classico com sentinelas ZIP64.
    corpo += struct.pack(
        "<IHHHHIIH",
        0x06054B50,
        0,
        0,
        0xFFFF,
        0xFFFF,
        0xFFFFFFFF,
        0xFFFFFFFF,
        0,
    )
    return bytes(corpo), inicio_cd


def blockmap(entradas):
    linhas = [
        '<?xml version="1.0" encoding="utf-8"?>',
        '<BlockMap xmlns="http://schemas.microsoft.com/appx/2010/blockmap" '
        'HashMethod="http://www.w3.org/2001/04/xmlenc#sha256">',
    ]
    for e in entradas:
        if not e.no_blockmap:
            continue
        nome = e.nome.replace("/", "\\")
        linhas.append(
            f'  <File Name="{nome}" Size="{len(e.dados)}" LfhSize="{e.lfh_size}">'
        )
        for i in range(0, len(e.dados), BLOCO):
            pedaco = e.dados[i : i + BLOCO]
            h = base64.b64encode(hashlib.sha256(pedaco).digest()).decode()
            if e.comprimir:
                tamanho = e.tamanhos_bloco[i // BLOCO]
                linhas.append(f'    <Block Hash="{h}" Size="{tamanho}" />')
            else:
                # Armazenado: Block/@Size e o tamanho comprimido e
                # simplesmente nao existe. Escrever o tamanho cru
                # aqui foi o que a Loja recusou como incompativel.
                linhas.append(f'    <Block Hash="{h}" />')
        linhas.append("  </File>")
    linhas.append("</BlockMap>")
    return ("\n".join(linhas) + "\n").encode()


def content_types(entradas, com_assinatura=False):
    tipos = {
        "exe": "application/x-msdownload",
        "png": "image/png",
        "xml": "application/xml",
    }
    linhas = [
        '<?xml version="1.0" encoding="utf-8"?>',
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">',
    ]
    extensoes = sorted({e.nome.rsplit(".", 1)[-1].lower() for e in entradas if "." in e.nome})
    for ext in extensoes:
        if ext in tipos:
            linhas.append(
                f'  <Default Extension="{ext}" ContentType="{tipos[ext]}" />'
            )
    linhas.append(
        '  <Override PartName="/AppxManifest.xml" '
        'ContentType="application/vnd.ms-appx.manifest+xml" />'
    )
    linhas.append(
        '  <Override PartName="/AppxBlockMap.xml" '
        'ContentType="application/vnd.ms-appx.blockmap+xml" />'
    )
    if com_assinatura:
        linhas.append(
            '  <Override PartName="/AppxSignature.p7x" '
            'ContentType="application/vnd.ms-appx.signature" />'
        )
    linhas.append("</Types>")
    return ("\n".join(linhas) + "\n").encode()


# --- DER minimo para o PKCS#7 -------------------------------------------

def der_len(n):
    if n < 0x80:
        return bytes([n])
    b = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([0x80 | len(b)]) + b


def tlv(tag, conteudo):
    return bytes([tag]) + der_len(len(conteudo)) + conteudo


def seq(*partes):
    return tlv(0x30, b"".join(partes))


def conjunto(*partes):
    return tlv(0x31, b"".join(sorted(partes)))


def oid(texto):
    nums = [int(x) for x in texto.split(".")]
    corpo = bytes([nums[0] * 40 + nums[1]])
    for v in nums[2:]:
        pilha = [v & 0x7F]
        v >>= 7
        while v:
            pilha.append(0x80 | (v & 0x7F))
            v >>= 7
        corpo += bytes(reversed(pilha))
    return tlv(0x06, corpo)


def inteiro(v):
    if isinstance(v, int):
        b = v.to_bytes(max(1, (v.bit_length() + 8) // 8), "big")
        if b[0] & 0x80:
            b = b"\x00" + b
    else:
        b = v
    return tlv(0x02, b)


def octetos(dados):
    return tlv(0x04, dados)


def explicito(n, conteudo):
    return tlv(0xA0 + n, conteudo)


def implicito(n, conteudo):
    return tlv(0xA0 + n, conteudo)


NULO = b"\x05\x00"
ALG_SHA256 = seq(oid("2.16.840.1.101.3.4.2.1"), NULO)
ALG_RSA = seq(oid("1.2.840.113549.1.1.1"), NULO)


def ler_tlv(dados, pos):
    tag = dados[pos]
    pos += 1
    primeiro = dados[pos]
    pos += 1
    if primeiro & 0x80:
        qtd = primeiro & 0x7F
        tamanho = int.from_bytes(dados[pos : pos + qtd], "big")
        pos += qtd
    else:
        tamanho = primeiro
    return tag, pos, pos + tamanho


def emissor_e_serial(cert_der):
    """Extrai Name do emissor e serial do certificado X.509."""
    _, ini, _ = ler_tlv(cert_der, 0)  # Certificate
    _, tbs_ini, _ = ler_tlv(cert_der, ini)  # TBSCertificate
    pos = tbs_ini
    tag, _, fim = ler_tlv(cert_der, pos)
    if tag == 0xA0:  # versao explicita
        pos = fim
    _, _, fim = ler_tlv(cert_der, pos)  # serial
    serial = cert_der[pos:fim]
    pos = fim
    _, _, fim = ler_tlv(cert_der, pos)  # assinatura
    pos = fim
    _, _, fim = ler_tlv(cert_der, pos)  # emissor
    emissor = cert_der[pos:fim]
    return emissor, serial


def garantir_certificado(publisher):
    chave = AQUI / "Perin-teste-chave.pem"
    cer = AQUI / "Perin-teste.cer"
    if chave.exists() and cer.exists():
        return chave, cer
    subprocess.run(
        [
            "openssl", "req", "-x509", "-newkey", "rsa:2048",
            "-keyout", str(chave), "-outform", "DER", "-out", str(cer),
            "-days", "365", "-nodes", "-subj", f"/{publisher.replace('=', '=', 1)}",
            "-addext", "basicConstraints=critical,CA:FALSE",
            "-addext", "keyUsage=critical,digitalSignature",
            "-addext", "extendedKeyUsage=codeSigning",
            "-addext", "subjectKeyIdentifier=hash",
        ],
        check=True,
    )
    os.chmod(chave, 0o600)
    return chave, cer


def assinar(pacote_sem_assinatura, inicio_cd, ct, bm, chave, cer):
    axpc = hashlib.sha256(pacote_sem_assinatura[:inicio_cd]).digest()
    axcd = hashlib.sha256(pacote_sem_assinatura[inicio_cd:]).digest()
    axct = hashlib.sha256(ct).digest()
    axbm = hashlib.sha256(bm).digest()
    blob = (
        b"APPX"
        + b"AXPC" + axpc
        + b"AXCD" + axcd
        + b"AXCT" + axct
        + b"AXBM" + axbm
    )
    # SpcSipInfo: inteiro magico, GUID do SIP do Appx, cinco zeros.
    sip = seq(
        inteiro(0x01010000),
        octetos(bytes.fromhex("4bdfc50a07cee24db76e23c839a09fd1")),
        inteiro(0), inteiro(0), inteiro(0), inteiro(0), inteiro(0),
    )
    dados_indiretos = seq(
        seq(oid("1.3.6.1.4.1.311.2.1.30"), explicito(0, sip)),
        seq(ALG_SHA256, octetos(blob)),
    )
    # messageDigest dos atributos assinados cobre o conteudo da
    # SEQUENCE SpcIndirectDataContent, sem tag e tamanho dela.
    _, conteudo_ini, conteudo_fim = ler_tlv(dados_indiretos, 0)
    resumo = hashlib.sha256(dados_indiretos[conteudo_ini:conteudo_fim]).digest()
    atributos = [
        seq(oid("1.2.840.113549.1.9.3"), conjunto(oid("1.3.6.1.4.1.311.2.1.4"))),
        seq(oid("1.3.6.1.4.1.311.2.1.11"), conjunto(seq(inteiro(0)))),
        seq(oid("1.2.840.113549.1.9.4"), conjunto(octetos(resumo))),
    ]
    atributos_set = conjunto(*atributos)
    assinatura = subprocess.run(
        ["openssl", "dgst", "-sha256", "-sign", str(chave)],
        input=atributos_set, capture_output=True, check=True,
    ).stdout
    cert_der = cer.read_bytes()
    emissor, serial = emissor_e_serial(cert_der)
    signer_info = seq(
        inteiro(1),
        seq(emissor, serial),
        ALG_SHA256,
        implicito(0, b"".join(sorted(atributos))),
        ALG_RSA,
        octetos(assinatura),
    )
    signed_data = seq(
        inteiro(1),
        conjunto(ALG_SHA256),
        seq(oid("1.3.6.1.4.1.311.2.1.4"), explicito(0, dados_indiretos)),
        implicito(0, cert_der),
        conjunto(signer_info),
    )
    pkcs7 = seq(oid("1.2.840.113549.1.7.2"), explicito(0, signed_data))
    return b"PKCX" + pkcs7


def main():
    parser = argparse.ArgumentParser(description="Empacota o MSIX do Perin")
    parser.add_argument("--sem-assinar", action="store_true")
    parser.add_argument("--identity-name")
    parser.add_argument("--publisher")
    parser.add_argument("--publisher-display-name")
    parser.add_argument("--version", help="versao X.Y.Z da release; padrao: Cargo.toml")
    parser.add_argument("--exe", type=Path, help="executavel; padrao: dist/Perin.exe")
    parser.add_argument("--output", type=Path, help="arquivo MSIX de saida")
    args = parser.parse_args()
    identidade_loja = [args.identity_name, args.publisher, args.publisher_display_name]
    if any(identidade_loja) and not all(identidade_loja):
        parser.error("informe os tres valores de identidade do Partner Center")
    if all(identidade_loja) and not args.sem_assinar:
        parser.error("pacote da loja vai sem assinatura; use --sem-assinar")
    assinar_flag = not args.sem_assinar
    versao = args.version or VERSAO
    if not re.fullmatch(r"\d+\.\d+\.\d+", versao):
        parser.error("versao precisa ser X.Y.Z")
    manifesto = (AQUI / "AppxManifest.xml").read_bytes()
    texto_manifesto = manifesto.decode()
    texto_manifesto, trocas = re.subn(
        r'(<Identity\s+Name="[^"]+"\s+Publisher="[^"]+"\s+Version=")[^"]+(")',
        rf"\g<1>{versao}.0\g<2>",
        texto_manifesto,
        count=1,
    )
    if trocas != 1:
        raise SystemExit("versao do manifesto nao foi substituida")
    manifesto = texto_manifesto.encode()
    if all(identidade_loja):
        texto = manifesto.decode()
        texto = texto.replace('Name="HarleyNascimento.Perin"', f'Name={quoteattr(args.identity_name)}')
        texto = texto.replace('Publisher="CN=Harley Nascimento"', f'Publisher={quoteattr(args.publisher)}')
        texto = texto.replace('<PublisherDisplayName>Harley Nascimento</PublisherDisplayName>', f'<PublisherDisplayName>{escape(args.publisher_display_name)}</PublisherDisplayName>')
        if 'Name="HarleyNascimento.Perin"' in texto or 'Publisher="CN=Harley Nascimento"' in texto:
            raise SystemExit("identidade de teste nao foi totalmente substituida")
        manifesto = texto.encode()
    raiz = ET.fromstring(manifesto)
    ns = {"f": "http://schemas.microsoft.com/appx/manifest/foundation/windows10"}
    # A Loja recusa DeviceCapability duplicado: todos os aparelhos de
    # um mesmo nome vivem dentro de um unico elemento.
    nomes_dc = [dc.get("Name") for dc in raiz.findall(".//f:DeviceCapability", ns)]
    duplicados = sorted({n for n in nomes_dc if nomes_dc.count(n) > 1})
    if duplicados:
        raise SystemExit(f"DeviceCapability duplicado no manifesto: {', '.join(duplicados)}")
    identidade = raiz.find("f:Identity", ns)
    publisher = identidade.get("Publisher")
    print(f"identidade: {identidade.get('Name')} {identidade.get('Version')} "
          f"{identidade.get('ProcessorArchitecture')} publisher={publisher}")

    entradas = [Entrada("Perin.exe", (args.exe or EXE).read_bytes(), comprimir=True)]
    assets = sorted((AQUI / "Assets").glob("*.png"))
    if assets:
        for asset in assets:
            entradas.append(Entrada(f"Assets/{asset.name}", asset.read_bytes()))
    else:
        # No GitHub as imagens vivem em base64, como o icone do app,
        # porque a rota de push daqui so leva texto.
        for asset in sorted((AQUI / "Assets").glob("*.png.b64")):
            nome = asset.name.removesuffix(".b64")
            entradas.append(Entrada(f"Assets/{nome}", base64.b64decode(asset.read_text())))
    entradas.append(Entrada("AppxManifest.xml", manifesto, comprimir=True))

    # Blockmap cobre so payload e manifesto. [Content_Types].xml, o
    # proprio blockmap e a assinatura ficam fora, como no MakeAppx.
    bm = blockmap(entradas)
    ct = content_types(entradas, com_assinatura=assinar_flag)
    todas = entradas + [
        Entrada("AppxBlockMap.xml", bm, comprimir=True, no_blockmap=False),
        Entrada("[Content_Types].xml", ct, comprimir=True, no_blockmap=False),
    ]

    pacote, inicio_cd = escrever_zip64(todas)
    destino_unsigned = args.output or AQUI / f"Perin-{versao}-x64-unsigned.msix"
    destino_unsigned.write_bytes(pacote)
    print(f"sem assinatura: {destino_unsigned.name} {len(pacote)} bytes "
          f"sha256={hashlib.sha256(pacote).hexdigest()}")

    if not assinar_flag:
        return
    chave, cer = garantir_certificado(publisher)
    p7x = assinar(pacote, inicio_cd, ct, bm, chave, cer)
    pacote_assinado, _ = escrever_zip64(todas + [Entrada("AppxSignature.p7x", p7x, no_blockmap=False)])
    destino = AQUI / f"Perin-{versao}-x64.msix"
    destino.write_bytes(pacote_assinado)
    print(f"assinado (teste): {destino.name} {len(pacote_assinado)} bytes "
          f"sha256={hashlib.sha256(pacote_assinado).hexdigest()}")
    print(f"certificado publico: {cer.name} (confiar em Trusted People "
          f"so para o teste; chave privada em {chave.name}, nao distribuir)")


if __name__ == "__main__":
    main()
