# Auditoria visual do Perin 2.6.0

Reconstruções fiéis das 17 telas nos três idiomas, **não são capturas reais do app**. Desenhadas em 2048x1360 (2x a janela lógica de 1024x680, menu lateral de 216px e conteúdo útil de 754px), com os textos reais de `src/i18n.rs` e as fontes Inter de `ui/fonts/`. Cada imagem leva o selo de reconstrução no canto inferior direito. Geradas por `gerar_auditoria.py` nesta pasta, somente leitura no código do app.

## Método

- Cada texto desenhado foi medido com PIL na fonte e no tamanho reais do app (largura em px lógicos) e comparado com a largura do seu cartão ou linha: cartão cheio interno 718 a 720px, metade da grade de dois cartões 336px internos, medidor do Início 147,5px, nível de DPI 120,4px, menu lateral 184px (cartão de aparelho 160px), painel do Pro 3 250px.

- Texto que quebra: sinalizado se a maior palavra passa do cartão, ou se vira coluna estreita (4 ou mais linhas em menos de 200px). Texto de uma linha só (botão, chip, valor, pílula): sinalizado se a largura passa do espaço. Linhas flex_wrap de botões e chips quebram para baixo por desenho, então só contam como problema se um item sozinho não couber na linha.

- Estado de exemplo: mouse pelo receptor carregando a 86%, K86 pelo cabo a 64%, Pro 3 no dock a 86%, Logitech conectado a 78%, headset G733 a 72% de exemplo, Brio, Yeti X e Powerplay enumerados, cada um só na tela da família dele, menu só com conectado. Ajustes desenhado na variante do mouse; as variantes de teclado, controle e Logitech entram como textos medidos sem desenho, marcados "variante, só medida". Textos de outros estados (sem ligação, avisos, botões alternativos) também foram medidos assim, tela a tela.

- Tela com conteúdo mais alto que a janela rola no app (rolagem interna); a altura total do conteúdo e a parte visível vão em cada linha da tabela. O menu lateral cabe com 3 aparelhos e 7 abas do teclado; com um quarto aparelho ele rola, como no app.

Total medido: **3633 textos** nas 51 imagens e variantes. Problemas sinalizados: **0**.

## Problemas encontrados

Nenhum estouro, corte ou coluna estreita nas medidas acima, nos três idiomas.

## Pontos mais apertados (sem estourar)

Só contêineres de largura fixa (medidor, nível, opção fixa, tecla do desenho, subtítulo da marca, legenda da telinha) e maior palavra dos textos que quebram. Botão, chip e pílula têm largura do próprio texto e ficam fora desta tabela.

| Idioma | Tela | Elemento | Texto | Ocupa |
|---|---|---|---|---|
| pt | 10-tela-tft | TFT prévia · legenda na telinha 190 | "K86 · relógio e bateria · USB" | 160/170px (94%) |
| pt | 01-inicio-mouse | início medidor · valor | "Carregando" | 116/148px (79%) |
| pt | 01-inicio-mouse | início medidor · valor | "1000 Hz" | 108/148px (73%) |
| pt | 05-k86-geral | desenho teclado · tecla | "PgUp" | 29/43px (67%) |
| pt | 01-inicio-mouse | menu · subtítulo da marca | "periféricos no PC" | 90/135px (67%) |
| pt | 13-controle-pro3 | controle painel · linha valor (maior palavra) | "dock de carregamento" | 83/119px (70%), 2 linha(s) |
| pt | 08-remapeamento | menu · aba (maior palavra) | "Remapeamento" | 100/160px (62%), 1 linha(s) |
| pt | 09-macros | macros · repetições rótulo fixo 110 (maior palavra) | "Repetições" | 66/110px (60%), 1 linha(s) |
| en | 10-tela-tft | TFT prévia · legenda na telinha 190 | "K86 · clock and battery · USB" | 166/170px (98%) |
| en | 01-inicio-mouse | menu · subtítulo da marca | "peripherals on your PC" | 119/135px (88%) |
| en | 01-inicio-mouse | início medidor · valor | "1000 Hz" | 108/148px (73%) |
| en | 05-k86-geral | desenho teclado · tecla | "PgUp" | 29/43px (67%) |
| en | 05-k86-geral | desenho teclado · tecla | "PgDn" | 28/43px (66%) |
| en | 13-controle-pro3 | controle painel · linha rótulo (maior palavra) | "Connection" | 68/119px (57%), 1 linha(s) |
| en | 01-inicio-mouse | menu · aparelho nome (maior palavra) | "Darmoshark M3" | 78/146px (53%), 1 linha(s) |
| en | 11-ajustes | ajustes teclado linha rótulo (variante, só medida) (maior palavra) | "Anti-ghosting" | 80/150px (53%), 1 linha(s) |
| es | 10-tela-tft | TFT prévia · legenda na telinha 190 | "K86 · reloj y batería · USB" | 145/170px (85%) |
| es | 01-inicio-mouse | menu · subtítulo da marca | "periféricos en tu PC" | 103/135px (76%) |
| es | 01-inicio-mouse | início medidor · valor | "1000 Hz" | 108/148px (73%) |
| es | 05-k86-geral | desenho teclado · tecla | "PgUp" | 29/43px (67%) |
| es | 05-k86-geral | desenho teclado · tecla | "PgDn" | 28/43px (66%) |
| es | 09-macros | macros · repetições rótulo fixo 110 (maior palavra) | "Repeticiones" | 76/110px (69%), 1 linha(s) |
| es | 13-controle-pro3 | controle painel · linha rótulo (maior palavra) | "Dispositivo" | 65/119px (54%), 1 linha(s) |
| es | 08-remapeamento | menu · aba (maior palavra) | "Reasignación" | 86/160px (54%), 1 linha(s) |

