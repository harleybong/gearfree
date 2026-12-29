#!/usr/bin/env python3
"""Submete um pacote MSIX ja montado para a Microsoft Store.

Padrao reutilizavel do Perin, Toma e RustFin. Usa somente a
biblioteca padrao do Python e a API oficial de submissao da
Microsoft Store:

1. token do Microsoft Entra por client credentials;
2. cria uma submissao nova, copia da ultima publicada;
3. troca os pacotes antigos pelo pacote novo, preservando
   listagens, preco, classificacao e notas de certificacao;
4. envia um ZIP com o MSIX para a URL SAS devolvida pela API;
5. confirma a submissao e acompanha ate o pre-processamento.

Credenciais vem somente do ambiente, nunca de argumento nem do
codigo: MS_STORE_TENANT_ID, MS_STORE_CLIENT_ID e
MS_STORE_CLIENT_SECRET. No GitHub, sao segredos do repositorio.

Uso:
  MS_STORE_TENANT_ID=... MS_STORE_CLIENT_ID=... \
  MS_STORE_CLIENT_SECRET=... \
  python3 submeter.py --app-id 9PH4BJN5HLND \
      --pacote Perin-2.6.0-x64-unsigned.msix

  python3 submeter.py --app-id 9PH4BJN5HLND \
      --pacote Perin-2.6.0-x64-unsigned.msix --dry-run
"""

import argparse
import io
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

API = "https://manage.devcenter.microsoft.com/v1.0/my"
RECURSO = "https://manage.devcenter.microsoft.com"
SEGREDOS = ("MS_STORE_TENANT_ID", "MS_STORE_CLIENT_ID", "MS_STORE_CLIENT_SECRET")


class ErroLoja(RuntimeError):
    pass


def pedir_json(metodo, url, token=None, corpo=None, tentativas=1):
    """HTTP JSON com repeticao so onde repetir e seguro."""
    dados = None
    cabecalhos = {"Accept": "application/json"}
    if token:
        cabecalhos["Authorization"] = f"Bearer {token}"
    if corpo is not None:
        dados = json.dumps(corpo).encode()
        cabecalhos["Content-Type"] = "application/json"
    ultimo = None
    for tentativa in range(tentativas):
        requisicao = urllib.request.Request(
            url, data=dados, headers=cabecalhos, method=metodo
        )
        try:
            with urllib.request.urlopen(requisicao, timeout=120) as resposta:
                texto = resposta.read().decode("utf-8", "replace")
                return json.loads(texto) if texto.strip() else {}
        except urllib.error.HTTPError as erro:
            detalhe = erro.read().decode("utf-8", "replace")[:2000]
            ultimo = ErroLoja(f"{metodo} {url} respondeu {erro.code}: {detalhe}")
            if erro.code not in (408, 429, 500, 502, 503, 504):
                raise ultimo from erro
        except urllib.error.URLError as erro:
            ultimo = ErroLoja(f"{metodo} {url} falhou: {erro.reason}")
        if tentativa + 1 < tentativas:
            time.sleep(min(30, 2**tentativa * 2))
    raise ultimo


