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

## Bateria carregando sem atualizar a porcentagem, relato de 2026-12-20

Captura do Harley: 4%, carregando, 100% em cerca de 3 h 50 min
aprendendo, e a porcentagem não sobe na tela. Investigação no
código, sem versão nova, correção para sexta 2026-12-25 junto da
carga ao conectar o cabo e do menu da bandeja.

O que o código faz hoje: a interface roda poll a cada 400 ms e
manda Command::Refresh quando passam 10 s da última leitura; a
thread do aparelho faz refresh completo, acordar o canal, foto
opcode 7, identidade opcode 6 com a bateria no byte 10 do
payload, vínculo opcode 3, e a tela redesenha a cada relatório.
Não há cache do percentual na interface. Com receptor presente, a
leitura volta pelo receptor e a identidade do cabo nunca é lida,
mesmo com o cabo ligado e carregando. Se a identidade pelo
receptor falhar, a bateria vira None e a tela mostra traços, não
congela no valor velho. Percentual parado em 4% com a tela viva
significa, pelo código, uma de duas coisas: as leituras chegam e o
mouse devolve sempre 4% pelo receptor durante a carga, ou a
thread do aparelho está atrasada enfileirando Refresh, porque cada
refresh completo pode levar muitos segundos quando alguma leitura
tenta os seis tamanhos de quadro com prazo de 700 ms cada, e a
fila de comandos não tem limite nem descarte de pedido repetido.

Limite do aparelho, com evidência externa: programa que lê o M3
pelo receptor do mesmo jeito do driver oficial mostra carregando
sem porcentagem durante a carga, e a porcentagem só volta ao tirar
o cabo. Isso combina com o firmware segurando ou atualizando
devagar o percentual enquanto carrega. Na velocidade da reserva
atual, 25 pontos por hora, um ponto leva cerca de 2 min e meio,
então poucos minutos parado pode ser só o passo do percentual.

Correção desenhada para sexta: com cabo presente, ler também a
identidade pelo cabo e preferir o percentual do cabo quando ele
responder, registrando os dois valores e a hora de cada leitura no
diagnóstico; limitar a fila a um Refresh pendente, descartando
pedido repetido enquanto um está em andamento; guardar o tamanho
de quadro que o receptor já provou responder, para o refresh não
tentar seis tamanhos toda vez; mostrar na tela a hora da última
leitura de bateria, para percentual parado ficar visível como
leitura velha ou valor do aparelho; teste no M3 real dele
carregando por pelo menos 15 minutos, comparando receptor e cabo
no diagnóstico. Se os dois caminhos devolverem o mesmo valor
parado, o limite é do firmware e a tela passa a dizer isso com
honestidade, sem inventar subida estimada como se fosse leitura.

## Aviso de segurança do MouseFree antigo ao ligar o PC, 2026-12-20

Harley relatou em 2026-12-20, com captura: ao ligar o PC aparece
aviso de segurança do Windows, fornecedor desconhecido, para
MouseFree.exe antigo em pasta temporária de zip extraído, caminho
em AppData Local Temp com sufixo de zip. É a entrada de autostart
legada do MouseFree, separada da entrada do GearFree. A autocura
atual só reescreve a chave do GearFree para o executável instalado
e não toca na entrada legada, por isso o aviso volta a cada início
do Windows.

Correção para sexta 2026-12-25, junto da carga ao conectar o cabo,
do menu da bandeja e da porcentagem carregando: na abertura,
remover entradas legadas de autostart MouseFree e GearFree
apontando para Temp ou zip extraído, mantendo só a entrada do
executável instalado em AppData Local GearFree. Sem lançar versão
antes de sexta por causa disso.

## Não inicia com o Windows mesmo com a opção ligada, 2026-12-20

Harley relatou em 2026-12-20 que o GearFree não inicia com o
Windows mesmo com a opção ligada nos Ajustes. Investigação no
código, sem lançar versão agora:

- A opção salva `start_with_windows` no `config.json` e chama
  `set_start_with_windows`, que grava a chave Run com
  `"GearFree.exe" --minimized` apontando para o executável
  instalado quando ele existe. O caminho e o argumento estão
  certos no código.
- A gravação usa `reg add` e o resultado é descartado sem
  conferência. Se o `reg` falhar, nada avisa e a tela continua
  mostrando a opção ligada.
- O código nunca lê nem limpa o estado de inicialização
  desativada do Windows em `StartupApproved\Run`. Se o GearFree
  foi desativado em Configurações, Aplicativos, Inicialização,
  a chave Run pode existir e mesmo assim o Windows não executa.
  É a causa mais provável junto do aviso legado do MouseFree,
  porque mexer na inicialização para desligar o MouseFree pode
  ter desligado o GearFree junto, e ligar a opção no app não
  desfaz esse estado.
- A leitura das configurações é frágil: `start_with_windows`,
  `low_battery_alert` e `profile_names` não têm valor padrão no
  serde, então um `config.json` antigo sem um desses campos
  falha inteiro e volta tudo para o padrão, com a opção
  desligada, sem aviso. Erros ao salvar também são descartados.
- O ícone da bandeja é criado com `.ok()` sem conferência. Se
  ele falhar no início minimizado, o app pode até estar rodando
  invisível, sem janela e sem bandeja, parecendo que não
  iniciou.
- O instalador só apaga a chave Run na desinstalação e abre o
  app no fim da instalação, o que dispara a autocura. Ele não
  é a causa.

Correção desenhada para sexta 2026-12-25, junto da limpeza do
legado MouseFree: gravar a chave Run pela API do Windows com
conferência de leitura de volta e erro visível nos Ajustes e no
diagnóstico; ao ligar a opção, limpar o estado desativado em
`StartupApproved\Run` para o GearFree; valores padrão no serde
para todos os campos das configurações e erro ao salvar
registrado; conferir a criação do ícone da bandeja no início
minimizado e registrar no `abertura.log`; teste real reiniciando
o PC dele com a opção ligada, conferindo processo, bandeja e
log. Sem lançar versão antes de sexta por causa disso.

## Ajustes cortados embaixo, corrigir na sexta

Captura do Harley em 2026-12-20: a interface dos Ajustes está
cortada na borda inferior da janela fixa. Os cartões Apoie o
projeto, Atualização e Diagnóstico da leitura aparecem com os
botões cortados embaixo, Ko-fi, Verificar e Copiar pela metade.

Correção para sexta 2026-12-25: conferir a altura do conteúdo
em todas as telas e nos três idiomas, português, inglês e
espanhol, porque texto mais longo muda a altura. Ajustar com
rolagem na área de conteúdo ou espaçamento menor para nada
cortar na janela fixa, sem quebrar o visual aprovado nem as
animações. Teste visual nos três idiomas antes de entregar,
tela por tela, conferindo a borda inferior.

## Controle cortado na direita, mesma correção de sexta

Captura do Harley em 2026-12-20: a tela Controle mostra o
texto do cartão 8BitDo Pro 3 cortado na direita, a frase
sobre mapear o protocolo termina fora do cartão, sem quebra
de linha.

Mesma correção de sexta 2026-12-25 dos Ajustes cortados:
conferir largura e quebra de texto em todas as telas e nos
três idiomas, português, inglês e espanhol, porque texto
mais longo muda a largura. Nenhum texto pode passar da borda
do cartão nem da janela fixa. Teste visual nos três idiomas
antes de entregar, tela por tela, conferindo as bordas
inferior e direita.

## GearFree aparece ao voltar do Nightjar, relato de 2026-12-20

Harley relatou em 2026-12-20: toda vez que sai da tela do PC
pelo Nightjar e volta, o GearFree aparece na tela do PC, mesmo
estando na bandeja. Investigação no código, sem lançar versão
agora, correção para sexta 2026-12-25 junto do pacote.

Causa mais provável, com evidência no código: o GPUI
vendorizado trata mudança de tela em
vendor/gpui/src/platform/windows/events.rs,
handle_display_change_msg, respondendo a WM_DISPLAYCHANGE.
Quando o monitor onde a janela estava sai de cena, o código
chama ShowWindow com SW_SHOWNORMAL sem conferir se a janela
estava escondida de propósito na bandeja. O comentário do
próprio GPUI diz que o sistema move a janela para outro
monitor e a minimiza, e que ele desminimiza. Sair e voltar
pelo Nightjar mexe com a tela do PC, resolução ou monitor
virtual, que é exatamente o evento que dispara esse caminho.
Janela escondida com SW_HIDE pelo mostrar_janela(false) volta
visível e ativa pelo SW_SHOWNORMAL, sem clique na bandeja e
sem segunda abertura.

O que não é, conferido no código: o poll de 400 ms só lê o
mouse, redesenha com cx.notify e chama esconder_auxiliares,
que pula a janela principal e qualquer janela com título
GearFree, então ele nunca mostra a principal, mas também
nunca reesconde se algo a mostrar. A bandeja só mostra em
clique esquerdo, clique duplo ou item Abrir. A instância
única só mostra quando um segundo processo abre. O
cx.activate(true) só roda na abertura sem --minimized. Não
há no app estado de visibilidade desejada: esconder é só um
ShowWindow solto, e nenhum vigia confere depois se a janela
voltou a aparecer sem pedido.

Correção desenhada para sexta 2026-12-25, junto do pacote:
no GPUI vendorizado, handle_display_change_msg só desminimiza
se a janela estava visível ou minimizada antes, nunca se
estava escondida com SW_HIDE, conferindo IsWindowVisible e
IsIconic antes do ShowWindow. No app, estado explícito de
visibilidade desejada, atualizado só por mostrar_janela,
fechar para a bandeja, início minimizado e clique na
bandeja; o poll confere a janela principal e reesconde na
hora se ela estiver visível sem pedido, registrando a
ocorrência no abertura.log e no diagnóstico. A segunda
abertura da instância única precisa sinalizar o processo
existente, por evento nomeado conferido no poll, para o
vigia não desfazer o clique no atalho. Teste real no PC
dele: GearFree na bandeja, sair e voltar pelo Nightjar
algumas vezes e conferir que não aparece; depois abrir pela
bandeja e pelo atalho e conferir que abre normal. A mesma
conferência vale para os outros apps GPUI com bandeja,
Farol incluído, porque o caminho é do GPUI vendorizado.

## Teclado Attack Shark K86 antes do controle, pedido de 2026-12-20

Harley disse em 2026-12-20 que o teclado dele é um Attack
Shark K86 e que quer integração no GearFree antes do módulo
do controle 8BitDo Pro 3. Sem lançar versão agora; entra
como próximo módulo, com prévia aprovada antes de construir
a tela, leitura primeiro e teste no teclado real antes de
qualquer gravação virar padrão.

Plano com evidência: o protocolo do K86 está documentado em
projeto aberto, com duas famílias de aparelho, 3151:4015 e
3151:5002. Primeiro passo é identificar qual família é a
dele pela leitura dos descritores, sem escrever nada.

O que dá para implementar, por cabo USB: iluminação das
teclas e das laterais, cor por tecla, remapeamento em 3
perfis e na camada Fn, macros com 50 slots, tela TFT com
imagem, GIF, relógio e estatísticas, leitura de bateria e
do modo de conexão.

Fora por enquanto: configuração por 2,4 GHz e por
Bluetooth. Firmware só pelo programa oficial, com botão no
GearFree para a página oficial se fizer sentido, sem gravar
firmware com chute.

## Previsão de bateria aprendida e exceção de dock, ordem de 2026-12-20

