//! Três idiomas do Perin: português, inglês e espanhol.
//! A chave é o texto em português; t() devolve no idioma atual.
//! Sem travessões em nenhum idioma.
//!
//! Chave nova entra sempre nos três idiomas na mesma rodada, no
//! bloco marcado no fim de ENTRIES. O teste de paridade abaixo
//! confere duplicidade, texto vazio, travessão, marcadores {}
//! e nome antigo do app em qualquer idioma.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Pt,
    En,
    Es,
}

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    LANG.store(
        match lang {
            Lang::Pt => 0,
            Lang::En => 1,
            Lang::Es => 2,
        },
        Ordering::SeqCst,
    );
}

pub fn lang() -> Lang {
    match LANG.load(Ordering::SeqCst) {
        1 => Lang::En,
        2 => Lang::Es,
        _ => Lang::Pt,
    }
}

/// Idioma do sistema: Windows pela API, resto pela variável LANG.
pub fn system_lang() -> Lang {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        let id = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
        match id {
            0x16 => Lang::Pt,
            0x0a => Lang::Es,
            _ => Lang::En,
        }
    }
    #[cfg(not(windows))]
    {
        let v = std::env::var("LANG").unwrap_or_default().to_lowercase();
        if v.starts_with("pt") {
            Lang::Pt
        } else if v.starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }
}

/// Aplica a preferência salva: system, pt, en ou es.
pub fn apply_preference(pref: &str) {
    set_lang(match pref {
        "pt" => Lang::Pt,
        "en" => Lang::En,
        "es" => Lang::Es,
        _ => system_lang(),
    });
}

