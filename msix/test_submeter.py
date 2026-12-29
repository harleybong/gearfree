#!/usr/bin/env python3
"""Testes offline da submissao automatica para a Microsoft Store."""

import io
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

import submeter


class TestSubmeter(unittest.TestCase):
    def test_preparar_preserva_listagem_e_troca_pacote(self):
        original = {
            "id": "123",
            "fileUploadUrl": "https://exemplo.invalid/upload?sig=segredo",
            "listings": {"pt-br": {"baseListing": {"title": "Perin"}}},
            "notesForCertification": "justificativa runFullTrust",
            "targetPublishMode": "Manual",
            "applicationPackages": [
                {"fileName": "velho.msix", "fileStatus": "Uploaded", "id": "9"}
            ],
        }
        preparada = submeter.preparar_submissao(original, "novo.msix")
        self.assertEqual(preparada["listings"]["pt-br"]["baseListing"]["title"], "Perin")
        self.assertEqual(preparada["notesForCertification"], "justificativa runFullTrust")
        self.assertEqual(preparada["targetPublishMode"], "Automatic")
        self.assertEqual(preparada["applicationPackages"][0]["fileStatus"], "PendingDelete")
        self.assertEqual(preparada["applicationPackages"][1]["fileName"], "novo.msix")
        self.assertEqual(preparada["applicationPackages"][1]["fileStatus"], "PendingUpload")

    def test_fluxo_completo_sem_rede(self):
        with tempfile.TemporaryDirectory() as pasta:
            pacote = Path(pasta) / "Perin-9.9.9-x64-unsigned.msix"
            with zipfile.ZipFile(pacote, "w") as arquivo:
                arquivo.writestr("AppxManifest.xml", "<Package />")
            chamadas = []

            def falso_json(metodo, url, token=None, corpo=None, tentativas=1):
                chamadas.append((metodo, url, corpo))
                if metodo == "POST" and url.endswith("/submissions"):
                    return {
                        "id": "456",
                        "fileUploadUrl": "https://exemplo.invalid/sas",
                        "applicationPackages": [
                            {"fileName": "velho.msix", "fileStatus": "Uploaded"}
                        ],
                    }
                if metodo == "GET":
                    return {"status": "PreProcessing", "statusDetails": {}}
                return {}

            enviados = []
            with (
                mock.patch.object(submeter, "obter_token", return_value="token-teste"),
                mock.patch.object(submeter, "pedir_json", side_effect=falso_json),
                mock.patch.object(
                    submeter,
                    "enviar_zip",
                    side_effect=lambda url, conteudo: enviados.append((url, conteudo)),
                ),
            ):
                resultado = submeter.submeter(
                    "9PH4BJN5HLND", pacote, "tenant", "client", "secret"
                )
            self.assertEqual(resultado, "456")
            self.assertEqual(
                [metodo for metodo, _, _ in chamadas],
                ["POST", "PUT", "POST", "GET"],
            )
            self.assertTrue(chamadas[2][1].endswith("/456/commit"))
            with zipfile.ZipFile(io.BytesIO(enviados[0][1])) as arquivo:
                self.assertEqual(arquivo.namelist(), [pacote.name])

    def test_falha_apaga_rascunho(self):
        with tempfile.TemporaryDirectory() as pasta:
            pacote = Path(pasta) / "Perin.msix"
            with zipfile.ZipFile(pacote, "w") as arquivo:
                arquivo.writestr("AppxManifest.xml", "<Package />")
            chamadas = []

            def falso_json(metodo, url, token=None, corpo=None, tentativas=1):
                chamadas.append(metodo)
                if metodo == "POST":
                    return {
                        "id": "789",
                        "fileUploadUrl": "https://exemplo.invalid/sas",
                        "applicationPackages": [],
                    }
                if metodo == "PUT":
                    raise submeter.ErroLoja("recusado")
                return {}

            with (
                mock.patch.object(submeter, "obter_token", return_value="token-teste"),
                mock.patch.object(submeter, "pedir_json", side_effect=falso_json),
            ):
                with self.assertRaises(submeter.ErroLoja):
                    submeter.submeter("9PH4BJN5HLND", pacote, "t", "c", "s")
            self.assertEqual(chamadas, ["POST", "PUT", "DELETE"])


if __name__ == "__main__":
    unittest.main()
