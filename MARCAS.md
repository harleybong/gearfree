# Marcas de periféricos para compatibilidade no Perin

Lista feita em 2026-12-22, ordem aprovada por ele no mesmo dia: headsets USB em 1, DualSense e Xbox em 2, VIA e Vial em 3, e o resto na ordem do fim deste arquivo. Camada chinesa completa e teclados magnéticos Hall effect acrescentados também em 2026-12-22, a pedido dele, encaixados depois do item 3 sem desfazer a aprovação. Nada implementado ainda a partir desta lista, fora o que já existia.

## Já cobertas, e o que falta delas

| Marca | Categorias hoje | Observação honesta do que falta |
|---|---|---|
| Darmoshark | Mouse M3 original | Leitura e escrita com leitura de volta: bateria, DPI, taxa, sensor e levantamento. **Botões e macros do M3 ainda não existem no Perin**, estavam previstos depois dos botões e continuam pendentes, sem comando chutado. Outros modelos fora: família M3S, M3 Pro, M3 4K e 8K, M3 Micro, M2, M5, N3, N5, N7 e M9, cada um com driver próprio da marca e nem sempre o mesmo protocolo do M3 original. Teclados fora: TOP75, TOP98, K7, K8, KT68 e K7 Max magnéticos, EC75 eletrocapacitivo e numpads K3 e SK16 com QMK em parte da linha. Headset da marca sem fonte aberta conhecida: só reconhecimento e bateria genérica se o Windows expuser, nada prometido |
| Attack Shark | Teclado K86 | Cabo completo, receptor parcial, bateria pelo receptor: iluminação, cor por tecla, remapeamento em perfis e camada Fn, macros, tela TFT e estatísticas. Fora ainda: mouses X3, X11, X6, R1, R5 Ultra, R6, R11 Ultra e afins, teclados mecânicos X85 e X87, teclados magnéticos X68 HE, R68 HE, R82 HE, R85 HE e R98 HE, e headsets L80, L90 e L50 Pro. O K86 não prova nenhum deles: mouse e HE usam outras famílias de protocolo, ver camada chinesa abaixo |
| 8BitDo | Controle Pro 3 | Fase 1, só leitura e teste ao vivo |
| Logitech | Mouse, teclado e receptor HID++; headset G e ASTRO, webcam Brio e C920, microfone Blue Yeti X e Powerplay catalogados na semana 1, 2.6.0 | Reconhecimento, desenho e bateria com leitura real; sidetone, ChatMix, EQ, LED e tempo ocioso sem controle ainda, ajuste UVC e ganho USB Audio nas semanas próprias, tudo catalogado não testado |

## Como ler esta lista

- **Esforço P:** dias, protocolo aberto e reaproveita camada existente.
- **Esforço M:** uma a duas semanas por família, protocolo aberto mas novo.
- **Esforço G:** mapeamento longo, protocolo fechado, muitas variantes ou risco de escrita.
- **Prioridade** mistura popularidade no Brasil, qualidade da fonte aberta e ganho para o Perin. Suporte catalogado nunca é suporte testado: sem aparelho real, a tela diz catalogado, não testado.
- Firmware sempre pelo programa oficial de cada marca, com botão para a página oficial. Nunca gravar firmware pelo Perin.
- Desenho fiel ao modelo conectado, nunca ícone genérico para todos. Cor da variante só quando o USB provar, o que quase nunca acontece.

## Camadas genéricas, valem por muitas marcas de uma vez

Estas entram antes de marca nova, porque cada uma destrava dezenas de modelos.

| Camada | Categorias | Protocolo ou fonte aberta | Ler | Escrever | Esforço | Prioridade |
|---|---|---|---|---|---|---|
| Headsets USB genéricos | Headset de Logitech, SteelSeries, Corsair, HyperX, Razer, Audeze, Sony INZONE, Jabra, Roccat, MCHOSE, ATK | HeadsetControl, projeto aberto com tabela por modelo: bateria, sidetone, ChatMix, EQ, LED, tempo ocioso | Bateria, carregando, sidetone, ChatMix, EQ atual onde a tabela provar | Sidetone, EQ, LED, tempo ocioso, só onde a tabela provar | M | 1, fechada neste corte na 2.6.0: reconhecimento por modelo e genérico HID, bateria com leitura real, capacidades catalogadas sem controle fingido; controles graváveis deslizam para rodada com prova por modelo |
| Teclados VIA e Vial | Keychron, Akko, MonsGeek, Ajazz, Aula, Royal Kludge, Epomaker, NuPhy, Glorious, KBDfans e centenas de QMK | QMK com VIA, protocolo aberto de 32 bytes por HID cru, definição JSON por teclado | Mapa de teclas, camadas, macros, iluminação, versão | Remapear, macros, iluminação, com leitura de volta | M | 2, fechada neste corte na 2.7.0: DualSense, Edge e DualShock 4 catalogados, não testados, com bateria, teste ao vivo, vibração, lightbar e gatilho adaptativo sem leitura de volta; LED de jogador fora deste corte |
| Famílias OEM chinesas de teclado | Attack Shark, Akko, MonsGeek, Epomaker, Ajazz magnético, Aula, Royal Kludge, Dareu, Madlions, MCHOSE e ATK em parte | Não é uma marca, é o fabricante por trás de várias: ROYUAN, SONiX e SinoWealth, SparkLink KB2, BY Tech e plataformas de tela TFT parecidas com a do K86. Projetos abertos recentes mapeiam essas famílias por WebHID, com leitura de volta em parte delas. Mesmo nome comercial pode esconder placa diferente por revisão, então a chave é VID, PID e revisão, nunca só o nome na caixa | Mapa, camadas, macros, iluminação, tela, bateria e, nos magnéticos, atuação e Rapid Trigger onde a família provar | Remapear, macros, iluminação, tela e ajustes magnéticos, só com leitura de volta ou prova equivalente | M por família, G se a família reusar comandos com sentido diferente | 3A, logo depois da VIA |
| Teclados magnéticos Hall effect | Wooting como referência, Attack Shark HE, Ajazz HE, Aula WIN HE, Akko e MonsGeek HE e TMR, Royal Kludge HE, Epomaker HE, Dareu COOL HE, Madlions, MCHOSE e ATK HE, Darmoshark KT68 e K7 Max | Seção própria abaixo. VIA e Vial cobrem mapa e macros, mas atuação, Rapid Trigger, SOCD e calibração quase nunca são padrão VIA: vêm de menu personalizado QMK ou de protocolo proprietário por WebHID | Atuação por tecla, Rapid Trigger, SOCD, calibração, polling, curso ao vivo onde houver | Os mesmos, com risco maior que remapear, ver seção magnética | M para atuação e Rapid Trigger, G para SOCD, DKS e calibração sem prova | 3B, depois das famílias chinesas |
| Mouses chineses por família de chip | Darmoshark outros modelos, Attack Shark X e R, MCHOSE, VXE, ATK, Ajazz, Dareu, Madlions em parte | Plataformas Compx e afins compartilhadas entre marcas, configuradores WebHID da própria marca como referência de comportamento e projetos abertos de mouse cobrindo dezenas de modelos. Parte dos mouses só aceita escrita e não devolve o estado, o que muda a honestidade da tela | Bateria, DPI, taxa e sensor onde houver leitura; onde não houver, a tela diz sem leitura de volta | DPI, taxa, botões, macros e sensor onde a família provar | M por família | 3C, depois do magnético |
| Webcams UVC | Logitech, Razer Kiyo, Elgato Facecam, OBSBOT, Insta360, Creative, Microsoft, AverMedia, UGREEN | UVC padrão pelo DirectShow e Media Foundation do Windows, sem SDK da marca | Resolução, fps, exposição, foco, balanço de branco, zoom, pan e tilt onde houver | Os mesmos ajustes, perfis salvos no Perin | M | 3 |
| Microfones USB Audio | HyperX QuadCast, Razer Seiren, Blue Yeti, Elgato Wave, Rode, Shure, Fifine, Maono, FIFINE e genéricos | USB Audio Class pelo Windows, ganho e mudo padrão, mais HID da marca onde houver fonte | Nível, mudo, ganho, padrão de captação onde o aparelho expuser | Ganho, mudo, monitoramento onde houver prova | P a M | 4 |
| Controles genéricos | Qualquer controle XInput ou DirectInput, GameSir, Gulikit, Flydigi, PowerA, PDP, Nacon | XInput e DirectInput do Windows, bateria grosseira do XInput rotulada sem virar percentual | Botões, analógicos, gatilhos, bateria grosseira | Vibração de teste com parada automática | P | 5 |
| Bateria Bluetooth genérica | Headset, controle, mouse e teclado Bluetooth que o Windows conhece | Bluetooth LE Battery Service e leitura do Windows | Percentual e carregando onde o Windows expuser | Nada | P | 6 |
| Iluminação HID LampArray | Teclado, mouse e headset novos com LampArray do Windows | Padrão Microsoft HID LampArray | Zonas e cores | Cor por zona, efeito simples | M | 7 |