Harley ordenou em 2026-12-20: todo dispositivo com bateria
nos apps dele mostra tempo previsto para a bateria acabar e
para carregar até 100%, calculado por algoritmo aprendendo o
desgaste e o padrão de uso real, igual ao que já existe para
o mouse, nunca fator fixo inventado. Vale para o GearFree
inteiro, o teclado Attack Shark K86, o controle 8BitDo
Pro 3 e dispositivos futuros.

Exceção: dispositivo com dock de carregamento, como o
Pro 3 dele, onde a previsão não faz sentido se o aparelho
fica no dock carregando. Nesses, o usuário escolhe nos
ajustes se usa com dock ou não. Com dock: sem previsão, só
percentual e estado carregando. Sem dock: previsão aprendida
normal, de descarga e de carga até 100%.

Sem lançar versão agora. Entra na construção dos módulos do
K86 e do controle, reaproveitando o algoritmo do mouse com
histórico próprio por dispositivo.

## K86 na sexta 2026-12-25, ordem de 2026-12-20

Harley mandou em 2026-12-20 fazer a integração do teclado
Attack Shark K86 na sexta-feira 2026-12-25, junto do pacote
de correções já agendado. O agendamento existente
gearfree-correcoes-sexta-2026-12-25, sexta 2026-12-25 por
volta das 11h07 nesta conversa, foi atualizado e passou a
se chamar GearFree: correções e teclado K86 de sexta, sem
agendamento duplicado.

Na sexta, junto das correções: prévia da tela do teclado
aprovada antes de construir, leitura primeiro identificando
a família do K86 dele entre 3151:4015 e 3151:5002, e depois
em fases com leitura de volta iluminação e laterais, cor por
tecla, remapeamento em 3 perfis e camada Fn, macros nos 50
espaços, tela TFT com imagem, GIF, relógio e estatísticas,
e bateria com previsão aprendida igual ao mouse. Teclado
antes do controle 8BitDo Pro 3, como ele pediu.

## Notificação de bateria baixa como PowerShell, relato de 2026-12-21

Em 2026-12-21, a notificação de bateria baixa no PC dele
apareceu nomeada como Windows PowerShell 5.1, com título
GearFree e texto da bateria do M3 em 4%.

Causa conferida na fonte: o aviso sai por notify-rust em
src/main.rs sem app_id definido, e o app não registra
AppUserModelID próprio em atalho nem instalador. Sem
identidade própria, o toast do Windows cai no caminho do
PowerShell e o cabeçalho mostra PowerShell em vez do app.

Correção no pacote de sexta 2026-12-25, junto da
renomeação GearFree para Perin: registrar AUMID do Perin
no atalho do menu Iniciar e no instalador, enviar o toast
por esse AUMID com nome e ícone do Perin, nunca PowerShell,
e conferir no PC real o cabeçalho Perin com ícone na
notificação de bateria baixa. Padrão para todo app de PC
dele que notifica, registrado no AGENTS. Sem lançar versão
agora.

## Perin antecipado, condicionado ao ok no Sonin, 2026-12-21

Em 2026-12-21, Harley disse que quando der o ok no Sonin,
pode começar a fazer o Perin, antecipando o pacote que
estava para sexta 2026-12-25. Não começar agora, só quando
ele der o ok no Sonin. O pacote é o já registrado:
renomeação GearFree para Perin, correções pendentes e
teclado Attack Shark K86 com prévia aprovada e leitura
primeiro, antes do controle 8BitDo Pro 3.

Correção dele ainda em 2026-12-21, na mesma hora: o Perin
só depois de assinar o Sonin 2.0. Aguardar liberação, não
começar ainda. O início que tinha sido liberado foi
cancelado.

## Prévia do K86 aprovada, 2026-12-21

Em 2026-12-21, Harley aprovou a prévia do teclado
Attack Shark K86 em previa/previa-k86.html com "está
ótimo", incluindo a configuração da tela LCD/TFT:
imagem e GIF, relógio, estatísticas e apagar. A prévia
aprovada é a especificação da tela do teclado, idêntica,
não apenas parecida.

Trabalhar no pacote do Perin assim que assinar o Sonin
2.0, sem começar antes.

## Ícone na bandeja com bateria em porcentagem, pedido de 2026-12-21

Harley pediu em 2026-12-21, com captura: ícone na bandeja
mostrando a bateria do periférico em porcentagem, circular
com o número no meio. Entra no pacote do Perin em andamento,
sem código neste registro.

Desenho: ícone gerado dinamicamente com o percentual do
aparelho principal, cor mudando com o nível e carregando
indicado no próprio ícone. Tooltip com aparelho, percentual
e previsão aprendida. Atualização junto da leitura de
bateria, sem redesenhar à toa quando nada mudou. Escolha do
aparelho mostrado nos Ajustes se houver mais de um. Conferir
a legibilidade no tamanho real da bandeja, em barra clara e
escura, antes de entregar.

Refino dele ainda em 2026-12-21: opção de aparecer todas
as baterias, um ícone na bandeja por aparelho conectado,
com o ícone do dispositivo no centro do círculo (teclado,
mouse, controle). Nos Ajustes, escolha entre um aparelho só
ou todas as baterias. Cada ícone com o percentual, cor por
nível, carregando indicado e tooltip próprio do aparelho.

## Perin 2.0 em andamento, liberação de 2026-12-21

Em 2026-12-21, o Sonin 2.0 foi assinado e publicado e o
Harley liberou começar o Perin na hora, antecipando o
pacote de sexta 2026-12-25, sem repetir na sexta o que já
tiver sido feito. A prévia do K86 foi aprovada por ele
como especificação, incluindo a tela LCD/TFT. Etapa 2
fechada no mesmo dia: módulo do K86, leitura do mouse
corrigida e guarda do GPUI contra a janela ressuscitar.
Etapa 3 em andamento: interface completa igual à prévia,
correções de janela e bandeja com ícone de bateria e
renomeação para Perin. Pedido dele no mesmo dia: lançar
como 2.0. Os agendamentos de sexta foram conferidos e
ganharam a guarda de não repetir Sonin e Perin já
lançados, só conferir e executar o que faltar.

## Perin 2.0.0, 2026-12-21

Pacote antecipado concluído no código e verde local: renomeação
GearFree para Perin, módulo Attack Shark K86 pela prévia aprovada
(iluminação, cor por tecla, remapeamento 3 perfis e Fn, macros,
tela TFT PNG/GIF/BMP, relógio e estatísticas, configuração por
cabo), correções de bandeja, carga, porcentagem, autostart e
legado, janela que ressuscitava, notificação com identidade Perin,
ícone circular de bateria na bandeja com opção de todas e ícone
central por aparelho, menu inteligente, animação de aba e três
idiomas com 343 chaves. Limite honesto: K86 sem leitura de bateria
neste protocolo, sem percentual inventado; JPG não entra na tela
TFT. Verde local: cargo check e clippy alvo Windows, 39 testes de
k86/device/protocol em harness, build release Windows
Perin.exe 15.862.784 bytes, instalador NSIS e zip
Perin-2.0.0.zip SHA-256
275422302ac19c5609918a82098156ad1efcc08566c89ff3e25636679943882d.
Falta teste no PC e aparelhos reais dele.

## Perin 2.0.1, bateria do K86 e temperatura, 2026-12-21

Correção dele: dá para ler a bateria do K86, o app de bandeja
dele lê. Fonte aberta BatteryTray, MIT: receptor Rongyuan
3151:4011, status 0xF7 na coleção FFFF:0002 interface 2,
resposta com report ID [00 canRead kbBattery mouseBattery
kbOffline mouseOffline], nível byte 2, offline byte 4, zero é
sem leitura. Implementado: thread leve a cada 30 s, percentual
na visão geral e na bandeja circular, histórico próprio
battery-history-k86.json, previsão aprendida igual ao mouse,
hora da última leitura, sem inventar carregando porque não há
campo confiável. Com cabo carregando em 2,4 GHz o nível pode
vir inflado em modelos da plataforma, limite registrado.

Temperatura na tela LCD: o pacote nativo de estatísticas tem
campo de temperatura da CPU no byte 17, confirmado no projeto
aberto do K86 para Linux, que manda a cada 1 s. No Perin o
botão de estatísticas virou liga e desliga, atualizando a cada
5 s sem gravar na memória da tela. Temperatura da CPU pelo
contador de zona térmica do Windows quando a placa expõe,
valor fora da faixa vira zero. GPU não tem campo no painel
nativo e painel próprio regravaria a memória da tela a cada
atualização, então fica fora para não desgastar o teclado.

Correções das capturas dele na 2.0.1, 2026-12-21: ícones da
bandeja refeitos em 128 px com supersampling interno de 4x,
silhueta cheia grande de mouse, teclado e controle e percentual
em traço grosso, conferidos ampliados e em 24 e 16 px em barra
clara e escura em previa/icones-bandeja-conferencia.png. Texto
cortado: causa era item flex sem min_w(0), texto impunha a frase
inteira como largura mínima; corrigido em texto, grade2,
item_linha, coluna de conteúdo, rolagem e todos os flex_1, menu
lateral rolável e token longo com ponto de quebra no aviso.
Aviso com aparelho dono: aviso do teclado nunca aparece na tela
do mouse. Bandeja nos Ajustes com interruptor por aparelho,
atalhos Todas e Nenhuma, salvo em tray_devices com migração da
config antiga, espaçamento compacto e Apoie, Atualização e
Diagnóstico em grade de duas colunas.

K86 pelo receptor 2,4 GHz 3151:4011: ponte documentada no
ashk86 aberto, MIT, FE 40, F6 0A, status F7 com escrita e
resposta prontas e busca com FC. Cabo primeiro, receptor
depois. Pelo receptor: leitura, iluminação principal, sono e
relógio da tela, gravação em envio único conferida por leitura
de volta, escrita só na YC3121 de id 1168. Perfil, lateral,
debounce, remapeamento, macros, cor por tecla, estatísticas,
imagem e apagar tela pelo cabo, com nota na tela do teclado e
aviso honesto ao tentar. Família pelo receptor só pelo id do
8F. Verde local: fmt, clippy -D warnings alvo Windows, testes
compilando e build release Windows. Zip 2.0.1 remontado com
programa e instalador. Falta teste no PC e aparelhos reais:
receptor, bandeja, texto e grade.


## 2.0.2 layout (2026-12-21)

Capturas reais dele na 2.0.1: marca Perin, subtítulo, Carregando e botões Todas, Nenhuma, Ko-fi e Verificar quebrando letra por letra. Causa: min_w(0) no texto e botão deixava o flex espremer abaixo da maior palavra. Correção: largura mínima da maior palavra, botão e chip sem encolher e sem quebrar, marca em linha de largura total, valor grande com fonte menor quando longo. A 2.0.1 já tinha saído, correção como 2.0.2.


## 2.0.3 ícone do app na bandeja (2026-12-21)

Ele apontou: só apareciam os periféricos com bateria, não o
app. Ícone próprio do Perin, engrenagem verde-água, sempre
presente na bandeja com menu abrir e sair e clique abrindo a
janela, independente da seleção de baterias e sem duplicar
quando nenhuma está selecionada. A 2.0.2 já estava em release
no navegador, então a correção vai como 2.0.3 para não misturar
com o workflow em andamento.

## Fechamento de 2026-12-21, releases

- v2.0.0 publicada como Latest, commit 284a111, CI verde.
- v2.0.1 publicada como Latest, commit 3a0885a, CI verde, com
  bateria do K86 pelo receptor, temperatura da CPU na tela LCD,
  K86 parcial pelo receptor e correções visuais das capturas.
- Nas capturas reais dele da 2.0.1, marca, subtítulo, Carregando
  e botões quebravam letra por letra e a bandeja seguia pixelada.
  Correção de layout como 2.0.2, commit 5731e95, CI verde, mas a
  release v2.0.2 falhou no passo do zip porque a 2.0.3 entrou na
  main durante o workflow e o instalador mudou de nome. A 2.0.2
  foi pulada, sem release no GitHub.
