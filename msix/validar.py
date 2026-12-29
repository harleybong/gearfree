#!/usr/bin/env python3
"""Valida o MSIX do Perin sem Windows: estrutura, manifesto,
blockmap, digests da assinatura e PKCS#7.

Nao prova instalacao nem acesso HID em Windows real; isso so o
teste no PC com os aparelhos prova. Prova que o pacote esta
integro e coerente com o formato que o Windows espera.

Uso: python3 validar.py [pacote.msix]
     python3 validar.py pacote.msix --identity-name HarleyBong.Perin \
         --publisher 'CN=<guid>' --publisher-display-name HarleyBong
"""

import base64
import hashlib
import struct
import subprocess
import sys
import tempfile
import zlib
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
falhas = []
oks = []


def ok(cond, msg):
    (oks if cond else falhas).append(msg)
    print(("OK   " if cond else "FALHA") + " " + msg)


def main():
    args = sys.argv[1:]
    esperado = {}
    resto = []
    i = 0
    while i < len(args):
        if args[i] in ("--identity-name", "--publisher", "--publisher-display-name", "--version", "--exe"):
            esperado[args[i]] = args[i + 1]
            i += 2
        else:
            resto.append(args[i])
            i += 1
    pacote = Path(resto[0]) if resto else AQUI / "Perin-2.5.0-x64.msix"
    dados = pacote.read_bytes()
    print(f"{pacote.name}: {len(dados)} bytes sha256={hashlib.sha256(dados).hexdigest()}")

    # Estrutura ZIP64 do jeito Appx.
    ok(dados[-22:-18] == b"PK\x05\x06", "EOCD classico no fim")
    eocd = struct.unpack("<IHHHHIIH", dados[-22:])
    ok(eocd[3] == 0xFFFF and eocd[5] == 0xFFFFFFFF and eocd[6] == 0xFFFFFFFF,
       "EOCD classico com sentinelas ZIP64")
    ok(b"PK\x06\x06" in dados[-200:], "registro ZIP64 de fim de diretorio central")
    ok(b"PK\x06\x07" in dados[-200:], "localizador ZIP64")

    z = zipfile.ZipFile(pacote)

    def ler(nome):
        try:
            return z.read(nome)
        except Exception as e:
            ok(False, f"leitura de {nome}: {e}")
            return b""

    nomes = z.namelist()
    print("entradas:", ", ".join(nomes))
    ok(z.testzip() is None, "CRC de todas as entradas confere")
    for info in z.infolist():
        ok(info.create_version == 45, f"{info.filename}: diretorio central versao 4.5")
        ok(info.extra == b"", f"{info.filename}: sem extra ZIP64 por entrada")
        ok(info.flag_bits & 0x0008, f"{info.filename}: data descriptor presente")
        lfh = dados[info.header_offset:info.header_offset + 30]
        campos = struct.unpack("<IHHHHHIIIHH", lfh)
        ok(campos[0] == 0x04034B50 and campos[2] & 0x0008 and campos[6:9] == (0, 0, 0),
           f"{info.filename}: cabecalho local com CRC e tamanhos zerados")
        fim_dados = info.header_offset + 30 + campos[9] + campos[10] + info.compress_size
        desc = struct.unpack("<IIQQ", dados[fim_dados:fim_dados + 24])
        ok(desc == (0x08074B50, info.CRC, info.compress_size, info.file_size),
           f"{info.filename}: data descriptor ZIP64 confere com o central")
    assinado = "AppxSignature.p7x" in nomes
    if assinado:
        ok(nomes[-1] == "AppxSignature.p7x", "assinatura e a ultima entrada")
    else:
        print("pacote sem assinatura, formato esperado para a Microsoft Store assinar")

    # Manifesto.
    manifesto = ler("AppxManifest.xml")
    raiz = ET.fromstring(manifesto)
    f = "http://schemas.microsoft.com/appx/manifest/foundation/windows10"
    uap10 = "http://schemas.microsoft.com/appx/manifest/uap/windows10/10"
    rescap = "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
    identidade = raiz.find(f"{{{f}}}Identity")
    versao_esperada = esperado.get("--version", "2.5.0")
    ok(identidade.get("Version") == f"{versao_esperada}.0",
       f"versao do pacote {versao_esperada}.0")
    ok(identidade.get("ProcessorArchitecture") == "x64", "arquitetura x64")
    print("identidade:", identidade.get("Name"), identidade.get("Publisher"))
    if "--identity-name" in esperado:
        ok(identidade.get("Name") == esperado["--identity-name"],
           "Identity Name exato do Partner Center")
    if "--publisher" in esperado:
        ok(identidade.get("Publisher") == esperado["--publisher"],
           "Identity Publisher exato do Partner Center")
    if "--publisher-display-name" in esperado:
        disp = raiz.find(f"{{{f}}}Properties/{{{f}}}PublisherDisplayName")
        ok(disp is not None and disp.text == esperado["--publisher-display-name"],
           "PublisherDisplayName exato do Partner Center")
    app = raiz.find(f"{{{f}}}Applications/{{{f}}}Application")
    ok(app.get("Executable") == "Perin.exe", "executavel Perin.exe")
    ok(app.get("EntryPoint") == "Windows.FullTrustApplication", "entry point full trust")
    ok(app.get(f"{{{uap10}}}RuntimeBehavior") == "packagedClassicApp",
       "RuntimeBehavior packagedClassicApp")
    ok(app.get(f"{{{uap10}}}TrustLevel") == "mediumIL", "TrustLevel mediumIL (fora do AppContainer)")
    caps = raiz.find(f"{{{f}}}Capabilities")
    ok(caps.find(f"{{{rescap}}}Capability[@Name='runFullTrust']") is not None,
       "capacidade restrita runFullTrust declarada")
    hid = caps.findall(f"{{{f}}}DeviceCapability[@Name='humaninterfacedevice']")
    ok(len(hid) == 1, "um unico DeviceCapability humaninterfacedevice (sem duplicidade)")
    aparelhos = [d.get("Id") for dc in hid for d in dc.findall(f"{{{f}}}Device")]
    print("aparelhos HID declarados:", ", ".join(aparelhos))
    ok(len(aparelhos) >= 15, "DeviceCapability HID com VID:PID especificos")
    ok(caps.find(f"{{{f}}}DeviceCapability[@Name='usb']") is None,
       "sem capacidade usb (nao ha WinUSB, e classe HID)")
    for logo in ("Assets/Square150x150Logo.png", "Assets/Square44x44Logo.png",
                 "Assets/StoreLogo.png", "Assets/Wide310x150Logo.png"):
        ok(logo in nomes, f"asset presente: {logo}")

    # Executavel identico ao dist/ atual.
    exe = ler("Perin.exe")
    caminho_exe = Path(esperado.get("--exe", AQUI.parent / "dist" / "Perin.exe"))
    dist = caminho_exe.read_bytes()
    ok(exe == dist, "Perin.exe do pacote identico ao executavel conferido")
    ok(exe[:2] == b"MZ" and struct.unpack_from("<H", exe, struct.unpack_from("<I", exe, 0x3C)[0] + 4)[0] == 0x8664,
       "Perin.exe e PE x86-64")

    # Blockmap: payload e manifesto, cada bloco de 64 KiB.
    # [Content_Types].xml, AppxBlockMap.xml e AppxSignature.p7x fora.
    bm_raiz = ET.fromstring(ler("AppxBlockMap.xml"))
    bns = "http://schemas.microsoft.com/appx/2010/blockmap"
    listados = set()
    for arq in bm_raiz.findall(f"{{{bns}}}File"):
        nome = arq.get("Name").replace("\\", "/")
        listados.add(nome)
        conteudo = ler(nome)
        info = z.getinfo(nome)
        ok(int(arq.get("Size")) == len(conteudo), f"blockmap tamanho {nome}")
        ok(int(arq.get("LfhSize")) == 30 + len(nome.encode()), f"blockmap LfhSize {nome}")
        blocos = arq.findall(f"{{{bns}}}Block")
        esperado_blocos = (len(conteudo) + 65535) // 65536 if conteudo else 0
        ok(len(blocos) == esperado_blocos, f"blockmap blocos {nome}: {len(blocos)}")
        for i, bloco in enumerate(blocos):
            pedaco = conteudo[i * 65536:(i + 1) * 65536]
            h = base64.b64encode(hashlib.sha256(pedaco).digest()).decode()
            if bloco.get("Hash") != h:
                ok(False, f"blockmap hash {nome} bloco {i}")
                break
        else:
            ok(True, f"blockmap hashes {nome}")
        if info.compress_type == 0:
            ok(all(b.get("Size") is None for b in blocos),
               f"blockmap {nome}: armazenado sem Block/@Size")
            ok(info.compress_size == info.file_size,
               f"blockmap {nome}: armazenado com tamanho igual")
        elif info.compress_type == 8:
            tamanhos = [int(b.get("Size")) for b in blocos]
            ok(sum(tamanhos) == info.compress_size - 2,
               f"blockmap {nome}: soma dos Block/@Size = comprimido - 2")
            # Cada segmento comprimido, no tamanho do blockmap, tem
            # de descomprimir exatamente no bloco cru correspondente.
            inicio = info.header_offset + int(arq.get("LfhSize"))
            cru = dados[inicio:inicio + info.compress_size]
            dec = zlib.decompressobj(-15)
            pos = 0
            confere = True
            for i, tam in enumerate(tamanhos):
                saida = dec.decompress(cru[pos:pos + tam])
                pos += tam
                if saida != conteudo[i * 65536:(i + 1) * 65536]:
                    confere = False
                    break
            if confere:
                resto = dec.decompress(cru[pos:]) + dec.flush()
                confere = resto == b"" and dec.eof and pos == info.compress_size - 2
            ok(confere, f"blockmap {nome}: segmentos DEFLATE por bloco conferem")
        else:
            ok(False, f"blockmap {nome}: metodo inesperado {info.compress_type}")
    ok(listados == set(nomes) - {"AppxBlockMap.xml", "[Content_Types].xml", "AppxSignature.p7x"},
       "blockmap cobre so payload e manifesto")
    ok(nomes[-2:] == (["AppxBlockMap.xml", "[Content_Types].xml"] if not assinado
                      else ["[Content_Types].xml", "AppxSignature.p7x"]),
       "ordem final: blockmap, content types" + (", assinatura" if assinado else ""))

    # [Content_Types].xml cobre as partes e nao declara parte ausente.
    ct_raiz = ET.fromstring(ler("[Content_Types].xml"))
    cns = "http://schemas.openxmlformats.org/package/2006/content-types"
    padroes = {d.get("Extension"): d.get("ContentType")
               for d in ct_raiz.findall(f"{{{cns}}}Default")}
    overrides = {o.get("PartName"): o.get("ContentType")
                 for o in ct_raiz.findall(f"{{{cns}}}Override")}
    ok(padroes.get("exe") == "application/x-msdownload", "content types: exe x-msdownload")
    ok(padroes.get("png") == "image/png", "content types: png")
    ok(overrides.get("/AppxManifest.xml") == "application/vnd.ms-appx.manifest+xml",
       "content types: override do manifesto")
    ok(overrides.get("/AppxBlockMap.xml") == "application/vnd.ms-appx.blockmap+xml",
       "content types: override do blockmap")
    ok(("/AppxSignature.p7x" in overrides) == assinado,
       "content types: override da assinatura so quando assinado")

    if not assinado:
        print(f"\n{len(oks)} conferencias ok, {len(falhas)} falhas")
        return 1 if falhas else 0

    # Assinatura: digests recomputaveis e PKCS#7 legivel.
    p7x = ler("AppxSignature.p7x")
    ok(p7x[:4] == b"PKCX", "AppxSignature.p7x com prefixo PKCX")
    info_ass = z.getinfo("AppxSignature.p7x")
    axpc = hashlib.sha256(dados[:info_ass.header_offset]).digest()
    axct = hashlib.sha256(ler("[Content_Types].xml")).digest()
    axbm = hashlib.sha256(ler("AppxBlockMap.xml")).digest()
    for nome, digest in (("AXPC", axpc), ("AXCT", axct), ("AXBM", axbm)):
        ok(b"APPX" in p7x and nome.encode() + digest in p7x,
           f"digest {nome} da assinatura confere com o pacote")
    ok(b"AXCD" in p7x, "digest AXCD presente (nao recomputavel apos assinar)")

    with tempfile.NamedTemporaryFile(suffix=".p7s", delete=False) as tmp:
        tmp.write(p7x[4:])
        caminho = tmp.name
    asn1 = subprocess.run(["openssl", "asn1parse", "-inform", "DER", "-in", caminho],
                          capture_output=True, text=True)
    ok(asn1.returncode == 0, "PKCS#7 legivel pelo OpenSSL (asn1parse)")
    ok("1.3.6.1.4.1.311.2.1.4" in asn1.stdout, "conteudo SpcIndirectDataContent presente")
    ok("1.3.6.1.4.1.311.2.1.30" in asn1.stdout, "SpcSipInfo do Appx presente")
    # Verificacao criptografica da assinatura RSA sobre os atributos:
    # extrai atributos e assinatura via asn1parse nao basta; usa o
    # verificador CMS do OpenSSL aceitando o tipo de conteudo SPC.
    # O conteudo SPC nao e CMS padrao (o eContent e uma SEQUENCE, nao
    # OCTET STRING), entao openssl cms nao verifica; a assinatura RSA
    # e o messageDigest sao conferidos direto, como o Windows faz.
    def filhos(dados, ini, fim):
        pos, saida = ini, []
        while pos < fim:
            tag = dados[pos]; q = pos + 1; primeiro = dados[q]; q += 1
            if primeiro & 0x80:
                n = primeiro & 0x7F
                tamanho = int.from_bytes(dados[q:q+n], "big"); q += n
            else:
                tamanho = primeiro
            saida.append((tag, pos, q, q + tamanho))
            pos = q + tamanho
        return saida
    der = p7x[4:]
    _, _, ci_ini, ci_fim = filhos(der, 0, len(der))[0] if False else (0,0,0,0)
    topo = filhos(der, 0, len(der))
    # ContentInfo e a SEQUENCE inteira; filhos dela:
    _, _, cont_ini, cont_fim = topo[0]
    ci = filhos(der, cont_ini, cont_fim)
    sd = filhos(der, ci[1][2], ci[1][3])[0]          # SignedData
    sd_filhos = filhos(der, sd[2], sd[3])
    encap = filhos(der, sd_filhos[2][2], sd_filhos[2][3])
    indireto = filhos(der, encap[1][2], encap[1][3])[0]  # SpcIndirectDataContent
    resumo = hashlib.sha256(der[indireto[2]:indireto[3]]).digest()
    signer = filhos(der, sd_filhos[4][2], sd_filhos[4][3])[0]
    si = filhos(der, signer[2], signer[3])
    attrs_tag, attrs_ini_total, attrs_ini, attrs_fim = si[3]
    ok(attrs_tag == 0xA0, "atributos assinados em [0] IMPLICIT")
    ok(resumo in der[attrs_ini:attrs_fim],
       "messageDigest confere com o SpcIndirectDataContent")
    attrs_set = b"\x31" + der[attrs_ini_total+1:attrs_fim]
    assinatura = der[si[5][2]:si[5][3]]
    with tempfile.TemporaryDirectory() as td:
        td = Path(td)
        (td/"attrs.der").write_bytes(attrs_set)
        (td/"sig.bin").write_bytes(assinatura)
        subprocess.run(["openssl","x509","-inform","DER","-in",str(AQUI/"Perin-teste.cer"),
                        "-pubkey","-noout","-out",str(td/"pub.pem")], check=True)
        ver = subprocess.run(["openssl","dgst","-sha256","-verify",str(td/"pub.pem"),
                              "-signature",str(td/"sig.bin"),str(td/"attrs.der")],
                             capture_output=True, text=True)
    ok(ver.returncode == 0 and "Verified OK" in ver.stdout,
       "assinatura RSA dos atributos verifica com a chave do certificado")

    # Certificado x Publisher.
    subj = subprocess.run(
        ["openssl", "x509", "-inform", "DER", "-in", str(AQUI / "Perin-teste.cer"),
         "-noout", "-subject", "-nameopt", "RFC2253"],
        capture_output=True, text=True).stdout.strip()
    print("certificado:", subj, "| Publisher:", identidade.get("Publisher"))
    ok(identidade.get("Publisher").replace(" ", "") in subj.replace(" ", ""),
       "sujeito do certificado igual ao Publisher do manifesto")

    print(f"\n{len(oks)} conferencias ok, {len(falhas)} falhas")
    return 1 if falhas else 0


if __name__ == "__main__":
    sys.exit(main())