## Tela a tela

### pt

Montagem: `contato-pt.png`

| Tela | Imagem | Conteúdo | Textos medidos | Problemas |
|---|---|---|---|---|
| Início (mouse) | `pt/01-inicio-mouse-reconstrucao.png` | 509px, cabe | 62 | nenhum |
| DPI e taxa | `pt/02-dpi-e-taxa-reconstrucao.png` | 383px, cabe | 44 | nenhum |
| Botões | `pt/03-botoes-reconstrucao.png` | 416px, cabe | 31 | nenhum |
| Perfis | `pt/04-perfis-reconstrucao.png` | 181px, cabe | 32 | nenhum |
| K86 visão geral | `pt/05-k86-geral-reconstrucao.png` | 759px, rola (559px visíveis) | 121 | nenhum |
| Iluminação | `pt/06-iluminacao-reconstrucao.png` | 577px, cabe | 80 | nenhum |
| Cor por tecla | `pt/07-cor-por-tecla-reconstrucao.png` | 508px, cabe | 95 | nenhum |
| Remapeamento | `pt/08-remapeamento-reconstrucao.png` | 1075px, rola (582px visíveis) | 156 | nenhum |
| Macros | `pt/09-macros-reconstrucao.png` | 693px, rola (582px visíveis) | 116 | nenhum |
| Tela TFT | `pt/10-tela-tft-reconstrucao.png` | 468px, cabe | 42 | nenhum |
| Ajustes | `pt/11-ajustes-reconstrucao.png` | 1397px, rola (582px visíveis) | 98 | nenhum |
| Logitech | `pt/12-logitech-reconstrucao.png` | 1344px, rola (521px visíveis) | 85 | nenhum |
| Headset USB | `pt/14-headset-reconstrucao.png` | 950px, rola (540px visíveis) | 57 | nenhum |
| Webcam | `pt/15-webcam-reconstrucao.png` | 718px, rola (540px visíveis) | 46 | nenhum |
| Microfone | `pt/16-microfone-reconstrucao.png` | 701px, rola (540px visíveis) | 46 | nenhum |
| Powerplay | `pt/17-powerplay-reconstrucao.png` | 670px, rola (540px visíveis) | 44 | nenhum |
| Controle Pro 3 | `pt/13-controle-pro3-reconstrucao.png` | 544px, cabe | 56 | nenhum |

### en

Montagem: `contato-en.png`

