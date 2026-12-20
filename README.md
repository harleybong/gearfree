# GearFree

Configurador leve e aberto para periféricos, começando pelo mouse
**Darmoshark M3** e crescendo para o controle 8BitDo Pro 3, em
português, inglês e espanhol, sem conta e sem nuvem. Tudo fica salvo no aparelho.

## O que faz

- Bateria, DPI atual, taxa de resposta e conexão na tela inicial,
  lidos do mouse pelo receptor 2,4 GHz
- Cinco níveis de DPI com as cores do LED do mouse, ajuste fino de
  100 a 26.000 em passos de 50, taxa de 125, 500 ou 1000 Hz
- Distância de levantamento baixa ou alta e debounce de 0 a 20 ms
- Perfis guardados no mouse, com exportação e importação em arquivo
- Aviso de bateria fraca, início com o Windows direto na bandeja e
  atualização pelo GitHub que baixa e abre o instalador

Pelo receptor, toda gravação é lida de volta e só é dada como feita
quando o mouse mostra o valor novo. Pelo cabo USB-C o mouse aceita
gravar, mas não deixa ler a configuração guardada, então a confirmação
é pela cor do LED. No Bluetooth o programa oficial também não
configura, e o GearFree segue o mesmo limite do aparelho.

## Protocolo

O protocolo de configuração do M3 foi documentado pelo projeto aberto
[darmoshark-m3-configurator](https://github.com/Barba2k2/darmoshark-m3-configurator)
(MIT), confirmado lá em um M3 real, com a leitura de bateria também
presente no Wireless-Device-Battery-Monitor. O GearFree implementa
esses fatos de forma independente, só com comandos documentados.

## Compilar

```bash
cargo build --release
```

Interface em GPUI, com animações de entrada, hover com elevação,
barras e números animando, fonte Inter embutida e paleta verde-água
e grafite. No Windows o executável sai sem janela de console, com
manifesto de controles comuns versão 6 embutido, ícone de
egrenagem, bandeja de verdade ao fechar, sumindo da barra de
tarefas, e janela fixa sem redimensionar, maximizar nem tela cheia.

Projeto independente, sem ligação com a Darmoshark. Licença MIT.

## Apoie o projeto

O GearFree é gratuito e aberto. Se ele te ajudou, um café no [Ko-fi](https://ko-fi.com/harleynascimento) ajuda a manter o projeto.

## Versão 1.2.4

Três idiomas, português, inglês e espanhol, seguindo o idioma do sistema com opção manual nos Ajustes, aplicada na hora. Instalador também nos três idiomas. Ícone da bandeja é a engrenagem do GearFree, janela nasce escondida ao iniciar minimizado e o autostart aponta para o executável instalado.
