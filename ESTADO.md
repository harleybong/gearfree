# GearFree, estado do projeto

Atualizado em 2026-12-19, após a entrega da 1.1.0 em GPUI.

## Estado atual, 1.1.0 em GPUI

Interface refeita em GPUI em 2026-12-19, decisão do Harley após
aprovar o protótipo vivo GPUI do Farol, substituindo o Slint da
1.0 e da 1.0.1. Vendor GPUI corrigido copiado do protótipo do
Farol, com os shaders de include embutido, ligado por
[patch.crates-io]. Animações completas com muito capricho, a
pedido dele: entrada escalonada de cartões, hover com elevação e
sombra, brilho respirando, selo de conexão pulsando, mouse com
halo, bateria contando e barra crescendo, níveis coloridos
entrando em cascata, transições entre as seis telas, Início, DPI
e taxa, Botões só leitura honesta, Perfis, Ajustes e Controle em
breve sem leitura inventada. Paleta verde-água e grafite, fonte
Inter embutida. Leitura e escrita do M3 intactas em
src/device.rs e src/protocol.rs, leitura confirmada no aparelho
real e escrita reforçada no fluxo do oficial desde a 1.0.1.
Previsão de bateria aprendendo o desgaste real, Ko-fi,
atualização baixando e abrindo o instalador, exportar e importar
perfil, diagnóstico copiável e aviso de bateria fraca
reaproveitados da versão Slint. Janela fixa 1024x680, fechar
escondendo explicitamente via Win32 ShowWindow, sumindo da barra
de tarefas quando a opção está ligada, clique na bandeja trazendo
de volta e iniciar minimizado com --minimized. Manifesto de
controles comuns versão 6 e ícone de engrenagem embutidos pelo
windres no build.rs. Verde local: clippy limpo no alvo Windows,
build release, instalador NSIS e zip com programa e instalador,
importações do executável conferidas com objdump, só bibliotecas
do próprio Windows. Falta o teste dele no PC real: abrir sem o
erro de ponto de entrada, fechar para a bandeja sumindo da barra
de tarefas e salvar o DPI vendo o cursor responder. Não publicado
no GitHub nesta rodada.

Histórico curto: as versões egui 0.1.0 a 0.1.4 não leram o M3 pelo
receptor no aparelho dele, timeout em vínculo, identidade e foto,
receptor FF30 na interface 1 confirmado no diagnóstico, tirar e pôr
o receptor não mudou nada. A inspeção do app oficial dele, beta
1.6.7.11, achou o comando de acordar o canal 51 0C 02 antes das
leituras, implementado na 0.2.0 junto do receptor FF31 como
candidato. O teste dele decide: se ler bateria, DPI e taxa reais, a
causa era essa; se não, o diagnóstico novo mostra a resposta do
comando de acordar.

GitHub: repositório harleybong/gearfree publicado com a versão
1.1.2, código e release com instalador e zip.

## O que é

PairFree para mouses, só PC, começando pelo Darmoshark M3 do Harley.
Nome provisório GearFree, ele pode trocar. Prévia aprovada em
`previa/previa.html`, interface real idêntica a ela: menu lateral,
cartões em grade, janela sem maximizar nem tela cheia.

## Protocolo, com evidência

Fonte aberta: Barba2k2/darmoshark-m3-configurator, PROTOCOL.md (MIT),
confirmado lá em M3 real firmware 2.0.9r; bateria também no driver
darmoshark do Wireless-Device-Battery-Monitor. Implementação própria
a partir dos fatos, sem copiar código.

- Cabo: 248A:FF12, interface 2, página 0x8C, escrita no relatório de
  recurso 0x52 (64 bytes), silenciosa; leitura de configuração não
  existe no cabo, só identidade e bateria no 0x51.
- Receptor 2,4 GHz: 248A:FF30, interface 1, página 0x8C, comandos de
  20 bytes no 0x51, confirmação 54 E4 status, resposta no próprio
  relatório de recurso. Status 2 é mouse dormindo.
- Leitura: bond opcode 3, identidade e bateria opcode 6, snapshot de
  configuração opcode 7 (perfil, nível e taxa por slot, cinco DPI,
  bits do sensor, níveis ligados, debounce, sono).
- Escrita: DPI opcode 64, taxa 65, sensor e levantamento 66 (reenviar
  os cinco interruptores como estão), debounce 67, perfil 14.
