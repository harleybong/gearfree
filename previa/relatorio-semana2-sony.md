# Semana 2 do Perin, Sony PlayStation

Data pelo calendário: sexta 2027-01-01. Prévia gerada antes da tela
final, na mesma rodada fechada: `previa-semana2-sony.html`, nesta
pasta. A tela implementada segue idêntica a esta prévia, mesma ordem
de cartões, cores, medidas e textos-base nos três idiomas.

**Aprovação ainda pendente.** A prévia foi gerada e a tela construída
idêntica a ela sem esperar a aprovação, porque a rodada de sexta foi
fechada de uma vez. A aprovação do usuário continua sendo o passo
que falta antes de ele testar, e nenhuma frase aqui finge aprovação.
Se não aprovar, outra estrutura, não só outra cor.

## O que entra

- DualSense, DualSense Edge e DualShock 4 v1 e v2, por USB e
  Bluetooth, reconhecidos por VID 054C e PIDs 0CE6, 0DF2, 05C4 e
  09CC. Headset INZONE já entrou na semana 1 e não duplica.
- Desenho fiel por modelo: DualSense branco e preto com lightbar
  lateral e touchpad, Edge preto com Fn e pás, DualShock 4 com
  lightbar superior, touchpad, share, options e furos de
  alto-falante. Menu só com conectado e nome real, bandeja própria,
  bateria com previsão aprendida e histórico próprio.
- Teste ao vivo: botões acendendo, analógicos, gatilhos, touchpad,
  giroscópio e acelerômetro. Edge mostra Fn e pás quando o report
  completo traz esses bits.
- Controles: vibração curta de teste com parada automática garantida
  na thread, lightbar com cores e apagar, gatilhos adaptativos só no
  DualSense e no Edge com presets de resistência, arma e vibração e
  botão liberar. Firmware só pelo programa oficial, com botão para a
  página oficial de acessórios da PlayStation.

## Fonte conferida

Fatos de fonte aberta, sem copiar código de projeto aberto: layouts
de report de entrada e saída USB e Bluetooth do DualSense e do
DualShock 4, CRC32 IEEE com sementes A1 de entrada, A2 de saída e A3
de feature, modos oficiais de gatilho adaptativo 05 desligado, 21
resistência, 25 arma e 26 vibração com limites documentados de
posição, força e frequência, ativação do modo completo Bluetooth por
leitura de feature report, 0x05 no DualSense e 0x02 no DualShock 4, e
página oficial de suporte de acessórios da PlayStation para o
programa PlayStation Accessories.

## Limites honestos

- Catalogado, não testado: nenhum controle Sony passou por aparelho
  real nesta rodada. Parser puro testado com vetores sintéticos,
  incluindo CRC válido e inválido, bateria em estado de erro e toque
  inativo. Isso prova o parser, não o aparelho.
- Sem leitura de volta de saída: lightbar e gatilho adaptativo
  alteram o estado do controle e o Perin não restaura o anterior.
  Apagar a lightbar e liberar os gatilhos voltam ao repouso, e a
  tela diz isso sem prometer restauração.
- Bateria do DualSense vem em nível de 0 a 10, percentual é nível
  vezes 10 mais 5 com teto 100, e estado de erro não mostra
  percentual inventado. DualShock 4 informa nível e cabo no byte de
  estado.
- Um aparelho Sony aparece por vez, o primeiro conectado. Outros
  enumerados são só contados na tela, sem fingir controle de todos.