## Camada chinesa completa, marca a marca

Leitura desta seção: chinês aqui não é sinônimo de protocolo único. O que se repete é o fabricante por trás, ROYUAN, SONiX e SinoWealth, SparkLink, BY Tech e Compx, e é a família que se implementa uma vez para várias marcas. Marca entra com todos os dispositivos possíveis dela, mouse, teclado mecânico, teclado magnético, headset e o resto do catálogo, mas cada categoria só promete o que a fonte aberta ou o aparelho real provar. Catalogado continua diferente de testado.

| Marca | Todos os dispositivos possíveis | Protocolo ou fonte aberta | Ler | Escrever | Esforço e risco |
|---|---|---|---|---|---|
| Darmoshark | Mouses M3 original e variantes M3S, M3 Pro, M3 4K e 8K, M3 Micro, M2, M5, N3, N5, N7 e M9; teclados TOP75, TOP98, K7 e K8; magnéticos KT68 e K7 Max; EC75 eletrocapacitivo; numpads K3 e SK16; headset sem fonte conhecida | M3 original já mapeado no Perin. Outros mouses com driver próprio por modelo, alguns na plataforma Compx compartilhada com ATK, VXE e Ajazz. Numpad com QMK em parte da linha entra pela camada VIA. Teclado e magnético sem fonte aberta forte localizada | Bateria, DPI, taxa e sensor nos mouses da família provada; reconhecimento e bateria genérica no resto | **Botões e macros do M3 original primeiro, é a dívida conhecida.** DPI, taxa e botões nos outros só por família provada. Teclado magnético só depois da camada HE e com prova própria | M para fechar o M3 e a família Compx; G para teclado e headset sem fonte. Risco: variante com mesmo nome e placa diferente |
| Attack Shark | Mouses X3, X11, X6, R1, R5 Ultra, R6, R11 Ultra e afins; mecânicos K86 já feito, X85 e X87; magnéticos X68 HE, R68 HE, R82 HE, R85 HE e R98 HE; headsets L80, L90 e L50 Pro | K86 já mapeado. Teclados da família ROYUAN documentados em projetos abertos, com duas famílias de comando que reusam números com sentido diferente, mecânico de um lado e magnético do outro. Mouse X3 documentado em projetos abertos WebHID, com escrita sem leitura de volta. Headset sem fonte forte | Bateria, DPI, taxa e sensor onde houver leitura; mapa, iluminação e macros nos teclados ROYUAN; atuação e Rapid Trigger nos HE | Botões e macros de mouse onde provar, avisando quando não há leitura de volta; remapear, macros, iluminação e ajustes HE nos teclados | M. Risco principal: confundir as duas famílias ROYUAN e escrever registro errado na flash; headset G |
| Ajazz | Teclados AK820 e AK980 com tela TFT, AK680, ALUX; magnéticos AK680 MAX e V2 HE e AK820 MAX HE; mouses AJ139 e afins; headset em parte da linha | Famílias SONiX de tela parecidas com o K86, projetos abertos recentes cobrem dezenas de modelos com leitura de volta em parte deles; VIA em parte da linha; mouse em plataforma compartilhada | Mapa, camadas, macros, iluminação, cor por tecla, tela com imagem e GIF, relógio, bateria; atuação e Rapid Trigger nos HE | Os mesmos onde a família provar, tela com confirmação porque grava na memória do teclado | M. Risco: revisão com placa SONiX diferente sob o mesmo nome, já relatada em projeto aberto; chave por VID, PID e revisão |
| Aula | Teclados F75, F87, F99 e NOVA75; magnéticos WIN60 HE, WIN68 HE e HERO84 HE; mouse e headset em parte da linha | Mesmas famílias SONiX e BY Tech da Ajazz e da Epomaker, o F75 é vendido também como Epomaker; WIN60 HE em plataforma SparkLink documentada em projeto aberto; firmware Vial aberto existe para o F75, mas trocar firmware nunca é caminho do Perin | Mapa, macros, iluminação, tela onde houver, bateria; atuação, Rapid Trigger e SOCD nos HE onde provar | Remapear, macros, iluminação e ajustes HE com leitura de volta | M depois da Ajazz, reaproveita família. Risco: modelo parecido não é compatibilidade provada, WIN60 e WIN68 não se herdam |
| Akko | Teclados mecânicos e com tela; magnéticos e TMR da linha 5075, MOD007, MOD68 e TAC75; mouse em parte da linha | VIA em parte da linha, ROYUAN de segunda geração nos magnéticos segundo projetos abertos recentes, driver próprio no resto | Mapa, camadas, macros, iluminação, bateria; atuação e Rapid Trigger nos HE e TMR | Remapear, macros, iluminação e ajustes magnéticos onde provar | M. Risco: TMR não é Hall effect clássico, sensor diferente pode mudar escala e calibração, não assumir a mesma curva |
| MonsGeek | Teclados mecânicos M1 e afins; magnéticos FUN60, FUN68, FUN87, M1 V5 e M2 V5, HE e TMR; mouse em parte da linha | Marca irmã da Akko, mesmas famílias ROYUAN e VIA em parte da linha | Igual à Akko | Igual à Akko, só onde provar | P a M depois da Akko. Risco igual ao da Akko, principalmente TMR |
| Royal Kludge | Teclados mecânicos clássicos e com tela; magnéticos RK C61, C68, C84, C87, C96 e C98 HE, M75 HE e X87; mouse e headset em parte da linha | SparkLink KB2 nos magnéticos, documentado em projetos abertos com atuação por tecla, Rapid Trigger, polling e perfis com leitura de volta; dezenas de modelos clássicos em famílias próprias mapeadas em projeto aberto | Mapa, macros, iluminação, bateria; atuação, Rapid Trigger, zonas mortas, polling e perfis nos HE | Os mesmos com leitura de volta. Atenção a escala de atuação: projeto aberto relata erro de escala no driver web da própria marca, então o valor da tela do Perin vem da leitura de volta, nunca do rótulo do driver oficial | M. Risco médio, família HE bem documentada, clássicos variam muito |
| Epomaker | Teclados mecânicos e com tela, incluindo o F75 com a Aula; magnéticos HE65, HE75, HE108 e Magcore; mouse em parte da linha | ROYUAN e SONiX compartilhados com Attack Shark, Akko e Ajazz; VIA em parte da linha | Mapa, macros, iluminação, tela, bateria; atuação e Rapid Trigger nos HE | Onde a família provar | M, reaproveita ROYUAN e SONiX. Risco: é marca de vitrine de vários fabricantes, modelo a modelo manda |
| Redragon | Mouse, teclado mecânico e magnético em parte da linha, headset, caixa e mousepad RGB | Sem fonte aberta forte e uniforme. Famílias SinoWealth e Holtek aparecem em projetos abertos de iluminação e de mouse, incluindo teclado SinoWealth com protocolo documentado modelo a modelo. O resto é mapeamento por família | Reconhecimento, bateria onde houver, iluminação onde provar, mapa onde a família SinoWealth provar | Só com prova por modelo, iluminação primeiro | G no conjunto, M nas famílias SinoWealth já documentadas. Forte no Brasil, por isso fica na posição aprovada dela, depois da camada chinesa de famílias abertas, e o que for da mesma família SinoWealth entra catalogado antes sem prometer a marca inteira |
| Havit | Headset, mouse e teclado | Sem fonte aberta forte localizada | Reconhecimento, bateria Bluetooth genérica, áudio padrão de headset | Nada sem prova | G. Posição aprovada mantida, junto de Redragon e Fantech |
| Fantech | Mouse, teclado, headset e controle | Sem fonte aberta forte localizada; controle por XInput e DirectInput | Reconhecimento, teste ao vivo de controle, bateria genérica | Vibração de teste no controle, resto nada sem prova | G. Posição aprovada mantida |
| Dareu | Teclados mecânicos EK e A; magnéticos COOL 60 e COOL 68 HE; mouses A950 e A980 e afins; headset em parte da linha | BY Tech nos magnéticos, mesma família de parte dos Royal Kludge e Aula HE segundo projetos abertos; receptor e bateria de mouse e teclado mapeados em projeto aberto de bateria | Mapa, iluminação, bateria; atuação e Rapid Trigger nos HE | Remapear, iluminação e ajustes HE onde provar | M depois das famílias BY Tech. Risco médio |
| MCHOSE | Mouses A5, A7, G3, K7 e R7; teclados G75, G87, K87 e K99; magnético Ace 75; headsets V9 e X9; dock de carregamento | Headset já coberto pela camada de headsets USB em 1. Mouse e teclado com configurador WebHID da marca como referência e projetos abertos de bateria e de configurador nativo para modelos específicos | Bateria de mouse, teclado e headset; DPI, taxa, mapa, iluminação e atuação do Ace 75 onde provar | DPI, botões, macros, iluminação e ajustes HE onde provar | M. Risco: configurador aberto cobre modelos específicos, não a marca inteira |
| VXE | Mouses Dragonfly R1 e afins, teclado em parte da linha | Plataforma Compx compartilhada com ATK e Madlions, projetos abertos de mouse e de bateria cobrem receptores da família, com mais de uma implementação de receptor no mesmo modelo | Bateria, DPI e taxa onde provar | DPI, taxa e botões onde provar | M depois da família Compx. Risco: receptor trocado muda o protocolo sob o mesmo nome |
| ATK | Mouses A9, X1 e afins; teclados magnéticos Hex80, RS6 e linha Edge e 68; headset | Headset já coberto pela camada de headsets USB em 1. Mouse Compx igual ao VXE. Magnético em família própria mapeada em projetos abertos de teclado analógico | Bateria, DPI, taxa; mapa, atuação e Rapid Trigger nos HE | Onde provar, com leitura de volta nos teclados | M. Risco médio |
| Madlions | Teclados magnéticos MAD60, MAD68, FIRE68, MAG68, Z60 e Z68; mouse em parte da linha | Família HE própria documentada em projeto aberto, atuação por tecla, Rapid Trigger, mapa em camadas e iluminação com gravação persistente, com bloqueio de comandos perigosos de DFU e apagar memória | Mapa, atuação, Rapid Trigger, iluminação, perfis | Os mesmos, nunca comando de DFU, apagar memória ou restaurar fábrica pelo Perin | M. Risco médio, escrita persistente pede leitura de volta sempre |
| Wooting | Teclados magnéticos 60HE, 80HE e afins, referência da categoria, não é marca chinesa | Protocolo de configuração documentado em projetos abertos e SDK analógico aberto da própria marca para ler o curso de cada tecla. É o modelo de comportamento e de tela para a camada magnética inteira: atuação de 0,1 a 4,0 mm por tecla, Rapid Trigger com sensibilidade, modo contínuo, SOCD, DKS e curso ao vivo | Mapa, camadas, atuação por tecla, Rapid Trigger, SOCD, DKS, iluminação, curso ao vivo pelo SDK analógico | Atuação, Rapid Trigger, SOCD, DKS, remapear e iluminação onde o protocolo provar | M. Entra como referência antes das marcas chinesas magnéticas, para a tela nascer certa uma vez e ser reusada |