- v2.0.3 publicada como Latest em 2026-12-21, commit 3bca887,
  CI verde, release https://github.com/harleybong/gearfree/releases/tag/v2.0.3
  com instalador e zip. Contém tudo da 2.0.2 e o ícone próprio
  do Perin sempre na bandeja.
- Ele aprovou a conferência visual da correção com "ta otimo",
  pediu o ícone do app na bandeja e mandou deixar o app por
  aquele dia. Falta o teste real dele da 2.0.3: bandeja no
  tamanho real com ícone do app e baterias, marca e botões,
  reiniciar o PC, sair e voltar pelo Nightjar, carga do mouse
  e leitura e gravação no K86 pelo receptor e pelo cabo.
- Sexta 2026-12-25 não repete o pacote antecipado. Só auditar
  o que faltar do teste real e corrigir o que ele relatar.

## 2.0.4 correção urgente, moldura, transporte ao vivo e TFT (2026-12-21)

Relato dele na 2.0.3: moldura transparente fantasma voltou,
janela 1026 por 712. Auditoria contra o Farol achou as metades
que faltavam no Perin e todas entraram: minimizar pelo botão
converte em esconder de verdade para a bandeja quando fechar
para a bandeja está ligado e há ícone, com IsIconic no poll;
correção da área cliente para 1024 por 680 lógicos na escala
da tela a cada poll e na restauração, com centragem na
primeira restauração de janela que nasceu escondida e em
janela degenerada ou fora da tela; esconder com
WS_EX_TOOLWINDOW sem WS_EX_APPWINDOW e SWP_FRAMECHANGED,
mostrar devolvendo o estilo de aplicativo; vigia refazendo o
esconder quando as métricas da tela mudam com a janela
escondida, mesmo sem WS_VISIBLE, para a moldura do DWM não
ficar sobre a área de trabalho; auxiliares sem exceção
permanente por título, menu da bandeja e dono de ícone só em
tamanho próprio e diálogo do sistema nunca escondido;
segunda abertura só sinaliza, quem mostra é o processo
existente pelo caminho completo. DirectComposition desligado,
guarda de WM_DISPLAYCHANGE no GPUI vendorizado, instância
única, fechar para a bandeja, menu da bandeja no botão
direito e ícones múltiplos conferidos sem quebrar.

Pedido novo dele na mesma correção: troca de método de
conexão ao vivo nos dois sentidos. Sonda leve de presença nas
threads do mouse e do teclado, só enumerando o USB a cada
segundo e meio, assinatura cabo e receptor estável em duas
observações dispara leitura nova. Receptor para cabo, cabo
para receptor e plugar e desplugar carregando atualizam
pílula, menu lateral, tooltip da bandeja e leitura sem
reabrir. Teclado no receptor voltou a relêer a cada 20
segundos, a exclusão antiga impedia a troca de aparecer, e as
marcas de bateria do receptor não somam mais com o valor
velho. Controle 8BitDo Pro 3 ainda não tem leitura, então
não há transporte para reconhecer nele nesta versão.

Tela TFT por cabo, captura dele: estatísticas não aceitas,
resposta sem eco do opcode 22, 00 8F 90 04. Fonte aberta do
K86, ashk86 e K86-Software-Linux: estatísticas 0x22, relógio
0x28 e páginas de imagem 0x25 são envio sem resposta, só o
anúncio 0xA5 e o apagar 0xAC respondem. A resposta vista era
o eco velho da identificação 0x8F no buffer. Estatísticas e
relógio viraram envio sem leitura depois, com teste do
recorte da captura.

Enviar imagem travava o programa. Causas provadas no código:
seletor de arquivos síncrono sem janela pai, decodificação na
thread da interface, página de imagem esperando eco com pausa
de 10 ms na ida e 10 ms na leitura em 1158 páginas por
quadro, anúncio repetido a cada quadro com a caixa da imagem
nos bytes errados e foto completa do teclado relida depois de
cada estatística de 5 segundos saturando a thread. Correção:
seletor assíncrono com a janela como pai, leitura e
decodificação fora da interface com teto de 32 MiB e erro com
motivo, anúncio uma vez com a caixa nos bytes da fonte,
páginas só enviando a 1 ms, progresso visível com barra e
percentual, cancelamento a cada página, prazo total por
quadro, atraso de GIF em milissegundos e comando de tela sem
relêer a foto completa depois.

Verde local da 2.0.4 na máquina do assistente: fmt, clippy
rigoroso no alvo Windows sem aviso do código do Perin, 45
testes de k86, device, protocol e paridade dos três idiomas
em harness mais 3 testes puros de janela, build release
Windows Perin.exe 15.968.768 bytes, importações só de
bibliotecas do próprio Windows, instalador NSIS e zip
Perin-2.0.4.zip SHA-256
8feee60f956dfc00d73120cf8485c0a1c93350fdf1f35702afaa82506ff7e180.
Push na main harleybong/gearfree, commit
eef090fe4a1bfdb2fd272cabe2bf21f25fb1d230. O arquivo do
workflow de release com a versão nova ficou só local: o
conector recusou com 403 de integração, como já acontecia;
disparar a release com a etiqueta v2.0.4 pelo navegador
continua funcionando. Falta o teste real dele: minimizar,
fechar para a bandeja, sair e voltar pelo Nightjar, segunda
abertura pelo atalho, troca de conexão nos dois sentidos no
mouse e no teclado, estatísticas e imagem na tela TFT.

## 2.0.5 crash do seletor e reconhecimento rápido (2026-12-21)

Relato dele na 2.0.4: crash ao abrir enviar imagem e GIF, e
demora para reconhecer o teclado. Causa do crash provada na
fonte: o set_parent do rfd chama display_handle() da janela
pai, e o display_handle do GPUI vendorizado no Windows era
unimplemented!(). Com panic abort, o clique matava o programa
na hora. Correção dupla: pai do seletor pelo HWND guardado com
handles construídos direto, sem passar pela janela do GPUI, e
display_handle do vendorizado implementado com o handle vazio
do Windows. Seletor que fecha sem arquivo em menos de meio
segundo avisa que não abriu ou foi cancelado e deixa rastro no
abertura.log.

Demora do teclado, causa medida no código: a tela só sabia do
teclado depois da foto completa, cerca de 30 consultas, 22
delas páginas de matriz e cores, cada consulta com pausas de
10 ms no cabo e cerca de 90 ms de pausas pelo receptor, mais
sonda de presença a cada 1,5 segundo com duas observações,
1,5 a 3 segundos antes de começar a leitura na troca de
conexão. Correção: reconhecimento em duas fases, relatório
parcial com conectado, transporte, família, firmware, perfil
e iluminação assim que a sessão abre, foto completa logo
atrás na mesma sessão; sonda a cada 400 ms com duas
observações estáveis, 0,4 a 0,8 segundo, reaproveitando a
HidApi com refresh_devices em vez de reenumerar do zero.

Verde local da 2.0.5 na máquina do assistente: fmt, clippy
rigoroso no alvo Windows sem aviso do código do Perin, 45
testes de k86, device, protocol e paridade dos três idiomas
em harness, build release Windows, importações só de
bibliotecas do próprio Windows, instalador NSIS e zip
Perin-2.0.5.zip SHA-256
cbe20a556ad43dca3f28dff04d017d27cab24fdb30ed0edaec364b096998351d.
Falta o teste real dele: abrir enviar imagem e GIF, tempo de
reconhecimento ao abrir e ao trocar de conexão.

## 2.0.6 estatísticas a 1 segundo e carregando do K86 (2026-12-21)

Evidência da fonte aberta ashk86 e K86-Software-Linux: o pacote
0x22 já estava byte a byte igual ao dourado da fonte, opcode,
zeros nos bytes 1 a 6, checksum Bit7 0xDD no byte 7, disco
livre e total, memória usada e total e rede enviada e recebida
em GiB u16 little-endian nos bytes 8 a 21, CPU no byte 16 e
temperatura no 17. A causa provável de não aparecer era o
ritmo: a interface da fonte envia uma vez por segundo, com
temporizador de 1000 ms, e o fabricante no máximo a cada
600 ms; o Perin mandava a cada 5 segundos, lento demais, e o
painel pode expirar. GiB na fonte é arredondado com llround,
não truncado. Sem comando de anúncio, modo ou página para
estatísticas; página de informações é pelo botão giratório no
teclado. canSyncSystemInfo é falso na YC3121, pid 3151:4015 e
id 1168, o teclado dele, e verdadeiro só na YC3123: codificação
igual, exibição na YC3121 não provada, programa original não
oferece nesse modelo.

Correção: envio a cada 1 segundo com fase mantida entre os
tiques da interface, um envio por vez sem enfileirar pacote
velho atrás de imagem ou leitura longa, coleta fora da
interface com cache de 5 segundos para disco, rede pelo netstat
e temperatura, memória fresca e CPU por diferença desde a
leitura anterior, sem bloquear. GiB arredondado em todos os
campos. Ao ligar na YC3121, aviso nos três idiomas de que o
programa original não oferece estatísticas nesse modelo e pode
não aparecer, com nota fixa na aba Tela TFT; só o envio é
confirmado, nunca a exibição, e a página de informações é pelo
botão giratório. Aviso de rotina das estatísticas não apaga o
aviso de ligação nem encerra envio de imagem. Nenhum comando de
modo ou página inventado.

Carregando do K86: sem campo confiável em fonte aberta, então
inferência honesta. kb_charging é cabo presente, transporte
cabo ou presença fresca do cabo enumerado vinda da leitura
completa, do reconhecimento parcial e da thread leve de
bateria, com bateria conhecida abaixo de 100. Com 100, no cabo
e carga completa; sem leitura, no cabo sem percentual
inventado. Visão geral com previsão de carga aprendida no cabo
em vez de descarga e rótulo de inferência com percentual e hora
da última leitura pelo receptor, pílula Carregando pelo cabo
USB, menu lateral e bandeja com charging, raio e tooltip.
Histórico grava a marca de cabo real da leitura e a repetição
só é descartada com percentual e marca iguais, para a previsão
aprendida separar carga de descarga.

Verde local da 2.0.6 na máquina do assistente, sem compilar no
PC dele: fmt, clippy rigoroso no alvo Windows com -D warnings
sem aviso do código do Perin, 48 testes executados em harness
de k86, device, protocol, paridade dos três idiomas e funções
puras novas, incluindo pacote dourado 0x22 byte a byte,
canSyncSystemInfo por família, kb_charging, GiB arredondado e
delta de CPU, build release Windows Perin.exe 15.988.736
bytes, importações só de bibliotecas do próprio Windows,
instalador NSIS e zip Perin-2.0.6.zip SHA-256
25f5a00bb468a21b6b81dce7f60abfda682a3aa953216d2cbafd201b8274d3ae.
Versão 2.0.6 em Cargo, lock, instalador, manifest.rc, README,
ESTADO e workflow local. Falta o teste real dele: estatísticas
na página de informações pelo botão giratório, sabendo que na
YC3121 pode não aparecer, e carregando no cabo abaixo de 100,
com 100 e sem leitura, na visão geral, pílula, menu e bandeja.

## 2.1.0 carregando no 2,4 GHz com cabo e estatísticas desativadas no YC3121 (2026-12-21)

