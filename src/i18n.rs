//! Três idiomas do GearFree: português, inglês e espanhol.
//! A chave é o texto em português; t() devolve no idioma atual.
//! Sem travessões em nenhum idioma.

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
    for (chave, en, es) in ENTRIES {
        if *chave == pt {
            return if lang() == Lang::En { en } else { es };
        }
    }
    pt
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
    ("receptor 2,4 GHz", "2.4 GHz receiver", "receptor 2,4 GHz"),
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
    ("Perfil GearFree", "GearFree profile", "Perfil GearFree"),
    (
        "Esse arquivo não é um perfil do GearFree.",
        "That file is not a GearFree profile.",
        "Ese archivo no es un perfil de GearFree.",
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
        "desligado, fechar encerra o GearFree",
        "off, closing quits GearFree",
        "apagado, cerrar cierra GearFree",
    ),
    ("Atualização", "Update", "Actualización"),
    ("Verificar", "Check", "Verificar"),
    ("verificando…", "checking…", "verificando…"),
    ("Diagnóstico da leitura", "Reading diagnostics", "Diagnóstico de la lectura"),
    ("respostas cruas do receptor", "raw receiver replies", "respuestas crudas del receptor"),
    ("Copiar", "Copy", "Copiar"),
    ("Diagnóstico copiado.", "Diagnostics copied.", "Diagnóstico copiado."),
    (
        "Fechar deixa o GearFree na bandeja. Sair de vez: botão direito no ícone, Sair.",
        "Closing keeps GearFree in the tray. To quit for good: right click the icon, Quit.",
        "Cerrar deja GearFree en la bandeja. Para salir del todo: clic derecho en el icono, Salir.",
    ),
    ("Idioma", "Language", "Idioma"),
    ("Sistema", "System", "Sistema"),
    (
        "segue o idioma do Windows ou o escolhido aqui",
        "follows the Windows language or the one chosen here",
        "sigue el idioma de Windows o el elegido aquí",
    ),
    (
        "Próximo módulo do GearFree. Primeiro mapeamos o protocolo com evidência e teste no seu controle, depois a tela entra com prévia aprovada. Nada de comando chutado.",
        "Next GearFree module. First we map the protocol with evidence and testing on your controller, then the screen arrives with an approved preview. No guessed commands.",
        "Próximo módulo de GearFree. Primero mapeamos el protocolo con evidencia y prueba en tu control, después la pantalla llega con vista previa aprobada. Nada de comandos adivinados.",
    ),
    ("mapeamento do protocolo: em breve", "protocol mapping: soon", "mapeo del protocolo: pronto"),
    ("Abrir", "Open", "Abrir"),
    ("Sair", "Quit", "Salir"),
    ("abrir a janela do GearFree", "open the GearFree window", "abrir la ventana de GearFree"),
    ("Bateria do M3 em {}%. Hora de carregar.", "M3 battery at {}%. Time to charge.", "Batería del M3 en {}%. Hora de cargar."),
    ("GearFree · bateria {}%", "GearFree · battery {}%", "GearFree · batería {}%"),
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
        "Instalador da versão {} baixado e aberto. Feche o GearFree pela bandeja se ele pedir.",
        "Version {} installer downloaded and opened. Close GearFree from the tray if it asks.",
        "Instalador de la versión {} descargado y abierto. Cierra GearFree desde la bandeja si lo pide.",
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
