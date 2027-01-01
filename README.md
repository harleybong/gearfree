# Perin

Configurador leve e aberto para periféricos no PC, em português,
inglês e espanhol, sem conta e sem nuvem. Tudo fica salvo no
aparelho e no seu computador.

O Perin, que antes se chamava GearFree, cuida destes aparelhos:

- o mouse **Darmoshark M3**, pelo receptor 2,4 GHz e pelo cabo
  USB-C;
- o teclado **Attack Shark K86**, pelo cabo USB e pelo receptor
  2,4 GHz;
- o controle **8BitDo Pro 3**, em fase 1 só leitura, pelo
  receptor 2,4 GHz e pelo cabo;
- aparelhos **Logitech** por HID++, com descoberta de
  capacidades, suporte catalogado e não testado em aparelho
  real;
- **headsets USB** catalogados por modelo, Logitech, ASTRO,
  SteelSeries, Corsair, HyperX, Razer, Audeze, Sony INZONE e
  MCHOSE, mais headset genérico pelo uso padrão HID, com
  reconhecimento, desenho da família e bateria onde houver
  leitura real, suporte catalogado e não testado;
- **webcam** Logitech Brio e C920, **microfone** Blue Yeti X e
  **mousepad Powerplay**, reconhecimento e desenho nesta
  versão, suporte catalogado e não testado.

O menu só mostra aparelho conectado. Marca sem aparelho ligado
não aparece.

## Download

