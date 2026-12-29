# Microsoft Store automática

A cada release do Perin no GitHub, o fluxo `Release` publica a
release e depois chama `microsoft-store.yml`. Esse fluxo compila a
etiqueta, monta o MSIX sem assinatura com a identidade real do
Partner Center, valida o pacote, cria uma submissão pela API
oficial da Microsoft Store, troca o pacote antigo pelo novo
preservando listagens e notas, envia o ZIP para a URL SAS,
confirma e acompanha até o pré-processamento. A publicação é
automática depois da certificação. A certificação continua sendo
da Microsoft e pode levar algumas horas ou até três dias úteis.

Se uma submissão já estiver em andamento, a API pode recusar criar
outra. Nesse caso a release do GitHub já saiu e o fluxo da loja
fica vermelho com o motivo. Depois que a submissão anterior
terminar, basta disparar `Microsoft Store` manualmente com a mesma
etiqueta, sem nova release.

## Passo único do dono da conta

A API exige um aplicativo do Microsoft Entra, antes Azure AD,
associado à conta do Partner Center. Isso só o dono da conta pode
criar:

1. No Partner Center, abrir Configurações da conta e associar um
   diretório do Microsoft Entra. Se não houver diretório, criar um
   pelo próprio Partner Center, sem custo adicional segundo a
   Microsoft. É preciso ser administrador global desse diretório.
2. Ainda no Partner Center, em Configurações da conta, Usuários,
   adicionar um aplicativo do Microsoft Entra, criando um novo se
   necessário, com a função **Manager**.
3. Abrir esse aplicativo, copiar **Tenant ID** e **Client ID**,
   clicar em **Add new key** e copiar a chave na hora. Ela não
   aparece de novo depois de sair da página.
4. No GitHub, em cada repositório que publica na loja, abrir
   Settings, Secrets and variables, Actions, e criar:
   - `MS_STORE_TENANT_ID`
   - `MS_STORE_CLIENT_ID`
   - `MS_STORE_CLIENT_SECRET`, com a chave do passo anterior.

Nenhum desses valores entra no código. Tenant e client também vão
como segredos para não espalhar identificador de conta.

## Reaproveitar no Toma e no RustFin

Copiar `msix/submeter.py` e `msix/test_submeter.py`, adaptar o
empacotador e o manifesto de cada app e copiar o fluxo trocando:

- `MS_STORE_APP_ID`, o Store ID do produto;
- `MS_STORE_IDENTITY_NAME`, `MS_STORE_PUBLISHER` e
  `MS_STORE_PUBLISHER_DISPLAY_NAME`, da página Product identity;
- nome do executável, comando de compilação e nome do MSIX.

Os três segredos são os mesmos da conta e precisam existir em cada
repositório, ou como segredos de organização se um dia houver uma.
Pré-requisitos da Microsoft: produto já criado no Partner Center,
pelo menos uma submissão completa feita por lá com classificação
etária, e aplicativo do Microsoft Entra com função Manager.
Submissão criada pela API só deve ser alterada pela API; mexer nela
pelo Partner Center pode impedir confirmar pela API.

Fontes oficiais:
https://learn.microsoft.com/en-us/windows/uwp/monetize/create-and-manage-submissions-using-windows-store-services
https://learn.microsoft.com/en-us/windows/uwp/monetize/manage-app-submissions