## Teclados magnéticos Hall effect, a camada em si

Como funciona, em uma frase: cada tecla tem um ímã e um sensor magnético embaixo, então o teclado sabe a profundidade da tecla em milímetros, não só apertado ou solto. Tudo abaixo nasce disso. TMR é sensor magnético de outra tecnologia com o mesmo efeito prático, mas escala e calibração podem diferir e não se assume igualdade.

| Recurso | O que é | Ler | Escrever | Esforço e risco de escrita |
|---|---|---|---|---|
| Ponto de atuação | Profundidade em que a tecla conta como apertada, por tecla ou global, em geral de 0,05 a 3,5 ou 4,0 mm conforme a família, passo de 0,1 mm ou menor | Valor por tecla e global, faixa e passo reais da família | Por tecla e global, com leitura de volta | M. Risco baixo a médio: atuação curta demais gera tecla fantasma e repetição, a tela avisa abaixo de 0,2 mm |
| Rapid Trigger | Depois de apertar, soltar um pouco já reseta e apertar de novo já dispara, sem voltar ao ponto fixo. Sensibilidade de subida e de descida, separadas em parte das famílias, e modo contínuo que mantém até soltar tudo | Ligado ou não, sensibilidade de subida e descida, contínuo, por tecla ou global | Os mesmos | M. Risco médio: sensibilidade curta demais treme entre apertado e solto |
| Zonas mortas | Folga no topo e no fundo do curso para não disparar com vibração ou tecla encostada | Zona de topo e de fundo onde a família expuser | Os mesmos | P depois do Rapid Trigger. Risco baixo |
| SOCD, Snap Tap, Snappy Tappy e Rappy Snappy | O que acontece com teclas opostas apertadas juntas, esquerda e direita: vale a última apertada, vale a mais funda, nenhuma vale, ou a primeira continua. Cada marca dá um nome, Snap Tap é o nome da Razer, Snappy Tappy e Rappy Snappy são da Wooting, SOCD é o nome genérico | Modo e pares de teclas onde a família expuser | Modo e pares, só onde provar | G. Risco alto de consequência, não de aparelho: jogo e torneio já baniram esse recurso, a tela avisa isso antes de ligar e ele nunca vem ligado por padrão |
| DKS, Dynamic Keystroke | Uma tecla faz ações diferentes em profundidades diferentes, apertar leve anda, apertar fundo corre, soltar faz outra coisa. Parentes: Mod Tap, apertar rápido uma ação e segurar outra, e Toggle | Ações por profundidade onde expuser | Os mesmos | G, depois do SOCD. Risco médio, fácil deixar o teclado confuso sem perceber, precisa de voltar ao padrão visível |
| Calibração | O teclado aprende onde é o topo e o fundo de cada tecla, automática em parte das famílias, manual ou por comando em outras. Sem calibração boa, atuação e Rapid Trigger mentem | Estado e, onde houver, curso bruto por tecla | Disparar calibração só onde a família documentar, com instrução na tela de não tocar nas teclas | G. Risco alto: calibração errada ou interrompida deixa tecla morta ou disparando sozinha. Nunca calibrar sem leitura de volta e sem caminho de desfazer provado |
| Curso ao vivo e teste | Mostrar a profundidade de cada tecla em tempo real, como o SDK analógico da Wooting e o teste de curso dos configuradores abertos | Profundidade por tecla, onde o protocolo expuser | Nada, é leitura | M. Sem risco, e é a prova visual de atuação e calibração. Onde não houver curso ao vivo, a tela diz que não há, sem animação inventada |
| Polling e varredura | Taxa de envio ao PC, 1.000 a 8.000 Hz em parte das famílias, fio e receptor têm limites diferentes | Taxa atual e opções reais por conexão | Taxa onde a família permitir trocar | P a M. Risco baixo, 8.000 Hz pesa no processador e nem todo receptor sustenta, a tela diz o limite da conexão atual |
| Mapa, camadas, macros e iluminação | O de sempre de teclado, com cor por tecla em parte das famílias | Mapa, camadas, macros, efeitos e cor por tecla | Os mesmos com leitura de volta | P a M reaproveitando VIA e famílias chinesas. Risco médio onde cor por tecla grava em flash em páginas, escrita interrompida pode deixar cor pela metade |
| Perfis e bateria | Perfis salvos no teclado e, nos sem fio, bateria com previsão aprendida igual ao resto do Perin | Perfil ativo, bateria e carregando onde expuser | Trocar e salvar perfil onde provar | P a M. Risco baixo |
| Analógico como controle | Curso da tecla virando eixo de controle ou MIDI, recurso da Wooting e de projetos abertos de teclado analógico | Curso por tecla | Mapeamento no Perin, sem gravar no teclado | G e fora da primeira rodada magnética. Só leitura de curso primeiro |