- Armadilhas tratadas no código: buffer de recurso com resposta
  velha, eco do opcode obrigatório, leitura de outro opcode no meio
  antes de repetir a mesma leitura, drenar confirmações velhas,
  gravação pelo receptor só dada como feita após leitura de volta.

## Versão 0.1.0

Funcionando no código, aguardando o teste dele no M3 real:

- Início com bateria, DPI, taxa e conexão lidos do mouse
- DPI e taxa graváveis, com conferência de leitura pelo receptor
- Levantamento e debounce graváveis do mesmo jeito
- Perfis do mouse trocáveis, exportar e importar em arquivo
- Aviso de bateria fraca, iniciar com o Windows na bandeja sem
  piscar, fechar para a bandeja, atualização que baixa e abre o
  instalador

Ainda não, dito com honestidade na própria tela:

- Botões são só leitura dos padrões nesta versão. O remapeamento
  (opcodes 82, 97, 98) entra depois de confirmar a leitura dos
  botões no M3 dele, sem comando chutado.
- Macros idem, rodada seguinte.
- Bluetooth não configura, limite do aparelho, igual ao oficial.

## Regras dele aplicadas

Rust, sem console no Windows, bandeja minimizando em vez de
esconder, configuração lida antes da janela, atualização terminando
em baixar e abrir o instalador, sem dados pessoais no código,
compilar e testar localmente antes do GitHub, release depois do
verde local sem perguntar.

## Próximos passos

1. Teste dele da 1.0 no M3 real: instalar pelo zip, salvar um DPI
   e confirmar que gravou e o cursor respondeu. Leitura e bateria
   já confirmadas por ele; a gravação é o que falta fechar.
2. Com a gravação confirmada, rodada dos botões: ler opcode 97/98,
   mapear o formato com evidência, só então gravar opcode 82.
3. Macros depois dos botões.
4. Publicar no GitHub como GearFree quando ele liberar o
   repositório na lista de acessíveis ao Muse.

## 1.2.0 idiomas, 2026-12-19

Português, inglês e espanhol em todas as telas, sistema por padrão e opção manual nos Ajustes aplicada na hora, teste de paridade das chaves. Instalador MUI nos três idiomas. Bandeja com a engrenagem real em 32 px, janela nascendo escondida no iniciar minimizado, auxiliares escondidas em ciclo rápido de 30 ms nos primeiros segundos, autostart para o executável instalado em %LOCALAPPDATA%\GearFree e instalador sem marca de download. SmartScreen restante é reputação de executável sem certificado confiável, sem contorno.


## 1.2.1, 2026-12-19

Mesma base da 1.2.0 com autocura do autostart: ao abrir com iniciar com o Windows ligado, a chave Run é regravada apontando para o executável instalado, corrigindo entradas antigas para executável baixado. Idiomas, ícone da bandeja e janela transparente corrigidos mantidos.

## 1.2.2, 2026-12-19

Correção de abre e fecha na mesma hora: a segunda abertura só
encerra depois de ver a janela existente visível, senão abre a
própria; esconder auxiliares não roda sem o HWND da principal e
nunca esconde janela com título GearFree; mostrar restaura antes
de exibir; abertura e pânico registrados em abertura.log na pasta
de configuração.

## 1.2.3, 2026-12-19

Causa provada do abre e fecha pelo abertura.log no PC do Harley:
janela aberta e pânico em src/device.rs:190, range end index 22
out of range for slice of length 21, três vezes. O hidapi no
Windows devolve n maior que o buffer e buf[1..n] derrubava o app,
com panic abort levando o processo inteiro. Correção: limite de
todos os fatiamentos HID pelo tamanho do buffer, testes de quadro
de 21 bytes com n 22 e quadros curtos, thread do aparelho com
catch_unwind e sem panic abort, leitura do mouse nunca derruba o
app.

## 1.2.4, 2026-12-19

A 1.2.3 nem abria no PC do Harley: executável instalado com o
tamanho exato dela, nenhum processo e nenhuma linha nova no
abertura.log, ou seja, morria antes da primeira escrita do log.
A única mudança estrutural da 1.2.3 foi remover o panic abort,
que inchou o executável em 1,28 MB de tabelas de unwind, com
importações idênticas às da 1.2.2. A 1.2.4 restaura o perfil que
abria, mantém o limite dos fatiamentos HID que era a correção de
verdade, e registra a abertura na primeira linha do main, com
versão, sincronizada e com reserva na pasta temporária.