Último update do dia, pedido dele. Relato: ainda não lia
carregando com o teclado conectado no cabo e no modo 2,4 GHz.
Sem campo de carregando em fonte aberta e, nesse modo, o cabo
pode não enumerar como aparelho com fio das famílias conhecidas,
então a presença antiga não via o cabo. Correção em três
evidências: presença do cabo em qualquer forma enumerada, pid de
família, pid extra 3151:5056 documentado ou nome de produto com
K86, nunca o receptor 4011; bateria subindo entre leituras pelo
receptor, com a thread leve de bateria a cada 10 segundos e
queda do nível encerrando a inferência; e estado carregando sem
leitura de bateria, sem percentual inventado, porque o nível
pode vir zero justamente durante a carga. Visão geral, pílula,
menu lateral e bandeja seguem o mesmo kb_charging, com previsão
de carga aprendida e histórico marcando a evidência. Diagnóstico
agora lista os aparelhos 3151 enumerados no USB, para o teste
real mostrar exatamente o que o Windows vê nesse modo.

Estatísticas: neste modelo YC3121 não há leitura de estatísticas
do PC na tela do teclado. A opção fica desativada de verdade,
cinza e sem clique, o aviso aparece só ao passar o mouse por
cima dela, nos três idiomas, sem nota fixa ocupando a tela. O
estado na tela diz Indisponível neste modelo e o envio nunca
liga nessa família. YC3123 mantém estatísticas a cada 1 segundo.

Verde local na máquina do assistente, sem compilar no PC dele:
fmt, clippy rigoroso no alvo Windows com -D warnings sem aviso
do código do Perin, paridade dos três idiomas executada,
build release Windows Perin.exe 16.008.704 bytes com a versão
2.1.0 dentro, importações só de bibliotecas do próprio
Windows, instalador NSIS e zip Perin-2.1.0.zip SHA-256
a05900f4b9a7b8a3dc289bde15e7b36ed26d3ac18c80f67928084918806e9d4e.
Versão 2.1.0 em Cargo, lock, instalador, manifest.rc, README,
ESTADO e workflow local. Falta o teste real dele: carregando no
modo 2,4 GHz com o cabo ligado e a dica ao passar o mouse na
opção desativada de estatísticas.

## 2.1.1 retirada do cabo encerra o carregando (2026-12-21)

Relato dele na 2.1.0: reconheceu colocar o cabo no teclado em
modo 2,4 GHz, faltava reconhecer tirar. Causa: o carregando
inferido pela bateria subindo só encerrava com queda do nível
ou teclado offline, então desplugar mantinha o estado. Correção:
transição de presença do cabo, presente para ausente, encerra a
inferência na hora, observada na thread leve de bateria, no
reconhecimento parcial e na foto completa do K86, e na leitura
do mouse. Cabo que nunca enumerou não gera transição, então a
inferência pela bateria subindo continua valendo nesse caso.
Teste puro novo da transição.

Verde local na máquina do assistente, sem compilar no PC dele:
fmt, clippy rigoroso no alvo Windows com -D warnings sem aviso
do código do Perin, build release Windows com a versão 2.1.1
dentro, importações só de bibliotecas do próprio Windows,
instalador NSIS e zip Perin-2.1.1.zip SHA-256
df0a2c703dbf38a3a988a9d7cff1f4fd6f412413d38cfded767e3eea364d79c6.
Falta o teste real dele: tirar o cabo em modo 2,4 GHz e ver o
carregando sair na hora.

## Fechamento de 2026-12-21 e sexta

v2.1.1 publicada como Latest no GitHub na noite de 2026-12-21,
commit b0a643f, CI verde, release com instalador e zip:
https://github.com/harleybong/gearfree/releases/tag/v2.1.1
Intermediárias 2.0.4, 2.0.5, 2.0.6 e 2.1.0 puladas ou
canceladas antes de publicar, não relançar.

Ao encerrar o dia ele mandou descansar e deixar para sexta
2026-12-25 começar a trabalhar em otimizações, relatório
primeiro e aprovação item a item, e no suporte ao 8BitDo
Pro 3, prévia aprovada antes da interface, protocolo pela
fonte e exceção de dock na previsão de bateria. O
agendamento de sexta foi atualizado com essa ordem e com o
teste real que falta, tirar o cabo do K86 em modo 2,4 GHz
e ver o carregando sair na hora.

## 2.1.2 carregando sem cabo, falso positivo (2026-12-22)

Captura dele na 2.1.1: K86 pelo receptor 2,4 GHz, 94%, tela
dizendo carregando pelo cabo USB sem cabo conectado. Causas
provadas no código: um único ponto de bateria subindo, tremida
normal da leitura pelo receptor, ligava o carregando inferido e
ele só saía com queda do nível ou retirada de cabo que nunca
esteve lá; e a presença fresca da thread leve de bateria não
limpava a presença velha da foto completa, porque o estado
somava as duas com OU. Correção: evidência pela bateria agora é
subida sustentada de dois pontos desde a menor leitura depois
da última queda, mesma regra no mouse; presença fresca manda
nas duas cópias do estado, no reconhecimento parcial e no fim
da foto completa; Bluetooth 3151:4012 do teclado nunca conta
como cabo, aparelho pareado pode seguir enumerado no HID sem
cabo nenhum. Plugar e tirar seguem pela presença no USB, que
ele confirmou funcionando. Teste puro novo da tremida.

Verde local na máquina do assistente, sem compilar no PC dele:
fmt, clippy rigoroso no alvo Windows com -D warnings sem aviso
do código do Perin, testes compilando no alvo Windows e lógica
pura da subida executada em harness, build release Windows
Perin.exe 16.009.728 bytes com a versão 2.1.2 dentro,
importações só de bibliotecas do próprio Windows, instalador
NSIS e zip Perin-2.1.2.zip SHA-256
4026ec7a4fcf2319436c8258a86465f2d244afcc35e6a697cfa9c0fe92d7b031.
Falta o teste real dele: sem cabo não mostrar carregando, e
plugar e tirar seguirem reconhecidos na hora.

## 2.2.0 8BitDo Pro 3, fase 1 só leitura (2026-12-22)

Antecipado por ele no mesmo dia. Prévia navegável da tela
completa em previa/previa-pro3.html, padrão 1024 por 680, menu
inteligente, animação de aba, estados conectado no dock, fora
do dock e não encontrado, teste ao vivo de exemplo, interruptor
de dock mudando a previsão e botão do programa oficial. Na app,
layout atual da tela do controle mantido, só ligando dados reais
nos cartões existentes, até a prévia ser aprovada.

src/controller.rs novo, só leitura segura. Enumeração HID do VID
2dc8 com product strings e classificador puro testado: 6009 modo
D cabo ou Bluetooth candidato, 310b acordado e 3109 ocioso só
com product string Pro 3 Receiver, porque 310b genérico é de
outro modelo, 600a telemetria reconhecida e nunca ativada.
Thread de presença sondando a cada 500 ms, troca de transporte
ao vivo confirmada por duas observações seguidas, pânico contido
e canal para a interface. Modo D passivo: abre só o 6009
confirmado e lê reports de entrada 0x04, 0x01 e 0x03, sem
feature 0x06 e sem output; parse puro testado byte a byte,
chapéu, analógicos centro 0x7f, R2 e L2, face, L1, R1, PL, PR,
select, start, home, L3, R3, L4, R4 e bateria real no byte 14
com carregando. Pacote de vibração do modo D, report 0x05,
montado e testado mas não enviado, até o tamanho do report de
saída ser provado no aparelho real. Receptor pelo XInput
carregado na mão, xinput1_4 e xinput1_3, sem dependência nova:
presença, botões, analógicos, gatilhos, bateria grosseira
rotulada sem virar percentual e vibração de teste explícita com
parada automática, ao sair da tela e ao desconectar. XInput sem
o receptor Pro 3 enumerado nunca vira Pro 3.

Interface com dados reais: subtítulo do menu, pílula, tela do
controle com conexão, modo, aparelho enumerado, índice XInput,
bateria, dock e teste ao vivo simples só quando conectado, com
X visível para fechar o painel e botão para abrir de novo,
animação de aba existente e botão do Ultimate Software V2
oficial, firmware só lá. Com dock, sem previsão; sem dock,
previsão aprendida com histórico próprio
battery-history-pro3.json só de percentual real e reserva
oficial de cerca de 20 h rotulada aprendendo. Bandeja do
controle ativada quando escolhido e conectado, percentual só
real, sem leitura traços. Diagnóstico com enumeração e estado
do controle, incluindo o report cru do modo D, e aviso de cópia
geral, sem dono errado, aparecendo com qualquer aparelho
escolhido. Chaves novas nos três idiomas, versão 2.2.0 em
Cargo, lock, manifest.rc com FILEVERSION corrigido, instalador
e workflow local. Workflow não sobe pela integração, como
sempre, a release pelo navegador fica com o pai.

Verde local na máquina do assistente, sem compilar no PC dele:
fmt, clippy rigoroso no alvo Windows com -D warnings sem aviso
do código do Perin, testes compilando no alvo Windows, lógica
pura do controle e paridade de idiomas executadas em harness,
build release Windows Perin.exe 16.123.392 bytes com a versão
2.2.0 dentro, importações só de bibliotecas do próprio Windows,
instalador NSIS e zip Perin-2.2.0.zip SHA-256
7276eb00774ed50f6707593304bbef96595b81635b79760166edfc342492ece9.

Limites honestos: sem teste no hardware dele ainda. PID de
Bluetooth e da chave S não provados, Bluetooth no Windows não é
caminho oficial do manual e entra só como candidato se o 6009
enumerar. Ordem dos bits dentro dos bytes do modo D segue o
mapa do SDL e pede conferência botão a botão no aparelho real,
com o report cru no diagnóstico para corrigir se algum nome
trocar. Bateria e carregando do modo D pedem validação contra o
dock e o cabo. Cabo com chave em X não é reconhecido nesta
fase, o caminho X é o receptor. Falta o teste real dele:
receptor acordado e ocioso, cabo em D, bateria e carregando,
teste ao vivo, vibração pelo receptor, bandeja e troca de
transporte ao vivo nos dois sentidos.

## Desenho fiel ao modelo conectado (2026-12-22)

Regra dele: todo controle que aparecer no Perin tem
similaridade com o modelo conectado, nunca um ícone genérico
para todos. Cada modelo ganha desenho próprio fiel à forma,
cores e arranjo reais, vetor próprio sem copiar arte oficial.
Vale para o Pro 3 e para controles futuros.

Prévia do Pro 3 refeita a partir da foto real do controle
dele: corpo roxo azulado, D-pad cinza em cruz no topo
esquerdo, Y e X cinza, B vermelho e A verde água em losango
no topo direito, select e start em pílula no centro com
rótulos, analógicos simétricos baixos originais sem as capas
de estrela da foto, por correção dele, botões pequenos
laterais, LEDs e Home no centro e dock roxo em berço frontal
ocupando a parte de baixo. Teste ao vivo acendendo no desenho.
Aguardando aprovação dele antes de construir a tela idêntica.

## 2.3.0 tela final do Pro 3 (2026-12-22)