Protocolos, sem rodeio:

- **VIA e Vial** cobrem mapa, camadas, macros e iluminação de teclado QMK, e menu personalizado VIA pode expor atuação e Rapid Trigger quando o firmware do fabricante faz isso. Não é padrão: teclado VIA não é automaticamente teclado magnético configurável pelo Perin. Vial serve a definição do próprio teclado, o que ajuda no mapa, e continua sem padrão magnético.
- **WebHID proprietário** é onde a maioria dos magnéticos chineses vive: o configurador da marca roda no navegador e fala HID cru com o teclado, ROYUAN, SparkLink KB2, BY Tech, SONiX e famílias próprias de Madlions, MCHOSE e ATK. No Perin isso vira HID direto no Windows, sem navegador, uma família de cada vez, comportamento aprendido da fonte aberta e do configurador oficial, sem copiar código.
- **Fonte aberta de referência**: configuradores abertos que cobrem dezenas de famílias chinesas com leitura de volta e bloqueio de comando perigoso, configurador aberto só de Attack Shark, configuradores abertos de mouse cobrindo MCHOSE, VXE, ATK, Darmoshark e Attack Shark, projeto aberto de bateria cobrindo receptores dessas marcas, e firmware aberto de teclado magnético, libhmk, que mostra o conjunto completo de recursos, atuação, Rapid Trigger contínuo, SOCD, DKS e calibração automática, com configurador web próprio. Firmware aberto é referência de comportamento, nunca firmware para gravar em teclado de marca pelo Perin.
- **Wooting** é a referência de tela e de comportamento, com SDK analógico aberto para curso ao vivo.
- **Escrita, regra da camada**: ler antes, escrever, ler de volta e mostrar o que o teclado confirmou. Onde não há leitura de volta, como parte dos mouses chineses, a tela diz sem leitura de volta. Comando de DFU, apagar memória, restaurar fábrica e gravar firmware nunca entram, em nenhuma família. Calibração e SOCD são os dois últimos recursos de cada família, nunca os primeiros.

