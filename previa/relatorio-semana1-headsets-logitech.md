# Semana 1 do Perin, headsets USB genéricos e Logitech completa

Data de início pelo calendário: sexta 2026-12-25. Relatório e prévia
desta rodada, sem código de tela e sem release, porque mudança visual
pede prévia aprovada antes. A 2.5.3 e a 2.5.4 de hoje já fecharam a
otimização e a tela DPI, então nada foi duplicado aqui.

Prévia para aprovação: `previa-semana1-headsets-logitech.html`, nesta
pasta. Desenho fiel por família, headset de arco e conchas, webcam
retangular com lente, microfone de mesa com grade e Powerplay como
mousepad largo com módulo de carga. Menu só com conectado, selo
catalogado, não testado, e controles só onde o modelo provar.

## Fonte conferida nesta rodada

HeadsetControl, projeto aberto em https://github.com/Sapd/HeadsetControl,
lido em 2026-12-25. O que ele prova, em comportamento:

- Cobertura é por modelo, nunca por marca inteira. A tabela dele marca
  capacidade a capacidade, e modelo irmão não herda nada.
- Capacidades que aparecem na camada: bateria, sidetone, ChatMix, EQ
  preset, EQ por bandas e paramétrico em parte dos modelos, LED, tempo
  ocioso, volume de microfone, LED de mudo, avisos de voz, girar para
  mutar e filtro de ruído do microfone em parte dos modelos.
- Logitech e Astro na fonte: ASTRO A20 X e A50 Gen 4 e Gen 5, G325,
  G522, G533, G535, G633, G635, G733, G933, G935, G431, G432, G433,
  G930, G PRO X 2 e X 3 LIGHTSPEED, linha G PRO e Zone Wired e 750,
  cada um com o seu conjunto, sem conjunto único da marca.
- Outras marcas destravadas pela mesma camada, sempre por modelo:
  SteelSeries Arctis e Nova, Corsair Void, HS e Virtuoso em parte,
  HyperX Cloud em parte, Razer BlackShark V2 Pro de PlayStation,
  Audeze Maxwell e Maxwell 2, Sony INZONE e PULSE 3D, Jabra em parte,
  ROCCAT Elo, MCHOSE V9 e X9 e ATK Neptune, entre outros da tabela.
- Ressalvas da própria fonte que a tela precisa respeitar: variante
  muda a capacidade, leitura de sidetone só provada em parte dos
  modelos, parte dos Corsair expõe sidetone por outro caminho, e
  programa oficial aberto pode desfazer ajuste feito por fora, caso
  citado do HyperX Cloud Alpha 2 Wireless com o NGENUITY aberto.

Limite de licença, dito sem rodeio: HeadsetControl é GPL-3.0 e o Perin
é MIT. Nada de copiar código nem tabela para dentro do Perin. O caminho
é comportamento aprendido da fonte e fatos de catálogo conferidos
modelo a modelo na implementação, com código próprio. Se alguma família
só for viável copiando a implementação dela, ela fica fora com o motivo
dito, ou entra só reconhecimento e bateria genérica onde o Windows
expuser.

## Logitech completa, além do HID++ já entregue

Sem repetir mouse, teclado e receptor HID++ da 2.4.0, que segue
catalogado e não testado.

- Headset G e Astro: pela camada de headsets acima, por modelo.
- Webcam Brio e C920: camada UVC pelo DirectShow e Media Foundation do
  Windows, sem SDK da marca. Resolução, fps, exposição, foco, balanço
  de branco, zoom, pan e tilt só onde o aparelho expuser. Esta é a
  mesma camada da semana 24, então aqui entra o reconhecimento e o
  desenho Logitech, e o ajuste fino completo pode deslizar para a
  semana UVC sem duplicar trabalho, se a prévia aprovar esse corte.
- Microfone Blue Yeti: USB Audio Class pelo Windows, ganho e mudo
  padrão, padrão de captação só onde o aparelho expuser. Mesma lógica
  da semana 25 de microfones.
- Powerplay: sem fonte aberta forte conferida nesta rodada para
  comando próprio. Entra reconhecimento e estado de carga só onde a
  fonte provar na implementação, com botão para o programa oficial.
  Sem prova, nada de comando chutado e a tela diz catalogado.

## Ordem de implementação depois da prévia aprovada

1. Catálogo por VID, PID e revisão, chave nunca só pelo nome, com
   capacidade por modelo e selo catalogado, não testado.
2. Leitura de bateria primeiro, com previsão aprendida igual ao resto
   do Perin e histórico próprio por aparelho. Dock ou base de carga
   segue a exceção escolhida pelo usuário nos Ajustes.
3. Sidetone, ChatMix, EQ, LED e tempo ocioso só onde houver leitura
   de volta ou prova equivalente. Escrita sem leitura de volta é
   rotulada assim na tela.
4. Webcam UVC e microfone USB Audio no corte aprovado na prévia.
5. Três idiomas com paridade, auditoria visual tela por tela nos três
   idiomas sem conteúdo cortado, menu e bandeja por aparelho conectado,
   notificação com identidade Perin, janela escondida sem ressuscitar,
   instância única e atualização que baixa de verdade.
6. Compilar e testar local primeiro, máquina do assistente, ZimaOS e
   só depois GitHub. Verde local avisado, release sem perguntar e
   entrega em chat em zip, nunca executável solto.

## O que desliza

A semana 1 não fecha nesta rodada: fecha quando a prévia for aprovada,
a implementação entrar verde e a release sair. Se isso cruzar a sexta
2027-01-01, a semana 2, Sony PlayStation, e as seguintes deslizam
juntas, sem pular marca e sem mudar a ordem, com as datas atualizadas
em MARCAS.md no fechamento. Nenhuma data foi mexida ainda, porque o
deslize só se confirma no fechamento da semana 1.

Teste real que continua faltando, sem aparelho aqui: conectar headset
USB catalogado, webcam Brio ou C920, Blue Yeti e Powerplay, conferir
nome, bateria, sidetone, ChatMix e EQ onde o modelo provar, e a escrita
com leitura de volta. Até lá, tudo catalogado, não testado.