Prévia aprovada por ele no estilo do Ultimate Software V2, com
o ajuste de colocar o nome 8BitDo no dock, aplicada na prévia
previa/previa-pro3.html e na tela final idêntica: abas Controle,
Teste ao vivo e Ajustes no topo com a ativa sublinhada, painel
à esquerda com bateria, conexão, modo, aparelho enumerado,
índice XInput e interruptor de dock, desenho frontal fiel ao
Pro 3 da foto à direita em corpo claro neutro sem a cor da
variante e sem capa nos analógicos, D-pad em cruz, ABXY em
losango com B vermelho e A verde água, select e start em
pílula, analógicos simétricos baixos movendo com a leitura,
gatilhos e ombros pelo filete atrás da borda, rótulos L1, L2,
L4, R1, R2, R4, PL e PR com linhas-guia acendendo no teste,
dock em berço com o nome 8BitDo quando carregando ou com o
receptor ocioso, bateria embaixo do desenho, legenda do estado
e barra de baixo com aparelho à esquerda e vibração, programa
oficial e teste ao vivo à direita. Estados conectado no dock,
fora do dock e não encontrado com aviso. Teste ao vivo em aba
própria com X para fechar e voltar. Ajustes em aba própria com
dock, bandeja e programa oficial. Dados reais da fase 1, sem
percentual inventado pelo receptor. Chaves novas nos três
idiomas, versão 2.3.0 em Cargo, lock, manifest.rc, instalador e
workflow local. Conferência visual geométrica em
previa/conferencia-2.3.0-pro3.png, reconstrução da tela final
em 1024 por 680, sem renderizador do app aqui. Falta o teste
real dele no controle e a release pelo navegador com etiqueta
v2.3.0.

## 2.3.1 correção do Pro 3, prévia literal, dock e menu (2026-12-22)

Capturas dele na 2.3.0: cores conflitantes com corpo claro sobre
fundo escuro, controle no dock mostrando receptor ocioso sem
leitura, item do menu lateral com texto quebrado e estado em
coluna estreita sobreposta, e prévia aprovada para ser literal,
exatamente desse jeito.

Fonte do dock: relato no SDL, issue 14252, receptor 310b com o
controle fora do dock e 3109 com o controle no dock. O 3109
virou estado próprio Dock: presente e carregando no menu, na
pílula, na tela e na bandeja, desenho com dock, sem percentual
inventado porque nesse estado não há leitura de bateria. Limite
honesto: o PID sozinho não prova carga completa nem distingue
com certeza controle desligado longe do dock, o teste real dele
confirma colocando e tirando do dock.

Tela refeita medida por medida da prévia: sem cabeçalho global
nem cartão, abas com respiro 14 e 22 e pílula à direita, corpo
18 por 22, painel esquerdo de 250 com bateria real, trilho com
botão redondo, conexão, modo, aparelho, índice XInput e uso com
dock com interruptor 44 por 25, desenho nas coordenadas do SVG
da prévia escalado para 494, bateria e legenda embaixo e barra
de baixo fixa 13 por 22 com botões de canto 8. Menu lateral em
216 com respiro 16, como na prévia, subtítulo na largura inteira
do cartão e estado da barra com largura própria, auditados
mouse e teclado no mesmo menu. Paleta harmonizada com o tema do
Perin na tela e na prévia: corpo grafite azulado com borda
verde-água, peças no tom dos cartões, B vermelho suave e A
verde-água, desenho fiel mantido.

Verde local da 2.3.1 na máquina do assistente, sem compilar no
PC dele: fmt, clippy rigoroso no alvo Windows com -D warnings
sem aviso do código do Perin, testes compilando no alvo
Windows, lógica pura do controle com 6 testes e paridade dos
três idiomas executadas em harness, build release Windows
Perin.exe 16.181.248 bytes com a versão 2.3.1 dentro,
importações só de bibliotecas do próprio Windows, instalador
NSIS e zip Perin-2.3.1.zip SHA-256
22323c4a700871ad326a7bdcb5df5c2a490dcf40ecd0b4c97197242acbfaa9c8.
Sem renderizador do app aqui, a conferência visual foi
geométrica contra a prévia, medida por medida. Falta o teste
real dele: controle no dock mostrando carregando, tirando do
dock voltando ao receptor, cores na tela e menu sem quebra.

## 2.4.0 Logitech HID++ catalogado, não testado (2026-12-22)

Depois do push da 2.3.1, commit 6adbe223, suporte Logitech em
src/logitech.rs autocontido no modelo do Pro 3: classify pura
testada, thread de sonda com troca de transporte confirmada por
duas observações, pânico contido e diagnóstico sem serial e sem
caminho HID. VID 046D, coleção HID++ FF00 usos 1 e 2 e candidato
FF43 uso 0202 no Bluetooth de modelos recentes, reports 0x10 de
7 bytes e 0x11 de 20 bytes, índice FF direto e 1 a 6 atrás de
receptor. Receptores Unifying C52B e C532, Bolt C548,
Lightspeed C539, C547, C54D e C541, Nano C52F e C534, e fallback
não catalogado pelo nome do produto no mesmo caminho. Coleção
comum de mouse, teclado e mídia nunca é aberta.

Descoberta por capacidades: ping do root 0x0000 com marca,
feature set 0x0001 até 64 features, nome e tipo pela 0x0005,
firmware pela 0x0003 até 4 entidades sem ler serial, bateria
0x1004 com percentual só quando declarado e nível grosseiro
rotulado, bateria clássica 0x1000, DPI 0x2201 com lista, passo e
atual e 0x2202 só leitura conservadora, taxa 0x8060 em
milissegundos e 0x8061 por máscara só leitura, botões 0x1B04
listados até 32 sem remapear, iluminação só como feature
declarada sem gravar efeito. Escrita só experimental reversível
em DPI e taxa clássicos, só valor da lista declarada, com
leitura de volta e aviso traduzido uma vez por sequência.
Leitura leve de bateria, DPI e taxa a cada 15 segundos e sonda
completa quando não conectado, porque aparelho pode acordar sem
mudar a enumeração.

Interface: Device::Logitech e Page::Logitech, cartão no menu com
nome real do modelo e subtítulo por tipo, transporte e bateria,
tela com desenho fiel por família, mouse com botões divididos,
roda e laterais, teclado largo com fileiras e espaço, receptor
dongle com plugue e LED, outro tipo rotulado pelo tipo
declarado, painel com modelo, tipo, conexão, protocolo,
firmware, USB e bateria, cartões de DPI, taxa, botões e
capacidades, chips graváveis só quando clássico com lista,
bandeja com glifo por família e interruptor próprio nos
Ajustes, histórico battery-history-logitech.json e previsão
aprendida só com percentual real, diagnóstico copiável sem
serial, três idiomas com paridade e prévia
previa/previa-logitech.html com os três estados. Config antiga
com modo todas ganha o Logitech na migração; lista explícita
antiga mantém a escolha e o interruptor novo aparece nos
Ajustes. Honestidade em tela, README e aqui: catalogado, não
testado, ele não tem Logitech. Teste real que falta: conectar
mouse ou teclado Logitech por receptor, cabo e Bluetooth,
conferir nome, tipo, bateria, DPI, taxa, botões e a escrita
experimental clássica com leitura de volta.

Verde local da 2.4.0 na máquina do assistente, sem compilar no
PC dele: fmt --check, clippy rigoroso no alvo Windows com
-D warnings sem aviso do código do Perin, testes compilando no
alvo Windows, lógica pura executada em harness com 5 testes do
Logitech, 6 do controle e paridade dos três idiomas, build
release Windows Perin.exe 16.293.888 bytes com a versão 2.4.0
dentro, importações só de bibliotecas do próprio Windows,
instalador NSIS e zip Perin-2.4.0.zip SHA-256
fbd0d64a878c836daa2791e673f5e3af336e0ca0c462467222036cb76119c8b1.
Sem aparelho Logitech aqui, nada disso é teste em hardware.

## 2.4.1 menu só com conectado (2026-12-22)

Correção da captura dele às 19h46: no menu lateral não tem que
aparecer todos os dispositivos, apenas os conectados. Só aparecem
os conectados, não os catalogados, principalmente se for só o
nome da marca, como Logitech sem ligação. Regra registrada e
vale para toda marca futura do calendário semanal: catalogado
ausente some do menu, marca sem aparelho nunca aparece, receptor
sozinho não conta como aparelho conectado.

Conectado de verdade por aparelho, auditados os quatro: mouse
com ligação pelo receptor ou cabo, ou cabo enumerado, receptor
sem ligação fora; teclado com sessão, bateria online pelo
receptor ou cabo presente; controle conectado incluindo o dock
carregando; Logitech só com ping e identidade lidos, enumerado
sem resposta e receptor sem aparelho fora. Sem nenhum conectado,
o menu mostra Nenhum aparelho conectado nos três idiomas e só a
aba Ajustes. Aparelho selecionado que desconectar troca a tela
depois de folga de 2,5 segundos contra a tremida da troca de
transporte, para o primeiro conectado ou para Ajustes; em
Ajustes por escolha dele nada é puxado. Teste puro novo da lista
do menu reproduzindo a captura, mouse e teclado ligados com
controle e Logitech ausentes fora.

Verde local da 2.4.1 na máquina do assistente, sem compilar no
PC dele: fmt limpo, clippy rigoroso no alvo Windows com
-D warnings sem aviso do código do Perin, só avisos antigos do
GPUI vendorizado, testes compilando no alvo Windows, lógica pura
do menu e chave nova nos três idiomas executadas em harness,
build release Windows Perin.exe 16.300.032 bytes com a versão
2.4.1 dentro, importações só de bibliotecas do próprio Windows,
instalador NSIS e zip Perin-2.4.1.zip 13.555.494 bytes SHA-256
042aeac09fd6cef921643c3df8e3e553952b3f99ab04ae76abd69d6cf0c9daa5.
Falta o teste real dele: menu só com mouse e teclado, controle
e Logitech ausentes fora, e plugar e desplugar aparecendo e
sumindo sem ficar preso na tela do aparelho que saiu.

## 2.4.2 não inicia com o Windows com a opção ativa (2026-12-23)

Relato dele na 2.4.1. Causas provadas no código, em camadas:
o apagamento do StartupApproved tratava qualquer erro de
abertura como chave inexistente e retornava sucesso, com
KEY_ALL_ACCESS pedido para tudo, então estado desativado do
Gerenciador de Tarefas podia ficar com a tela dizendo
conferido; exe_instalado tinha reserva para o GearFree antigo
e ignorava a pasta customizada do instalador, autocura
regravando caminho velho a cada abertura; legado MouseFree
não temporário nunca saía e erro ao apagar GearFree era
descartado; config corrompido voltava padrão com existia
verdadeiro e a autocura apagava o Run, com save truncando no
lugar; interruptor gravava config antes do registro e
divergia em silêncio; bandeja contava objeto criado como
ícone presente, a biblioteca engole a falha do NIM_ADD no
logon esperando TaskbarCreated que pode já ter passado, e a
falha de criação só tentava de novo se o estado mudasse, o
que no ícone do app nunca acontece, processo escondido a
sessão inteira parecendo não ter iniciado.

Correção: acesso ao registro só consultar e gravar, só
ERROR_FILE_NOT_FOUND como limpo, apagamento com leitura de
volta, estado aprovado explícito ligado em 12 bytes com
primeiro byte 02 e conferência final das duas chaves,
executável pela InstallLocation do instalador, depois pasta
padrão, nunca GearFree, legado apagado nos dois sentidos com
erro propagado, config ilegível sem tocar no Run e save
atômico com temporário e rename, registro antes do config no
interruptor com reversão em erro, falha de autocura como
aviso na abertura, autocura antes da instância única,
diagnóstico copiável com autostart, instalador preservando
início existente na pasta escolhida com estado aprovado
ligado, e vigia de presença da bandeja pelo retângulo do
shell com nova tentativa em espera crescente e registro de
novo do ícone ausente. Testes puros novos do comando com
aspas, blob aprovado e espera da bandeja, chave nova nos
três idiomas com paridade executada.