[<img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Baixar o Perin na Microsoft Store" width="200">](https://apps.microsoft.com/detail/9PH4BJN5HLND)

Baixe o Perin na [Microsoft Store](https://apps.microsoft.com/detail/9PH4BJN5HLND),
com atualização pela própria loja, ou o instalador e o zip na
[página de releases do GitHub](https://github.com/harleybong/gearfree/releases).

## Mouse Darmoshark M3

- Bateria, DPI atual, taxa de resposta e conexão na tela inicial,
  lidos do mouse pelo receptor 2,4 GHz
- Cinco níveis de DPI com as cores do LED do mouse, ajuste fino de
  100 a 26.000 em passos de 50, taxa de 125, 500 ou 1000 Hz
- Distância de levantamento baixa ou alta e debounce de 0 a 20 ms
- Perfis guardados no mouse, com exportação e importação em arquivo
- Previsão de bateria aprendendo o desgaste real do seu uso e, com
  o cabo ligado, previsão de carga até 100%
- Aviso de bateria fraca com nome e ícone do Perin na notificação
  do Windows

Pelo receptor, toda gravação é lida de volta e só é dada como feita
quando o mouse mostra o valor novo. Pelo cabo USB-C o mouse aceita
gravar, mas não deixa ler a configuração guardada, então a
confirmação é pela cor do LED. No Bluetooth o programa oficial
também não configura, e o Perin segue o mesmo limite do aparelho.

## Teclado Attack Shark K86

- Conexão, modo e perfil ativo lidos do teclado pelo cabo
- Iluminação das teclas e das laterais, com efeito, brilho,
  velocidade e cor
- Cor por tecla no efeito personalizado, pintando no desenho do
  teclado
- Remapeamento em três perfis e na camada Fn, com restaurar o
  padrão de fábrica sempre à mão
- Macros nos 50 espaços do teclado, gravadas, editadas e ligadas
  a uma tecla
- Tela TFT com imagem PNG, GIF animado ou BMP, relógio e
  estatísticas do PC. JPG ainda não entra: converta para PNG, GIF
  ou BMP antes de enviar
- Bateria lida pelo receptor 2,4 GHz, com percentual, previsão
  aprendida do seu uso igual à do mouse e hora da última leitura.
  No cabo com bateria abaixo de 100, carregando inferido pela
  presença do cabo, com previsão de carga aprendida até 100%

O K86 conecta pelo cabo USB e pelo receptor 2,4 GHz. Pelo
receptor entram leitura, iluminação principal, sono e relógio da
tela, com gravação conferida por leitura de volta. Perfil,
iluminação lateral, debounce, remapeamento, macros, cor por
tecla, estatísticas e imagem da tela são pelo cabo, e a tela diz
isso. Firmware só pelo programa oficial; o Perin não grava
firmware.

Salvar grava no teclado e lê de volta para confirmar. Sem
confirmação, o Perin avisa em vez de fingir que salvou.

## Controle 8BitDo Pro 3

Fase 1, só leitura segura, sem gravar nada no controle:

- Conexão e modo reconhecidos ao vivo, sem reabrir: receptor
  2,4 GHz em XInput com a chave em X, cabo em modo D (DInput)
  com a chave em D, receptor ocioso 3109 com o controle no dock,
  estado próprio carregando sem percentual inventado. A chave S é para Switch e Bluetooth no Windows não é
  caminho oficial do manual; se o modo D aparecer por Bluetooth,
  ele é lido como candidato e a tela diz isso
- Bateria real, percentual e carregando, no modo D. Pelo receptor
  o nível é o grosseiro do XInput, vazia, baixa, média ou cheia,
  rotulado e sem percentual inventado
- Com dock, sem previsão de bateria, só percentual e carregando.
  Sem dock, previsão aprendida do seu uso com histórico próprio,
  reserva oficial de cerca de 20 h rotulada aprendendo enquanto
  não há uso observado. Bateria oficial de 1000 mAh e carga de
  cerca de 4 h
- Tela no estilo do Ultimate Software V2, aprovada em prévia:
  abas Controle, Teste ao vivo e Ajustes, painel à esquerda,
  desenho frontal fiel ao Pro 3 à direita com rótulos e
  linhas-guia, dock em berço com o nome 8BitDo, bateria embaixo
  do desenho e barra de baixo com ações. Teste ao vivo de
  botões, direcional, analógicos e gatilhos acendendo no
  desenho, com X para fechar, e vibração de teste pelo
  receptor, parando sozinha e ao sair da tela
- Ícone de bateria na bandeja quando o controle está conectado e
  escolhido nos Ajustes, percentual só quando é leitura real
- Botão para o Ultimate Software V2 oficial. Firmware, perfis,
  remapeamento e macros ficam lá; o Perin não grava firmware nem
  configuração no controle nesta fase

## Logitech HID++

Suporte catalogado, não testado em aparelho real, por descoberta
de capacidades e não por tabela fechada de modelos. VID 046D,
coleção HID++ na usage page FF00, reports 0x10 de 7 bytes e 0x11
de 20 bytes, índice FF direto e índices 1 a 6 atrás de receptor.
Receptores catalogados: Unifying C52B e C532, Bolt C548,
Lightspeed C539, C547, C54D e C541, Nano C52F e C534. Receptor
fora da tabela entra pelo mesmo caminho.

- Ping do root 0x0000, feature set 0x0001, nome e tipo pela
  0x0005 e firmware pela 0x0003, sem ler serial
- Bateria unificada 0x1004 e clássica 0x1000, com percentual só
  quando declarado e nível grosseiro rotulado, nunca percentual
  inventado. Previsão aprendida do uso real com histórico
  próprio, só com percentual real
- DPI 0x2201 e 0x2202 e taxa 0x8060 e 0x8061 lidos do aparelho.
  Escrita só experimental e reversível nos clássicos 0x2201 e
  0x8060, só com valor da lista que o aparelho declarou e com
  leitura de volta para confirmar. Estendidos ficam em leitura
  honesta
- Botões e controles da 0x1B04 listados com CID, TID, posição,
  grupo e marcas, sem remapear nem desviar botão nesta versão
- Iluminação como capacidade declarada pelas features do
  aparelho, sem gravar efeito nem inventar estado
- Desenho fiel por família conectada, mouse, teclado e receptor
  com formas distintas e nome real do modelo, menu lateral,
  bandeja com glifo da família, ajustes próprios e diagnóstico
  copiável sem serial e sem caminho HID
- Troca de transporte ao vivo com confirmação por duas
  observações, igual aos outros aparelhos

## No Windows

- Fecha para a bandeja de verdade e volta com um clique. Ícone
  circular de bateria por aparelho, com o aparelho reconhecível
  no centro e o percentual, um interruptor por aparelho nos
  Ajustes, com atalhos para todas e nenhuma
- Inicia minimizado com o Windows, direto na bandeja, se você
  ligar a opção nos Ajustes
- Instância única: abrir de novo só traz a janela que já existe
- Atalhos no menu Iniciar também por função, para achar buscando
  periféricos, mouse, teclado, DPI ou bateria, nos três idiomas
- Instalador do GitHub perguntando o escopo nos três idiomas:
  só para o usuário atual, sem administrador, em
  `%LOCALAPPDATA%\Perin` com atalhos e desinstalador do usuário,
  ou para todos os usuários do computador, em Program Files com
  atalhos públicos e desinstalador da máquina, pedindo
  administrador só nesse escopo. A escolha vale para pasta,
  atalhos, início com o Windows, desinstalador e atualização;
  trocar de escopo remove a instalação do outro, sem duplicar
- Atualização pelo GitHub que baixa e abre o instalador no
  mesmo escopo já instalado, sem trocar de escopo em silêncio,
  com tamanho conferido e tentar de novo se falhar. Instalado
  pela Microsoft Store, com identidade de pacote detectada pela
  API que a Microsoft documenta, o Perin não baixa instalador
  do GitHub por cima da loja: abre a Microsoft Store para
  atualizar por lá, e o início com o Windows fica com o
  Windows, em Configurações, Aplicativos, Inicialização
- Quem vem do GearFree ou do MouseFree não perde o início com o
  Windows: o instalador limpa o autostart e os atalhos dos nomes
  antigos e migra o início automático para o Perin

Interface em GPUI, com animações de entrada, hover com elevação,
barras e números animando, fonte Inter embutida e paleta verde-água
e grafite. Janela fixa, sem maximizar nem tela cheia, e sem janela
de console.

## Protocolo

O protocolo de configuração do M3 foi documentado pelo projeto
aberto
[darmoshark-m3-configurator](https://github.com/Barba2k2/darmoshark-m3-configurator)
(MIT), confirmado lá em um M3 real, com a leitura de bateria também
presente no Wireless-Device-Battery-Monitor. O protocolo do K86
segue a documentação aberta da família do aparelho. O Perin
implementa esses fatos de forma independente, só com comandos
documentados, leitura primeiro e confirmação por leitura de volta.

O modo D do Pro 3 segue o mapa de report documentado pelo SDL,
lido de forma passiva, sem o feature report de modo aprimorado e
sem ativar a telemetria do receptor. Projeto independente, sem
ligação com a Darmoshark, com a Attack Shark, com a 8BitDo nem
com a Logitech.
Licença MIT.

## Compilar

```bash
cargo build --release
```

O executável sai como `Perin.exe` no Windows. O instalador é o
`installer/perin.nsi`, compilado com o NSIS a partir do executável
em `dist/Perin.exe`.

## Apoie o projeto

O Perin é gratuito e aberto. Se ele te ajudou, um café no
[Ko-fi](https://ko-fi.com/harleynascimento) ajuda a manter o
projeto.

## Versão 2.7.0

Semana 2 de marcas, Sony PlayStation: DualSense, DualSense
Edge e DualShock 4 v1 e v2 entram catalogados, não testados
em aparelho real, e a tela diz isso. Menu e bandeja só com
conectado, desenho fiel por modelo, bateria com previsão
aprendida do histórico próprio, teste ao vivo de botões,
analógicos, gatilhos, touchpad, giroscópio e acelerômetro,
vibração curta com parada automática, lightbar e gatilho
adaptativo sem leitura de volta ditos na tela, com apagar e
liberar, e firmware só pelo programa oficial PlayStation
Accessories. Headset INZONE já estava catalogado da semana 1.

Junto vem o pacote fechado da sexta: Ajustes só com aparelho
conectado, máquina de estados única do K86 com rótulo
combinado igual em pílula, menu, tela e bandeja, segunda
abertura minimizada saindo em silêncio, autostart com fonte
única por escopo e tarefa PerinStartup da loja ligada e
desligada nos Ajustes, atualização com progresso, prazo,
temporário único e conferência de tamanho e hash, loja
abrindo a página do produto, e as otimizações de sondas
escalonadas com recuo, leitura leve fora da tela do aparelho,
assinatura da bandeja por hash e histórico de bateria
unificado com escrita atômica fora da interface.

## Versão 2.6.0

Semana 1 de marcas, headsets USB e Logitech completa, junto da
correção da tela DPI e taxa. Headset catalogado por modelo
entra no menu só quando conectado, com desenho da família,
capacidades catalogadas do modelo ditas na tela sem controle
fingido, e bateria só onde houver leitura real: pelo uso
padrão HID de bateria, lido do descritor do aparelho, ou por
HID++ nos Logitech que declararem. Previsão de bateria
aprendida do uso real e ícone próprio na bandeja. Webcam
Brio e C920, microfone Blue Yeti X e Powerplay entram com
reconhecimento e desenho; ajuste fino UVC, ganho USB Audio e
comando do Powerplay ficam para as semanas próprias, sem
comando chutado. Suporte catalogado, não testado em aparelho
real, e a tela diz isso.

Correção da tela DPI e taxa quebrada na captura dele: o texto
da faixa de ajuste fino colapsava em coluna estreita dentro da
linha de botões e o cartão da taxa sobrepunha os botões. A
linha não quebra mais, o texto tem largura de verdade e o
mesmo padrão foi corrigido em Botões, passos do K86,
repetições de macro, sono automático e limite do aviso.
Auditoria visual das 17 telas nos três idiomas antes da
entrega, reconstruções rotuladas em previa/auditoria-2.6.0.

## Versão 2.5.3

Otimização sem mudar o funcionamento, da verificação semanal
aprovada por ele: redesenho só quando algo muda, com um de
segurança a cada 2 s com a janela visível, bandeja remontando
tooltip e previsão só quando a assinatura muda, controle
lendo no ritmo do botão só com a página dele na tela e o
laço da tela dormindo fora dela, sondas de presença espaçadas
escondido na bandeja, sonda do mouse reaproveitando a
enumeração HID, assinatura Logitech por hash sem montar
texto, previsão de bateria com cache por aparelho e minuto e
tradução com índice em vez de varredura.

## Versão 2.5.2

Controle sem atraso na tela: leitura do 8BitDo Pro 3 a cada
8 ms com ele conectado e tela do controle redesenhando a
cada 16 ms quando o estado muda. Antes o aperto esperava o
ciclo geral de 400 ms da interface somado aos 120 ms da
leitura, e aparecia atrasado. A sonda de presença também
saiu do caminho do botão.

## Versão 2.5.1

Ajustes sem cartão Logitech: suporte catalogado não aparece
nos Ajustes sem aparelho. Conectando um Logitech, ele segue
aparecendo no menu de conectados com a tela própria.

## Versão 2.5.0

Instalação sem brigar com a origem e com escopo de verdade.
Pacote da Microsoft Store reconhecido por
`GetCurrentPackageFullName`, do jeito documentado pela
Microsoft: atualização pela loja abrindo a Microsoft Store,
sem baixar instalador do GitHub, sem gravar chave Run e sem
registrar identidade própria por cima da do pacote. Instalador
do GitHub perguntando nos três idiomas se é só para o usuário
atual ou para todos os usuários, valendo para pasta, atalhos,
início com o Windows, desinstalador e atualização, elevando só
no escopo de todos e removendo o outro escopo ao trocar, sem
duplicar. Atualização dentro do app reabre o instalador no
mesmo escopo já instalado; achando os dois escopos ao mesmo
tempo, avisa e não baixa nada até um ser desinstalado.

## Versão 2.4.3

Mesma correção do início com o Windows da 2.4.2, mais a saída
visível quando a bandeja não registra: fechar só esconde com
ícone presente de verdade no shell, janela escondida sem
bandeja por 30 segundos aparece uma vez com aviso, e a
segunda abertura só encerra ao achar janela do executável do
Perin, não qualquer janela chamada Perin.

## Versão 2.4.2

Correção do início com o Windows relatado com a opção ativa:
estado aprovado gravado como ligado e conferido nas duas
chaves do registro, sem erro de abertura virar sucesso em
silêncio, executável instalado pela pasta registrada no
instalador e nunca o GearFree antigo, legado removido nos
dois sentidos, config corrompido sem apagar o início e
gravação atômica das configurações. Bandeja com vigia de
presença: ícone que o Explorer ainda não aceitou no logon
registra de novo com espera crescente, em vez de o app ficar
escondido a sessão inteira. Diagnóstico copiável agora inclui
o autostart. Instalador preserva o início na pasta escolhida.

## Versão 2.4.1

Menu lateral inteligente só com aparelho conectado de verdade:
catalogado ausente some do menu e marca sem aparelho, como
Logitech sem ligação, nunca aparece. Receptor sozinho não conta
como aparelho conectado. Se o aparelho selecionado desconectar,
a tela acompanha depois de uma folga curta contra a tremida da
troca de transporte, para o primeiro conectado ou para Ajustes
se nenhum estiver ligado. Sem nenhum conectado, o menu mostra
isso e só a aba Ajustes.

## Versão 2.4.0

Logitech HID++ por descoberta de capacidades, catalogado e não
testado em aparelho real: receptores Unifying, Bolt, Lightspeed
e Nano e fallback não catalogado, bateria sem percentual
inventado com previsão aprendida só de percentual real, DPI e
taxa com escrita experimental reversível só nos clássicos com
lista declarada e leitura de volta, botões 0x1B04 listados,
iluminação declarada sem gravar efeito, desenho por família
mouse, teclado e receptor, menu, bandeja, ajustes, diagnóstico
sem serial e três idiomas. Prévia em previa/previa-logitech.html.

## Versão 2.3.1

Correção do Pro 3 a partir da captura dele: tela final idêntica
à prévia aprovada medida por medida, sem cabeçalho global nem
cartão em volta, abas com pílula, painel esquerdo de 250 com
bateria real, conexão, modo, aparelho, índice XInput e uso com
dock, desenho nas coordenadas da prévia e barra de baixo fixa.
Paleta harmonizada com o tema do Perin, corpo grafite azulado
em vez do corpo claro destoando sobre o fundo escuro, mantendo
o desenho fiel e B vermelho e A verde-água. Controle no dock
reconhecido pela fonte, receptor ocioso 3109 com o controle no
dock e 310b fora dele, como estado próprio carregando no menu,
na pílula, na tela e na bandeja, sem percentual inventado.
Item do menu lateral e barra de baixo sem texto quebrado em
coluna estreita, auditados os outros aparelhos do menu.

## Versão 2.3.0

Tela final do 8BitDo Pro 3 idêntica à prévia aprovada no estilo
do Ultimate Software V2, com o nome 8BitDo no dock: abas no topo
com a ativa sublinhada, controles à esquerda, desenho frontal
fiel ao modelo conectado à direita, corpo claro neutro sem a cor
da variante, analógicos originais sem capa, gatilhos e ombros
pelo filete atrás da borda com rótulos e linhas-guia, bateria
embaixo do desenho e barra de baixo com o aparelho e as ações.
Dados reais da fase 1, teste ao vivo acendendo no desenho,
estados conectado no dock, fora do dock e não encontrado, três
idiomas.

## Versão 2.2.0

8BitDo Pro 3, fase 1 só leitura: reconhecimento ao vivo pelo
receptor 2,4 GHz em XInput e pelo cabo em modo D, bateria real
no modo D e nível grosseiro do XInput pelo receptor sem
percentual inventado, dock sem previsão ou previsão aprendida
sem dock com histórico próprio, teste ao vivo com X para fechar,
vibração de teste pelo receptor, bandeja do controle e botão
para o Ultimate Software V2 oficial. Diagnóstico com a
enumeração do controle e aviso de cópia aparecendo com qualquer
aparelho escolhido. Prévia navegável da tela completa em
previa/previa-pro3.html, para aprovação antes do redesenho.

## Versão 2.1.2

Carregando sem cabo corrigido: um ponto de bateria subindo era
tremida da leitura pelo receptor e ligava o carregando inferido
sem cabo nenhum. Agora a evidência pela bateria é subida
sustentada de dois pontos, a presença fresca do cabo limpa a
presença velha da leitura completa e o Bluetooth do teclado
nunca conta como cabo. Plugar e tirar o cabo seguem reconhecidos
na hora pela presença no USB.

## Versão 2.1.1

Retirada do cabo reconhecida na hora: presença do cabo sumindo
encerra o carregando inferido sem esperar a bateria cair, no
teclado e no mouse, nos dois transportes. Antes o carregando
inferido pela bateria subindo seguia ligado depois de desplugar.

## Versão 2.1.0

Teclado carregando também no modo 2,4 GHz com o cabo ligado:
presença do cabo em qualquer forma enumerada no USB ou bateria
subindo entre leituras pelo receptor, porque nesse modo o cabo
pode não enumerar como aparelho com fio e não há campo de
carregando no aparelho. Aparece na visão geral, na pílula, no
menu lateral e na bandeja, com previsão de carga aprendida, e
sem leitura de bateria o estado aparece sem percentual
inventado. Neste modelo YC3121 não há leitura de estatísticas
do PC na tela do teclado, então a opção fica desativada e o
aviso aparece só ao passar o mouse por cima dela.

## Versão 2.0.6

Estatísticas do PC na tela TFT enviadas a cada 1 segundo, o ritmo
da fonte aberta, com valores em GiB arredondado, coleta com cache
do que é lento e CPU medida sem bloquear. Neste modelo YC3121 o
programa original não oferece estatísticas, então o Perin avisa ao
ligar que pode não aparecer na tela e que só o envio é confirmado,
sem leitura de volta; a página de informações é pelo botão
giratório no teclado. Teclado no cabo com bateria conhecida abaixo
de 100 mostra carregando inferido pela presença do cabo na visão
geral, na pílula, no menu lateral e na bandeja, com previsão de
carga aprendida; com 100, carga completa no cabo, e sem leitura,
no cabo sem percentual inventado.

## Versão 2.0.5

Enviar imagem e GIF não crasha mais ao abrir o seletor de
arquivos: o pai do seletor não passa mais pela janela do GPUI,
cujo handle de tela no Windows derrubava o programa. Teclado
reconhecido rápido ao abrir e ao trocar de conexão, com
relatório parcial na hora e foto completa logo atrás, e sonda
de presença a cada 400 ms.

## Versão 2.0.4

Correção urgente da moldura transparente que voltava ao
minimizar: minimizar agora esconde de verdade para a bandeja,
com área cliente exata no tamanho do layout. Troca de método
de conexão reconhecida ao vivo nos dois sentidos, receptor
2,4 GHz para cabo e cabo para receptor, no mouse e no teclado,
atualizando pílula, menu lateral e bandeja sem reabrir.
Estatísticas da tela TFT aceitas pelo cabo, envio de imagem e
GIF sem travar a interface, com progresso, cancelamento e
prazo.

## Versão 2.0.3

Ícone próprio do Perin sempre na bandeja, com abrir e sair,
independente dos ícones de bateria escolhidos.

## Versão 2.0.2

Correção de layout: marca, botões e valores não quebram mais letra por letra nem no meio de palavra.

## Versão 2.0.1

Bateria do K86 lida pelo receptor 2,4 GHz, com percentual na
visão geral e na bandeja, histórico próprio e previsão aprendida
igual ao mouse, sem inventar carregando. O teclado também conecta
e configura pelo receptor, leitura, iluminação, sono e relógio,
com o resto pelo cabo e a tela dizendo o que é de cada um. Ícones
da bandeja refeitos em alta resolução, texto sem corte em nenhuma
tela, aviso sempre no aparelho dono e Ajustes em grade de duas
colunas com interruptor de bandeja por aparelho. Estatísticas do PC na
tela TFT atualizando a cada 5 segundos, com temperatura da CPU
quando a placa expõe a zona térmica. Temperatura da GPU fica
fora: o painel nativo não tem campo para ela e painel próprio
regravaria a memória da tela a cada atualização.

## Versão 2.0.0

Renomeação completa de GearFree para Perin e chegada do teclado
Attack Shark K86, com iluminação, cor por tecla, remapeamento,
macros e tela TFT. Notificação de bateria com identidade própria
do Perin, atalhos pesquisáveis por função no menu Iniciar e
limpeza do legado MouseFree e GearFree no instalador, migrando o
início com o Windows de quem já usava.