## Marcas, por onda sugerida

### Onda 1: fechar o que já começou e o que a fonte aberta entrega fácil

| Marca | Categorias | Protocolo ou fonte aberta | Ler | Escrever | Esforço | Prioridade |
|---|---|---|---|---|---|---|
| Logitech, completar | Headset G e Astro, webcam Brio e C920, microfone Blue Yeti, caixa e mousepad Powerplay | HeadsetControl e HID++ para headset, UVC para webcam, USB Audio para microfone | Bateria, sidetone, EQ, imagem da webcam, ganho do microfone | Sidetone, EQ, ajustes de imagem, ganho | M | 1, fechada neste corte na 2.6.0: reconhecimento e desenho das quatro famílias, bateria HID++ e genérica, resto desliza para as semanas próprias |
| Sony PlayStation | Controle DualSense, DualSense Edge, DualShock 4, headset INZONE | HID documentado em projetos abertos como DS4Windows e dualsensectl: bateria, gatilhos adaptativos, lightbar, touchpad, giroscópio | Bateria, carregando, botões, analógicos, touchpad, giroscópio, firmware | Vibração, gatilho adaptativo de teste, lightbar, LED de jogador | M | 2 |
| Microsoft Xbox | Controle Xbox One, Series, Elite, Adaptive, headset Xbox | XInput no Windows para o básico, GIP documentado pela Microsoft em 2024 e no driver aberto xone para bateria e LED | Botões, analógicos, gatilhos, bateria grosseira, firmware onde provar | Vibração de teste, LED do guia onde provar | P a M | 3 |
| Nintendo | Pro Controller, Joy-Con, Switch 2 Pro | HID documentado em projetos abertos, bateria e giroscópio | Bateria, botões, analógicos, giroscópio | Vibração de teste, LED de jogador | M | 4 |
| SteelSeries | Mouse Aerox e Rival, teclado Apex, headset Arctis e Nova | libratbag para mouses antigos, rivalcfg, HeadsetControl para Arctis, OpenRGB para iluminação | Bateria, DPI, taxa, sidetone, ChatMix, EQ do headset | DPI, taxa, iluminação, sidetone, EQ | M | 5 |
| Razer | Mouse DeathAdder, Viper, Basilisk, Naga, teclado BlackWidow e Huntsman, headset BlackShark e Kraken, webcam Kiyo, microfone Seiren | OpenRazer, projeto aberto com centenas de modelos: DPI, taxa, iluminação, bateria. HeadsetControl para parte dos headsets. UVC para Kiyo | Bateria, DPI, taxa, perfis, iluminação, firmware | DPI, taxa, iluminação, remapeamento onde OpenRazer provar | M a G | 6 |
| HyperX | Headset Cloud, mouse Pulsefire, teclado Alloy, microfone QuadCast | HeadsetControl para Cloud sem fio, OpenRGB para iluminação, USB Audio para QuadCast | Bateria, sidetone, tempo ocioso, ganho do microfone | Sidetone, iluminação, ganho | M | 7 |
| Corsair | Mouse, teclado K70 e K100, headset Void, HS e Virtuoso, microfone e Elgato é do mesmo grupo | ckb-next e OpenRGB para iluminação, HeadsetControl para Void e parte da linha, protocolo Bragi documentado em projetos abertos | Bateria, DPI, iluminação, sidetone onde provar | Iluminação, DPI onde provar, sidetone | M a G | 8 |

### Onda 2: marcas fortes no Brasil e teclados abertos

| Marca | Categorias | Protocolo ou fonte aberta | Ler | Escrever | Esforço | Prioridade |
|---|---|---|---|---|---|---|
| Redragon | Mouse, teclado, headset, caixa, mousepad RGB | Sem fonte aberta forte, famílias Sinowealth e Holtek aparecem em projetos abertos de iluminação, resto pede mapeamento modelo a modelo | Reconhecimento, bateria onde houver, iluminação onde provar | Só com prova por modelo | G | 9 |
| Havit | Headset, mouse, teclado | Sem fonte aberta forte, reconhecimento e áudio padrão primeiro | Reconhecimento, bateria Bluetooth genérica | Nada sem prova | G | 10 |
| Fantech | Mouse, teclado, headset, controle | Sem fonte aberta forte, mapeamento por família | Reconhecimento, teste ao vivo de controle | Nada sem prova | G | 11 |
| Keychron | Teclado, mouse | QMK e VIA abertos, Launcher web da marca como referência de comportamento | Mapa, camadas, macros, iluminação, bateria onde expuser | Remapear, macros, iluminação | P depois da camada VIA | 12 |
| Akko, MonsGeek, Ajazz, Aula, Royal Kludge, Epomaker, Dareu, Madlions, MCHOSE, VXE, ATK e Wooting | Todos os dispositivos de cada uma, ver camada chinesa completa e seção magnética acima | Famílias ROYUAN, SONiX, SparkLink, BY Tech e Compx, VIA em parte | Ver seção chinesa | Ver seção chinesa | M por marca depois da família | 3A a 3C, encaixe aprovado sem desfazer a ordem, calendário abaixo |
| NuPhy | Teclado mecânico e magnético em parte da linha, mouse em parte | VIA em parte, família HE própria mapeada em projeto aberto de teclado analógico | Mapa, iluminação, bateria, atuação onde provar | Onde provar | M | Depois da Epomaker no calendário |
| Glorious | Mouse Model O e D, teclado GMMK | libratbag para mouses antigos, VIA no GMMK Pro e 2 | DPI, taxa, mapa, iluminação | DPI, remapear, iluminação | P a M | 17 |
| Pulsar, Lamzu, Endgame Gear, Zowie, Vaxee | Mouse competitivo | Configuração por botão e LED em muitos modelos, sem software, reconhecimento honesto | Reconhecimento, bateria onde o receptor expuser | Nada onde não houver software | P | 18 |