Verde local na máquina do assistente, sem compilar no PC
dele: fmt, clippy rigoroso no alvo Windows com -D warnings
sem aviso do código do Perin, só avisos antigos do GPUI
vendorizado, testes compilando no alvo Windows, paridade dos
três idiomas executada isolada, build release Windows
Perin.exe 16.317.952 bytes com a versão 2.4.2 dentro,
importações só de bibliotecas do próprio Windows, instalador
NSIS e zip Perin-2.4.2.zip SHA-256
93383c26b4d50efeb44990d6bcb90487295f3a27618b79f15720395eda3802c4.
Falta o teste real dele: reiniciar o PC com a opção ligada e
conferir ícone na bandeja sem abrir o app na mão, e desligar
e ligar a opção vendo o estado no Gerenciador de Tarefas.

## 2.4.3 saída visível sem bandeja (2026-12-23)

Complemento da auditoria da bandeja na mesma correção:
fechar só esconde com ícone presente provado pelo retângulo
do shell, sem bandeja a janela fica aberta; escondido sem
bandeja por 30 segundos mostra a janela uma vez com aviso;
segunda abertura valida o executável dono da janela achada
pelo título, pasta ou documento chamado Perin não encerra a
abertura. Restam conhecidos, sem prova de serem a causa do
relato: pânico de GPUI ou DirectX em corrida de logon com
panic abort, e sinal de mostrar podendo ficar pendente.
Verde local da 2.4.3: fmt, clippy rigoroso no alvo Windows
sem aviso do código do Perin, build release Windows
Perin.exe 16.321.024 bytes com a versão 2.4.3 dentro,
instalador NSIS e zip Perin-2.4.3.zip 13.574.637 bytes
SHA-256
27e6f7e8b9203fa83c14ac742f84b3b969d017b073528c2555b8b5ca437e99bb.

## 2.5.0 loja sem brigar e escopo de instalação (2026-12-24)

Tarefa C. Atualização dentro do app reconhecendo instalação da
loja pela fonte Microsoft: GetCurrentPackageFullName sem buffer,
122 ERROR_INSUFFICIENT_BUFFER é processo com identidade de
pacote, 15700 APPMODEL_ERROR_NO_PACKAGE é sem pacote e outro
código é erro dito na tela sem baixar nada, conforme Microsoft
Learn, Detect package identity and runtime context. Com pacote:
atualização abre a Microsoft Store e não baixa instalador do
GitHub por cima, sem gravar chave Run de autostart, sem registrar
AUMID próprio e toast sem forçar o AUMID do instalador, porque a
identidade é do pacote. Limite honesto: executável solto vendido
pela loja sem identidade de pacote não é detectável por essa API;
o reconhecimento é de pacote, MSIX ou identidade externa.

Instalador do GitHub NSIS perguntando o escopo nos três idiomas,
só para o usuário atual ou para todos os usuários, começando sem
administrador e elevando só no escopo de todos. Valendo de
verdade: usuário atual em %LOCALAPPDATA%\Perin, atalhos do
usuário, desinstalador, AUMID e InstallScope no HKCU; todos em
Program Files, atalhos públicos, desinstalador, AUMID e
InstallScope no HKLM, vista de registro de 64 bits nos dois.
Autostart continua preferência de cada usuário na chave Run de
quem ligou, apontando para o executável do escopo, com entrada
HKLM antiga preservada no escopo de todos e migrada ao trocar
para só usuário. Trocar de escopo na mão remove a instalação do
outro, atalhos, desinstalador, identidade e arquivos, com
ajudante elevado do próprio instalador para remover todos os
usuários ao descer para só usuário, sem duplicar. Desinstalador
sabe o próprio escopo pelo argumento, pelo registro ou pela
pasta, eleva só no de todos e remove só o dele. Limite: autostart
de outros usuários apontando para a instalação de todos não é
limpo pelo desinstalador de um usuário só.

Atualização respeitando o escopo instalado: o app resolve o
escopo pelas pastas registradas no HKCU, com reserva WOW6432Node
do instalador antigo, e no HKLM, depois pelo caminho do
executável, e abre o instalador baixado com /CurrentUser ou
/AllUsers, pulando a pergunta e reaproveitando a pasta instalada.
Executável solto sem instalação abre o instalador perguntando.
Achando os dois escopos ao mesmo tempo, avisa e não baixa nada
até um ser desinstalado. Diagnóstico copiável ganhou origem e
escopo. Chaves novas nos três idiomas com paridade executada.

Verde local na máquina do assistente, sem compilar no PC dele:
fmt limpo, clippy rigoroso no alvo Windows com -D warnings sem
aviso do código do Perin, só avisos antigos do GPUI vendorizado,
testes compilando no alvo Windows, lógica pura nova e paridade
dos três idiomas executadas em harness com 3 testes, build
release Windows Perin.exe 16.335.360 bytes com a versão 2.5.0 e
GetCurrentPackageFullName importado do kernel32, importações só
de bibliotecas do próprio Windows, instalador NSIS e zip
Perin-2.5.0.zip 13.627.043 bytes SHA-256
5ff79bddb65ce6feb38fd06d1368e086de8a69735242db58eed3f1047ed32da3.
Versão 2.5.0 em Cargo, lock, instalador, manifest.rc com
FILEVERSION corrigido para 2,5,0,0, README, ESTADO e workflow
local. Falta o teste real dele: instalar só para o usuário atual
e para todos os usuários conferindo pasta, atalhos, autostart e
desinstalador de cada escopo, atualizar dentro do app nos dois
escopos sem trocar nem duplicar, trocar de escopo na mão, e
pacote da loja quando existir, conferindo atualização pela loja
sem download do GitHub.

## Versão 2.5.3, otimização aprovada da verificação semanal

Aplicados P1, P2, P3 e P6 do relatório de código pesado e os
itens 1, 2, 4 e 3 da verificação, sem mudar funcionamento:
poll redesenhando só com mudança e segurança de 2 s visível,
bandeja por assinatura, controle rápido só na página visível
com laço da tela dormindo fora dela, sondas espaçadas na
bandeja, sonda do mouse reaproveitando HidApi, assinatura
Logitech por hash, cache da previsão e índice de tradução.
Medição local: tradução de 1,1 milhão de buscas de 395 ms
para 68 ms. Falta teste real dele: bandeja, moldura, voltar
pelo Nightjar, troca de transporte e atraso do controle.

## Versão 2.5.4, tela DPI quebrada e auditoria visual

Captura dele de 2026-12-25: tela DPI e taxa com botões de
ajuste fino cortados, texto de 100 a 26.000 vazando em
coluna estreita e cartão da taxa sobrepondo os botões.
Causa: texto solto direto em linha flex_wrap encolhe para
a largura da maior palavra no layout e vira coluna, com a
altura da linha calculada menor que o texto vazado.
Correção: linha do ajuste fino sem quebra e texto com
flex_1 e min_w de 180, cabeçalho do ajuste fino sem
quebra, e o mesmo padrão corrigido em Botões, passos do
K86, repetições de macro, sono automático e limite do
aviso, com aviso permanente no comentário de texto().
Auditoria visual antes da entrega: 13 telas nos três
idiomas, 39 reconstruções rotuladas em
previa/auditoria-2.5.4 com 3.042 textos medidos na fonte
real e nenhum estouro, corte ou coluna estreita. Não são
capturas reais do app, a conferência final é o teste dele.
Verde local sem compilar no PC dele: fmt, clippy alvo
Windows com -D warnings sem aviso do código do Perin,
check e build release Windows Perin.exe 16.403.968 bytes
com 2.5.4.0 dentro, importações só de bibliotecas do
Windows, instalador NSIS e zip Perin-2.5.4.zip
13.617.364 bytes SHA-256
6e65d3ebe74bfbd7fa5780b855a1c1830065ca750749d6bd0d4f21a98b8a11a2.

## Rodada de sexta 2026-12-25, fechamento sem duplicar

Conferência das 11h07: a otimização desta sexta já tinha sido
antecipada e aplicada com autorização dele na 2.5.3, e a captura
dele da tela DPI gerou a 2.5.4 com auditoria visual nos três
idiomas. Topo do GitHub conferido no commit 9a19e095 da 2.5.4,
depois do f704995 da 2.5.3. Nada foi reaplicado e nenhuma release
duplicada saiu desta rodada. A semana 1 de marcas, headsets USB
genéricos e Logitech completa, continua no agendamento próprio
da tarde, sem duplicação aqui.

Itens de otimização que ficaram fora da 2.5.3, para aprovação
item a item antes de qualquer código: leitura completa do K86
fora das telas dele, vínculo e diagnóstico do mouse só com
mudança, fontes e resíduo antigo, divisão do main.rs com 12400
linhas, registro de bateria duplicado, histórico de bateria sem
reescrever o arquivo inteiro e perfil de release mais enxuto
medido antes e depois. Nenhum deles muda funcionamento para o
usuário se feito como descrito, e nenhum foi aplicado nesta
rodada.

Continua dependendo do teste real dele na 2.5.4: Pro 3 no dock e
fora dele sem atraso, tirar o cabo do K86 em 2,4 GHz e o
carregando sair na hora, M3 com cabo e receptor juntos, bandeja
no tamanho real e menu da bandeja, iniciar com o Windows,
fechar para a bandeja e reabrir, janela escondida sem
ressuscitar ao sair e voltar pelo Nightjar, notificação com
identidade Perin, tela DPI sem corte e textos sem corte nos três
idiomas. Logitech segue catalogado, sem aparelho real.

## Semana 1 de marcas, relatório e prévia (2026-12-25)

Rodada da tarde da sexta, sem duplicar a 2.5.3 nem a 2.5.4 e sem
release nova. Semana 1 do calendário, headsets USB genéricos e
Logitech completa, sem repetir o HID++ de mouse, teclado e receptor
da 2.4.0. Fonte conferida: HeadsetControl, cobertura por modelo e
não por marca, bateria, sidetone, ChatMix, EQ, LED e tempo ocioso
onde cada modelo provar, com ressalvas de variante e de programa
oficial aberto desfazendo ajuste. Limite de licença registrado:
HeadsetControl é GPL-3.0 e o Perin é MIT, nada de copiar código nem
tabela, só comportamento e fatos de catálogo com código próprio.

Relatório em previa/relatorio-semana1-headsets-logitech.md e prévia
em previa/previa-semana1-headsets-logitech.html, desenho fiel por
família, headset, webcam Brio e C920 por UVC, Blue Yeti por USB
Audio e Powerplay como mousepad com módulo de carga, menu só com
conectado e selo catalogado, não testado. Powerplay sem fonte aberta
forte para comando próprio nesta rodada, reconhecimento e carga só
onde provar, firmware pelo programa oficial.

A semana não fecha aqui: fecha com prévia aprovada por ele,
implementação verde local e release. Se cruzar 2027-01-01, Sony e
as seguintes deslizam juntas sem mudar a ordem, datas atualizadas
em MARCAS.md no fechamento. Nenhuma data mexida ainda.

## 2.6.0 semana 1, headsets USB e Logitech completa (2026-12-25)

Fecha a semana 1 neste corte honesto, junto da correção do
3200 DPI da 2.5.5, que nunca lançou sozinha. Novo módulo
src/headset.rs, código próprio, sem copiar código nem tabela
do HeadsetControl GPL: só fatos e comportamento conferidos na
fonte. Catálogo por VID e PID conferidos em fontes públicas:
Logitech G e ASTRO, SteelSeries Arctis e Nova, Corsair VOID,
Virtuoso e HS80, HyperX Cloud, Razer BlackShark V2 Pro,
Audeze Maxwell, Sony INZONE H7 e H9 pelo dongle e MCHOSE V9
Pro, mais headset genérico pelo uso padrão HID Telephony.
Webcam Brio e C920, microfone Blue Yeti X e Powerplay entram
com reconhecimento e desenho da família. Menu só com
conectado, desenho fiel por família, três idiomas, selo
catalogado, não testado em todas as telas novas.

