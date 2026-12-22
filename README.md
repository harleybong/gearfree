# Perin

Configurador leve e aberto para periféricos no PC, em português,
inglês e espanhol, sem conta e sem nuvem. Tudo fica salvo no
aparelho e no seu computador.

Na versão 2.0 o Perin, que antes se chamava GearFree, configura
dois aparelhos:

- o mouse **Darmoshark M3**, pelo receptor 2,4 GHz e pelo cabo
  USB-C;
- o teclado **Attack Shark K86**, pelo cabo USB.

O controle 8BitDo Pro 3 é o próximo módulo.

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
- Atualização pelo GitHub que baixa e abre o instalador, com
  progresso e tentar de novo se falhar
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

Projeto independente, sem ligação com a Darmoshark nem com a
Attack Shark. Licença MIT.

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