### Onda 3: controles de terceiros e áudio

| Marca | Categorias | Protocolo ou fonte aberta | Ler | Escrever | Esforço | Prioridade |
|---|---|---|---|---|---|---|
| GameSir | Controle com e sem fio | XInput e DirectInput, remapeamento no próprio controle em muitos modelos | Teste ao vivo, bateria grosseira | Vibração de teste | P | 19 |
| Gulikit | Controle KingKong e KK3 | XInput, calibração por botão, sem software forte | Teste ao vivo, bateria | Vibração de teste | P | 20 |
| Flydigi | Controle Vader e Apex, mouse, teclado | XInput e DirectInput, software próprio fechado para remapeamento | Teste ao vivo, bateria | Vibração de teste, resto só com prova | M | 21 |
| PowerA, PDP, Nacon, Turtle Beach | Controle licenciado Xbox e PlayStation, headset | XInput e GIP em parte, HeadsetControl para parte dos headsets Turtle Beach e Roccat | Teste ao vivo, bateria, sidetone onde provar | Vibração, sidetone onde provar | M | 22 |
| Audeze | Headset Maxwell e Penrose | HeadsetControl cobre Maxwell com bateria, sidetone, ChatMix e EQ | Bateria, sidetone, ChatMix, EQ | Sidetone, EQ | P depois da camada de headset | 23 |
| JBL Quantum | Headset gamer, caixa | Bluetooth genérico e USB Audio, software fechado para EQ | Bateria Bluetooth, reconhecimento | Nada sem prova | M | 24 |
| EPOS e Sennheiser | Headset, microfone | USB Audio e HID padrão em parte, software fechado | Bateria onde expuser, mudo, ganho | Ganho e mudo padrão | M | 25 |
| Jabra | Headset de trabalho, webcam PanaCast | HeadsetControl cobre parte, UVC para webcam | Bateria, mudo, imagem | Ajustes UVC, mudo | P a M | 26 |
| Elgato | Webcam Facecam, microfone Wave, Stream Deck, luz Key Light | UVC para Facecam, USB Audio para Wave, HID documentado do Stream Deck em projetos abertos, rede local para Key Light | Imagem, ganho, teclas do Stream Deck, brilho da luz | Ajustes de imagem e ganho, imagem nas teclas, brilho e temperatura da luz | M | 27 |
| OBSBOT e Insta360 | Webcam com rastreamento | UVC para imagem e PTZ, rastreamento por software fechado | Imagem, zoom, pan e tilt | Ajustes UVC, presets de posição | M | 28 |
| Rode, Shure, Fifine, Maono | Microfone USB | USB Audio padrão, ganho e mudo, DSP fechado da marca | Nível, ganho, mudo | Ganho, mudo | P | 29 |

### Onda 4: resto do catálogo, por demanda

| Marca | Categorias | Protocolo ou fonte aberta | Ler | Escrever | Esforço | Prioridade |
|---|---|---|---|---|---|---|
| ASUS ROG e TUF | Mouse, teclado, headset, webcam | libratbag cobre parte dos mouses, OpenRGB para iluminação | Bateria, DPI, iluminação | DPI e iluminação onde provar | M | 30 |
| MSI, Gigabyte Aorus, Cooler Master, Thermaltake, NZXT | Mouse, teclado, headset, iluminação | OpenRGB para iluminação, resto fechado | Iluminação, reconhecimento | Iluminação onde provar | M | 31 |
| Roccat | Mouse Kone, teclado Vulcan, headset Elo | libratbag para Kone antigos, HeadsetControl para Elo | DPI, iluminação, bateria do headset | DPI, iluminação | M | 32 |
| Ducky, Leopold, HHKB, Realforce | Teclado | Configuração por DIP e atalho em muitos modelos, OpenRGB em parte dos Ducky | Reconhecimento, iluminação onde provar | Iluminação onde provar | P a M | 33 |
| Scyrox, Ninjutso, WLmouse | Mouse leve competitivo | Plataformas compartilhadas com ATK e VXE em parte, configurador da marca como referência | Bateria, DPI onde provar | Só com prova | M | 34, MCHOSE, VXE e ATK subiram para a camada chinesa |
| DrunkDeer, Zuoya | Teclado HE e com tela | Projetos abertos recentes cobrem famílias HE e tela, parecido com Ajazz | Mapa, atuação, iluminação, tela | Onde provar | M | 35, Dareu e Madlions subiram para a camada chinesa |
| Cherry, Logitech de escritório já coberto, Microsoft de escritório, Dell, HP | Teclado e mouse de escritório, webcam | HID padrão, UVC, bateria Bluetooth genérica | Reconhecimento, bateria | Nada ou ajuste UVC | P | 36 |
| Creative, AverMedia, UGREEN | Webcam, placa de captura, headset | UVC padrão | Imagem e ajustes | Ajustes UVC | P depois da camada UVC | 37 |
| Scuf, Victrix, Hori, Thrustmaster, Logitech G Racing | Controle pro, arcade, volante | XInput e DirectInput, volante com force feedback padrão do Windows | Teste ao vivo, pedais, volante | Vibração e force feedback de teste | M | 38 |
| Valve Steam Controller e Steam Deck como controle | Controle | HID documentado em projetos abertos, giroscópio e trackpad | Bateria, botões, trackpad, giroscópio | Vibração, LED | M | 39 |

## Fora do escopo, por enquanto

- Fone Bluetooth de ouvido, como QCY e JBL de rua: isso é o Sonin, não o Perin. No Perin só bateria genérica se aparecer no PC.
- Caixa de som Bluetooth: idem, Sonin. Caixa USB com iluminação entra só se a marca já estiver na lista.
- Monitor, placa-mãe, RAM e cooler RGB: OpenRGB cobre, mas não é periférico de mesa no sentido do Perin. Só se ele pedir.
- Impressora, scanner e leitor de código: sem sentido aqui.