Bateria só com leitura real: uso padrão HID Battery Strength
ou Absolute State of Charge localizado pelo descritor de
relatório do aparelho, leitura passiva, ou HID++ nos Logitech
que declararem, sem duplicar entrada Logitech no menu nem na
bandeja. Previsão aprendida do uso real com histórico próprio
e aviso de bateria fraca com identidade do Perin. Ícone de
bandeja próprio do headset, interruptores Logitech e headset
nos Ajustes.

Deslizou, dito na tela sem fingir controle: sidetone, ChatMix,
equalizador, LED, tempo ocioso, avisos de voz e volume do
microfone aparecem como capacidade catalogada ou declarada via
HID++ 0x8300 e 0x8310, sem controle nesta versão, porque
gravar pede prova por modelo com leitura de volta e sem
hardware aqui seria chute. Ajuste fino UVC da webcam, ganho
USB Audio do microfone e comando do Powerplay ficam para as
semanas próprias. Modelos sem PID conferido em fonte pública
ficaram fora do catálogo, entre eles G535, G633, G935, G431 a
G433, Zone 750, Blue Yeti original e INZONE H5 e H9 II; se
expuserem o uso padrão, entram como genéricos. Webcam e
microfone sem coleção HID podem não enumerar. Vários aparelhos
da mesma família: o primeiro aparece e os outros são contados.

Verde local na máquina do assistente, sem compilar no PC dele:
cargo fmt, clippy no alvo Windows com -D warnings limpo no
código do Perin, testes puros de headset, i18n, logitech e
protocol verdes, build release Windows Perin.exe 16.533.504
bytes com 2.6.0 dentro, importações só de bibliotecas do
próprio Windows, instalador NSIS 7.010.874 bytes e zip
Perin-2.6.0.zip 13.739.965 bytes SHA-256
a79203f0aed8d879cf101c47da22f19cb2c7f70c7dda801a061dca803f644af5.
Auditoria visual das 17 telas nos três idiomas em
previa/auditoria-2.6.0, reconstruções rotuladas, 3633 textos
medidos e 0 problemas. Teste real pendente: conectar headset
catalogado e genérico, Brio ou C920, Yeti X e Powerplay e
conferir menu só conectado, bateria, bandeja e três idiomas.
Release é passo seguinte pelo navegador, etiqueta v2.6.0.

## Sexta, pacote semanal: Ajustes só com conectado

Captura dele em 2026-12-29: Ajustes mostrando Controle
8BitDo Pro 3, Logitech HID++ catalogado e Headset USB
catalogado com interruptores da bandeja, sem conectar e com
nome genérico. Ele mandou lançar na atualização de sexta.

Correção preparada no código, verde local, sem release agora:
interruptores da bandeja nos Ajustes só para aparelho
conectado de verdade, mesma regra do menu lateral, com nome
real do aparelho. Logitech mostra o nome lido do aparelho e
headset o nome do modelo conectado, nunca marca nem
genérico. Atalho Todas marca só os conectados. Entra no
pacote semanal de sexta, junto da semana de marcas, com
auditoria visual nos três idiomas antes da release.

## Sexta 2027-01-01: K86 instável entre carregando, cabo e 2,4 GHz

Relato dele em 2026-12-29 às 23h14: o teclado tem muita
instabilidade entre o modo carregando, cabo e 2,4 GHz e às vezes
não diferencia qual é qual. Ele mandou conferir no código agora,
avisar o diagnóstico e aplicar na sexta, sem release imediata.

Diagnóstico provado no código atual, sem mexer ainda:

1. Não existe um estado único do K86. Três caminhos escrevem nos
mesmos campos sem hora nem sequência: a thread leve de bateria a
cada 10 segundos grava presença do cabo, online e receptor; o
reconhecimento parcial grava transporte e presença do cabo; a foto
completa, que pode levar segundos, grava transporte, presença,
online e receptor por cima. A interface drena primeiro a bateria e
depois os relatórios do teclado, então um relatório velho já na
fila pode apagar uma leitura mais nova. É uma fonte direta de
oscilação entre cabo, receptor e carregando.
2. `Transport` guarda só a sessão que o Perin conseguiu abrir, não
o modo físico ativo do teclado. `open_session` tenta sempre o cabo
primeiro e só depois o receptor. Com a chave em 2,4 GHz, receptor
online e cabo ligado para carregar, se a interface do cabo
enumerar e responder, a sessão vira cabo e a tela perde o 2,4 GHz.
Se essa tentativa falhar numa rodada e passar na seguinte, o
rótulo alterna sem o teclado ter trocado de modo.
3. `kb_no_cabo` mistura três sinais com OU: transporte da sessão,
presença na foto e presença da thread de bateria. Uma cópia velha
verdadeira segura o cabo presente, e `kb_observar_cabo` usa esse
mesmo OU para detectar retirada, então a retirada pode nunca ser
vista enquanto o transporte velho continuar cabo. Carregando é
outro OU por cima, com inferência pela bateria, e a interface dá
prioridade ao carregando sobre o transporte no menu e na pílula.
Os três conceitos, modo ativo, cabo presente e carregando, estão
colapsados num rótulo só.
4. A sonda de presença exige duas observações estáveis para
disparar leitura nova, mas a tela aceita presença crua de cada
leitura sem confirmação equivalente. Uma enumeração ausente por
instante encerra o carregando inferido na hora e uma presente liga
carregando na hora. Não há histerese no estado mostrado.
5. A presença do cabo aceita qualquer aparelho do VID 3151 que não
seja receptor nem Bluetooth, com PID de família, PID extra ou nome
contendo K86, sem exigir interface ou uso. Isso foi feito para não
perder o cabo no modo 2,4 GHz, mas é evidência fraca para decidir
sozinha o modo ativo.
6. Limite do aparelho continua: não há campo confiável de
carregando nem do modo físico em fonte aberta. Bateria vem do
receptor e carregando sem cabo enumerado continua inferência por
subida sustentada de dois pontos. A correção não deve inventar
certeza que o hardware não entrega.

Correção para aplicar na sexta 2027-01-01, junto do pacote semanal
e da correção dos Ajustes só com conectado:

- Separar no estado e na tela modo ativo provável, cabo presente,
receptor online e carregando, com rótulos combinados honestos,
por exemplo receptor 2,4 GHz carregando pelo cabo, cabo USB
carregando e cabo USB carga completa, sem um apagar o outro.
- Uma máquina de estados única para o K86, com fonte, hora e
sequência de cada observação. Leitura velha nunca sobrescreve
leitura nova, e foto completa não apaga presença mais fresca da
thread leve nem da sonda.
- Arbitragem explícita: receptor online com link prova atividade
2,4 GHz mesmo com cabo presente; sessão pelo cabo só vira modo
cabo quando não houver prova fresca de receptor ativo ou quando a
troca estiver confirmada. Cabo presente sozinho prova carga
possível, não prova modo cabo.
- Confirmação com histerese para presença e retirada do cabo no
estado mostrado, sem atrasar a troca real além de observações
curtas já usadas pela sonda, e sem uma leitura isolada ligar ou
desligar carregando.
- Diagnóstico copiável com as evidências separadas e a hora de
cada uma: PIDs enumerados, receptor online, sessão usada, cabo
presente, inferência de carga e estado final escolhido.
- Testes puros da máquina de estados cobrindo 2,4 GHz sem cabo,
2,4 GHz com cabo carregando, cabo ativo, cabo a 100, retirada do
cabo, receptor dormindo com cabo, leituras fora de ordem, tremida
de enumeração e bateria subindo sem cabo enumerado. Auditoria
visual nos três idiomas, verde local, GitHub com release e
Microsoft Store atualizada na mesma versão, sem perguntar. Teste
real dele plugando, desplugando e trocando a chave nos dois
sentidos continua sendo a prova final.

## Sexta 2027-01-01: auditoria aprovada A, B e itens 1 a 4

Auditoria somente leitura entregue em 2026-12-30 e aprovação dele no
mesmo dia: aplicar na sexta, 2027-01-01, junto dos Ajustes só com
conectado, da máquina de estados do K86 e da semana Sony, sem
duplicar release. Itens 5 e 6 não aprovados nesta rodada: fontes
menores e perfil de release medido ficam fora até aprovação nova.

A, abertura, autostart e instalador:

- Segunda abertura com `--minimized` sai em silêncio e nunca sinaliza
  mostrar nem força primeiro plano. Segunda abertura normal continua
  trazendo a janela existente para frente. Ler a intenção minimizada
  antes da instância única e da autocura.
- Autostart com uma fonte só por usuário. Instalador não grava HKCU e
  HKLM ao mesmo tempo, não grava no perfil errado em elevação com
  outro administrador e preserva estado desativado no Windows.
  Desligar nos Ajustes remove também entrada HKLM legada do Perin,
  com leitura de volta, e a autocura limpa duplicidade sem reativar
  o que o usuário desativou no Windows.
- Versão da Microsoft Store usa a StartupTask API para ler, ligar e
  desligar a tarefa `PerinStartup`, mantendo `--minimized`. O
  interruptor reflete o estado real da loja, sem só devolver erro.
- Atualização preserva o estado: se o Perin estava na bandeja, o
  instalador relança com `--minimized`. Instalação manual continua
  abrindo a janela. Não abrir segunda instância só porque a janela
  existente demorou mais de 3 segundos para aparecer.

B, atualização:

- Download do GitHub com progresso visível, prazo máximo, tentativa
  de novo pelo mesmo botão, arquivo temporário único e conferência
  de tamanho e hash quando a release publicar o hash.
- Versão da Microsoft Store abre a página do Perin na loja, produto
  `9PH4BJN5HLND`, não a página inicial genérica.

Otimizações aprovadas, sem mudar funcionamento direto:

1. Presença HID compartilhada ou sondas escalonadas com recuo quando
   o aparelho estiver ausente e a janela escondida. Medição da
   auditoria: cerca de 6,85 enumerações por segundo com janela
   visível e 2 por segundo na bandeja. Conferir enumerações por
   minuto e tempo de reconhecimento de troca antes e depois.
2. Leitura completa e diagnóstico só quando precisar. Mouse fora da
   página dele mantém presença e bateria, sem vínculo e diagnóstico
   completo a cada 10 segundos. K86 fora das telas dele mantém
   presença, bateria e estado leve, sem foto completa a cada 20
   segundos em qualquer página. Headset não remonta diagnóstico a
   cada 4 segundos sem mudança. Foto completa ao entrar na tela e
   diagnóstico ao copiar ou quando o estado mudar.
3. Assinatura da bandeja sem montar três textos e uma lista a cada
   400 ms. Estado do controle comparado sem clonar estado e
   diagnóstico a cada passo, inclusive no ritmo rápido de 125 vezes
   por segundo na página dele.
4. Histórico de bateria unificado para mouse, K86, controle,
   Logitech e headset, com gravações próximas juntadas e escrita
   atômica fora da thread da interface. Sem perder amostra nem
   mudar previsão aprendida. Medição da auditoria: cinco cópias da
   lógica e reescrita de até 4.000 amostras, cerca de 88 KB, por
   amostra aceita.

Prova antes da release de sexta: testes puros de segunda abertura
normal e minimizada, autostart ligado, desligado, duplicado e
desativado no Windows, StartupTask da loja, atualização preservando
bandeja, progresso e hash do download, enumerações HID antes e
depois, auditoria visual nos três idiomas, verde local, GitHub com
release e Microsoft Store atualizada manualmente na mesma versão.
Teste real dele continua sendo a prova final de abertura, autostart
reiniciando o Windows e atualização com o app na bandeja.