pub fn t(pt: &'static str) -> &'static str {
    if lang() == Lang::Pt {
        return pt;
    }
    // Índice montado uma vez: varrer as entradas a cada texto
    // desenhado era trabalho repetido no caminho da tela.
    static INDICE: std::sync::OnceLock<std::collections::HashMap<&'static str, usize>> =
        std::sync::OnceLock::new();
    let indice = INDICE.get_or_init(|| {
        ENTRIES
            .iter()
            .enumerate()
            .map(|(i, (chave, _, _))| (*chave, i))
            .collect()
    });
    match indice.get(pt) {
        Some(&i) => {
            let (_, en, es) = ENTRIES[i];
            if lang() == Lang::En {
                en
            } else {
                es
            }
        }
        None => pt,
    }
}

/// Traduz um modelo com {} e troca os valores em ordem.
pub fn tf(pt: &'static str, valores: &[&str]) -> String {
    let mut out = t(pt).to_string();
    for v in valores {
        out = out.replacen("{}", v, 1);
    }
    out
}

pub const ENTRIES: &[(&str, &str, &str)] = &[
    ("Início", "Home", "Inicio"),
    ("DPI e taxa", "DPI and rate", "DPI y tasa"),
    ("Botões", "Buttons", "Botones"),
    ("Perfis", "Profiles", "Perfiles"),
    ("Ajustes", "Settings", "Ajustes"),
    ("Controle", "Controller", "Control"),
    ("Controle · em breve", "Controller · soon", "Control · pronto"),
    ("Mouse · M3", "Mouse · M3", "Mouse · M3"),
    ("DISPOSITIVOS", "DEVICES", "DISPOSITIVOS"),
    ("periféricos livres", "free peripherals", "periféricos libres"),
    (
        "Sem conta, sem nuvem.\nTudo fica no aparelho.",
        "No account, no cloud.\nEverything stays on the device.",
        "Sin cuenta, sin nube.\nTodo queda en el dispositivo.",
    ),
    ("Apoie no Ko-fi", "Support on Ko-fi", "Apoya en Ko-fi"),
    ("Apoie o projeto", "Support the project", "Apoya el proyecto"),
    (
        "gratuito e aberto; um café ajuda",
        "free and open; a coffee helps",
        "gratis y abierto; un café ayuda",
    ),
    ("Carregando pelo cabo USB-C", "Charging via USB-C cable", "Cargando por cable USB-C"),
    (
        "receptor 2,4 GHz, carregando pelo cabo",
        "2.4 GHz receiver, charging via cable",
        "receptor 2,4 GHz, cargando por cable",
    ),
    ("Carregando", "Charging", "Cargando"),
    (
        "leitura pelo receptor, carga pelo cabo",
        "reading via receiver, charging via cable",
        "lectura por el receptor, carga por cable",
    ),
    ("Receptor 2,4 GHz ligado", "2.4 GHz receiver connected", "Receptor 2,4 GHz conectado"),
    ("receptor 2,4 GHz", "2.4 GHz receiver", "receptor de 2,4 GHz"),
    ("Receptor", "Receiver", "Receptor"),
    ("2,4 GHz, sem fio", "2.4 GHz, wireless", "2,4 GHz, inalámbrico"),
    ("cabo USB-C, carregando", "USB-C cable, charging", "cable USB-C, cargando"),
    ("na bateria, pelo cabo", "on battery, via cable", "con batería, por cable"),
    (
        "Receptor sem ligação, mova o mouse",
        "Receiver not linked, move the mouse",
        "Receptor sin conexión, mueve el mouse",
    ),
    ("receptor sem ligação", "receiver not linked", "receptor sin conexión"),
    ("Dormindo", "Asleep", "Dormido"),
    ("mova o mouse para acordar", "move the mouse to wake it", "mueve el mouse para despertarlo"),
    ("Mouse não encontrado", "Mouse not found", "Mouse no encontrado"),
    ("sem ligação", "not connected", "sin conexión"),
    ("Nenhuma", "None", "Ninguna"),
    ("ligue o receptor ou o cabo", "plug in the receiver or the cable", "conecta el receptor o el cable"),
    ("sem leitura agora", "no reading right now", "sin lectura ahora"),
    ("BATERIA", "BATTERY", "BATERÍA"),
    ("DPI ATUAL", "CURRENT DPI", "DPI ACTUAL"),
    ("TAXA DE RESPOSTA", "POLLING RATE", "TASA DE RESPUESTA"),
    ("CONEXÃO", "CONNECTION", "CONEXIÓN"),
    ("nível {} de 5", "level {} of 5", "nivel {} de 5"),
    ("{} ms entre relatórios", "{} ms between reports", "{} ms entre informes"),
    ("ativo", "active", "activo"),
    ("ativo agora", "active now", "activo ahora"),
    ("vermelho", "red", "rojo"),
    ("azul", "blue", "azul"),
    ("verde", "green", "verde"),
    ("roxo", "purple", "morado"),
    ("amarelo", "yellow", "amarillo"),
    ("Perfil {}", "Profile {}", "Perfil {}"),
    ("Taxa de resposta", "Polling rate", "Tasa de respuesta"),
    (
        "Toque num nível para deixar ativo. O ajuste fino muda o valor do nível selecionado.",
        "Tap a level to make it active. Fine tuning changes the selected level value.",
        "Toca un nivel para activarlo. El ajuste fino cambia el valor del nivel seleccionado.",
    ),
    ("Ajuste fino do nível ativo", "Fine tuning of the active level", "Ajuste fino del nivel activo"),
    ("de 100 a 26.000, em passos de 50", "from 100 to 26,000, in steps of 50", "de 100 a 26.000, en pasos de 50"),
    ("Salvar no mouse", "Save to mouse", "Guardar en el mouse"),
    ("Salvando no mouse…", "Saving to mouse…", "Guardando en el mouse…"),
    ("Clique esquerdo", "Left click", "Clic izquierdo"),
    ("Clique direito", "Right click", "Clic derecho"),
    ("Clique do meio", "Middle click", "Clic central"),
    ("Botão de DPI", "DPI button", "Botón de DPI"),
    ("Lateral frente", "Side front", "Lateral delantero"),
    ("Lateral trás", "Side back", "Lateral trasero"),
    ("Trocar nível de DPI", "Switch DPI level", "Cambiar nivel de DPI"),
    ("Avançar", "Forward", "Avanzar"),
    ("Voltar", "Back", "Volver"),
    ("Esquerdo", "Left", "Izquierdo"),
    ("Direito", "Right", "Derecho"),
    ("Roda", "Wheel", "Rueda"),
    (
        "Nesta versão os botões são só leitura dos padrões. O remapeamento entra depois de confirmar a leitura dos botões no seu M3.",
        "In this version buttons are read only defaults. Remapping comes after confirming button reading on your M3.",
        "En esta versión los botones son solo lectura de los valores de fábrica. La reasignación llega después de confirmar la lectura de botones en tu M3.",
    ),
    (
        "Perfis guardados na memória do mouse. Toque para trocar.",
        "Profiles stored in the mouse memory. Tap to switch.",
        "Perfiles guardados en la memoria del mouse. Toca para cambiar.",
    ),
    ("toque para usar", "tap to use", "toca para usar"),
    ("Exportar perfil", "Export profile", "Exportar perfil"),
    ("Importar perfil", "Import profile", "Importar perfil"),
    ("Trocando de perfil…", "Switching profile…", "Cambiando de perfil…"),
    ("Perfil Perin", "Perin profile", "Perfil Perin"),
    (
        "Esse arquivo não é um perfil do Perin.",
        "That file is not a Perin profile.",
        "Ese archivo no es un perfil de Perin.",
    ),
    (
        "Não consegui gravar o arquivo do perfil.",
        "Could not write the profile file.",
        "No pude guardar el archivo del perfil.",
    ),
    ("Perfil exportado para {}.", "Profile exported to {}.", "Perfil exportado a {}."),
    (
        "Perfil importado. Toque em Salvar no mouse para gravar.",
        "Profile imported. Tap Save to mouse to write it.",
        "Perfil importado. Toca Guardar en el mouse para grabarlo.",
    ),
    ("Distância de levantamento", "Lift off distance", "Distancia de levantamiento"),
    (
        "altura em que o sensor para de rastrear",
        "height where the sensor stops tracking",
        "altura en la que el sensor deja de rastrear",
    ),
    ("Baixa", "Low", "Baja"),
    ("Alta", "High", "Alta"),
    ("Tempo de debounce", "Debounce time", "Tiempo de debounce"),
    (
        "filtro contra clique duplo acidental, de 0 a 20 ms, padrão 8",
        "filter against accidental double clicks, 0 to 20 ms, default 8",
        "filtro contra doble clic accidental, de 0 a 20 ms, estándar 8",
    ),
    ("Aviso de bateria fraca", "Low battery alert", "Aviso de batería baja"),
    (
        "notificação do Windows abaixo de 20%",
        "Windows notification below 20%",
        "notificación de Windows por debajo del 20%",
    ),
    (
        "Iniciar minimizado com o Windows",
        "Start minimized with Windows",
        "Iniciar minimizado con Windows",
    ),
    (
        "direto na bandeja, sem abrir janela",
        "straight to the tray, no window",
        "directo a la bandeja, sin abrir ventana",
    ),
    ("Fechar deixa na bandeja", "Close keeps it in the tray", "Cerrar lo deja en la bandeja"),
    (
        "desligado, fechar encerra o Perin",
        "off, closing quits Perin",
        "apagado, cerrar cierra Perin",
    ),
    ("Atualização", "Update", "Actualización"),
    ("Verificar", "Check", "Verificar"),
    ("verificando…", "checking…", "verificando…"),
    ("Diagnóstico da leitura", "Reading diagnostics", "Diagnóstico de la lectura"),
    ("respostas cruas do receptor", "raw receiver replies", "respuestas crudas del receptor"),
    ("Copiar", "Copy", "Copiar"),
    ("Diagnóstico copiado.", "Diagnostics copied.", "Diagnóstico copiado."),
    (
        "Fechar deixa o Perin na bandeja. Sair de vez: botão direito no ícone, Sair.",
        "Closing keeps Perin in the tray. To quit for good: right click the icon, Quit.",
        "Cerrar deja Perin en la bandeja. Para salir del todo: clic derecho en el icono, Salir.",
    ),
    ("Idioma", "Language", "Idioma"),
    ("Sistema", "System", "Sistema"),
    (
        "segue o idioma do Windows ou o escolhido aqui",
        "follows the Windows language or the one chosen here",
        "sigue el idioma de Windows o el elegido aquí",
    ),
    (
        "Próximo módulo do Perin. Primeiro mapeamos o protocolo com evidência e teste no seu controle, depois a tela entra com prévia aprovada. Nada de comando chutado.",
        "Next Perin module. First we map the protocol with evidence and testing on your controller, then the screen arrives with an approved preview. No guessed commands.",
        "Próximo módulo de Perin. Primero mapeamos el protocolo con evidencia y prueba en tu control, después la pantalla llega con vista previa aprobada. Nada de comandos adivinados.",
    ),
    ("mapeamento do protocolo: em breve", "protocol mapping: soon", "mapeo del protocolo: pronto"),
    ("Abrir", "Open", "Abrir"),
    ("Sair", "Quit", "Salir"),
    ("abrir a janela do Perin", "open the Perin window", "abrir la ventana de Perin"),
    ("Bateria do M3 em {}%. Hora de carregar.", "M3 battery at {}%. Time to charge.", "Batería del M3 en {}%. Hora de cargar."),
    ("Perin · bateria {}%", "Perin · battery {}%", "Perin · batería {}%"),
    ("versão {}", "version {}", "versión {}"),
    (
        "versão {}, a mais nova publicada",
        "version {}, the latest published",
        "versión {}, la más nueva publicada",
    ),
    ("versão {}, a mais nova", "version {}, the latest", "versión {}, la más nueva"),
    (
        "Há a versão {}, mas sem instalador na publicação.",
        "Version {} is out, but with no installer in the release.",
        "Está la versión {}, pero sin instalador en la publicación.",
    ),
    (
        "Instalador da versão {} baixado e aberto. Feche o Perin pela bandeja se ele pedir.",
        "Version {} installer downloaded and opened. Close Perin from the tray if it asks.",
        "Instalador de la versión {} descargado y abierto. Cierra Perin desde la bandeja si lo pide.",
    ),
    (
        "Não consegui baixar o instalador da versão nova.",
        "Could not download the new version installer.",
        "No pude descargar el instalador de la versión nueva.",
    ),
    (
        "Não consegui guardar o instalador baixado.",
        "Could not save the downloaded installer.",
        "No pude guardar el instalador descargado.",
    ),
    (
        "Não consegui ler a resposta do GitHub.",
        "Could not read the GitHub reply.",
        "No pude leer la respuesta de GitHub.",
    ),
    (
        "O download do instalador falhou no meio.",
        "The installer download failed midway.",
        "La descarga del instalador falló a mitad de camino.",
    ),
    (
        "Sem ligação com o GitHub agora. Tente de novo depois.",
        "No connection to GitHub right now. Try again later.",
        "Sin conexión con GitHub ahora. Inténtalo de nuevo después.",
    ),
    ("carga completa", "fully charged", "carga completa"),
    (
        "carregando, 100% em cerca de {}",
        "charging, 100% in about {}",
        "cargando, 100% en unas {}",
    ),
    (
        "carregando, 100% em cerca de {}, aprendendo",
        "charging, 100% in about {}, learning",
        "cargando, 100% en unas {}, aprendiendo",
    ),
    ("cerca de {} h pelo seu uso", "about {} h at your usage", "unas {} h según tu uso"),
    (
        "cerca de {} h, aprendendo seu uso",
        "about {} h, learning your usage",
        "unas {} h, aprendiendo tu uso",
    ),
    (
        "Sensor PAW3395 · {}\nConfiguração salva na memória do mouse.",
        "PAW3395 sensor · {}\nSettings saved in the mouse memory.",
        "Sensor PAW3395 · {}\nConfiguración guardada en la memoria del mouse.",
    ),
    // Mensagens do aparelho, vindas de device.rs.
    (
        "Não achei o M3 ligado. Mova o mouse para acordar, confira o receptor ou ligue o cabo e tente de novo.",
        "Could not find the M3 awake. Move the mouse to wake it, check the receiver or plug the cable and try again.",
        "No encontré el M3 despierto. Mueve el mouse para despertarlo, revisa el receptor o conecta el cable e inténtalo de nuevo.",
    ),
    (
        "Não consegui acessar os aparelhos USB do PC.",
        "Could not access the PC USB devices.",
        "No pude acceder a los dispositivos USB de la PC.",
    ),
    (
        "O receptor não confirmou a gravação do DPI. Mova o mouse e tente de novo.",
        "The receiver did not confirm the DPI write. Move the mouse and try again.",
        "El receptor no confirmó la grabación del DPI. Mueve el mouse e inténtalo de nuevo.",
    ),
    (
        "O DPI foi enviado, mas a taxa não confirmou. Tente salvar de novo.",
        "DPI was sent, but the rate did not confirm. Try saving again.",
        "El DPI se envió, pero la tasa no confirmó. Intenta guardar de nuevo.",
    ),
    (
        "Salvo no mouse e conferido: {} DPI ativo, {} Hz.",
        "Saved to the mouse and verified: {} DPI active, {} Hz.",
        "Guardado en el mouse y verificado: {} DPI activo, {} Hz.",
    ),
    (
        "Enviei pelo receptor, mas a leitura de volta ainda não mostrou os valores novos. Confira na tela inicial em alguns segundos.",
        "Sent via the receiver, but the readback has not shown the new values yet. Check the home screen in a few seconds.",
        "Enviado por el receptor, pero la lectura de vuelta aún no mostró los valores nuevos. Revisa la pantalla de inicio en unos segundos.",
    ),
    (
        "Enviado pelo cabo. O mouse não confirma pelo cabo: confira pela cor do LED do nível ativo.",
        "Sent via cable. The mouse does not confirm over cable: check the active level LED color.",
        "Enviado por cable. El mouse no confirma por cable: revisa el color del LED del nivel activo.",
    ),
    (
        "O cabo não aceitou a gravação. Tire e ponha o cabo e tente de novo.",
        "The cable did not accept the write. Unplug and replug the cable and try again.",
        "El cable no aceptó la grabación. Desconecta y vuelve a conectar el cable e inténtalo de nuevo.",
    ),
    (
        "Não consegui ler o sensor do mouse antes de gravar, então não gravei nada.",
        "Could not read the mouse sensor before writing, so nothing was written.",
        "No pude leer el sensor del mouse antes de grabar, así que no grabé nada.",
    ),
    (
        "O receptor não confirmou os ajustes. Mova o mouse e tente de novo.",
        "The receiver did not confirm the settings. Move the mouse and try again.",
        "El receptor no confirmó los ajustes. Mueve el mouse e inténtalo de nuevo.",
    ),
    (
        "Ajustes salvos no mouse e conferidos.",
        "Settings saved to the mouse and verified.",
        "Ajustes guardados en el mouse y verificados.",
    ),
    (
        "Enviei os ajustes, mas a leitura de volta ainda não mostrou os valores novos.",
        "Settings sent, but the readback has not shown the new values yet.",
        "Ajustes enviados, pero la lectura de vuelta aún no mostró los valores nuevos.",
    ),
    (
        "Pelo cabo eu não consigo ler os interruptores do sensor, e mudar o levantamento sem isso mexeria neles. Ligue pelo receptor para salvar os ajustes.",
        "Over cable I cannot read the sensor switches, and changing lift off without that would disturb them. Connect via the receiver to save settings.",
        "Por cable no puedo leer los interruptores del sensor, y cambiar el levantamiento sin eso los alteraría. Conecta por el receptor para guardar los ajustes.",
    ),
    (
        "Ajustes enviados pelo cabo, sem confirmação do mouse.",
        "Settings sent via cable, with no mouse confirmation.",
        "Ajustes enviados por cable, sin confirmación del mouse.",
    ),
    (
        "O cabo não aceitou os ajustes. Tire e ponha o cabo e tente de novo.",
        "The cable did not accept the settings. Unplug and replug the cable and try again.",
        "El cable no aceptó los ajustes. Desconecta y vuelve a conectar el cable e inténtalo de nuevo.",
    ),
    (
        "O receptor não confirmou a troca de perfil.",
        "The receiver did not confirm the profile switch.",
        "El receptor no confirmó el cambio de perfil.",
    ),
    (
        "Perfil {} ativo no mouse, conferido.",
        "Profile {} active on the mouse, verified.",
        "Perfil {} activo en el mouse, verificado.",
    ),
    (
        "Enviei a troca de perfil, mas a leitura de volta ainda não mostrou o perfil novo.",
        "Profile switch sent, but the readback has not shown the new profile yet.",
        "Cambio de perfil enviado, pero la lectura de vuelta aún no mostró el perfil nuevo.",
    ),
    (
        "Troca de perfil enviada pelo cabo, sem confirmação do mouse.",
        "Profile switch sent via cable, with no mouse confirmation.",
        "Cambio de perfil enviado por cable, sin confirmación del mouse.",
    ),
    (
        "O cabo não aceitou a troca de perfil.",
        "The cable did not accept the profile switch.",
        "El cable no aceptó el cambio de perfil.",
    ),
    // Chaves novas da 2.0 entram aqui, sempre nos três idiomas e
    // com o mesmo texto em português usado na tela, que é a chave.
    (
        "Não consegui salvar as configurações.",
        "Could not save the settings.",
        "No pude guardar la configuración.",
    ),
    (
        "previsão desligada nos Ajustes",
        "forecast off in Settings",
        "previsión desactivada en Ajustes",
    ),
    ("desligada", "disabled", "desactivada"),
    ("Volume mais", "Volume up", "Subir volumen"),
    ("Volume menos", "Volume down", "Bajar volumen"),
    ("Mudo", "Mute", "Silencio"),
    ("Tocar e pausar", "Play and pause", "Reproducir y pausar"),
    ("Próxima faixa", "Next track", "Pista siguiente"),
    ("Faixa anterior", "Previous track", "Pista anterior"),
    ("Macro {}", "Macro {}", "Macro {}"),
    ("Cabo USB ligado", "USB cable connected", "Cable USB conectado"),
    ("Teclado não encontrado", "Keyboard not found", "Teclado no encontrado"),
    (
        "Mouse do Perin, leitura e gravação conferidas no aparelho.",
        "Perin mouse, reading and writing verified on the device.",
        "Mouse de Perin, lectura y grabación verificadas en el dispositivo.",
    ),
    (
        "Leitura primeiro no teclado real antes de gravar.",
        "Read first on the real keyboard before writing.",
        "Primero la lectura en el teclado real antes de grabar.",
    ),
    ("Iluminação do K86", "K86 lighting", "Iluminación del K86"),
    ("Cor por tecla", "Per-key color", "Color por tecla"),
    ("Remapeamento", "Remapping", "Reasignación"),
    ("Macros", "Macros", "Macros"),
    ("Tela TFT", "TFT screen", "Pantalla TFT"),
    ("Mouse · carregando · {}%", "Mouse · charging · {}%", "Mouse · cargando · {}%"),
    ("Mouse · {}%", "Mouse · {}%", "Mouse · {}%"),
    ("Mouse · receptor 2,4 GHz", "Mouse · 2.4 GHz receiver", "Mouse · receptor 2,4 GHz"),
    ("Mouse · cabo USB-C", "Mouse · USB-C cable", "Mouse · cable USB-C"),
    (
        "Mouse · receptor sem ligação",
        "Mouse · receiver not linked",
        "Mouse · receptor sin conexión",
    ),
    ("Mouse · sem ligação", "Mouse · not connected", "Mouse · sin conexión"),
    ("Teclado · cabo USB · {}", "Keyboard · USB cable · {}", "Teclado · cable USB · {}"),
    ("Teclado · cabo USB", "Keyboard · USB cable", "Teclado · cable USB"),
    ("Teclado · sem ligação", "Keyboard · not connected", "Teclado · sin conexión"),
    ("periféricos no PC", "peripherals on your PC", "periféricos en tu PC"),
    (
        "última leitura às {}, valor mantido",
        "last reading at {}, value kept",
        "última lectura a las {}, valor mantenido",
    ),
    ("última leitura às {}", "last reading at {}", "última lectura a las {}"),
    ("sem leitura de bateria ainda", "no battery reading yet", "sin lectura de batería todavía"),
    ("Personalizado", "Custom", "Personalizado"),
    ("Efeito {}", "Effect {}", "Efecto {}"),
    (
        "Teclado não encontrado pelo cabo USB. Ligue o cabo, confira a chave do K86 em modo cabo e leia de novo. Por 2,4 GHz e Bluetooth ele digita normal, mas configurar é pelo cabo.",
        "Keyboard not found over the USB cable. Plug in the cable, check the K86 switch is in cable mode and read again. Over 2.4 GHz and Bluetooth it types normally, but configuring is over the cable.",
        "Teclado no encontrado por el cable USB. Conecta el cable, revisa que el interruptor del K86 esté en modo cable y lee de nuevo. Por 2,4 GHz y Bluetooth escribe normal, pero configurar es por el cable.",
    ),
    ("Ler o teclado de novo", "Read the keyboard again", "Leer el teclado de nuevo"),
    ("Lendo o teclado…", "Reading the keyboard…", "Leyendo el teclado…"),
    ("{} de 3", "{} of 3", "{} de 3"),
    ("sem leitura", "no reading", "sin lectura"),
    ("identificada na leitura", "identified in the reading", "identificada en la lectura"),
    ("só pelo oficial", "only in the official app", "solo en el programa oficial"),
    (
        "{}, brilho {}%, laterais {}.",
        "{}, brightness {}%, side lights {}.",
        "{}, brillo {}%, laterales {}.",
    ),
    ("ligadas", "on", "encendidas"),
    (
        "sem leitura de iluminação ainda",
        "no lighting reading yet",
        "sin lectura de iluminación todavía",
    ),
    ("Bateria", "Battery", "Batería"),
    (
        "última leitura: sem leitura ainda",
        "last reading: no reading yet",
        "última lectura: sin lectura todavía",
    ),
    (
        "última leitura: sem leitura ainda · {} amostras guardadas",
        "last reading: no reading yet · {} samples stored",
        "última lectura: sin lectura todavía · {} muestras guardadas",
    ),
    ("Conexão e modo", "Connection and mode", "Conexión y modo"),
    ("Conexão", "Connection", "Conexión"),
    ("Cabo USB", "USB cable", "Cable USB"),
    ("Família do aparelho", "Device family", "Familia del dispositivo"),
    ("Perfil ativo", "Active profile", "Perfil activo"),
    ("Iluminação atual", "Current lighting", "Iluminación actual"),
    ("Abrir iluminação", "Open lighting", "Abrir iluminación"),
    (
        "Mostrando {}. Imagem e GIF na aba própria.",
        "Showing {}. Image and GIF in their own tab.",
        "Mostrando {}. Imagen y GIF en su propia pestaña.",
    ),
    ("Abrir tela TFT", "Open TFT screen", "Abrir pantalla TFT"),
    (
        "Configuração por cabo USB. Por 2,4 GHz e Bluetooth, o K86 continua digitando normal, mas configurar fica para depois. Firmware só pelo programa oficial.",
        "Configuration over the USB cable. Over 2.4 GHz and Bluetooth, the K86 keeps typing normally, but configuring those modes comes later. Firmware only through the official app.",
        "Configuración por cable USB. Por 2,4 GHz y Bluetooth, el K86 sigue escribiendo normal, pero configurar esos modos queda para después. Firmware solo por el programa oficial.",
    ),
    ("Arco-íris", "Rainbow", "Arcoíris"),
    ("Efeito das teclas", "Key effect", "Efecto de las teclas"),
    (
        "21 efeitos do aparelho, com cor ou arco-íris.",
        "21 device effects, with color or rainbow.",
        "21 efectos del dispositivo, con color o arcoíris.",
    ),
    ("Brilho", "Brightness", "Brillo"),
    ("Velocidade", "Speed", "Velocidad"),
    ("Opção do efeito", "Effect option", "Opción del efecto"),
    ("Salvar iluminação", "Save lighting", "Guardar iluminación"),
    ("Iluminação salva", "Lighting saved", "Iluminación guardada"),
    ("Cor", "Color", "Color"),
    (
        "Cor do efeito e das laterais.",
        "Effect and side light color.",
        "Color del efecto y de los laterales.",
    ),
    ("Laterais", "Side lights", "Laterales"),
    ("{} · brilho {}%", "{} · brightness {}%", "{} · brillo {}%"),
    ("Efeito das laterais", "Side light effect", "Efecto de los laterales"),
    ("Brilho das laterais", "Side light brightness", "Brillo de los laterales"),
    ("Velocidade das laterais", "Side light speed", "Velocidad de los laterales"),
    ("Salvar laterais", "Save side lights", "Guardar laterales"),
    ("Laterais salvas", "Side lights saved", "Laterales guardados"),
    (
        "Salvar grava no teclado e lê de volta para confirmar. Sem confirmação, o Perin avisa em vez de fingir que salvou.",
        "Saving writes to the keyboard and reads back to confirm. With no confirmation, Perin warns you instead of pretending it saved.",
        "Guardar graba en el teclado y lee de vuelta para confirmar. Sin confirmación, Perin avisa en vez de fingir que guardó.",
    ),
    ("Pintar teclas", "Paint keys", "Pintar teclas"),
    (
        "Toque nas teclas para pintar no efeito Personalizado.",
        "Tap the keys to paint them in the Custom effect.",
        "Toca las teclas para pintarlas en el efecto Personalizado.",
    ),
    ("Aplicar", "Apply", "Aplicar"),
    (
        "{} teclas pintadas. Exemplo da prévia: WASD verde-água, setas azuis, Esc vermelho.",
        "{} keys painted. Preview example: WASD teal, arrows blue, Esc red.",
        "{} teclas pintadas. Ejemplo de la vista previa: WASD verde agua, flechas azules, Esc rojo.",
    ),
    ("Aplicar no teclado", "Apply to keyboard", "Aplicar en el teclado"),
    ("Limpar pintura", "Clear painting", "Borrar la pintura"),
    (
        "Aplicar troca a iluminação para o modo Personalizado e grava as cores com leitura de volta. As teclas fora do desenho lido continuam como estão no aparelho.",
        "Applying switches the lighting to Custom mode and writes the colors with a readback. Keys outside the read layout stay as they are on the device.",
        "Aplicar cambia la iluminación al modo Personalizado y graba los colores con lectura de vuelta. Las teclas fuera del dibujo leído quedan como están en el dispositivo.",
    ),
    ("Camada Fn", "Fn layer", "Capa Fn"),
    (
        "Nenhuma tecla alterada nesta camada, pela leitura atual.",
        "No key changed in this layer, by the current reading.",
        "Ninguna tecla cambiada en esta capa, según la lectura actual.",
    ),
    ("e mais {} teclas alteradas", "and {} more changed keys", "y {} teclas cambiadas más"),
    ("Tecla {} faz {} agora.", "Key {} does {} now.", "La tecla {} hace {} ahora."),
    (
        "Escolha a tecla no desenho, depois a função nova.",
        "Choose the key in the drawing, then the new function.",
        "Elige la tecla en el dibujo, después la función nueva.",
    ),
    ("Função nova escolhida: {}", "New function chosen: {}", "Función nueva elegida: {}"),
    (
        "Nenhuma função nova escolhida ainda.",
        "No new function chosen yet.",
        "Ninguna función nueva elegida todavía.",
    ),
    ("Desligar tecla", "Disable key", "Desactivar tecla"),
    ("Teclas alteradas", "Changed keys", "Teclas cambiadas"),
    ("Trocar uma tecla", "Change a key", "Cambiar una tecla"),
    (
        "Escolha a tecla e a função nova antes de aplicar.",
        "Choose the key and the new function before applying.",
        "Elige la tecla y la función nueva antes de aplicar.",
    ),
    ("Importar", "Import", "Importar"),
    (
        "Três perfis salvos no teclado, com camada Fn própria. Trocar o perfil aqui muda o perfil ativo do aparelho e a leitura mostra a matriz dele.",
        "Three profiles stored on the keyboard, each with its own Fn layer. Switching the profile here changes the active profile on the device and the reading shows its matrix.",
        "Tres perfiles guardados en el teclado, cada uno con su capa Fn. Cambiar el perfil aquí cambia el perfil activo del dispositivo y la lectura muestra su matriz.",
    ),
    (
        "Perfil importado e enviado tecla por tecla, com conferência em cada gravação.",
        "Profile imported and sent key by key, with a check on every write.",
        "Perfil importado y enviado tecla por tecla, con verificación en cada grabación.",
    ),
    (
        "Lendo a macro do teclado…",
        "Reading the macro from the keyboard…",
        "Leyendo la macro del teclado…",
    ),
    (
        "Nenhum evento nesta macro ainda. Grave pelo teclado do PC ou monte pelos botões.",
        "No events in this macro yet. Record with the PC keyboard or build it with the buttons.",
        "Ningún evento en esta macro todavía. Graba con el teclado de la PC o móntala con los botones.",
    ),
    ("pressiona", "presses", "presiona"),
    ("solta", "releases", "suelta"),
    ("pausa de {} ms", "pause of {} ms", "pausa de {} ms"),
    ("Macros salvas", "Saved macros", "Macros guardadas"),
    (
        "50 espaços no teclado. Editando a macro {}. Toque num espaço para ler o que está gravado nele.",
        "50 slots on the keyboard. Editing macro {}. Tap a slot to read what is stored in it.",
        "50 espacios en el teclado. Editando la macro {}. Toca un espacio para leer lo que está grabado en él.",
    ),
    ("Repetições", "Repeats", "Repeticiones"),
    ("Nova macro", "New macro", "Nueva macro"),
    (
        "Gravar do teclado, editar eventos e ajustar as pausas entre eles.",
        "Record from the keyboard, edit events and adjust the pauses between them.",
        "Grabar desde el teclado, editar eventos y ajustar las pausas entre ellos.",
    ),
    ("Parar gravação", "Stop recording", "Detener la grabación"),
    ("Gravar macro", "Record macro", "Grabar macro"),
    (
        "Gravando: digite no teclado do PC e toque em Parar gravação.",
        "Recording: type on the PC keyboard and tap Stop recording.",
        "Grabando: escribe en el teclado de la PC y toca Detener la grabación.",
    ),
    (
        "Gravação parada. Salve a macro no teclado.",
        "Recording stopped. Save the macro to the keyboard.",
        "Grabación detenida. Guarda la macro en el teclado.",
    ),
    ("Apagar último evento", "Delete last event", "Borrar el último evento"),
    ("Limpar eventos", "Clear events", "Borrar eventos"),
    ("Montar pelos botões", "Build with the buttons", "Montar con los botones"),
    ("Salvar macro no teclado", "Save macro to keyboard", "Guardar macro en el teclado"),
    ("Ligar a uma tecla", "Bind to a key", "Asignar a una tecla"),
    (
        "Escolha a tecla no desenho e aplique para ligar a macro.",
        "Choose the key in the drawing and apply to bind the macro.",
        "Elige la tecla en el dibujo y aplica para asignar la macro.",
    ),
    ("K86 · {} · USB", "K86 · {} · USB", "K86 · {} · USB"),
    (
        "Prévia da telinha com o relógio do PC.",
        "Preview of the little screen with the PC clock.",
        "Vista previa de la pantallita con el reloj de la PC.",
    ),
    ("Imagem e GIF", "Image and GIF", "Imagen y GIF"),
    (
        "Enviar PNG, GIF animado ou BMP para a telinha, sincronizar o relógio ou mostrar uso de CPU, memória, disco e rede.",
        "Send a PNG, animated GIF or BMP to the little screen, sync the clock or show CPU, memory, disk and network usage.",
        "Enviar un PNG, un GIF animado o un BMP a la pantallita, sincronizar el reloj o mostrar el uso de CPU, memoria, disco y red.",
    ),
    ("Enviar imagem", "Send image", "Enviar imagen"),
    ("Enviar GIF", "Send GIF", "Enviar GIF"),
    ("Sincronizar relógio", "Sync clock", "Sincronizar el reloj"),
    ("Estatísticas do PC", "PC stats", "Estadísticas de la PC"),
    (
        "Medindo o PC e enviando para a tela…",
        "Measuring the PC and sending it to the screen…",
        "Midiendo la PC y enviándolo a la pantalla…",
    ),
    ("Apagar imagem", "Erase image", "Borrar la imagen"),
    ("Mostrar na tela", "On screen", "En la pantalla"),
    ("Ligadas", "On", "Encendidas"),
    ("Desligadas", "Off", "Apagadas"),
    (
        "A imagem é cortada no centro e reduzida para 240 por 135, o tamanho da tela. JPG ainda não entra: converta para PNG ou GIF antes de enviar.",
        "The image is center cropped and scaled down to 240 by 135, the screen size. JPG is not supported yet: convert it to PNG, GIF or BMP before sending.",
        "La imagen se recorta en el centro y se reduce a 240 por 135, el tamaño de la pantalla. JPG todavía no entra: conviértelo a PNG, GIF o BMP antes de enviarlo.",
    ),
    ("Imagem", "Image", "Imagen"),
    (
        "Não consegui converter essa imagem. Envie PNG, GIF ou BMP; JPG ainda não entra.",
        "Could not convert that image. Send a PNG, GIF or BMP; JPG is not supported yet.",
        "No pude convertir esa imagen. Envía un PNG, un GIF o un BMP; JPG todavía no entra.",
    ),
    (
        "Enviar imagem é pelo seletor de arquivos do Windows.",
        "Sending an image uses the Windows file picker.",
        "Enviar una imagen es por el selector de archivos de Windows.",
    ),
    ("Firmware do M3", "M3 firmware", "Firmware del M3"),
    (
        "Sem firmware oficial do M3 original para baixar nem protocolo de gravação conhecido. Nada de atualizar firmware com chute: a página oficial da Darmoshark fica aqui.",
        "No official firmware for the original M3 to download and no known flashing protocol. No guessing at firmware updates: the official Darmoshark page is here.",
        "Sin firmware oficial del M3 original para descargar ni protocolo de grabación conocido. Nada de actualizar el firmware adivinando: la página oficial de Darmoshark está aquí.",
    ),
    ("Página oficial da Darmoshark", "Official Darmoshark page", "Página oficial de Darmoshark"),
    (
        "Bluetooth {} min · 2,4 GHz {} min",
        "Bluetooth {} min · 2.4 GHz {} min",
        "Bluetooth {} min · 2,4 GHz {} min",
    ),
    ("Anti-ghosting", "Anti-ghosting", "Anti-ghosting"),
    ("Troca WASD", "WASD swap", "Intercambio WASD"),
    ("Rapid trigger", "Rapid trigger", "Rapid trigger"),
    ("Baixo consumo", "Low power", "Bajo consumo"),
    ("ligado", "on", "encendido"),
    ("desligado", "off", "apagado"),
    ("Teclado", "Keyboard", "Teclado"),
    ("Sono automático", "Auto sleep", "Reposo automático"),
    (
        "Previsão aprendida do seu uso, igual ao mouse. Aparelho com dock, como o controle, tem escolha própria de usar com dock ou não.",
        "Forecast learned from your usage, just like the mouse. A device with a dock, like the controller, has its own choice of using the dock or not.",
        "Previsión aprendida de tu uso, igual que en el mouse. Un dispositivo con dock, como el control, tiene su propia elección de usarlo con dock o no.",
    ),
    ("Previsão ligada", "Forecast on", "Previsión encendida"),
    ("Aviso em {}%", "Alert at {}%", "Aviso en {}%"),
    ("Debounce do teclado", "Keyboard debounce", "Debounce del teclado"),
    (
        "tempo de debounce lido do K86, em milissegundos",
        "debounce time read from the K86, in milliseconds",
        "tiempo de debounce leído del K86, en milisegundos",
    ),
    ("Salvar", "Save", "Guardar"),
    ("5 min", "5 min", "5 min"),
    ("10 min", "10 min", "10 min"),
    ("30 min", "30 min", "30 min"),
    (
        "notificação do Windows abaixo do limite",
        "Windows notification below the limit",
        "notificación de Windows por debajo del límite",
    ),
    ("Limite do aviso", "Alert limit", "Límite del aviso"),
    ("Previsão de bateria aprendida", "Learned battery forecast", "Previsión de batería aprendida"),
    (
        "tempo até acabar e até 100% pelo seu uso real",
        "time to empty and to 100% from your real usage",
        "tiempo hasta acabarse y hasta el 100% según tu uso real",
    ),
    (
        "Início com o Windows ligado e conferido.",
        "Start with Windows on and verified.",
        "Inicio con Windows encendido y verificado.",
    ),
    (
        "Início com o Windows desligado e conferido.",
        "Start with Windows off and verified.",
        "Inicio con Windows apagado y verificado.",
    ),
    ("Bateria na bandeja", "Battery in the tray", "Batería en la bandeja"),
    (
        "Ícone circular com o percentual, cor pelo nível e o aparelho no centro. Todas mostra um ícone por aparelho conectado.",
        "Round icon with the percentage, color by level and the device in the center. All shows one icon per connected device.",
        "Icono circular con el porcentaje, color según el nivel y el dispositivo en el centro. Todas muestra un icono por dispositivo conectado.",
    ),
    (
        "respostas cruas dos aparelhos",
        "raw replies from the devices",
        "respuestas crudas de los dispositivos",
    ),
    (
        "Sem leitura dos tempos de sono ainda. Leia o teclado de novo antes de salvar.",
        "No reading of the sleep times yet. Read the keyboard again before saving.",
        "Sin lectura de los tiempos de reposo todavía. Lee el teclado de nuevo antes de guardar.",
    ),
    ("Dock de carregamento", "Charging dock", "Dock de carga"),
    (
        "Com dock, a previsão de bateria não faz sentido: só percentual e carregando. Sem dock, previsão aprendida normal, de descarga e de carga até 100%.",
        "With a dock, a battery forecast makes no sense: just the percentage and charging. Without a dock, the normal learned forecast, for discharge and for charging to 100%.",
        "Con dock, la previsión de batería no tiene sentido: solo el porcentaje y cargando. Sin dock, la previsión aprendida normal, de descarga y de carga hasta el 100%.",
    ),
    ("Uso o controle com dock", "I use the controller with a dock", "Uso el control con dock"),
    (
        "ligado, sem previsão; desligado, previsão aprendida",
        "on, no forecast; off, learned forecast",
        "encendido, sin previsión; apagado, previsión aprendida",
    ),
    (
        "Não achei o executável instalado do Perin para o início com o Windows.",
        "Could not find the installed Perin executable for starting with Windows.",
        "No encontré el ejecutable instalado de Perin para el inicio con Windows.",
    ),
    (
        "Início com o Windows conferido: {}",
        "Start with Windows verified: {}",
        "Inicio con Windows verificado: {}",
    ),
    (
        "Configuração ilegível: início com o Windows não foi alterado.",
        "Unreadable settings: start with Windows was left unchanged.",
        "Configuración ilegible: el inicio con Windows no se cambió.",
    ),
    (" · última leitura às {}", " · last reading at {}", " · última lectura a las {}"),
    (
        "Perin · Darmoshark M3 · {}% · {}{}",
        "Perin · Darmoshark M3 · {}% · {}{}",
        "Perin · Darmoshark M3 · {}% · {}{}",
    ),
    (
        "Perin · Darmoshark M3 · sem leitura de bateria",
        "Perin · Darmoshark M3 · no battery reading",
        "Perin · Darmoshark M3 · sin lectura de batería",
    ),
    (
        "Perin · Attack Shark K86 · sem ligação",
        "Perin · Attack Shark K86 · not connected",
        "Perin · Attack Shark K86 · sin conexión",
    ),
    (
        "Perin · 8BitDo Pro 3 · em breve · com dock, sem previsão",
        "Perin · 8BitDo Pro 3 · soon · with dock, no forecast",
        "Perin · 8BitDo Pro 3 · pronto · con dock, sin previsión",
    ),
    (
        "Perin · 8BitDo Pro 3 · em breve",
        "Perin · 8BitDo Pro 3 · soon",
        "Perin · 8BitDo Pro 3 · pronto",
    ),
    (
        "Perin · nenhum aparelho conectado",
        "Perin · no device connected",
        "Perin · ningún dispositivo conectado",
    ),
    (
        "Não consegui criar o ícone da bandeja. Fechar pode esconder o Perin sem saída visível.",
        "Could not create the tray icon. Closing may hide Perin with no visible way out.",
        "No pude crear el icono de la bandeja. Cerrar puede esconder Perin sin una salida visible.",
    ),
    // Indiretas do main.rs: abas do menu, avisos do
    // kb_send, rótulo da tela TFT e chips da bandeja,
    // que chegam ao t() por variável.
    ("Visão geral", "Overview", "Vista general"),
    ("Iluminação", "Lighting", "Iluminación"),
    ("Salvando a iluminação…", "Saving the lighting…", "Guardando la iluminación…"),
    ("Salvando as laterais…", "Saving the side lights…", "Guardando los laterales…"),
    (
        "Aplicando as cores por tecla…",
        "Applying the per-key colors…",
        "Aplicando los colores por tecla…",
    ),
    (
        "Trocando o perfil do teclado…",
        "Switching the keyboard profile…",
        "Cambiando el perfil del teclado…",
    ),
    (
        "Gravando a tecla no teclado…",
        "Writing the key to the keyboard…",
        "Grabando la tecla en el teclado…",
    ),
    (
        "Salvando a macro no teclado…",
        "Saving the macro to the keyboard…",
        "Guardando la macro en el teclado…",
    ),
    (
        "Sincronizando o relógio da tela…",
        "Syncing the screen clock…",
        "Sincronizando el reloj de la pantalla…",
    ),
    (
        "Apagando a imagem da tela…",
        "Erasing the screen image…",
        "Borrando la imagen de la pantalla…",
    ),
    (
        "Enviando para a tela do teclado…",
        "Sending to the keyboard screen…",
        "Enviando a la pantalla del teclado…",
    ),
    (
        "Salvando o debounce do teclado…",
        "Saving the keyboard debounce…",
        "Guardando el debounce del teclado…",
    ),
    ("Salvando o sono automático…", "Saving auto sleep…", "Guardando el reposo automático…"),
    ("relógio e bateria", "clock and battery", "reloj y batería"),
    ("estatísticas do PC", "PC stats", "estadísticas de la PC"),
    ("imagem apagada", "image erased", "imagen borrada"),
    ("GIF", "GIF", "GIF"),
    ("imagem", "image", "imagen"),
    ("Todas as baterias", "All batteries", "Todas las baterías"),
    ("Um aparelho só", "One device only", "Un solo dispositivo"),
    ("Mouse", "Mouse", "Mouse"),
    // Bateria do K86 pelo receptor e estatísticas com
    // temperatura, rodada 2.0.1.
    (
        "Teclado dormindo ou desligado no receptor. Acorde ele para ler a bateria.",
        "Keyboard asleep or off on the receiver. Wake it to read the battery.",
        "Teclado dormido o apagado en el receptor. Despiértalo para leer la batería.",
    ),
    (
        "Sem leitura ainda. A bateria vem pelo receptor 2,4 GHz, confira se ele está no USB e o teclado em 2,4 GHz.",
        "No reading yet. Battery comes through the 2.4 GHz receiver, check it is in USB and the keyboard is in 2.4 GHz mode.",
        "Sin lectura todavía. La batería viene por el receptor de 2,4 GHz, revisa que esté en el USB y el teclado en modo 2,4 GHz.",
    ),
    (
        "última leitura às {} pelo receptor 2,4 GHz",
        "last reading at {} through the 2.4 GHz receiver",
        "última lectura a las {} por el receptor de 2,4 GHz",
    ),
    ("Receptor 2,4 GHz", "2.4 GHz receiver", "Receptor de 2,4 GHz"),
    (
        "Perin · Attack Shark K86 · {}% · {}{}",
        "Perin · Attack Shark K86 · {}% · {}{}",
        "Perin · Attack Shark K86 · {}% · {}{}",
    ),
    (
        "Perin · Attack Shark K86 · dormindo ou desligado",
        "Perin · Attack Shark K86 · asleep or off",
        "Perin · Attack Shark K86 · dormido o apagado",
    ),
    (
        "Perin · Attack Shark K86 · cabo USB · sem leitura de bateria ainda",
        "Perin · Attack Shark K86 · USB cable · no battery reading yet",
        "Perin · Attack Shark K86 · cable USB · sin lectura de batería todavía",
    ),
    (
        "Enviar PNG, GIF animado ou BMP para a telinha, sincronizar o relógio ou mostrar uso e temperatura da CPU, memória, disco e rede, atualizando a cada 1 segundo.",
        "Send a PNG, animated GIF or BMP to the little screen, sync the clock or show CPU use and temperature, memory, disk and network, updating every 1 second.",
        "Enviar PNG, GIF animado o BMP a la pantallita, sincronizar el reloj o mostrar uso y temperatura de la CPU, memoria, disco y red, actualizando cada 1 segundo.",
    ),
    ("Parar estatísticas", "Stop stats", "Parar estadísticas"),
    (
        "Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório.",
        "Stats on, sending every 1 second through the USB cable. Only the sending is confirmed, with no reading back. Leave the keyboard screen on the information page with the rotary knob.",
        "Estadísticas activadas, enviando cada 1 segundo por el cable USB. Solo se confirma el envío, sin lectura de vuelta. Deja la pantalla del teclado en la página de información con el botón giratorio.",
    ),
    ("Estatísticas paradas.", "Stats stopped.", "Estadísticas paradas."),
    (
        "Temperatura da CPU entra no painel nativo de estatísticas. Temperatura da GPU não tem campo nesse painel, e desenhar painel próprio a cada poucos segundos regravaria a memória da tela, então ela fica fora para não desgastar o teclado.",
        "CPU temperature goes into the native stats panel. GPU temperature has no field in that panel, and drawing a custom panel every few seconds would rewrite the screen memory, so it stays out to avoid wearing the keyboard.",
        "La temperatura de la CPU entra en el panel nativo de estadísticas. La temperatura de la GPU no tiene campo en ese panel, y dibujar un panel propio cada pocos segundos regrabaría la memoria de la pantalla, así que queda fuera para no desgastar el teclado.",
    ),
    // Receptor do K86, aviso por aparelho e bandeja por
    // interruptor, rodada 2.0.1.
    ("cabo USB", "USB cable", "cable USB"),
    ("Teclado · {} · {}", "Keyboard · {} · {}", "Teclado · {} · {}"),
    ("Teclado · {}", "Keyboard · {}", "Teclado · {}"),
    (
        "Teclado · receptor 2,4 GHz",
        "Keyboard · 2.4 GHz receiver",
        "Teclado · receptor de 2,4 GHz",
    ),
    (
        "Teclado não encontrado pelo cabo nem pelo receptor. Ligue o cabo, ou confira o receptor no USB e a chave do K86 em 2,4 GHz, acorde com uma tecla e leia de novo. Pelo receptor entram leitura, iluminação, sono e relógio da tela; perfil, remapeamento, macros, cor por tecla e imagem da tela são pelo cabo.",
        "Keyboard not found by cable or receiver. Plug the cable, or check the receiver in USB and the K86 switch in 2.4 GHz mode, wake it with a key and read again. Through the receiver: reading, lighting, sleep and screen clock; profile, remapping, macros, per-key color and screen image are by cable.",
        "Teclado no encontrado por cable ni por receptor. Conecta el cable, o revisa el receptor en el USB y la llave del K86 en 2,4 GHz, despiértalo con una tecla y lee de nuevo. Por el receptor: lectura, iluminación, reposo y reloj de la pantalla; perfil, remapeo, macros, color por tecla e imagen de la pantalla son por cable.",
    ),
    (
        "Pelo receptor 2,4 GHz: leitura, iluminação principal, sono e relógio da tela. Perfil, iluminação lateral, debounce, remapeamento, macros, cor por tecla, estatísticas e imagem da tela são pelo cabo USB.",
        "Through the 2.4 GHz receiver: reading, main lighting, sleep and screen clock. Profile, side lighting, debounce, remapping, macros, per-key color, stats and screen image are by USB cable.",
        "Por el receptor de 2,4 GHz: lectura, iluminación principal, reposo y reloj de la pantalla. Perfil, iluminación lateral, debounce, remapeo, macros, color por tecla, estadísticas e imagen de la pantalla son por cable USB.",
    ),
    ("Todas", "All", "Todas"),
    ("8BitDo Pro 3 · em breve", "8BitDo Pro 3 · soon", "8BitDo Pro 3 · pronto"),
    (
        "Ícone circular com o percentual, cor pelo nível e o aparelho no centro. Um interruptor por aparelho; o ícone do Perin fica sempre na bandeja para abrir e sair.",
        "Round icon with the percentage, color by level and the device in the center. One switch per device; the Perin icon always stays in the tray to open and quit.",
        "Icono circular con el porcentaje, color por nivel y el dispositivo en el centro. Un interruptor por dispositivo; el icono de Perin queda siempre en la bandeja para abrir y salir.",
    ),
    // Correção urgente 2.0.4: troca de transporte ao vivo,
    // estatísticas da tela e envio de imagem sem travar.
    ("Mouse · {} · {}%", "Mouse · {} · {}%", "Mouse · {} · {}%"),
    (
        "Mouse · {} · carregando · {}%",
        "Mouse · {} · charging · {}%",
        "Mouse · {} · cargando · {}%",
    ),
    ("cabo USB-C", "USB-C cable", "cable USB-C"),
    (
        "receptor 2,4 GHz, carregando",
        "2.4 GHz receiver, charging",
        "receptor de 2,4 GHz, cargando",
    ),
    (
        "Perin · Darmoshark M3 · {} · {}% · {}{}",
        "Perin · Darmoshark M3 · {} · {}% · {}{}",
        "Perin · Darmoshark M3 · {} · {}% · {}{}",
    ),
    (
        "Perin · Attack Shark K86 · {} · {}% · {}{}",
        "Perin · Attack Shark K86 · {} · {}% · {}{}",
        "Perin · Attack Shark K86 · {} · {}% · {}{}",
    ),
    (
        "Estatísticas paradas: pelo receptor 2,4 GHz elas não entram, só pelo cabo USB.",
        "Stats stopped: they do not go through the 2.4 GHz receiver, only through the USB cable.",
        "Estadísticas paradas: por el receptor de 2,4 GHz no entran, solo por el cable USB.",
    ),
    (
        "Enviando para a tela do teclado: {}%",
        "Sending to the keyboard screen: {}%",
        "Enviando a la pantalla del teclado: {}%",
    ),
    ("Preparando a imagem…", "Preparing the image…", "Preparando la imagen…"),
    ("Cancelar envio", "Cancel sending", "Cancelar envío"),
    ("Cancelando o envio…", "Cancelling the sending…", "Cancelando el envío…"),
    (
        "Já há um envio de imagem em andamento. Cancele ou espere terminar.",
        "An image sending is already in progress. Cancel it or wait for it to finish.",
        "Ya hay un envío de imagen en curso. Cancélalo o espera a que termine.",
    ),
    (
        "Envio cancelado. Nenhuma imagem foi enviada.",
        "Sending cancelled. No image was sent.",
        "Envío cancelado. No se envió ninguna imagen.",
    ),
    (
        "O seletor de arquivos não abriu ou foi cancelado. Nenhuma imagem foi enviada.",
        "The file picker did not open or was cancelled. No image was sent.",
        "El selector de archivos no se abrió o fue cancelado. No se envió ninguna imagen.",
    ),
    (
        "Não consegui converter essa imagem: {}. Envie PNG, GIF ou BMP; JPG ainda não entra.",
        "Could not convert that image: {}. Send PNG, GIF or BMP; JPG is not supported yet.",
        "No pude convertir esa imagen: {}. Envía PNG, GIF o BMP; JPG todavía no entra.",
    ),
    // Estatísticas a cada 1 segundo com aviso honesto da
    // YC3121 e carregando do K86 inferido pelo cabo, 2.0.6.
    (
        "Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Neste modelo YC3121 o programa original não oferece estatísticas, então pode não aparecer na tela. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório.",
        "Stats on, sending every 1 second through the USB cable. On this YC3121 model the original program does not offer stats, so they may not show on the screen. Only the sending is confirmed, with no reading back. Leave the keyboard screen on the information page with the rotary knob.",
        "Estadísticas activadas, enviando cada 1 segundo por el cable USB. En este modelo YC3121 el programa original no ofrece estadísticas, así que puede no aparecer en la pantalla. Solo se confirma el envío, sin lectura de vuelta. Deja la pantalla del teclado en la página de información con el botón giratorio.",
    ),
    (
        "Neste modelo YC3121 o programa original não oferece estatísticas do PC, então o envio pode não aparecer na tela. Se for testar, deixe a tela do teclado na página de informações pelo botão giratório.",
        "On this YC3121 model the original program does not offer PC stats, so the sending may not show on the screen. If you test it, leave the keyboard screen on the information page with the rotary knob.",
        "En este modelo YC3121 el programa original no ofrece estadísticas de la PC, así que el envío puede no aparecer en la pantalla. Si lo pruebas, deja la pantalla del teclado en la página de información con el botón giratorio.",
    ),
    (
        "Neste modelo YC3121 não há como fazer a leitura de estatísticas do PC na tela do teclado, então esta opção fica desativada.",
        "On this YC3121 model there is no way to read PC stats on the keyboard screen, so this option stays disabled.",
        "En este modelo YC3121 no hay forma de leer las estadísticas de la PC en la pantalla del teclado, así que esta opción queda desactivada.",
    ),
    ("Indisponível neste modelo", "Unavailable on this model", "No disponible en este modelo"),
    ("Teclado · carregando", "Keyboard · charging", "Teclado · cargando"),
    (
        "Perin · Attack Shark K86 · carregando pelo cabo · sem leitura de bateria ainda",
        "Perin · Attack Shark K86 · charging via cable · no battery reading yet",
        "Perin · Attack Shark K86 · cargando por cable · sin lectura de batería todavía",
    ),
    ("Carregando pelo cabo USB", "Charging via USB cable", "Cargando por cable USB"),
    ("No cabo USB, carga completa", "On the USB cable, fully charged", "En el cable USB, carga completa"),
    ("No cabo USB", "On the USB cable", "En el cable USB"),
    ("Teclado · carregando · {}%", "Keyboard · charging · {}%", "Teclado · cargando · {}%"),
    ("Teclado · cabo USB · {}%", "Keyboard · USB cable · {}%", "Teclado · cable USB · {}%"),
    ("Teclado · no cabo USB", "Keyboard · on the USB cable", "Teclado · en el cable USB"),
    ("Cabo USB, carregando", "USB cable, charging", "Cable USB, cargando"),
    ("cabo USB, carregando", "USB cable, charging", "cable USB, cargando"),
    ("cabo USB, carga completa", "USB cable, fully charged", "cable USB, carga completa"),
    ("Cabo USB, carga completa", "USB cable, fully charged", "Cable USB, carga completa"),
    (
        "Carregando inferido pela presença do cabo USB. O percentual é o da última leitura pelo receptor 2,4 GHz.",
        "Charging inferred from the USB cable being present. The percentage is from the last reading through the 2.4 GHz receiver.",
        "Cargando inferido por la presencia del cable USB. El porcentaje es el de la última lectura por el receptor de 2,4 GHz.",
    ),
    (
        "No cabo USB, sem leitura de bateria ainda. O percentual vem pelo receptor 2,4 GHz.",
        "On the USB cable, no battery reading yet. The percentage comes through the 2.4 GHz receiver.",
        "En el cable USB, sin lectura de batería todavía. El porcentaje viene por el receptor de 2,4 GHz.",
    ),
    (
        "Perin · Attack Shark K86 · no cabo USB · sem leitura de bateria ainda",
        "Perin · Attack Shark K86 · on the USB cable · no battery reading yet",
        "Perin · Attack Shark K86 · en el cable USB · sin lectura de batería todavía",
    ),
    // Controle 8BitDo Pro 3, fase 1 só leitura, 2.2.0.
    ("cabo USB, modo D", "USB cable, D mode", "cable USB, modo D"),
    ("Bluetooth, modo D", "Bluetooth, D mode", "Bluetooth, modo D"),
    ("modo D", "D mode", "modo D"),
    ("receptor 2,4 GHz, XInput", "2.4 GHz receiver, XInput", "receptor de 2,4 GHz, XInput"),
    ("receptor ocioso", "idle receiver", "receptor inactivo"),
    ("só telemetria enumerada", "only telemetry enumerated", "solo telemetría enumerada"),
    ("bateria vazia, pelo XInput", "battery empty, via XInput", "batería vacía, por XInput"),
    ("bateria baixa, pelo XInput", "battery low, via XInput", "batería baja, por XInput"),
    ("bateria média, pelo XInput", "battery medium, via XInput", "batería media, por XInput"),
    ("bateria cheia, pelo XInput", "battery full, via XInput", "batería llena, por XInput"),
    ("com fio, pelo XInput", "wired, via XInput", "con cable, por XInput"),
    (
        "bateria sem nível, pelo XInput",
        "battery with no level, via XInput",
        "batería sin nivel, por XInput",
    ),
    ("com dock, sem previsão", "with dock, no forecast", "con dock, sin previsión"),
    ("carregando · {}% · {}", "charging · {}% · {}", "cargando · {}% · {}"),
    ("{}% · {}", "{}% · {}", "{}% · {}"),
    (
        "sem leitura de bateria agora",
        "no battery reading right now",
        "sin lectura de batería ahora",
    ),
    (
        "Controle · {} · carregando · {}%",
        "Controller · {} · charging · {}%",
        "Control · {} · cargando · {}%",
    ),
    ("Controle · {} · {}%", "Controller · {} · {}%", "Control · {} · {}%"),
    ("Controle · {}", "Controller · {}", "Control · {}"),
    (
        "Controle · receptor ocioso, dormindo ou no dock",
        "Controller · idle receiver, asleep or on the dock",
        "Control · receptor inactivo, dormido o en el dock",
    ),
    (
        "Controle · receptor ligado, controle dormindo",
        "Controller · receiver on, controller asleep",
        "Control · receptor encendido, control dormido",
    ),
    (
        "Controle · só telemetria enumerada",
        "Controller · only telemetry enumerated",
        "Control · solo telemetría enumerada",
    ),
    ("Controle · sem ligação", "Controller · not connected", "Control · sin conexión"),
    ("Receptor ocioso", "Idle receiver", "Receptor inactivo"),
    (
        "Receptor ligado, controle dormindo",
        "Receiver on, controller asleep",
        "Receptor encendido, control dormido",
    ),
    ("Controle não encontrado", "Controller not found", "Control no encontrado"),
    (
        "Fase 1, só leitura: conexão, bateria e teste ao vivo. Firmware e perfis só pelo programa oficial.",
        "Phase 1, read only: connection, battery and live test. Firmware and profiles only through the official program.",
        "Fase 1, solo lectura: conexión, batería y prueba en vivo. Firmware y perfiles solo por el programa oficial.",
    ),
    (
        "Bateria do 8BitDo Pro 3 em {}%. Hora de carregar.",
        "8BitDo Pro 3 battery at {}%. Time to charge.",
        "Batería del 8BitDo Pro 3 en {}%. Hora de cargar.",
    ),
    ("Programa oficial", "Official program", "Programa oficial"),
    (
        "Firmware, perfis, remapeamento e macros do Pro 3 ficam no Ultimate Software V2 oficial. O Perin não grava firmware nem configuração no controle nesta fase.",
        "Pro 3 firmware, profiles, remapping and macros stay in the official Ultimate Software V2. Perin does not write firmware or settings to the controller in this phase.",
        "El firmware, los perfiles, la reasignación y las macros del Pro 3 quedan en el Ultimate Software V2 oficial. Perin no graba firmware ni configuración en el control en esta fase.",
    ),
    (
        "Abrir o Ultimate Software V2",
        "Open Ultimate Software V2",
        "Abrir Ultimate Software V2",
    ),
    ("Teste ao vivo", "Live test", "Prueba en vivo"),
    (
        "Aperte os botões e mova analógicos e gatilhos. Só leitura, nada é gravado no controle.",
        "Press the buttons and move sticks and triggers. Read only, nothing is written to the controller.",
        "Pulsa los botones y mueve analógicos y gatillos. Solo lectura, nada se graba en el control.",
    ),
    ("Fechar", "Close", "Cerrar"),
    ("Direcional", "D-pad", "Cruceta"),
    (
        "Analógico esquerdo, horizontal",
        "Left stick, horizontal",
        "Analógico izquierdo, horizontal",
    ),
    (
        "Analógico esquerdo, vertical",
        "Left stick, vertical",
        "Analógico izquierdo, vertical",
    ),
    (
        "Analógico direito, horizontal",
        "Right stick, horizontal",
        "Analógico derecho, horizontal",
    ),
    (
        "Analógico direito, vertical",
        "Right stick, vertical",
        "Analógico derecho, vertical",
    ),
    ("Testar vibração", "Test rumble", "Probar vibración"),
    (
        "Vibrando por menos de um segundo.",
        "Rumbling for less than a second.",
        "Vibrando por menos de un segundo.",
    ),
    (
        "Vibração de teste pelo receptor 2,4 GHz. No modo D ela entra depois da prova no aparelho real.",
        "Rumble test through the 2.4 GHz receiver. In D mode it comes after proof on the real device.",
        "Prueba de vibración por el receptor de 2,4 GHz. En modo D llega después de la prueba en el dispositivo real.",
    ),
    ("Conectado", "Connected", "Conectado"),
    ("Dormindo ou no dock", "Asleep or on the dock", "Dormido o en el dock"),
    ("Só telemetria enumerada", "Only telemetry enumerated", "Solo telemetría enumerada"),
    ("Não encontrado", "Not found", "No encontrado"),
    ("D, DInput pelo cabo", "D, DInput via cable", "D, DInput por cable"),
    ("D, DInput por Bluetooth", "D, DInput via Bluetooth", "D, DInput por Bluetooth"),
    ("D, DInput", "D, DInput", "D, DInput"),
    (
        "X, XInput pelo receptor",
        "X, XInput via receiver",
        "X, XInput por el receptor",
    ),
    ("telemetria, sem ativar", "telemetry, not activated", "telemetría, sin activar"),
    ("Aparelho enumerado", "Enumerated device", "Dispositivo enumerado"),
    ("Índice XInput", "XInput index", "Índice XInput"),
    ("Modo", "Mode", "Modo"),
    (
        "Leitura segura nesta fase: conexão, modo, bateria e teste ao vivo, sem gravar nada no controle.",
        "Safe reading in this phase: connection, mode, battery and live test, writing nothing to the controller.",
        "Lectura segura en esta fase: conexión, modo, batería y prueba en vivo, sin grabar nada en el control.",
    ),
    (
        "Bateria oficial de 1000 mAh, cerca de 20 h de uso e 4 h de carga. Percentual real só no modo D; pelo receptor o nível é o grosseiro do XInput, sem percentual inventado.",
        "Official 1000 mAh battery, about 20 h of use and 4 h to charge. Real percentage only in D mode; through the receiver the level is the coarse XInput one, with no invented percentage.",
        "Batería oficial de 1000 mAh, unas 20 h de uso y 4 h de carga. Porcentaje real solo en modo D; por el receptor el nivel es el grueso de XInput, sin porcentaje inventado.",
    ),
    ("Abrir teste ao vivo", "Open live test", "Abrir prueba en vivo"),
    (
        "Não achei o Pro 3. No Windows, use o receptor 2,4 GHz com a chave em X ou o cabo com a chave em D. A chave S é para Switch e Bluetooth no Windows não é caminho oficial do manual. Se ele estiver no dock, tire do dock ou aperte um botão para acordar.",
        "Pro 3 not found. On Windows, use the 2.4 GHz receiver with the switch on X or the cable with the switch on D. The S switch is for Switch and Bluetooth on Windows is not an official path in the manual. If it is on the dock, take it off or press a button to wake it.",
        "No encontré el Pro 3. En Windows, usa el receptor de 2,4 GHz con el interruptor en X o el cable con el interruptor en D. El interruptor S es para Switch y Bluetooth en Windows no es un camino oficial del manual. Si está en el dock, sácalo o pulsa un botón para despertarlo.",
    ),
    (
        "Perin · 8BitDo Pro 3 · {} · {}% · {}",
        "Perin · 8BitDo Pro 3 · {} · {}% · {}",
        "Perin · 8BitDo Pro 3 · {} · {}% · {}",
    ),
    (
        "Perin · 8BitDo Pro 3 · {} · {}",
        "Perin · 8BitDo Pro 3 · {} · {}",
        "Perin · 8BitDo Pro 3 · {} · {}",
    ),
    // Tela final do Pro 3 idêntica à prévia aprovada, 2.3.0.
    ("Uso com dock", "Use with dock", "Uso con dock"),
    ("ligado, sem previsão", "on, no forecast", "activado, sin previsión"),
    (
        "Fase 1, só leitura. Firmware e perfis só pelo programa oficial.",
        "Phase 1, read only. Firmware and profiles only through the official program.",
        "Fase 1, solo lectura. Firmware y perfiles solo por el programa oficial.",
    ),
    ("No dock, carregando.", "On the dock, charging.", "En el dock, cargando."),
    ("Fora do dock.", "Off the dock.", "Fuera del dock."),
    (
        "Dock, bandeja e programa oficial.",
        "Dock, tray and official program.",
        "Dock, bandeja y programa oficial.",
    ),
    ("Ícone na bandeja", "Tray icon", "Icono en la bandeja"),
    ("Firmware e perfis", "Firmware and profiles", "Firmware y perfiles"),
    (
        "Ultimate Software V2 oficial",
        "official Ultimate Software V2",
        "Ultimate Software V2 oficial",
    ),
    (
        "no dock · fase 1, só leitura",
        "on the dock · phase 1, read only",
        "en el dock · fase 1, solo lectura",
    ),
    (
        "{} · fase 1, só leitura",
        "{} · phase 1, read only",
        "{} · fase 1, solo lectura",
    ),
    // Correção 2.3.1: dock, paleta e menu do Pro 3.
    ("No dock, carregando", "On the dock, charging", "En el dock, cargando"),
    ("dock de carregamento", "charging dock", "dock de carga"),
    ("no dock, carregando", "on the dock, charging", "en el dock, cargando"),
    (
        "Controle · no dock · carregando",
        "Controller · on the dock · charging",
        "Control · en el dock · cargando",
    ),
    (
        "carregando no dock · sem leitura de bateria",
        "charging on the dock · no battery reading",
        "cargando en el dock · sin lectura de batería",
    ),
    ("Aparelho", "Device", "Dispositivo"),
    (
        "ligado, sem previsão de bateria",
        "on, no battery forecast",
        "activado, sin previsión de batería",
    ),
    (
        "Perin · 8BitDo Pro 3 · no dock, carregando · sem leitura de bateria",
        "Perin · 8BitDo Pro 3 · on the dock, charging · no battery reading",
        "Perin · 8BitDo Pro 3 · en el dock, cargando · sin lectura de batería",
    ),
    (
        "Perin · 8BitDo Pro 3 · {} · sem leitura de bateria",
        "Perin · 8BitDo Pro 3 · {} · no battery reading",
        "Perin · 8BitDo Pro 3 · {} · sin lectura de batería",
    ),
    // Logitech 2.4.0: HID++ catalogado, não testado.
    ("Aparelho Logitech", "Logitech device", "Dispositivo Logitech"),
    ("Atual", "Current", "Actual"),
    (
        "Bateria do {} em {}%. Hora de carregar.",
        "{} battery at {}%. Time to charge.",
        "Batería de {} en {}%. Hora de cargar.",
    ),
    ("Bluetooth", "Bluetooth", "Bluetooth"),
    ("Bluetooth ligado", "Bluetooth connected", "Bluetooth conectado"),
    ("Botões e controles", "Buttons and controls", "Botones y controles"),
    ("Capacidades declaradas", "Declared capabilities", "Capacidades declaradas"),
    ("Copiar diagnóstico", "Copy diagnostics", "Copiar diagnóstico"),
    (
        "DPI gravado e conferido na leitura: {}",
        "DPI saved and confirmed by reading back: {}",
        "DPI guardado y confirmado en la lectura: {}",
    ),
    ("Enumerado, sem resposta", "Enumerated, no reply", "Enumerado, sin respuesta"),
    (
        "Escrita experimental reversível: toque num valor da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar.",
        "Experimental reversible writing: tap a value from the list the device declared. Perin writes it and reads it back to confirm.",
        "Escritura experimental reversible: toca un valor de la lista que declaró el dispositivo. Perin lo escribe y lo lee de vuelta para confirmar.",
    ),
    (
        "Escrita experimental reversível: toque numa taxa da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar.",
        "Experimental reversible writing: tap a rate from the list the device declared. Perin writes it and reads it back to confirm.",
        "Escritura experimental reversible: toca una tasa de la lista que declaró el dispositivo. Perin la escribe y la lee de vuelta para confirmar.",
    ),
    ("Faixa declarada", "Declared range", "Rango declarado"),
    (
        "Gravando a taxa e conferindo na leitura…",
        "Writing the rate and checking by reading back…",
        "Escribiendo la tasa y comprobando en la lectura…",
    ),
    (
        "Gravando o DPI e conferindo na leitura…",
        "Writing the DPI and checking by reading back…",
        "Escribiendo el DPI y comprobando en la lectura…",
    ),
    (
        "Iluminação só como capacidade declarada nesta versão: sem formato de efeito provado para cada feature, nenhum efeito é gravado nem inventado.",
        "Lighting only as a declared capability in this version: without a proven effect format for each feature, no effect is written or invented.",
        "Iluminación solo como capacidad declarada en esta versión: sin un formato de efecto probado para cada feature, ningún efecto se escribe ni se inventa.",
    ),
    ("Ler de novo", "Read again", "Leer de nuevo"),
    (
        "Ligue o receptor Unifying, Bolt, Lightspeed ou Nano, conecte o cabo USB ou pareie por Bluetooth e leia de novo. Receptor fora da tabela entra pelo mesmo caminho.",
        "Turn on the Unifying, Bolt, Lightspeed or Nano receiver, connect the USB cable or pair over Bluetooth and read again. A receiver outside the table takes the same path.",
        "Enciende el receptor Unifying, Bolt, Lightspeed o Nano, conecta el cable USB o empareja por Bluetooth y lee de nuevo. Un receptor fuera de la tabla sigue el mismo camino.",
    ),
    (
        "Listagem só de leitura nesta versão, sem remapear nem desviar botão.",
        "Read-only listing in this version, without remapping or diverting any button.",
        "Listado solo de lectura en esta versión, sin remapear ni desviar ningún botón.",
    ),
    ("Logitech ligado", "Logitech connected", "Logitech conectado"),
    ("Logitech não encontrado", "Logitech not found", "Logitech no encontrado"),
    (
        "Logitech · enumerado, sem resposta HID++",
        "Logitech · enumerated, no HID++ reply",
        "Logitech · enumerado, sin respuesta HID++",
    ),
    ("Logitech · sem ligação", "Logitech · not connected", "Logitech · sin conexión"),
    ("Modelo", "Model", "Modelo"),
    ("Nenhum Logitech encontrado", "No Logitech found", "Ningún Logitech encontrado"),
    (
        "Nenhum aparelho conectado",
        "No device connected",
        "Ningún dispositivo conectado",
    ),
    (
        "Nenhum controle listado pelo aparelho nesta leitura.",
        "No control listed by the device in this reading.",
        "Ningún control listado por el dispositivo en esta lectura.",
    ),
    (
        "Nenhuma feature lida ainda. Leia de novo com o aparelho acordado.",
        "No feature read yet. Read again with the device awake.",
        "Ninguna feature leída aún. Lee de nuevo con el dispositivo despierto.",
    ),
    (
        "Não consegui gravar a taxa. Nada foi confirmado no aparelho.",
        "Could not write the rate. Nothing was confirmed on the device.",
        "No pude escribir la tasa. Nada se confirmó en el dispositivo.",
    ),
    (
        "Não consegui gravar o DPI. Nada foi confirmado no aparelho.",
        "Could not write the DPI. Nothing was confirmed on the device.",
        "No pude escribir el DPI. Nada se confirmó en el dispositivo.",
    ),
    ("Outro aparelho, tipo {}", "Other device, type {}", "Otro dispositivo, tipo {}"),
    (
        "Outros Logitech enumerados",
        "Other Logitech enumerated",
        "Otros Logitech enumerados",
    ),
    ("Padrão do aparelho", "Device default", "Predeterminado del dispositivo"),
    ("Perin · {} · {} · {}", "Perin · {} · {} · {}", "Perin · {} · {} · {}"),
    (
        "Perin · {} · {} · {}% · {}",
        "Perin · {} · {} · {}% · {}",
        "Perin · {} · {} · {}% · {}",
    ),
    ("Protocolo", "Protocol", "Protocolo"),
    ("Receptor ligado", "Receiver connected", "Receptor conectado"),
    ("Receptor sem aparelho", "Receiver with no device", "Receptor sin dispositivo"),
    (
        "Receptor · {} · sem aparelho respondendo",
        "Receiver · {} · no device replying",
        "Receptor · {} · sin dispositivo que responda",
    ),
    (
        "Suporte catalogado por descoberta HID++, não testado em aparelho real. Bateria, DPI, taxa, botões e iluminação vêm das capacidades que o aparelho declarar; escrita só experimental e reversível em DPI e taxa clássicos, com leitura de volta.",
        "Cataloged support by HID++ discovery, not tested on real hardware. Battery, DPI, rate, buttons and lighting come from the capabilities the device declares; writing only experimental and reversible on classic DPI and rate, with read-back.",
        "Soporte catalogado por descubrimiento HID++, no probado en hardware real. Batería, DPI, tasa, botones e iluminación vienen de las capacidades que declare el dispositivo; escritura solo experimental y reversible en DPI y tasa clásicos, con lectura de vuelta.",
    ),
    (
        "Suporte catalogado por descoberta HID++, não testado em aparelho real. Leitura das capacidades que o aparelho declarar.",
        "Cataloged support by HID++ discovery, not tested on real hardware. Reading the capabilities the device declares.",
        "Soporte catalogado por descubrimiento HID++, no probado en hardware real. Lectura de las capacidades que declare el dispositivo.",
    ),
    (
        "Suporte catalogado, não testado em aparelho real: a leitura segue as capacidades que o aparelho declarar por HID++. Escrita só experimental e reversível em DPI e taxa clássicos, com conferência na leitura de volta.",
        "Cataloged support, not tested on real hardware: reading follows the capabilities the device declares over HID++. Writing only experimental and reversible on classic DPI and rate, confirmed by reading back.",
        "Soporte catalogado, no probado en hardware real: la lectura sigue las capacidades que declare el dispositivo por HID++. Escritura solo experimental y reversible en DPI y tasa clásicos, confirmada en la lectura de vuelta.",
    ),
    (
        "Só leitura neste aparelho: sem lista clássica provada, nada é gravado.",
        "Read only on this device: without a proven classic list, nothing is written.",
        "Solo lectura en este dispositivo: sin una lista clásica probada, nada se escribe.",
    ),
    (
        "Taxa gravada e conferida na leitura: {} Hz",
        "Rate saved and confirmed by reading back: {} Hz",
        "Tasa guardada y confirmada en la lectura: {} Hz",
    ),
    ("Tipo", "Type", "Tipo"),
    ("carregando, sem percentual", "charging, no percentage", "cargando, sin porcentaje"),
    ("ligação direta", "direct connection", "conexión directa"),
    (
        "nenhuma feature declarada",
        "no feature declared",
        "ninguna feature declarada",
    ),
    ("nível baixo, sem percentual", "low level, no percentage", "nivel bajo, sin porcentaje"),
    ("nível bom, sem percentual", "good level, no percentage", "nivel bueno, sin porcentaje"),
    ("nível cheio, sem percentual", "full level, no percentage", "nivel lleno, sin porcentaje"),
    (
        "nível crítico, sem percentual",
        "critical level, no percentage",
        "nivel crítico, sin porcentaje",
    ),
    ("posição {} · grupo {}", "position {} · group {}", "posición {} · grupo {}"),
    (
        "posição {} · grupo {} · {}",
        "position {} · group {} · {}",
        "posición {} · grupo {} · {}",
    ),
    ("receptor {} sem aparelho", "{} receiver with no device", "receptor {} sin dispositivo"),
    ("receptor {} · índice {}", "{} receiver · index {}", "receptor {} · índice {}"),
    ("reprogramável", "reprogrammable", "reprogramable"),
    ("sem percentual declarado", "no percentage declared", "sin porcentaje declarado"),
    ("virtual", "virtual", "virtual"),
    ("{} · {}", "{} · {}", "{} · {}"),
    ("{} · {} · carregando · {}%", "{} · {} · charging · {}%", "{} · {} · cargando · {}%"),
    ("{} · {} · {}%", "{} · {} · {}%", "{} · {} · {}%"),
    ("não catalogado", "not cataloged", "no catalogado"),
    (
        "HID++ catalogado, não testado",
        "HID++ cataloged, not tested",
        "HID++ catalogado, no probado",
    ),
    (
        "versão {}, instalação da Microsoft Store",
        "version {}, Microsoft Store installation",
        "versión {}, instalación de Microsoft Store",
    ),
    (
        "Instalado pela Microsoft Store: a atualização é pela loja, sem baixar instalador do GitHub. Abri a Microsoft Store para você atualizar por lá.",
        "Installed from the Microsoft Store: updates come from the Store, with no GitHub installer download. I opened the Microsoft Store so you can update there.",
        "Instalado desde Microsoft Store: la actualización es por la tienda, sin descargar el instalador de GitHub. Abrí Microsoft Store para que actualices desde allí.",
    ),
    (
        "Não consegui confirmar se esta instalação é da Microsoft Store (erro {}). Nada foi baixado; tente de novo.",
        "I could not confirm whether this installation is from the Microsoft Store (error {}). Nothing was downloaded; try again.",
        "No pude confirmar si esta instalación es de Microsoft Store (error {}). No se descargó nada; inténtalo de nuevo.",
    ),
    (
        "Achei o Perin instalado para você e para todos os usuários ao mesmo tempo. Nada foi baixado: desinstale um dos dois para não duplicar a instalação.",
        "I found Perin installed both for you and for all users at the same time. Nothing was downloaded: uninstall one of them so the installation is not duplicated.",
        "Encontré Perin instalado para ti y para todos los usuarios al mismo tiempo. No se descargó nada: desinstala uno de los dos para no duplicar la instalación.",
    ),
    (
        "Instalador da versão {} baixado e aberto no mesmo escopo instalado: {}. Feche o Perin pela bandeja se ele pedir.",
        "Version {} installer downloaded and opened in the same installed scope: {}. Close Perin from the tray if it asks.",
        "Instalador de la versión {} descargado y abierto en el mismo ámbito instalado: {}. Cierra Perin desde la bandeja si lo pide.",
    ),
    (
        "só para o usuário atual",
        "only for the current user",
        "solo para el usuario actual",
    ),
    (
        "todos os usuários deste computador",
        "all users of this computer",
        "todos los usuarios de este ordenador",
    ),
    (
        "Instalador da versão {} baixado, mas não consegui abrir. Tente de novo.",
        "Version {} installer downloaded, but I could not open it. Try again.",
        "Instalador de la versión {} descargado, pero no pude abrirlo. Inténtalo de nuevo.",
    ),
    (
        "Instalado pela Microsoft Store: o início com o Windows é gerenciado pelo Windows, em Configurações, Aplicativos, Inicialização. O Perin não grava a chave Run neste modo.",
        "Installed from the Microsoft Store: starting with Windows is managed by Windows, in Settings, Apps, Startup. Perin does not write the Run key in this mode.",
        "Instalado desde Microsoft Store: el inicio con Windows lo gestiona Windows, en Configuración, Aplicaciones, Inicio. Perin no escribe la clave Run en este modo.",
    ),
    // Semana 1 de marcas, headsets USB e Logitech completa.
    ("Aparelho catalogado", "Cataloged device", "Dispositivo catalogado"),
    ("Avisos de voz", "Voice prompts", "Avisos de voz"),
    ("Catalogado, não testado · USB Audio pelo Windows", "Cataloged, not tested · USB Audio through Windows", "Catalogado, no probado · USB Audio por Windows"),
    ("Catalogado, não testado · UVC pelo Windows, sem SDK da marca", "Cataloged, not tested · UVC through Windows, no vendor SDK", "Catalogado, no probado · UVC por Windows, sin SDK de la marca"),
    ("Catalogado, não testado · mousepad com carga, sem promessa sem fonte", "Cataloged, not tested · charging mousepad, no promise without a source", "Catalogado, no probado · mousepad con carga, sin promesa sin fuente"),
    ("Catalogado, não testado · receptor ou cabo USB", "Cataloged, not tested · USB receiver or cable", "Catalogado, no probado · receptor o cable USB"),
    ("ChatMix", "ChatMix", "ChatMix"),
    ("Coleções HID", "HID collections", "Colecciones HID"),
    ("Conecte o aparelho por USB e leia de novo. Sem aparelho conectado, ele some do menu.", "Connect the device over USB and read again. With no device connected, it leaves the menu.", "Conecta el dispositivo por USB y lee de nuevo. Sin dispositivo conectado, sale del menú."),
    ("Equalizador", "Equalizer", "Ecualizador"),
    ("Estado", "State", "Estado"),
    ("Firmware", "Firmware", "Firmware"),
    ("Ganho e mudo", "Gain and mute", "Ganancia y silencio"),
    ("Genérico pelo uso padrão HID · catalogado, não testado", "Generic through the standard HID usage · cataloged, not tested", "Genérico por el uso estándar HID · catalogado, no probado"),
    ("HID++ catalogado", "HID++ cataloged", "HID++ catalogado"),
    ("Headset", "Headset", "Auriculares"),
    ("Headset USB genérico · catalogado", "Generic USB headset · cataloged", "Auriculares USB genéricos · catalogado"),
    ("Headset enumerado", "Headset enumerated", "Auriculares enumerados"),
    ("Headset genérico fora do catálogo por modelo: sem capacidade catalogada, nada é prometido. O áudio segue pelo Windows.", "Generic headset outside the per-model catalog: no cataloged capability, nothing is promised. Audio keeps going through Windows.", "Auriculares genéricos fuera del catálogo por modelo: sin capacidad catalogada, nada se promete. El audio sigue por Windows."),
    ("Headset ligado", "Headset connected", "Auriculares conectados"),
    ("Headset · carregando · {}%", "Headset · charging · {}%", "Auriculares · cargando · {}%"),
    ("Headset · catalogado, não testado", "Headset · cataloged, not tested", "Auriculares · catalogado, no probado"),
    ("Headset · {}%", "Headset · {}%", "Auriculares · {}%"),
    ("LED", "LED", "LED"),
    ("Marca", "Brand", "Marca"),
    ("Microfone", "Microphone", "Micrófono"),
    ("Microfone ligado", "Microphone connected", "Micrófono conectado"),
    ("Microfone · USB Audio pelo Windows", "Microphone · USB Audio through Windows", "Micrófono · USB Audio por Windows"),
    ("Mousepad com carga · catalogado", "Charging mousepad · cataloged", "Mousepad con carga · catalogado"),
    ("Nenhum aparelho encontrado", "No device found", "Ningún dispositivo encontrado"),
    ("Nenhuma capacidade de áudio catalogada neste modelo além do reconhecimento.", "No audio capability cataloged for this model beyond recognition.", "Ninguna capacidad de audio catalogada en este modelo más allá del reconocimiento."),
    ("Outros da mesma família enumerados", "Others of the same family enumerated", "Otros de la misma familia enumerados"),
    ("Padrão de captação", "Pickup pattern", "Patrón de captación"),
    ("Powerplay", "Powerplay", "Powerplay"),
    ("Powerplay enumerado", "Powerplay enumerated", "Powerplay enumerado"),
    ("Produto declarado", "Declared product", "Producto declarado"),
    ("Programa oficial da marca", "Official brand program", "Programa oficial de la marca"),
    ("Reconhecimento e desenho nesta versão. Ganho e mudo pelo Windows entram na semana própria dos microfones; padrão de captação segue no botão físico ou no programa oficial.", "Recognition and drawing in this version. Gain and mute through Windows come in the microphones' own week; the pickup pattern stays on the physical knob or the official program.", "Reconocimiento y dibujo en esta versión. Ganancia y silencio por Windows entran en la semana propia de los micrófonos; el patrón de captación sigue en el botón físico o en el programa oficial."),
    ("Reconhecimento e desenho nesta versão. O ajuste fino UVC pelo Windows entra na semana própria da webcam, sem SDK da marca.", "Recognition and drawing in this version. Fine UVC adjustment through Windows comes in the webcam's own week, with no vendor SDK.", "Reconocimiento y dibujo en esta versión. El ajuste fino UVC por Windows entra en la semana propia de la webcam, sin SDK de la marca."),
    ("Sem fonte aberta forte para comando próprio do Powerplay nesta rodada: nada de comando chutado, e a tela diz catalogado.", "No strong open source for Powerplay's own commands in this round: no guessed commands, and the screen says cataloged.", "Sin fuente abierta fuerte para comandos propios del Powerplay en esta ronda: nada de comandos adivinados, y la pantalla dice catalogado."),
    ("Sidetone", "Sidetone", "Sidetone"),
    ("Sidetone, ChatMix, equalizador, LED e tempo ocioso só entram com prova por modelo e leitura de volta. Programa oficial aberto pode desfazer ajuste feito por fora em parte dos modelos.", "Sidetone, ChatMix, equalizer, LED and inactive time only come with per-model proof and read-back. An open official program can undo outside changes on some models.", "Sidetone, ChatMix, ecualizador, LED y tiempo inactivo solo entran con prueba por modelo y lectura de vuelta. Un programa oficial abierto puede deshacer ajustes hechos por fuera en parte de los modelos."),
    ("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta.", "Cataloged support, not tested on real hardware. Reading first, control only with proof and read-back.", "Soporte catalogado, no probado en dispositivo real. Lectura primero, control solo con prueba y lectura de vuelta."),
    ("Suporte catalogado, não testado em aparelho real. Reconhecimento e leitura primeiro; controle só onde houver prova com leitura de volta, e firmware sempre pelo programa oficial da marca.", "Cataloged support, not tested on real hardware. Recognition and reading first; control only where there is proof with read-back, and firmware always through the official brand program.", "Soporte catalogado, no probado en dispositivo real. Reconocimiento y lectura primero; control solo donde haya prueba con lectura de vuelta, y firmware siempre por el programa oficial de la marca."),
    ("Tempo ocioso", "Inactive time", "Tiempo inactivo"),
    ("Webcam", "Webcam", "Webcam"),
    ("Webcam ligada", "Webcam connected", "Webcam conectada"),
    ("Webcam · UVC pelo Windows", "Webcam · UVC through Windows", "Webcam · UVC por Windows"),
    ("Zoom e enquadramento", "Zoom and framing", "Zoom y encuadre"),
    ("bateria catalogada neste modelo, sem leitura nesta versão", "battery cataloged on this model, no reading in this version", "batería catalogada en este modelo, sin lectura en esta versión"),
    ("catalogado neste modelo, sem controle nesta versão", "cataloged on this model, no control in this version", "catalogado en este modelo, sin control en esta versión"),
    ("declarado pelo aparelho via HID++, sem controle nesta versão", "declared by the device over HID++, no control in this version", "declarado por el dispositivo vía HID++, sin control en esta versión"),
    ("exposição, foco e balanço de branco pelo UVC", "exposure, focus and white balance over UVC", "exposición, enfoque y balance de blancos por UVC"),
    ("genérico, fora do catálogo por modelo", "generic, outside the per-model catalog", "genérico, fuera del catálogo por modelo"),
    ("headset USB catalogado", "cataloged USB headset", "auriculares USB catalogados"),
    ("padrão USB Audio do Windows", "Windows USB Audio standard", "estándar USB Audio de Windows"),
    ("programa oficial da Logitech", "official Logitech program", "programa oficial de Logitech"),
    ("reconhecimento por USB, carga sem leitura provada nesta versão", "USB recognition, charging with no proven reading in this version", "reconocimiento por USB, carga sin lectura probada en esta versión"),
    ("sem leitura de bateria neste aparelho", "no battery reading on this device", "sin lectura de batería en este dispositivo"),
    ("só onde o UVC expuser", "only where UVC exposes it", "solo donde el UVC lo exponga"),
    ("só se o aparelho expuser", "only if the device exposes it", "solo si el dispositivo lo expone"),
    ("Áudio do headset", "Headset audio", "Audio de los auriculares"),
    ("programa oficial da marca", "official brand program", "programa oficial de la marca"),
    // Semana 2 Sony, auditoria A e B e máquina do K86, 2.7.0.
    ("Acelerômetro", "Accelerometer", "Acelerómetro"),
    ("Agora", "Now", "Ahora"),
    ("Analógicos", "Analog sticks", "Analógicos"),
    ("Apagar", "Turn off", "Apagar"),
    ("Bateria e previsão", "Battery and forecast", "Batería y previsión"),
    ("Catalogado, não testado · {} · bateria do controle", "Cataloged, not tested · {} · controller battery", "Catalogado, no probado · {} · batería del mando"),
    ("Catalogado, não testado: nenhum controle Sony passou por aparelho real nesta rodada. Lightbar e gatilho adaptativo alteram o estado do controle sem leitura de volta e o Perin não restaura o anterior. Firmware sempre pelo programa oficial PlayStation Accessories.", "Cataloged, not tested: no Sony controller went through real hardware in this round. Lightbar and adaptive trigger change the controller state with no read-back and Perin does not restore the previous one. Firmware always through the official PlayStation Accessories program.", "Catalogado, no probado: ningún mando Sony pasó por dispositivo real en esta ronda. La lightbar y el gatillo adaptativo cambian el estado del mando sin lectura de vuelta y Perin no restaura el anterior. Firmware siempre por el programa oficial PlayStation Accessories."),
    ("Conecte o DualSense, o Edge ou o DualShock 4 por USB ou Bluetooth e leia de novo. Sem aparelho conectado, ele some do menu.", "Connect the DualSense, Edge or DualShock 4 over USB or Bluetooth and read again. With no device connected, it leaves the menu.", "Conecta el DualSense, el Edge o el DualShock 4 por USB o Bluetooth y lee de nuevo. Sin dispositivo conectado, sale del menú."),
    ("Controle Sony", "Sony controller", "Mando Sony"),
    ("Controle Sony não encontrado", "Sony controller not found", "Mando Sony no encontrado"),
    ("Controle Sony · {}", "Sony controller · {}", "Mando Sony · {}"),
    ("Controle Sony · {} · carregando · {}%", "Sony controller · {} · charging · {}%", "Mando Sony · {} · cargando · {}%"),
    ("Controle Sony · {} · {}%", "Sony controller · {} · {}%", "Mando Sony · {} · {}%"),
    ("Controles do aparelho", "Device controls", "Controles del dispositivo"),
    ("Cruz", "Cross", "Cruz"),
    ("Círculo", "Circle", "Círculo"),
    ("Criar", "Create", "Crear"),
    ("Share", "Share", "Share"),
    ("Opções", "Options", "Opciones"),
    ("Touchpad", "Touchpad", "Touchpad"),
    ("Fn esquerdo", "Left Fn", "Fn izquierdo"),
    ("Fn direito", "Right Fn", "Fn derecho"),
    ("Pá esquerda", "Left paddle", "Paleta izquierda"),
    ("Pá direita", "Right paddle", "Paleta derecha"),
    ("Quadrado", "Square", "Cuadrado"),
    ("Triângulo", "Triangle", "Triángulo"),
    ("Desliguei o início com o Windows do usuário atual, mas a entrada de todos os usuários não saiu sem permissão: {}. Abra o Perin como administrador uma vez para remover.", "I turned off start with Windows for the current user, but the all-users entry did not leave without permission: {}. Open Perin as administrator once to remove it.", "Desactivé el inicio con Windows del usuario actual, pero la entrada de todos los usuarios no salió sin permiso: {}. Abre Perin como administrador una vez para quitarla."),
    ("Firmware e diagnóstico", "Firmware and diagnostics", "Firmware y diagnóstico"),
    ("Firmware só pelo PlayStation Accessories oficial. O Perin nunca grava firmware.", "Firmware only through the official PlayStation Accessories. Perin never writes firmware.", "Firmware solo por PlayStation Accessories oficial. Perin nunca graba firmware."),
    ("Gatilhos", "Triggers", "Gatillos"),
    ("Gatilhos adaptativos", "Adaptive triggers", "Gatillos adaptativos"),
    ("Giroscópio", "Gyroscope", "Giroscopio"),
    ("Há entrada de início com o Windows nas duas fontes e a antiga não saiu sem permissão: {}", "There is a start with Windows entry in both sources and the old one did not leave without permission: {}", "Hay entrada de inicio con Windows en las dos fuentes y la antigua no salió sin permiso: {}"),
    ("Instalado pela Microsoft Store: a atualização é pela loja, sem baixar instalador do GitHub. Abri a página do Perin na Microsoft Store para você atualizar por lá.", "Installed from the Microsoft Store: updates come from the store, with no GitHub installer download. I opened the Perin page in the Microsoft Store for you to update there.", "Instalado desde Microsoft Store: la actualización es por la tienda, sin bajar instalador de GitHub. Abrí la página de Perin en Microsoft Store para que actualices ahí."),
    ("Instalado pela Microsoft Store: o início com o Windows é a tarefa PerinStartup, ligada e desligada aqui nos Ajustes e também em Configurações, Aplicativos, Inicialização. O Perin não grava a chave Run neste modo.", "Installed from the Microsoft Store: start with Windows is the PerinStartup task, turned on and off here in Settings and also in Windows Settings, Apps, Startup. Perin does not write the Run key in this mode.", "Instalado desde Microsoft Store: el inicio con Windows es la tarea PerinStartup, que se activa y desactiva aquí en Ajustes y también en Configuración, Aplicaciones, Inicio. Perin no graba la clave Run en este modo."),
    ("Instalador da versão {} baixado e conferido, mas não consegui abrir. Tente de novo pelo mesmo botão.", "Version {} installer downloaded and verified, but I could not open it. Try again with the same button.", "Instalador de la versión {} descargado y verificado, pero no pude abrirlo. Inténtalo de nuevo con el mismo botón."),
    ("Instalador da versão {} baixado, conferido e aberto no mesmo escopo instalado: {}. Feche o Perin pela bandeja se ele pedir.", "Version {} installer downloaded, verified and opened in the same installed scope: {}. Close Perin from the tray if it asks.", "Instalador de la versión {} descargado, verificado y abierto en el mismo alcance instalado: {}. Cierra Perin desde la bandeja si lo pide."),
    ("Instalador da versão {} baixado, conferido e aberto. Feche o Perin pela bandeja se ele pedir.", "Version {} installer downloaded, verified and opened. Close Perin from the tray if it asks.", "Instalador de la versión {} descargado, verificado y abierto. Cierra Perin desde la bandeja si lo pide."),
    ("Início com o Windows desativado por você no Gerenciador de Tarefas. Ligue aqui nos Ajustes para voltar.", "Start with Windows disabled by you in Task Manager. Turn it on here in Settings to bring it back.", "Inicio con Windows desactivado por ti en el Administrador de tareas. Actívalo aquí en Ajustes para volver."),
    ("Início com o Windows gravado, mas a entrada antiga da outra fonte não saiu sem permissão: {}", "Start with Windows saved, but the old entry from the other source did not leave without permission: {}", "Inicio con Windows guardado, pero la entrada antigua de la otra fuente no salió sin permiso: {}"),
    ("Lightbar", "Lightbar", "Lightbar"),
    ("Não consegui alterar a tarefa PerinStartup da loja: {}", "I could not change the store PerinStartup task: {}", "No pude cambiar la tarea PerinStartup de la tienda: {}"),
    ("Não consegui baixar o instalador da versão nova. Tente de novo pelo mesmo botão.", "I could not download the new version installer. Try again with the same button.", "No pude descargar el instalador de la versión nueva. Inténtalo de nuevo con el mismo botón."),
    ("Não consegui enviar o comando ao controle Sony: {}", "I could not send the command to the Sony controller: {}", "No pude enviar el comando al mando Sony: {}"),
    ("Não consegui ler a tarefa PerinStartup da loja: {}", "I could not read the store PerinStartup task: {}", "No pude leer la tarea PerinStartup de la tienda: {}"),
    ("O download do instalador falhou no meio. Nada foi aberto; tente de novo pelo mesmo botão.", "The installer download failed midway. Nothing was opened; try again with the same button.", "La descarga del instalador falló en el medio. Nada se abrió; inténtalo de nuevo con el mismo botón."),
    ("O download do instalador passou do prazo e foi interrompido. Nada foi aberto; tente de novo pelo mesmo botão.", "The installer download passed its time limit and was interrupted. Nothing was opened; try again with the same button.", "La descarga del instalador pasó el plazo y se interrumpió. Nada se abrió; inténtalo de nuevo con el mismo botón."),
    ("O instalador baixado não confere com o hash sha256 publicado. Nada foi aberto; tente de novo pelo mesmo botão.", "The downloaded installer does not match the published sha256 hash. Nothing was opened; try again with the same button.", "El instalador descargado no coincide con el hash sha256 publicado. Nada se abrió; inténtalo de nuevo con el mismo botón."),
    ("O instalador baixado veio com tamanho diferente do publicado, {} de {} bytes. Nada foi aberto; tente de novo pelo mesmo botão.", "The downloaded installer came with a different size than published, {} of {} bytes. Nothing was opened; try again with the same button.", "El instalador descargado vino con tamaño diferente del publicado, {} de {} bytes. Nada se abrió; inténtalo de nuevo con el mismo botón."),
    ("Outros enumerados", "Others enumerated", "Otros enumerados"),
    ("Parar", "Stop", "Parar"),
    ("Perin · {} · sem leitura de bateria", "Perin · {} · no battery reading", "Perin · {} · sin lectura de batería"),
    ("Perin · {} · {}", "Perin · {} · {}", "Perin · {} · {}"),
    ("Perin · {} · {}% · {}", "Perin · {} · {}% · {}", "Perin · {} · {}% · {}"),
    ("Previsão", "Forecast", "Previsión"),
    ("Sem leitura de volta: lightbar e gatilho alteram o estado do controle e o Perin não restaura o anterior. Apagar e liberar voltam ao repouso.", "No read-back: lightbar and trigger change the controller state and Perin does not restore the previous one. Turning off and releasing return to rest.", "Sin lectura de vuelta: la lightbar y el gatillo cambian el estado del mando y Perin no restaura el anterior. Apagar y liberar vuelven al reposo."),
    ("Sem percentual lido ainda: previsão só com leitura real, nunca fator fixo fingindo leitura.", "No percentage read yet: forecast only with a real reading, never a fixed factor pretending to be a reading.", "Sin porcentaje leído aún: previsión solo con lectura real, nunca factor fijo fingiendo lectura."),
    ("Sem permissão para gravar o início com o Windows para todos os usuários: {}. Abra o Perin como administrador uma vez ou reinstale só para o usuário atual.", "No permission to save start with Windows for all users: {}. Open Perin as administrator once or reinstall for the current user only.", "Sin permiso para guardar el inicio con Windows para todos los usuarios: {}. Abre Perin como administrador una vez o reinstala solo para el usuario actual."),
    ("Suporte catalogado, não testado em aparelho real. Leitura, teste ao vivo e controles sem leitura de volta, ditos na tela.", "Cataloged support, not tested on real hardware. Reading, live test and controls with no read-back, said on screen.", "Soporte catalogado, no probado en dispositivo real. Lectura, prueba en vivo y controles sin lectura de vuelta, dichos en pantalla."),
    ("Suporte catalogado, não testado em aparelho real. Leitura, teste ao vivo, lightbar e gatilho adaptativo sem leitura de volta, ditos na tela do aparelho. Firmware só pelo programa oficial PlayStation Accessories.", "Cataloged support, not tested on real hardware. Reading, live test, lightbar and adaptive trigger with no read-back, said on the device screen. Firmware only through the official PlayStation Accessories program.", "Soporte catalogado, no probado en dispositivo real. Lectura, prueba en vivo, lightbar y gatillo adaptativo sin lectura de vuelta, dichos en la pantalla del dispositivo. Firmware solo por el programa oficial PlayStation Accessories."),
    ("Suporte catalogado, não testado em aparelho real: reconhecimento por USB e leitura primeiro. Escrita só onde houver prova com leitura de volta; sem essa prova, o controle fica no programa oficial da marca.", "Cataloged support, not tested on real hardware: USB recognition and reading first. Writing only where there is proof with read-back; without that proof, control stays in the official brand program.", "Soporte catalogado, no probado en dispositivo real: reconocimiento por USB y lectura primero. Escritura solo donde haya prueba con lectura de vuelta; sin esa prueba, el control queda en el programa oficial de la marca."),
    ("Tarefa PerinStartup da loja desligada.", "Store PerinStartup task off.", "Tarea PerinStartup de la tienda desactivada."),
    ("Tarefa PerinStartup da loja ligada: o Windows abre o Perin minimizado no logon.", "Store PerinStartup task on: Windows opens Perin minimized at logon.", "Tarea PerinStartup de la tienda activada: Windows abre Perin minimizado al iniciar sesión."),
    ("Tarefa PerinStartup desativada por política do computador. Só quem administra o PC pode liberar.", "PerinStartup task disabled by computer policy. Only whoever administers the PC can allow it.", "Tarea PerinStartup desactivada por política del computador. Solo quien administra el PC puede liberarla."),
    ("Tarefa PerinStartup desativada por você em Configurações, Aplicativos, Inicialização. Ligue lá ou aqui nos Ajustes para voltar.", "PerinStartup task disabled by you in Windows Settings, Apps, Startup. Turn it on there or here in Settings to bring it back.", "Tarea PerinStartup desactivada por ti en Configuración, Aplicaciones, Inicio. Actívala ahí o aquí en Ajustes para volver."),
    ("Tarefa PerinStartup ligada por política do computador. Só quem administra o PC pode desligar.", "PerinStartup task on by computer policy. Only whoever administers the PC can turn it off.", "Tarea PerinStartup activada por política del computador. Solo quien administra el PC puede desactivarla."),
    ("Teclado · {} · {}%", "Keyboard · {} · {}%", "Teclado · {} · {}%"),
    ("USB", "USB", "USB"),
    ("Vibração curta de teste, com parada automática garantida na própria thread, mesmo fechando a tela.", "Short test rumble, with automatic stop guaranteed in its own thread, even if you close the screen.", "Vibración corta de prueba, con parada automática garantizada en su propio hilo, incluso cerrando la pantalla."),
    ("baixando o instalador da versão {}: {}%", "downloading the version {} installer: {}%", "descargando el instalador de la versión {}: {}%"),
    ("baixando o instalador da versão {}…", "downloading the version {} installer…", "descargando el instalador de la versión {}…"),
    ("cabo USB carga completa", "USB cable, fully charged", "cable USB, carga completa"),
    ("cabo USB carregando", "USB cable, charging", "cable USB, cargando"),
    ("cabo presente, modo não confirmado", "cable present, mode not confirmed", "cable presente, modo no confirmado"),
    ("carregando, cabo não enumerado", "charging, cable not enumerated", "cargando, cable no enumerado"),
    ("consultando a tarefa de inicialização da loja…", "checking the store startup task…", "consultando la tarea de inicio de la tienda…"),
    ("controle Sony catalogado", "cataloged Sony controller", "mando Sony catalogado"),
    ("cores e apagar", "colors and off", "colores y apagar"),
    ("erro de bateria dito pelo aparelho, sem percentual", "battery error reported by the device, no percentage", "error de batería dicho por el dispositivo, sin porcentaje"),
    ("gatilho adaptativo alterado sem leitura de volta", "adaptive trigger changed with no read-back", "gatillo adaptativo cambiado sin lectura de vuelta"),
    ("gatilhos liberados", "triggers released", "gatillos liberados"),
    ("lightbar alterada sem leitura de volta", "lightbar changed with no read-back", "lightbar cambiada sin lectura de vuelta"),
    ("lightbar apagada", "lightbar off", "lightbar apagada"),
    ("receptor 2,4 GHz carga completa pelo cabo", "2.4 GHz receiver, fully charged over the cable", "receptor 2,4 GHz, carga completa por el cable"),
    ("receptor 2,4 GHz carregando pelo cabo", "2.4 GHz receiver, charging over the cable", "receptor 2,4 GHz, cargando por el cable"),
    ("receptor presente, teclado dormindo", "receiver present, keyboard asleep", "receptor presente, teclado dormido"),
    ("sem toque", "no touch", "sin toque"),
    ("só DualSense e Edge", "DualSense and Edge only", "solo DualSense y Edge"),
    ("toque em {} por {}", "touch at {} by {}", "toque en {} por {}"),
    ("{}% · carga completa", "{}% · fully charged", "{}% · carga completa"),
    ("{}% · carregando", "{}% · charging", "{}% · cargando"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paridade_dos_tres_idiomas() {
        let mut chaves: Vec<&str> = ENTRIES.iter().map(|e| e.0).collect();
        chaves.sort_unstable();
        chaves.dedup();
        assert_eq!(chaves.len(), ENTRIES.len(), "chave duplicada");
        for (pt, en, es) in ENTRIES {
            assert!(!pt.is_empty() && !en.is_empty() && !es.is_empty());
            for texto in [pt, en, es] {
                assert!(
                    !texto.contains('—') && !texto.contains('–'),
                    "travessão em {texto}"
                );
                assert!(
                    !texto.contains("GearFree") && !texto.contains("MouseFree"),
                    "nome antigo em {texto}"
                );
            }
            assert_eq!(
                pt.matches("{}").count(),
                en.matches("{}").count(),
                "marcadores em {pt}"
            );
            assert_eq!(
                pt.matches("{}").count(),
                es.matches("{}").count(),
                "marcadores em {pt}"
            );
        }
    }
}