## Ordem aprovada, com o encaixe chinês e magnético

Ordem aprovada por ele em 2026-12-22, mantida. O encaixe chinês e magnético entra entre o item 3 e o item 4, sem desfazer nada do que já estava aprovado:

1. Camada de headsets USB, fechando Logitech e destravando SteelSeries, HyperX, Corsair, Razer, Audeze, MCHOSE e ATK de uma vez.
2. Sony DualSense e Microsoft Xbox, os dois controles que faltam ao lado do Pro 3.
3. Camada VIA e Vial, destravando Keychron, Akko, Ajazz e centenas de teclados QMK.
   - 3A. Wooting como referência magnética e famílias OEM chinesas de teclado, ROYUAN, SONiX, SparkLink e BY Tech.
   - 3B. Darmoshark e Attack Shark completos, incluindo botões e macros do M3, mouses, teclados magnéticos e headsets onde houver prova, e na sequência Ajazz, Aula, Akko, MonsGeek, Royal Kludge, Epomaker, NuPhy, Dareu e Madlions, todos os dispositivos possíveis de cada uma, com atuação e Rapid Trigger nos magnéticos e SOCD, DKS e calibração por último em cada família.
   - 3C. MCHOSE, VXE e ATK completos, mouse pela família Compx, teclado magnético e headset já vindo do item 1.
4. SteelSeries, Razer, HyperX e Corsair completos, mouse, teclado e headset.
5. Webcam UVC e microfone USB Audio, todas as marcas de uma vez.
6. Redragon, Havit e Fantech, fortes no Brasil mas sem fonte aberta forte, mapeamento por família. O que for família SinoWealth já documentada pode aparecer catalogado antes, sem antecipar a marca inteira.
7. Resto na ordem da tabela, uma marca ou camada por semana pelo calendário abaixo.

Cada marca entra com prévia aprovada quando o visual mudar, desenho fiel ao modelo, três idiomas, auditoria visual e honestidade de catalogado contra testado.

## Calendário semanal, uma marca ou camada por semana

Ritmo definido por ele em 2026-12-22: uma marca por semana a partir de sexta 2026-12-25, todos os dispositivos possíveis de todas as marcas da lista. Nada de código hoje, implementação parada até lá. A data é a sexta de início daquela marca ou camada. Se uma marca grande transbordar a semana, as seguintes deslizam juntas e a ordem não muda, sem pular marca. Camadas genéricas restantes entram junto da semana afim: bateria Bluetooth genérica na semana dos headsets, controles genéricos nas semanas Sony e Microsoft, LampArray na semana da VIA, e revisão final no fechamento.