## Recursos novos aprovados em 2026-12-31, itens 1 a 3

Lista de 10 recursos apresentada em 2026-12-31, sem repetir Sony de
sexta, botões e macros do M3 da semana Darmoshark, controles de
headset, webcam e microfone do calendário nem otimizações já
aprovadas. Ele aprovou os itens 1, 2 e 3. Itens 4 a 10 não aprovados
nesta rodada. Não misturar com o pacote já fechado de sexta,
2027-01-01. Entram na rodada seguinte do Perin, com prévia aprovada
antes de mudança visual e implementação idêntica à prévia.

1. Perfis automáticos por jogo e aplicativo. Lista local escolhida
   por ele, pausa rápida na bandeja e retorno ao perfil padrão ao
   fechar. Começar por perfil e DPI do mouse e perfil e iluminação
   do K86 onde houver leitura e escrita provadas. Nunca trocar no
   meio de gravação sem regra dele. Detecção só do aplicativo em
   primeiro plano necessário para a regra, sem enviar nada para fora.
2. Desfazer última alteração e restaurar por aparelho. Foto da
   configuração conhecida antes de gravar DPI, iluminação,
   remapeamento ou macro, prévia do que volta e confirmação antes
   de restaurar. Estado que o aparelho não deixa ler fica fora do
   desfazer, dito na tela.
3. Saúde da bateria com gráfico. Histórico visual de carga e
   descarga, tempo médio de uso, velocidade de carga, estimativa de
   desgaste e aviso de queda rápida demais, mantendo a previsão
   aprendida atual. Ciclos e desgaste só como estimativa rotulada
   quando o aparelho não entregar leitura própria.

Prova da rodada: testes puros das regras por aplicativo, do desfazer
e das contas de saúde, auditoria visual nos três idiomas, verde
local, GitHub com release e Microsoft Store atualizada manualmente
na mesma versão. Teste real dele com jogo, aplicativo de trabalho e
gravação continua sendo a prova final dos perfis automáticos.

## Fechamento 2.7.0, pacote de sexta 2027-01-01

Implementado localmente em 2027-01-01, sem commit, push, tag nem
release nesta rodada, por ordem do pai. Release GitHub e submissão
Microsoft Store na mesma versão ficam com o pai depois da
conferência. Itens 5 e 6 da auditoria e recursos novos 1 a 3 de
2026-12-31 fora, como fechado.

1. Ajustes só com conectado: já estava no código e foi mantido,
   agora também com Sony. Interruptor da bandeja e cartão só para
   conectado de verdade, nome real do modelo, atalho Todas
   filtrado. Teste puro da regra com Sony no menu e na escolha
   padrão da bandeja.
2. K86 máquina de estados única em src/k86.rs: modo ativo
   provável, cabo presente com histerese de duas observações,
   receptor presente, online e vínculo do byte do status 0xF7
   carregado no BatteryReading, carregando e inferido separados.
   Fonte, hora e sequência por grupo de evidência, leitura velha
   não sobrescreve nova, vínculo fresco de 30 s prova receptor
   2,4 GHz mesmo com cabo e sessão cabo, cabo sozinho não prova
   modo cabo, retirada confirmada e bateria 100 encerram o
   inferido, subida sustentada de dois pontos sem cabo enumerado
   é inferência rotulada. Rótulo combinado único em pílula, menu,
   tela geral e bandeja, nos três idiomas. Diagnóstico copiável
   com evidências separadas, fonte, sequência, hora e PIDs 3151.
   Testes puros de todos os cenários, executados no harness.
3. Auditoria A: --minimized lido antes de configuração e
   autocura, segunda abertura minimizada sai em silêncio sem
   sinalizar mostrar, segunda normal sinaliza repetindo por até
   60 s e sai sem abrir outra instância por demora. Autostart com
   fonte única por escopo, usuário atual HKCU e todos HKLM,
   desligar remove HKCU e HKLM legado com leitura de volta e erro
   dito sem permissão, autocura não reativa StartupApproved
   desativado pelo usuário e limpa duplicidade, interruptor
   reflete o estado real lido do registro. Instalador NSIS grava
   só na fonte do escopo, preserva aprovado existente inclusive
   desativado, não grava HKCU em elevação, leva Run do usuário,
   aprovado e /PERINMINIMIZED=1 no relançamento elevado, e relança
   minimizado nos dois escopos inclusive silencioso, manual sem
   flag abre janela. StartupTask PerinStartup da loja lida,
   ligada e desligada nos Ajustes por carregamento dinâmico da
   combase.dll, sem dependência nova, interruptor refletindo o
   estado real e DisabledByUser e DisabledByPolicy ditos na tela
   com orientação. Atualização na bandeja passa /PERINMINIMIZED=1
   ao instalador.
4. Auditoria B: download GitHub com progresso visível e barra nos
   Ajustes, prazo total de 180 s e prazos de conexão e leitura no
   agente ureq, tentar de novo pelo mesmo botão, temporário único
   por hora e processo, conferência de tamanho e de hash sha256
   quando o asset publica digest, divergência apaga o temporário
   e recusa abrir. Loja abre a página do produto
   ms-windows-store://pdp/?ProductId=9PH4BJN5HLND. Origem
   desconhecida e escopo duplicado não baixam nada.
5. Otimizações 1 a 4 sem mudar funcionamento. Sondas HID
   escalonadas por deslocamento inicial e recuo quando ausente ou
   escondido, presente e visível nos mesmos intervalos, contador
   de enumerações por minuto no diagnóstico copiável. Medição
   teórica pelos intervalos: presente e visível cerca de 425 por
   minuto antes e depois, só escalonado; ausente e escondido
   cerca de 132 por minuto antes e cerca de 32 nos tetos de
   recuo depois. Contador ao vivo é a prova no teste real, número
   de hardware não fingido. Mouse e K86 leves fora das próprias
   telas, foto completa ao entrar, headset sem remontar
   diagnóstico sem mudança. Assinatura da bandeja por hash campo
   a campo sem montar textos nem lista a cada 400 ms, estado do
   controle comparado sem clonar a cada passo. Histórico de
   bateria unificado nos seis aparelhos, gravações juntadas em
   janela de 250 ms, escrita atômica temporário mais rename fora
   da interface, mesma regra de amostra e mesma previsão.
6. Semana Sony fechada neste corte: DualSense, DualSense Edge e
   DualShock 4 v1 e v2 catalogados, não testados, tela dizendo
   isso. Parser puro com CRC válido e inválido, bateria em erro
   sem percentual, toque inativo, botões, analógicos, gatilhos,
   touchpad 1920x1080 e 1920x942, giroscópio e acelerômetro.
   Saída DualSense USB no comprimento das capacidades HID do
   descritor, com reserva de 48 bytes dita no diagnóstico quando
   o descritor não declara saída legível, Bluetooth com CRC,
   DS4 USB e Bluetooth com CRC, lightbar, gatilho adaptativo nos
   modos oficiais com limites, sem leitura de volta dito na tela
   e sem restauração do anterior, apagar e liberar. Vibração
   curta com parada automática na thread. Firmware só botão
   oficial PlayStation Accessories. Desenho fiel por modelo,
   menu e bandeja só com conectado, bateria com previsão
   aprendida e histórico próprio, três idiomas com paridade.
   Headset INZONE já catalogado da semana 1, sem duplicar.
   LED de jogador fora deste corte.
7. Prévia Sony gerada antes da tela em
   previa/previa-semana2-sony.html e
   previa/relatorio-semana2-sony.md, tela implementada idêntica à
   prévia gerada. Em 2027-01-01 às 17h34 ele autorizou seguir sem
   esperar aprovação separada da prévia, registrado em
   previa/APROVACAO-SONY-2027-01-01.md, sem aprovação visual
   fingida da prévia em si.
8. Versão 2.7.0 em Cargo.toml, Cargo.lock no pacote perin,
   manifest.rc com FILEVERSION e PRODUCTVERSION 2,7,0,0,
   instalador, workflows locais, README, MARCAS.md fechando a
   semana 2 e msix/AppxManifest.xml 2.7.0.0 com aparelhos Sony
   declarados no uso gamepad e comentário da StartupTask
   atualizado. Textos visíveis sem travessão longo, 91 chaves
   novas nos três idiomas.

Verde local na máquina do assistente, sem compilar no PC dele:
cargo fmt e fmt --check limpos, clippy alvo Windows com
-D warnings sem aviso do código do Perin, 2 avisos do GPUI
vendorizado em vendor/gpui/src/taffy.rs ditos, testes compilando
no alvo Windows com --all-targets, lógica pura executada em
harness local incluindo os módulos reais por caminho, 48 testes
passando e 0 falhando, cobrindo K86, Sony, sonda, bateria,
atualização e hash, StartupTask pelos códigos e paridade de
idiomas. Testes do main compilam no alvo Windows e não executam
aqui, porque o binário é Windows. Build release Windows
dist/Perin.exe com 16.774.656 bytes e 2.7.0 dentro, importações
só de bibliotecas do Windows e iguais às da 2.6.0 conferidas por
objdump, StartupTask por carregamento dinâmico sem importação
nova. Instalador NSIS dist/Perin-2.7.0-instalador.exe com
7.086.254 bytes. Zip dist/Perin-2.7.0.zip com exe e instalador
conferido por listagem, SHA-256
2b8e32c38276d54a86341eebc6281ea6826d6d0eba9acfe47833665f81d6bb8d.
Auditoria visual em previa/auditoria-2.7.0, reconstruções
rotuladas nos três idiomas das telas Sony nos três modelos,
Ajustes com Sony e atualização com progresso e K86 geral com
rótulo combinado, 534 textos medidos, sem estouro e sem chave
faltando. Subtítulo do menu quebra de linha no app e foi medido
como quebra, não como linha única.

Limites honestos e deslizados: nenhum aparelho Sony, Logitech ou
headset catalogado foi testado em hardware nesta rodada, e K86,
mouse e Pro 3 têm teste real pendente das mudanças novas.
StartupTask só prova em pacote instalado da loja ou MSIX com
identidade, build gnu prova compilação e não a chamada WinRT em
pacote. Instalador NSIS compilado aqui não prova instalação,
elevação, troca de escopo nem relançamento minimizado no Windows
real, e no escopo de todos o relançamento minimizado pelo
Explorer com argumento pede conferência no Windows real, assim
como a entrada HKCU do usuário original não alcançável elevado
com outro administrador, limpa pela autocura na abertura
seguinte. Enumerações por minuto depois da otimização são
teóricas pelos intervalos até o contador no diagnóstico mostrar
no teste real. LED de jogador do DualSense deslizou fora deste
corte. Prévia Sony sem aprovação visual separada, com autorização dele de seguir sem esperar. Falta para release:
conferência do pai, commit, push, tag v2.7.0, release GitHub com
o zip e o instalador, e submissão Microsoft Store atualizada na
mesma versão, manual como sempre.

## 2.7.0 publicada, 2027-01-01

GitHub Latest v2.7.0 no commit 6501ebf, job windows verde com
cargo test e build release, instalador e zip publicados. Job
microsoft-store do workflow falhou por segredos ausentes, como
esperado, sem invalidar a release. Microsoft Store: Submission 3
com pacote 2.7.0.0 x64 enviada para certificação em 2027-01-01,
textos reaproveitados sem alteração, publicação automática ao
passar. A presença anterior na loja era a Submission 2 com
pacote 2.5.0.0. Teste real dele continua pendente: K86 plugando,
desplugando e trocando a chave, segunda abertura minimizada,
autostart reiniciando o Windows, atualização com o app na
bandeja e qualquer aparelho Sony, Logitech ou headset catalogado.