def obter_token(tenant_id, client_id, client_secret):
    corpo = urllib.parse.urlencode(
        {
            "grant_type": "client_credentials",
            "client_id": client_id,
            "client_secret": client_secret,
            "resource": RECURSO,
        }
    ).encode()
    requisicao = urllib.request.Request(
        f"https://login.microsoftonline.com/{urllib.parse.quote(tenant_id)}/oauth2/token",
        data=corpo,
        headers={"Content-Type": "application/x-www-form-urlencoded; charset=utf-8"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(requisicao, timeout=60) as resposta:
            dados = json.loads(resposta.read().decode())
    except urllib.error.HTTPError as erro:
        detalhe = erro.read().decode("utf-8", "replace")[:2000]
        raise ErroLoja(f"token do Microsoft Entra recusado ({erro.code}): {detalhe}") from erro
    token = dados.get("access_token")
    if not token:
        raise ErroLoja("resposta do Microsoft Entra sem access_token")
    return token


def preparar_submissao(submissao, nome_pacote):
    """Troca pacotes preservando todo o resto da submissao copiada."""
    if not submissao.get("id"):
        raise ErroLoja("submissao criada sem id")
    if not submissao.get("fileUploadUrl"):
        raise ErroLoja("submissao criada sem fileUploadUrl")
    pacotes = []
    for pacote in submissao.get("applicationPackages") or []:
        antigo = dict(pacote)
        antigo["fileStatus"] = "PendingDelete"
        pacotes.append(antigo)
    pacotes.append(
        {
            "fileName": nome_pacote,
            "fileStatus": "PendingUpload",
            "minimumDirectXVersion": "None",
            "minimumSystemRam": "None",
        }
    )
    submissao["applicationPackages"] = pacotes
    # Publicar sozinho depois da certificacao, sem clique manual.
    submissao["targetPublishMode"] = "Automatic"
    submissao["targetPublishDate"] = "1601-01-01T00:00:00Z"
    return submissao


def zip_do_pacote(pacote):
    memoria = io.BytesIO()
    with zipfile.ZipFile(memoria, "w", compression=zipfile.ZIP_DEFLATED) as arquivo:
        arquivo.write(pacote, arcname=pacote.name)
    return memoria.getvalue()


def enviar_zip(url_sas, conteudo):
    ultimo = None
    for tentativa in range(3):
        requisicao = urllib.request.Request(
            url_sas,
            data=conteudo,
            headers={
                "x-ms-blob-type": "BlockBlob",
                "Content-Type": "application/zip",
            },
            method="PUT",
        )
        try:
            with urllib.request.urlopen(requisicao, timeout=600):
                return
        except urllib.error.HTTPError as erro:
            detalhe = erro.read().decode("utf-8", "replace")[:1000]
            ultimo = ErroLoja(f"envio do ZIP recusado ({erro.code}): {detalhe}")
            if erro.code not in (408, 429, 500, 502, 503, 504):
                raise ultimo from erro
        except urllib.error.URLError as erro:
            ultimo = ErroLoja(f"envio do ZIP falhou: {erro.reason}")
        if tentativa < 2:
            time.sleep(2**tentativa * 2)
    raise ultimo


def acompanhar(app_id, submissao_id, token, prazo_segundos=1800, intervalo=20):
    fim = time.monotonic() + prazo_segundos
    ultimo_status = None
    while True:
        estado = pedir_json(
            "GET",
            f"{API}/applications/{app_id}/submissions/{submissao_id}/status",
            token=token,
            tentativas=3,
        )
        status = estado.get("status")
        if status != ultimo_status:
            print(f"estado da submissao: {status}", flush=True)
            ultimo_status = status
        if status in ("PreProcessing", "Certification", "Release", "Published"):
            return estado
        if status == "CommitFailed":
            raise ErroLoja(
                "confirmacao da submissao falhou: "
                + json.dumps(estado.get("statusDetails") or {}, ensure_ascii=False)
            )
        if time.monotonic() >= fim:
            raise ErroLoja(
                f"submissao {submissao_id} ainda em {status} apos "
                f"{prazo_segundos} segundos; conferir no Partner Center"
            )
        time.sleep(intervalo)


def submeter(app_id, pacote, tenant_id, client_id, client_secret):
    token = obter_token(tenant_id, client_id, client_secret)
    base = f"{API}/applications/{urllib.parse.quote(app_id, safe='')}/submissions"
    submissao = pedir_json("POST", base, token=token, corpo={})
    submissao_id = submissao.get("id")
    print(f"submissao criada: {submissao_id}", flush=True)
    confirmada = False
    try:
        preparada = preparar_submissao(submissao, pacote.name)
        url_upload = preparada["fileUploadUrl"]
        pedir_json(
            "PUT",
            f"{base}/{submissao_id}",
            token=token,
            corpo=preparada,
        )
        print("submissao atualizada com o pacote novo", flush=True)
        enviar_zip(url_upload, zip_do_pacote(pacote))
        print(f"pacote enviado: {pacote.name} ({pacote.stat().st_size} bytes)", flush=True)
        pedir_json("POST", f"{base}/{submissao_id}/commit", token=token, corpo={})
        confirmada = True
        print("submissao confirmada, aguardando pre-processamento", flush=True)
        estado = acompanhar(app_id, submissao_id, token)
        print(f"Microsoft Store: submissao {submissao_id} em {estado.get('status')}")
        return submissao_id
    except Exception:
        if not confirmada and submissao_id:
            # Nao deixar rascunho preso bloqueando a proxima release.
            try:
                pedir_json("DELETE", f"{base}/{submissao_id}", token=token)
                print(f"rascunho {submissao_id} apagado apos a falha", file=sys.stderr)
            except Exception as erro_limpeza:
                print(
                    f"nao deu para apagar o rascunho {submissao_id}: {erro_limpeza}",
                    file=sys.stderr,
                )
        raise


def main():
    parser = argparse.ArgumentParser(description="Submete MSIX para a Microsoft Store")
    parser.add_argument("--app-id", required=True, help="Store ID do produto")
    parser.add_argument("--pacote", required=True, type=Path)
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="confere pacote e configuracao sem rede nem segredos",
    )
    args = parser.parse_args()

    if not args.pacote.is_file() or args.pacote.suffix.lower() != ".msix":
        parser.error(f"pacote MSIX nao encontrado: {args.pacote}")
    if not zipfile.is_zipfile(args.pacote):
        parser.error(f"pacote nao e um ZIP/MSIX valido: {args.pacote}")

    if args.dry_run:
        print(f"dry-run: app {args.app_id}, pacote {args.pacote.name} "
              f"({args.pacote.stat().st_size} bytes)")
        print("dry-run: criaria submissao, trocaria os pacotes, enviaria "
              "o ZIP para a URL SAS e confirmaria para certificacao")
        return

    faltando = [nome for nome in SEGREDOS if not os.environ.get(nome)]
    if faltando:
        raise SystemExit(
            "segredos da Microsoft Store ausentes: " + ", ".join(faltando)
        )
    submeter(
        args.app_id,
        args.pacote,
        os.environ["MS_STORE_TENANT_ID"],
        os.environ["MS_STORE_CLIENT_ID"],
        os.environ["MS_STORE_CLIENT_SECRET"],
    )


if __name__ == "__main__":
    main()