| Semana | Sexta de início | Marca ou camada | Todos os dispositivos possíveis daquela semana |
|---|---|---|---|
| 1 | 2026-12-25 | Headsets USB genéricos e Logitech completa | Headset de todas as marcas da camada, bateria, sidetone, ChatMix, EQ e LED onde provar; Logitech mouse, teclado e receptor já existentes, headset G e Astro, webcam Brio e C920, microfone Blue Yeti e Powerplay |
| 2 | 2027-01-01 | Sony PlayStation | DualSense, DualSense Edge, DualShock 4 e headset INZONE, fechada neste corte na 2.7.0: catalogado, não testado, leitura, teste ao vivo, lightbar e gatilho sem leitura de volta; prévia gerada aguardando aprovação dele |
| 3 | 2027-01-08 | Microsoft Xbox | Controle Xbox One, Series, Elite e Adaptive e headset Xbox |
| 4 | 2027-01-15 | Camada VIA e Vial | Teclado QMK de qualquer marca com VIA ou Vial, mapa, camadas, macros e iluminação; Keychron catalogada aqui e completa na semana dela |
| 5 | 2027-01-22 | Wooting, referência magnética | 60HE, 80HE e afins, atuação, Rapid Trigger, SOCD, DKS, curso ao vivo e iluminação, tela que as marcas seguintes reusam |
| 6 | 2027-01-29 | Darmoshark completa | Botões e macros do M3 original, outros mouses M3S, M3 Pro, M2, M5, N3, N5, N7 e M9, teclados TOP75, TOP98, K7 e K8, magnéticos KT68 e K7 Max, EC75, numpads K3 e SK16 e headset onde provar |
| 7 | 2027-02-05 | Attack Shark completa | K86 já existente, mouses X3, X11, X6, R1, R5 Ultra, R6 e R11 Ultra, mecânicos X85 e X87, magnéticos X68, R68, R82, R85 e R98 HE e headsets L80, L90 e L50 Pro onde provar |
| 8 | 2027-02-12 | Ajazz | AK820, AK980, AK680 e ALUX, magnéticos AK680 e AK820 HE, mouses AJ139 e afins e headset onde provar |
| 9 | 2027-02-19 | Aula | F75, F87, F99 e NOVA75, magnéticos WIN60, WIN68 e HERO84 HE, mouse e headset onde provar |
| 10 | 2027-02-26 | Akko | Teclado mecânico e com tela, magnético e TMR 5075, MOD007, MOD68 e TAC75 e mouse onde provar |
| 11 | 2027-03-05 | MonsGeek | Teclado mecânico, magnético e TMR FUN60, FUN68, FUN87, M1 V5 e M2 V5 e mouse onde provar |
| 12 | 2027-03-12 | Royal Kludge | Teclado clássico e com tela, magnético RK C61 a C98 HE, M75 HE e X87, mouse e headset onde provar |
| 13 | 2027-03-19 | Epomaker | Teclado mecânico e com tela incluindo F75, magnético HE65, HE75, HE108 e Magcore e mouse onde provar |
| 14 | 2027-03-26 | NuPhy | Teclado mecânico e magnético em parte da linha e mouse onde provar |
| 15 | 2027-04-02 | Dareu | Teclado EK e A, magnético COOL 60 e COOL 68 HE, mouse A950 e A980 e headset onde provar |
| 16 | 2027-04-09 | Madlions | Magnético MAD60, MAD68, FIRE68, MAG68, Z60 e Z68 e mouse onde provar |
| 17 | 2027-04-16 | MCHOSE | Mouse A5, A7, G3, K7 e R7, teclado G75, G87, K87 e K99, magnético Ace 75, headset V9 e X9 e dock |
| 18 | 2027-04-23 | VXE | Mouse Dragonfly R1 e afins e teclado onde provar |
| 19 | 2027-04-30 | ATK | Mouse A9 e X1, teclado magnético Hex80, RS6, Edge e 68 e headset |
| 20 | 2027-05-07 | SteelSeries | Mouse Aerox e Rival, teclado Apex e headset Arctis e Nova |
| 21 | 2027-05-14 | Razer | Mouse DeathAdder, Viper, Basilisk e Naga, teclado BlackWidow e Huntsman magnético, headset BlackShark e Kraken, webcam Kiyo e microfone Seiren |
| 22 | 2027-05-21 | HyperX | Headset Cloud, mouse Pulsefire, teclado Alloy e microfone QuadCast |
| 23 | 2027-05-28 | Corsair | Mouse, teclado K70 e K100 e headset Void, HS e Virtuoso |
| 24 | 2027-06-04 | Webcams UVC | Webcam de todas as marcas da camada, imagem, foco, exposição e PTZ onde houver |
| 25 | 2027-06-11 | Microfones USB Audio | Microfone de todas as marcas da camada, ganho, mudo e monitoramento onde provar |
| 26 | 2027-06-18 | Redragon | Mouse, teclado mecânico e magnético onde provar, headset, caixa e mousepad RGB |
| 27 | 2027-06-25 | Havit | Headset, mouse e teclado |
| 28 | 2027-07-02 | Fantech | Mouse, teclado, headset e controle |
| 29 | 2027-07-09 | Nintendo | Pro Controller, Joy-Con e Switch 2 Pro |
| 30 | 2027-07-16 | Keychron completa | Teclado VIA e magnético em parte da linha e mouse |
| 31 | 2027-07-23 | Glorious | Mouse Model O e D e teclado GMMK |
| 32 | 2027-07-30 | Pulsar, Lamzu, Endgame Gear, Zowie e Vaxee | Mouse competitivo das cinco, reconhecimento honesto onde não há software |
| 33 | 2027-08-06 | GameSir | Controle com e sem fio |
| 34 | 2027-08-13 | Gulikit | Controle KingKong e KK3 |
| 35 | 2027-08-20 | Flydigi | Controle Vader e Apex, mouse e teclado onde provar |
| 36 | 2027-08-27 | PowerA, PDP, Nacon e Turtle Beach | Controle licenciado e headset onde provar |
| 37 | 2027-09-03 | Audeze | Headset Maxwell e Penrose completo |
| 38 | 2027-09-10 | JBL Quantum | Headset gamer e caixa onde provar |
| 39 | 2027-09-17 | EPOS e Sennheiser | Headset e microfone |
| 40 | 2027-09-24 | Jabra | Headset de trabalho e webcam PanaCast |
| 41 | 2027-10-01 | Elgato | Webcam Facecam, microfone Wave, Stream Deck e luz Key Light |
| 42 | 2027-10-08 | OBSBOT e Insta360 | Webcam com rastreamento, imagem e PTZ |
| 43 | 2027-10-15 | Rode, Shure, Fifine e Maono | Microfone USB das quatro |
| 44 | 2027-10-22 | ASUS ROG e TUF | Mouse, teclado, headset e webcam |
| 45 | 2027-10-29 | MSI, Gigabyte Aorus, Cooler Master, Thermaltake e NZXT | Mouse, teclado, headset e iluminação das cinco |
| 46 | 2027-11-05 | Roccat | Mouse Kone, teclado Vulcan e headset Elo |
| 47 | 2027-11-12 | Ducky, Leopold, HHKB e Realforce | Teclado das quatro |
| 48 | 2027-11-19 | Scyrox, Ninjutso e WLmouse | Mouse leve competitivo das três |
| 49 | 2027-11-26 | DrunkDeer e Zuoya | Teclado magnético e com tela das duas |
| 50 | 2027-12-03 | Cherry, Microsoft de escritório, Dell e HP | Teclado, mouse e webcam de escritório |
| 51 | 2027-12-10 | Creative, AverMedia e UGREEN | Webcam, placa de captura e headset |
| 52 | 2027-12-17 | Scuf, Victrix, Hori, Thrustmaster e Logitech G Racing | Controle pro, arcade e volante |
| 53 | 2027-12-24 | Valve | Steam Controller e Steam Deck como controle |
| 54 | 2027-12-31 | Fechamento | Controles genéricos, bateria Bluetooth genérica e LampArray revisados, catalogado contra testado conferido marca a marca |

## Fontes abertas consultadas em 2026-12-22

Comportamento aprendido da fonte, sem copiar código. Projeto aberto não vira promessa: o que ele diz verificado em aparelho é dele, no Perin continua catalogado até prova própria.

- OpenKey, configurador aberto de teclado com dezenas de famílias chinesas e magnéticas: https://github.com/BakulBd/OpenKey
- Shark Deck, configurador aberto de Attack Shark, mouse e teclado magnético: https://github.com/alexandrewillame/shark-deck
- Configurador aberto do mouse Attack Shark X3, escrita sem leitura de volta: https://github.com/upspal/attack-shark-x3-web-driver?ref=bitsexplorer
- OpenMouse, configurador aberto de mouse com MCHOSE, VXE, ATK, Attack Shark e Dareu: https://github.com/OpenMouse-Project/openmouse
- Battery Hub, bateria de receptores MCHOSE, VXE, ATK, Madlions e Dareu: https://github.com/battery-hub/battery-hub
- Configurador nativo aberto de MCHOSE para modelos específicos: https://github.com/mansur54321/mchose-hub-rust
- Bateria de mouse Lamzu, MCHOSE e ATK por HID do fabricante: https://github.com/crian/ampere
- HallJoy, teclado analógico e magnético de Ajazz, Akko, ATK, Attack Shark, Aula, Epomaker e MonsGeek como controle: https://github.com/PashOK7/HallJoy
- Open HE Config, configurador aberto de Royal Kludge magnético: https://github.com/darsaliq00/open-he-config
- k631, protocolo SinoWealth de teclado Redragon documentado: https://github.com/slimani-dev/k631
- OpenDragon, mouse Redragon em projeto aberto: https://github.com/GrbavaCigla/opendragon/
- Guia de teclado Hall effect, atuação, Rapid Trigger e SOCD com números de Wooting e Keychron: https://modreview.net/hall-effect-keyboards/