| Tela | Imagem | Conteúdo | Textos medidos | Problemas |
|---|---|---|---|---|
| Início (mouse) | `en/01-inicio-mouse-reconstrucao.png` | 491px, cabe | 62 | nenhum |
| DPI e taxa | `en/02-dpi-e-taxa-reconstrucao.png` | 383px, cabe | 44 | nenhum |
| Botões | `en/03-botoes-reconstrucao.png` | 397px, cabe | 31 | nenhum |
| Perfis | `en/04-perfis-reconstrucao.png` | 181px, cabe | 32 | nenhum |
| K86 visão geral | `en/05-k86-geral-reconstrucao.png` | 763px, rola (559px visíveis) | 121 | nenhum |
| Iluminação | `en/06-iluminacao-reconstrucao.png` | 595px, rola (582px visíveis) | 80 | nenhum |
| Cor por tecla | `en/07-cor-por-tecla-reconstrucao.png` | 508px, cabe | 95 | nenhum |
| Remapeamento | `en/08-remapeamento-reconstrucao.png` | 1033px, rola (582px visíveis) | 156 | nenhum |
| Macros | `en/09-macros-reconstrucao.png` | 711px, rola (582px visíveis) | 116 | nenhum |
| Tela TFT | `en/10-tela-tft-reconstrucao.png` | 387px, cabe | 42 | nenhum |
| Ajustes | `en/11-ajustes-reconstrucao.png` | 1397px, rola (582px visíveis) | 98 | nenhum |
| Logitech | `en/12-logitech-reconstrucao.png` | 1344px, rola (521px visíveis) | 85 | nenhum |
| Headset USB | `en/14-headset-reconstrucao.png` | 950px, rola (540px visíveis) | 57 | nenhum |
| Webcam | `en/15-webcam-reconstrucao.png` | 718px, rola (540px visíveis) | 46 | nenhum |
| Microfone | `en/16-microfone-reconstrucao.png` | 701px, rola (540px visíveis) | 46 | nenhum |
| Powerplay | `en/17-powerplay-reconstrucao.png` | 670px, rola (540px visíveis) | 44 | nenhum |
| Controle Pro 3 | `en/13-controle-pro3-reconstrucao.png` | 544px, cabe | 56 | nenhum |

### es

Montagem: `contato-es.png`

| Tela | Imagem | Conteúdo | Textos medidos | Problemas |
|---|---|---|---|---|
| Início (mouse) | `es/01-inicio-mouse-reconstrucao.png` | 491px, cabe | 62 | nenhum |
| DPI e taxa | `es/02-dpi-e-taxa-reconstrucao.png` | 383px, cabe | 44 | nenhum |
| Botões | `es/03-botoes-reconstrucao.png` | 416px, cabe | 31 | nenhum |
| Perfis | `es/04-perfis-reconstrucao.png` | 181px, cabe | 32 | nenhum |
| K86 visão geral | `es/05-k86-geral-reconstrucao.png` | 777px, rola (559px visíveis) | 121 | nenhum |
| Iluminação | `es/06-iluminacao-reconstrucao.png` | 577px, cabe | 80 | nenhum |
| Cor por tecla | `es/07-cor-por-tecla-reconstrucao.png` | 508px, cabe | 95 | nenhum |
| Remapeamento | `es/08-remapeamento-reconstrucao.png` | 1075px, rola (582px visíveis) | 156 | nenhum |
| Macros | `es/09-macros-reconstrucao.png` | 738px, rola (582px visíveis) | 116 | nenhum |
| Tela TFT | `es/10-tela-tft-reconstrucao.png` | 450px, cabe | 42 | nenhum |
| Ajustes | `es/11-ajustes-reconstrucao.png` | 1397px, rola (582px visíveis) | 98 | nenhum |
| Logitech | `es/12-logitech-reconstrucao.png` | 1379px, rola (521px visíveis) | 85 | nenhum |
| Headset USB | `es/14-headset-reconstrucao.png` | 950px, rola (540px visíveis) | 57 | nenhum |
| Webcam | `es/15-webcam-reconstrucao.png` | 718px, rola (540px visíveis) | 46 | nenhum |
| Microfone | `es/16-microfone-reconstrucao.png` | 701px, rola (540px visíveis) | 46 | nenhum |
| Powerplay | `es/17-powerplay-reconstrucao.png` | 670px, rola (540px visíveis) | 44 | nenhum |
| Controle Pro 3 | `es/13-controle-pro3-reconstrucao.png` | 544px, cabe | 56 | nenhum |

## Observações da conferência

- A linha dos passos de DPI (a da captura quebrada): os quatro botões ocupam 289px com os vãos e sobram 466px dos 754. O texto mede 195px em português, 192px em inglês e 185px em espanhol, numa linha só dentro do espaço que sobra, sem coluna estreita e sem invadir o cartão seguinte.

- O ponto mais apertado é a legenda da telinha TFT em inglês, 167px medidos contra 170px úteis conservadores da prévia de 190px (88% dos 190px cheios), seguida do subtítulo da marca em inglês no menu, 119px em 135px com nowrap. Nenhum dos dois corta, mas tradução mais longa cortaria.

- Botões e chips longos em espanhol e inglês quebram para a linha de baixo nas linhas flex_wrap (macros, remapeamento, TFT, ajustes), aumentando a altura do cartão, sem corte na direita.

- Valores de uma linha só nos medidores do Início ("Carregando", "1000 Hz") cabem nos 147,5px internos com a fonte reduzida para 20px acima de 7 caracteres, como o código já faz.
