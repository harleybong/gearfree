#![cfg_attr(windows, windows_subsystem = "windows")]

//! Perin: configurador leve e aberto para periféricos no PC,
//! mouse Darmoshark M3, teclado Attack Shark K86, controle
//! 8BitDo Pro 3 em fase 1 só leitura e Logitech HID++ por
//! descoberta de capacidades, catalogado e não testado em
//! aparelho real. Sem conta, sem
//! nuvem, tudo fica no
//! aparelho. Interface GPUI idêntica à prévia aprovada do K86
//! (previa/previa-k86.html): menu lateral inteligente por
//! aparelho, cartões em grade, janela fixa sem maximizar nem
//! tela cheia, rolagem interna sem conteúdo cortado e bandeja
//! de verdade, sumindo da barra de tarefas ao fechar.
//!
//! Renomeação GearFree para Perin: nome visível novo em janela,
//! bandeja, notificações e perfil exportado, mantendo a leitura
//! da configuração antiga em %APPDATA%\GearFree quando a pasta
//! do Perin ainda não existe, e a atualização tentando primeiro
//! o repositório novo e depois o antigo.
//!
//! Instalação da Microsoft Store, com identidade de pacote, não
//! briga com a loja: atualização pela loja sem baixar instalador
//! do GitHub, sem gravar chave Run e sem registrar AUMID próprio.
//! Instalação pelo GitHub pergunta no instalador se é só para o
//! usuário atual ou para todos, e a atualização dentro do app
//! reabre o instalador no mesmo escopo já instalado, sem trocar
//! de escopo em silêncio nem duplicar a instalação.

mod atualizacao;
mod bateria;
mod controller;
mod device;
mod headset;
mod i18n;
use i18n::{apply_preference, t, tf};
mod k86;
mod logitech;
mod protocol;
mod sonda;
mod sony;
mod startup_task;

use controller::{CoarseBattery, ControllerState, Transport as CtrlTransport};
use device::{Command, Connection, MouseState};
use gpui::{
    div, ease_out_quint, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb, size,
    Animation, AnimationExt, App, Application, Bounds, Context, FontWeight, Point, ScrollHandle,
    TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use headset::{Familia, Semana1State};
use k86::{K86State, Lighting, MacroEvent};
use logitech::{LogitechState, Transport as LogiTransport};
use protocol::{DPI_LEVELS, RATES_HZ};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Repositório do GitHub, mantido por compatibilidade na
/// renomeação; o instalador novo é Perin-<versão>-instalador.exe.
const REPO: &str = "harleybong/gearfree";
/// Identidade própria nas notificações do Windows. Sem AUMID o
/// toast caía no caminho do PowerShell e o cabeçalho mostrava
/// Windows PowerShell em vez do app, relato de 2026-12-21.
const APP_ID: &str = "HarleyNascimento.Perin";
/// Página oficial de downloads da Darmoshark para o M3, para
/// firmware só pelo programa oficial, sem gravar com chute.
const DARMOSHARK_DOWNLOADS: &str = "https://www.darmoshark.cn/qudongxiazai/45.html";
/// Ultimate Software V2 oficial da 8BitDo: firmware, perfis e
/// remapeamento do Pro 3 só por lá nesta fase, sem gravar com chute.
const ULTIMATE_SOFTWARE_V2: &str = "https://app.8bitdo.com/Ultimate-Software-V2";

// Paleta verde-água e grafite da prévia aprovada.
const FUNDO: u32 = 0x071018;
const CARTAO: u32 = 0x101827;
const CARTAO_ALTO: u32 = 0x16202e;
const CARTAO_HOVER: u32 = 0x1a2a3a;
const BORDA: u32 = 0x22303f;
const BORDA_HOVER: u32 = 0x2e5a52;
const TEXTO: u32 = 0xeef1ff;
const SUAVE: u32 = 0x8b93b8;
const ACENTO: u32 = 0x00bfa6;
const ACENTO_CLARO: u32 = 0x35e0b0;
const VERDE_ESCURO: u32 = 0x0c3a34;
const AMARELO: u32 = 0xffd166;
const VERMELHO: u32 = 0xff5c5c;
const NIVEL_CORES: [u32; DPI_LEVELS] = [0xff5c5c, 0x4da3ff, 0x35d07f, 0xc084fc, 0xffd166];
const NIVEL_NOMES: [&str; DPI_LEVELS] = ["vermelho", "azul", "verde", "roxo", "amarelo"];
/// Cores oferecidas para iluminação e pintura de teclas, as da
/// prévia aprovada.
const CORES_K86: [(u8, u8, u8); 6] = [
    (0x00, 0xbf, 0xa6),
    (0x35, 0xe0, 0xb0),
    (0x4d, 0xa3, 0xff),
    (0xc0, 0x84, 0xfc),
    (0xff, 0x5c, 0x5c),
    (0xff, 0xd1, 0x66),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Device {
    Mouse,
    Keyboard,
    Controller,
    Logitech,
    Headset,
    Webcam,
    Microfone,
    Powerplay,
    Sony,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Inicio,
    Dpi,
    Botoes,
    Perfis,
    KbGeral,
    KbLuz,
    KbTeclas,
    KbMapa,
    KbMacros,
    KbTela,
    Ajustes,
    Controle,
    Logitech,
    Headset,
    Webcam,
    Microfone,
    Powerplay,
    Sony,
}

impl Page {
    fn device(self) -> Device {
        match self {
            Page::Inicio | Page::Dpi | Page::Botoes | Page::Perfis => Device::Mouse,
            Page::KbGeral
            | Page::KbLuz
            | Page::KbTeclas
            | Page::KbMapa
            | Page::KbMacros
            | Page::KbTela => Device::Keyboard,
            Page::Controle => Device::Controller,
            Page::Logitech => Device::Logitech,
            Page::Headset => Device::Headset,
            Page::Webcam => Device::Webcam,
            Page::Microfone => Device::Microfone,
            Page::Powerplay => Device::Powerplay,
            Page::Sony => Device::Sony,
            // Ajustes é compartilhado e segue o aparelho escolhido.
            Page::Ajustes => Device::Mouse,
        }
    }
}

/// Regra do menu lateral, pedido dele em 2026-12-22 com
/// captura: só aparelho conectado de verdade aparece.
/// Catalogado ausente some e marca sem aparelho, como
/// Logitech sem ligação, nunca aparece. Receptor sozinho
/// não é aparelho conectado.
fn aparelhos_no_menu(conectados: [(bool, Device); 9]) -> Vec<Device> {
    conectados
        .into_iter()
        .filter(|(ligado, _)| *ligado)
        .map(|(_, aparelho)| aparelho)
        .collect()
}

/// Aba interna da tela do controle, no estilo do Ultimate
/// Software V2 aprovado na prévia do Pro 3.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CtrlTab {
    Controle,
    Teste,
    Ajustes,
}

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "system".into()
}

fn default_profile_names() -> Vec<String> {
    vec!["Trabalho".into(), "Jogo".into(), "Edição".into()]
}

fn default_tray_mode() -> String {
    "all".into()
}

fn default_tray_device() -> String {
    "mouse".into()
}

fn default_low_battery_threshold() -> u8 {
    20
}

/// Configurações com padrão em todos os campos: um config.json
/// antigo, sem um campo novo, nunca mais derruba a leitura
/// inteira e volta tudo ao padrão sem aviso, que era uma das
/// causas prováveis do não iniciar com o Windows.
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Settings {
    #[serde(default)]
    start_with_windows: bool,
    #[serde(default = "default_true")]
    close_to_tray: bool,
    #[serde(default = "default_true")]
    low_battery_alert: bool,
    #[serde(default = "default_low_battery_threshold")]
    low_battery_threshold: u8,
    #[serde(default = "default_language")]
    language: String,
    #[serde(default = "default_profile_names")]
    profile_names: Vec<String>,
    /// Bandeja: "all" mostra um ícone por aparelho conectado;
    /// "single" mostra só o aparelho de `tray_device`.
    #[serde(default = "default_tray_mode")]
    tray_battery_mode: String,
    #[serde(default = "default_tray_device")]
    tray_device: String,
    /// Aparelhos com ícone de bateria na bandeja, um interruptor
    /// por aparelho. `None` é config antiga, derivada do modo e
    /// do aparelho único na leitura; lista vazia é nenhuma.
    #[serde(default)]
    tray_devices: Option<Vec<String>>,
    /// Controle com dock de carregamento: com dock, sem previsão
    /// de bateria, só percentual e carregando; sem dock, previsão
    /// aprendida normal. Escolha do usuário, ordem de 2026-12-20.
    #[serde(default = "default_true")]
    controller_use_dock: bool,
    /// Previsão de bateria aprendida ligada ou desligada.
    #[serde(default = "default_true")]
    battery_forecast_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            close_to_tray: true,
            low_battery_alert: true,
            low_battery_threshold: default_low_battery_threshold(),
            language: default_language(),
            profile_names: default_profile_names(),
            tray_battery_mode: default_tray_mode(),
            tray_device: default_tray_device(),
            tray_devices: None,
            controller_use_dock: true,
            battery_forecast_enabled: true,
        }
    }
}

impl Settings {
    fn base_dir() -> std::path::PathBuf {
        #[cfg(windows)]
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE").map(|perfil| {
                    std::path::PathBuf::from(perfil)
                        .join("AppData")
                        .join("Roaming")
                })
            })
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        #[cfg(not(windows))]
        let base = std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join(".config"))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        base
    }

    /// Pasta nova do Perin. É aqui que tudo é gravado daqui em
    /// diante.
    pub(crate) fn dir() -> std::path::PathBuf {
        Self::base_dir().join("Perin")
    }

    /// Pasta antiga do GearFree, só para leitura de migração.
    fn dir_antiga() -> std::path::PathBuf {
        Self::base_dir().join("GearFree")
    }

    fn path() -> std::path::PathBuf {
        Self::dir().join("config.json")
    }

    fn path_antigo() -> std::path::PathBuf {
        Self::dir_antiga().join("config.json")
    }

    /// Lê a configuração do Perin; se ela ainda não existe, lê a
    /// do GearFree para a renomeação não perder nada. Devolve
    /// se algum arquivo existia e se ele estava ilegível:
    /// config corrompido não é escolha desligada, e a autocura
    /// não pode apagar o início com o Windows por causa dele.
    fn load() -> (Self, bool, bool) {
        for caminho in [Self::path(), Self::path_antigo()] {
            match std::fs::read_to_string(&caminho) {
                Ok(texto) => {
                    if let Ok(mut settings) = serde_json::from_str::<Settings>(&texto) {
                        if settings.tray_devices.is_none() {
                            settings.tray_devices = Some(if settings.tray_battery_mode == "all" {
                                vec![
                                    "mouse".into(),
                                    "keyboard".into(),
                                    "controller".into(),
                                    "logitech".into(),
                                    "headset".into(),
                                    "sony".into(),
                                ]
                            } else {
                                vec![settings.tray_device.clone()]
                            });
                        }
                        // Quem tinha todas as baterias da bandeja
                        // ganha o headset da semana 1 sem precisar
                        // caçar o interruptor novo nos Ajustes.
                        if let Some(lista) = settings.tray_devices.as_mut() {
                            let todas_antigas = ["mouse", "keyboard", "controller", "logitech"]
                                .iter()
                                .all(|d| lista.iter().any(|x| x == d));
                            if todas_antigas && !lista.iter().any(|x| x == "headset") {
                                lista.push("headset".into());
                            }
                            // Semana 2 Sony: quem tinha todas as
                            // baterias ganha o controle Sony sem
                            // caçar o interruptor novo.
                            let todas_semana1 =
                                ["mouse", "keyboard", "controller", "logitech", "headset"]
                                    .iter()
                                    .all(|d| lista.iter().any(|x| x == d));
                            if todas_semana1 && !lista.iter().any(|x| x == "sony") {
                                lista.push("sony".into());
                            }
                        }
                        return (settings, true, false);
                    }
                    registrar_abertura(
                        "config ilegivel, usando padroes sem apagar o arquivo nem o autostart",
                    );
                    return (Settings::default(), true, true);
                }
                Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => continue,
                Err(erro) => {
                    registrar_abertura(&format!(
                        "config nao lido ({erro}), sem apagar o autostart"
                    ));
                    return (Settings::default(), true, true);
                }
            }
        }
        (Settings::default(), false, false)
    }

    /// Grava sempre na pasta do Perin e devolve o erro em vez de
    /// descartar em silêncio.
    fn save(&self) -> Result<(), String> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Escrita atômica: temporário na mesma pasta, sincroniza
        // e renomeia. Truncar no lugar deixava config corrompido
        // se o PC caísse no meio, e config corrompido apagava o
        // início com o Windows na abertura seguinte.
        let temporario = path.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut arquivo = std::fs::File::create(&temporario).map_err(|e| e.to_string())?;
            arquivo
                .write_all(text.as_bytes())
                .map_err(|e| e.to_string())?;
            arquivo.sync_all().map_err(|e| e.to_string())?;
        }
        std::fs::rename(&temporario, &path).map_err(|e| e.to_string())
    }

    /// Aparelhos escolhidos para a bandeja, já migrados.
    fn tray_devices(&self) -> Vec<String> {
        self.tray_devices.clone().unwrap_or_else(|| {
            vec![
                "mouse".into(),
                "keyboard".into(),
                "controller".into(),
                "logitech".into(),
                "headset".into(),
                "sony".into(),
            ]
        })
    }

    fn save_or_notice(&self, notice: &mut Option<(Option<Device>, bool, String)>) {
        if let Err(e) = self.save() {
            registrar_abertura(&format!("erro ao salvar config: {e}"));
            *notice = Some((
                None,
                false,
                t("Não consegui salvar as configurações.").into(),
            ));
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ProfileFile {
    dpi_levels: [u16; DPI_LEVELS],
    active_level: usize,
    rate_hz: u16,
    lift_off_high: bool,
    debounce_ms: u8,
    #[serde(default)]
    profile_names: Vec<String>,
}

/// Um ícone da bandeja por aparelho, com a última chave desenhada
/// para não redesenhar à toa quando nada mudou.
#[cfg(windows)]
struct TraySlot {
    /// Ícone próprio do app, sempre presente, ou de bateria.
    app: bool,
    device: Device,
    icon: Option<tray_icon::TrayIcon>,
    last_key: String,
    last_tooltip: String,
    /// Novas tentativas quando o Explorer ainda não aceitou o
    /// ícone no logon. Sem isto, uma falha na abertura escondia
    /// o Perin a sessão inteira, parecendo que não iniciou.
    tentativas: u32,
    proxima_tentativa: Instant,
    presente_na_bandeja: bool,
}

/// Estado do envio de imagem para a tela TFT na interface.
struct EnvioImagem {
    percentual: u8,
    preparando: bool,
    progresso_rx: Receiver<k86::ProgressoImagem>,
    cancelado: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// Mensagens da atualização para a interface: progresso do
/// download com percentual e o fim, com o status final. O mesmo
/// botão Verificar tenta de novo depois de qualquer fim.
enum AtualizacaoMsg {
    Progresso {
        percentual: Option<u8>,
        texto: String,
    },
    Fim(String),
}

struct Perin {
    page: Page,
    device: Device,
    /// Desde quando o aparelho selecionado está ausente, para
    /// trocar de tela só depois de uma folga curta e não
    /// piscar na troca de transporte.
    device_absent_since: Option<Instant>,
    /// Sobe a cada troca de aba ou aparelho e reinicia a animação
    /// de entrada da tela, igual à prévia.
    page_seq: u64,
    scroll: ScrollHandle,
    settings: Settings,
    cmd_tx: Sender<Command>,
    rep_rx: Receiver<device::Report>,
    kb_cmd_tx: Sender<k86::Command>,
    kb_rep_rx: Receiver<k86::Report>,
    kb_battery_rx: Receiver<k86::BatteryReading>,
    kb_battery_known: Option<(u8, u64)>,
    /// Máquina de estados única do K86: modo ativo provável,
    /// cabo presente, receptor online e vínculo, carregando e
    /// inferido, cada evidência com fonte, hora e sequência.
    /// Leitura velha nunca sobrescreve a nova.
    kb_maquina: k86::MaquinaK86,
    kb_stats_stream: bool,
    /// Próximo envio de estatísticas, um por segundo com a
    /// fase mantida entre os tiques da interface.
    kb_stats_next: Instant,
    /// Um envio de estatísticas por vez: sem isso, imagem ou
    /// leitura longa enfileirava pacotes velhos atrás dela.
    kb_stats_inflight: bool,
    mouse: MouseState,
    kb: K86State,
    levels: [u16; DPI_LEVELS],
    active_level: usize,
    rate_index: usize,
    lift_off_high: bool,
    debounce_ms: u8,
    fine_dpi: u16,
    editor_dirty: bool,
    /// Aviso com o aparelho dono: aviso do teclado nunca aparece
    /// na tela do mouse, e vice-versa. `None` é aviso geral.
    notice: Option<(Option<Device>, bool, String)>,
    update_status: String,
    update_rx: Option<Receiver<AtualizacaoMsg>>,
    /// Percentual do download da atualização, para a barra de
    /// progresso dos Ajustes. Sem download, nada.
    update_progresso: Option<u8>,
    last_refresh: Instant,
    kb_last_refresh: Instant,
    low_battery_warned: bool,
    battery_history: Vec<(u64, u8, bool)>,
    /// Histórico próprio do teclado para a previsão aprendida,
    /// alimentado pela leitura do receptor 2,4 GHz.
    kb_battery_history: Vec<(u64, u8, bool)>,
    /// Carga inferida por evidência: bateria subiu entre leituras
    /// com o receptor ativo, mesmo sem aparelho cabo enumerado.
    charging_inferred: bool,
    last_battery_seen: Option<u8>,
    battery_base: Option<u8>,
    /// Última bateria conhecida do mouse com a hora da leitura.
    /// Quando uma rodada não lê a identidade, a tela mantém o
    /// valor marcado como leitura antiga em vez de fingir novo.
    mouse_battery_known: Option<(u8, u64)>,
    mouse_battery_stale: bool,
    /// Rascunhos do teclado: edição pendente manda e a leitura
    /// periódica não desfaz o que ainda não foi salvo.
    kb_light: Lighting,
    kb_side: Lighting,
    kb_light_dirty: bool,
    kb_side_dirty: bool,
    kb_paint_color: (u8, u8, u8),
    kb_painted: Vec<(u8, (u8, u8, u8))>,
    kb_paint_dirty: bool,
    kb_fn_layer: bool,
    kb_selected_slot: Option<u8>,
    kb_pending_action: Option<[u8; 4]>,
    kb_macro_index: u8,
    kb_macro_events: Vec<MacroEvent>,
    kb_macro_repeat: u16,
    kb_macro_dirty: bool,
    kb_macro_recording: bool,
    kb_macro_last: Option<Instant>,
    /// O que a tela TFT está mostrando, pelo último comando que
    /// deu certo nesta sessão.
    kb_screen_label: &'static str,
    /// Envio de imagem em andamento: progresso, canal e
    /// cancelamento. A interface nunca espera o envio.
    kb_imagem: Option<EnvioImagem>,
    kb_debounce_dirty: bool,
    kb_debounce_ms: u8,
    /// Controle 8BitDo Pro 3, fase 1 só leitura: estado vindo da
    /// thread de presença, histórico próprio de bateria real e
    /// teste ao vivo que fecha pelo X.
    ctrl_cmd_tx: Sender<controller::Command>,
    ctrl_rx: Receiver<ControllerState>,
    ctrl: ControllerState,
    ctrl_battery_history: Vec<(u64, u8, bool)>,
    ctrl_low_battery_warned: bool,
    ctrl_tab: CtrlTab,
    ctrl_rumble_until: Option<Instant>,
    /// Ritmo rápido do controle já pedido à thread, para só
    /// mandar comando quando a página ou a visibilidade muda.
    ctrl_rapido: bool,
    /// Logitech HID++ por descoberta de capacidades, catalogado
    /// e não testado: estado da thread de sonda, histórico
    /// próprio só com percentual real e aviso de escrita
    /// experimental mostrado uma vez por sequência.
    logi_cmd_tx: Sender<logitech::Command>,
    logi_rx: Receiver<LogitechState>,
    logi: LogitechState,
    logi_battery_history: Vec<(u64, u8, bool)>,
    logi_low_battery_warned: bool,
    logi_notice_seq: u64,
    /// Semana 1 de marcas: headset USB, webcam, microfone e
    /// Powerplay por reconhecimento HID, catalogado e não
    /// testado, com histórico próprio de bateria do headset.
    s1_cmd_tx: Sender<headset::Command>,
    s1_rx: Receiver<Semana1State>,
    s1: Semana1State,
    s1_battery_history: Vec<(u64, u8, bool)>,
    s1_low_battery_warned: bool,
    /// Semana 2 Sony: DualSense, Edge e DualShock 4 catalogados,
    /// não testados, com histórico próprio de bateria.
    sony_cmd_tx: Sender<sony::Command>,
    sony_rx: Receiver<sony::SonyState>,
    sony: sony::SonyState,
    sony_battery_history: Vec<(u64, u8, bool)>,
    sony_low_battery_warned: bool,
    sony_notice_seq: u64,
    sony_rapido: bool,
    /// Contextos já pedidos às threads do mouse e do teclado,
    /// para só mandar comando quando a página muda.
    mouse_pagina: bool,
    kb_pagina: bool,
    autostart_status: String,
    /// Estado real do início com o Windows quando conhecido:
    /// registro conferido ou tarefa da loja lida. O interruptor
    /// reflete o real, não só a opção salva.
    autostart_real: Option<bool>,
    /// Consulta e troca da StartupTask da loja fora da interface.
    autostart_rx: Option<Receiver<(Result<bool, String>, String)>>,
    /// Desde quando a janela está escondida sem bandeja, para
    /// mostrar a janela uma vez em vez de ficar invisível.
    sem_bandeja_desde: Option<Instant>,
    mostrou_sem_bandeja: bool,
    #[cfg(windows)]
    tray_slots: Vec<TraySlot>,
    /// Assinatura do que a bandeja mostra e quantos ícones
    /// estavam presentes: sem mudança, o poll não remonta
    /// tooltips nem previsões a cada 400 ms.
    #[cfg(windows)]
    tray_assinatura: Option<u64>,
    #[cfg(windows)]
    tray_criados: usize,
}

impl Perin {
    fn new(cx: &mut Context<Self>, settings: Settings, autostart: (String, bool)) -> Self {
        let (autostart_status, autostart_ok) = autostart;
        let (cmd_tx, rep_rx) = device::spawn();
        let _ = cmd_tx.send(Command::Refresh);
        let (kb_cmd_tx, kb_rep_rx) = k86::spawn();
        let kb_battery_rx = k86::spawn_battery();
        let (ctrl_cmd_tx, ctrl_rx) = controller::spawn();
        let (logi_cmd_tx, logi_rx) = logitech::spawn();
        let (s1_cmd_tx, s1_rx) = headset::spawn();
        let (sony_cmd_tx, sony_rx) = sony::spawn();
        let _ = kb_cmd_tx.send(k86::Command::Refresh);
        // Instalado pela loja, o estado real da StartupTask é
        // lido fora da interface e o interruptor passa a refletir
        // a tarefa, não só a opção salva.
        let autostart_rx = if instalado_pela_loja() {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(ler_startup_task());
            });
            Some(rx)
        } else {
            None
        };
        // Captura de macro pelo teclado do PC, só enquanto a
        // gravação está ligada na tela de macros do K86.
        cx.observe_keystrokes(|app: &mut Perin, event, _window, cx| {
            if !app.kb_macro_recording {
                return;
            }
            if let Some(usage) = usage_from_key(&event.keystroke.key) {
                let agora = Instant::now();
                let delay = app
                    .kb_macro_last
                    .map(|antes| agora.duration_since(antes).as_millis().min(60_000) as u16)
                    .unwrap_or(0);
                app.kb_macro_last = Some(agora);
                app.kb_macro_events.push(MacroEvent {
                    code: usage,
                    pressed: true,
                    delay_ms: delay,
                });
                app.kb_macro_events.push(MacroEvent {
                    code: usage,
                    pressed: false,
                    delay_ms: 50,
                });
                app.kb_macro_dirty = true;
                cx.notify();
            }
        })
        .detach();
        // Laço de leitura: relatórios dos aparelhos, atualização,
        // vigia de bateria, visibilidade desejada e bandeja, sem
        // travar a interface.
        cx.spawn(async move |this, cx| {
            let mut ciclos = 0u32;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                ciclos += 1;
                // Redesenho só com mudança: antes eram dois
                // redesenhos e meio por segundo para sempre,
                // mesmo escondido na bandeja. Visível, um
                // redesenho de segurança a cada 2 s mantém
                // textos de hora e previsão frescos.
                let seguranca = ciclos.is_multiple_of(5);
                if this
                    .update(cx, |app, cx| {
                        let mudou = app.poll();
                        if mudou || (seguranca && visibilidade_desejada()) {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        // Tela do controle no ritmo do botão: a cada 16 ms
        // drena o estado novo e redesenha só se mudou. Fora
        // da página do controle não faz nada. Era o ciclo de
        // 400 ms que fazia o aperto aparecer atrasado.
        cx.spawn(async move |this, cx| {
            // Fora da página do controle o laço dorme: acordar
            // 62 vezes por segundo só para conferir a página
            // era desperdício em qualquer outra tela e na
            // bandeja. Na página, 16 ms como antes.
            let mut espera = 100u64;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(espera))
                    .await;
                match this.update(cx, |app, cx| {
                    if app.device == Device::Controller && visibilidade_desejada() {
                        if app.drenar_controle() {
                            cx.notify();
                        }
                        16
                    } else if app.device == Device::Sony && visibilidade_desejada() {
                        if app.drenar_sony() {
                            cx.notify();
                        }
                        16
                    } else {
                        100
                    }
                }) {
                    Ok(proxima) => espera = proxima,
                    Err(_) => break,
                }
            }
        })
        .detach();
        Self {
            page: Page::Inicio,
            device: Device::Mouse,
            device_absent_since: None,
            page_seq: 0,
            scroll: ScrollHandle::new(),
            settings,
            cmd_tx,
            rep_rx,
            kb_cmd_tx,
            kb_rep_rx,
            kb_battery_rx,
            kb_battery_known: None,
            kb_maquina: k86::MaquinaK86::default(),
            kb_stats_stream: false,
            kb_stats_next: Instant::now(),
            kb_stats_inflight: false,
            mouse: MouseState::default(),
            kb: K86State::default(),
            levels: [400, 800, 1600, 3200, 4800],
            active_level: 2,
            rate_index: 2,
            lift_off_high: false,
            debounce_ms: 8,
            fine_dpi: 1600,
            editor_dirty: false,
            notice: if autostart_ok || autostart_status.is_empty() {
                None
            } else {
                Some((None, false, autostart_status.clone()))
            },
            update_status: if instalado_pela_loja() {
                tf("versão {}, instalação da Microsoft Store", &[VERSION])
            } else {
                tf("versão {}", &[VERSION])
            },
            update_rx: None,
            update_progresso: None,
            last_refresh: Instant::now(),
            kb_last_refresh: Instant::now(),
            low_battery_warned: false,
            battery_history: load_battery_history("battery-history.json"),
            kb_battery_history: load_battery_history("battery-history-k86.json"),
            charging_inferred: false,
            last_battery_seen: None,
            battery_base: None,
            mouse_battery_known: None,
            mouse_battery_stale: false,
            kb_light: Lighting::default(),
            kb_side: Lighting::default(),
            kb_light_dirty: false,
            kb_side_dirty: false,
            kb_paint_color: CORES_K86[1],
            kb_painted: Vec::new(),
            kb_paint_dirty: false,
            kb_fn_layer: false,
            kb_selected_slot: None,
            kb_pending_action: None,
            kb_macro_index: 0,
            kb_macro_events: Vec::new(),
            kb_macro_repeat: 1,
            kb_macro_dirty: false,
            kb_macro_recording: false,
            kb_macro_last: None,
            kb_screen_label: "relógio e bateria",
            kb_imagem: None,
            kb_debounce_dirty: false,
            kb_debounce_ms: 0,
            ctrl_cmd_tx,
            ctrl_rx,
            ctrl: ControllerState::default(),
            ctrl_battery_history: load_battery_history("battery-history-pro3.json"),
            ctrl_low_battery_warned: false,
            ctrl_tab: CtrlTab::Controle,
            ctrl_rumble_until: None,
            ctrl_rapido: false,
            logi_cmd_tx,
            logi_rx,
            logi: LogitechState::default(),
            logi_battery_history: load_battery_history("battery-history-logitech.json"),
            logi_low_battery_warned: false,
            logi_notice_seq: 0,
            s1_cmd_tx,
            s1_rx,
            s1: Semana1State::default(),
            s1_battery_history: load_battery_history("battery-history-headset.json"),
            s1_low_battery_warned: false,
            sony_cmd_tx,
            sony_rx,
            sony: sony::SonyState::default(),
            sony_battery_history: load_battery_history("battery-history-sony.json"),
            sony_low_battery_warned: false,
            sony_notice_seq: 0,
            sony_rapido: false,
            mouse_pagina: true,
            kb_pagina: false,
            autostart_status,
            autostart_real: autostart_real_registro(),
            autostart_rx,
            sem_bandeja_desde: None,
            mostrou_sem_bandeja: false,
            #[cfg(windows)]
            tray_slots: Vec::new(),
            #[cfg(windows)]
            tray_assinatura: None,
            #[cfg(windows)]
            tray_criados: 0,
        }
    }

    fn go(&mut self, page: Page) {
        // Sair da tela do controle para a vibração de teste na
        // hora, sem depender do prazo automático da thread.
        if page != Page::Controle && self.ctrl_rumble_until.is_some() {
            self.ctrl_rumble_until = None;
            let _ = self.ctrl_cmd_tx.send(controller::Command::RumbleStop);
        }
        if page != Page::Sony && self.sony.rumble_active {
            let _ = self.sony_cmd_tx.send(sony::Command::RumbleStop);
        }
        if page != Page::Ajustes {
            self.device = page.device();
        }
        if self.page != page {
            self.page = page;
            self.page_seq += 1;
            self.scroll.set_offset(Point::new(px(0.0), px(0.0)));
        }
        if page == Page::Controle {
            self.ctrl_rapido = true;
            let _ = self.ctrl_cmd_tx.send(controller::Command::SetFast(true));
            let _ = self.ctrl_cmd_tx.send(controller::Command::Refresh);
        }
        if page == Page::Logitech {
            let _ = self.logi_cmd_tx.send(logitech::Command::Refresh);
        }
        if page == Page::Sony {
            self.sony_rapido = true;
            let _ = self.sony_cmd_tx.send(sony::Command::SetFast(true));
            let _ = self.sony_cmd_tx.send(sony::Command::Refresh);
        }
        // Foto completa ao entrar na tela do aparelho: mouse e
        // teclado leem leve fora das próprias telas e completo
        // ao entrar, otimização 2 da auditoria.
        if page.device() == Device::Mouse && page != Page::Ajustes {
            self.last_refresh = Instant::now();
            let _ = self.cmd_tx.send(Command::Refresh);
        }
        self.atualizar_contextos();
        if matches!(
            page,
            Page::Headset | Page::Webcam | Page::Microfone | Page::Powerplay
        ) {
            let _ = self.s1_cmd_tx.send(headset::Command::Refresh);
            let _ = self.logi_cmd_tx.send(logitech::Command::Refresh);
        }
        if self.device == Device::Keyboard
            && page != Page::Ajustes
            && self.kb_last_refresh.elapsed() > Duration::from_secs(5)
        {
            self.kb_last_refresh = Instant::now();
            let _ = self.kb_cmd_tx.send(k86::Command::Refresh);
        }
    }

    /// Contexto das threads do mouse e do teclado: página do
    /// aparelho na tela ou não. A sonda de presença só dispara
    /// foto completa com a página dele visível; fora dela, a
    /// leitura leve reconhece sem pesar.
    fn atualizar_contextos(&mut self) {
        let mouse_pagina = self.device == Device::Mouse && self.page != Page::Ajustes;
        if mouse_pagina != self.mouse_pagina {
            self.mouse_pagina = mouse_pagina;
            let _ = self.cmd_tx.send(Command::Contexto {
                pagina_mouse: mouse_pagina,
            });
        }
        let kb_pagina = self.device == Device::Keyboard && self.page != Page::Ajustes;
        if kb_pagina != self.kb_pagina {
            self.kb_pagina = kb_pagina;
            let _ = self.kb_cmd_tx.send(k86::Command::Contexto {
                pagina_teclado: kb_pagina,
            });
        }
    }

    fn select_device(&mut self, device: Device) {
        self.device = device;
        let page = match device {
            Device::Mouse => Page::Inicio,
            Device::Keyboard => Page::KbGeral,
            Device::Controller => Page::Controle,
            Device::Logitech => Page::Logitech,
            Device::Headset => Page::Headset,
            Device::Webcam => Page::Webcam,
            Device::Microfone => Page::Microfone,
            Device::Powerplay => Page::Powerplay,
            Device::Sony => Page::Sony,
        };
        self.go(page);
        self.device = device;
    }

    /// Conectado de verdade, por aparelho: mouse com ligação
    /// ou cabo enumerado, teclado com sessão, bateria online
    /// ou cabo, controle conectado incluindo o dock, e
    /// Logitech só com ping e identidade lidos. Receptor
    /// sozinho e catalogado ausente não contam.
    fn device_connected(&self, device: Device) -> bool {
        match device {
            Device::Mouse => {
                matches!(
                    self.mouse.connection,
                    Connection::Receiver | Connection::Cable
                ) || self.mouse.cable_present
            }
            Device::Keyboard => {
                self.kb.connected || self.kb_maquina.receptor_online() || self.kb_no_cabo()
            }
            Device::Sony => self.sony.connected,
            Device::Controller => self.ctrl.connected,
            // Headset ou Powerplay Logitech aparece na tela da
            // família dele, sem duplicar a entrada Logitech.
            Device::Logitech => self.logi.connected && !self.logi_eh_semana1(),
            Device::Headset => self.s1.da_familia(Familia::Headset).is_some(),
            Device::Webcam => self.s1.da_familia(Familia::Webcam).is_some(),
            Device::Microfone => self.s1.da_familia(Familia::Microfone).is_some(),
            Device::Powerplay => self.s1.da_familia(Familia::Powerplay).is_some(),
        }
    }

    /// O aparelho HID++ lido é o mesmo headset ou Powerplay da
    /// semana 1: mesmo PID enumerado, ou feature de áudio de
    /// headset declarada com headset Logitech presente.
    fn logi_eh_semana1(&self) -> bool {
        if !self.logi.connected && !self.logi.present {
            return false;
        }
        self.s1.aparelhos.iter().any(|a| {
            a.vid == logitech::VID_LOGITECH
                && matches!(a.familia, Familia::Headset | Familia::Powerplay)
                && (a.pid == self.logi.pid || self.logi.kind == logitech::Kind::Headset)
        })
    }

    fn menu_devices(&self) -> Vec<Device> {
        aparelhos_no_menu([
            (self.device_connected(Device::Mouse), Device::Mouse),
            (self.device_connected(Device::Keyboard), Device::Keyboard),
            (
                self.device_connected(Device::Controller),
                Device::Controller,
            ),
            (self.device_connected(Device::Logitech), Device::Logitech),
            (self.device_connected(Device::Headset), Device::Headset),
            (self.device_connected(Device::Webcam), Device::Webcam),
            (self.device_connected(Device::Microfone), Device::Microfone),
            (self.device_connected(Device::Powerplay), Device::Powerplay),
            (self.device_connected(Device::Sony), Device::Sony),
        ])
    }

    /// Aparelho selecionado que desconectou some do menu,
    /// então a tela acompanha: depois de uma folga curta
    /// contra a tremida da troca de transporte, vai para o
    /// primeiro conectado, ou para Ajustes se nenhum estiver.
    /// Em Ajustes por escolha dele, nada é puxado.
    fn ajustar_aparelho_selecionado(&mut self) {
        if self.page == Page::Ajustes || self.device_connected(self.device) {
            self.device_absent_since = None;
            return;
        }
        let desde = *self.device_absent_since.get_or_insert_with(Instant::now);
        if desde.elapsed() < Duration::from_millis(2500) {
            return;
        }
        self.device_absent_since = None;
        match self.menu_devices().first() {
            Some(destino) => self.select_device(*destino),
            None => self.go(Page::Ajustes),
        }
    }

    /// Drena o estado do controle. Separado do poll geral
    /// para a tela do controle responder no ritmo do botão,
    /// sem esperar o ciclo de 400 ms do resto do app.
    fn drenar_controle(&mut self) -> bool {
        let mut mudou = false;
        while let Ok(estado) = self.ctrl_rx.try_recv() {
            mudou = true;
            self.ctrl = estado;
            // Histórico só com percentual real do modo D, nunca
            // com o nível grosseiro do XInput virando número.
            if let Some(b) = self.ctrl.battery {
                record_ctrl_battery(self, b);
                if self.settings.low_battery_alert && !self.ctrl.charging {
                    let limite = self.settings.low_battery_threshold.max(5);
                    if b < limite && !self.ctrl_low_battery_warned {
                        self.ctrl_low_battery_warned = true;
                        notify_low_battery(&tf(
                            "Bateria do 8BitDo Pro 3 em {}%. Hora de carregar.",
                            &[&b.to_string()],
                        ));
                    } else if b >= limite + 5 {
                        self.ctrl_low_battery_warned = false;
                    }
                }
            }
            if !self.ctrl.connected {
                self.ctrl_rumble_until = None;
            }
        }
        mudou
    }

    /// Drena o estado Sony, igual ao controle: histórico só com
    /// percentual lido, aviso de escrita uma vez por sequência e
    /// bateria fraca com a identidade do Perin.
    fn drenar_sony(&mut self) -> bool {
        let mut mudou = false;
        while let Ok(estado) = self.sony_rx.try_recv() {
            mudou = true;
            self.sony = estado;
            if let Some(b) = self.sony.bateria {
                record_sony_battery(self, b);
                if self.settings.low_battery_alert && !self.sony.carregando {
                    let limite = self.settings.low_battery_threshold.max(5);
                    if b < limite && !self.sony_low_battery_warned {
                        self.sony_low_battery_warned = true;
                        let nome = self.sony.modelo.map(|m| m.nome()).unwrap_or("Sony");
                        notify_low_battery(&tf(
                            "Bateria do {} em {}%. Hora de carregar.",
                            &[nome, &b.to_string()],
                        ));
                    } else if b >= limite + 5 {
                        self.sony_low_battery_warned = false;
                    }
                }
            }
            if let Some((seq, ok, chave, detalhe)) = &self.sony.aviso {
                if *seq != self.sony_notice_seq {
                    self.sony_notice_seq = *seq;
                    let texto = if detalhe.is_empty() {
                        t(chave).to_string()
                    } else {
                        tf(chave, &[detalhe])
                    };
                    self.notice = Some((Some(Device::Sony), *ok, texto));
                }
            }
        }
        mudou
    }

    fn sony_forecast(&self, battery: u8) -> String {
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        battery_forecast(
            &self.sony_battery_history,
            self.sony.carregando,
            battery,
            0.30,
        )
    }

    fn sony_menu_sub(&self) -> String {
        let transporte = match self.sony.transporte {
            sony::Transporte::Usb => t("USB"),
            sony::Transporte::Bluetooth => t("Bluetooth"),
            sony::Transporte::Nenhum => t("sem ligação"),
        };
        match self.sony.bateria {
            Some(b) if self.sony.carregando => tf(
                "Controle Sony · {} · carregando · {}%",
                &[transporte, &b.to_string()],
            ),
            Some(b) => tf("Controle Sony · {} · {}%", &[transporte, &b.to_string()]),
            None => tf("Controle Sony · {}", &[transporte]),
        }
    }

    fn poll(&mut self) -> bool {
        let mut mudou = false;
        let antes = (self.page, self.device);
        self.ajustar_aparelho_selecionado();
        if (self.page, self.device) != antes {
            mudou = true;
        }
        // Ritmo do controle segue página e visibilidade:
        // rápido só com a página dele na tela.
        let rapido = self.device == Device::Controller && visibilidade_desejada();
        if rapido != self.ctrl_rapido {
            self.ctrl_rapido = rapido;
            let _ = self.ctrl_cmd_tx.send(controller::Command::SetFast(rapido));
        }
        let rapido_sony = self.device == Device::Sony && visibilidade_desejada();
        if rapido_sony != self.sony_rapido {
            self.sony_rapido = rapido_sony;
            let _ = self.sony_cmd_tx.send(sony::Command::SetFast(rapido_sony));
        }
        if self.drenar_sony() {
            mudou = true;
        }
        while let Ok(report) = self.rep_rx.try_recv() {
            mudou = true;
            self.last_refresh = Instant::now();
            if let Some(s) = &report.state.snapshot {
                // Edição pendente manda: a leitura periódica não
                // desfaz o nível, o ajuste fino nem a taxa que o
                // usuário escolheu e ainda não salvou. Ela só volta
                // a mandar quando o mouse confirma os valores novos.
                let confirmed = s.dpi == self.levels
                    && s.active_level.min(4) == self.active_level
                    && s.rate_index.min(2) == self.rate_index;
                if !self.editor_dirty || confirmed {
                    self.levels = s.dpi;
                    self.active_level = s.active_level.min(4);
                    self.rate_index = s.rate_index.min(2);
                    self.fine_dpi = self.levels[self.active_level];
                    self.editor_dirty = false;
                }
                self.lift_off_high = s.lift_off_high();
                self.debounce_ms = s.debounce_ms;
            }
            // Bateria subindo entre leituras é evidência de carga,
            // mesmo quando o cabo não enumera como aparelho de
            // dados com a chave em 2,4 GHz. Queda encerra a inferência.
            if let Some(now) = report.state.battery {
                if let Some(estado) =
                    observar_subida(&mut self.battery_base, self.last_battery_seen, now)
                {
                    self.charging_inferred = estado;
                }
            }
            if report.state.battery.is_some() {
                self.last_battery_seen = report.state.battery;
            }
            if matches!(report.state.connection, Connection::None) {
                self.charging_inferred = false;
            }
            // Hora da última leitura de bateria: leitura nova
            // atualiza, rodada sem identidade mantém a antiga
            // marcada, nunca registrada como leitura nova.
            match report.state.battery {
                Some(b) => {
                    let hora = if report.state.last_read_secs > 0 {
                        report.state.last_read_secs
                    } else {
                        now_secs()
                    };
                    self.mouse_battery_known = Some((b, hora));
                    self.mouse_battery_stale = false;
                }
                None => {
                    if self.mouse_battery_known.is_some() {
                        self.mouse_battery_stale = true;
                    }
                }
            }
            // Retirada do cabo do mouse: presença que some
            // encerra o carregando inferido na hora.
            if cabo_retirado(self.mouse.cable_present, report.state.cable_present) {
                self.charging_inferred = false;
            }
            let mut estado_mouse = report.state;
            if report.leve {
                // Leitura leve fora das páginas do mouse mantém
                // foto, firmware e diagnóstico da completa.
                if estado_mouse.snapshot.is_none() {
                    estado_mouse.snapshot = self.mouse.snapshot.clone();
                }
                if estado_mouse.firmware.is_none() {
                    estado_mouse.firmware = self.mouse.firmware.clone();
                }
                if !self.mouse.diagnostic.is_empty() {
                    estado_mouse.diagnostic = self.mouse.diagnostic.clone();
                }
            }
            self.mouse = estado_mouse;
            record_battery(self);
            if let Some((ok, texto)) = report.notice {
                self.notice = Some((Some(Device::Mouse), ok, texto));
            }
            if self.settings.low_battery_alert {
                if let Some(b) = self.mouse.battery {
                    let limite = self.settings.low_battery_threshold.max(5);
                    if b < limite && !self.low_battery_warned {
                        self.low_battery_warned = true;
                        notify_low_battery(&tf(
                            "Bateria do M3 em {}%. Hora de carregar.",
                            &[&b.to_string()],
                        ));
                    } else if b >= limite + 5 {
                        self.low_battery_warned = false;
                    }
                }
            }
        }
        while let Ok(leitura) = self.kb_battery_rx.try_recv() {
            mudou = true;
            // Thread leve alimenta a máquina de estados com
            // fonte, hora e sequência: leitura velha não apaga
            // a nova e o vínculo prova o 2,4 GHz.
            self.kb_maquina.observar(k86::ObservacaoK86 {
                seq: leitura.seq,
                fonte: "bateria leve",
                hora_ms: leitura.hora_ms,
                cabo_presente: Some(leitura.cable_present),
                receptor_presente: Some(leitura.receptor_presente),
                receptor_online: Some(leitura.online),
                link: Some(leitura.link),
                tem_sessao: false,
                sessao: None,
                tem_bateria: true,
                bateria: leitura.level,
                pids: Some(leitura.pids.clone()),
            });
            if let Some(b) = leitura.level {
                let hora = if leitura.last_read_secs > 0 {
                    leitura.last_read_secs
                } else {
                    now_secs()
                };
                self.kb_battery_known = Some((b, hora));
                record_kb_battery(self, b);
            }
        }
        while let Ok(report) = self.kb_rep_rx.try_recv() {
            mudou = true;
            if report.parcial {
                // Reconhecimento rápido: conectado e transporte
                // entram na hora, sem apagar matriz, cores e
                // bateria que já estavam na tela. A foto completa
                // chega logo atrás no mesmo comando.
                self.kb.connected = report.state.connected;
                self.kb.transport = report.state.transport;
                self.kb.cable_present = report.state.cable_present;
                self.kb_maquina.observar(k86::ObservacaoK86 {
                    seq: report.state.seq,
                    fonte: "reconhecimento",
                    hora_ms: report.state.hora_ms,
                    cabo_presente: Some(report.state.cable_present),
                    receptor_presente: None,
                    receptor_online: None,
                    link: None,
                    tem_sessao: true,
                    sessao: report.state.transport,
                    tem_bateria: false,
                    bateria: None,
                    pids: None,
                });
                self.kb.family = report.state.family;
                self.kb.firmware_id = report.state.firmware_id;
                self.kb.firmware_version = report.state.firmware_version;
                if report.state.profile.is_some() {
                    self.kb.profile = report.state.profile;
                }
                if !self.kb_light_dirty {
                    if let Some(lighting) = report.state.lighting {
                        self.kb_light = lighting;
                        self.kb.lighting = Some(lighting);
                    }
                }
                if !report.state.diagnostic.is_empty() {
                    self.kb.diagnostic = report.state.diagnostic;
                }
                continue;
            }
            if report.manter_estado {
                // Comando de tela: aviso entra, estado do teclado
                // fica o que já estava, sem relêer a foto
                // completa a cada estatística.
                if report.estatisticas {
                    self.kb_stats_inflight = false;
                }
                if let Some((ok, texto)) = report.notice {
                    // Estatística de rotina, uma por segundo, não
                    // apaga o aviso de ligação nem outro aviso na
                    // tela. Erro de estatísticas aparece.
                    if !(report.estatisticas && ok) {
                        self.notice = Some((Some(Device::Keyboard), ok, texto));
                    }
                }
                // Envio de imagem terminou: progresso sai da
                // tela. Estatística no meio não encerra imagem.
                if !report.estatisticas && self.kb_imagem.is_some() {
                    self.kb_imagem = None;
                }
                continue;
            }
            self.kb_last_refresh = Instant::now();
            if !self.kb_light_dirty {
                if let Some(lighting) = report.state.lighting {
                    self.kb_light = lighting;
                }
            }
            if !self.kb_side_dirty {
                if let Some(side) = report.state.side_lighting {
                    self.kb_side = side;
                }
            }
            if !self.kb_paint_dirty && !report.state.per_key_colors.is_empty() {
                // A leitura traz os 112 slots, preto incluído:
                // preto é tecla sem pintura para a tela.
                self.kb_painted = report
                    .state
                    .per_key_colors
                    .iter()
                    .copied()
                    .filter(|(_, cor)| *cor != (0, 0, 0))
                    .collect();
            }
            if !self.kb_debounce_dirty {
                if let Some(debounce) = report.state.debounce {
                    self.kb_debounce_ms = debounce;
                }
            }
            if let Some(macro_lida) = &report.state.last_macro {
                if macro_lida.index == self.kb_macro_index && !self.kb_macro_dirty {
                    self.kb_macro_events = macro_lida.events.clone();
                    self.kb_macro_repeat = macro_lida.repeat.max(1);
                }
            }
            let mut estado_kb = report.state;
            if report.leve {
                // Leitura leve mantém matriz, cores, opções e o
                // resto da foto completa anterior.
                estado_kb.side_lighting = self.kb.side_lighting;
                estado_kb.options = self.kb.options;
                estado_kb.sleep = self.kb.sleep;
                estado_kb.debounce = self.kb.debounce;
                estado_kb.per_key_colors = std::mem::take(&mut self.kb.per_key_colors);
                estado_kb.keys = std::mem::take(&mut self.kb.keys);
                estado_kb.fn_keys = std::mem::take(&mut self.kb.fn_keys);
                if estado_kb.lighting.is_none() {
                    estado_kb.lighting = self.kb.lighting;
                }
                if estado_kb.profile.is_none() {
                    estado_kb.profile = self.kb.profile;
                }
            }
            self.kb = estado_kb;
            // Foto alimenta a máquina com a sequência do início
            // da leitura: foto velha não apaga presença fresca
            // da thread leve, e a bateria entra com a sequência
            // própria dela.
            self.kb_maquina.observar(k86::ObservacaoK86 {
                seq: self.kb.seq,
                fonte: if report.leve {
                    "leitura leve"
                } else {
                    "foto completa"
                },
                hora_ms: self.kb.hora_ms,
                cabo_presente: Some(self.kb.cable_present),
                receptor_presente: None,
                receptor_online: None,
                link: None,
                tem_sessao: true,
                sessao: self.kb.transport,
                tem_bateria: false,
                bateria: None,
                pids: None,
            });
            self.kb_maquina.observar(k86::ObservacaoK86 {
                seq: self.kb.bateria_seq,
                fonte: "bateria da foto",
                hora_ms: self.kb.hora_ms,
                cabo_presente: None,
                receptor_presente: Some(self.kb.receptor_presente),
                receptor_online: Some(self.kb.battery_online),
                link: Some(self.kb.link),
                tem_sessao: false,
                sessao: None,
                tem_bateria: true,
                bateria: self.kb.battery,
                pids: Some(self.kb.pids.clone()),
            });
            if let Some(b) = self.kb.battery {
                let hora = if self.kb.battery_last_read_secs > 0 {
                    self.kb.battery_last_read_secs
                } else {
                    now_secs()
                };
                self.kb_battery_known = Some((b, hora));
                record_kb_battery(self, b);
            }
            if let Some((ok, texto)) = report.notice {
                self.notice = Some((Some(Device::Keyboard), ok, texto));
            }
        }
        if self.drenar_controle() {
            mudou = true;
        }
        while let Ok(estado) = self.logi_rx.try_recv() {
            mudou = true;
            self.logi = estado;
            // Histórico só com percentual real declarado, nunca
            // com nível grosseiro virando número.
            if let Some(b) = self.logi.battery_percent() {
                record_logi_battery(self, b);
                if self.settings.low_battery_alert && !self.logi.charging() {
                    let limite = self.settings.low_battery_threshold.max(5);
                    if b < limite && !self.logi_low_battery_warned {
                        self.logi_low_battery_warned = true;
                        notify_low_battery(&tf(
                            "Bateria do {} em {}%. Hora de carregar.",
                            &[self.logi.display_name(), &b.to_string()],
                        ));
                    } else if b >= limite + 5 {
                        self.logi_low_battery_warned = false;
                    }
                }
            }
            // Aviso da escrita experimental uma vez por sequência,
            // traduzido aqui, nunca repetido a cada sonda.
            if self.logi.notice_seq != self.logi_notice_seq {
                self.logi_notice_seq = self.logi.notice_seq;
                if let Some(aviso) = self.logi.notice {
                    let (ok, texto_aviso) = match aviso {
                        logitech::Notice::DpiOk(v) => (
                            true,
                            tf("DPI gravado e conferido na leitura: {}", &[&v.to_string()]),
                        ),
                        logitech::Notice::DpiFail => (
                            false,
                            t("Não consegui gravar o DPI. Nada foi confirmado no aparelho.").into(),
                        ),
                        logitech::Notice::RateOk(v) => (
                            true,
                            tf(
                                "Taxa gravada e conferida na leitura: {} Hz",
                                &[&v.to_string()],
                            ),
                        ),
                        logitech::Notice::RateFail => (
                            false,
                            t("Não consegui gravar a taxa. Nada foi confirmado no aparelho.")
                                .into(),
                        ),
                    };
                    self.notice = Some((Some(Device::Logitech), ok, texto_aviso));
                }
            }
        }
        while let Ok(estado) = self.s1_rx.try_recv() {
            mudou = true;
            self.s1 = estado;
            // Bateria genérica do headset no histórico próprio,
            // com aviso de bateria fraca igual ao resto. Quando
            // o headset é Logitech HID++, quem avisa é o caminho
            // Logitech, sem aviso dobrado.
            if let Some(b) = self.s1.da_familia(Familia::Headset).and_then(|a| a.bateria) {
                record_s1_battery(self, b);
                if self.settings.low_battery_alert && !self.logi_eh_semana1() {
                    let limite = self.settings.low_battery_threshold.max(5);
                    if b < limite && !self.s1_low_battery_warned {
                        self.s1_low_battery_warned = true;
                        let nome = self
                            .s1
                            .da_familia(Familia::Headset)
                            .map(|a| a.nome.clone())
                            .unwrap_or_default();
                        notify_low_battery(&tf(
                            "Bateria do {} em {}%. Hora de carregar.",
                            &[&nome, &b.to_string()],
                        ));
                    } else if b >= limite + 5 {
                        self.s1_low_battery_warned = false;
                    }
                }
            }
        }
        if self
            .ctrl_rumble_until
            .map(|ate| Instant::now() >= ate)
            .unwrap_or(false)
        {
            self.ctrl_rumble_until = None;
            mudou = true;
            let _ = self.ctrl_cmd_tx.send(controller::Command::RumbleStop);
        }
        // Progresso do envio de imagem: drena o canal e mostra
        // o percentual mais novo, sem travar a interface.
        if let Some(envio) = &mut self.kb_imagem {
            let mut ultimo = None;
            while let Ok(progresso) = envio.progresso_rx.try_recv() {
                ultimo = Some(progresso);
            }
            if let Some(progresso) = ultimo {
                mudou = true;
                envio.percentual = progresso.percentual();
                self.notice = Some((
                    Some(Device::Keyboard),
                    true,
                    tf(
                        "Enviando para a tela do teclado: {}%",
                        &[&envio.percentual.to_string()],
                    ),
                ));
            }
        }
        if let Some(rx) = &self.update_rx {
            loop {
                match rx.try_recv() {
                    Ok(AtualizacaoMsg::Progresso { percentual, texto }) => {
                        mudou = true;
                        self.update_progresso = percentual;
                        self.update_status = texto;
                    }
                    Ok(AtualizacaoMsg::Fim(status)) => {
                        mudou = true;
                        self.update_status = status;
                        self.update_progresso = None;
                        self.update_rx = None;
                        break;
                    }
                    Err(_) => break,
                }
            }
        }
        if let Some(rx) = &self.autostart_rx {
            if let Ok((resultado, status)) = rx.try_recv() {
                mudou = true;
                self.autostart_rx = None;
                match resultado {
                    Ok(real) => {
                        self.autostart_real = Some(real);
                        self.autostart_status = status;
                    }
                    Err(erro) => {
                        self.autostart_status = erro;
                    }
                }
            }
        }
        #[cfg(windows)]
        {
            // Sinal da segunda abertura: mostrar é pedido do
            // usuário, o vigia não pode desfazer o atalho.
            if sinal_mostrar_pendente() {
                mostrar_janela(true);
            }
            // Bandeja conferida antes da vigia: minimizar só
            // vira fechar para a bandeja com ícone presente.
            atualizar_bandeja(self);
            let tem_bandeja = self.tray_slots.iter().any(|slot| slot.presente_na_bandeja);
            vigia_visibilidade(tem_bandeja);
            // Escondido sem bandeja por 30 segundos: mostra a
            // janela uma vez com aviso. Processo invisível sem
            // saída é pior que janela aberta no logon.
            if !visibilidade_desejada() && !tem_bandeja {
                let desde = *self.sem_bandeja_desde.get_or_insert_with(Instant::now);
                if desde.elapsed() > Duration::from_secs(30) && !self.mostrou_sem_bandeja {
                    self.mostrou_sem_bandeja = true;
                    registrar_abertura(
                        "sem bandeja por 30s com janela escondida, mostrando a janela",
                    );
                    mostrar_janela(true);
                    mudou = true;
                    self.notice = Some((None, false,
                        t("Não consegui criar o ícone da bandeja. Fechar pode esconder o Perin sem saída visível.")
                            .into(),
                    ));
                }
            } else {
                self.sem_bandeja_desde = None;
            }
        }
        // Mouse: foto completa a cada 10 s na página dele,
        // leitura leve a cada 15 s fora e 30 s escondido.
        let mouse_intervalo = if self.mouse_pagina && visibilidade_desejada() {
            10
        } else if visibilidade_desejada() {
            15
        } else {
            30
        };
        if self.last_refresh.elapsed() > Duration::from_secs(mouse_intervalo) {
            self.last_refresh = Instant::now();
            let _ = self.cmd_tx.send(if self.mouse_pagina {
                Command::Refresh
            } else {
                Command::RefreshLeve
            });
        }
        // Leitura do teclado é mais pesada, matriz e cores: 20 s,
        // e só com a janela visível ou o teclado selecionado, para
        // não acordar o aparelho à toa na bandeja. Receptor entra
        // igual ao cabo: excluir o receptor daqui era o teclado
        // nunca relêer sem fio e a troca de método de conexão
        // não aparecer. A sonda de presença da thread do teclado
        // dispara a leitura na hora da troca, esta é a rede de
        // segurança.
        if self.kb_last_refresh.elapsed() > Duration::from_secs(20)
            && (self.device == Device::Keyboard || visibilidade_desejada())
        {
            self.kb_last_refresh = Instant::now();
            // Foto completa só na página do teclado; fora dela,
            // leitura leve mantém presença e bateria.
            let _ = self.kb_cmd_tx.send(if self.kb_pagina {
                k86::Command::Refresh
            } else {
                k86::Command::RefreshLeve
            });
        }
        // Estatísticas na tela TFT: a fonte aberta envia uma
        // vez por segundo e o fabricante no máximo a cada
        // 600 ms. A cada 5 segundos o painel pode expirar, era
        // lento demais. Coleta fora da interface, com cache do
        // que é lento, e um envio por vez para não enfileirar
        // pacote velho atrás de imagem ou leitura longa.
        if self.kb_stats_stream
            && matches!(self.kb.family, Some(familia) if !familia.can_sync_system_info())
        {
            // Modelo sem leitura de estatísticas: nunca envia.
            self.kb_stats_stream = false;
        }
        if self.kb_stats_stream
            && self.kb.connected
            && self.kb.transport == Some(k86::Transport::Receiver)
        {
            // Trocou para o receptor com as estatísticas ligadas:
            // para com aviso uma vez, em vez de erro a cada
            // segundo.
            self.kb_stats_stream = false;
            mudou = true;
            self.notice = Some((
                Some(Device::Keyboard),
                false,
                t("Estatísticas paradas: pelo receptor 2,4 GHz elas não entram, só pelo cabo USB.")
                    .into(),
            ));
        }
        if self.kb_stats_stream
            && self.kb.connected
            && self.kb.transport == Some(k86::Transport::Cable)
            && !self.kb_stats_inflight
            && Instant::now() >= self.kb_stats_next
        {
            self.kb_stats_inflight = true;
            // Fase de um segundo mantida entre os tiques de
            // 400 ms da interface: média de um envio por
            // segundo, nunca mais rápido que o teto de 600 ms
            // do fabricante.
            self.kb_stats_next += Duration::from_secs(1);
            if self.kb_stats_next <= Instant::now() {
                self.kb_stats_next = Instant::now() + Duration::from_secs(1);
            }
            let tx = self.kb_cmd_tx.clone();
            std::thread::spawn(move || {
                let stats = estatisticas_pc();
                let _ = tx.send(k86::Command::ScreenStats(stats));
            });
        }
        mudou
    }

    /// Carregando por evidência combinada: aparelho cabo presente
    /// ou bateria subindo entre leituras.
    fn charging(&self) -> bool {
        self.mouse.cable_present || self.mouse.charging_evidence || self.charging_inferred
    }

    /// Bateria do mouse para a tela e a bandeja: a leitura nova
    /// quando existe, senão a última conhecida marcada antiga.
    fn mouse_battery_display(&self) -> Option<u8> {
        self.mouse
            .battery
            .or_else(|| self.mouse_battery_known.map(|(b, _)| b))
    }

    fn mouse_forecast(&self, battery: u8) -> String {
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        battery_forecast(&self.battery_history, self.charging(), battery, 0.60)
    }

    fn kb_battery_display(&self) -> Option<u8> {
        self.kb
            .battery
            .or_else(|| self.kb_battery_known.map(|(b, _)| b))
    }

    /// Cabo do K86 presente confirmado pela máquina de estados,
    /// com histerese: tremida isolada não muda o estado.
    fn kb_no_cabo(&self) -> bool {
        self.kb_maquina.cabo_presente()
    }

    /// Carregando do K86 pela máquina: cabo confirmado com
    /// bateria abaixo de 100, ou inferido por subida sustentada
    /// sem cabo enumerado. Sem campo confiável no aparelho,
    /// nada aqui inventa certeza.
    fn kb_charging(&self) -> bool {
        self.kb_maquina.carregando()
    }

    /// Rótulo combinado único do K86, o mesmo em pílula, menu,
    /// tela e bandeja, traduzido da chave da máquina.
    fn kb_rotulo(&self) -> &'static str {
        t(self.kb_maquina.rotulo(k86::agora_ms()))
    }

    fn kb_forecast(&self, battery: u8) -> String {
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        // No cabo, previsão de carga aprendida até 100, e carga
        // completa com 100. Fora do cabo, previsão de uso.
        // Reserva de 0,5 h por ponto rotulada aprendendo,
        // bateria de 4000 mAh.
        battery_forecast(&self.kb_battery_history, self.kb_charging(), battery, 0.50)
    }

    /// Transporte do controle em texto curto, para menu, pílula,
    /// tela e bandeja dizerem a mesma coisa.
    fn ctrl_transport_label(&self) -> &'static str {
        match self.ctrl.transport {
            CtrlTransport::CaboD => t("cabo USB, modo D"),
            CtrlTransport::BluetoothD => t("Bluetooth, modo D"),
            CtrlTransport::ModoD => t("modo D"),
            CtrlTransport::Receptor => t("receptor 2,4 GHz, XInput"),
            CtrlTransport::Dock => t("dock de carregamento"),
            CtrlTransport::SoTelemetria => t("só telemetria enumerada"),
            CtrlTransport::None => t("sem ligação"),
        }
    }

    fn ctrl_coarse_label(&self) -> Option<&'static str> {
        match self.ctrl.coarse_battery {
            Some(CoarseBattery::Vazia) => Some(t("bateria vazia, pelo XInput")),
            Some(CoarseBattery::Baixa) => Some(t("bateria baixa, pelo XInput")),
            Some(CoarseBattery::Media) => Some(t("bateria média, pelo XInput")),
            Some(CoarseBattery::Cheia) => Some(t("bateria cheia, pelo XInput")),
            Some(CoarseBattery::ComFio) => Some(t("com fio, pelo XInput")),
            Some(CoarseBattery::Desconhecida) => Some(t("bateria sem nível, pelo XInput")),
            None => None,
        }
    }

    /// Previsão do controle: com dock não há previsão, só
    /// percentual e carregando; sem dock, previsão aprendida do
    /// histórico próprio, com reserva oficial de cerca de 20 h
    /// rotulada aprendendo enquanto não há uso observado.
    fn ctrl_forecast(&self, battery: u8) -> String {
        if self.settings.controller_use_dock {
            return t("com dock, sem previsão").into();
        }
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        battery_forecast(
            &self.ctrl_battery_history,
            self.ctrl.charging,
            battery,
            0.20,
        )
    }

    fn ctrl_battery_text(&self) -> String {
        if self.ctrl.transport == CtrlTransport::Dock && self.ctrl.battery.is_none() {
            return t("carregando no dock · sem leitura de bateria").into();
        }
        match self.ctrl.battery {
            Some(b) if self.ctrl.charging && b >= 100 => t("carga completa").into(),
            Some(b) if self.ctrl.charging => tf(
                "carregando · {}% · {}",
                &[&b.to_string(), &self.ctrl_forecast(b)],
            ),
            Some(b) => tf("{}% · {}", &[&b.to_string(), &self.ctrl_forecast(b)]),
            None => match self.ctrl_coarse_label() {
                Some(nivel) => nivel.into(),
                None if self.ctrl.connected => t("sem leitura de bateria agora").into(),
                None => t("sem leitura").into(),
            },
        }
    }

    fn ctrl_menu_sub(&self) -> String {
        if self.ctrl.transport == CtrlTransport::Dock {
            t("Controle · no dock · carregando").into()
        } else if self.ctrl.connected {
            match self.ctrl.battery {
                Some(b) if self.ctrl.charging => tf(
                    "Controle · {} · carregando · {}%",
                    &[self.ctrl_transport_label(), &b.to_string()],
                ),
                Some(b) => tf(
                    "Controle · {} · {}%",
                    &[self.ctrl_transport_label(), &b.to_string()],
                ),
                None => tf("Controle · {}", &[self.ctrl_transport_label()]),
            }
        } else if self.ctrl.transport == CtrlTransport::Receptor {
            t("Controle · receptor ligado, controle dormindo").into()
        } else if self.ctrl.transport == CtrlTransport::SoTelemetria {
            t("Controle · só telemetria enumerada").into()
        } else {
            t("Controle · sem ligação").into()
        }
    }

    /// Transporte Logitech em texto curto, para menu, pílula,
    /// tela e bandeja dizerem a mesma coisa.
    fn logi_transport_label(&self) -> String {
        match self.logi.transport {
            LogiTransport::Cable => t("cabo USB").into(),
            LogiTransport::Bluetooth => t("Bluetooth").into(),
            LogiTransport::Direct => t("ligação direta").into(),
            LogiTransport::Receiver { family, slot } => tf(
                "receptor {} · índice {}",
                &[t(family.label()), &slot.to_string()],
            ),
            LogiTransport::ReceiverOnly { family } => {
                tf("receptor {} sem aparelho", &[t(family.label())])
            }
            LogiTransport::None => t("sem ligação").into(),
        }
    }

    fn logi_kind_label(&self) -> String {
        match self.logi.kind {
            logitech::Kind::Mouse => t("Mouse").into(),
            logitech::Kind::Keyboard => t("Teclado").into(),
            logitech::Kind::Headset => t("Headset").into(),
            logitech::Kind::ReceiverOnly => t("Receptor").into(),
            logitech::Kind::Other(tipo) => tf("Outro aparelho, tipo {}", &[&tipo.to_string()]),
            logitech::Kind::Unknown => t("Aparelho Logitech").into(),
        }
    }

    /// Previsão aprendida do Logitech, só com percentual real e
    /// histórico próprio. Reserva rotulada aprendendo enquanto
    /// não há uso observado, igual aos outros aparelhos.
    fn logi_forecast(&self, battery: u8) -> String {
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        battery_forecast(
            &self.logi_battery_history,
            self.logi.charging(),
            battery,
            0.50,
        )
    }

    fn logi_battery_text(&self) -> String {
        match self.logi.battery {
            Some(bateria) => match bateria.percent {
                Some(_) if bateria.charge == logitech::ChargeState::Cheia => {
                    t("carga completa").into()
                }
                Some(b) if bateria.charging() => tf(
                    "carregando · {}% · {}",
                    &[&b.to_string(), &self.logi_forecast(b)],
                ),
                Some(b) => tf("{}% · {}", &[&b.to_string(), &self.logi_forecast(b)]),
                None => match bateria.level {
                    Some(logitech::BatteryLevel::Critico) => {
                        t("nível crítico, sem percentual").into()
                    }
                    Some(logitech::BatteryLevel::Baixo) => t("nível baixo, sem percentual").into(),
                    Some(logitech::BatteryLevel::Bom) => t("nível bom, sem percentual").into(),
                    Some(logitech::BatteryLevel::Cheio) => t("nível cheio, sem percentual").into(),
                    None if bateria.charging() => t("carregando, sem percentual").into(),
                    None => t("sem percentual declarado").into(),
                },
            },
            None if self.logi.connected => t("sem leitura de bateria agora").into(),
            None => t("sem leitura").into(),
        }
    }

    fn logi_menu_sub(&self) -> String {
        if self.logi.connected {
            match self.logi.battery_percent() {
                Some(b) if self.logi.charging() => tf(
                    "{} · {} · carregando · {}%",
                    &[
                        &self.logi_kind_label(),
                        &self.logi_transport_label(),
                        &b.to_string(),
                    ],
                ),
                Some(b) => tf(
                    "{} · {} · {}%",
                    &[
                        &self.logi_kind_label(),
                        &self.logi_transport_label(),
                        &b.to_string(),
                    ],
                ),
                None => tf(
                    "{} · {}",
                    &[&self.logi_kind_label(), &self.logi_transport_label()],
                ),
            }
        } else if matches!(self.logi.transport, LogiTransport::ReceiverOnly { .. }) {
            tf(
                "Receptor · {} · sem aparelho respondendo",
                &[&self.logi_transport_label()],
            )
        } else if self.logi.present {
            t("Logitech · enumerado, sem resposta HID++").into()
        } else {
            t("Logitech · sem ligação").into()
        }
    }

    /// Bateria do headset conectado: leitura genérica HID do
    /// próprio aparelho, ou HID++ quando o headset é Logitech
    /// e respondeu. Devolve percentual e carregando; sem
    /// leitura de verdade é `None`, nunca número inventado.
    fn headset_battery(&self) -> Option<(u8, bool)> {
        if let Some(b) = self.s1.da_familia(Familia::Headset).and_then(|a| a.bateria) {
            return Some((b, false));
        }
        if self.logi_eh_semana1() {
            if let Some(b) = self.logi.battery_percent() {
                return Some((b, self.logi.charging()));
            }
        }
        None
    }

    /// Previsão aprendida do headset, histórico próprio da
    /// leitura genérica e do HID++ quando for o mesmo aparelho.
    fn headset_forecast(&self, battery: u8, charging: bool) -> String {
        if !self.settings.battery_forecast_enabled {
            return t("previsão desligada nos Ajustes").into();
        }
        let generica = self
            .s1
            .da_familia(Familia::Headset)
            .and_then(|a| a.bateria)
            .is_some();
        if generica {
            battery_forecast(&self.s1_battery_history, charging, battery, 0.50)
        } else {
            battery_forecast(&self.logi_battery_history, charging, battery, 0.50)
        }
    }

    fn headset_battery_text(&self) -> String {
        match self.headset_battery() {
            Some((b, true)) => tf(
                "carregando · {}% · {}",
                &[&b.to_string(), &self.headset_forecast(b, true)],
            ),
            Some((b, false)) => tf(
                "{}% · {}",
                &[&b.to_string(), &self.headset_forecast(b, false)],
            ),
            None => {
                let catalogada = self
                    .s1
                    .da_familia(Familia::Headset)
                    .map(|a| a.caps & headset::cap::BATERIA != 0)
                    .unwrap_or(false);
                if catalogada {
                    t("bateria catalogada neste modelo, sem leitura nesta versão").into()
                } else {
                    t("sem leitura de bateria neste aparelho").into()
                }
            }
        }
    }

    /// Subtítulo do cartão da família no menu lateral.
    fn s1_menu_sub(&self, familia: Familia) -> String {
        let Some(a) = self.s1.da_familia(familia) else {
            return t("sem ligação").into();
        };
        match familia {
            Familia::Headset => match self.headset_battery() {
                Some((b, true)) => tf("Headset · carregando · {}%", &[&b.to_string()]),
                Some((b, false)) => tf("Headset · {}%", &[&b.to_string()]),
                None if a.generico => t("Headset USB genérico · catalogado").into(),
                None => t("Headset · catalogado, não testado").into(),
            },
            Familia::Webcam => t("Webcam · UVC pelo Windows").into(),
            Familia::Microfone => t("Microfone · USB Audio pelo Windows").into(),
            Familia::Powerplay => t("Mousepad com carga · catalogado").into(),
        }
    }

    fn profile_index(&self) -> usize {
        self.mouse
            .snapshot
            .as_ref()
            .map(|s| s.profile as usize)
            .unwrap_or(1)
    }

    fn profile_name(&self) -> String {
        let i = self.profile_index();
        self.settings
            .profile_names
            .get(i)
            .cloned()
            .unwrap_or_else(|| tf("Perfil {}", &[&(i + 1).to_string()]))
    }

    fn save_dpi(&mut self) {
        self.levels[self.active_level] = self.fine_dpi.clamp(100, 26000);
        let _ = self.cmd_tx.send(Command::SaveDpi {
            levels: self.levels,
            active: self.active_level,
            rate_index: self.rate_index,
        });
        self.notice = Some((Some(Device::Mouse), true, t("Salvando no mouse…").into()));
    }

    fn save_settings_device(&mut self) {
        let sensor_bits = self.mouse.snapshot.as_ref().map(|s| s.sensor_bits);
        let _ = self.cmd_tx.send(Command::SaveSettings {
            lift_off_high: self.lift_off_high,
            debounce_ms: self.debounce_ms,
            sensor_bits,
        });
    }

    fn kb_send(&mut self, command: k86::Command, aviso: &'static str) {
        let _ = self.kb_cmd_tx.send(command);
        self.notice = Some((Some(Device::Keyboard), true, t(aviso).into()));
    }
}

/// Notificação com identidade do Perin: app_id próprio e nome do
/// app, nunca o caminho do PowerShell.
fn notify_low_battery(corpo: &str) {
    // Com identidade de pacote, quem nomeia o toast é o pacote
    // da loja; forçar o AUMID do instalador do GitHub brigaria
    // com a identidade que o Windows já deu ao processo.
    let mut notificacao = notify_rust::Notification::new();
    if !instalado_pela_loja() {
        notificacao.app_id(APP_ID);
    }
    let _ = notificacao
        .appname("Perin")
        .summary("Perin")
        .body(corpo)
        .show();
}

/// Tecla do PC para usage HID, para a gravação de macro e para o
/// remapeamento. Só teclas documentadas do padrão HID.
fn usage_from_key(key: &str) -> Option<u8> {
    let usage = match key.to_ascii_lowercase().as_str() {
        "a" => 0x04,
        "b" => 0x05,
        "c" => 0x06,
        "d" => 0x07,
        "e" => 0x08,
        "f" => 0x09,
        "g" => 0x0a,
        "h" => 0x0b,
        "i" => 0x0c,
        "j" => 0x0d,
        "k" => 0x0e,
        "l" => 0x0f,
        "m" => 0x10,
        "n" => 0x11,
        "o" => 0x12,
        "p" => 0x13,
        "q" => 0x14,
        "r" => 0x15,
        "s" => 0x16,
        "t" => 0x17,
        "u" => 0x18,
        "v" => 0x19,
        "w" => 0x1a,
        "x" => 0x1b,
        "y" => 0x1c,
        "z" => 0x1d,
        "1" => 0x1e,
        "2" => 0x1f,
        "3" => 0x20,
        "4" => 0x21,
        "5" => 0x22,
        "6" => 0x23,
        "7" => 0x24,
        "8" => 0x25,
        "9" => 0x26,
        "0" => 0x27,
        "enter" => 0x28,
        "escape" | "esc" => 0x29,
        "backspace" => 0x2a,
        "tab" => 0x2b,
        "space" => 0x2c,
        "-" => 0x2d,
        "=" => 0x2e,
        "[" => 0x2f,
        "]" => 0x30,
        "\\" => 0x31,
        ";" => 0x33,
        "'" => 0x34,
        "`" => 0x35,
        "," => 0x36,
        "." => 0x37,
        "/" => 0x38,
        "capslock" => 0x39,
        "f1" => 0x3a,
        "f2" => 0x3b,
        "f3" => 0x3c,
        "f4" => 0x3d,
        "f5" => 0x3e,
        "f6" => 0x3f,
        "f7" => 0x40,
        "f8" => 0x41,
        "f9" => 0x42,
        "f10" => 0x43,
        "f11" => 0x44,
        "f12" => 0x45,
        "home" => 0x4a,
        "pageup" => 0x4b,
        "delete" => 0x4c,
        "end" => 0x4d,
        "pagedown" => 0x4e,
        "right" => 0x4f,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        _ => return None,
    };
    Some(usage)
}

fn usage_label(usage: u8) -> String {
    const LETRAS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    match usage {
        0x04..=0x1d => (LETRAS[(usage - 0x04) as usize] as char).to_string(),
        0x1e..=0x26 => ((usage - 0x1e + 1) % 10).to_string(),
        0x27 => "0".into(),
        0x28 => "Enter".into(),
        0x29 => "Esc".into(),
        0x2a => "Backspace".into(),
        0x2b => "Tab".into(),
        0x2c => "Space".into(),
        0x39 => "Caps".into(),
        0x3a..=0x45 => format!("F{}", usage - 0x3a + 1),
        0x4a => "Home".into(),
        0x4b => "PgUp".into(),
        0x4c => "Del".into(),
        0x4d => "End".into(),
        0x4e => "PgDn".into(),
        0x4f => "Right".into(),
        0x50 => "Left".into(),
        0x51 => "Down".into(),
        0x52 => "Up".into(),
        0xe0 => "LCtrl".into(),
        0xe1 => "LShift".into(),
        0xe2 => "LAlt".into(),
        0xe3 => "LWin".into(),
        0xe4 => "RCtrl".into(),
        0xe5 => "RShift".into(),
        0xe6 => "RAlt".into(),
        0xe7 => "RWin".into(),
        outro => format!("usage {outro:#04x}"),
    }
}

fn action_label(action: [u8; 4]) -> String {
    match k86::decode_action(action) {
        k86::Action::Disabled => t("desligada").into(),
        k86::Action::Key(usage) => usage_label(usage),
        k86::Action::Consumer(usage) => match usage {
            0x00e9 => t("Volume mais").into(),
            0x00ea => t("Volume menos").into(),
            0x00e2 => t("Mudo").into(),
            0x00cd => t("Tocar e pausar").into(),
            0x00b5 => t("Próxima faixa").into(),
            0x00b6 => t("Faixa anterior").into(),
            outro => format!("mídia {outro:#06x}"),
        },
        k86::Action::Macro { index, .. } => tf("Macro {}", &[&(index + 1).to_string()]),
        k86::Action::Raw(raw) => format!(
            "{:02x} {:02x} {:02x} {:02x}",
            raw[0], raw[1], raw[2], raw[3]
        ),
    }
}

// ----------------------------------------------------------------
// Primitivas da interface, fiéis à prévia aprovada. Texto sempre
// com quebra de linha e largura contida: conteúdo cortado na
// direita ou embaixo é inaceitável em qualquer idioma, então
// cartão é largura total, linha de chips quebra e a área de
// conteúdo rola por dentro da janela fixa.
// ----------------------------------------------------------------

fn degrade(angulo: f32, de: u32, para: u32) -> gpui::Background {
    linear_gradient(
        angulo,
        linear_color_stop(rgb(de), 0.0),
        linear_color_stop(rgb(para), 1.0),
    )
}

fn entrada(duracao_ms: u64) -> Animation {
    Animation::new(Duration::from_millis(duracao_ms)).with_easing(ease_out_quint())
}

/// Caminho ou erro sem espaço não pode passar da janela: insere
/// ponto de quebra invisível depois de barra e sublinhado em
/// palavra longa, só na exibição do aviso.
fn quebrar_tokens_longos(texto: &str) -> String {
    texto
        .split(' ')
        .map(|palavra| {
            if palavra.chars().count() > 24 {
                palavra
                    .replace('\\', "\\\u{200b}")
                    .replace('/', "/\u{200b}")
                    .replace('_', "_\u{200b}")
            } else {
                palavra.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Largura mínima da maior palavra: quebra só entre palavras,
/// nunca letra por letra nem no meio de uma palavra.
fn largura_maior_palavra(texto: &str, tamanho: f32) -> f32 {
    let maior = texto
        .split(|c: char| c.is_whitespace() || c == '·')
        .map(|p| p.chars().count())
        .max()
        .unwrap_or(0) as f32;
    maior * tamanho * 0.58
}

/// Texto solto nunca entra direto numa linha flex_wrap: o
/// layout encolhe o texto para a largura da maior palavra e
/// ele vira coluna estreita vazando sobre o cartão seguinte,
/// como na captura da tela DPI de 2026-12-25. Em linha, o
/// texto leva flex_1 com min_w de verdade, ou a linha não
/// quebra e o rótulo tem largura fixa.
fn texto(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    let t = t.into();
    div()
        // Mínimo é a maior palavra, não zero: com zero o flex
        // espreme o texto e quebra letra por letra na vertical.
        .min_w(px(largura_maior_palavra(&t, tamanho)))
        .max_w_full()
        .text_size(px(tamanho))
        .text_color(rgb(cor))
        .whitespace_normal()
        .line_height(relative(1.45))
        .child(t)
}

fn texto_forte(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    texto(t, tamanho, cor).font_weight(FontWeight::BOLD)
}

/// Valor de uma linha só ao lado de título flexível: sem isto o
/// flex espreme o valor para a maior palavra e ele vira coluna
/// cortada, como o 3200 DPI da captura de 2026-12-25 na 2.5.4.
/// Largura mínima é o texto inteiro estimado, sem quebra.
fn texto_linha(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    let t = t.into();
    let largura = t.chars().count() as f32 * tamanho * 0.62 + 4.0;
    div()
        .flex_shrink_0()
        .min_w(px(largura))
        .text_size(px(tamanho))
        .text_color(rgb(cor))
        .whitespace_nowrap()
        .line_height(relative(1.45))
        .child(t)
}

fn texto_linha_forte(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    texto_linha(t, tamanho, cor).font_weight(FontWeight::BOLD)
}

fn cartao() -> gpui::Div {
    div()
        .w_full()
        .bg(degrade(160.0, CARTAO_ALTO, CARTAO))
        .border_1()
        .border_color(rgb(BORDA))
        .rounded(px(18.0))
        .shadow_lg()
        .hover(|s| s.border_color(rgb(BORDA_HOVER)).shadow_xl())
}

/// Barra de fração em largura relativa: nunca passa do cartão,
/// em nenhuma tela nem idioma.
fn barra_rel(fracao: f32, altura: f32) -> gpui::Div {
    div()
        .w_full()
        .h(px(altura))
        .rounded_full()
        .bg(rgb(0x1e2a33))
        .child(
            div()
                .w(relative(fracao.clamp(0.0, 1.0)))
                .h(px(altura))
                .rounded_full()
                .bg(degrade(90.0, ACENTO, ACENTO_CLARO))
                .shadow_md(),
        )
}

fn botao(rotulo: impl Into<String>, primario: bool) -> gpui::Div {
    let rotulo = rotulo.into();
    let base = div()
        .flex_shrink_0()
        .min_w(px(largura_maior_palavra(&rotulo, 13.0) + 32.0))
        .max_w_full()
        .rounded(px(999.0))
        .px(px(16.0))
        .py(px(9.0))
        .text_size(px(13.0))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .shadow_md()
        .whitespace_nowrap()
        .child(rotulo);
    if primario {
        base.bg(degrade(90.0, ACENTO, 0x009e8c))
            .text_color(rgb(0xffffff))
            .hover(|s| s.shadow_xl().bg(degrade(90.0, 0x00d4b8, ACENTO)))
    } else {
        base.bg(rgb(CARTAO_ALTO))
            .border_1()
            .border_color(rgb(BORDA))
            .text_color(rgb(0xdbe2ff))
            .hover(|s| {
                s.bg(rgb(CARTAO_HOVER))
                    .border_color(rgb(BORDA_HOVER))
                    .shadow_xl()
            })
    }
}

/// Dica ao passar o mouse, para função desativada neste modelo:
/// o aviso não ocupa a tela, aparece só no hover do botão.
/// Botão da barra de baixo do Pro 3, como na prévia: retângulo
/// de canto 8, respiro 8 por 13, primário verde-água com texto
/// escuro. Não é o botão em pílula do resto do app.
fn botao_pro3(rotulo: impl Into<String>, primario: bool) -> gpui::Div {
    let rotulo = rotulo.into();
    let base = div()
        .flex_shrink_0()
        .rounded(px(8.0))
        .px(px(13.0))
        .py(px(8.0))
        .text_size(px(12.5))
        .cursor_pointer()
        .whitespace_nowrap()
        .child(rotulo);
    if primario {
        base.bg(rgb(ACENTO))
            .border_1()
            .border_color(rgb(ACENTO))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(0x04241f))
            .hover(|s| s.bg(rgb(ACENTO_CLARO)))
    } else {
        base.bg(rgb(CARTAO_ALTO))
            .border_1()
            .border_color(rgb(BORDA))
            .text_color(rgb(0xdbe2ff))
            .hover(|s| s.border_color(rgb(ACENTO)))
    }
}

struct Dica(String);

impl Render for Dica {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(320.0))
            .bg(rgb(0x0b1524))
            .border_1()
            .border_color(rgb(BORDA_HOVER))
            .rounded(px(12.0))
            .px(px(12.0))
            .py(px(10.0))
            .shadow_xl()
            .child(texto(self.0.clone(), 12.5, TEXTO))
    }
}

/// Botão desativado de verdade: cinza, sem clique e sem cursor
/// de mão, com a explicação na dica ao passar o mouse.
fn botao_desativado(rotulo: impl Into<String>, dica: String) -> gpui::Stateful<gpui::Div> {
    let rotulo = rotulo.into();
    div()
        .id("botao-desativado")
        .flex_shrink_0()
        .min_w(px(largura_maior_palavra(&rotulo, 13.0) + 32.0))
        .max_w_full()
        .rounded(px(999.0))
        .px(px(16.0))
        .py(px(9.0))
        .text_size(px(13.0))
        .font_weight(FontWeight::BOLD)
        .bg(rgb(0x141c2a))
        .border_1()
        .border_color(rgb(BORDA))
        .text_color(rgb(0x5b6378))
        .opacity(0.65)
        .whitespace_nowrap()
        .tooltip(move |_window, cx| cx.new(|_| Dica(dica.clone())).into())
        .child(rotulo)
}

fn chip(rotulo: impl Into<String>, ativo: bool) -> gpui::Div {
    let rotulo = rotulo.into();
    let base = div()
        .flex_shrink_0()
        .min_w(px(largura_maior_palavra(&rotulo, 12.5) + 26.0))
        .max_w_full()
        .rounded(px(999.0))
        .px(px(13.0))
        .py(px(8.0))
        .text_size(px(12.5))
        .cursor_pointer()
        .shadow_md()
        .whitespace_nowrap()
        .child(rotulo);
    if ativo {
        base.bg(degrade(90.0, ACENTO, 0x009e8c))
            .text_color(rgb(0xffffff))
            .font_weight(FontWeight::BOLD)
            .hover(|s| s.shadow_xl())
    } else {
        base.bg(rgb(CARTAO_ALTO))
            .border_1()
            .border_color(rgb(BORDA))
            .text_color(rgb(0xdbe2ff))
            .hover(|s| s.border_color(rgb(ACENTO)).shadow_xl())
    }
}

/// Linha de chips que quebra para a linha de baixo em vez de
/// cortar na direita, nos três idiomas.
fn linha_chips() -> gpui::Div {
    div().flex().flex_wrap().gap(px(8.0)).w_full()
}

fn interruptor(ligado: bool) -> gpui::Div {
    div()
        .w(px(48.0))
        .h(px(27.0))
        .flex_shrink_0()
        .rounded_full()
        .cursor_pointer()
        .bg(if ligado {
            degrade(90.0, ACENTO, 0x009e8c)
        } else {
            degrade(90.0, 0x2a3444, 0x232d3d)
        })
        .shadow_md()
        .child(
            div()
                .relative()
                .left(px(if ligado { 24.0 } else { 3.0 }))
                .top(px(3.0))
                .w(px(21.0))
                .h(px(21.0))
                .rounded_full()
                .bg(rgb(0xffffff))
                .shadow_md(),
        )
}

/// Linha rótulo e valor dos cartões da prévia, com quebra dos
/// dois lados e respiro entre eles.
fn item_linha(rotulo: impl Into<String>, valor: impl Into<String>) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .justify_between()
        .items_center()
        .gap(px(12.0))
        .bg(rgb(0x0b1524))
        .border_1()
        .border_color(rgb(BORDA))
        .rounded(px(12.0))
        .px(px(12.0))
        .py(px(10.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(texto(rotulo, 12.5, TEXTO)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .min_w(px(0.0))
                .flex()
                .justify_end()
                .child(texto(valor, 12.5, SUAVE).text_right()),
        )
}

fn nota(texto_nota: impl Into<String>) -> gpui::Div {
    div()
        .w_full()
        .border_1()
        .border_color(rgb(BORDA_HOVER))
        .bg(rgb(0x0c2b26))
        .rounded(px(14.0))
        .px(px(14.0))
        .py(px(12.0))
        .child(texto(texto_nota, 12.5, 0xa7f3d0))
}

fn titulo_cartao(rotulo: impl Into<String>) -> gpui::Div {
    texto_forte(rotulo, 14.0, TEXTO)
}

/// Grade de dois cartões da prévia: cada metade com largura
/// contida e texto quebrando dentro.
fn grade2(esquerda: gpui::Div, direita: gpui::Div) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(14.0))
        .child(div().flex_1().min_w(px(0.0)).child(esquerda))
        .child(div().flex_1().min_w(px(0.0)).child(direita))
}

fn cor_rgb(cor: (u8, u8, u8)) -> u32 {
    ((cor.0 as u32) << 16) | ((cor.1 as u32) << 8) | cor.2 as u32
}

fn cor_nivel_bateria(bateria: Option<u8>, carregando: bool) -> u32 {
    match bateria {
        None => 0x5b6378,
        Some(b) if b <= 20 && !carregando => VERMELHO,
        Some(b) if b <= 50 && !carregando => AMARELO,
        Some(_) => ACENTO_CLARO,
    }
}

impl Render for Perin {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let device = self.device;
        let (pill, ligado) = match device {
            Device::Mouse => {
                let texto = match self.mouse.connection {
                    Connection::Receiver if self.charging() => t("Carregando pelo cabo USB-C"),
                    Connection::Receiver => t("Receptor 2,4 GHz ligado"),
                    Connection::Cable => t("Carregando pelo cabo USB-C"),
                    Connection::ReceiverNoLink => t("Receptor sem ligação, mova o mouse"),
                    Connection::None => t("Mouse não encontrado"),
                };
                (
                    texto,
                    matches!(
                        self.mouse.connection,
                        Connection::Receiver | Connection::Cable
                    ),
                )
            }
            Device::Keyboard => {
                // Rótulo combinado único da máquina de estados,
                // o mesmo do menu, da tela e da bandeja.
                let ligado = self.device_connected(Device::Keyboard);
                if ligado {
                    (self.kb_rotulo(), true)
                } else {
                    (t("Teclado não encontrado"), false)
                }
            }
            Device::Sony => {
                if self.sony.connected && self.sony.carregando {
                    (t("Carregando"), true)
                } else if self.sony.connected {
                    (
                        match self.sony.transporte {
                            sony::Transporte::Bluetooth => t("Bluetooth ligado"),
                            _ => t("Cabo USB ligado"),
                        },
                        true,
                    )
                } else {
                    (t("Controle Sony não encontrado"), false)
                }
            }
            Device::Controller => {
                if self.ctrl.transport == CtrlTransport::Dock {
                    (t("No dock, carregando"), true)
                } else if self.ctrl.connected && self.ctrl.charging {
                    (t("Carregando"), true)
                } else if self.ctrl.connected {
                    (self.ctrl_transport_label(), true)
                } else if self.ctrl.transport == CtrlTransport::Receptor {
                    (t("Receptor ligado, controle dormindo"), false)
                } else {
                    (t("Controle não encontrado"), false)
                }
            }
            Device::Headset => match self.headset_battery() {
                Some((_, true)) => (t("Carregando"), true),
                Some(_) => (t("Headset ligado"), true),
                None => (t("Headset enumerado"), true),
            },
            Device::Webcam => (t("Webcam ligada"), true),
            Device::Microfone => (t("Microfone ligado"), true),
            Device::Powerplay => (t("Powerplay enumerado"), true),
            Device::Logitech => {
                if self.logi.connected && self.logi.charging() {
                    (t("Carregando"), true)
                } else if self.logi.connected {
                    // Pílula é texto fixo traduzido; o transporte
                    // detalhado vai no painel da tela.
                    match self.logi.transport {
                        LogiTransport::Cable => (t("Cabo USB ligado"), true),
                        LogiTransport::Bluetooth => (t("Bluetooth ligado"), true),
                        LogiTransport::Receiver { .. } => (t("Receptor ligado"), true),
                        _ => (t("Logitech ligado"), true),
                    }
                } else if matches!(self.logi.transport, LogiTransport::ReceiverOnly { .. }) {
                    (t("Receptor sem aparelho"), false)
                } else if self.logi.present {
                    (t("Enumerado, sem resposta"), false)
                } else {
                    (t("Logitech não encontrado"), false)
                }
            }
        };
        let (titulo, subtitulo): (String, String) = match page {
            Page::Inicio => (
                "Darmoshark M3".into(),
                t("Mouse do Perin, leitura e gravação conferidas no aparelho.").into(),
            ),
            Page::Dpi => (t("DPI e taxa").into(), String::new()),
            Page::Botoes => (t("Botões").into(), String::new()),
            Page::Perfis => (t("Perfis").into(), String::new()),
            Page::KbGeral => (
                "Attack Shark K86".into(),
                t("Leitura primeiro no teclado real antes de gravar.").into(),
            ),
            Page::KbLuz => (t("Iluminação do K86").into(), String::new()),
            Page::KbTeclas => (t("Cor por tecla").into(), String::new()),
            Page::KbMapa => (t("Remapeamento").into(), String::new()),
            Page::KbMacros => (t("Macros").into(), String::new()),
            Page::KbTela => (t("Tela TFT").into(), String::new()),
            Page::Ajustes => (t("Ajustes").into(), String::new()),
            Page::Logitech => (
                self.logi.display_name().to_string(),
                t("Suporte catalogado por descoberta HID++, não testado em aparelho real. Leitura das capacidades que o aparelho declarar.")
                    .into(),
            ),
            Page::Headset | Page::Webcam | Page::Microfone | Page::Powerplay => {
                let familia = match page {
                    Page::Headset => Familia::Headset,
                    Page::Webcam => Familia::Webcam,
                    Page::Microfone => Familia::Microfone,
                    _ => Familia::Powerplay,
                };
                (
                    self.s1
                        .da_familia(familia)
                        .map(|a| a.nome.clone())
                        .unwrap_or_else(|| t("Aparelho catalogado").into()),
                    t("Suporte catalogado, não testado em aparelho real. Leitura primeiro, controle só com prova e leitura de volta.")
                        .into(),
                )
            }
            Page::Sony => (
                self.sony
                    .modelo
                    .map(|m| m.nome().to_string())
                    .unwrap_or_else(|| t("Controle Sony").into()),
                t("Suporte catalogado, não testado em aparelho real. Leitura, teste ao vivo e controles sem leitura de volta, ditos na tela.")
                    .into(),
            ),
            Page::Controle => (
                "8BitDo Pro 3".into(),
                t("Fase 1, só leitura: conexão, bateria e teste ao vivo. Firmware e perfis só pelo programa oficial.")
                    .into(),
            ),
        };

        // Tela do Pro 3 literalmente como a prévia aprovada:
        // sem cabeçalho global nem cartão em volta, abas no topo
        // com a pílula à direita, corpo com respiro de 22 e
        // barra de baixo fixa, medida por medida da prévia.
        if page == Page::Controle {
            return div()
                .flex()
                .size_full()
                .bg(degrade(160.0, 0x0a1220, FUNDO))
                .font_family("Inter")
                .child(self.menu_lateral(cx))
                .child(self.tela_controle(cx, pill, ligado));
        }
        let conteudo = match page {
            Page::Inicio => self.tela_inicio(cx),
            Page::Dpi => self.tela_dpi(cx),
            Page::Botoes => self.tela_botoes(),
            Page::Perfis => self.tela_perfis(cx),
            Page::KbGeral => self.tela_kb_geral(cx),
            Page::KbLuz => self.tela_kb_luz(cx),
            Page::KbTeclas => self.tela_kb_teclas(cx),
            Page::KbMapa => self.tela_kb_mapa(cx),
            Page::KbMacros => self.tela_kb_macros(cx),
            Page::KbTela => self.tela_kb_tela(cx),
            Page::Ajustes => self.tela_ajustes(cx),
            Page::Controle => div(),
            Page::Logitech => self.tela_logitech(cx),
            Page::Headset => self.tela_semana1(Familia::Headset, cx),
            Page::Webcam => self.tela_semana1(Familia::Webcam, cx),
            Page::Microfone => self.tela_semana1(Familia::Microfone, cx),
            Page::Powerplay => self.tela_semana1(Familia::Powerplay, cx),
            Page::Sony => self.tela_sony(cx),
        };
        // Animação de troca de aba da prévia: sobe 10 px e entra
        // em 380 ms, reiniciando a cada troca pelo page_seq.
        let conteudo = std::rc::Rc::new(std::cell::RefCell::new(Some(conteudo)));
        let conteudo_animado = div().w_full().with_animation(
            ("pagina", self.page_seq as usize),
            entrada(380),
            move |el, delta| {
                let el = el.relative().top(px((1.0 - delta) * 10.0)).opacity(delta);
                match conteudo.borrow_mut().take() {
                    Some(conteudo) => el.child(conteudo),
                    None => el,
                }
            },
        );

        div()
            .flex()
            .size_full()
            .bg(degrade(160.0, 0x0a1220, FUNDO))
            .font_family("Inter")
            .child(self.menu_lateral(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .top(px(-170.0))
                            .right(px(-110.0))
                            .w(px(470.0))
                            .h(px(340.0))
                            .rounded_full()
                            .bg(rgb(0x0d4a42))
                            .with_animation(
                                "brilho",
                                Animation::new(Duration::from_millis(4200))
                                    .repeat()
                                    .with_easing(gpui::ease_in_out),
                                |el, delta| {
                                    let pulso = 1.0 - (2.0 * delta - 1.0).abs();
                                    el.opacity(0.22 + 0.30 * pulso)
                                },
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .h_full()
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .p(px(24.0))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_start()
                                    .justify_between()
                                    .gap(px(16.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.0))
                                            .child(texto_forte(titulo, 25.0, TEXTO))
                                            .children(
                                                (!subtitulo.is_empty())
                                                    .then(|| texto(subtitulo, 13.0, SUAVE)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .border_1()
                                            .border_color(rgb(0x1d5c4d))
                                            .bg(rgb(0x12352e))
                                            .shadow_lg()
                                            .px(px(13.0))
                                            .py(px(7.0))
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .w(px(8.0))
                                                    .h(px(8.0))
                                                    .flex_shrink_0()
                                                    .rounded_full()
                                                    .bg(rgb(if ligado {
                                                        ACENTO_CLARO
                                                    } else {
                                                        AMARELO
                                                    }))
                                                    .with_animation(
                                                        "selo-pulso",
                                                        Animation::new(Duration::from_millis(1600))
                                                            .repeat()
                                                            .with_easing(gpui::ease_in_out),
                                                        |el, delta| {
                                                            let pulso =
                                                                1.0 - (2.0 * delta - 1.0).abs();
                                                            el.opacity(0.35 + 0.65 * pulso)
                                                        },
                                                    ),
                                            )
                                            .child(texto_forte(pill, 12.0, 0x5eead4)),
                                    ),
                            )
                            .children(
                                self.notice
                                    .as_ref()
                                    .filter(|(dono, _, _)| dono.is_none() || *dono == Some(device))
                                    .map(|(_, ok, texto_aviso)| {
                                        div()
                                            .w_full()
                                            .rounded(px(12.0))
                                            .border_1()
                                            .border_color(rgb(if *ok {
                                                0x1d5c4d
                                            } else {
                                                0x6b5a1d
                                            }))
                                            .bg(rgb(if *ok { 0x0c2b26 } else { 0x2b240c }))
                                            .px(px(14.0))
                                            .py(px(10.0))
                                            .child(texto_forte(
                                                quebrar_tokens_longos(texto_aviso),
                                                13.0,
                                                if *ok { ACENTO_CLARO } else { AMARELO },
                                            ))
                                    }),
                            )
                            // Rolagem interna: nada corta embaixo
                            // na janela fixa, em nenhum idioma.
                            .child(
                                div()
                                    .id("conteudo")
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .min_h(px(0.0))
                                    .w_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .pr(px(6.0))
                                    .child(conteudo_animado)
                                    .child(div().h(px(8.0))),
                            ),
                    ),
            )
    }
}

impl Perin {
    /// Menu lateral inteligente: aparelhos com estado real e só
    /// as abas que fazem sentido para o aparelho escolhido.
    fn menu_lateral(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let mouse_ligado = matches!(
            self.mouse.connection,
            Connection::Receiver | Connection::Cable
        );
        let mouse_transporte = match self.mouse.connection {
            Connection::Receiver => t("receptor 2,4 GHz"),
            Connection::Cable => t("cabo USB-C"),
            Connection::ReceiverNoLink => t("receptor sem ligação"),
            Connection::None => t("sem ligação"),
        };
        let mouse_sub = match self.mouse_battery_display() {
            Some(b) if self.charging() => tf(
                "Mouse · {} · carregando · {}%",
                &[mouse_transporte, &b.to_string()],
            ),
            Some(b) => tf("Mouse · {} · {}%", &[mouse_transporte, &b.to_string()]),
            None => match self.mouse.connection {
                Connection::Receiver => t("Mouse · receptor 2,4 GHz").into(),
                Connection::Cable => t("Mouse · cabo USB-C").into(),
                Connection::ReceiverNoLink => t("Mouse · receptor sem ligação").into(),
                Connection::None => t("Mouse · sem ligação").into(),
            },
        };
        let kb_sub = match self.kb_battery_display() {
            Some(b) => tf("Teclado · {} · {}%", &[self.kb_rotulo(), &b.to_string()]),
            None => tf("Teclado · {}", &[self.kb_rotulo()]),
        };

        let aparelho =
            |nome: String, sub: String, ligado: bool, destino: Device, cx: &mut Context<Self>| {
                let ativo = self.device == destino;
                let base = div()
                    .id(("aparelho-menu", destino as usize))
                    .w_full()
                    .rounded(px(14.0))
                    .px(px(12.0))
                    .py(px(11.0))
                    .border_1()
                    .cursor_pointer()
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .hover(|s| s.border_color(rgb(BORDA_HOVER)).shadow_lg())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(rgb(if ligado { ACENTO_CLARO } else { 0x5b6378 })),
                            )
                            .child(texto_forte(nome, 13.0, TEXTO).flex_1().min_w(px(0.0))),
                    )
                    // Subtítulo na largura inteira do cartão: sem
                    // isso o flex espremia o texto numa coluna
                    // estreita sobreposta, captura dele na 2.3.0.
                    .child(texto(sub, 11.0, SUAVE).w_full())
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.select_device(destino);
                        cx.notify();
                    }));
                if ativo {
                    base.bg(degrade(150.0, 0x12352e, CARTAO))
                        .border_color(rgb(ACENTO))
                } else {
                    base.bg(rgb(CARTAO)).border_color(rgb(BORDA))
                }
            };

        let mut nav = div().flex().flex_col().gap(px(5.0)).w_full();
        let abas: &[(&'static str, Page)] = if !self.device_connected(self.device) {
            &[("Ajustes", Page::Ajustes)]
        } else {
            match self.device {
                Device::Mouse => &[
                    ("Início", Page::Inicio),
                    ("DPI e taxa", Page::Dpi),
                    ("Botões", Page::Botoes),
                    ("Perfis", Page::Perfis),
                    ("Ajustes", Page::Ajustes),
                ],
                Device::Keyboard => &[
                    ("Visão geral", Page::KbGeral),
                    ("Iluminação", Page::KbLuz),
                    ("Cor por tecla", Page::KbTeclas),
                    ("Remapeamento", Page::KbMapa),
                    ("Macros", Page::KbMacros),
                    ("Tela TFT", Page::KbTela),
                    ("Ajustes", Page::Ajustes),
                ],
                Device::Controller => &[("Controle", Page::Controle), ("Ajustes", Page::Ajustes)],
                Device::Logitech => &[("Logitech", Page::Logitech), ("Ajustes", Page::Ajustes)],
                Device::Headset => &[("Headset", Page::Headset), ("Ajustes", Page::Ajustes)],
                Device::Webcam => &[("Webcam", Page::Webcam), ("Ajustes", Page::Ajustes)],
                Device::Microfone => &[("Microfone", Page::Microfone), ("Ajustes", Page::Ajustes)],
                Device::Powerplay => &[("Powerplay", Page::Powerplay), ("Ajustes", Page::Ajustes)],
                Device::Sony => &[("Controle Sony", Page::Sony), ("Ajustes", Page::Ajustes)],
            }
        };
        for (rotulo_pt, destino) in abas {
            let rotulo = t(rotulo_pt);
            let destino = *destino;
            let ativo = self.page == destino;
            let base = div()
                .id(rotulo)
                .w_full()
                .rounded(px(11.0))
                .px(px(12.0))
                .py(px(10.0))
                .text_size(px(13.0))
                .cursor_pointer()
                .whitespace_normal()
                .child(rotulo)
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.go(destino);
                    cx.notify();
                }));
            nav = nav.child(if ativo {
                base.bg(degrade(90.0, 0x0e4a42, VERDE_ESCURO))
                    .shadow_md()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
            } else {
                base.text_color(rgb(0xaab2d5))
                    .hover(|s| s.bg(rgb(CARTAO)).text_color(rgb(TEXTO)).shadow_md())
            });
        }

        div()
            .id("menu-lateral")
            .w(px(216.0))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .px(px(16.0))
            .py(px(20.0))
            .bg(degrade(180.0, 0x0d1626, 0x08101c))
            .border_r_1()
            .border_color(rgb(BORDA))
            .shadow_xl()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(11.0))
                    .child(
                        div()
                            .w(px(38.0))
                            .h(px(38.0))
                            .flex_shrink_0()
                            .rounded(px(12.0))
                            .bg(degrade(145.0, 0x123a3a, CARTAO))
                            .border_1()
                            .border_color(rgb(ACENTO))
                            .shadow_lg()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(21.0))
                            .text_color(rgb(ACENTO_CLARO))
                            .child("⚙")
                            .with_animation(
                                "engrenagem",
                                Animation::new(Duration::from_millis(9000))
                                    .repeat()
                                    .with_easing(gpui::linear),
                                |el, delta| el.opacity(0.85 + 0.15 * (1.0 - delta)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(texto_forte("Perin", 20.0, TEXTO).whitespace_nowrap())
                            .child(texto(t("periféricos no PC"), 11.0, SUAVE).whitespace_nowrap()),
                    ),
            )
            .child({
                // Só conectado aparece, regra dele em
                // 2026-12-22: catalogado ausente e marca sem
                // aparelho nunca entram no menu.
                let visiveis = self.menu_devices();
                let mut lista = div().flex().flex_col().gap(px(8.0)).w_full();
                if visiveis.is_empty() {
                    lista =
                        lista.child(texto(t("Nenhum aparelho conectado"), 12.0, SUAVE).w_full());
                }
                for destino in visiveis {
                    lista = lista.child(match destino {
                        Device::Mouse => aparelho(
                            "Darmoshark M3".into(),
                            mouse_sub.clone(),
                            mouse_ligado,
                            Device::Mouse,
                            cx,
                        ),
                        Device::Keyboard => aparelho(
                            "Attack Shark K86".into(),
                            kb_sub.clone(),
                            true,
                            Device::Keyboard,
                            cx,
                        ),
                        Device::Controller => aparelho(
                            "8BitDo Pro 3".into(),
                            self.ctrl_menu_sub(),
                            true,
                            Device::Controller,
                            cx,
                        ),
                        Device::Logitech => aparelho(
                            self.logi.display_name().to_string(),
                            self.logi_menu_sub(),
                            true,
                            Device::Logitech,
                            cx,
                        ),
                        Device::Headset => aparelho(
                            self.s1
                                .da_familia(Familia::Headset)
                                .map(|a| a.nome.clone())
                                .unwrap_or_else(|| "Headset".into()),
                            self.s1_menu_sub(Familia::Headset),
                            true,
                            Device::Headset,
                            cx,
                        ),
                        Device::Webcam => aparelho(
                            self.s1
                                .da_familia(Familia::Webcam)
                                .map(|a| a.nome.clone())
                                .unwrap_or_else(|| "Webcam".into()),
                            self.s1_menu_sub(Familia::Webcam),
                            true,
                            Device::Webcam,
                            cx,
                        ),
                        Device::Microfone => aparelho(
                            self.s1
                                .da_familia(Familia::Microfone)
                                .map(|a| a.nome.clone())
                                .unwrap_or_else(|| t("Microfone").into()),
                            self.s1_menu_sub(Familia::Microfone),
                            true,
                            Device::Microfone,
                            cx,
                        ),
                        Device::Powerplay => aparelho(
                            self.s1
                                .da_familia(Familia::Powerplay)
                                .map(|a| a.nome.clone())
                                .unwrap_or_else(|| "Powerplay".into()),
                            self.s1_menu_sub(Familia::Powerplay),
                            true,
                            Device::Powerplay,
                            cx,
                        ),
                        Device::Sony => aparelho(
                            self.sony
                                .modelo
                                .map(|m| m.nome().to_string())
                                .unwrap_or_else(|| "Sony".into()),
                            self.sony_menu_sub(),
                            true,
                            Device::Sony,
                            cx,
                        ),
                    });
                }
                lista
            })
            .child(nav)
            .child(div().flex_1().min_w(px(0.0)).min_h(px(0.0)))
            .child(texto(
                t("Sem conta, sem nuvem.\nTudo fica no aparelho."),
                11.0,
                SUAVE,
            ))
            .child(
                div()
                    .id("kofi-menu")
                    .rounded(px(11.0))
                    .py(px(8.0))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(ACENTO_CLARO))
                    .hover(|s| s.text_color(rgb(0x5eead4)))
                    .child(t("Apoie no Ko-fi"))
                    .on_click(|_, _, _| open_url("https://ko-fi.com/harleynascimento")),
            )
    }
}

impl Perin {
    fn niveis(&self, cx: &mut Context<Self>, ir_para_dpi: bool) -> gpui::Div {
        let mut linha = div().flex().gap(px(8.0)).w_full();
        for i in 0..DPI_LEVELS {
            let selecionado = self.active_level == i;
            let valor = self.levels[i];
            let cor = NIVEL_CORES[i];
            let cartao_nivel = div()
                .id(("nivel", i))
                .w_full()
                .rounded(px(18.0))
                .p(px(12.0))
                .cursor_pointer()
                .shadow_md()
                .border_1()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(5.0))
                .hover(|s| s.shadow_xl().border_color(rgb(cor)))
                .child(
                    div()
                        .w(px(10.0))
                        .h(px(10.0))
                        .rounded_full()
                        .bg(rgb(cor))
                        .shadow_md(),
                )
                .child(texto_forte(format!("{valor}"), 17.0, TEXTO))
                .child(texto(
                    if selecionado {
                        t("ativo")
                    } else {
                        t(NIVEL_NOMES[i])
                    },
                    12.0,
                    SUAVE,
                ))
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.active_level = i;
                    app.editor_dirty = true;
                    app.fine_dpi = app.levels[i];
                    if ir_para_dpi {
                        app.go(Page::Dpi);
                    }
                    cx.notify();
                }));
            let cartao_nivel = if selecionado {
                cartao_nivel
                    .bg(degrade(160.0, 0x17352f, CARTAO))
                    .border_color(rgb(cor))
                    .shadow_xl()
            } else {
                cartao_nivel.bg(rgb(CARTAO)).border_color(rgb(BORDA))
            };
            let cartao_nivel = std::rc::Rc::new(std::cell::RefCell::new(Some(cartao_nivel)));
            linha = linha.child(div().flex_1().min_w(px(0.0)).with_animation(
                ("nivel-entrada", i),
                entrada(700 + i as u64 * 120),
                move |el, delta| {
                    let el = el.relative().top(px((1.0 - delta) * 18.0)).opacity(delta);
                    match cartao_nivel.borrow_mut().take() {
                        Some(cartao) => el.child(cartao),
                        None => el,
                    }
                },
            ));
        }
        linha
    }

    fn tela_inicio(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (conn_text, conn_big, conn_sub) = match self.mouse.connection {
            Connection::Receiver if self.charging() => (
                t("receptor 2,4 GHz, carregando pelo cabo"),
                t("Carregando"),
                t("leitura pelo receptor, carga pelo cabo"),
            ),
            Connection::Receiver => (t("receptor 2,4 GHz"), t("Receptor"), t("2,4 GHz, sem fio")),
            Connection::Cable => (
                t("cabo USB-C, carregando"),
                t("Carregando"),
                t("na bateria, pelo cabo"),
            ),
            Connection::ReceiverNoLink => (
                t("receptor sem ligação"),
                t("Dormindo"),
                t("mova o mouse para acordar"),
            ),
            Connection::None => (
                t("sem ligação"),
                t("Nenhuma"),
                t("ligue o receptor ou o cabo"),
            ),
        };
        let battery = self.mouse_battery_display();
        let battery_sub = match battery {
            Some(b) => self.mouse_forecast(b),
            None => t("sem leitura agora").to_string(),
        };
        let ultima_leitura = match self.mouse_battery_known {
            Some((_, hora)) if self.mouse_battery_stale => {
                tf("última leitura às {}, valor mantido", &[&hora_local(hora)])
            }
            Some((_, hora)) => tf("última leitura às {}", &[&hora_local(hora)]),
            None => t("sem leitura de bateria ainda").into(),
        };
        let dpi_now = self
            .mouse
            .snapshot
            .as_ref()
            .map(|s| s.active_dpi())
            .unwrap_or(self.levels[self.active_level]);
        let rate_now = self
            .mouse
            .snapshot
            .as_ref()
            .map(|s| s.rate_hz())
            .unwrap_or(RATES_HZ[self.rate_index]);
        let firmware = self.mouse.firmware.clone().unwrap_or_default();
        let profile_name = self.profile_name();
        let tag = |rotulo: String| {
            div()
                .rounded(px(10.0))
                .px(px(13.0))
                .py(px(7.0))
                .bg(rgb(0x0b1524))
                .border_1()
                .border_color(rgb(0x1d5c4d))
                .shadow_md()
                .child(texto_forte(rotulo, 13.0, TEXTO))
        };
        let medidor =
            |id: &'static str, rotulo: &'static str, valor: String, sub: String, duracao: u64| {
                div().flex_1().min_w(px(0.0)).with_animation(
                    id,
                    entrada(duracao),
                    move |el, delta| {
                        el.relative()
                            .top(px((1.0 - delta) * 22.0))
                            .opacity(delta)
                            .child(
                                cartao()
                                    .p(px(16.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(texto_forte(rotulo, 11.0, SUAVE))
                                    .child(
                                        texto_forte(
                                            valor.clone(),
                                            if valor.chars().count() > 7 {
                                                20.0
                                            } else {
                                                27.0
                                            },
                                            TEXTO,
                                        )
                                        .whitespace_nowrap(),
                                    )
                                    .child(texto(sub.clone(), 12.5, SUAVE)),
                            )
                    },
                )
            };
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(
                div().with_animation("hero", entrada(800), move |el, delta| {
                    el.relative()
                        .top(px((1.0 - delta) * 26.0))
                        .opacity(delta)
                        .child(
                            div()
                                .w_full()
                                .rounded(px(26.0))
                                .bg(degrade(120.0, 0x123a3a, 0x0d1a2e))
                                .border_1()
                                .border_color(rgb(0x2e5a52))
                                .shadow_xl()
                                .p(px(24.0))
                                .flex()
                                .items_center()
                                .gap(px(28.0))
                                .hover(|s| s.border_color(rgb(ACENTO)).shadow_xl())
                                .child(
                                    // Mouse desenhado com divs, halo respirando.
                                    div()
                                        .w(px(104.0))
                                        .h(px(164.0))
                                        .flex_shrink_0()
                                        .rounded(px(52.0))
                                        .bg(rgb(0x121830))
                                        .border_1()
                                        .border_color(rgb(0x5eead4))
                                        .shadow_xl()
                                        .relative()
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(51.0))
                                                .top(px(0.0))
                                                .w(px(2.0))
                                                .h(px(60.0))
                                                .bg(rgb(0x1d3a3d)),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(44.0))
                                                .top(px(19.0))
                                                .w(px(16.0))
                                                .h(px(33.0))
                                                .rounded(px(8.0))
                                                .border_1()
                                                .border_color(rgb(ACENTO)),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(37.0))
                                                .top(px(67.0))
                                                .w(px(30.0))
                                                .h(px(9.0))
                                                .rounded_full()
                                                .bg(rgb(0x00c2a8)),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(35.0))
                                                .top(px(99.0))
                                                .w(px(34.0))
                                                .h(px(34.0))
                                                .rounded_full()
                                                .border_1()
                                                .border_color(rgb(ACENTO))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    div()
                                                        .w(px(12.0))
                                                        .h(px(12.0))
                                                        .rounded_full()
                                                        .bg(rgb(0x5eead4)),
                                                ),
                                        )
                                        .with_animation(
                                            "mouse-halo",
                                            Animation::new(Duration::from_millis(3200))
                                                .repeat()
                                                .with_easing(gpui::ease_in_out),
                                            |el, delta| {
                                                let pulso = 1.0 - (2.0 * delta - 1.0).abs();
                                                el.opacity(0.82 + 0.18 * pulso)
                                            },
                                        ),
                                )
                                .child(
                                    div()
                                        .flex_1().min_w(px(0.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(9.0))
                                        .child(texto_forte("Darmoshark M3", 34.0, TEXTO))
                                        .child(texto(
                                            tf(
                                                "Sensor PAW3395 · {}\nConfiguração salva na memória do mouse.",
                                                &[conn_text],
                                            ),
                                            14.0,
                                            0x9aa3c7,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .gap(px(8.0))
                                                .child(tag(format!("{dpi_now} DPI")))
                                                .child(tag(format!("{rate_now} Hz")))
                                                .child(tag(format!(
                                                    "{} {profile_name}",
                                                    t("Perfil {}")
                                                        .trim_end_matches("{}")
                                                        .trim_end()
                                                )))
                                                .children((!firmware.is_empty()).then(|| {
                                                    tag(format!("Firmware {firmware}"))
                                                })),
                                        ),
                                ),
                        )
                }),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .w_full()
                    .child(div().flex_1().min_w(px(0.0)).with_animation(
                        "med-bateria",
                        entrada(900),
                        move |el, delta| {
                            el.relative()
                                .top(px((1.0 - delta) * 22.0))
                                .opacity(delta)
                                .child(
                                    cartao()
                                        .p(px(16.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(texto_forte(t("BATERIA"), 11.0, SUAVE))
                                        .child(texto_forte(
                                            match battery {
                                                Some(b) => {
                                                    format!("{:.0}%", b as f32 * delta)
                                                }
                                                None => "--".to_string(),
                                            },
                                            27.0,
                                            cor_nivel_bateria(battery, false),
                                        ))
                                        .child(texto(battery_sub.clone(), 12.5, SUAVE))
                                        .child(texto(ultima_leitura.clone(), 11.5, 0x6b7288))
                                        .child(div().mt(px(6.0)).child(barra_rel(
                                            battery.map(|b| b as f32 / 100.0).unwrap_or(0.0)
                                                * delta,
                                            7.0,
                                        ))),
                                )
                        },
                    ))
                    .child(medidor(
                        "med-dpi",
                        t("DPI ATUAL"),
                        format!("{dpi_now}"),
                        tf("nível {} de 5", &[&(self.active_level + 1).to_string()]),
                        1020,
                    ))
                    .child(medidor(
                        "med-taxa",
                        t("TAXA DE RESPOSTA"),
                        format!("{rate_now} Hz"),
                        tf(
                            "{} ms entre relatórios",
                            &[&(1000 / rate_now.max(1)).to_string()],
                        ),
                        1140,
                    ))
                    .child(medidor(
                        "med-conexao",
                        t("CONEXÃO"),
                        conn_big.to_string(),
                        conn_sub.to_string(),
                        1260,
                    )),
            )
            .child(self.niveis(cx, true))
    }

    fn tela_dpi(&self, cx: &mut Context<Self>) -> gpui::Div {
        let fine = self.fine_dpi;
        let mut taxas = div().flex().flex_wrap().gap(px(8.0)).items_center();
        for (i, rotulo) in ["125 Hz", "500 Hz", "1000 Hz"].iter().enumerate() {
            let selecionada = self.rate_index == i;
            let item = div()
                .id(("taxa", i))
                .w(px(110.0))
                .rounded(px(12.0))
                .py(px(10.0))
                .cursor_pointer()
                .border_1()
                .shadow_md()
                .flex()
                .justify_center()
                .hover(|s| s.shadow_xl().border_color(rgb(ACENTO)))
                .child(texto_forte(
                    *rotulo,
                    14.0,
                    if selecionada { 0xffffff } else { 0xaab2d5 },
                ))
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.rate_index = i;
                    app.editor_dirty = true;
                    cx.notify();
                }));
            taxas = taxas.child(if selecionada {
                item.bg(degrade(90.0, 0x0e4a42, VERDE_ESCURO))
                    .border_color(rgb(ACENTO))
            } else {
                item.bg(rgb(CARTAO)).border_color(rgb(BORDA))
            });
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(texto(
                t("Toque num nível para deixar ativo. O ajuste fino muda o valor do nível selecionado."),
                13.0,
                SUAVE,
            ))
            .child(self.niveis(cx, false))
            .child(div().with_animation("ajuste-fino", entrada(1000), move |el, delta| {
                el.relative()
                    .top(px((1.0 - delta) * 20.0))
                    .opacity(delta)
                    .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(
                                        texto_forte(t("Ajuste fino do nível ativo"), 15.0, TEXTO)
                                            .flex_1()
                                            .min_w(px(0.0)),
                                    )
                                    .child(
                                        texto_linha_forte(format!("{fine} DPI"), 15.0, ACENTO_CLARO),
                                    ),
                            )
                            .child(barra_rel(
                                (fine as f32 - 100.0) / 25900.0 * delta,
                                8.0,
                            )),
                    )
            }))
            .child(
                div()
                    .flex()
                    .w_full()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        botao("- 400", false)
                            .id("dpi-menos-400")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.fine_dpi = app.fine_dpi.saturating_sub(400).max(100);
                                app.editor_dirty = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        botao("- 50", false)
                            .id("dpi-menos-50")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.fine_dpi = app.fine_dpi.saturating_sub(50).max(100);
                                app.editor_dirty = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        botao("+ 50", false)
                            .id("dpi-mais-50")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.fine_dpi = (app.fine_dpi + 50).min(26000);
                                app.editor_dirty = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        botao("+ 400", false)
                            .id("dpi-mais-400")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.fine_dpi = (app.fine_dpi + 400).min(26000);
                                app.editor_dirty = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        texto(t("de 100 a 26.000, em passos de 50"), 12.0, SUAVE)
                            .flex_1()
                            .min_w(px(180.0)),
                    ),
            )
            .child(
                cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(texto_forte(t("Taxa de resposta"), 15.0, TEXTO))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_between()
                            .items_center()
                            .gap(px(12.0))
                            .child(taxas)
                            .child(
                                botao(t("Salvar no mouse"), true)
                                    .id("salvar-dpi")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.save_dpi();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    fn tela_botoes(&self) -> gpui::Div {
        let botoes = [
            (t("Esquerdo"), t("Clique esquerdo")),
            (t("Direito"), t("Clique direito")),
            (t("Roda"), t("Clique do meio")),
            (t("Botão de DPI"), t("Trocar nível de DPI")),
            (t("Lateral frente"), t("Avançar")),
            (t("Lateral trás"), t("Voltar")),
        ];
        let mut tela = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w_full()
            .child(texto(
                t("Nesta versão os botões são só leitura dos padrões. O remapeamento entra depois de confirmar a leitura dos botões no seu M3."),
                13.0,
                SUAVE,
            ));
        for (i, (nome, funcao)) in botoes.iter().enumerate() {
            let nome = *nome;
            let funcao = *funcao;
            tela = tela.child(div().with_animation(
                ("botao-linha", i),
                entrada(650 + i as u64 * 110),
                move |el, delta| {
                    el.relative()
                        .top(px((1.0 - delta) * 16.0))
                        .opacity(delta)
                        .child(
                            cartao()
                                .px(px(18.0))
                                .py(px(15.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(texto_forte(nome, 14.5, TEXTO).flex_1().min_w(px(0.0)))
                                .child(texto_linha(funcao, 13.5, SUAVE)),
                        )
                },
            ));
        }
        tela
    }

    fn tela_perfis(&self, cx: &mut Context<Self>) -> gpui::Div {
        let atual = self.profile_index();
        let mut linha = div().flex().gap(px(12.0)).w_full();
        for i in 0..3 {
            let nome = self
                .settings
                .profile_names
                .get(i)
                .cloned()
                .unwrap_or_else(|| tf("Perfil {}", &[&(i + 1).to_string()]));
            let ativo = atual == i;
            let cartao_perfil = div()
                .id(("perfil", i))
                .w_full()
                .rounded(px(20.0))
                .p(px(22.0))
                .cursor_pointer()
                .border_1()
                .shadow_lg()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .hover(|s| s.shadow_xl().border_color(rgb(ACENTO)))
                .child(texto_forte(nome, 20.0, TEXTO))
                .child(texto(
                    if ativo {
                        t("ativo agora")
                    } else {
                        t("toque para usar")
                    },
                    12.5,
                    SUAVE,
                ))
                .on_click(cx.listener(move |app, _, _, cx| {
                    let _ = app.cmd_tx.send(Command::SwitchProfile(i as u8));
                    app.notice = Some((Some(Device::Mouse), true, t("Trocando de perfil…").into()));
                    cx.notify();
                }));
            let cartao_perfil = std::rc::Rc::new(std::cell::RefCell::new(Some(if ativo {
                cartao_perfil
                    .bg(degrade(150.0, 0x17352f, CARTAO))
                    .border_color(rgb(ACENTO))
            } else {
                cartao_perfil
                    .bg(degrade(150.0, CARTAO_ALTO, CARTAO))
                    .border_color(rgb(BORDA))
            })));
            linha = linha.child(div().flex_1().min_w(px(0.0)).with_animation(
                ("perfil-entrada", i),
                entrada(750 + i as u64 * 140),
                move |el, delta| {
                    let el = el.relative().top(px((1.0 - delta) * 20.0)).opacity(delta);
                    match cartao_perfil.borrow_mut().take() {
                        Some(cartao) => el.child(cartao),
                        None => el,
                    }
                },
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(texto(
                t("Perfis guardados na memória do mouse. Toque para trocar."),
                13.0,
                SUAVE,
            ))
            .child(linha)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(
                        botao(t("Exportar perfil"), false)
                            .id("exportar")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.export_profile();
                                cx.notify();
                            })),
                    )
                    .child(botao(t("Importar perfil"), false).id("importar").on_click(
                        cx.listener(|app, _, _, cx| {
                            app.import_profile();
                            cx.notify();
                        }),
                    )),
            )
    }

    fn export_profile(&mut self) {
        #[cfg(windows)]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t("Perfil Perin"), &["json"])
                .set_file_name("perfil-perin.json")
                .save_file()
            {
                let file = ProfileFile {
                    dpi_levels: self.levels,
                    active_level: self.active_level,
                    rate_hz: RATES_HZ[self.rate_index],
                    lift_off_high: self.lift_off_high,
                    debounce_ms: self.debounce_ms,
                    profile_names: self.settings.profile_names.clone(),
                };
                match serde_json::to_string_pretty(&file)
                    .map_err(|e| e.to_string())
                    .and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()))
                {
                    Ok(()) => {
                        self.notice = Some((
                            None,
                            true,
                            tf("Perfil exportado para {}.", &[&path.display().to_string()]),
                        ))
                    }
                    Err(_) => {
                        self.notice = Some((
                            None,
                            false,
                            t("Não consegui gravar o arquivo do perfil.").into(),
                        ))
                    }
                }
            }
        }
    }

    fn import_profile(&mut self) {
        #[cfg(windows)]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t("Perfil Perin"), &["json"])
                .pick_file()
            {
                let parsed = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|t| serde_json::from_str::<ProfileFile>(&t).ok());
                match parsed {
                    Some(file) => {
                        self.levels = file.dpi_levels;
                        self.active_level = file.active_level.min(4);
                        self.rate_index = RATES_HZ
                            .iter()
                            .position(|r| *r == file.rate_hz)
                            .unwrap_or(2);
                        self.lift_off_high = file.lift_off_high;
                        self.debounce_ms = file.debounce_ms;
                        self.fine_dpi = self.levels[self.active_level];
                        self.editor_dirty = true;
                        if !file.profile_names.is_empty() {
                            self.settings.profile_names = file.profile_names;
                            let mut notice = None;
                            self.settings.save_or_notice(&mut notice);
                            if notice.is_some() {
                                self.notice = notice;
                                return;
                            }
                        }
                        self.notice = Some((
                            None,
                            true,
                            t("Perfil importado. Toque em Salvar no mouse para gravar.").into(),
                        ));
                    }
                    None => {
                        self.notice = Some((
                            None,
                            false,
                            t("Esse arquivo não é um perfil do Perin.").into(),
                        ))
                    }
                }
            }
        }
    }
}

/// Nome do modo de iluminação sem inventar: o protocolo traz o
/// número, a prévia fala em 21 efeitos e o modo 13 é o
/// personalizado das cores por tecla.
fn kb_mode_label(mode: u8) -> String {
    if mode == k86::LIGHTING_MODE_CUSTOM {
        t("Personalizado").into()
    } else {
        tf("Efeito {}", &[&mode.to_string()])
    }
}

#[derive(Clone, Copy, PartialEq)]
enum KbDesenho {
    Geral,
    Pintar,
    Mapear,
}

impl Perin {
    fn kb_slot_of_label(&self, label: &'static str) -> Option<u8> {
        let familia = self.kb.family.unwrap_or(k86::Family::Yc3123);
        let normalizar = |s: &'static str| -> &'static str {
            match s {
                "Caps" => "Caps",
                "⌫" => "Backspace",
                "Del" => "Del",
                "PgUp" => "PgUp",
                "PgDn" => "PgDn",
                "Shift" => "LShift",
                "Ctrl" => "LCtrl",
                "Win" => "LWin",
                "Alt" => "LAlt",
                "←" => "Left",
                "↓" => "Down",
                "↑" => "Up",
                "→" => "Right",
                outro => outro,
            }
        };
        let alvo = normalizar(label);
        k86::slot_labels(familia)
            .iter()
            .find(|(_, nome)| *nome == alvo)
            .map(|(slot, _)| *slot)
    }

    fn kb_painted_color(&self, slot: Option<u8>) -> Option<(u8, u8, u8)> {
        let slot = slot?;
        self.kb_painted
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, cor)| *cor)
            .filter(|cor| *cor != (0, 0, 0))
    }

    /// Desenho do K86 idêntico ao da prévia, com botão giratório,
    /// WASD verde-água, setas azuis e Esc roxo quando não há
    /// pintura lida do aparelho por cima.
    fn desenho_teclado(&self, cx: &mut Context<Self>, modo: KbDesenho) -> gpui::Div {
        const FILEIRAS: &[&[&str]] = &[
            &[
                "Esc", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "⌫", "Del",
            ],
            &[
                "Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\", "PgUp",
            ],
            &[
                "Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter", "PgDn",
            ],
            &[
                "Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift", "↑", "End",
            ],
            &["Ctrl", "Win", "Alt", "Space", "Alt", "Fn", "←", "↓", "→"],
        ];
        let mut desenho = div()
            .w_full()
            .bg(rgb(0x0a111d))
            .border_1()
            .border_color(rgb(BORDA))
            .rounded(px(18.0))
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div().w_full().flex().justify_end().child(
                    div()
                        .w(px(34.0))
                        .h(px(34.0))
                        .rounded_full()
                        .bg(degrade(145.0, ACENTO_CLARO, CARTAO_ALTO))
                        .border_1()
                        .border_color(rgb(0x2a3a4d))
                        .shadow_md()
                        .with_animation(
                            "botao-giratorio",
                            Animation::new(Duration::from_millis(3600))
                                .repeat()
                                .with_easing(gpui::ease_in_out),
                            |el, delta| {
                                let pulso = 1.0 - (2.0 * delta - 1.0).abs();
                                el.opacity(0.75 + 0.25 * pulso)
                            },
                        ),
                ),
            );
        for (linha, teclas) in FILEIRAS.iter().enumerate() {
            let mut fileira = div().flex().gap(px(5.0)).w_full();
            for (coluna, rotulo) in teclas.iter().enumerate() {
                let rotulo = *rotulo;
                let slot = self.kb_slot_of_label(rotulo);
                let pintada = self.kb_painted_color(slot);
                let (fundo, frente) = match pintada {
                    Some(cor) => (cor_rgb(cor), 0x071018),
                    None if ["W", "A", "S", "D"].contains(&rotulo) => (ACENTO_CLARO, 0x071018),
                    None if rotulo == "Esc" => (0x3b2d5c, 0xcbd5ff),
                    None if ["←", "↓", "→", "↑"].contains(&rotulo) => (0x23405a, 0xcbd5ff),
                    None => (CARTAO_ALTO, 0xcbd5ff),
                };
                let selecionada =
                    modo == KbDesenho::Mapear && slot.is_some() && self.kb_selected_slot == slot;
                let mut tecla = div()
                    .id(("tecla", linha * 20 + coluna))
                    .h(px(34.0))
                    .rounded(px(7.0))
                    .bg(rgb(fundo))
                    .border_1()
                    .border_color(rgb(if selecionada { ACENTO_CLARO } else { 0x2a3a4d }))
                    .shadow_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(9.5))
                    .text_color(rgb(frente))
                    .child(if rotulo == "Space" { "" } else { rotulo });
                tecla = if rotulo == "Space" {
                    tecla.flex_1().min_w(px(0.0))
                } else if linha == 4 {
                    tecla.w(px(46.0)).flex_shrink_0()
                } else {
                    tecla.flex_1().min_w(px(0.0))
                };
                if modo != KbDesenho::Geral {
                    tecla = tecla
                        .cursor_pointer()
                        .hover(|s| s.border_color(rgb(ACENTO_CLARO)).shadow_lg());
                    if let Some(slot) = slot {
                        tecla = tecla.on_click(cx.listener(move |app, _, _, cx| {
                            match modo {
                                KbDesenho::Pintar => {
                                    let cor = app.kb_paint_color;
                                    if let Some(existente) =
                                        app.kb_painted.iter_mut().find(|(s, _)| *s == slot)
                                    {
                                        existente.1 = cor;
                                    } else {
                                        app.kb_painted.push((slot, cor));
                                    }
                                    app.kb_paint_dirty = true;
                                }
                                KbDesenho::Mapear => {
                                    app.kb_selected_slot = Some(slot);
                                }
                                KbDesenho::Geral => {}
                            }
                            cx.notify();
                        }));
                    }
                }
                fileira = fileira.child(tecla);
            }
            desenho = desenho.child(fileira);
        }
        desenho
    }

    fn kb_sem_ligacao(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if self.kb.connected {
            // Conectado pelo receptor: a tela diz o que fica pelo
            // cabo, em vez de deixar o botão falhar sem explicação.
            if self.kb.transport == Some(k86::Transport::Receiver) {
                return Some(nota(t(
                    "Pelo receptor 2,4 GHz: leitura, iluminação principal, sono e relógio da tela. Perfil, iluminação lateral, debounce, remapeamento, macros, cor por tecla, estatísticas e imagem da tela são pelo cabo USB.",
                )));
            }
            return None;
        }
        Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(nota(t(
                    "Teclado não encontrado pelo cabo nem pelo receptor. Ligue o cabo, ou confira o receptor no USB e a chave do K86 em 2,4 GHz, acorde com uma tecla e leia de novo. Pelo receptor entram leitura, iluminação, sono e relógio da tela; perfil, remapeamento, macros, cor por tecla e imagem da tela são pelo cabo.",
                )))
                .child(
                    div().flex().flex_wrap().gap(px(8.0)).child(
                        botao(t("Ler o teclado de novo"), true)
                            .id("kb-ler-de-novo")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.kb_last_refresh = Instant::now();
                                let _ = app.kb_cmd_tx.send(k86::Command::Refresh);
                                app.notice =
                                    Some((Some(Device::Keyboard), true, t("Lendo o teclado…").into()));
                                cx.notify();
                            })),
                    ),
                ),
        )
    }

    fn tela_kb_geral(&self, cx: &mut Context<Self>) -> gpui::Div {
        let perfil = self
            .kb
            .profile
            .map(|p| tf("{} de 3", &[&(p + 1).to_string()]))
            .unwrap_or_else(|| t("sem leitura").into());
        let familia = self
            .kb
            .family
            .map(|f| f.label().to_string())
            .unwrap_or_else(|| t("identificada na leitura").into());
        let firmware = match (self.kb.firmware_id, self.kb.firmware_version) {
            (Some(id), Some(versao)) => format!("id {id} · v{versao}"),
            (Some(id), None) => format!("id {id}"),
            _ => t("só pelo oficial").into(),
        };
        let luz_atual = match self.kb.lighting {
            Some(luz) => tf(
                "{}, brilho {}%, laterais {}.",
                &[
                    &kb_mode_label(luz.mode),
                    &(luz.brightness as u32 * 25).to_string(),
                    if self.kb.side_lighting.is_some() {
                        t("ligadas")
                    } else {
                        t("sem leitura")
                    },
                ],
            ),
            None => t("sem leitura de iluminação ainda").into(),
        };
        let mut tela = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(self.desenho_teclado(cx, KbDesenho::Geral));
        tela = tela
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(7.0))
                    .child(titulo_cartao(t("Bateria")))
                    .child(texto_forte(
                        match self.kb_battery_display() {
                            Some(b) => format!("{b}%"),
                            None => "--".into(),
                        },
                        38.0,
                        TEXTO,
                    ))
                    .child(barra_rel(
                        self.kb_battery_display().unwrap_or(0) as f32 / 100.0,
                        9.0,
                    ))
                    .child(texto(
                        match self.kb_battery_display() {
                            Some(b) => self.kb_forecast(b),
                            None if self.kb_no_cabo() => {
                                t("No cabo USB, sem leitura de bateria ainda. O percentual vem pelo receptor 2,4 GHz.").into()
                            }
                            None if self.kb_maquina.receptor_presente() && !self.kb_maquina.receptor_online() => {
                                t("Teclado dormindo ou desligado no receptor. Acorde ele para ler a bateria.").into()
                            }
                            None => t("Sem leitura ainda. A bateria vem pelo receptor 2,4 GHz, confira se ele está no USB e o teclado em 2,4 GHz.").into(),
                        },
                        12.0,
                        SUAVE,
                    ))
                    .children(
                        (self.kb_charging()
                            || (self.kb_no_cabo() && self.kb_battery_display() == Some(100)))
                        .then(|| {
                            texto(
                                t("Carregando inferido pela presença do cabo USB. O percentual é o da última leitura pelo receptor 2,4 GHz."),
                                11.5,
                                0x6b7288,
                            )
                        }),
                    )
                    .child(texto(
                        match self.kb_battery_known {
                            Some((_, hora)) => tf(
                                "última leitura às {} pelo receptor 2,4 GHz",
                                &[&hora_local(hora)],
                            ),
                            None => t("última leitura: sem leitura ainda").into(),
                        },
                        11.5,
                        0x6b7288,
                    )),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .child(titulo_cartao(t("Conexão e modo")))
                    .child(item_linha(t("Conexão"), self.kb_rotulo()))
                    .child(item_linha(t("Família do aparelho"), familia))
                    .child(item_linha("Firmware", firmware))
                    .child(item_linha(t("Perfil ativo"), perfil)),
            ))
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .child(titulo_cartao(t("Iluminação atual")))
                    .child(texto(luz_atual, 12.5, SUAVE))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(t("Abrir iluminação"), false)
                                .id("kb-abrir-luz")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.go(Page::KbLuz);
                                    cx.notify();
                                })),
                        ),
                    ),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .child(titulo_cartao(t("Tela TFT")))
                    .child(texto(
                        tf(
                            "Mostrando {}. Imagem e GIF na aba própria.",
                            &[t(self.kb_screen_label)],
                        ),
                        12.5,
                        SUAVE,
                    ))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(t("Abrir tela TFT"), false)
                                .id("kb-abrir-tela")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.go(Page::KbTela);
                                    cx.notify();
                                })),
                        ),
                    ),
            ))
            .child(nota(t(
                "Configuração por cabo USB. Por 2,4 GHz e Bluetooth, o K86 continua digitando normal, mas configurar fica para depois. Firmware só pelo programa oficial.",
            )));
        tela
    }

    fn kb_passo(
        &self,
        cx: &mut Context<Self>,
        id: &'static str,
        rotulo: &'static str,
        valor: String,
        fracao: f32,
        acao: fn(&mut Perin, i32),
    ) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(px(8.0))
                    .child(texto(rotulo, 12.5, SUAVE).flex_1().min_w(px(0.0)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(botao("-", false).id((id, 0usize)).on_click(cx.listener(
                                move |app, _, _, cx| {
                                    acao(app, -1);
                                    cx.notify();
                                },
                            )))
                            .child(texto_forte(valor, 13.0, ACENTO_CLARO))
                            .child(botao("+", false).id((id, 1usize)).on_click(cx.listener(
                                move |app, _, _, cx| {
                                    acao(app, 1);
                                    cx.notify();
                                },
                            ))),
                    ),
            )
            .child(barra_rel(fracao, 7.0))
    }

    fn kb_cores(
        &self,
        cx: &mut Context<Self>,
        id: &'static str,
        atual: Option<(u8, u8, u8)>,
        acao: fn(&mut Perin, Option<(u8, u8, u8)>),
    ) -> gpui::Div {
        let mut linha = div().flex().flex_wrap().items_center().gap(px(9.0));
        for (i, cor) in CORES_K86.iter().enumerate() {
            let cor = *cor;
            let selecionada = atual == Some(cor);
            linha = linha.child(
                div()
                    .id((id, i))
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded_full()
                    .bg(rgb(cor_rgb(cor)))
                    .border_1()
                    .border_color(rgb(if selecionada { 0xffffff } else { 0xffffff33 }))
                    .shadow_md()
                    .cursor_pointer()
                    .hover(|s| s.shadow_lg())
                    .on_click(cx.listener(move |app, _, _, cx| {
                        acao(app, Some(cor));
                        cx.notify();
                    })),
            );
        }
        linha.child(
            chip(t("Arco-íris"), atual.is_none())
                .id((id, 99usize))
                .on_click(cx.listener(move |app, _, _, cx| {
                    acao(app, None);
                    cx.notify();
                })),
        )
    }

    fn tela_kb_luz(&self, cx: &mut Context<Self>) -> gpui::Div {
        let luz = self.kb_light;
        let lateral = self.kb_side;
        let mut efeitos = linha_chips();
        for modo in 0..=20u8 {
            efeitos = efeitos.child(
                chip(kb_mode_label(modo), luz.mode == modo)
                    .id(("kb-efeito", modo as usize))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_light.mode = modo;
                        app.kb_light_dirty = true;
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(titulo_cartao(t("Efeito das teclas")))
                    .child(texto(
                        t("21 efeitos do aparelho, com cor ou arco-íris."),
                        12.0,
                        SUAVE,
                    ))
                    .child(efeitos)
                    .child(self.kb_passo(
                        cx,
                        "kb-brilho",
                        t("Brilho"),
                        format!("{}%", luz.brightness as u32 * 25),
                        luz.brightness as f32 / 4.0,
                        |app, delta| {
                            app.kb_light.brightness =
                                (app.kb_light.brightness as i32 + delta).clamp(0, 4) as u8;
                            app.kb_light_dirty = true;
                        },
                    ))
                    .child(self.kb_passo(
                        cx,
                        "kb-velocidade",
                        t("Velocidade"),
                        format!("{}", luz.speed),
                        luz.speed as f32 / 4.0,
                        |app, delta| {
                            app.kb_light.speed =
                                (app.kb_light.speed as i32 + delta).clamp(0, 4) as u8;
                            app.kb_light_dirty = true;
                        },
                    ))
                    .child(self.kb_passo(
                        cx,
                        "kb-opcao",
                        t("Opção do efeito"),
                        format!("{}", luz.option),
                        luz.option as f32 / 15.0,
                        |app, delta| {
                            app.kb_light.option =
                                (app.kb_light.option as i32 + delta).clamp(0, 15) as u8;
                            app.kb_light_dirty = true;
                        },
                    ))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(
                                if self.kb_light_dirty {
                                    t("Salvar iluminação")
                                } else {
                                    t("Iluminação salva")
                                },
                                true,
                            )
                            .id("kb-salvar-luz")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let lighting = app.kb_light;
                                app.kb_light_dirty = false;
                                app.kb_send(
                                    k86::Command::SetLighting(lighting),
                                    "Salvando a iluminação…",
                                );
                                cx.notify();
                            })),
                        ),
                    ),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(titulo_cartao(t("Cor")))
                    .child(texto(t("Cor do efeito e das laterais."), 12.0, SUAVE))
                    .child(self.kb_cores(cx, "kb-cor", luz.color, |app, cor| {
                        app.kb_light.color = cor;
                        app.kb_light_dirty = true;
                    }))
                    .child(titulo_cartao(t("Laterais")))
                    .child(item_linha(
                        t("Laterais"),
                        tf(
                            "{} · brilho {}%",
                            &[
                                &kb_mode_label(lateral.mode),
                                &(lateral.brightness as u32 * 25).to_string(),
                            ],
                        ),
                    ))
                    .child(self.kb_passo(
                        cx,
                        "kb-lateral-modo",
                        t("Efeito das laterais"),
                        format!("{}", lateral.mode),
                        lateral.mode as f32 / 20.0,
                        |app, delta| {
                            app.kb_side.mode =
                                (app.kb_side.mode as i32 + delta).clamp(0, 20) as u8;
                            app.kb_side_dirty = true;
                        },
                    ))
                    .child(self.kb_passo(
                        cx,
                        "kb-lateral-brilho",
                        t("Brilho das laterais"),
                        format!("{}%", lateral.brightness as u32 * 25),
                        lateral.brightness as f32 / 4.0,
                        |app, delta| {
                            app.kb_side.brightness =
                                (app.kb_side.brightness as i32 + delta).clamp(0, 4) as u8;
                            app.kb_side_dirty = true;
                        },
                    ))
                    .child(self.kb_passo(
                        cx,
                        "kb-lateral-velocidade",
                        t("Velocidade das laterais"),
                        format!("{}", lateral.speed),
                        lateral.speed as f32 / 3.0,
                        |app, delta| {
                            app.kb_side.speed =
                                (app.kb_side.speed as i32 + delta).clamp(0, 3) as u8;
                            app.kb_side_dirty = true;
                        },
                    ))
                    .child(self.kb_cores(cx, "kb-cor-lateral", lateral.color, |app, cor| {
                        app.kb_side.color = cor;
                        app.kb_side_dirty = true;
                    }))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(
                                if self.kb_side_dirty {
                                    t("Salvar laterais")
                                } else {
                                    t("Laterais salvas")
                                },
                                true,
                            )
                            .id("kb-salvar-laterais")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let lighting = app.kb_side;
                                app.kb_side_dirty = false;
                                app.kb_send(
                                    k86::Command::SetSideLighting(lighting),
                                    "Salvando as laterais…",
                                );
                                cx.notify();
                            })),
                        ),
                    ),
            ))
            .child(nota(t(
                "Salvar grava no teclado e lê de volta para confirmar. Sem confirmação, o Perin avisa em vez de fingir que salvou.",
            )))
    }

    fn tela_kb_teclas(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut cores = div().flex().flex_wrap().items_center().gap(px(9.0));
        for (i, cor) in CORES_K86.iter().enumerate() {
            let cor = *cor;
            let selecionada = self.kb_paint_color == cor;
            cores = cores.child(
                div()
                    .id(("kb-pintura-cor", i))
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded_full()
                    .bg(rgb(cor_rgb(cor)))
                    .border_1()
                    .border_color(rgb(if selecionada { 0xffffff } else { 0xffffff33 }))
                    .shadow_md()
                    .cursor_pointer()
                    .hover(|s| s.shadow_lg())
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_paint_color = cor;
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(self.desenho_teclado(cx, KbDesenho::Pintar))
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(titulo_cartao(t("Pintar teclas")))
                    .child(texto(
                        t("Toque nas teclas para pintar no efeito Personalizado."),
                        12.0,
                        SUAVE,
                    ))
                    .child(cores),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(titulo_cartao(t("Aplicar")))
                    .child(texto(
                        tf(
                            "{} teclas pintadas. Exemplo da prévia: WASD verde-água, setas azuis, Esc vermelho.",
                            &[&self.kb_painted.iter().filter(|(_, cor)| *cor != (0, 0, 0)).count().to_string()],
                        ),
                        12.0,
                        SUAVE,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                botao(t("Aplicar no teclado"), true)
                                    .id("kb-aplicar-cores")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        let cores = app.kb_painted.clone();
                                        app.kb_paint_dirty = false;
                                        app.kb_send(
                                            k86::Command::SetPerKeyColors(cores),
                                            "Aplicando as cores por tecla…",
                                        );
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Limpar pintura"), false)
                                    .id("kb-limpar-cores")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        // Preto em todos os slots que a
                                        // leitura alcança: aplicar apaga
                                        // a pintura no aparelho.
                                        app.kb_painted = (0..112u8)
                                            .map(|slot| (slot, (0, 0, 0)))
                                            .collect();
                                        app.kb_paint_dirty = true;
                                        cx.notify();
                                    })),
                            ),
                    ),
            ))
            .child(nota(t(
                "Aplicar troca a iluminação para o modo Personalizado e grava as cores com leitura de volta. As teclas fora do desenho lido continuam como estão no aparelho.",
            )))
    }
}

/// Perfil do teclado exportável: matriz normal e Fn e cores por
/// tecla lidas do aparelho, em arquivo do usuário.
#[derive(Serialize, Deserialize)]
struct KbProfileFile {
    profile: u8,
    keys: Vec<(u8, [u8; 4])>,
    fn_keys: Vec<(u8, [u8; 4])>,
    per_key_colors: Vec<(u8, (u8, u8, u8))>,
}

impl Perin {
    fn kb_current_binding(&self, slot: u8) -> Option<[u8; 4]> {
        let matriz = if self.kb_fn_layer {
            &self.kb.fn_keys
        } else {
            &self.kb.keys
        };
        matriz
            .iter()
            .find(|binding| binding.slot == slot)
            .map(|binding| binding.action)
    }

    fn kb_slot_label(&self, slot: u8) -> String {
        let familia = self.kb.family.unwrap_or(k86::Family::Yc3123);
        k86::slot_labels(familia)
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, nome)| nome.to_string())
            .unwrap_or_else(|| format!("slot {slot}"))
    }

    fn tela_kb_mapa(&self, cx: &mut Context<Self>) -> gpui::Div {
        let perfil_atual = self.kb.profile.unwrap_or(0);
        let mut perfis = linha_chips();
        for perfil in 0..3u8 {
            perfis = perfis.child(
                chip(
                    tf("Perfil {}", &[&(perfil + 1).to_string()]),
                    perfil_atual == perfil,
                )
                .id(("kb-perfil", perfil as usize))
                .on_click(cx.listener(move |app, _, _, cx| {
                    if app.kb.profile != Some(perfil) {
                        app.kb_send(
                            k86::Command::SetProfile(perfil),
                            "Trocando o perfil do teclado…",
                        );
                    }
                    cx.notify();
                })),
            );
        }
        perfis = perfis.child(
            chip(t("Camada Fn"), self.kb_fn_layer)
                .id("kb-camada-fn")
                .on_click(cx.listener(|app, _, _, cx| {
                    app.kb_fn_layer = !app.kb_fn_layer;
                    app.kb_pending_action = None;
                    cx.notify();
                })),
        );

        // Teclas alteradas em relação ao uso esperado do desenho.
        let matriz = if self.kb_fn_layer {
            &self.kb.fn_keys
        } else {
            &self.kb.keys
        };
        let mut alteradas: Vec<(String, String)> = Vec::new();
        for binding in matriz {
            let rotulo = self.kb_slot_label(binding.slot);
            let esperado = usage_from_key(&rotulo.to_ascii_lowercase());
            let alterada = match k86::decode_action(binding.action) {
                k86::Action::Key(usage) => esperado.map(|e| e != usage).unwrap_or(false),
                _ => true,
            };
            if alterada {
                alteradas.push((rotulo, action_label(binding.action)));
            }
        }
        let total_alteradas = alteradas.len();
        let mut lista_alteradas = div().flex().flex_col().gap(px(9.0)).w_full();
        if alteradas.is_empty() {
            lista_alteradas = lista_alteradas.child(texto(
                t("Nenhuma tecla alterada nesta camada, pela leitura atual."),
                12.0,
                SUAVE,
            ));
        }
        for (rotulo, acao) in alteradas.into_iter().take(10) {
            lista_alteradas = lista_alteradas.child(item_linha(rotulo, acao));
        }
        if total_alteradas > 10 {
            lista_alteradas = lista_alteradas.child(texto(
                tf(
                    "e mais {} teclas alteradas",
                    &[&(total_alteradas - 10).to_string()],
                ),
                12.0,
                SUAVE,
            ));
        }

        let selecionada_texto = match self.kb_selected_slot {
            Some(slot) => {
                let atual = self
                    .kb_current_binding(slot)
                    .map(action_label)
                    .unwrap_or_else(|| t("sem leitura").into());
                tf(
                    "Tecla {} faz {} agora.",
                    &[&self.kb_slot_label(slot), &atual],
                )
            }
            None => t("Escolha a tecla no desenho, depois a função nova.").into(),
        };
        let pendente_texto = match self.kb_pending_action {
            Some(acao) => tf("Função nova escolhida: {}", &[&action_label(acao)]),
            None => t("Nenhuma função nova escolhida ainda.").into(),
        };

        let mut funcoes = linha_chips();
        const FUNCOES: &[(&str, u8)] = &[
            ("Esc", 0x29),
            ("Tab", 0x2b),
            ("Caps", 0x39),
            ("Enter", 0x28),
            ("Space", 0x2c),
            ("Backspace", 0x2a),
            ("Del", 0x4c),
            ("Home", 0x4a),
            ("End", 0x4d),
            ("PgUp", 0x4b),
            ("PgDn", 0x4e),
            ("Left", 0x50),
            ("Right", 0x4f),
            ("Up", 0x52),
            ("Down", 0x51),
            ("LCtrl", 0xe0),
            ("LShift", 0xe1),
            ("LAlt", 0xe2),
            ("LWin", 0xe3),
        ];
        for (i, (rotulo, usage)) in FUNCOES.iter().enumerate() {
            let usage = *usage;
            let acao = k86::action_key(usage);
            funcoes = funcoes.child(
                chip(*rotulo, self.kb_pending_action == Some(acao))
                    .id(("kb-funcao", i))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_pending_action = Some(acao);
                        cx.notify();
                    })),
            );
        }
        for letra in 0..26u8 {
            let usage = 0x04 + letra;
            let acao = k86::action_key(usage);
            funcoes = funcoes.child(
                chip(usage_label(usage), self.kb_pending_action == Some(acao))
                    .id(("kb-funcao-letra", letra as usize))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_pending_action = Some(acao);
                        cx.notify();
                    })),
            );
        }
        let midia: [(&'static str, u16); 6] = [
            ("Volume mais", 0x00e9),
            ("Volume menos", 0x00ea),
            ("Mudo", 0x00e2),
            ("Tocar e pausar", 0x00cd),
            ("Próxima faixa", 0x00b5),
            ("Faixa anterior", 0x00b6),
        ];
        for (i, (rotulo, usage)) in midia.iter().enumerate() {
            let acao = k86::action_consumer(*usage);
            funcoes = funcoes.child(
                chip(t(rotulo), self.kb_pending_action == Some(acao))
                    .id(("kb-funcao-midia", i))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_pending_action = Some(acao);
                        cx.notify();
                    })),
            );
        }
        let acao_macro = k86::action_macro(self.kb_macro_index, 0);
        funcoes = funcoes
            .child(
                chip(
                    tf("Macro {}", &[&(self.kb_macro_index + 1).to_string()]),
                    self.kb_pending_action == Some(acao_macro),
                )
                .id("kb-funcao-macro")
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.kb_pending_action = Some(acao_macro);
                    cx.notify();
                })),
            )
            .child(
                chip(
                    t("Desligar tecla"),
                    self.kb_pending_action == Some(k86::action_disabled()),
                )
                .id("kb-funcao-desligar")
                .on_click(cx.listener(|app, _, _, cx| {
                    app.kb_pending_action = Some(k86::action_disabled());
                    cx.notify();
                })),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(perfis)
            .child(self.desenho_teclado(cx, KbDesenho::Mapear))
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .child(titulo_cartao(t("Teclas alteradas")))
                    .child(lista_alteradas),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .child(titulo_cartao(t("Trocar uma tecla")))
                    .child(texto(selecionada_texto, 12.5, SUAVE))
                    .child(texto(pendente_texto, 12.5, SUAVE))
                    .child(funcoes)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                botao(t("Aplicar no teclado"), true)
                                    .id("kb-aplicar-mapa")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        match (app.kb_selected_slot, app.kb_pending_action) {
                                            (Some(slot), Some(acao)) => {
                                                let perfil = app.kb.profile.unwrap_or(0);
                                                let fn_layer = app.kb_fn_layer;
                                                app.kb_pending_action = None;
                                                app.kb_send(
                                                    k86::Command::SetKey {
                                                        profile: perfil,
                                                        fn_layer,
                                                        slot,
                                                        action: acao,
                                                    },
                                                    "Gravando a tecla no teclado…",
                                                );
                                            }
                                            _ => {
                                                app.notice = Some((Some(Device::Keyboard), false,
                                                    t("Escolha a tecla e a função nova antes de aplicar.")
                                                        .into(),
                                                ));
                                            }
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Exportar perfil"), false)
                                    .id("kb-exportar-perfil")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_export_profile();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Importar"), false)
                                    .id("kb-importar-perfil")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_import_profile();
                                        cx.notify();
                                    })),
                            ),
                    ),
            ))
            .child(nota(t(
                "Três perfis salvos no teclado, com camada Fn própria. Trocar o perfil aqui muda o perfil ativo do aparelho e a leitura mostra a matriz dele.",
            )))
    }

    fn kb_export_profile(&mut self) {
        #[cfg(windows)]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t("Perfil Perin"), &["json"])
                .set_file_name("perfil-k86-perin.json")
                .save_file()
            {
                let file = KbProfileFile {
                    profile: self.kb.profile.unwrap_or(0),
                    keys: self.kb.keys.iter().map(|b| (b.slot, b.action)).collect(),
                    fn_keys: self.kb.fn_keys.iter().map(|b| (b.slot, b.action)).collect(),
                    per_key_colors: self.kb.per_key_colors.clone(),
                };
                match serde_json::to_string_pretty(&file)
                    .map_err(|e| e.to_string())
                    .and_then(|texto| std::fs::write(&path, texto).map_err(|e| e.to_string()))
                {
                    Ok(()) => {
                        self.notice = Some((
                            Some(Device::Keyboard),
                            true,
                            tf("Perfil exportado para {}.", &[&path.display().to_string()]),
                        ))
                    }
                    Err(_) => {
                        self.notice = Some((
                            Some(Device::Keyboard),
                            false,
                            t("Não consegui gravar o arquivo do perfil.").into(),
                        ))
                    }
                }
            }
        }
    }

    fn kb_import_profile(&mut self) {
        #[cfg(windows)]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t("Perfil Perin"), &["json"])
                .pick_file()
            {
                let parsed = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|texto| serde_json::from_str::<KbProfileFile>(&texto).ok());
                match parsed {
                    Some(file) => {
                        let perfil = self.kb.profile.unwrap_or(file.profile);
                        // Só as diferenças: cada gravação é
                        // conferida com leitura de volta, enviar a
                        // matriz inteira demoraria sem necessidade.
                        let atuais: std::collections::HashMap<u8, [u8; 4]> =
                            self.kb.keys.iter().map(|b| (b.slot, b.action)).collect();
                        let atuais_fn: std::collections::HashMap<u8, [u8; 4]> =
                            self.kb.fn_keys.iter().map(|b| (b.slot, b.action)).collect();
                        for (slot, action) in file
                            .keys
                            .into_iter()
                            .filter(|(slot, action)| atuais.get(slot) != Some(action))
                        {
                            let _ = self.kb_cmd_tx.send(k86::Command::SetKey {
                                profile: perfil,
                                fn_layer: false,
                                slot,
                                action,
                            });
                        }
                        for (slot, action) in file
                            .fn_keys
                            .into_iter()
                            .filter(|(slot, action)| atuais_fn.get(slot) != Some(action))
                        {
                            let _ = self.kb_cmd_tx.send(k86::Command::SetKey {
                                profile: perfil,
                                fn_layer: true,
                                slot,
                                action,
                            });
                        }
                        if !file.per_key_colors.is_empty() {
                            let _ = self
                                .kb_cmd_tx
                                .send(k86::Command::SetPerKeyColors(file.per_key_colors));
                        }
                        self.notice = Some((Some(Device::Keyboard), true,
                            t("Perfil importado e enviado tecla por tecla, com conferência em cada gravação.")
                                .into(),
                        ));
                    }
                    None => {
                        self.notice = Some((
                            Some(Device::Keyboard),
                            false,
                            t("Esse arquivo não é um perfil do Perin.").into(),
                        ))
                    }
                }
            }
        }
    }

    fn tela_kb_macros(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut espacos = linha_chips();
        for indice in 0..k86::MACRO_SLOTS {
            espacos = espacos.child(
                chip(format!("{}", indice + 1), self.kb_macro_index == indice)
                    .id(("kb-macro-espaco", indice as usize))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_macro_index = indice;
                        app.kb_macro_dirty = false;
                        app.kb_macro_recording = false;
                        let _ = app
                            .kb_cmd_tx
                            .send(k86::Command::ReadMacro { index: indice });
                        app.notice = Some((
                            Some(Device::Keyboard),
                            true,
                            t("Lendo a macro do teclado…").into(),
                        ));
                        cx.notify();
                    })),
            );
        }
        let mut eventos = div().flex().flex_col().gap(px(9.0)).w_full();
        if self.kb_macro_events.is_empty() {
            eventos = eventos.child(texto(
                t("Nenhum evento nesta macro ainda. Grave pelo teclado do PC ou monte pelos botões."),
                12.0,
                SUAVE,
            ));
        }
        for (i, evento) in self.kb_macro_events.iter().enumerate() {
            eventos = eventos.child(item_linha(
                format!(
                    "{} {}",
                    usage_label(evento.code),
                    if evento.pressed {
                        t("pressiona")
                    } else {
                        t("solta")
                    }
                ),
                tf("pausa de {} ms", &[&evento.delay_ms.to_string()]),
            ));
            let _ = i;
        }
        let mut teclas_macro = linha_chips();
        for letra in 0..26u8 {
            let usage = 0x04 + letra;
            teclas_macro = teclas_macro.child(
                chip(usage_label(usage), false)
                    .id(("kb-macro-tecla", letra as usize))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.kb_macro_events.push(MacroEvent {
                            code: usage,
                            pressed: true,
                            delay_ms: 50,
                        });
                        app.kb_macro_events.push(MacroEvent {
                            code: usage,
                            pressed: false,
                            delay_ms: 50,
                        });
                        app.kb_macro_dirty = true;
                        cx.notify();
                    })),
            );
        }
        for (i, (rotulo, usage)) in [
            ("Enter", 0x28u8),
            ("Space", 0x2c),
            ("Tab", 0x2b),
            ("Esc", 0x29),
            ("LCtrl", 0xe0),
            ("LShift", 0xe1),
            ("LAlt", 0xe2),
        ]
        .iter()
        .enumerate()
        {
            let usage = *usage;
            teclas_macro =
                teclas_macro.child(chip(*rotulo, false).id(("kb-macro-especial", i)).on_click(
                    cx.listener(move |app, _, _, cx| {
                        app.kb_macro_events.push(MacroEvent {
                            code: usage,
                            pressed: true,
                            delay_ms: 50,
                        });
                        app.kb_macro_events.push(MacroEvent {
                            code: usage,
                            pressed: false,
                            delay_ms: 50,
                        });
                        app.kb_macro_dirty = true;
                        cx.notify();
                    }),
                ));
        }

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .child(titulo_cartao(t("Macros salvas")))
                    .child(texto(
                        tf(
                            "50 espaços no teclado. Editando a macro {}. Toque num espaço para ler o que está gravado nele.",
                            &[&(self.kb_macro_index + 1).to_string()],
                        ),
                        12.0,
                        SUAVE,
                    ))
                    .child(espacos),
            )
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .child(titulo_cartao(tf(
                        "Macro {}",
                        &[&(self.kb_macro_index + 1).to_string()],
                    )))
                    .child(eventos)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(texto(t("Repetições"), 12.5, SUAVE).w(px(110.0)).flex_shrink_0())
                            .child(
                                botao("-", false)
                                    .id("kb-macro-repetir-menos")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_macro_repeat =
                                            app.kb_macro_repeat.saturating_sub(1).max(1);
                                        app.kb_macro_dirty = true;
                                        cx.notify();
                                    })),
                            )
                            .child(texto_forte(
                                format!("{}", self.kb_macro_repeat),
                                13.0,
                                ACENTO_CLARO,
                            ))
                            .child(
                                botao("+", false)
                                    .id("kb-macro-repetir-mais")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_macro_repeat =
                                            (app.kb_macro_repeat + 1).min(999);
                                        app.kb_macro_dirty = true;
                                        cx.notify();
                                    })),
                            ),
                    ),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .child(titulo_cartao(t("Nova macro")))
                    .child(texto(
                        t("Gravar do teclado, editar eventos e ajustar as pausas entre eles."),
                        12.0,
                        SUAVE,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                botao(
                                    if self.kb_macro_recording {
                                        t("Parar gravação")
                                    } else {
                                        t("Gravar macro")
                                    },
                                    self.kb_macro_recording,
                                )
                                .id("kb-macro-gravar")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.kb_macro_recording = !app.kb_macro_recording;
                                    app.kb_macro_last = None;
                                    app.notice = Some((Some(Device::Keyboard), true,
                                        if app.kb_macro_recording {
                                            t("Gravando: digite no teclado do PC e toque em Parar gravação.")
                                                .into()
                                        } else {
                                            t("Gravação parada. Salve a macro no teclado.")
                                                .into()
                                        },
                                    ));
                                    cx.notify();
                                })),
                            )
                            .child(
                                botao(t("Apagar último evento"), false)
                                    .id("kb-macro-apagar-ultimo")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_macro_events.pop();
                                        app.kb_macro_dirty = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Limpar eventos"), false)
                                    .id("kb-macro-limpar")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_macro_events.clear();
                                        app.kb_macro_dirty = true;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(texto(t("Montar pelos botões"), 12.5, SUAVE))
                    .child(teclas_macro)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                botao(t("Salvar macro no teclado"), true)
                                    .id("kb-macro-salvar")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        let index = app.kb_macro_index;
                                        let repeat = app.kb_macro_repeat;
                                        let events = app.kb_macro_events.clone();
                                        app.kb_macro_dirty = false;
                                        app.kb_macro_recording = false;
                                        app.kb_send(
                                            k86::Command::SetMacro {
                                                index,
                                                repeat,
                                                events,
                                            },
                                            "Salvando a macro no teclado…",
                                        );
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Ligar a uma tecla"), false)
                                    .id("kb-macro-ligar")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_pending_action =
                                            Some(k86::action_macro(app.kb_macro_index, 0));
                                        app.go(Page::KbMapa);
                                        app.notice = Some((Some(Device::Keyboard), true,
                                            t("Escolha a tecla no desenho e aplique para ligar a macro.")
                                                .into(),
                                        ));
                                        cx.notify();
                                    })),
                            ),
                    ),
            ))
    }

    fn tela_kb_tela(&self, cx: &mut Context<Self>) -> gpui::Div {
        let agora = hora_local(now_secs());
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .children(self.kb_sem_ligacao(cx))
            .child(grade2(
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w(px(190.0))
                            .h(px(190.0))
                            .rounded(px(20.0))
                            .bg(degrade(145.0, ACENTO_CLARO, 0x071018))
                            .border_1()
                            .border_color(rgb(0x02060b))
                            .shadow_xl()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(5.0))
                            .child(texto_forte(agora, 27.0, 0xffffff))
                            .child(texto(
                                tf(
                                    "K86 · {} · USB",
                                    &[t(self.kb_screen_label)],
                                ),
                                12.0,
                                0xd7fff4,
                            )),
                    )
                    .child(texto(
                        t("Prévia da telinha com o relógio do PC."),
                        12.0,
                        SUAVE,
                    )),
                cartao()
                    .p(px(17.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(titulo_cartao(t("Imagem e GIF")))
                    .child(texto(
                        t("Enviar PNG, GIF animado ou BMP para a telinha, sincronizar o relógio ou mostrar uso e temperatura da CPU, memória, disco e rede, atualizando a cada 1 segundo."),
                        12.0,
                        SUAVE,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                botao(t("Enviar imagem"), true)
                                    .id("kb-tela-imagem")
                                    .on_click(cx.listener(|app, _, window, cx| {
                                        app.kb_enviar_imagem(false, window, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Enviar GIF"), false)
                                    .id("kb-tela-gif")
                                    .on_click(cx.listener(|app, _, window, cx| {
                                        app.kb_enviar_imagem(true, window, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                botao(t("Sincronizar relógio"), false)
                                    .id("kb-tela-relogio")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_screen_label = "relógio e bateria";
                                        app.kb_send(
                                            k86::Command::ScreenClock(relogio_local()),
                                            "Sincronizando o relógio da tela…",
                                        );
                                        cx.notify();
                                    })),
                            )
                            .child(
                                if matches!(self.kb.family, Some(familia) if !familia.can_sync_system_info()) {
                                    // Neste modelo não há leitura de
                                    // estatísticas: opção desativada,
                                    // aviso só ao passar o mouse.
                                    botao_desativado(
                                        t("Estatísticas do PC"),
                                        t("Neste modelo YC3121 não há como fazer a leitura de estatísticas do PC na tela do teclado, então esta opção fica desativada.").into(),
                                    )
                                    .id("kb-tela-stats-desativado")
                                    .into_any_element()
                                } else {
                            botao(
                                if self.kb_stats_stream {
                                    t("Parar estatísticas")
                                } else {
                                    t("Estatísticas do PC")
                                },
                                self.kb_stats_stream,
                            )
                            .id("kb-tela-stats")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.kb_stats_stream = !app.kb_stats_stream;
                                if app.kb_stats_stream {
                                    app.kb_screen_label = "estatísticas do PC";
                                    app.kb_stats_next = Instant::now();
                                    // Aviso honesto ao ligar: na
                                    // YC3121 o programa original
                                    // não oferece estatísticas e
                                    // pode não aparecer. Só o
                                    // envio é confirmado.
                                    let aviso = match app.kb.family {
                                        Some(familia)
                                            if !familia.can_sync_system_info() =>
                                        {
                                            t("Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Neste modelo YC3121 o programa original não oferece estatísticas, então pode não aparecer na tela. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório.")
                                        }
                                        _ => t("Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório."),
                                    };
                                    app.notice =
                                        Some((Some(Device::Keyboard), true, aviso.into()));
                                } else {
                                    app.notice = Some((Some(Device::Keyboard), true,
                                        t("Estatísticas paradas.").into(),
                                    ));
                                }
                                cx.notify();
                            }))
                                    .into_any_element()
                                },
                            )
                            .child(
                                botao(t("Apagar imagem"), false)
                                    .id("kb-tela-apagar")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.kb_screen_label = "imagem apagada";
                                        app.kb_send(
                                            k86::Command::ScreenErase,
                                            "Apagando a imagem da tela…",
                                        );
                                        cx.notify();
                                    })),
                            ),
                    )
                    .children(self.kb_imagem.as_ref().map(|envio| {
                        let percentual = envio.percentual;
                        let preparando = envio.preparando;
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(texto_forte(
                                if preparando {
                                    t("Preparando a imagem…").into()
                                } else {
                                    tf(
                                        "Enviando para a tela do teclado: {}%",
                                        &[&percentual.to_string()],
                                    )
                                },
                                13.0,
                                ACENTO_CLARO,
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(8.0))
                                    .rounded_full()
                                    .bg(rgb(0x1b2740))
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(ACENTO))
                                            .w(gpui::relative(
                                                percentual as f32 / 100.0,
                                            )),
                                    ),
                            )
                            .child(
                                botao(t("Cancelar envio"), false)
                                    .id("kb-tela-cancelar")
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        if let Some(envio) = &app.kb_imagem {
                                            envio.cancelado.store(
                                                true,
                                                std::sync::atomic::Ordering::SeqCst,
                                            );
                                        }
                                        app.notice = Some((
                                            Some(Device::Keyboard),
                                            true,
                                            t("Cancelando o envio…").into(),
                                        ));
                                        cx.notify();
                                    })),
                            )
                    }))
                    .child(item_linha(
                        t("Mostrar na tela"),
                        t(self.kb_screen_label),
                    ))
                    .child(item_linha(
                        t("Estatísticas do PC"),
                        match self.kb.family {
                            Some(familia) if !familia.can_sync_system_info() => {
                                t("Indisponível neste modelo")
                            }
                            _ if self.kb_stats_stream => t("Ligadas"),
                            _ => t("Desligadas"),
                        },
                    )),
            ))
            .children(
                match self.kb.family {
                    Some(familia) if !familia.can_sync_system_info() => None,
                    _ if self.kb_stats_stream => Some(nota(t(
                        "Estatísticas ligadas, enviando a cada 1 segundo pelo cabo USB. Só o envio é confirmado, sem leitura de volta. Deixe a tela do teclado na página de informações pelo botão giratório.",
                    ))),
                    _ => None,
                },
            )
            .child(nota(t(
                "A imagem é cortada no centro e reduzida para 240 por 135, o tamanho da tela. JPG ainda não entra: converta para PNG ou GIF antes de enviar.",
            )))
            .child(nota(t(
                "Temperatura da CPU entra no painel nativo de estatísticas. Temperatura da GPU não tem campo nesse painel, e desenhar painel próprio a cada poucos segundos regravaria a memória da tela, então ela fica fora para não desgastar o teclado.",
            )))
    }

    /// Enviar imagem sem travar a interface: seletor de arquivos
    /// assíncrono com a janela do Perin como pai, para o diálogo
    /// nunca abrir escondido atrás dela com o programa parecendo
    /// travado; leitura e decodificação fora da thread da
    /// interface, com tamanho conferido e erro com motivo; envio
    /// na thread do teclado com progresso e cancelamento. Antes
    /// tudo isso rodava aqui dentro, no clique, e imagem grande
    /// ou GIF com muitos quadros congelava a janela.
    fn kb_enviar_imagem(&mut self, gif: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.kb_imagem.is_some() {
            self.notice = Some((
                Some(Device::Keyboard),
                false,
                t("Já há um envio de imagem em andamento. Cancele ou espere terminar.").into(),
            ));
            return;
        }
        #[cfg(windows)]
        {
            let (progresso_tx, progresso_rx) = std::sync::mpsc::channel::<k86::ProgressoImagem>();
            let cancelado = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            self.kb_imagem = Some(EnvioImagem {
                percentual: 0,
                preparando: true,
                progresso_rx,
                cancelado: cancelado.clone(),
            });
            self.kb_screen_label = if gif { "GIF" } else { "imagem" };
            self.notice = Some((
                Some(Device::Keyboard),
                true,
                t("Preparando a imagem…").into(),
            ));
            // Pai do seletor pelo HWND guardado, nunca pela
            // janela do GPUI: o display_handle dela no Windows é
            // unimplemented!() no vendorizado, o set_parent do
            // rfd chama isso e, com panic abort, o clique em
            // enviar imagem matava o programa na hora. Era o
            // crash da 2.0.4, provado na fonte dos dois lados.
            let hwnd = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
            let dialogo = rfd::AsyncFileDialog::new();
            let dialogo = if hwnd != 0 && unsafe { win::IsWindow(hwnd) } != 0 {
                dialogo.set_parent(&PaiSeletor(hwnd))
            } else {
                registrar_abertura("seletor de imagem sem janela pai válida, abrindo solto");
                dialogo
            };
            let _ = window;
            registrar_abertura("abrindo seletor de imagem da tela TFT");
            let abertura = Instant::now();
            let dialogo = if gif {
                dialogo.add_filter("GIF", &["gif"])
            } else {
                dialogo.add_filter(t("Imagem"), &["png", "gif", "bmp"])
            };
            cx.spawn(async move |this, cx| {
                let escolhido = dialogo.pick_file().await;
                let Some(arquivo) = escolhido else {
                    // O rfd devolve o mesmo nada para cancelar e
                    // para o seletor falhar. Fechar em menos de
                    // meio segundo não é cancelamento humano:
                    // avisa os dois casos e deixa rastro no log.
                    let rapido = abertura.elapsed() < Duration::from_millis(500);
                    if rapido {
                        registrar_abertura(
                            "seletor de imagem fechou sem arquivo em menos de meio segundo",
                        );
                    }
                    let _ = this.update(cx, |app, cx| {
                        app.kb_imagem = None;
                        app.notice = Some((
                            Some(Device::Keyboard),
                            !rapido,
                            if rapido {
                                t("O seletor de arquivos não abriu ou foi cancelado. Nenhuma imagem foi enviada.")
                                    .into()
                            } else {
                                t("Envio cancelado. Nenhuma imagem foi enviada.").into()
                            },
                        ));
                        cx.notify();
                    });
                    return;
                };
                let caminho = arquivo.path().to_path_buf();
                // Ler e decodificar fora da interface: PNG grande
                // e GIF com muitos quadros levam tempo de verdade.
                let convertido = cx
                    .background_executor()
                    .spawn(async move {
                        let bytes = std::fs::read(&caminho)
                            .map_err(|e| format!("não consegui ler o arquivo: {e}"))?;
                        if bytes.len() > 32 * 1024 * 1024 {
                            return Err(
                                "arquivo acima de 32 MiB, grande demais para a telinha"
                                    .to_string(),
                            );
                        }
                        quadros_para_tela(&bytes)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if cancelado.load(std::sync::atomic::Ordering::SeqCst) {
                        app.kb_imagem = None;
                        app.notice = Some((
                            Some(Device::Keyboard),
                            true,
                            t("Envio cancelado. Nenhuma imagem foi enviada.").into(),
                        ));
                        cx.notify();
                        return;
                    }
                    match convertido {
                        Ok((frames, atraso)) => {
                            if let Some(envio) = &mut app.kb_imagem {
                                envio.preparando = false;
                            }
                            app.kb_send(
                                k86::Command::ScreenImage {
                                    frames,
                                    frame_delay: atraso,
                                    progresso: Some(progresso_tx),
                                    cancelado: cancelado.clone(),
                                },
                                "Enviando para a tela do teclado…",
                            );
                        }
                        Err(motivo) => {
                            app.kb_imagem = None;
                            app.notice = Some((
                                Some(Device::Keyboard),
                                false,
                                tf(
                                    "Não consegui converter essa imagem: {}. Envie PNG, GIF ou BMP; JPG ainda não entra.",
                                    &[&motivo],
                                ),
                            ));
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(not(windows))]
        {
            let _ = (gif, window, cx);
            self.notice = Some((
                Some(Device::Keyboard),
                false,
                t("Enviar imagem é pelo seletor de arquivos do Windows.").into(),
            ));
        }
    }
}

impl Perin {
    fn linha_opcao(
        &self,
        cx: &mut Context<Self>,
        titulo: &'static str,
        sub: &'static str,
        ligado: bool,
        id: &'static str,
        acao: fn(&mut Perin, bool),
    ) -> gpui::Div {
        div()
            .w_full()
            .flex()
            .justify_between()
            .items_center()
            .gap(px(14.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(texto_forte(titulo, 15.0, TEXTO))
                    .child(texto(sub, 12.5, SUAVE)),
            )
            .child(
                interruptor(ligado)
                    .id(id)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        acao(app, !ligado);
                        cx.notify();
                    })),
            )
    }

    fn tela_ajustes(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut tela = div().flex().flex_col().gap(px(12.0)).w_full();

        // Cartão do aparelho escolhido, igual à prévia do K86.
        match self.device {
            Device::Mouse => {
                let mut levantamento = div().flex().flex_wrap().gap(px(8.0));
                for (i, rotulo) in [t("Baixa"), t("Alta")].iter().enumerate() {
                    let selecionado = self.lift_off_high == (i == 1);
                    let item = div()
                        .id(("levantamento", i))
                        .w(px(76.0))
                        .rounded(px(11.0))
                        .py(px(9.0))
                        .cursor_pointer()
                        .border_1()
                        .shadow_md()
                        .flex()
                        .justify_center()
                        .hover(|s| s.shadow_lg())
                        .child(texto_forte(
                            *rotulo,
                            13.5,
                            if selecionado { 0xffffff } else { 0xaab2d5 },
                        ))
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.lift_off_high = i == 1;
                            app.save_settings_device();
                            cx.notify();
                        }));
                    levantamento = levantamento.child(if selecionado {
                        item.bg(degrade(90.0, ACENTO, 0x009e8c))
                            .border_color(rgb(ACENTO))
                    } else {
                        item.bg(rgb(CARTAO)).border_color(rgb(BORDA))
                    });
                }
                tela = tela
                    .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex_1().min_w(px(0.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(texto_forte(
                                                t("Distância de levantamento"),
                                                15.0,
                                                TEXTO,
                                            ))
                                            .child(texto(
                                                t("altura em que o sensor para de rastrear"),
                                                12.5,
                                                SUAVE,
                                            )),
                                    )
                                    .child(levantamento),
                            ),
                    )
                    .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex_1().min_w(px(0.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(texto_forte(t("Tempo de debounce"), 15.0, TEXTO))
                                            .child(texto(
                                                t("filtro contra clique duplo acidental, de 0 a 20 ms, padrão 8"),
                                                12.5,
                                                SUAVE,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                botao("-", false).id("debounce-menos").on_click(
                                                    cx.listener(|app, _, _, cx| {
                                                        app.debounce_ms =
                                                            app.debounce_ms.saturating_sub(1);
                                                        app.save_settings_device();
                                                        cx.notify();
                                                    }),
                                                ),
                                            )
                                            .child(texto_forte(
                                                format!("{} ms", self.debounce_ms),
                                                15.0,
                                                ACENTO_CLARO,
                                            ))
                                            .child(
                                                botao("+", false).id("debounce-mais").on_click(
                                                    cx.listener(|app, _, _, cx| {
                                                        app.debounce_ms =
                                                            (app.debounce_ms + 1).min(20);
                                                        app.save_settings_device();
                                                        cx.notify();
                                                    }),
                                                ),
                                            ),
                                    ),
                            )
                            .child(barra_rel(self.debounce_ms as f32 / 20.0, 7.0)),
                    )
                    .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(titulo_cartao(t("Firmware do M3")))
                            .child(texto(
                                t("Sem firmware oficial do M3 original para baixar nem protocolo de gravação conhecido. Nada de atualizar firmware com chute: a página oficial da Darmoshark fica aqui."),
                                12.5,
                                SUAVE,
                            ))
                            .child(
                                div().flex().flex_wrap().gap(px(8.0)).child(
                                    botao(t("Página oficial da Darmoshark"), false)
                                        .id("darmoshark-oficial")
                                        .on_click(|_, _, _| open_url(DARMOSHARK_DOWNLOADS)),
                                ),
                            ),
                    );
            }
            Device::Keyboard => {
                let familia = self
                    .kb
                    .family
                    .map(|f| f.label().to_string())
                    .unwrap_or_else(|| t("identificada na leitura").into());
                let firmware = match (self.kb.firmware_id, self.kb.firmware_version) {
                    (Some(id), Some(versao)) => format!("id {id} · v{versao}"),
                    (Some(id), None) => format!("id {id}"),
                    _ => t("só pelo oficial").into(),
                };
                let sono = self.kb.sleep;
                let sono_texto = match sono {
                    Some(sono) => tf(
                        "Bluetooth {} min · 2,4 GHz {} min",
                        &[
                            &(sono.bluetooth_secs / 60).to_string(),
                            &(sono.radio24_secs / 60).to_string(),
                        ],
                    ),
                    None => t("sem leitura").into(),
                };
                let mut opcoes_linhas = div().flex().flex_col().gap(px(9.0)).w_full();
                if let Some(opcoes) = self.kb.options {
                    if let Some(valor) = opcoes.anti_ghosting {
                        opcoes_linhas =
                            opcoes_linhas.child(item_linha(t("Anti-ghosting"), format!("{valor}")));
                    }
                    if let Some(valor) = opcoes.wasd_swap {
                        opcoes_linhas =
                            opcoes_linhas.child(item_linha(t("Troca WASD"), format!("{valor}")));
                    }
                    if let Some(valor) = opcoes.rapid_trigger {
                        opcoes_linhas =
                            opcoes_linhas.child(item_linha(t("Rapid trigger"), format!("{valor}")));
                    }
                    if let Some(valor) = opcoes.low_power {
                        opcoes_linhas = opcoes_linhas.child(item_linha(
                            t("Baixo consumo"),
                            if valor { t("ligado") } else { t("desligado") },
                        ));
                    }
                }
                tela = tela
                    .children(self.kb_sem_ligacao(cx))
                    .child(grade2(
                        cartao()
                            .p(px(17.0))
                            .flex()
                            .flex_col()
                            .gap(px(11.0))
                            .child(titulo_cartao(t("Teclado")))
                            .child(item_linha(t("Família do aparelho"), familia))
                            .child(item_linha("Firmware", firmware))
                            .child(item_linha(t("Sono automático"), sono_texto))
                            .child(opcoes_linhas),
                        cartao()
                            .p(px(17.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(titulo_cartao(t("Bateria")))
                            .child(texto(
                                t("Previsão aprendida do seu uso, igual ao mouse. Aparelho com dock, como o controle, tem escolha própria de usar com dock ou não."),
                                12.0,
                                SUAVE,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(8.0))
                                    .child(chip(
                                        t("Previsão ligada"),
                                        self.settings.battery_forecast_enabled,
                                    ))
                                    .child(chip(
                                        tf(
                                            "Aviso em {}%",
                                            &[&self
                                                .settings
                                                .low_battery_threshold
                                                .to_string()],
                                        ),
                                        self.settings.low_battery_alert,
                                    )),
                            ),
                    ))
                    .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex_1().min_w(px(0.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(texto_forte(
                                                t("Debounce do teclado"),
                                                15.0,
                                                TEXTO,
                                            ))
                                            .child(texto(
                                                t("tempo de debounce lido do K86, em milissegundos"),
                                                12.5,
                                                SUAVE,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                botao("-", false)
                                                    .id("kb-debounce-menos")
                                                    .on_click(cx.listener(|app, _, _, cx| {
                                                        app.kb_debounce_ms =
                                                            app.kb_debounce_ms.saturating_sub(1);
                                                        app.kb_debounce_dirty = true;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(texto_forte(
                                                format!("{} ms", self.kb_debounce_ms),
                                                15.0,
                                                ACENTO_CLARO,
                                            ))
                                            .child(
                                                botao("+", false)
                                                    .id("kb-debounce-mais")
                                                    .on_click(cx.listener(|app, _, _, cx| {
                                                        app.kb_debounce_ms =
                                                            (app.kb_debounce_ms + 1).min(50);
                                                        app.kb_debounce_dirty = true;
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                botao(t("Salvar"), true)
                                                    .id("kb-debounce-salvar")
                                                    .on_click(cx.listener(|app, _, _, cx| {
                                                        let ms = app.kb_debounce_ms;
                                                        app.kb_debounce_dirty = false;
                                                        app.kb_send(
                                                            k86::Command::SetDebounce(ms),
                                                            "Salvando o debounce do teclado…",
                                                        );
                                                        cx.notify();
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        texto(t("Sono automático"), 13.0, SUAVE)
                                            .w(px(140.0))
                                            .flex_shrink_0(),
                                    )
                                    .child(
                                        botao(t("5 min"), false)
                                            .id("kb-sono-5")
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.kb_salvar_sono(5);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        botao(t("10 min"), false)
                                            .id("kb-sono-10")
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.kb_salvar_sono(10);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        botao(t("30 min"), false)
                                            .id("kb-sono-30")
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.kb_salvar_sono(30);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    );
            }
            Device::Controller => {
                tela = tela.child(self.cartao_dock(cx));
            }
            Device::Logitech => {
                tela = tela.child(
                    cartao()
                        .p(px(18.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(titulo_cartao("Logitech"))
                        .child(texto(
                            t("Suporte catalogado por descoberta HID++, não testado em aparelho real. Bateria, DPI, taxa, botões e iluminação vêm das capacidades que o aparelho declarar; escrita só experimental e reversível em DPI e taxa clássicos, com leitura de volta."),
                            12.5,
                            SUAVE,
                        ))
                        .child(item_linha(
                            t("Aparelho"),
                            self.logi.display_name().to_string(),
                        ))
                        .child(item_linha(t("Conexão"), self.logi_transport_label()))
                        .child(item_linha(t("Bateria"), self.logi_battery_text())),
                );
            }
            Device::Sony => {
                let nome = self
                    .sony
                    .modelo
                    .map(|m| m.nome().to_string())
                    .unwrap_or_else(|| t("Controle Sony").into());
                tela = tela.child(
                    cartao()
                        .p(px(18.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(titulo_cartao(nome))
                        .child(texto(
                            t("Suporte catalogado, não testado em aparelho real. Leitura, teste ao vivo, lightbar e gatilho adaptativo sem leitura de volta, ditos na tela do aparelho. Firmware só pelo programa oficial PlayStation Accessories."),
                            12.5,
                            SUAVE,
                        ))
                        .child(item_linha(
                            t("Bateria"),
                            match self.sony.bateria {
                                Some(b) => format!("{b}%"),
                                None => t("sem leitura").into(),
                            },
                        )),
                );
            }
            Device::Headset | Device::Webcam | Device::Microfone | Device::Powerplay => {
                let familia = match self.device {
                    Device::Headset => Familia::Headset,
                    Device::Webcam => Familia::Webcam,
                    Device::Microfone => Familia::Microfone,
                    _ => Familia::Powerplay,
                };
                let encontrado = self.s1.da_familia(familia);
                let mut cartao_familia = cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(titulo_cartao(
                        encontrado
                            .map(|a| a.nome.clone())
                            .unwrap_or_else(|| t("Aparelho catalogado").into()),
                    ))
                    .child(texto(
                        t("Suporte catalogado, não testado em aparelho real. Reconhecimento e leitura primeiro; controle só onde houver prova com leitura de volta, e firmware sempre pelo programa oficial da marca."),
                        12.5,
                        SUAVE,
                    ));
                if let Some(a) = encontrado {
                    cartao_familia = cartao_familia
                        .child(item_linha(
                            t("Aparelho"),
                            if a.generico {
                                t("genérico, fora do catálogo por modelo").into()
                            } else {
                                a.nome.clone()
                            },
                        ))
                        .child(item_linha("USB", format!("{:04X}:{:04X}", a.vid, a.pid)));
                    if familia == Familia::Headset {
                        cartao_familia = cartao_familia
                            .child(item_linha(t("Bateria"), self.headset_battery_text()));
                    }
                }
                tela = tela.child(cartao_familia);
            }
        }

        // Bandeja: um interruptor por aparelho conectado de
        // verdade, com nome real, nunca marca nem genérico.
        // Pedido dele em 2026-12-29 com captura dos Ajustes
        // mostrando Controle, Logitech e Headset sem ligação.
        // Catalogado ausente some, igual ao menu lateral.
        let escolhidos = self.settings.tray_devices();
        let mut bandeja_linhas = div().flex().flex_col().gap(px(2.0)).w_full();
        let mut bandeja_aparelhos: Vec<(&str, String, String)> = Vec::new();
        if self.device_connected(Device::Mouse) {
            bandeja_aparelhos.push(("mouse", t("Mouse").into(), "Darmoshark M3".into()));
        }
        if self.device_connected(Device::Keyboard) {
            bandeja_aparelhos.push(("keyboard", t("Teclado").into(), "Attack Shark K86".into()));
        }
        if self.device_connected(Device::Controller) {
            bandeja_aparelhos.push(("controller", t("Controle").into(), "8BitDo Pro 3".into()));
        }
        if self.device_connected(Device::Logitech) {
            bandeja_aparelhos.push((
                "logitech",
                self.logi.display_name().to_string(),
                t("HID++ catalogado").into(),
            ));
        }
        if self.device_connected(Device::Headset) {
            if let Some(a) = self.s1.da_familia(Familia::Headset) {
                bandeja_aparelhos.push((
                    "headset",
                    a.nome.clone(),
                    t("headset USB catalogado").into(),
                ));
            }
        }
        if self.device_connected(Device::Sony) {
            if let Some(modelo) = self.sony.modelo {
                bandeja_aparelhos.push((
                    "sony",
                    modelo.nome().to_string(),
                    t("controle Sony catalogado").into(),
                ));
            }
        }
        for (indice, (valor, rotulo, sub)) in bandeja_aparelhos.into_iter().enumerate() {
            let ligado = escolhidos.iter().any(|d| d == valor);
            bandeja_linhas = bandeja_linhas.child(
                div()
                    .w_full()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap(px(12.0))
                    .py(px(5.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(texto_forte(rotulo, 13.5, TEXTO))
                            .child(texto(sub, 11.5, SUAVE)),
                    )
                    .child(
                        interruptor(ligado)
                            .id(("bandeja-aparelho", indice))
                            .on_click(cx.listener(move |app, _, _, cx| {
                                let mut lista = app.settings.tray_devices();
                                if lista.iter().any(|d| d == valor) {
                                    lista.retain(|d| d != valor);
                                } else {
                                    lista.push(valor.to_string());
                                }
                                app.settings.tray_devices = Some(lista);
                                let mut notice = None;
                                app.settings.save_or_notice(&mut notice);
                                if notice.is_some() {
                                    app.notice = notice;
                                }
                                #[cfg(windows)]
                                atualizar_bandeja(app);
                                cx.notify();
                            })),
                    ),
            );
        }
        let bandeja_todos: Vec<String> = [
            (Device::Mouse, "mouse"),
            (Device::Keyboard, "keyboard"),
            (Device::Controller, "controller"),
            (Device::Logitech, "logitech"),
            (Device::Headset, "headset"),
            (Device::Sony, "sony"),
        ]
        .into_iter()
        .filter(|(d, _)| self.device_connected(*d))
        .map(|(_, v)| v.to_string())
        .collect();
        let mut bandeja_atalhos = linha_chips();
        for (indice, (rotulo, todos)) in [("Todas", true), ("Nenhuma", false)]
            .into_iter()
            .enumerate()
        {
            let bandeja_todos = bandeja_todos.clone();
            bandeja_atalhos = bandeja_atalhos.child(
                chip(t(rotulo), false)
                    .id(("bandeja-atalho", indice))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.settings.tray_devices = Some(if todos {
                            bandeja_todos.clone()
                        } else {
                            Vec::new()
                        });
                        let mut notice = None;
                        app.settings.save_or_notice(&mut notice);
                        if notice.is_some() {
                            app.notice = notice;
                        }
                        #[cfg(windows)]
                        atualizar_bandeja(app);
                        cx.notify();
                    })),
            );
        }

        let mut idiomas = div().flex().flex_wrap().gap(px(8.0));
        for (indice, (valor, rotulo)) in [
            ("system", t("Sistema")),
            ("pt", "Português"),
            ("en", "English"),
            ("es", "Español"),
        ]
        .into_iter()
        .enumerate()
        {
            let selecionado = self.settings.language == valor;
            let item = div()
                .id(("idioma", indice))
                .rounded(px(11.0))
                .px(px(14.0))
                .py(px(9.0))
                .cursor_pointer()
                .border_1()
                .shadow_md()
                .flex()
                .justify_center()
                .hover(|s| s.shadow_lg())
                .child(texto_forte(
                    rotulo,
                    13.5,
                    if selecionado { 0xffffff } else { 0xaab2d5 },
                ))
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.settings.language = valor.to_string();
                    let mut notice = None;
                    app.settings.save_or_notice(&mut notice);
                    if notice.is_some() {
                        app.notice = notice;
                    }
                    apply_preference(valor);
                    app.update_status = tf("versão {}", &[VERSION]);
                    app.page_seq += 1;
                    #[cfg(windows)]
                    {
                        for slot in app.tray_slots.iter_mut() {
                            slot.last_key.clear();
                            slot.last_tooltip.clear();
                        }
                        atualizar_bandeja(app);
                    }
                    cx.notify();
                }));
            idiomas = idiomas.child(if selecionado {
                item.bg(degrade(90.0, ACENTO, 0x009e8c))
                    .border_color(rgb(ACENTO))
            } else {
                item.bg(rgb(CARTAO)).border_color(rgb(BORDA))
            });
        }

        tela.child(
            cartao()
                .p(px(18.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(self.linha_opcao(
                    cx,
                    t("Aviso de bateria fraca"),
                    t("notificação do Windows abaixo do limite"),
                    self.settings.low_battery_alert,
                    "op-bateria",
                    |app, v| {
                        app.settings.low_battery_alert = v;
                        let mut notice = None;
                        app.settings.save_or_notice(&mut notice);
                        if notice.is_some() {
                            app.notice = notice;
                        }
                    },
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            texto(t("Limite do aviso"), 12.5, SUAVE)
                                .w(px(130.0))
                                .flex_shrink_0(),
                        )
                        .child(
                            botao("-", false)
                                .id("limite-menos")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.settings.low_battery_threshold = app
                                        .settings
                                        .low_battery_threshold
                                        .saturating_sub(5)
                                        .max(5);
                                    let mut notice = None;
                                    app.settings.save_or_notice(&mut notice);
                                    if notice.is_some() {
                                        app.notice = notice;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(texto_forte(
                            format!("{}%", self.settings.low_battery_threshold),
                            13.0,
                            ACENTO_CLARO,
                        ))
                        .child(
                            botao("+", false)
                                .id("limite-mais")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.settings.low_battery_threshold =
                                        (app.settings.low_battery_threshold + 5).min(50);
                                    let mut notice = None;
                                    app.settings.save_or_notice(&mut notice);
                                    if notice.is_some() {
                                        app.notice = notice;
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(self.linha_opcao(
                    cx,
                    t("Previsão de bateria aprendida"),
                    t("tempo até acabar e até 100% pelo seu uso real"),
                    self.settings.battery_forecast_enabled,
                    "op-previsao",
                    |app, v| {
                        app.settings.battery_forecast_enabled = v;
                        let mut notice = None;
                        app.settings.save_or_notice(&mut notice);
                        if notice.is_some() {
                            app.notice = notice;
                        }
                    },
                ))
                .child(self.linha_opcao(
                    cx,
                    t("Iniciar minimizado com o Windows"),
                    t("direto na bandeja, sem abrir janela"),
                    self.autostart_real
                        .unwrap_or(self.settings.start_with_windows),
                    "op-iniciar",
                    |app, v| {
                        if instalado_pela_loja() {
                            // Loja: a tarefa PerinStartup manda,
                            // lida e alterada fora da interface.
                            // O interruptor só muda quando o
                            // estado real voltar.
                            if app.autostart_rx.is_none() {
                                app.autostart_status =
                                    t("consultando a tarefa de inicialização da loja…").into();
                                let (tx, rx) = std::sync::mpsc::channel();
                                app.autostart_rx = Some(rx);
                                std::thread::spawn(move || {
                                    let _ = tx.send(definir_startup_task(v));
                                });
                            }
                            return;
                        }
                        // Registro primeiro, config depois: se o
                        // registro falhar, o interruptor não muda
                        // e config e Windows nunca divergem em
                        // silêncio. Se o config falhar, desfaz o
                        // registro e volta o interruptor.
                        match set_start_with_windows(v) {
                            Ok(status) => {
                                let anterior = app.settings.start_with_windows;
                                app.settings.start_with_windows = v;
                                let mut notice = None;
                                app.settings.save_or_notice(&mut notice);
                                if notice.is_some() {
                                    app.settings.start_with_windows = anterior;
                                    let _ = set_start_with_windows(anterior);
                                    app.notice = notice;
                                } else {
                                    app.autostart_real = Some(v);
                                    app.autostart_status = status;
                                    app.notice = Some((None, true,
                                        if v {
                                            t("Início com o Windows ligado e conferido.")
                                                .into()
                                        } else {
                                            t("Início com o Windows desligado e conferido.")
                                                .into()
                                        },
                                    ));
                                }
                            }
                            Err(erro) => {
                                app.autostart_status = erro.clone();
                                app.notice = Some((None, false, erro));
                            }
                        }
                    },
                ))
                .children((!self.autostart_status.is_empty()).then(|| {
                    texto(self.autostart_status.clone(), 12.0, 0x6b7288)
                }))
                .child(self.linha_opcao(
                    cx,
                    t("Fechar deixa na bandeja"),
                    t("desligado, fechar encerra o Perin"),
                    self.settings.close_to_tray,
                    "op-bandeja",
                    |app, v| {
                        app.settings.close_to_tray = v;
                        let mut notice = None;
                        app.settings.save_or_notice(&mut notice);
                        if notice.is_some() {
                            app.notice = notice;
                        }
                        CLOSE_TO_TRAY.store(v, std::sync::atomic::Ordering::SeqCst);
                    },
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .w_full()
                        .child(texto_forte(t("Bateria na bandeja"), 15.0, TEXTO))
                        .child(texto(
                            t("Ícone circular com o percentual, cor pelo nível e o aparelho no centro. Um interruptor por aparelho; o ícone do Perin fica sempre na bandeja para abrir e sair."),
                            12.5,
                            SUAVE,
                        ))
                        .child(bandeja_linhas)
                        .child(bandeja_atalhos),
                ),
        )
        .child(
            cartao()
                .p(px(18.0))
                .flex()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1().min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(texto_forte(t("Idioma"), 15.0, TEXTO))
                        .child(texto(
                            t("segue o idioma do Windows ou o escolhido aqui"),
                            12.5,
                            SUAVE,
                        )),
                )
                .child(idiomas),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(12.0))
                .w_full()
                .child(
                    cartao()
                        .w(relative(0.485))
                        .min_w(px(0.0))
                        .p(px(16.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(texto_forte(t("Apoie o projeto"), 15.0, TEXTO))
                        .child(texto(t("gratuito e aberto; um café ajuda"), 12.5, SUAVE))
                        .child(
                            div().flex().flex_wrap().gap(px(8.0)).child(
                                botao("Ko-fi", true).id("kofi-ajustes").on_click(
                                    |_, _, _| open_url("https://ko-fi.com/harleynascimento"),
                                ),
                            ),
                        ),
                )
                .child(
                    cartao()
                        .w(relative(0.485))
                        .min_w(px(0.0))
                        .p(px(16.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(texto_forte(t("Atualização"), 15.0, TEXTO))
                        .child(texto(self.update_status.clone(), 12.5, SUAVE))
                        .children(self.update_progresso.map(|percentual| {
                            barra_rel(percentual as f32 / 100.0, 7.0)
                        }))
                        .child(
                            div().flex().flex_wrap().gap(px(8.0)).child(
                                botao(t("Verificar"), false).id("atualizar").on_click(
                                    cx.listener(|app, _, _, cx| {
                                        if app.update_rx.is_none() {
                                            app.update_status = t("verificando…").into();
                                            app.update_progresso = None;
                                            let (tx, rx) = std::sync::mpsc::channel();
                                            app.update_rx = Some(rx);
                                            // Na bandeja, a atualização
                                            // relança minimizada.
                                            let minimizado = !visibilidade_desejada();
                                            std::thread::spawn(move || {
                                                update_flow(tx, minimizado);
                                            });
                                        }
                                        cx.notify();
                                    }),
                                ),
                            ),
                        ),
                )
                .child(
                    cartao()
                        .w(relative(0.485))
                        .min_w(px(0.0))
                        .p(px(16.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(texto_forte(t("Diagnóstico da leitura"), 15.0, TEXTO))
                        .child(texto(t("respostas cruas dos aparelhos"), 12.5, SUAVE))
                        .child(
                            div().flex().flex_wrap().gap(px(8.0)).child(
                                botao(t("Copiar"), false).id("diagnostico").on_click(
                                    cx.listener(|app, _, _, cx| {
                                        if let Ok(mut clip) = arboard::Clipboard::new() {
                                            let _ = clip.set_text(format!(
                                                "mouse: conexao {:?}, cabo {}, receptor {}\n{}\n\nteclado: transporte {:?}\n{}\n{}\n\n{}\n\n{}\n\nsony: {}\n\n{}\n\n{}\n\n{}",
                                                app.mouse.connection,
                                                app.mouse.cable_present,
                                                app.mouse.receiver_present,
                                                app.mouse.diagnostic,
                                                app.kb.transport,
                                                app.kb.diagnostic,
                                                app.kb_maquina.diagnostico(k86::agora_ms()),
                                                app.ctrl.diagnostic,
                                                app.logi.diagnostic,
                                                app.sony.diagnostic,
                                                sonda::diagnostico(),
                                                diagnostico_autostart(
                                                    app.settings.start_with_windows
                                                ),
                                                diagnostico_janelas()
                                            ));
                                            // Aviso geral, sem dono: o
                                            // diagnóstico fica nos
                                            // Ajustes compartilhados e
                                            // precisa aparecer com
                                            // qualquer aparelho
                                            // escolhido, não só com o
                                            // teclado.
                                            app.notice =
                                                Some((None, true, t("Diagnóstico copiado.").into()));
                                        }
                                        cx.notify();
                                    }),
                                ),
                            ),
                        ),
                ),
        )
        .child(texto(
            t("Fechar deixa o Perin na bandeja. Sair de vez: botão direito no ícone, Sair."),
            12.0,
            0x6b7288,
        ))
    }

    fn kb_salvar_sono(&mut self, minutos: u16) {
        match self.kb.sleep {
            Some(mut sono) => {
                sono.bluetooth_secs = minutos * 60;
                sono.radio24_secs = minutos * 60;
                self.kb_send(k86::Command::SetSleep(sono), "Salvando o sono automático…");
            }
            None => {
                self.notice = Some((Some(Device::Keyboard), false,
                    t("Sem leitura dos tempos de sono ainda. Leia o teclado de novo antes de salvar.")
                        .into(),
                ));
                let _ = self.kb_cmd_tx.send(k86::Command::Refresh);
            }
        }
    }

    fn cartao_dock(&self, cx: &mut Context<Self>) -> gpui::Div {
        cartao()
            .p(px(18.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(titulo_cartao(t("Dock de carregamento")))
            .child(texto(
                t("Com dock, a previsão de bateria não faz sentido: só percentual e carregando. Sem dock, previsão aprendida normal, de descarga e de carga até 100%."),
                12.5,
                SUAVE,
            ))
            .child(self.linha_opcao(
                cx,
                t("Uso o controle com dock"),
                t("ligado, sem previsão; desligado, previsão aprendida"),
                self.settings.controller_use_dock,
                "op-dock",
                |app, v| {
                    app.settings.controller_use_dock = v;
                    let mut notice = None;
                    app.settings.save_or_notice(&mut notice);
                    if notice.is_some() {
                        app.notice = notice;
                    }
                },
            ))
    }

    /// Abas da tela do controle, como na prévia aprovada:
    /// respiro 14 em cima e 22 nas laterais, aba com respiro
    /// 9 por 14 e sublinhado de 3 na ativa, pílula de estado à
    /// direita na mesma linha.
    fn abas_controle(&self, cx: &mut Context<Self>, pill: &'static str, ligado: bool) -> gpui::Div {
        let mut abas = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(4.0))
            .px(px(22.0))
            .pt(px(14.0))
            .border_b_1()
            .border_color(rgb(BORDA));
        for (indice, (icone, rotulo, destino)) in [
            ("🎮", "Controle", CtrlTab::Controle),
            ("◎", "Teste ao vivo", CtrlTab::Teste),
            ("⚙", "Ajustes", CtrlTab::Ajustes),
        ]
        .into_iter()
        .enumerate()
        {
            let ativa = self.ctrl_tab == destino;
            abas = abas.child(
                div()
                    .id(("aba-controle", indice))
                    .flex_shrink_0()
                    .px(px(14.0))
                    .pt(px(9.0))
                    .pb(px(8.0))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .hover(|s| s.text_color(rgb(0xffffff)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .child(texto(icone, 13.0, if ativa { TEXTO } else { SUAVE }))
                            .child(if ativa {
                                texto_forte(t(rotulo), 13.0, TEXTO)
                            } else {
                                texto(t(rotulo), 13.0, SUAVE)
                            }),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(3.0))
                            .bg(rgb(if ativa { ACENTO } else { CARTAO })),
                    )
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.ctrl_tab = destino;
                        if destino != CtrlTab::Teste && app.ctrl_rumble_until.is_some() {
                            app.ctrl_rumble_until = None;
                            let _ = app.ctrl_cmd_tx.send(controller::Command::RumbleStop);
                        }
                        cx.notify();
                    })),
            );
        }
        abas.child(div().flex_1().min_w(px(0.0))).child(
            div()
                .flex_shrink_0()
                .mb(px(8.0))
                .rounded_full()
                .border_1()
                .border_color(rgb(if ligado { 0x1d5c4d } else { 0x5c4d1d }))
                .bg(rgb(if ligado { 0x12352e } else { 0x2b2410 }))
                .px(px(12.0))
                .py(px(6.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(8.0))
                        .h(px(8.0))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(if ligado { ACENTO_CLARO } else { AMARELO })),
                )
                .child(texto_forte(
                    pill,
                    12.0,
                    if ligado { 0x5eead4 } else { AMARELO },
                )),
        )
    }

    /// Desenho frontal do Pro 3 fiel ao modelo conectado, regra
    /// dele: cada controle desenhado parecido com o aparelho, sem
    /// ícone genérico. Coordenadas literais do SVG da prévia
    /// aprovada, viewBox 560 por 330, escaladas para a coluna da
    /// direita. Paleta harmonizada com o tema do Perin na 2.3.1:
    /// corpo grafite azulado com borda verde-água sobre o fundo
    /// escuro, sem o corpo claro destoando da captura dele, e só
    /// B vermelho e A verde-água mantêm a cor dos botões reais.
    /// Botões, direcional, analógicos e gatilhos acendem com a
    /// leitura real. Dock em berço com o nome 8BitDo no estado
    /// dock, apagado quando não encontrado.
    fn desenho_pro3(&self) -> gpui::Div {
        let pad = self.ctrl.pad.unwrap_or_default();
        let conectado = self.ctrl.connected;
        let no_dock = self.ctrl.transport == CtrlTransport::Dock || self.ctrl.charging;
        let ausente = !conectado && !no_dock;
        let aceso = |bit: u32| conectado && pad.pressed(bit);
        // Cores do tema Perin, mesmas dos cartões e do menu.
        const CORPO: u32 = 0x24344a;
        const CORPO_BAIXO: u32 = 0x16202e;
        const PECA: u32 = 0x2a3a4d;
        const PECA_BORDA: u32 = 0x3a4f68;
        let cor_botao = |bit: u32, normal: u32| if aceso(bit) { ACENTO } else { normal };
        // Escala do viewBox da prévia para a coluna real: painel
        // 250, vão 20 e respiro 22 dos dois lados deixam 494 para
        // o desenho na janela de 1024 com menu de 216.
        let k = 494.0 / 560.0;
        let peca = |x: f32, y: f32, w: f32, h: f32, raio: f32, cor: u32| {
            div()
                .absolute()
                .left(px(x * k))
                .top(px(y * k))
                .w(px(w * k))
                .h(px(h * k))
                .rounded(px(raio * k))
                .bg(rgb(cor))
                .border_1()
                .border_color(rgb(PECA_BORDA))
        };
        let rotulo = |x: f32, y: f32, nome: &'static str, bit: u32| {
            div()
                .absolute()
                .left(px(x * k))
                .top(px(y * k))
                .child(texto_forte(
                    nome,
                    12.0 * k,
                    if aceso(bit) { ACENTO_CLARO } else { SUAVE },
                ))
        };
        let guia = |x: f32, y: f32, w: f32| {
            div()
                .absolute()
                .left(px(x * k))
                .top(px(y * k))
                .w(px(w * k))
                .h(px(1.0))
                .bg(rgb(0x3a4f68))
        };
        let circulo =
            |cx0: f32, cy0: f32, r: f32, cor: u32, letra: &'static str, cor_letra: u32| {
                div()
                    .absolute()
                    .left(px((cx0 - r) * k))
                    .top(px((cy0 - r) * k))
                    .w(px(r * 2.0 * k))
                    .h(px(r * 2.0 * k))
                    .rounded_full()
                    .bg(rgb(cor))
                    .border_1()
                    .border_color(rgb(PECA_BORDA))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(texto_forte(letra, 14.0 * k, cor_letra))
            };
        let analogico = |cx0: f32, eixo_x: i16, eixo_y: i16, bit: u32| {
            let dx = eixo_x as f32 / 32768.0 * 8.0;
            let dy = eixo_y as f32 / 32768.0 * 8.0;
            div()
                .absolute()
                .left(px((cx0 - 34.0) * k))
                .top(px((182.0 - 34.0) * k))
                .w(px(68.0 * k))
                .h(px(68.0 * k))
                .rounded_full()
                .bg(rgb(0x0c2b26))
                .border_1()
                .border_color(rgb(ACENTO))
                .opacity(0.9)
                .child(
                    div()
                        .absolute()
                        .left(px(9.0 * k + dx))
                        .top(px(7.0 * k + dy))
                        .w(px(50.0 * k))
                        .h(px(50.0 * k))
                        .rounded_full()
                        .bg(rgb(if aceso(bit) { ACENTO } else { PECA }))
                        .border_1()
                        .border_color(rgb(PECA_BORDA))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(32.0 * k))
                                .h(px(26.0 * k))
                                .rounded_full()
                                .bg(rgb(0x101827))
                                .border_1()
                                .border_color(rgb(PECA_BORDA)),
                        ),
                )
        };
        let dir_acesa = |dirs: &[u8]| conectado && dirs.contains(&pad.hat);
        let cor_dir = |dirs: &[u8]| if dir_acesa(dirs) { ACENTO } else { PECA };

        let mut desenho = div()
            .relative()
            .w(px(560.0 * k))
            .h(px(330.0 * k))
            .flex_shrink_0()
            // Rótulos com linhas-guia, coordenadas da prévia.
            .child(rotulo(34.0, 40.0, "L2", controller::BTN_L2))
            .child(guia(58.0, 48.0, 70.0))
            .child(rotulo(34.0, 76.0, "L1", controller::BTN_L1))
            .child(guia(58.0, 84.0, 54.0))
            .child(rotulo(34.0, 240.0, "PL", controller::BTN_PL))
            .child(guia(60.0, 248.0, 58.0))
            .child(rotulo(498.0, 40.0, "R2", controller::BTN_R2))
            .child(guia(432.0, 48.0, 62.0))
            .child(rotulo(498.0, 76.0, "R1", controller::BTN_R1))
            .child(guia(448.0, 84.0, 46.0))
            .child(rotulo(498.0, 240.0, "PR", controller::BTN_PR))
            .child(guia(442.0, 248.0, 52.0))
            .child(rotulo(234.0, 16.0, "L4", controller::BTN_L4))
            .child(rotulo(310.0, 16.0, "R4", controller::BTN_R4))
            // Gatilhos e extras atrás do topo.
            .child(peca(
                128.0,
                34.0,
                86.0,
                26.0,
                11.0,
                cor_botao(controller::BTN_L2, PECA),
            ))
            .child(peca(
                346.0,
                34.0,
                86.0,
                26.0,
                11.0,
                cor_botao(controller::BTN_R2, PECA),
            ))
            .child(peca(
                222.0,
                40.0,
                40.0,
                16.0,
                8.0,
                cor_botao(controller::BTN_L4, PECA),
            ))
            .child(peca(
                298.0,
                40.0,
                40.0,
                16.0,
                8.0,
                cor_botao(controller::BTN_R4, PECA),
            ));
        if no_dock {
            desenho = desenho.child(
                div()
                    .absolute()
                    .left(px(150.0 * k))
                    .top(px(232.0 * k))
                    .w(px(260.0 * k))
                    .h(px(84.0 * k))
                    .rounded(px(16.0 * k))
                    .bg(degrade(180.0, 0x12352e, 0x0c2420))
                    .border_1()
                    .border_color(rgb(BORDA_HOVER))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(7.0 * k))
                    .pb(px(10.0 * k))
                    .child(texto_forte("8BitDo", 18.0 * k, TEXTO))
                    .child(
                        div()
                            .w(px(168.0 * k))
                            .h(px(4.0))
                            .rounded_full()
                            .bg(rgb(ACENTO)),
                    ),
            );
        }
        desenho
            // Empunhaduras e corpo na forma da prévia, paleta do
            // tema: grafite azulado, nunca corpo claro no escuro.
            .child(peca(102.0, 150.0, 95.0, 126.0, 42.0, CORPO_BAIXO))
            .child(peca(363.0, 150.0, 95.0, 126.0, 42.0, CORPO_BAIXO))
            .child(
                div()
                    .absolute()
                    .left(px(112.0 * k))
                    .top(px(54.0 * k))
                    .w(px(336.0 * k))
                    .h(px(168.0 * k))
                    .rounded(px(52.0 * k))
                    .bg(degrade(180.0, CORPO, CORPO_BAIXO))
                    .border_1()
                    .border_color(rgb(BORDA_HOVER)),
            )
            // Ombros sobre a borda superior, faixa fina.
            .child(peca(
                118.0,
                57.0,
                106.0,
                21.0,
                10.0,
                cor_botao(controller::BTN_L1, PECA),
            ))
            .child(peca(
                336.0,
                57.0,
                106.0,
                21.0,
                10.0,
                cor_botao(controller::BTN_R1, PECA),
            ))
            .child(
                div()
                    .absolute()
                    .left(px(230.0 * k))
                    .top(px(70.0 * k))
                    .w(px(100.0 * k))
                    .flex()
                    .justify_center()
                    .child(texto_forte("8BitDo  Pro 3", 11.0 * k, SUAVE)),
            )
            // D-pad em cruz, topo esquerdo, coordenadas da prévia.
            .child(peca(158.0, 92.0, 24.0, 22.0, 3.0, cor_dir(&[7, 0, 1])))
            .child(peca(136.0, 114.0, 22.0, 24.0, 3.0, cor_dir(&[5, 6, 7])))
            .child(peca(158.0, 114.0, 24.0, 24.0, 2.0, PECA))
            .child(peca(182.0, 114.0, 22.0, 24.0, 3.0, cor_dir(&[1, 2, 3])))
            .child(peca(158.0, 138.0, 24.0, 22.0, 3.0, cor_dir(&[3, 4, 5])))
            // Select e Start em pílula, com rótulos.
            .child(peca(
                238.0,
                100.0,
                36.0,
                13.0,
                6.5,
                cor_botao(controller::BTN_SELECT, PECA),
            ))
            .child(peca(
                286.0,
                100.0,
                36.0,
                13.0,
                6.5,
                cor_botao(controller::BTN_START, PECA),
            ))
            .child(
                div()
                    .absolute()
                    .left(px(238.0 * k))
                    .top(px(116.0 * k))
                    .child(texto("- select", 9.0 * k, SUAVE)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(286.0 * k))
                    .top(px(116.0 * k))
                    .child(texto("+ start", 9.0 * k, SUAVE)),
            )
            // ABXY em losango: Y e X no tom do tema, B vermelho
            // suave e A verde-água, as cores reais dos botões.
            .child(circulo(
                404.0,
                88.0,
                17.0,
                cor_botao(controller::BTN_Y, PECA),
                "Y",
                TEXTO,
            ))
            .child(circulo(
                372.0,
                116.0,
                17.0,
                cor_botao(controller::BTN_X, PECA),
                "X",
                TEXTO,
            ))
            .child(circulo(
                436.0,
                116.0,
                17.0,
                cor_botao(controller::BTN_B, 0xc94f5e),
                "B",
                0xffffff,
            ))
            .child(circulo(
                404.0,
                144.0,
                17.0,
                cor_botao(controller::BTN_A, ACENTO),
                "A",
                0x04241f,
            ))
            // Botões pequenos laterais, LEDs e Home.
            .child(circulo(150.0, 182.0, 10.0, PECA, "", SUAVE))
            .child(circulo(418.0, 182.0, 10.0, PECA, "", SUAVE))
            .child(peca(265.5, 139.5, 5.0, 5.0, 3.0, 0x3f6b62))
            .child(peca(277.5, 139.5, 5.0, 5.0, 3.0, 0x3f6b62))
            .child(peca(289.5, 139.5, 5.0, 5.0, 3.0, 0x3f6b62))
            .child(peca(
                265.0,
                152.0,
                30.0,
                13.0,
                6.5,
                cor_botao(controller::BTN_HOME, PECA),
            ))
            // Analógicos simétricos originais, sem capa.
            .child(analogico(216.0, pad.lx, pad.ly, controller::BTN_L3))
            .child(analogico(344.0, pad.rx, pad.ry, controller::BTN_R3))
            // Traseiros nas empunhaduras.
            .child(peca(
                112.0,
                234.0,
                30.0,
                12.0,
                6.0,
                cor_botao(controller::BTN_PL, PECA),
            ))
            .child(peca(
                418.0,
                234.0,
                30.0,
                12.0,
                6.0,
                cor_botao(controller::BTN_PR, PECA),
            ))
            .opacity(if ausente { 0.35 } else { 1.0 })
    }

    /// Linha plana rótulo e valor do painel esquerdo, como na
    /// prévia aprovada, sem caixa em volta.
    /// Desenho fiel por família do aparelho Logitech conectado,
    /// regra dele: nunca ícone genérico para todos. Mouse com
    /// corpo arredondado, botões divididos, roda e laterais;
    /// teclado largo com fileiras e espaço; receptor dongle com
    /// plugue USB e LED; outro tipo com forma própria rotulada
    /// pelo tipo declarado. Desenho próprio na paleta do Perin,
    /// sem copiar arte oficial, nome real do modelo embaixo.
    fn desenho_logitech(&self) -> gpui::Div {
        const CORPO: u32 = 0x24344a;
        const CORPO_BAIXO: u32 = 0x16202e;
        const PECA: u32 = 0x2a3a4d;
        const PECA_BORDA: u32 = 0x3a4f68;
        let ligado = self.logi.connected;
        let peca = |x: f32, y: f32, w: f32, h: f32, raio: f32, cor: u32| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .rounded(px(raio))
                .bg(rgb(cor))
                .border_1()
                .border_color(rgb(PECA_BORDA))
        };
        let mut desenho = div()
            .relative()
            .w(px(320.0))
            .h(px(220.0))
            .flex_shrink_0()
            .opacity(if ligado { 1.0 } else { 0.55 });
        match self.logi.kind {
            logitech::Kind::Mouse => {
                desenho = desenho
                    .child(
                        div()
                            .absolute()
                            .left(px(95.0))
                            .top(px(12.0))
                            .w(px(130.0))
                            .h(px(196.0))
                            .rounded(px(62.0))
                            .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(BORDA_HOVER))
                            .shadow_lg(),
                    )
                    // Divisão dos botões esquerdo e direito.
                    .child(peca(159.0, 14.0, 2.0, 62.0, 1.0, PECA_BORDA))
                    .child(peca(101.0, 76.0, 118.0, 2.0, 1.0, PECA_BORDA))
                    // Roda com borda verde-água.
                    .child(
                        div()
                            .absolute()
                            .left(px(151.0))
                            .top(px(36.0))
                            .w(px(18.0))
                            .h(px(36.0))
                            .rounded(px(9.0))
                            .bg(rgb(PECA))
                            .border_1()
                            .border_color(rgb(ACENTO)),
                    )
                    // Botão de DPI atrás da roda.
                    .child(peca(153.0, 84.0, 14.0, 20.0, 7.0, PECA))
                    // Botões laterais do polegar.
                    .child(peca(89.0, 96.0, 10.0, 30.0, 5.0, PECA))
                    .child(peca(89.0, 134.0, 10.0, 30.0, 5.0, PECA))
                    // LED de estado.
                    .child(
                        div()
                            .absolute()
                            .left(px(155.0))
                            .top(px(118.0))
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded_full()
                            .bg(rgb(if ligado { ACENTO_CLARO } else { 0x5b6378 })),
                    );
            }
            logitech::Kind::Keyboard => {
                desenho = desenho.child(
                    div()
                        .absolute()
                        .left(px(8.0))
                        .top(px(52.0))
                        .w(px(304.0))
                        .h(px(116.0))
                        .rounded(px(14.0))
                        .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                        .border_1()
                        .border_color(rgb(BORDA_HOVER))
                        .shadow_lg(),
                );
                // Fileiras de teclas.
                for linha in 0..3 {
                    for coluna in 0..13 {
                        desenho = desenho.child(peca(
                            20.0 + coluna as f32 * 22.0,
                            64.0 + linha as f32 * 24.0,
                            18.0,
                            18.0,
                            4.0,
                            PECA,
                        ));
                    }
                }
                // Fileira de baixo com espaço largo no centro.
                desenho = desenho
                    .child(peca(20.0, 136.0, 30.0, 18.0, 4.0, PECA))
                    .child(peca(54.0, 136.0, 30.0, 18.0, 4.0, PECA))
                    .child(peca(92.0, 136.0, 136.0, 18.0, 4.0, PECA))
                    .child(peca(236.0, 136.0, 30.0, 18.0, 4.0, PECA))
                    .child(peca(270.0, 136.0, 30.0, 18.0, 4.0, PECA))
                    .child(
                        div()
                            .absolute()
                            .left(px(292.0))
                            .top(px(58.0))
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded_full()
                            .bg(rgb(if ligado { ACENTO_CLARO } else { 0x5b6378 })),
                    );
            }
            logitech::Kind::ReceiverOnly => {
                // Plugue USB metálico com contatos.
                desenho = desenho
                    .child(peca(135.0, 18.0, 50.0, 38.0, 4.0, 0x8b93b8))
                    .child(peca(143.0, 26.0, 8.0, 14.0, 2.0, 0x16202e))
                    .child(peca(169.0, 26.0, 8.0, 14.0, 2.0, 0x16202e))
                    // Corpo do dongle.
                    .child(
                        div()
                            .absolute()
                            .left(px(115.0))
                            .top(px(56.0))
                            .w(px(90.0))
                            .h(px(124.0))
                            .rounded(px(16.0))
                            .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(BORDA_HOVER))
                            .shadow_lg(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(154.0))
                            .top(px(76.0))
                            .w(px(12.0))
                            .h(px(12.0))
                            .rounded_full()
                            .bg(rgb(AMARELO)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(115.0))
                            .top(px(104.0))
                            .w(px(90.0))
                            .flex()
                            .justify_center()
                            .child(texto_forte(
                                match self.logi.transport {
                                    LogiTransport::ReceiverOnly { family } => {
                                        t(family.label()).to_string()
                                    }
                                    _ => t("Receptor").into(),
                                },
                                12.0,
                                SUAVE,
                            )),
                    );
            }
            logitech::Kind::Headset => {
                return self.desenho_semana1(Familia::Headset);
            }
            logitech::Kind::Other(_) | logitech::Kind::Unknown => {
                desenho = desenho
                    .child(
                        div()
                            .absolute()
                            .left(px(70.0))
                            .top(px(45.0))
                            .w(px(180.0))
                            .h(px(120.0))
                            .rounded(px(24.0))
                            .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(BORDA_HOVER))
                            .shadow_lg(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(146.0))
                            .top(px(82.0))
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded_full()
                            .bg(rgb(PECA))
                            .border_1()
                            .border_color(rgb(ACENTO)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(70.0))
                            .top(px(126.0))
                            .w(px(180.0))
                            .flex()
                            .justify_center()
                            .child(texto_forte(self.logi_kind_label(), 12.0, SUAVE)),
                    );
            }
        }
        desenho
    }

    /// Tela Logitech: desenho por família, painel com leitura
    /// real das capacidades declaradas, DPI e taxa com escrita
    /// experimental só nos clássicos com lista e read-back,
    /// botões listados e iluminação declarada, sem gravar efeito.
    fn tela_logitech(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut tela = div().flex().flex_col().gap(px(12.0)).w_full();
        tela = tela.child(nota(t(
            "Suporte catalogado, não testado em aparelho real: a leitura segue as capacidades que o aparelho declarar por HID++. Escrita só experimental e reversível em DPI e taxa clássicos, com conferência na leitura de volta.",
        )));
        if !self.logi.connected && !self.logi.present {
            tela = tela.child(
                cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(titulo_cartao(t("Nenhum Logitech encontrado")))
                    .child(texto(
                        t("Ligue o receptor Unifying, Bolt, Lightspeed ou Nano, conecte o cabo USB ou pareie por Bluetooth e leia de novo. Receptor fora da tabela entra pelo mesmo caminho."),
                        12.5,
                        SUAVE,
                    ))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(t("Ler de novo"), true)
                                .id("logi-ler-vazio")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    let _ = app.logi_cmd_tx.send(logitech::Command::Refresh);
                                    cx.notify();
                                })),
                        ),
                    ),
            );
            return tela;
        }

        let bateria = self.logi.battery_percent();
        let esquerda = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(self.desenho_logitech())
            .child(texto_forte(
                self.logi.display_name().to_string(),
                16.0,
                TEXTO,
            ))
            .child(texto(self.logi_menu_sub(), 12.0, SUAVE))
            .child(barra_rel(
                bateria.map(|b| b as f32 / 100.0).unwrap_or(0.0),
                7.0,
            ))
            .child(texto(self.logi_battery_text(), 12.5, SUAVE));

        let protocolo = match self.logi.protocol {
            Some((maior, menor)) => format!("HID++ {maior}.{menor}"),
            None => t("sem leitura").into(),
        };
        let firmware = if self.logi.firmware.is_empty() {
            t("sem leitura").into()
        } else {
            self.logi.firmware.clone()
        };
        let mut painel = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Aparelho")))
            .child(item_linha(
                t("Modelo"),
                self.logi.display_name().to_string(),
            ))
            .child(item_linha(t("Tipo"), self.logi_kind_label()))
            .child(item_linha(t("Conexão"), self.logi_transport_label()))
            .child(item_linha(t("Protocolo"), protocolo))
            .child(item_linha("Firmware", firmware))
            .child(item_linha("USB", format!("046D:{:04X}", self.logi.pid)))
            .child(item_linha(t("Bateria"), self.logi_battery_text()));
        if self.logi.others > 0 {
            painel = painel.child(item_linha(
                t("Outros Logitech enumerados"),
                self.logi.others.to_string(),
            ));
        }
        tela = tela.child(grade2(esquerda, painel));

        // DPI: chips graváveis só no clássico com lista declarada.
        if let Some(dpi) = &self.logi.dpi {
            let mut cartao_dpi = cartao()
                .p(px(17.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(titulo_cartao("DPI"))
                .child(item_linha(
                    t("Atual"),
                    dpi.current
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| t("sem leitura").into()),
                ));
            if let Some(padrao) = dpi.default {
                cartao_dpi =
                    cartao_dpi.child(item_linha(t("Padrão do aparelho"), padrao.to_string()));
            }
            if let Some(y) = dpi.current_y {
                cartao_dpi = cartao_dpi.child(item_linha("DPI Y", y.to_string()));
            }
            if let Some((minimo, maximo)) = dpi.range {
                cartao_dpi = cartao_dpi.child(item_linha(
                    t("Faixa declarada"),
                    format!("{minimo} a {maximo}"),
                ));
            }
            if dpi.writable() {
                let mut chips = linha_chips();
                for (i, valor) in dpi.supported.iter().enumerate() {
                    let valor = *valor;
                    chips = chips.child(
                        chip(valor.to_string(), dpi.current == Some(valor))
                            .id(("logi-dpi", i))
                            .on_click(cx.listener(move |app, _, _, cx| {
                                let _ = app.logi_cmd_tx.send(logitech::Command::SetDpi(valor));
                                app.notice = Some((
                                    Some(Device::Logitech),
                                    true,
                                    t("Gravando o DPI e conferindo na leitura…").into(),
                                ));
                                cx.notify();
                            })),
                    );
                }
                cartao_dpi = cartao_dpi.child(chips).child(texto(
                    t("Escrita experimental reversível: toque num valor da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar."),
                    12.0,
                    SUAVE,
                ));
            } else if !dpi.supported.is_empty() {
                let mut chips = linha_chips();
                for valor in &dpi.supported {
                    chips = chips.child(chip(valor.to_string(), dpi.current == Some(*valor)));
                }
                cartao_dpi = cartao_dpi.child(chips).child(texto(
                    t("Só leitura neste aparelho: sem lista clássica provada, nada é gravado."),
                    12.0,
                    SUAVE,
                ));
            } else {
                cartao_dpi = cartao_dpi.child(texto(
                    t("Só leitura neste aparelho: sem lista clássica provada, nada é gravado."),
                    12.0,
                    SUAVE,
                ));
            }
            tela = tela.child(cartao_dpi);
        }

        // Taxa de resposta, mesma regra do DPI.
        if let Some(taxa) = &self.logi.rate {
            let mut cartao_taxa = cartao()
                .p(px(17.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(titulo_cartao(t("Taxa de resposta")))
                .child(item_linha(
                    t("Atual"),
                    taxa.current_hz
                        .map(|v| format!("{v} Hz"))
                        .unwrap_or_else(|| t("sem leitura").into()),
                ));
            if taxa.writable() {
                let mut chips = linha_chips();
                for (i, valor) in taxa.supported_hz.iter().enumerate() {
                    let valor = *valor;
                    chips = chips.child(
                        chip(format!("{valor} Hz"), taxa.current_hz == Some(valor))
                            .id(("logi-taxa", i))
                            .on_click(cx.listener(move |app, _, _, cx| {
                                let _ = app.logi_cmd_tx.send(logitech::Command::SetRateHz(valor));
                                app.notice = Some((
                                    Some(Device::Logitech),
                                    true,
                                    t("Gravando a taxa e conferindo na leitura…").into(),
                                ));
                                cx.notify();
                            })),
                    );
                }
                cartao_taxa = cartao_taxa.child(chips).child(texto(
                    t("Escrita experimental reversível: toque numa taxa da lista que o aparelho declarou. O Perin grava e lê de volta para confirmar."),
                    12.0,
                    SUAVE,
                ));
            } else if !taxa.supported_hz.is_empty() {
                let mut chips = linha_chips();
                for valor in &taxa.supported_hz {
                    chips =
                        chips.child(chip(format!("{valor} Hz"), taxa.current_hz == Some(*valor)));
                }
                cartao_taxa = cartao_taxa.child(chips).child(texto(
                    t("Só leitura neste aparelho: sem lista clássica provada, nada é gravado."),
                    12.0,
                    SUAVE,
                ));
            } else {
                cartao_taxa = cartao_taxa.child(texto(
                    t("Só leitura neste aparelho: sem lista clássica provada, nada é gravado."),
                    12.0,
                    SUAVE,
                ));
            }
            tela = tela.child(cartao_taxa);
        }

        // Botões listados pela 0x1B04, sem remapear nada.
        let mut cartao_botoes = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Botões e controles")));
        if self.logi.controls.is_empty() {
            cartao_botoes = cartao_botoes.child(texto(
                t("Nenhum controle listado pelo aparelho nesta leitura."),
                12.5,
                SUAVE,
            ));
        } else {
            for controle in &self.logi.controls {
                let mut marcas = Vec::new();
                if controle.reprogrammable() {
                    marcas.push(t("reprogramável"));
                }
                if controle.virtual_control() {
                    marcas.push(t("virtual"));
                }
                let detalhe = if marcas.is_empty() {
                    tf(
                        "posição {} · grupo {}",
                        &[&controle.pos.to_string(), &controle.group.to_string()],
                    )
                } else {
                    tf(
                        "posição {} · grupo {} · {}",
                        &[
                            &controle.pos.to_string(),
                            &controle.group.to_string(),
                            &marcas.join(", "),
                        ],
                    )
                };
                cartao_botoes = cartao_botoes.child(item_linha(
                    format!("CID {:04X} · TID {:04X}", controle.cid, controle.tid),
                    detalhe,
                ));
            }
            cartao_botoes = cartao_botoes.child(texto(
                t("Listagem só de leitura nesta versão, sem remapear nem desviar botão."),
                12.0,
                SUAVE,
            ));
        }
        tela = tela.child(cartao_botoes);

        // Iluminação declarada e features descobertas.
        let mut cartao_capacidades = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(titulo_cartao(t("Capacidades declaradas")));
        if self.logi.lighting.is_empty() {
            cartao_capacidades = cartao_capacidades
                .child(item_linha(t("Iluminação"), t("nenhuma feature declarada")));
        } else {
            let nomes: Vec<String> = self
                .logi
                .lighting
                .iter()
                .map(|id| match logitech::feature_name(*id) {
                    Some(nome) => format!("{nome} {id:04X}"),
                    None => format!("{id:04X}"),
                })
                .collect();
            cartao_capacidades = cartao_capacidades
                .child(item_linha(t("Iluminação"), nomes.join(", ")))
                .child(texto(
                    t("Iluminação só como capacidade declarada nesta versão: sem formato de efeito provado para cada feature, nenhum efeito é gravado nem inventado."),
                    12.0,
                    SUAVE,
                ));
        }
        if self.logi.features.is_empty() {
            cartao_capacidades = cartao_capacidades.child(texto(
                t("Nenhuma feature lida ainda. Leia de novo com o aparelho acordado."),
                12.5,
                SUAVE,
            ));
        } else {
            let mut chips = linha_chips();
            for feature in &self.logi.features {
                let rotulo = match logitech::feature_name(feature.id) {
                    Some(nome) => format!("{nome} {:04X}", feature.id),
                    None => format!("{:04X}", feature.id),
                };
                chips = chips.child(chip(rotulo, false));
            }
            cartao_capacidades = cartao_capacidades.child(chips);
        }
        tela = tela.child(cartao_capacidades);

        tela.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    botao(t("Ler de novo"), true)
                        .id("logi-ler")
                        .on_click(cx.listener(|app, _, _, cx| {
                            let _ = app.logi_cmd_tx.send(logitech::Command::Refresh);
                            cx.notify();
                        })),
                )
                .child(
                    botao(t("Copiar diagnóstico"), false)
                        .id("logi-diagnostico")
                        .on_click(cx.listener(|app, _, _, cx| {
                            if let Ok(mut clip) = arboard::Clipboard::new() {
                                let _ = clip.set_text(app.logi.diagnostic.clone());
                                app.notice = Some((
                                    Some(Device::Logitech),
                                    true,
                                    t("Diagnóstico copiado.").into(),
                                ));
                            }
                            cx.notify();
                        })),
                ),
        )
    }

    /// Desenho fiel por família da semana 1, igual à prévia
    /// aprovada: headset de arco e conchas com microfone,
    /// webcam retangular com lente, microfone de mesa com
    /// grade e Powerplay como mousepad largo com módulo de
    /// carga e mouse em cima. Desenho próprio na paleta do
    /// Perin, sem copiar arte oficial.
    fn desenho_semana1(&self, familia: Familia) -> gpui::Div {
        const CORPO: u32 = 0x24344a;
        const CORPO_BAIXO: u32 = 0x16202e;
        const PECA: u32 = 0x2a3a4d;
        const PECA_BORDA: u32 = 0x3a4f68;
        let peca = |x: f32, y: f32, w: f32, h: f32, raio: f32, cor: u32| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .rounded(px(raio))
                .bg(rgb(cor))
                .border_1()
                .border_color(rgb(PECA_BORDA))
        };
        let mut desenho = div().relative().w(px(320.0)).h(px(220.0)).flex_shrink_0();
        match familia {
            Familia::Headset => {
                desenho = desenho
                    // Arco: camadas concêntricas arredondadas no
                    // topo, faixa externa, fio verde-água e vazio
                    // interno na cor do cartão.
                    .child(peca(61.0, 24.0, 198.0, 168.0, 94.0, PECA_BORDA))
                    .child(peca(72.0, 35.0, 176.0, 157.0, 84.0, ACENTO))
                    .child(peca(79.0, 42.0, 162.0, 150.0, 78.0, CARTAO))
                    // Conchas e almofadas.
                    .child(peca(38.0, 128.0, 58.0, 78.0, 24.0, CORPO))
                    .child(peca(224.0, 128.0, 58.0, 78.0, 24.0, CORPO))
                    .child(peca(52.0, 142.0, 30.0, 50.0, 15.0, CORPO_BAIXO))
                    .child(peca(238.0, 142.0, 30.0, 50.0, 15.0, CORPO_BAIXO))
                    // Haste do microfone saindo da concha direita.
                    .child(peca(176.0, 202.0, 76.0, 7.0, 3.0, SUAVE))
                    .child(
                        div()
                            .absolute()
                            .left(px(161.0))
                            .top(px(198.0))
                            .w(px(15.0))
                            .h(px(15.0))
                            .rounded_full()
                            .bg(rgb(ACENTO_CLARO)),
                    );
            }
            Familia::Webcam => {
                desenho = desenho
                    .child(
                        div()
                            .absolute()
                            .left(px(45.0))
                            .top(px(58.0))
                            .w(px(230.0))
                            .h(px(92.0))
                            .rounded(px(28.0))
                            .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(BORDA_HOVER))
                            .shadow_lg(),
                    )
                    // Lente com anel verde-água e brilho.
                    .child(
                        div()
                            .absolute()
                            .left(px(126.0))
                            .top(px(70.0))
                            .w(px(68.0))
                            .h(px(68.0))
                            .rounded_full()
                            .bg(rgb(0x0b1524))
                            .border_2()
                            .border_color(rgb(ACENTO)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(142.0))
                            .top(px(86.0))
                            .w(px(36.0))
                            .h(px(36.0))
                            .rounded_full()
                            .bg(rgb(CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(PECA_BORDA)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(146.0))
                            .top(px(90.0))
                            .w(px(12.0))
                            .h(px(12.0))
                            .rounded_full()
                            .bg(rgb(ACENTO_CLARO)),
                    )
                    // LED e fendas do microfone.
                    .child(
                        div()
                            .absolute()
                            .left(px(233.0))
                            .top(px(77.0))
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded_full()
                            .bg(rgb(AMARELO)),
                    )
                    .child(peca(70.0, 88.0, 34.0, 6.0, 3.0, PECA_BORDA))
                    .child(peca(216.0, 116.0, 34.0, 6.0, 3.0, PECA_BORDA))
                    // Suporte e base.
                    .child(peca(120.0, 150.0, 80.0, 34.0, 8.0, CORPO_BAIXO))
                    .child(peca(92.0, 184.0, 136.0, 12.0, 6.0, CORPO));
            }
            Familia::Microfone => {
                desenho = desenho.child(
                    div()
                        .absolute()
                        .left(px(118.0))
                        .top(px(22.0))
                        .w(px(84.0))
                        .h(px(122.0))
                        .rounded(px(38.0))
                        .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                        .border_1()
                        .border_color(rgb(BORDA_HOVER))
                        .shadow_lg(),
                );
                // Grade do microfone.
                for (x, y, w) in [
                    (132.0, 48.0, 56.0),
                    (128.0, 68.0, 64.0),
                    (128.0, 88.0, 64.0),
                    (132.0, 108.0, 56.0),
                ] {
                    desenho = desenho.child(peca(x, y, w, 3.0, 1.0, PECA_BORDA));
                }
                desenho = desenho
                    // Botão de mudo com anel verde-água.
                    .child(
                        div()
                            .absolute()
                            .left(px(152.0))
                            .top(px(120.0))
                            .w(px(16.0))
                            .h(px(16.0))
                            .rounded_full()
                            .bg(rgb(0x0b1524))
                            .border_1()
                            .border_color(rgb(ACENTO)),
                    )
                    // Garfo lateral, haste e base oval.
                    .child(peca(96.0, 92.0, 8.0, 84.0, 4.0, SUAVE))
                    .child(peca(216.0, 92.0, 8.0, 84.0, 4.0, SUAVE))
                    .child(peca(148.0, 158.0, 24.0, 28.0, 4.0, CORPO_BAIXO))
                    .child(peca(88.0, 184.0, 144.0, 24.0, 12.0, CORPO));
            }
            Familia::Powerplay => {
                desenho = desenho
                    // Mousepad largo e módulo de carga à esquerda.
                    .child(peca(28.0, 52.0, 264.0, 128.0, 16.0, CORPO_BAIXO))
                    .child(peca(28.0, 52.0, 58.0, 128.0, 16.0, CORPO))
                    .child(
                        div()
                            .absolute()
                            .left(px(44.0))
                            .top(px(79.0))
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded_full()
                            .bg(rgb(0x0b1524))
                            .border_2()
                            .border_color(rgb(ACENTO)),
                    )
                    .child(peca(55.0, 84.0, 4.0, 12.0, 2.0, ACENTO_CLARO))
                    // Mouse sobre o mousepad, roda e LED.
                    .child(
                        div()
                            .absolute()
                            .left(px(176.0))
                            .top(px(78.0))
                            .w(px(72.0))
                            .h(px(76.0))
                            .rounded(px(34.0))
                            .bg(degrade(160.0, CORPO, CORPO_BAIXO))
                            .border_1()
                            .border_color(rgb(PECA_BORDA))
                            .shadow_lg(),
                    )
                    .child(peca(208.0, 82.0, 8.0, 28.0, 4.0, ACENTO))
                    .child(
                        div()
                            .absolute()
                            .left(px(207.0))
                            .top(px(123.0))
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded_full()
                            .bg(rgb(ACENTO_CLARO)),
                    );
                let _ = PECA;
            }
        }
        desenho
    }

    /// Tela da família semana 1, igual à prévia aprovada:
    /// palco com desenho fiel, nome, selo catalogado e bateria
    /// quando houver leitura; painel do aparelho; capacidades
    /// catalogadas por modelo sem controle fingido; programa
    /// oficial da marca para controle e firmware.
    fn tela_semana1(&self, familia: Familia, cx: &mut Context<Self>) -> gpui::Div {
        let mut tela = div().flex().flex_col().gap(px(12.0)).w_full();
        tela = tela.child(nota(t(
            "Suporte catalogado, não testado em aparelho real: reconhecimento por USB e leitura primeiro. Escrita só onde houver prova com leitura de volta; sem essa prova, o controle fica no programa oficial da marca.",
        )));
        let Some(a) = self.s1.da_familia(familia).cloned() else {
            tela = tela.child(
                cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(titulo_cartao(t("Nenhum aparelho encontrado")))
                    .child(texto(
                        t("Conecte o aparelho por USB e leia de novo. Sem aparelho conectado, ele some do menu."),
                        12.5,
                        SUAVE,
                    ))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(t("Ler de novo"), true)
                                .id("s1-ler-vazio")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    let _ = app.s1_cmd_tx.send(headset::Command::Refresh);
                                    cx.notify();
                                })),
                        ),
                    ),
            );
            return tela;
        };

        let selo: String = if a.generico {
            t("Genérico pelo uso padrão HID · catalogado, não testado").into()
        } else {
            match familia {
                Familia::Headset => t("Catalogado, não testado · receptor ou cabo USB").into(),
                Familia::Webcam => {
                    t("Catalogado, não testado · UVC pelo Windows, sem SDK da marca").into()
                }
                Familia::Microfone => t("Catalogado, não testado · USB Audio pelo Windows").into(),
                Familia::Powerplay => {
                    t("Catalogado, não testado · mousepad com carga, sem promessa sem fonte").into()
                }
            }
        };
        let mut palco = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(self.desenho_semana1(familia))
            .child(texto_forte(a.nome.clone(), 16.0, TEXTO))
            .child(texto(selo, 12.0, SUAVE));
        if familia == Familia::Headset {
            let bateria = self.headset_battery();
            palco = palco
                .child(barra_rel(
                    bateria.map(|(b, _)| b as f32 / 100.0).unwrap_or(0.0),
                    7.0,
                ))
                .child(texto(self.headset_battery_text(), 12.5, SUAVE));
        }

        let mut painel = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Aparelho")))
            .child(item_linha(t("Modelo"), a.nome.clone()));
        if !a.marca.is_empty() {
            painel = painel.child(item_linha(t("Marca"), a.marca.clone()));
        }
        painel = painel
            .child(item_linha("USB", format!("{:04X}:{:04X}", a.vid, a.pid)))
            .child(item_linha(t("Coleções HID"), a.colecoes.to_string()));
        if !a.produto.is_empty() && a.produto != a.nome {
            painel = painel.child(item_linha(t("Produto declarado"), a.produto.clone()));
        }
        if familia == Familia::Headset {
            painel = painel.child(item_linha(t("Bateria"), self.headset_battery_text()));
            if self.logi_eh_semana1() && self.logi.connected {
                painel = painel
                    .child(item_linha(t("Conexão"), self.logi_transport_label()))
                    .child(item_linha(
                        t("Protocolo"),
                        match self.logi.protocol {
                            Some((maior, menor)) => format!("HID++ {maior}.{menor}"),
                            None => t("sem leitura").into(),
                        },
                    ));
            }
        }
        if a.outros > 0 {
            painel = painel.child(item_linha(
                t("Outros da mesma família enumerados"),
                a.outros.to_string(),
            ));
        }
        tela = tela.child(grade2(palco, painel));

        // Capacidades e limites por família, sem controle fingido.
        let mut cartao_caps = cartao().p(px(17.0)).flex().flex_col().gap(px(9.0));
        match familia {
            Familia::Headset => {
                cartao_caps = cartao_caps.child(titulo_cartao(t("Áudio do headset")));
                let declarado = |id: u16| {
                    self.logi_eh_semana1() && self.logi.features.iter().any(|f| f.id == id)
                };
                let linhas: [(u16, &'static str, Option<u16>); 7] = [
                    (headset::cap::SIDETONE, "Sidetone", Some(0x8300)),
                    (headset::cap::CHATMIX, "ChatMix", None),
                    (headset::cap::EQ, "Equalizador", Some(0x8310)),
                    (headset::cap::LED, "LED", None),
                    (headset::cap::TEMPO_OCIOSO, "Tempo ocioso", None),
                    (headset::cap::MICROFONE, "Microfone", None),
                    (headset::cap::VOZ, "Avisos de voz", None),
                ];
                let mut alguma = false;
                for (bit, rotulo, feature) in linhas {
                    let catalogada = a.caps & bit != 0;
                    let declarada = feature.map(declarado).unwrap_or(false);
                    if catalogada || declarada {
                        alguma = true;
                        cartao_caps = cartao_caps.child(item_linha(
                            t(rotulo),
                            if declarada {
                                t("declarado pelo aparelho via HID++, sem controle nesta versão")
                            } else {
                                t("catalogado neste modelo, sem controle nesta versão")
                            },
                        ));
                    }
                }
                if !alguma {
                    cartao_caps = cartao_caps.child(texto(
                        if a.generico {
                            t("Headset genérico fora do catálogo por modelo: sem capacidade catalogada, nada é prometido. O áudio segue pelo Windows.")
                        } else {
                            t("Nenhuma capacidade de áudio catalogada neste modelo além do reconhecimento.")
                        },
                        12.5,
                        SUAVE,
                    ));
                }
                cartao_caps = cartao_caps.child(texto(
                    t("Sidetone, ChatMix, equalizador, LED e tempo ocioso só entram com prova por modelo e leitura de volta. Programa oficial aberto pode desfazer ajuste feito por fora em parte dos modelos."),
                    12.0,
                    SUAVE,
                ));
            }
            Familia::Webcam => {
                cartao_caps = cartao_caps
                    .child(titulo_cartao(t("Imagem")))
                    .child(item_linha(
                        t("Imagem"),
                        t("exposição, foco e balanço de branco pelo UVC"),
                    ))
                    .child(item_linha(
                        t("Zoom e enquadramento"),
                        t("só onde o UVC expuser"),
                    ))
                    .child(texto(
                        t("Reconhecimento e desenho nesta versão. O ajuste fino UVC pelo Windows entra na semana própria da webcam, sem SDK da marca."),
                        12.0,
                        SUAVE,
                    ));
            }
            Familia::Microfone => {
                cartao_caps = cartao_caps
                    .child(titulo_cartao(t("Microfone")))
                    .child(item_linha(
                        t("Ganho e mudo"),
                        t("padrão USB Audio do Windows"),
                    ))
                    .child(item_linha(
                        t("Padrão de captação"),
                        t("só se o aparelho expuser"),
                    ))
                    .child(texto(
                        t("Reconhecimento e desenho nesta versão. Ganho e mudo pelo Windows entram na semana própria dos microfones; padrão de captação segue no botão físico ou no programa oficial."),
                        12.0,
                        SUAVE,
                    ));
            }
            Familia::Powerplay => {
                cartao_caps = cartao_caps
                    .child(titulo_cartao("Powerplay"))
                    .child(item_linha(
                        t("Estado"),
                        t("reconhecimento por USB, carga sem leitura provada nesta versão"),
                    ))
                    .child(item_linha(
                        t("Firmware"),
                        t("programa oficial da Logitech"),
                    ))
                    .child(texto(
                        t("Sem fonte aberta forte para comando próprio do Powerplay nesta rodada: nada de comando chutado, e a tela diz catalogado."),
                        12.0,
                        SUAVE,
                    ));
            }
        }
        tela = tela.child(cartao_caps);

        let diagnostico = a.diagnostic.clone();
        let oficial = a.oficial;
        let mut botoes = div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(
                botao(t("Ler de novo"), true)
                    .id("s1-ler")
                    .on_click(cx.listener(|app, _, _, cx| {
                        let _ = app.s1_cmd_tx.send(headset::Command::Refresh);
                        let _ = app.logi_cmd_tx.send(logitech::Command::Refresh);
                        cx.notify();
                    })),
            )
            .child(
                botao(t("Copiar diagnóstico"), false)
                    .id("s1-diagnostico")
                    .on_click(cx.listener(move |app, _, _, cx| {
                        if let Ok(mut clip) = arboard::Clipboard::new() {
                            let _ = clip.set_text(diagnostico.clone());
                            app.notice = Some((
                                Some(match familia {
                                    Familia::Headset => Device::Headset,
                                    Familia::Webcam => Device::Webcam,
                                    Familia::Microfone => Device::Microfone,
                                    Familia::Powerplay => Device::Powerplay,
                                }),
                                true,
                                t("Diagnóstico copiado.").into(),
                            ));
                        }
                        cx.notify();
                    })),
            );
        if !oficial.is_empty() {
            botoes = botoes.child(
                botao(t("Programa oficial da marca"), false)
                    .id("s1-oficial")
                    .on_click(move |_, _, _| open_url(oficial)),
            );
        }
        tela.child(botoes)
    }

    /// Desenho fiel por modelo Sony, 320x220 como na prévia da
    /// semana 2: DualSense branco e preto com lightbar lateral,
    /// Edge preto com Fn e pás, DualShock 4 com lightbar
    /// superior e furos de alto-falante. Sem copiar arte oficial.
    fn desenho_sony(&self, modelo: sony::Modelo) -> gpui::Div {
        let peca = |x: f32, y: f32, w: f32, h: f32, raio: f32, cor: u32| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .rounded(px(raio))
                .bg(rgb(cor))
                .border_1()
                .border_color(rgb(0x3a4f68))
        };
        let circulo = |x: f32, y: f32, d: f32, cor: u32| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(d))
                .h(px(d))
                .rounded_full()
                .bg(rgb(cor))
                .border_1()
                .border_color(rgb(0x3a4f68))
        };
        let lightbar_cor = self
            .sony
            .lightbar
            .map(|[r, g, b]| cor_rgb((r, g, b)))
            .unwrap_or(0x4da3ff);
        let corpo = match modelo {
            sony::Modelo::DualSense => 0xe8ecf4,
            sony::Modelo::DualSenseEdge => 0x14181f,
            _ => 0x1d2531,
        };
        let mut desenho = div()
            .relative()
            .w(px(320.0))
            .h(px(220.0))
            .flex_shrink_0()
            // Corpo e empunhaduras.
            .child(peca(28.0, 52.0, 264.0, 96.0, 42.0, corpo))
            .child(peca(34.0, 118.0, 62.0, 76.0, 26.0, corpo))
            .child(peca(224.0, 118.0, 62.0, 76.0, 26.0, corpo))
            // Centro preto e touchpad.
            .child(peca(98.0, 58.0, 124.0, 92.0, 18.0, 0x14181f))
            .child(peca(118.0, 66.0, 84.0, 36.0, 8.0, 0x1d2531))
            // Analógicos simétricos.
            .child(circulo(109.0, 123.0, 34.0, 0x1d2531))
            .child(circulo(177.0, 123.0, 34.0, 0x1d2531))
            // Direcional em cruz.
            .child(peca(72.0, 82.0, 12.0, 34.0, 3.0, 0x24344a))
            .child(peca(61.0, 93.0, 34.0, 12.0, 3.0, 0x24344a))
            // Botões de face com as cores dos símbolos.
            .child(circulo(243.0, 75.0, 18.0, 0x0b1524))
            .child(circulo(261.0, 93.0, 18.0, 0x0b1524))
            .child(circulo(243.0, 111.0, 18.0, 0x0b1524))
            .child(circulo(225.0, 93.0, 18.0, 0x0b1524))
            .child(circulo(249.0, 81.0, 6.0, 0x35e0b0))
            .child(circulo(267.0, 99.0, 6.0, 0xff5c5c))
            .child(circulo(249.0, 117.0, 6.0, 0x4da3ff))
            .child(circulo(231.0, 99.0, 6.0, 0xf472b6))
            // Botão PS.
            .child(circulo(153.0, 118.0, 14.0, 0x24344a));
        if modelo.dualsense() {
            // Lightbar lateral dos dois lados do touchpad.
            desenho = desenho
                .child(peca(112.0, 62.0, 4.0, 44.0, 2.0, lightbar_cor))
                .child(peca(204.0, 62.0, 4.0, 44.0, 2.0, lightbar_cor));
        } else {
            // Lightbar superior do DualShock 4 e furos de
            // alto-falante abaixo do botão PS.
            desenho = desenho.child(peca(122.0, 40.0, 76.0, 7.0, 3.0, lightbar_cor));
            for x in [146.0, 154.0, 162.0, 170.0] {
                desenho = desenho.child(circulo(x, 138.0, 4.0, 0x3a4f68));
            }
        }
        if modelo.edge() {
            // Fn e pás traseiras do Edge.
            desenho = desenho
                .child(peca(104.0, 164.0, 26.0, 10.0, 5.0, 0x24344a))
                .child(peca(190.0, 164.0, 26.0, 10.0, 5.0, 0x24344a))
                .child(
                    texto("Fn", 9.0, SUAVE)
                        .absolute()
                        .left(px(110.0))
                        .top(px(150.0)),
                )
                .child(
                    texto("Fn", 9.0, SUAVE)
                        .absolute()
                        .left(px(196.0))
                        .top(px(150.0)),
                );
        }
        desenho
    }

    /// Tela Sony idêntica à prévia da semana 2 gerada nesta
    /// rodada, ainda aguardando aprovação: nota catalogado,
    /// palco com desenho fiel, painel do aparelho, bateria e
    /// previsão, teste ao vivo, controles sem leitura de volta
    /// e firmware oficial. A aprovação da prévia pelo usuário
    /// ainda é o passo que falta antes de ele testar.
    fn tela_sony(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut tela = div().flex().flex_col().gap(px(12.0)).w_full();
        tela = tela.child(nota(t(
            "Catalogado, não testado: nenhum controle Sony passou por aparelho real nesta rodada. Lightbar e gatilho adaptativo alteram o estado do controle sem leitura de volta e o Perin não restaura o anterior. Firmware sempre pelo programa oficial PlayStation Accessories.",
        )));
        let Some(modelo) = self.sony.modelo.filter(|_| self.sony.connected) else {
            tela = tela.child(
                cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(titulo_cartao(t("Nenhum aparelho encontrado")))
                    .child(texto(
                        t("Conecte o DualSense, o Edge ou o DualShock 4 por USB ou Bluetooth e leia de novo. Sem aparelho conectado, ele some do menu."),
                        12.5,
                        SUAVE,
                    ))
                    .child(
                        div().flex().flex_wrap().gap(px(8.0)).child(
                            botao(t("Ler de novo"), true)
                                .id("sony-ler-vazio")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    let _ = app.sony_cmd_tx.send(sony::Command::Refresh);
                                    cx.notify();
                                })),
                        ),
                    ),
            );
            return tela;
        };

        let transporte = match self.sony.transporte {
            sony::Transporte::Usb => t("USB"),
            sony::Transporte::Bluetooth => t("Bluetooth"),
            sony::Transporte::Nenhum => t("sem ligação"),
        };
        let bateria_texto = match (self.sony.bateria, self.sony.bateria_estado) {
            (Some(b), _) if self.sony.carregando => tf("{}% · carregando", &[&b.to_string()]),
            (Some(b), sony::BateriaEstado::Completa) => {
                tf("{}% · carga completa", &[&b.to_string()])
            }
            (Some(b), _) => format!("{b}%"),
            (None, sony::BateriaEstado::Erro) => {
                t("erro de bateria dito pelo aparelho, sem percentual").into()
            }
            (None, _) => t("sem leitura de bateria ainda").into(),
        };
        let palco = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(self.desenho_sony(modelo))
            .child(texto_forte(modelo.nome(), 16.0, TEXTO))
            .child(texto(
                tf(
                    "Catalogado, não testado · {} · bateria do controle",
                    &[transporte],
                ),
                12.0,
                SUAVE,
            ))
            .child(barra_rel(
                self.sony.bateria.unwrap_or(0) as f32 / 100.0,
                7.0,
            ))
            .child(texto(bateria_texto.clone(), 12.5, SUAVE));
        let mut painel = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Aparelho")))
            .child(item_linha(t("Modelo"), modelo.nome()))
            .child(item_linha(t("Conexão"), transporte))
            .child(item_linha(t("Bateria"), bateria_texto));
        if !self.sony.produto.is_empty() {
            painel = painel.child(item_linha(
                t("Produto declarado"),
                self.sony.produto.clone(),
            ));
        }
        if self.sony.outros_enumerados > 0 {
            painel = painel.child(item_linha(
                t("Outros enumerados"),
                self.sony.outros_enumerados.to_string(),
            ));
        }
        tela = tela.child(grade2(palco, painel));

        // Bateria e previsão aprendida do histórico próprio.
        let mut cartao_bateria = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Bateria e previsão")));
        cartao_bateria = match self.sony.bateria {
            Some(b) => cartao_bateria
                .child(item_linha(t("Agora"), format!("{b}%")))
                .child(item_linha(t("Previsão"), self.sony_forecast(b))),
            None => cartao_bateria.child(texto(
                t("Sem percentual lido ainda: previsão só com leitura real, nunca fator fixo fingindo leitura."),
                12.5,
                SUAVE,
            )),
        };
        tela = tela.child(cartao_bateria);

        // Teste ao vivo: botões acendendo, analógicos, gatilhos,
        // touchpad e sensores, igual à prévia.
        let pad = self.sony.pad.unwrap_or_default();
        let mut botoes = linha_chips();
        let lista_botoes: [(u32, &'static str); 18] = [
            (sony::BTN_TRIANGULO, "Triângulo"),
            (sony::BTN_CIRCULO, "Círculo"),
            (sony::BTN_CRUZ, "Cruz"),
            (sony::BTN_QUADRADO, "Quadrado"),
            (sony::BTN_L1, "L1"),
            (sony::BTN_R1, "R1"),
            (sony::BTN_L2, "L2"),
            (sony::BTN_R2, "R2"),
            (
                sony::BTN_CRIAR,
                if modelo.dualsense() { "Criar" } else { "Share" },
            ),
            (sony::BTN_OPCOES, "Opções"),
            (sony::BTN_L3, "L3"),
            (sony::BTN_R3, "R3"),
            (sony::BTN_PS, "PS"),
            (sony::BTN_TOUCHPAD, "Touchpad"),
            (sony::BTN_MUDO, "Mudo"),
            (sony::BTN_FN_ESQ, "Fn esquerdo"),
            (sony::BTN_FN_DIR, "Fn direito"),
            (sony::BTN_PA_ESQ, "Pá esquerda"),
        ];
        for (indice, (bit, nome)) in lista_botoes.iter().enumerate() {
            if !modelo.dualsense() && *bit == sony::BTN_MUDO {
                continue;
            }
            if !modelo.edge()
                && matches!(*bit, sony::BTN_FN_ESQ | sony::BTN_FN_DIR | sony::BTN_PA_ESQ)
            {
                continue;
            }
            botoes = botoes.child(chip(t(nome), pad.pressionado(*bit)).id(("sony-botao", indice)));
        }
        if modelo.edge() {
            botoes = botoes.child(
                chip(t("Pá direita"), pad.pressionado(sony::BTN_PA_DIR)).id("sony-botao-pa-dir"),
            );
        }
        let direcional = match pad.chapeu {
            0 => "↑",
            1 => "↗",
            2 => "→",
            3 => "↘",
            4 => "↓",
            5 => "↙",
            6 => "←",
            7 => "↖",
            _ => "·",
        };
        let toque_texto = if pad.toque0.ativo {
            tf(
                "toque em {} por {}",
                &[&pad.toque0.x.to_string(), &pad.toque0.y.to_string()],
            )
        } else {
            t("sem toque").into()
        };
        tela = tela.child(
            cartao()
                .p(px(17.0))
                .flex()
                .flex_col()
                .gap(px(9.0))
                .child(titulo_cartao(t("Teste ao vivo")))
                .child(botoes)
                .child(item_linha(t("Direcional"), direcional.to_string()))
                .child(item_linha(
                    t("Analógicos"),
                    format!("E {} {} · D {} {}", pad.lx, pad.ly, pad.rx, pad.ry),
                ))
                .child(item_linha(
                    t("Gatilhos"),
                    format!("L2 {} · R2 {}", pad.l2, pad.r2),
                ))
                .child(item_linha("Touchpad", toque_texto))
                .child(item_linha(
                    t("Giroscópio"),
                    format!(
                        "{} {} {}",
                        pad.giroscopio[0], pad.giroscopio[1], pad.giroscopio[2]
                    ),
                ))
                .child(item_linha(
                    t("Acelerômetro"),
                    format!(
                        "{} {} {}",
                        pad.acelerometro[0], pad.acelerometro[1], pad.acelerometro[2]
                    ),
                )),
        );

        // Controles sem leitura de volta, ditos na tela.
        let mut controles = cartao()
            .p(px(17.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(titulo_cartao(t("Controles do aparelho")))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        botao(t("Testar vibração"), true)
                            .id("sony-vibrar")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let _ = app.sony_cmd_tx.send(sony::Command::RumbleStart);
                                cx.notify();
                            })),
                    )
                    .child(
                        botao(t("Parar"), false)
                            .id("sony-parar")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let _ = app.sony_cmd_tx.send(sony::Command::RumbleStop);
                                cx.notify();
                            })),
                    ),
            )
            .child(texto(
                t("Vibração curta de teste, com parada automática garantida na própria thread, mesmo fechando a tela."),
                12.0,
                SUAVE,
            ))
            .child(item_linha(t("Lightbar"), t("cores e apagar")));
        let mut cores = linha_chips();
        for (indice, (nome, cor)) in [
            ("Azul", [0u8, 80, 255]),
            ("Verde", [0, 220, 120]),
            ("Vermelho", [255, 40, 40]),
            ("Roxo", [160, 60, 255]),
        ]
        .into_iter()
        .enumerate()
        {
            cores = cores.child(
                chip(t(nome), self.sony.lightbar == Some(cor))
                    .id(("sony-cor", indice))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        let _ = app.sony_cmd_tx.send(sony::Command::Lightbar(Some(cor)));
                        cx.notify();
                    })),
            );
        }
        cores = cores.child(
            chip(t("Apagar"), self.sony.lightbar.is_none())
                .id("sony-cor-apagar")
                .on_click(cx.listener(|app, _, _, cx| {
                    let _ = app.sony_cmd_tx.send(sony::Command::Lightbar(None));
                    cx.notify();
                })),
        );
        controles = controles.child(cores);
        if modelo.dualsense() {
            let mut gatilhos = linha_chips();
            for (indice, (nome, efeito)) in [
                (
                    "Resistência",
                    sony::EfeitoGatilho::Resistencia {
                        posicao: 2,
                        forca: 6,
                    },
                ),
                (
                    "Arma",
                    sony::EfeitoGatilho::Arma {
                        inicio: 3,
                        fim: 7,
                        forca: 8,
                    },
                ),
                (
                    "Vibração",
                    sony::EfeitoGatilho::Vibracao {
                        posicao: 2,
                        forca: 6,
                        frequencia: 30,
                    },
                ),
                ("Liberar", sony::EfeitoGatilho::Liberado),
            ]
            .into_iter()
            .enumerate()
            {
                gatilhos = gatilhos.child(
                    chip(t(nome), self.sony.gatilho == efeito)
                        .id(("sony-gatilho", indice))
                        .on_click(cx.listener(move |app, _, _, cx| {
                            let _ = app.sony_cmd_tx.send(sony::Command::Gatilho(efeito));
                            cx.notify();
                        })),
                );
            }
            controles = controles
                .child(item_linha(
                    t("Gatilhos adaptativos"),
                    t("só DualSense e Edge"),
                ))
                .child(gatilhos);
        }
        controles = controles.child(texto(
            t("Sem leitura de volta: lightbar e gatilho alteram o estado do controle e o Perin não restaura o anterior. Apagar e liberar voltam ao repouso."),
            12.0,
            SUAVE,
        ));
        tela = tela.child(controles);

        let diagnostico = self.sony.diagnostic.clone();
        tela.child(
            cartao()
                .p(px(17.0))
                .flex()
                .flex_col()
                .gap(px(9.0))
                .child(titulo_cartao(t("Firmware e diagnóstico")))
                .child(texto(
                    t("Firmware só pelo PlayStation Accessories oficial. O Perin nunca grava firmware."),
                    12.5,
                    SUAVE,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            botao(t("Ler de novo"), true)
                                .id("sony-ler")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    let _ = app.sony_cmd_tx.send(sony::Command::Refresh);
                                    cx.notify();
                                })),
                        )
                        .child(
                            botao(t("Copiar diagnóstico"), false)
                                .id("sony-diagnostico")
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    if let Ok(mut clip) = arboard::Clipboard::new() {
                                        let _ = clip.set_text(diagnostico.clone());
                                        app.notice = Some((
                                            Some(Device::Sony),
                                            true,
                                            t("Diagnóstico copiado.").into(),
                                        ));
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            botao(t("Programa oficial"), false)
                                .id("sony-oficial")
                                .on_click(|_, _, _| open_url(sony::URL_OFICIAL)),
                        ),
                ),
        )
    }

    fn linha_plana(rotulo: impl Into<String>, valor: impl Into<String>) -> gpui::Div {
        div()
            .w_full()
            .flex()
            .justify_between()
            .gap(px(12.0))
            .py(px(10.0))
            .border_b_1()
            .border_color(rgb(BORDA))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(texto(rotulo, 12.5, TEXTO)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .justify_end()
                    .child(texto(valor, 12.5, SUAVE).text_right()),
            )
    }

    /// Teste ao vivo na aba própria, com X visível para fechar e
    /// voltar à aba Controle, regra de todo painel. Botões
    /// acendem, analógicos e gatilhos com valor e barra, e o
    /// desenho na aba Controle acende junto com a mesma leitura.
    /// Vibração de teste só pelo receptor XInput, a pedido, com
    /// parada automática; no modo D ela entra depois da prova no
    /// aparelho real.
    fn teste_controle(&self, cx: &mut Context<Self>) -> gpui::Div {
        let pad = self.ctrl.pad.unwrap_or_default();
        let mut botoes = linha_chips();
        for (indice, (bit, nome)) in controller::BUTTONS.iter().enumerate() {
            botoes = botoes.child(chip(*nome, pad.pressed(*bit)).id(("teste-botao", indice)));
        }
        let direcional = match pad.hat {
            0 => "↑",
            1 => "↗",
            2 => "→",
            3 => "↘",
            4 => "↓",
            5 => "↙",
            6 => "←",
            7 => "↖",
            _ => "·",
        };
        let eixo = |rotulo: &'static str, valor: i16| {
            let percentual = (valor as f32 / 327.67).round() as i32;
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(px(10.0))
                        .child(texto(rotulo, 12.5, SUAVE))
                        .child(texto_linha_forte(format!("{percentual}%"), 12.5, TEXTO)),
                )
                .child(barra_rel((valor as f32 + 32768.0) / 65535.0, 7.0))
        };
        let gatilho = |rotulo: &'static str, valor: u8| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(px(10.0))
                        .child(texto(rotulo, 12.5, SUAVE))
                        .child(texto_linha_forte(format!("{valor}"), 12.5, TEXTO)),
                )
                .child(barra_rel(valor as f32 / 255.0, 7.0))
        };
        let pelo_receptor = self.ctrl.transport == CtrlTransport::Receptor;
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(
                div()
                    .w_full()
                    .flex()
                    .justify_between()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(texto_forte(t("Teste ao vivo"), 19.0, TEXTO))
                            .child(texto(
                                t("Aperte os botões e mova analógicos e gatilhos. Só leitura, nada é gravado no controle."),
                                12.5,
                                SUAVE,
                            )),
                    )
                    .child(
                        botao("×", false)
                            .id("fechar-teste-controle")
                            .tooltip(|_window, cx| {
                                cx.new(|_| Dica(t("Fechar").into())).into()
                            })
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.ctrl_tab = CtrlTab::Controle;
                                app.ctrl_rumble_until = None;
                                let _ = app
                                    .ctrl_cmd_tx
                                    .send(controller::Command::RumbleStop);
                                cx.notify();
                            })),
                    ),
            )
            .child(botoes)
            .child(grade2(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .w_full()
                    .child(Self::linha_plana(t("Direcional"), direcional))
                    .child(eixo(t("Analógico esquerdo, horizontal"), pad.lx))
                    .child(eixo(t("Analógico esquerdo, vertical"), pad.ly)),
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .w_full()
                    .child(gatilho("L2", pad.l2))
                    .child(gatilho("R2", pad.r2))
                    .child(eixo(t("Analógico direito, horizontal"), pad.rx))
                    .child(eixo(t("Analógico direito, vertical"), pad.ry)),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .children(pelo_receptor.then(|| {
                        botao(t("Testar vibração"), true)
                            .id("testar-vibracao")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let _ = app
                                    .ctrl_cmd_tx
                                    .send(controller::Command::RumbleStart);
                                app.ctrl_rumble_until =
                                    Some(Instant::now() + Duration::from_millis(800));
                                app.notice = Some((
                                    Some(Device::Controller),
                                    true,
                                    t("Vibrando por menos de um segundo.").into(),
                                ));
                                cx.notify();
                            }))
                    }))
                    .children((!pelo_receptor).then(|| {
                        texto(
                            t("Vibração de teste pelo receptor 2,4 GHz. No modo D ela entra depois da prova no aparelho real."),
                            12.5,
                            SUAVE,
                        )
                    })),
            )
    }

    /// Ajustes do controle na aba própria: dock, bandeja e
    /// programa oficial, como na prévia aprovada.
    fn ajustes_controle(&self, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .w(px(460.0))
            .max_w_full()
            .child(texto_forte(t("Ajustes"), 19.0, TEXTO))
            .child(texto(t("Dock, bandeja e programa oficial."), 12.5, SUAVE))
            .child(self.linha_opcao(
                cx,
                t("Uso o controle com dock"),
                t("ligado, sem previsão; desligado, previsão aprendida"),
                self.settings.controller_use_dock,
                "op-dock-aba",
                |app, v| {
                    app.settings.controller_use_dock = v;
                    let mut notice = None;
                    app.settings.save_or_notice(&mut notice);
                    if notice.is_some() {
                        app.notice = notice;
                    }
                },
            ))
            .child(Self::linha_plana(t("Ícone na bandeja"), "8BitDo Pro 3"))
            .child(Self::linha_plana(
                t("Firmware e perfis"),
                t("Ultimate Software V2 oficial"),
            ))
            .child(
                div().flex().flex_wrap().gap(px(8.0)).pt(px(10.0)).child(
                    botao(t("Abrir o Ultimate Software V2"), false)
                        .id("ultimate-software-v2-ajustes")
                        .on_click(|_, _, _| open_url(ULTIMATE_SOFTWARE_V2)),
                ),
            )
    }

    /// Tela final do Pro 3 idêntica à prévia aprovada, medida
    /// por medida: abas no topo com pílula, corpo com respiro
    /// 18 por 22, palco em grade de painel 250 e desenho à
    /// direita com vão 20, bateria embaixo do desenho e barra
    /// de baixo fixa com respiro 13 por 22. O que muda da prévia
    /// é só o dado, exemplo virando leitura real, e a paleta
    /// harmonizada com o tema do Perin na 2.3.1.
    fn tela_controle(&self, cx: &mut Context<Self>, pill: &'static str, ligado: bool) -> gpui::Div {
        let conectado = self.ctrl.connected;
        let no_dock = self.ctrl.transport == CtrlTransport::Dock || self.ctrl.charging;
        let bateria_grande = match self.ctrl.battery {
            Some(b) => format!("{b}%"),
            None => "--".into(),
        };
        let modo_texto = match self.ctrl.transport {
            CtrlTransport::CaboD => t("D, DInput pelo cabo"),
            CtrlTransport::BluetoothD => t("D, DInput por Bluetooth"),
            CtrlTransport::ModoD => t("D, DInput"),
            CtrlTransport::Receptor => t("X, XInput pelo receptor"),
            CtrlTransport::Dock => t("no dock, carregando"),
            CtrlTransport::SoTelemetria => t("telemetria, sem ativar"),
            CtrlTransport::None => t("sem leitura"),
        };
        let produto = if self.ctrl.product.is_empty() {
            t("sem leitura").into()
        } else {
            self.ctrl.product.clone()
        };
        let indice_xinput = match self.ctrl.xinput_index {
            Some(indice) => format!("{}", indice + 1),
            None => t("sem leitura").into(),
        };
        let bateria_fracao = match self.ctrl.battery {
            Some(b) => b as f32 / 100.0,
            None => match self.ctrl.coarse_battery {
                Some(CoarseBattery::Vazia) => 0.05,
                Some(CoarseBattery::Baixa) => 0.25,
                Some(CoarseBattery::Media) => 0.5,
                Some(CoarseBattery::Cheia) => 0.9,
                Some(CoarseBattery::ComFio) => 1.0,
                _ => 0.0,
            },
        };
        let legenda = if no_dock && self.ctrl.charging {
            t("No dock, carregando.")
        } else if conectado {
            t("Fora do dock.")
        } else {
            t("Não encontrado")
        };
        let quem_estado = if no_dock {
            t("no dock · fase 1, só leitura").into()
        } else if conectado {
            tf("{} · fase 1, só leitura", &[self.ctrl_transport_label()])
        } else {
            t("sem ligação").into()
        };
        let pelo_receptor = self.ctrl.transport == CtrlTransport::Receptor;
        let dock_ligado = self.settings.controller_use_dock;

        // Painel esquerdo de 250, como na prévia: título, sub,
        // bateria com trilho e botão redondo na ponta, linhas
        // conexão, modo, aparelho e índice, uso com dock.
        let painel = div()
            .w(px(250.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(texto_forte("8BitDo Pro 3", 19.0, TEXTO))
            .child(
                texto(
                    t("Fase 1, só leitura. Firmware e perfis só pelo programa oficial."),
                    12.5,
                    SUAVE,
                )
                .pt(px(4.0))
                .pb(px(16.0)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pb(px(18.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .justify_between()
                            .items_center()
                            .gap(px(10.0))
                            .pb(px(7.0))
                            .child(texto(t("Bateria"), 12.5, 0xc6cdd9))
                            .child(texto_linha_forte(bateria_grande, 12.5, TEXTO)),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(6.0))
                            .rounded_full()
                            .bg(rgb(0x1e2a33))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(0.0))
                                    .top(px(0.0))
                                    .w(relative(bateria_fracao.clamp(0.0, 1.0)))
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(rgb(ACENTO)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px((250.0 * bateria_fracao.clamp(0.0, 1.0) - 7.0)
                                        .clamp(0.0, 235.0)))
                                    .top(px(-4.5))
                                    .w(px(15.0))
                                    .h(px(15.0))
                                    .rounded_full()
                                    .bg(rgb(0xe8e9eb))
                                    .border_2()
                                    .border_color(rgb(ACENTO)),
                            ),
                    )
                    .child(texto(self.ctrl_battery_text(), 12.5, SUAVE).pt(px(8.0))),
            )
            .child(Self::linha_plana(t("Conexão"), self.ctrl_transport_label()))
            .child(Self::linha_plana(t("Modo"), modo_texto))
            .child(Self::linha_plana(t("Aparelho"), produto))
            .child(Self::linha_plana(t("Índice XInput"), indice_xinput))
            .child(
                div()
                    .w_full()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap(px(12.0))
                    .py(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(texto_forte(t("Uso com dock"), 13.0, TEXTO))
                            .child(
                                texto(t("ligado, sem previsão de bateria"), 11.5, SUAVE)
                                    .pt(px(2.0)),
                            ),
                    )
                    .child(
                        div()
                            .id("op-dock-painel")
                            .w(px(44.0))
                            .h(px(25.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(rgb(if dock_ligado { ACENTO } else { 0x2a3444 }))
                            .child(
                                div()
                                    .relative()
                                    .left(px(if dock_ligado { 22.0 } else { 3.0 }))
                                    .top(px(3.0))
                                    .w(px(19.0))
                                    .h(px(19.0))
                                    .rounded_full()
                                    .bg(rgb(0xffffff)),
                            )
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.settings.controller_use_dock = !dock_ligado;
                                let mut notice = None;
                                app.settings.save_or_notice(&mut notice);
                                if notice.is_some() {
                                    app.notice = notice;
                                }
                                cx.notify();
                            })),
                    ),
            );

        let palco = div()
            .w_full()
            .flex()
            .items_start()
            .gap(px(20.0))
            .child(painel)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(self.desenho_pro3())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.0))
                            .pt(px(8.0))
                            .child(
                                div()
                                    .w(px(34.0))
                                    .h(px(16.0))
                                    .rounded(px(4.0))
                                    .border_2()
                                    .border_color(rgb(ACENTO_CLARO))
                                    .relative()
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(2.0))
                                            .top(px(2.0))
                                            .w(px(28.0 * bateria_fracao.clamp(0.0, 1.0)))
                                            .h(px(8.0))
                                            .rounded(px(2.0))
                                            .bg(rgb(ACENTO_CLARO)),
                                    ),
                            )
                            .child(texto(self.ctrl_battery_text(), 13.0, TEXTO)),
                    )
                    .child(texto(legenda, 12.0, SUAVE).pt(px(4.0))),
            );

        let conteudo = match self.ctrl_tab {
            CtrlTab::Controle => palco,
            CtrlTab::Teste => self.teste_controle(cx),
            CtrlTab::Ajustes => self.ajustes_controle(cx),
        };

        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .flex()
            .flex_col()
            .bg(degrade(160.0, CARTAO, 0x0b1524))
            .child(self.abas_controle(cx, pill, ligado))
            .child(
                div()
                    .id("conteudo-controle")
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px(px(22.0))
                    .py(px(18.0))
                    .children(
                        self.notice
                            .as_ref()
                            .filter(|(dono, _, _)| {
                                dono.is_none() || *dono == Some(Device::Controller)
                            })
                            .map(|(_, ok, texto_aviso)| {
                                div()
                                    .w_full()
                                    .rounded(px(12.0))
                                    .border_1()
                                    .border_color(rgb(if *ok { 0x1d5c4d } else { 0x6b5a1d }))
                                    .bg(rgb(if *ok { 0x0c2b26 } else { 0x2b240c }))
                                    .px(px(14.0))
                                    .py(px(10.0))
                                    .mb(px(14.0))
                                    .child(texto_forte(
                                        quebrar_tokens_longos(texto_aviso),
                                        13.0,
                                        if *ok { ACENTO_CLARO } else { AMARELO },
                                    ))
                            }),
                    )
                    .children((!conectado && !no_dock).then(|| {
                        div()
                            .w_full()
                            .rounded(px(12.0))
                            .border_1()
                            .border_color(rgb(0x5c4d1d))
                            .bg(rgb(0x241d0d))
                            .px(px(15.0))
                            .py(px(13.0))
                            .mb(px(14.0))
                            .child(texto(
                                t("Não achei o Pro 3. No Windows, use o receptor 2,4 GHz com a chave em X ou o cabo com a chave em D. A chave S é para Switch e Bluetooth no Windows não é caminho oficial do manual. Se ele estiver no dock, tire do dock ou aperte um botão para acordar."),
                                12.5,
                                0xffe1a8,
                            ))
                    }))
                    .child(conteudo),
            )
            .child(
                // Barra de baixo da prévia: aparelho à esquerda
                // com largura própria para o estado nunca quebrar
                // em coluna estreita, ações à direita.
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(22.0))
                    .py(px(13.0))
                    .border_t_1()
                    .border_color(rgb(BORDA))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(260.0))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.0))
                            .child(texto("🎮", 12.5, TEXTO))
                            .child(texto_forte("8BitDo Pro 3", 12.5, TEXTO))
                            .child(
                                texto(format!("· {quem_estado}"), 12.5, SUAVE)
                                    .flex_1()
                                    .min_w(px(170.0)),
                            ),
                    )
                    .children(pelo_receptor.then(|| {
                        botao_pro3(t("Testar vibração"), false)
                            .id("testar-vibracao-barra")
                            .on_click(cx.listener(|app, _, _, cx| {
                                let _ = app.ctrl_cmd_tx.send(controller::Command::RumbleStart);
                                app.ctrl_rumble_until =
                                    Some(Instant::now() + Duration::from_millis(800));
                                app.notice = Some((
                                    Some(Device::Controller),
                                    true,
                                    t("Vibrando por menos de um segundo.").into(),
                                ));
                                cx.notify();
                            }))
                    }))
                    .child(
                        botao_pro3("Ultimate Software V2", false)
                            .id("ultimate-software-v2-barra")
                            .on_click(|_, _, _| open_url(ULTIMATE_SOFTWARE_V2)),
                    )
                    .child(
                        botao_pro3(t("Teste ao vivo"), true)
                            .id("ir-teste-controle")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.ctrl_tab = CtrlTab::Teste;
                                cx.notify();
                            })),
                    ),
            )
    }
}

// ----------------------------------------------------------------
// Bandeja e janela no Windows, explícitos via Win32: fechar
// esconde de verdade com ShowWindow, sumindo da barra de
// tarefas, sem confiar só no framework. Visibilidade desejada
// com vigia: janela escondida na bandeja nunca ressuscita com
// mudança de tela, sessão ou monitor, padrão obrigatório em
// todo app GPUI dele depois do relato do Nightjar.
// ----------------------------------------------------------------
static CLOSE_TO_TRAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Ícone presente de verdade no shell, provado pelo retângulo.
/// Fechar só esconde com bandeja presente: sem ela, esconder
/// prendia o processo invisível, sem saída visível.
static BANDEJA_PRESENTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Estado explícito de visibilidade desejada, atualizado só por
/// mostrar_janela, fechar para a bandeja, início minimizado,
/// clique na bandeja e sinal da segunda abertura.
static VISIBILIDADE_DESEJADA: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
#[cfg(windows)]
static HWND_ATUAL: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static EVENTO_MOSTRAR: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
/// Janela nasceu escondida no início minimizado: a primeira
/// restauração centra no tamanho do layout, porque o GPUI ainda
/// não aplicou tamanho e posição dela.
#[cfg(windows)]
static NASCEU_ESCONDIDA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(windows)]
static PLACEMENT_PRONTO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Métricas da tela na última vigia, largura, altura e DPI:
/// mudança nelas com a janela escondida é o sair e voltar pelo
/// Nightjar, e a moldura do DWM é refeita na hora.
#[cfg(windows)]
static METRICAS_TELA: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Até quando a varredura de auxiliares roda com a janela
/// visível: só nos primeiros segundos, para nunca esconder o
/// seletor de arquivos nem outro diálogo aberto depois.
#[cfg(windows)]
static AUXILIARES_ATE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Tamanho lógico da área cliente, o tamanho do layout.
const JANELA_LARGURA: f32 = 1024.0;
const JANELA_ALTURA: f32 = 680.0;

/// Área cliente alvo em pixels físicos na escala da tela.
/// Função pura para testar sem janela.
fn tamanho_cliente_alvo(dpi: u32) -> (i32, i32) {
    let escala = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    (
        (JANELA_LARGURA * escala).round() as i32,
        (JANELA_ALTURA * escala).round() as i32,
    )
}

/// Correção da área cliente: devolve posição e tamanho novos da
/// janela inteira quando o cliente está fora do alvo por mais de
/// um pixel, e nada quando já está certo. Cliente menor corta
/// cartão na direita, cliente maior deixa faixa transparente
/// dentro da janela, a moldura fantasma de 1026 por 712.
/// Função pura para testar sem janela.
fn correcao_cliente(
    janela: [i32; 4],
    cliente: (i32, i32),
    dpi: u32,
) -> Option<(i32, i32, i32, i32)> {
    let (alvo_l, alvo_a) = tamanho_cliente_alvo(dpi);
    let dif_l = alvo_l - cliente.0;
    let dif_a = alvo_a - cliente.1;
    if dif_l.abs() <= 1 && dif_a.abs() <= 1 {
        return None;
    }
    Some((
        janela[0] - dif_l / 2,
        janela[1] - dif_a / 2,
        (janela[2] - janela[0]) + dif_l,
        (janela[3] - janela[1]) + dif_a,
    ))
}

/// Posição e tamanho para centrar a janela na tela com a área
/// cliente no alvo mais a moldura medida na janela real, barra
/// de título e bordas. Usar o tamanho do layout como tamanho da
/// janela encolhia o cliente e cortava o conteúdo. Função pura.
fn janela_centrada(tela: (i32, i32), dpi: u32, moldura: (i32, i32)) -> (i32, i32, i32, i32) {
    let (cliente_l, cliente_a) = tamanho_cliente_alvo(dpi);
    let largura = cliente_l + moldura.0.max(0);
    let altura = cliente_a + moldura.1.max(0);
    (
        ((tela.0 - largura) / 2).max(0),
        ((tela.1 - altura) / 2).max(0),
        largura,
        altura,
    )
}

/// Janela degenerada ou fora da tela depois de restaurar:
/// tamanho quase zero, posição de minimizada ou retângulo sem
/// interseção com a tela. Função pura para testar.
fn janela_fora_da_tela(rect: [i32; 4], tela: (i32, i32)) -> bool {
    rect[2] - rect[0] < 100
        || rect[3] - rect[1] < 100
        || rect[2] <= 0
        || rect[3] <= 0
        || rect[0] >= tela.0
        || rect[1] >= tela.1
}

/// Auxiliar que pode ficar visível: só o popup do menu da
/// bandeja e a janela dona do ícone, e só em tamanho de menu e
/// de dono de ícone. Exceção permanente por título saiu: janela
/// chamada Perin que não é a principal é auxiliar e some, e
/// moldura grande com classe de menu ou de bandeja também some.
/// Função pura para testar.
fn auxiliar_permitido(classe: &str, largura: i32, altura: i32) -> bool {
    match classe {
        // Diálogo do sistema, seletor de arquivos e caixa de
        // mensagem: nunca esconder, senão o programa parece
        // travado esperando um diálogo invisível.
        "#32770" => true,
        "#32768" => largura <= 512 && altura <= 512,
        "tray_icon_app" => largura <= 128 && altura <= 128,
        _ => false,
    }
}

/// Decisão pura da vigia de visibilidade: o que fazer com a
/// janela principal neste poll, a partir do desejado, do estado
/// real e das métricas da tela. Minimizar com fechar para a
/// bandeja ligado e ícone presente vira esconder de verdade,
/// que era a metade que faltava: minimizada, a janela seguia
/// desejada visível e a moldura transparente ficava na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AcaoJanela {
    Nada,
    Esconder,
    CorrigirCliente,
}

fn acao_janela(
    desejada: bool,
    visivel: bool,
    minimizada: bool,
    fechar_para_bandeja: bool,
    tem_bandeja: bool,
    metricas_mudaram: bool,
) -> AcaoJanela {
    if !desejada {
        if visivel || minimizada || metricas_mudaram {
            AcaoJanela::Esconder
        } else {
            AcaoJanela::Nada
        }
    } else if minimizada && fechar_para_bandeja && tem_bandeja {
        AcaoJanela::Esconder
    } else if visivel && !minimizada {
        AcaoJanela::CorrigirCliente
    } else {
        AcaoJanela::Nada
    }
}

pub(crate) fn visibilidade_desejada() -> bool {
    VISIBILIDADE_DESEJADA.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(windows)]
mod win {
    pub type Hwnd = isize;
    #[link(name = "user32")]
    extern "system" {
        pub fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        pub fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        pub fn SetWindowPos(
            hwnd: Hwnd,
            after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        pub fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, param: isize) -> i32;
        pub fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        pub fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        pub fn GetClassNameW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        pub fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        pub fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        pub fn IsWindow(hwnd: Hwnd) -> i32;
        pub fn IsWindowVisible(hwnd: Hwnd) -> i32;
        pub fn IsIconic(hwnd: Hwnd) -> i32;
        pub fn GetWindowRect(hwnd: Hwnd, rect: *mut [i32; 4]) -> i32;
        pub fn GetClientRect(hwnd: Hwnd, rect: *mut [i32; 4]) -> i32;
        pub fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        pub fn GetSystemMetrics(indice: i32) -> i32;
        pub fn BringWindowToTop(hwnd: Hwnd) -> i32;
        pub fn SetFocus(hwnd: Hwnd) -> Hwnd;
        pub fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    }
    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetCurrentProcessId() -> u32;
        pub fn GetCurrentPackageFullName(length: *mut u32, full_name: *mut u16) -> i32;
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        pub fn QueryFullProcessImageNameW(
            process: isize,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        pub fn CloseHandle(handle: isize) -> i32;
        pub fn CreateMutexW(attrs: *const u8, owner: i32, name: *const u16) -> isize;
        pub fn CreateEventW(
            attrs: *const u8,
            manual_reset: i32,
            initial_state: i32,
            name: *const u16,
        ) -> isize;
        pub fn SetEvent(handle: isize) -> i32;
        pub fn WaitForSingleObject(handle: isize, millis: u32) -> u32;
        pub fn GetLastError() -> u32;
        pub fn GlobalMemoryStatusEx(buffer: *mut u8) -> i32;
        pub fn GetDiskFreeSpaceExW(
            path: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
        pub fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        pub fn GetLocalTime(buffer: *mut u16);
    }
    #[link(name = "dwmapi")]
    extern "system" {
        pub fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const u8, size: u32) -> i32;
    }
    #[link(name = "advapi32")]
    extern "system" {
        pub fn RegCreateKeyExW(
            key: isize,
            subkey: *const u16,
            reserved: u32,
            class: *const u16,
            options: u32,
            access: u32,
            attrs: *const u8,
            result: *mut isize,
            disposition: *mut u32,
        ) -> i32;
        pub fn RegOpenKeyExW(
            key: isize,
            subkey: *const u16,
            options: u32,
            access: u32,
            result: *mut isize,
        ) -> i32;
        pub fn RegSetValueExW(
            key: isize,
            name: *const u16,
            reserved: u32,
            kind: u32,
            data: *const u8,
            size: u32,
        ) -> i32;
        pub fn RegQueryValueExW(
            key: isize,
            name: *const u16,
            reserved: *mut u32,
            kind: *mut u32,
            data: *mut u8,
            size: *mut u32,
        ) -> i32;
        pub fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
        pub fn RegEnumValueW(
            key: isize,
            index: u32,
            name: *mut u16,
            name_size: *mut u32,
            reserved: *mut u32,
            kind: *mut u32,
            data: *mut u8,
            data_size: *mut u32,
        ) -> i32;
        pub fn RegCloseKey(key: isize) -> i32;
    }
    #[link(name = "shell32")]
    extern "system" {
        pub fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Registro de abertura em %APPDATA%\Perin\abertura.log, com
/// reserva na pasta temporária: app sem console não pode fechar
/// em silêncio sem deixar rastro.
fn registrar_abertura(etapa: &str) {
    use std::io::Write;
    let principal = Settings::dir().join("abertura.log");
    let reserva = std::env::temp_dir().join("Perin-abertura.log");
    for caminho in [principal, reserva] {
        if let Some(dir) = caminho.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut arquivo) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&caminho)
        {
            let _ = writeln!(arquivo, "{} v{VERSION} {etapa}", now_secs());
            let _ = arquivo.flush();
            let _ = arquivo.sync_all();
            return;
        }
    }
}

/// Identidade própria do Perin no Windows: AUMID do processo e
/// registro com nome e ícone, para o toast mostrar Perin com
/// ícone e nunca Windows PowerShell. O atalho do instalador
/// carrega o mesmo AUMID, sincronizado com a frente instalador.
#[cfg(windows)]
fn registrar_aumid() {
    if instalado_pela_loja() {
        // Pacote da loja já tem identidade própria; registrar
        // outro AUMID no HKCU só criaria identidade duplicada.
        return;
    }
    unsafe {
        let app_id = wide(APP_ID);
        win::SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }
    let chave = format!("Software\\Classes\\AppUserModelId\\{APP_ID}");
    let _ = reg_set_string(&chave, "DisplayName", "Perin");
    if let Ok(exe) = std::env::current_exe() {
        let _ = reg_set_string(
            &chave,
            "IconResource",
            &format!("{},0", exe.to_string_lossy()),
        );
    }
}

#[cfg(not(windows))]
fn registrar_aumid() {}

// ----------------------------------------------------------------
// Registro do Windows pela API, com conferência de leitura de
// volta. Nada de reg add com resultado descartado, que era uma
// das causas do não iniciar com o Windows.
// ----------------------------------------------------------------
#[cfg(windows)]
const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
#[cfg(windows)]
const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as i32 as isize;
#[cfg(windows)]
/// Só consultar e gravar valores. Acesso total pode ser
/// recusado por ACL em chave do usuário e, pior, a abertura
/// recusada era tratada como chave inexistente ao apagar.
const KEY_QUERY_AND_SET_VALUE: u32 = 0x0000_0001 | 0x0000_0002;
#[cfg(windows)]
const REG_SZ: u32 = 1;
#[cfg(windows)]
const REG_BINARY: u32 = 3;
#[cfg(windows)]
const ERROR_FILE_NOT_FOUND: i32 = 2;

#[cfg(windows)]
#[allow(dead_code)]
fn reg_open(subkey: &str, criar: bool) -> Result<isize, String> {
    reg_open_codigo(subkey, criar)
        .map_err(|resultado| format!("registro {subkey}: erro {resultado}"))
}

#[cfg(windows)]
#[allow(dead_code)]
fn reg_open_codigo(subkey: &str, criar: bool) -> Result<isize, i32> {
    reg_open_codigo_raiz(HKEY_CURRENT_USER, subkey, criar)
}

#[cfg(windows)]
fn reg_open_codigo_raiz(raiz: isize, subkey: &str, criar: bool) -> Result<isize, i32> {
    let nome = wide(subkey);
    let mut chave: isize = 0;
    let resultado = unsafe {
        if criar {
            win::RegCreateKeyExW(
                raiz,
                nome.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_QUERY_AND_SET_VALUE,
                std::ptr::null(),
                &mut chave,
                std::ptr::null_mut(),
            )
        } else {
            win::RegOpenKeyExW(raiz, nome.as_ptr(), 0, KEY_QUERY_AND_SET_VALUE, &mut chave)
        }
    };
    if resultado == 0 && chave != 0 {
        Ok(chave)
    } else if resultado == 0 {
        Err(-1)
    } else {
        Err(resultado)
    }
}

#[cfg(windows)]
fn reg_set_string(subkey: &str, nome: &str, valor: &str) -> Result<(), String> {
    reg_set_string_raiz(HKEY_CURRENT_USER, subkey, nome, valor)
}

#[cfg(windows)]
fn reg_set_string_raiz(raiz: isize, subkey: &str, nome: &str, valor: &str) -> Result<(), String> {
    let chave = reg_open_codigo_raiz(raiz, subkey, true)
        .map_err(|resultado| format!("registro {subkey}: erro {resultado}"))?;
    let nome_w = wide(nome);
    let dados = wide(valor);
    let resultado = unsafe {
        win::RegSetValueExW(
            chave,
            nome_w.as_ptr(),
            0,
            REG_SZ,
            dados.as_ptr() as *const u8,
            (dados.len() * 2) as u32,
        )
    };
    unsafe { win::RegCloseKey(chave) };
    if resultado != 0 {
        return Err(format!("gravar {nome} em {subkey}: erro {resultado}"));
    }
    // Conferência de leitura de volta, sempre.
    match reg_get_string_raiz(raiz, subkey, nome) {
        Some(lido) if lido == valor => Ok(()),
        Some(lido) => Err(format!(
            "conferência de {nome} falhou: gravei {valor:?} e li {lido:?}"
        )),
        None => Err(format!("conferência de {nome} falhou: valor não voltou")),
    }
}

#[cfg(windows)]
fn reg_get_raw(subkey: &str, nome: &str) -> Result<Option<(u32, Vec<u8>)>, String> {
    reg_get_raw_raiz(HKEY_CURRENT_USER, subkey, nome)
}

#[cfg(windows)]
fn reg_get_raw_raiz(
    raiz: isize,
    subkey: &str,
    nome: &str,
) -> Result<Option<(u32, Vec<u8>)>, String> {
    let chave = match reg_open_codigo_raiz(raiz, subkey, false) {
        Ok(chave) => chave,
        Err(ERROR_FILE_NOT_FOUND) => return Ok(None),
        Err(resultado) => {
            return Err(format!("abrir {subkey} para ler {nome}: erro {resultado}"));
        }
    };
    let nome_w = wide(nome);
    let mut kind = 0u32;
    let mut size = 0u32;
    let resultado = unsafe {
        win::RegQueryValueExW(
            chave,
            nome_w.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if resultado == ERROR_FILE_NOT_FOUND {
        unsafe { win::RegCloseKey(chave) };
        return Ok(None);
    }
    if resultado != 0 {
        unsafe { win::RegCloseKey(chave) };
        return Err(format!("ler {nome} em {subkey}: erro {resultado}"));
    }
    let mut buffer = vec![0u8; size as usize];
    let resultado = unsafe {
        win::RegQueryValueExW(
            chave,
            nome_w.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buffer.as_mut_ptr(),
            &mut size,
        )
    };
    unsafe { win::RegCloseKey(chave) };
    if resultado == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if resultado != 0 {
        return Err(format!("ler {nome} em {subkey}: erro {resultado}"));
    }
    buffer.truncate(size as usize);
    Ok(Some((kind, buffer)))
}

/// Expande %VARIAVEL% de valor REG_EXPAND_SZ, como o
/// InstallLocation quando o instalador grava caminho com
/// variável. Sem variável conhecida, mantém o texto.
fn expandir_variaveis(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(inicio) = resto.find('%') {
        saida.push_str(&resto[..inicio]);
        let depois = &resto[inicio + 1..];
        match depois.find('%') {
            Some(fim) if fim > 0 => {
                let nome = &depois[..fim];
                match std::env::var(nome) {
                    Ok(valor) => saida.push_str(&valor),
                    Err(_) => {
                        saida.push('%');
                        saida.push_str(nome);
                        saida.push('%');
                    }
                }
                resto = &depois[fim + 1..];
            }
            _ => {
                saida.push('%');
                resto = depois;
            }
        }
    }
    saida.push_str(resto);
    saida
}

#[cfg(windows)]
fn reg_get_string(subkey: &str, nome: &str) -> Option<String> {
    reg_get_string_raiz(HKEY_CURRENT_USER, subkey, nome)
}

#[cfg(windows)]
fn reg_get_string_raiz(raiz: isize, subkey: &str, nome: &str) -> Option<String> {
    let (_kind, dados) = reg_get_raw_raiz(raiz, subkey, nome).ok()??;
    let unidades: Vec<u16> = dados
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| u16::from_le_bytes([par[0], par[1]]))
        .collect();
    let texto = String::from_utf16_lossy(&unidades);
    Some(expandir_variaveis(texto.trim_end_matches('\0')))
}

#[cfg(windows)]
#[allow(dead_code)]
fn reg_set_binary(subkey: &str, nome: &str, valor: &[u8]) -> Result<(), String> {
    reg_set_binary_raiz(HKEY_CURRENT_USER, subkey, nome, valor)
}

#[cfg(windows)]
fn reg_set_binary_raiz(raiz: isize, subkey: &str, nome: &str, valor: &[u8]) -> Result<(), String> {
    let chave = reg_open_codigo_raiz(raiz, subkey, true)
        .map_err(|resultado| format!("registro {subkey}: erro {resultado}"))?;
    let nome_w = wide(nome);
    let resultado = unsafe {
        win::RegSetValueExW(
            chave,
            nome_w.as_ptr(),
            0,
            REG_BINARY,
            valor.as_ptr(),
            valor.len() as u32,
        )
    };
    unsafe { win::RegCloseKey(chave) };
    if resultado != 0 {
        return Err(format!("gravar {nome} em {subkey}: erro {resultado}"));
    }
    match reg_get_raw_raiz(raiz, subkey, nome)? {
        Some((REG_BINARY, lido)) if lido == valor => Ok(()),
        Some((kind, lido)) => Err(format!(
            "conferência de {nome} falhou: tipo {kind}, {} byte(s) lidos",
            lido.len()
        )),
        None => Err(format!("conferência de {nome} falhou: valor não voltou")),
    }
}

#[cfg(windows)]
#[allow(dead_code)]
fn reg_delete_value(subkey: &str, nome: &str) -> Result<(), String> {
    reg_delete_value_raiz(HKEY_CURRENT_USER, subkey, nome)
}

#[cfg(windows)]
fn reg_delete_value_raiz(raiz: isize, subkey: &str, nome: &str) -> Result<(), String> {
    let chave = match reg_open_codigo_raiz(raiz, subkey, false) {
        Ok(chave) => chave,
        // Só chave inexistente é estado já limpo. Acesso
        // recusado precisa aparecer, senão o StartupApproved
        // desativado ficava e a tela dizia conferido.
        Err(ERROR_FILE_NOT_FOUND) => return Ok(()),
        Err(resultado) => {
            return Err(format!(
                "abrir {subkey} para apagar {nome}: erro {resultado}"
            ));
        }
    };
    let nome_w = wide(nome);
    let resultado = unsafe { win::RegDeleteValueW(chave, nome_w.as_ptr()) };
    unsafe { win::RegCloseKey(chave) };
    if resultado != 0 && resultado != ERROR_FILE_NOT_FOUND {
        return Err(format!("apagar {nome} em {subkey}: erro {resultado}"));
    }
    // Leitura de volta do apagamento, sempre.
    match reg_get_raw_raiz(raiz, subkey, nome)? {
        None => Ok(()),
        Some(_) => Err(format!(
            "conferência de {nome} falhou: valor continua em {subkey}"
        )),
    }
}

#[cfg(windows)]
#[allow(dead_code)]
fn reg_list_values(subkey: &str) -> Vec<(String, String)> {
    reg_list_values_raiz(HKEY_CURRENT_USER, subkey)
}

#[cfg(windows)]
fn reg_list_values_raiz(raiz: isize, subkey: &str) -> Vec<(String, String)> {
    let mut valores = Vec::new();
    let Ok(chave) = reg_open_codigo_raiz(raiz, subkey, false) else {
        return valores;
    };
    for indice in 0..512u32 {
        let mut nome = vec![0u16; 512];
        let mut nome_size = nome.len() as u32;
        let mut kind = 0u32;
        let mut dados = vec![0u16; 2048];
        let mut dados_size = (dados.len() * 2) as u32;
        let resultado = unsafe {
            win::RegEnumValueW(
                chave,
                indice,
                nome.as_mut_ptr(),
                &mut nome_size,
                std::ptr::null_mut(),
                &mut kind,
                dados.as_mut_ptr() as *mut u8,
                &mut dados_size,
            )
        };
        if resultado != 0 {
            break;
        }
        let nome_texto = String::from_utf16_lossy(&nome[..(nome_size as usize).min(nome.len())]);
        let dados_texto = String::from_utf16_lossy(&dados)
            .trim_end_matches('\0')
            .to_string();
        valores.push((nome_texto, dados_texto));
    }
    unsafe { win::RegCloseKey(chave) };
    valores
}

// ----------------------------------------------------------------
// Origem da instalação e escopo. Pacote da Microsoft Store tem
// identidade de pacote; instalação do GitHub não tem e vive em
// um escopo, só usuário atual ou todos os usuários. As duas
// coisas decidem atualização, autostart e identidade, sem uma
// brigar com a outra.
// ----------------------------------------------------------------

/// Origem pelo código de GetCurrentPackageFullName, do jeito
/// que a Microsoft documenta: sem buffer, 122
/// (ERROR_INSUFFICIENT_BUFFER) é processo com identidade de
/// pacote, 15700 (APPMODEL_ERROR_NO_PACKAGE) é processo sem
/// pacote e qualquer outro código é erro, nunca chute de sem
/// pacote. Fonte: Microsoft Learn, Detect package identity and
/// runtime context.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OrigemInstalacao {
    Pacote,
    SemPacote,
    Desconhecida(i32),
}

fn classificar_codigo_pacote(codigo: i32) -> OrigemInstalacao {
    match codigo {
        122 => OrigemInstalacao::Pacote,
        15700 => OrigemInstalacao::SemPacote,
        outro => OrigemInstalacao::Desconhecida(outro),
    }
}

fn origem_instalacao() -> OrigemInstalacao {
    #[cfg(windows)]
    {
        let mut tamanho = 0u32;
        let codigo = unsafe { win::GetCurrentPackageFullName(&mut tamanho, std::ptr::null_mut()) };
        classificar_codigo_pacote(codigo)
    }
    #[cfg(not(windows))]
    {
        OrigemInstalacao::SemPacote
    }
}

fn instalado_pela_loja() -> bool {
    origem_instalacao() == OrigemInstalacao::Pacote
}

/// Escopo da instalação do GitHub, escolhido no instalador e
/// valendo para pasta, atalhos, autostart, desinstalador e
/// atualização.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EscopoInstalacao {
    UsuarioAtual,
    TodosUsuarios,
}

impl EscopoInstalacao {
    /// Argumento que fixa o escopo no instalador e pula a
    /// pergunta, para a atualização respeitar o já instalado.
    fn argumento(self) -> &'static str {
        match self {
            EscopoInstalacao::UsuarioAtual => "/CurrentUser",
            EscopoInstalacao::TodosUsuarios => "/AllUsers",
        }
    }

    fn rotulo(self) -> &'static str {
        match self {
            EscopoInstalacao::UsuarioAtual => t("só para o usuário atual"),
            EscopoInstalacao::TodosUsuarios => t("todos os usuários deste computador"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ResolucaoEscopo {
    Conhecido(EscopoInstalacao),
    Desconhecido,
    Duplicado,
}

/// Caminho dentro de uma pasta, sem confundir prefixo de nome
/// parecido: C:\Program Files2 não está em C:\Program Files.
fn caminho_dentro(caminho: &str, pasta: &str) -> bool {
    let caminho = caminho.replace('/', "\\").to_ascii_lowercase();
    let pasta = pasta
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    !pasta.is_empty()
        && caminho
            .strip_prefix(&pasta)
            .map(|resto| resto.starts_with('\\'))
            .unwrap_or(false)
}

/// Escopo pelas pastas que os desinstaladores registraram:
/// HKCU é só usuário atual, HKLM é todos os usuários. O
/// executável atual dentro de uma delas decide; fora das duas,
/// uma instalação só decide e duas instalações são duplicidade
/// para resolver desinstalando uma, nunca chute de escopo.
fn escopo_por_pastas(
    exe: &str,
    pasta_usuario: Option<&str>,
    pasta_todos: Option<&str>,
) -> ResolucaoEscopo {
    let dentro_usuario = pasta_usuario
        .map(|pasta| caminho_dentro(exe, pasta))
        .unwrap_or(false);
    let dentro_todos = pasta_todos
        .map(|pasta| caminho_dentro(exe, pasta))
        .unwrap_or(false);
    match (dentro_usuario, dentro_todos) {
        (true, false) => ResolucaoEscopo::Conhecido(EscopoInstalacao::UsuarioAtual),
        (false, true) => ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios),
        (true, true) => ResolucaoEscopo::Duplicado,
        (false, false) => match (pasta_usuario.is_some(), pasta_todos.is_some()) {
            (true, false) => ResolucaoEscopo::Conhecido(EscopoInstalacao::UsuarioAtual),
            (false, true) => ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios),
            (true, true) => ResolucaoEscopo::Duplicado,
            (false, false) => ResolucaoEscopo::Desconhecido,
        },
    }
}

/// Escopo pelo caminho do executável quando não há registro:
/// pasta padrão do usuário atual ou Program Files de todos.
/// Executável solto, de zip ou de outra pasta, é desconhecido e
/// o instalador pergunta, em vez de a atualização escolher.
fn escopo_por_caminho_sistema(
    exe: &str,
    local_app_data: Option<&str>,
    program_files: Option<&str>,
    program_files_x86: Option<&str>,
) -> Option<EscopoInstalacao> {
    if let Some(local) = local_app_data {
        if caminho_dentro(exe, &format!("{}\\Perin", local.trim_end_matches('\\'))) {
            return Some(EscopoInstalacao::UsuarioAtual);
        }
    }
    for pasta in [program_files, program_files_x86].into_iter().flatten() {
        if caminho_dentro(exe, pasta) {
            return Some(EscopoInstalacao::TodosUsuarios);
        }
    }
    None
}

/// Pastas registradas pelos desinstaladores, usuário atual e
/// todos. Instalador antigo de 32 bits gravava o HKCU na vista
/// WOW6432Node, então ela entra como reserva da leitura.
#[cfg(windows)]
fn pastas_instaladas() -> (Option<String>, Option<String>) {
    const UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Perin";
    let usuario = reg_get_string(UNINSTALL, "InstallLocation").or_else(|| {
        reg_get_string(
            "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Perin",
            "InstallLocation",
        )
    });
    let todos = reg_get_string_raiz(HKEY_LOCAL_MACHINE, UNINSTALL, "InstallLocation");
    (usuario, todos)
}

fn resolver_escopo() -> ResolucaoEscopo {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map(|exe| exe.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (usuario, todos) = pastas_instaladas();
        let resolucao = escopo_por_pastas(&exe, usuario.as_deref(), todos.as_deref());
        if resolucao != ResolucaoEscopo::Desconhecido {
            return resolucao;
        }
        let local = std::env::var("LOCALAPPDATA").ok();
        let program_files = std::env::var("ProgramFiles").ok();
        let program_files_x86 = std::env::var("ProgramFiles(x86)").ok();
        match escopo_por_caminho_sistema(
            &exe,
            local.as_deref(),
            program_files.as_deref(),
            program_files_x86.as_deref(),
        ) {
            Some(escopo) => ResolucaoEscopo::Conhecido(escopo),
            None => ResolucaoEscopo::Desconhecido,
        }
    }
    #[cfg(not(windows))]
    {
        ResolucaoEscopo::Desconhecido
    }
}

#[cfg(windows)]
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(windows)]
const STARTUP_APPROVED_RUN_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";

/// Caminho legado ou temporário: zip extraído, pasta Temp ou
/// Downloads. Entrada de autostart apontando para cá é o aviso
/// de segurança do MouseFree antigo ao ligar o PC.
fn caminho_legado_temporario(valor: &str) -> bool {
    let baixo = valor.to_ascii_lowercase();
    baixo.contains("\\appdata\\local\\temp\\")
        || baixo.contains("\\temp\\")
        || baixo.contains(".zip")
        || baixo.contains("\\downloads\\")
}

/// Comando gravado na chave Run. Aspas sempre: caminho com
/// espaço sem aspas é o Windows tentando executar a primeira
/// palavra do caminho e desistindo em silêncio.
fn comando_autostart(exe: &std::path::Path) -> String {
    format!("\"{}\" --minimized", exe.to_string_lossy())
}

/// Estado aprovado que o Gerenciador de Tarefas grava no
/// StartupApproved: 12 bytes, primeiro 02 ligado ou 03
/// desativado. Apagar o valor também é ligado por padrão, mas
/// gravar o estado explícito e ler de volta fecha a dúvida.
fn startup_approved_blob(ligado: bool) -> [u8; 12] {
    let mut blob = [0u8; 12];
    blob[0] = if ligado { 0x02 } else { 0x03 };
    blob
}

fn startup_approved_ligado(dados: Option<&[u8]>) -> bool {
    match dados {
        None => true,
        Some(dados) => dados.first() == Some(&0x02),
    }
}

/// Executável instalado do Perin pela fonte: pasta do escopo
/// resolvido primeiro, depois as pastas registradas dos dois
/// escopos, as pastas padrão de cada escopo e, por fim, o
/// executável atual fora de pasta temporária. Nunca o GearFree
/// antigo: apontar para ele fazia o Windows abrir o app velho,
/// ou nada, no lugar do Perin, e a autocura regravava esse
/// caminho a cada abertura. No escopo de todos os usuários o
/// autostart continua sendo por usuário, na chave Run de quem
/// ligou a opção, apontando para o executável compartilhado.
#[cfg(windows)]
fn exe_instalado() -> Option<std::path::PathBuf> {
    let (pasta_usuario, pasta_todos) = pastas_instaladas();
    let mut pastas: Vec<String> = Vec::new();
    match resolver_escopo() {
        ResolucaoEscopo::Conhecido(EscopoInstalacao::UsuarioAtual) => {
            pastas.extend(pasta_usuario.clone());
        }
        ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios) => {
            pastas.extend(pasta_todos.clone());
        }
        _ => {}
    }
    pastas.extend(pasta_usuario);
    pastas.extend(pasta_todos);
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        pastas.push(
            std::path::PathBuf::from(local)
                .join("Perin")
                .to_string_lossy()
                .into_owned(),
        );
    }
    for variavel in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(program_files) = std::env::var_os(variavel) {
            pastas.push(
                std::path::PathBuf::from(program_files)
                    .join("Perin")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    for pasta in pastas {
        let candidato = std::path::PathBuf::from(pasta).join("Perin.exe");
        if candidato.is_file() {
            return Some(candidato);
        }
    }
    std::env::current_exe().ok().filter(|exe| {
        exe.file_name()
            .map(|nome| nome.eq_ignore_ascii_case("Perin.exe"))
            .unwrap_or(false)
            && !caminho_legado_temporario(&exe.to_string_lossy())
    })
}

/// Conferência final do início com o Windows, lendo as duas
/// chaves depois de gravar: Run com o comando exato e
/// StartupApproved ligado. Sem as duas, o Windows não abre,
/// mesmo com a opção ligada na tela.
#[cfg(windows)]
fn conferir_autostart_ligado(raiz: isize, valor: &str) -> Result<(), String> {
    match reg_get_string_raiz(raiz, RUN_KEY, "Perin") {
        Some(lido) if lido == valor => {}
        Some(lido) => {
            return Err(format!(
                "conferência do início com o Windows falhou: Run tem {lido:?}"
            ));
        }
        None => {
            return Err("conferência do início com o Windows falhou: Run sem Perin".into());
        }
    }
    let aprovado = reg_get_raw_raiz(raiz, STARTUP_APPROVED_RUN_KEY, "Perin")?;
    let dados = aprovado.as_ref().map(|(_kind, dados)| dados.as_slice());
    if startup_approved_ligado(dados) {
        Ok(())
    } else {
        Err("conferência do início com o Windows falhou: StartupApproved desativado".into())
    }
}

/// Diagnóstico do autostart para copiar nos Ajustes: opção
/// salva, comando na chave Run, estado aprovado e executável
/// que seria gravado. É a prova para o próximo relato não
/// depender de chute.
fn diagnostico_autostart(opcao_ligada: bool) -> String {
    #[cfg(windows)]
    {
        let run = reg_get_string(RUN_KEY, "Perin").unwrap_or_else(|| "(sem entrada)".into());
        let aprovado = match reg_get_raw(STARTUP_APPROVED_RUN_KEY, "Perin") {
            Ok(Some((_kind, dados))) => format!(
                "{} (primeiro byte {:#04x})",
                if startup_approved_ligado(Some(&dados)) {
                    "ligado"
                } else {
                    "desativado"
                },
                dados.first().copied().unwrap_or(0)
            ),
            Ok(None) => "sem entrada, ligado por padrão".into(),
            Err(erro) => format!("erro ao ler: {erro}"),
        };
        let exe = exe_instalado()
            .map(|exe| exe.to_string_lossy().into_owned())
            .unwrap_or_else(|| "(não achei)".into());
        let atual = std::env::current_exe()
            .map(|exe| exe.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "(desconhecido)".into());
        let origem = match origem_instalacao() {
            OrigemInstalacao::Pacote => "pacote da Microsoft Store".to_string(),
            OrigemInstalacao::SemPacote => "sem pacote, instalador do GitHub".to_string(),
            OrigemInstalacao::Desconhecida(codigo) => {
                format!("origem desconhecida, erro {codigo}")
            }
        };
        let escopo = match resolver_escopo() {
            ResolucaoEscopo::Conhecido(escopo) => escopo.rotulo().to_string(),
            ResolucaoEscopo::Desconhecido => "escopo desconhecido".to_string(),
            ResolucaoEscopo::Duplicado => "instalado nos dois escopos".to_string(),
        };
        let run_todos = reg_get_string_raiz(HKEY_LOCAL_MACHINE, RUN_KEY, "Perin")
            .unwrap_or_else(|| "(sem entrada)".into());
        format!(
            "autostart: opção {}, Run HKCU Perin {run:?}, Run HKLM Perin {run_todos:?}, StartupApproved {aprovado}, executável instalado {exe}, executável atual {atual}, origem {origem}, escopo {escopo}",
            if opcao_ligada { "ligada" } else { "desligada" }
        )
    }
    #[cfg(not(windows))]
    {
        let _ = opcao_ligada;
        String::new()
    }
}

/// Raiz da fonte única do autostart pelo escopo: usuário
/// atual grava HKCU, todos os usuários grava HKLM. Escopo
/// desconhecido ou duplicado cai em HKCU com a duplicidade
/// limpa na autocura, nunca nas duas fontes.
#[cfg(windows)]
fn raiz_autostart() -> isize {
    match resolver_escopo() {
        ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios) => HKEY_LOCAL_MACHINE,
        _ => HKEY_CURRENT_USER,
    }
}

/// Apaga as entradas nossas de uma raiz, Run e
/// StartupApproved, com leitura de volta em cada apagamento.
#[cfg(windows)]
fn apagar_autostart_raiz(raiz: isize, nomes: &[&str]) -> Result<(), String> {
    for nome in nomes {
        reg_delete_value_raiz(raiz, RUN_KEY, nome)?;
        reg_delete_value_raiz(raiz, STARTUP_APPROVED_RUN_KEY, nome)?;
    }
    Ok(())
}

/// Liga ou desliga o início com o Windows com conferência e
/// fonte única por escopo, auditoria A: ligar explícito grava
/// só na fonte do escopo, estado aprovado ligado e leitura de
/// volta; desligar remove HKCU e HKLM legado, com erro dito se
/// faltar permissão, nunca sucesso fingido. Na loja quem manda
/// é a tarefa PerinStartup, pelos botões dos Ajustes.
fn set_start_with_windows(enabled: bool) -> Result<String, String> {
    #[cfg(windows)]
    {
        if instalado_pela_loja() {
            return Err(t("Instalado pela Microsoft Store: o início com o Windows é a tarefa PerinStartup, ligada e desligada aqui nos Ajustes e também em Configurações, Aplicativos, Inicialização. O Perin não grava a chave Run neste modo.").into());
        }
        limpar_legado_autostart();
        if enabled {
            let exe = exe_instalado().ok_or_else(|| {
                t("Não achei o executável instalado do Perin para o início com o Windows.")
                    .to_string()
            })?;
            let valor = comando_autostart(&exe);
            let raiz = raiz_autostart();
            reg_set_string_raiz(raiz, RUN_KEY, "Perin", &valor).map_err(|erro| {
                if raiz == HKEY_LOCAL_MACHINE {
                    tf(
                        "Sem permissão para gravar o início com o Windows para todos os usuários: {}. Abra o Perin como administrador uma vez ou reinstale só para o usuário atual.",
                        &[&erro],
                    )
                } else {
                    erro
                }
            })?;
            // Ligar explícito no app também liga o aprovado:
            // desativar no Gerenciador de Tarefas não pode
            // continuar valendo depois de ligar aqui. A
            // autocura, ao contrário, nunca reativa aprovado
            // desativado, porque abrir o app não é ligar.
            reg_set_binary_raiz(
                raiz,
                STARTUP_APPROVED_RUN_KEY,
                "Perin",
                &startup_approved_blob(true),
            )?;
            apagar_autostart_raiz(raiz, &["GearFree", "MouseFree"])?;
            // Fonte única: a outra raiz não guarda entrada
            // nossa viva. Sem permissão para apagar o legado
            // de todos os usuários, o erro aparece dito.
            let outra = if raiz == HKEY_LOCAL_MACHINE {
                HKEY_CURRENT_USER
            } else {
                HKEY_LOCAL_MACHINE
            };
            if reg_get_string_raiz(outra, RUN_KEY, "Perin").is_some()
                || reg_get_string_raiz(outra, RUN_KEY, "GearFree").is_some()
                || reg_get_string_raiz(outra, RUN_KEY, "MouseFree").is_some()
            {
                apagar_autostart_raiz(outra, &["Perin", "GearFree", "MouseFree"]).map_err(
                    |erro| {
                        tf(
                            "Início com o Windows gravado, mas a entrada antiga da outra fonte não saiu sem permissão: {}",
                            &[&erro],
                        )
                    },
                )?;
            }
            conferir_autostart_ligado(raiz, &valor)?;
            registrar_abertura(&format!("autostart ligado e conferido: {valor}"));
            Ok(tf(
                "Início com o Windows conferido: {}",
                &[&exe.to_string_lossy()],
            ))
        } else {
            // Desligar remove as duas fontes: HKLM legado
            // continuava abrindo o app no logon mesmo com a
            // opção desligada. Erro de permissão é dito.
            apagar_autostart_raiz(HKEY_CURRENT_USER, &["Perin", "GearFree", "MouseFree"])?;
            apagar_autostart_raiz(HKEY_LOCAL_MACHINE, &["Perin", "GearFree", "MouseFree"])
                .map_err(|erro| {
                    tf(
                        "Desliguei o início com o Windows do usuário atual, mas a entrada de todos os usuários não saiu sem permissão: {}. Abra o Perin como administrador uma vez para remover.",
                        &[&erro],
                    )
                })?;
            registrar_abertura("autostart desligado nas duas fontes e conferido");
            Ok(t("Início com o Windows desligado e conferido.").into())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(String::new())
    }
}

/// Estado real do autostart fora da loja, para o interruptor
/// refletir o Windows e não só a escolha salva: entrada Run
/// na fonte do escopo com aprovado ligado.
fn autostart_real_registro() -> Option<bool> {
    #[cfg(windows)]
    {
        if instalado_pela_loja() {
            return None;
        }
        let raiz = raiz_autostart();
        let tem_run = reg_get_string_raiz(raiz, RUN_KEY, "Perin").is_some();
        let aprovado = reg_get_raw_raiz(raiz, STARTUP_APPROVED_RUN_KEY, "Perin")
            .ok()
            .flatten()
            .map(|(_kind, dados)| startup_approved_ligado(Some(&dados)))
            .unwrap_or(true);
        Some(tem_run && aprovado)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Texto do estado da tarefa da loja, com DisabledByUser e
/// DisabledByPolicy ditos e orientação, nunca sucesso fingido.
fn texto_estado_startup_task(estado: startup_task::EstadoStartupTask) -> String {
    use startup_task::EstadoStartupTask;
    match estado {
        EstadoStartupTask::Ligada => {
            t("Tarefa PerinStartup da loja ligada: o Windows abre o Perin minimizado no logon.")
                .into()
        }
        EstadoStartupTask::Desligada => {
            t("Tarefa PerinStartup da loja desligada.").into()
        }
        EstadoStartupTask::DesligadaPeloUsuario => t(
            "Tarefa PerinStartup desativada por você em Configurações, Aplicativos, Inicialização. Ligue lá ou aqui nos Ajustes para voltar.",
        )
        .into(),
        EstadoStartupTask::DesligadaPorPolitica => t(
            "Tarefa PerinStartup desativada por política do computador. Só quem administra o PC pode liberar.",
        )
        .into(),
        EstadoStartupTask::LigadaPorPolitica => t(
            "Tarefa PerinStartup ligada por política do computador. Só quem administra o PC pode desligar.",
        )
        .into(),
    }
}

/// Lê a tarefa PerinStartup fora da interface, devolvendo o
/// estado real para o interruptor e o texto para a tela.
fn ler_startup_task() -> (Result<bool, String>, String) {
    match startup_task::ler_estado() {
        Ok(estado) => (Ok(estado.ligada()), texto_estado_startup_task(estado)),
        Err(erro) => (
            Err(erro.clone()),
            tf(
                "Não consegui ler a tarefa PerinStartup da loja: {}",
                &[&erro],
            ),
        ),
    }
}

/// Liga ou desliga a tarefa PerinStartup fora da interface e
/// relê o estado real depois, para o interruptor refletir o
/// Windows mesmo quando ele recusa.
fn definir_startup_task(ligada: bool) -> (Result<bool, String>, String) {
    match startup_task::definir_ligada(ligada) {
        Ok(estado) => (Ok(estado.ligada()), texto_estado_startup_task(estado)),
        Err(erro) => (
            Err(erro.clone()),
            tf(
                "Não consegui alterar a tarefa PerinStartup da loja: {}",
                &[&erro],
            ),
        ),
    }
}

/// Decisão pura da segunda abertura, auditoria A: minimizada
/// com instância existente sai em silêncio sem sinalizar
/// mostrar; normal com existente sinaliza e espera a janela;
/// sem existente abre. Demora da existente nunca vira segunda
/// instância.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AcaoSegundaAbertura {
    Abrir,
    SinalizarEEsperar,
    SairEmSilencio,
}

fn decisao_segunda_abertura(ja_existe: bool, minimizado: bool) -> AcaoSegundaAbertura {
    match (ja_existe, minimizado) {
        (false, _) => AcaoSegundaAbertura::Abrir,
        (true, true) => AcaoSegundaAbertura::SairEmSilencio,
        (true, false) => AcaoSegundaAbertura::SinalizarEEsperar,
    }
}

/// Remove entradas legadas MouseFree, GearFree e Perin
/// apontando para Temp ou zip extraído, mantendo só a do
/// executável instalado. Roda na abertura sempre, porque o
/// aviso de segurança voltava a cada início do Windows.
#[cfg(windows)]
fn limpar_legado_autostart() {
    for raiz in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for (nome, valor) in reg_list_values_raiz(raiz, RUN_KEY) {
            let nosso = matches!(nome.as_str(), "MouseFree" | "GearFree" | "Perin");
            if nosso && caminho_legado_temporario(&valor) {
                match reg_delete_value_raiz(raiz, RUN_KEY, &nome) {
                    Ok(()) => {
                        registrar_abertura(&format!(
                            "autostart legado removido: {nome} apontava para {valor}"
                        ));
                        let _ = reg_delete_value_raiz(raiz, STARTUP_APPROVED_RUN_KEY, &nome);
                    }
                    Err(erro) => registrar_abertura(&format!("legado nao removido: {erro}")),
                }
            }
        }
    }
}

/// Autocura na abertura: limpa o legado sempre e reaplica a
/// escolha salva quando já havia configuração, com o estado
/// visível nos Ajustes e no abertura.log.
fn autocura_autostart(
    settings: &Settings,
    config_existia: bool,
    config_ilegivel: bool,
) -> (String, bool) {
    #[cfg(windows)]
    {
        if instalado_pela_loja() {
            // Loja: a tarefa PerinStartup é lida fora da
            // interface na abertura e o interruptor reflete o
            // estado real. Sem autocura e sem chave Run.
            return (String::new(), true);
        }
        if config_ilegivel {
            return (
                t("Configuração ilegível: início com o Windows não foi alterado.").into(),
                false,
            );
        }
        limpar_legado_autostart();
        if !config_existia && !settings.start_with_windows {
            return (String::new(), true);
        }
        if !settings.start_with_windows {
            // Opção desligada salva: garantir as duas fontes
            // limpas, sem tocar em aprovado de outro app.
            return match set_start_with_windows(false) {
                Ok(status) => (status, true),
                Err(erro) => {
                    registrar_abertura(&format!("autocura do autostart falhou: {erro}"));
                    (erro, false)
                }
            };
        }
        // Opção ligada salva, mas aprovado desativado pelo
        // usuário no Gerenciador de Tarefas: abrir o app não é
        // ligar de novo. A autocura respeita a desativação e
        // diz na tela, sem reativar em silêncio.
        let raiz = raiz_autostart();
        let aprovado = reg_get_raw_raiz(raiz, STARTUP_APPROVED_RUN_KEY, "Perin")
            .ok()
            .flatten()
            .map(|(_kind, dados)| startup_approved_ligado(Some(&dados)))
            .unwrap_or(true);
        if !aprovado {
            registrar_abertura("autocura respeitou StartupApproved desativado pelo usuario");
            return (
                t("Início com o Windows desativado por você no Gerenciador de Tarefas. Ligue aqui nos Ajustes para voltar.")
                    .into(),
                false,
            );
        }
        // Duplicidade HKCU e HKLM: fica só a fonte do escopo.
        let outra = if raiz == HKEY_LOCAL_MACHINE {
            HKEY_CURRENT_USER
        } else {
            HKEY_LOCAL_MACHINE
        };
        if reg_get_string_raiz(outra, RUN_KEY, "Perin").is_some() {
            if let Err(erro) = apagar_autostart_raiz(outra, &["Perin"]) {
                registrar_abertura(&format!("duplicidade de autostart nao limpa: {erro}"));
                return (
                    tf(
                        "Há entrada de início com o Windows nas duas fontes e a antiga não saiu sem permissão: {}",
                        &[&erro],
                    ),
                    false,
                );
            }
        }
        // Reaplica a escolha salva na fonte única, sem mexer
        // no aprovado já conferido ligado acima.
        match exe_instalado() {
            Some(exe) => {
                let valor = comando_autostart(&exe);
                match reg_set_string_raiz(raiz, RUN_KEY, "Perin", &valor)
                    .and_then(|()| conferir_autostart_ligado(raiz, &valor))
                {
                    Ok(()) => (
                        tf(
                            "Início com o Windows conferido: {}",
                            &[&exe.to_string_lossy()],
                        ),
                        true,
                    ),
                    Err(erro) => {
                        registrar_abertura(&format!("autocura do autostart falhou: {erro}"));
                        (erro, false)
                    }
                }
            }
            None => (
                t("Não achei o executável instalado do Perin para o início com o Windows.").into(),
                false,
            ),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (settings, config_existia, config_ilegivel);
        (String::new(), true)
    }
}

/// Instância única com sinal nomeado: a segunda abertura sinaliza
/// o processo existente para mostrar a janela, para o vigia de
/// visibilidade não desfazer o clique no atalho, e só encerra
/// depois de ver a janela visível. Mutex antigo do GearFree
/// também é conferido durante a renomeação.
/// A janela achada pelo título é mesmo do Perin ou do
/// GearFree? Pasta ou documento chamado Perin fazia a segunda
/// abertura encerrar sem o app real aparecer.
#[cfg(windows)]
fn janela_e_do_perin(hwnd: isize) -> bool {
    unsafe {
        let mut pid = 0u32;
        win::GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == win::GetCurrentProcessId() {
            return false;
        }
        // PROCESS_QUERY_LIMITED_INFORMATION
        let processo = win::OpenProcess(0x1000, 0, pid);
        if processo == 0 {
            return false;
        }
        let mut nome = vec![0u16; 1024];
        let mut tamanho = nome.len() as u32;
        let ok = win::QueryFullProcessImageNameW(processo, 0, nome.as_mut_ptr(), &mut tamanho) != 0;
        win::CloseHandle(processo);
        if !ok {
            return false;
        }
        let caminho = String::from_utf16_lossy(&nome[..tamanho as usize]).to_ascii_lowercase();
        caminho.ends_with("\\perin.exe") || caminho.ends_with("\\gearfree.exe")
    }
}

#[cfg(windows)]
fn instancia_unica(minimizado: bool) {
    unsafe {
        let evento_nome = wide("Perin-mostrar-janela");
        let evento = win::CreateEventW(std::ptr::null(), 0, 0, evento_nome.as_ptr());
        EVENTO_MOSTRAR.store(evento, std::sync::atomic::Ordering::SeqCst);
        let mut ja_existe = false;
        for nome_mutex in ["Perin-instancia-unica", "GearFree-instancia-unica"] {
            let nome = wide(nome_mutex);
            win::CreateMutexW(std::ptr::null(), 0, nome.as_ptr());
            if win::GetLastError() == 183 {
                ja_existe = true;
            }
        }
        match decisao_segunda_abertura(ja_existe, minimizado) {
            AcaoSegundaAbertura::Abrir => {
                registrar_abertura("instancia principal");
            }
            AcaoSegundaAbertura::SairEmSilencio => {
                // Segunda abertura minimizada, como a do logon
                // ou a do relançamento da atualização: sai em
                // silêncio, sem sinalizar mostrar e sem forçar
                // primeiro plano. A existente continua na
                // bandeja do jeito que estava.
                registrar_abertura("segunda abertura minimizada, saindo em silencio sem sinalizar");
                std::process::exit(0);
            }
            AcaoSegundaAbertura::SinalizarEEsperar => {
                registrar_abertura("segunda abertura, sinalizando a existente");
                // Só sinaliza: quem mostra é o processo
                // existente, pelo mostrar_janela completo.
                // Espera longa repetindo o sinal, porque a
                // existente pode estar ocupada ou ainda
                // abrindo, e demora nunca vira segunda
                // instância: no fim do prazo esta sai mesmo
                // assim, sem abrir janela própria.
                for _ in 0..1200 {
                    if evento != 0 {
                        win::SetEvent(evento);
                    }
                    for titulo_texto in ["Perin", "GearFree"] {
                        let titulo = wide(titulo_texto);
                        let hwnd = win::FindWindowW(std::ptr::null(), titulo.as_ptr());
                        if hwnd != 0
                            && win::IsWindowVisible(hwnd) != 0
                            && win::IsIconic(hwnd) == 0
                            && janela_e_do_perin(hwnd)
                        {
                            win::SetForegroundWindow(hwnd);
                            registrar_abertura("janela existente visivel, encerrando a segunda");
                            std::process::exit(0);
                        }
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                registrar_abertura(
                    "janela existente nao apareceu no prazo, encerrando a segunda sem abrir outra",
                );
                std::process::exit(0);
            }
        }
    }
}

#[cfg(windows)]
fn sinal_mostrar_pendente() -> bool {
    let evento = EVENTO_MOSTRAR.load(std::sync::atomic::Ordering::SeqCst);
    if evento == 0 {
        return false;
    }
    // Evento de reinício automático: esperar com prazo zero
    // consome o sinal quando ele estava pendente.
    unsafe { win::WaitForSingleObject(evento, 0) == 0 }
}

/// Métricas da tela empacotadas para comparar entre polls.
#[cfg(windows)]
fn metricas_tela(hwnd: isize) -> i64 {
    unsafe {
        let largura = win::GetSystemMetrics(0) as i64;
        let altura = win::GetSystemMetrics(1) as i64;
        let dpi = win::GetDpiForWindow(hwnd) as i64;
        (largura << 32) | (altura << 16) | dpi
    }
}

/// Tira ou devolve o botão da barra de tarefas: escondida, a
/// janela vira janela de ferramenta sem botão; mostrada, volta
/// a janela de aplicativo. Sem isso, esconder deixava presença
/// na barra e na moldura do DWM. O SWP_FRAMECHANGED aplica o
/// estilo novo na hora.
#[cfg(windows)]
fn ajustar_barra_tarefas(hwnd: isize, mostrar: bool) {
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    unsafe {
        let atual = win::GetWindowLongPtrW(hwnd, -20);
        let novo = if mostrar {
            (atual & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW
        } else {
            (atual | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW
        };
        if novo != atual {
            win::SetWindowLongPtrW(hwnd, -20, novo);
            win::SetWindowPos(
                hwnd,
                0,
                0,
                0,
                0,
                0,
                // SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER |
                // SWP_NOACTIVATE | SWP_FRAMECHANGED
                0x0002 | 0x0001 | 0x0004 | 0x0010 | 0x0020,
            );
        }
    }
}

/// Moldura do DWM ligada ou desligada: desligada tira sombra e
/// renderização da moldura da janela escondida.
#[cfg(windows)]
fn politica_moldura_dwm(hwnd: isize, renderizar: bool) {
    let politica: i32 = if renderizar { 0 } else { 1 };
    unsafe {
        win::DwmSetWindowAttribute(
            hwnd,
            2, // DWMWA_NCRENDERING_POLICY
            &politica as *const i32 as *const u8,
            4,
        );
    }
}

/// Garante a área cliente em 1024 por 680 lógicos na escala da
/// tela, medindo janela e cliente reais. Idempotente: certo,
/// não mexe. Cobre nascimento escondido, restauração da bandeja
/// e troca de monitor com outra escala.
#[cfg(windows)]
fn corrigir_tamanho_cliente(hwnd: isize) {
    unsafe {
        if hwnd == 0 || win::IsWindowVisible(hwnd) == 0 || win::IsIconic(hwnd) != 0 {
            return;
        }
        let mut janela = [0i32; 4];
        let mut cliente = [0i32; 4];
        if win::GetWindowRect(hwnd, &mut janela) == 0 || win::GetClientRect(hwnd, &mut cliente) == 0
        {
            return;
        }
        let dpi = win::GetDpiForWindow(hwnd);
        if let Some((x, y, largura, altura)) = correcao_cliente(
            janela,
            (cliente[2] - cliente[0], cliente[3] - cliente[1]),
            dpi,
        ) {
            // Sem ativar e sem mudar a ordem das janelas.
            win::SetWindowPos(hwnd, 0, x, y, largura, altura, 0x0004 | 0x0010);
        }
    }
}

/// Vigia da visibilidade desejada, a cada poll: janela escondida
/// que apareceu sem pedido, minimizada ou visível, reesconde;
/// mudança de métricas da tela com a janela escondida refaz o
/// esconder para a moldura do DWM não ficar sobre a área de
/// trabalho mesmo sem WS_VISIBLE; minimizar pelo botão com
/// fechar para a bandeja ligado e ícone presente converte em
/// esconder de verdade; visível e normal, corrige a área
/// cliente. Sem ícone na bandeja, minimizar fica minimizado,
/// para nunca prender a janela sem volta.
#[cfg(windows)]
fn vigia_visibilidade(tem_bandeja: bool) {
    let hwnd = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    let metricas = metricas_tela(hwnd);
    let anteriores = METRICAS_TELA.swap(metricas, std::sync::atomic::Ordering::SeqCst);
    let metricas_mudaram = anteriores != 0 && anteriores != metricas;
    let (visivel, minimizada) =
        unsafe { (win::IsWindowVisible(hwnd) != 0, win::IsIconic(hwnd) != 0) };
    let desejada = visibilidade_desejada();
    match acao_janela(
        desejada,
        visivel,
        minimizada,
        CLOSE_TO_TRAY.load(std::sync::atomic::Ordering::SeqCst),
        tem_bandeja,
        metricas_mudaram,
    ) {
        AcaoJanela::Esconder => {
            if !desejada && (visivel || minimizada) {
                registrar_abertura("janela apareceu sem pedido na bandeja, reescondendo");
            } else if !desejada && metricas_mudaram {
                registrar_abertura("tela mudou com a janela na bandeja, refazendo o esconder");
            } else if desejada && minimizada {
                registrar_abertura("minimizar convertido em fechar para a bandeja");
            }
            mostrar_janela(false);
        }
        AcaoJanela::CorrigirCliente => corrigir_tamanho_cliente(hwnd),
        AcaoJanela::Nada => {}
    }
    // Auxiliares: com a janela escondida, varre sempre; visível,
    // só nos primeiros segundos, para diálogo aberto depois
    // nunca sumir pela varredura.
    if !visibilidade_desejada()
        || now_secs() <= AUXILIARES_ATE.load(std::sync::atomic::Ordering::SeqCst)
    {
        esconder_auxiliares();
    }
}

#[cfg(windows)]
struct JanelaInfo {
    hwnd: isize,
    titulo: String,
    classe: String,
    estilo: isize,
    ex_estilo: isize,
    visivel: bool,
    rect: [i32; 4],
}

#[cfg(windows)]
fn listar_janelas() -> Vec<JanelaInfo> {
    use std::sync::Mutex;
    static LISTA: Mutex<Vec<JanelaInfo>> = Mutex::new(Vec::new());
    extern "system" fn cb(hwnd: isize, _param: isize) -> i32 {
        unsafe {
            let mut pid = 0u32;
            win::GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != win::GetCurrentProcessId() {
                return 1;
            }
            let mut buf = [0u16; 128];
            let n = win::GetWindowTextW(hwnd, buf.as_mut_ptr(), 128).max(0) as usize;
            let titulo = String::from_utf16_lossy(&buf[..n]);
            let n = win::GetClassNameW(hwnd, buf.as_mut_ptr(), 128).max(0) as usize;
            let classe = String::from_utf16_lossy(&buf[..n]);
            let mut rect = [0i32; 4];
            win::GetWindowRect(hwnd, &mut rect);
            if let Ok(mut lista) = LISTA.lock() {
                lista.push(JanelaInfo {
                    hwnd,
                    titulo,
                    classe,
                    estilo: win::GetWindowLongPtrW(hwnd, -16),
                    ex_estilo: win::GetWindowLongPtrW(hwnd, -20),
                    visivel: win::IsWindowVisible(hwnd) != 0,
                    rect,
                });
            }
        }
        1
    }
    if let Ok(mut lista) = LISTA.lock() {
        lista.clear();
    }
    unsafe { win::EnumWindows(cb, 0) };
    LISTA
        .lock()
        .map(|mut l| std::mem::take(&mut *l))
        .unwrap_or_default()
}

/// Diagnóstico das janelas do processo, para copiar nos Ajustes.
#[cfg(windows)]
fn diagnostico_janelas() -> String {
    let principal = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    let mut linhas = vec![format!(
        "janelas do processo, principal {principal:#x}, visibilidade desejada {}:",
        visibilidade_desejada()
    )];
    for j in listar_janelas() {
        linhas.push(format!(
            "hwnd {:#x} titulo {:?} classe {:?} estilo {:#x} ex {:#x} visivel {} rect {:?}{}",
            j.hwnd,
            j.titulo,
            j.classe,
            j.estilo,
            j.ex_estilo,
            j.visivel,
            j.rect,
            if j.hwnd == principal {
                " principal"
            } else {
                ""
            }
        ));
    }
    linhas.join("\n")
}

#[cfg(not(windows))]
fn diagnostico_janelas() -> String {
    String::new()
}

/// Esconde toda janela visível do processo que não seja a
/// principal: auxiliar do GPUI não pode deixar moldura
/// transparente sobre a área de trabalho. Só o popup do menu da
/// bandeja e a janela dona do ícone ficam, em tamanho de menu e
/// de dono de ícone, porque esconder qualquer um fecha o menu
/// ou mata o ícone. Título não é exceção: outra janela chamada
/// Perin é auxiliar e some.
#[cfg(windows)]
fn esconder_auxiliares() {
    let principal = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    // Sem o HWND da principal guardado, esconder auxiliares
    // esconderia a própria janela do app: abre e some na hora.
    if principal == 0 {
        return;
    }
    for j in listar_janelas() {
        if j.hwnd == principal || !j.visivel {
            continue;
        }
        let largura = j.rect[2] - j.rect[0];
        let altura = j.rect[3] - j.rect[1];
        if largura <= 0 || altura <= 0 || auxiliar_permitido(&j.classe, largura, altura) {
            continue;
        }
        ajustar_barra_tarefas(j.hwnd, false);
        politica_moldura_dwm(j.hwnd, false);
        unsafe {
            win::ShowWindow(j.hwnd, 0); // SW_HIDE
            win::SetWindowPos(
                j.hwnd,
                0,
                0,
                0,
                0,
                0,
                // SWP_HIDEWINDOW | SWP_NOACTIVATE | SWP_NOMOVE |
                // SWP_NOSIZE | SWP_NOZORDER
                0x0080 | 0x0010 | 0x0002 | 0x0001 | 0x0004,
            );
        }
    }
}

#[cfg(windows)]
fn mostrar_janela(mostrar: bool) {
    VISIBILIDADE_DESEJADA.store(mostrar, std::sync::atomic::Ordering::SeqCst);
    let hwnd = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            if mostrar {
                // Estilo de aplicativo e moldura de volta antes
                // de mostrar, para nascer com botão na barra e
                // sombra certa.
                ajustar_barra_tarefas(hwnd, true);
                politica_moldura_dwm(hwnd, true);
                if win::IsIconic(hwnd) != 0 {
                    win::ShowWindow(hwnd, 9); // SW_RESTORE
                } else {
                    win::ShowWindow(hwnd, 5); // SW_SHOW
                }
                // Primeira restauração de janela que nasceu
                // escondida, ou janela degenerada e fora da
                // tela: centra com a área cliente no tamanho do
                // layout mais a moldura medida na janela real.
                let mut janela = [0i32; 4];
                let mut cliente = [0i32; 4];
                let tela = (win::GetSystemMetrics(0), win::GetSystemMetrics(1));
                let primeira = NASCEU_ESCONDIDA.load(std::sync::atomic::Ordering::SeqCst)
                    && !PLACEMENT_PRONTO.swap(true, std::sync::atomic::Ordering::SeqCst);
                if win::GetWindowRect(hwnd, &mut janela) != 0
                    && (primeira || janela_fora_da_tela(janela, tela))
                {
                    let _ = win::GetClientRect(hwnd, &mut cliente);
                    let moldura = (
                        ((janela[2] - janela[0]) - (cliente[2] - cliente[0])).max(0),
                        ((janela[3] - janela[1]) - (cliente[3] - cliente[1])).max(0),
                    );
                    let dpi = win::GetDpiForWindow(hwnd);
                    let (x, y, largura, altura) = janela_centrada(tela, dpi, moldura);
                    win::SetWindowPos(hwnd, 0, x, y, largura, altura, 0x0004);
                }
                corrigir_tamanho_cliente(hwnd);
                // Topo temporário contorna a trava de primeiro
                // plano do Windows sem deixar sempre no topo.
                win::SetWindowPos(hwnd, -1, 0, 0, 0, 0, 0x0002 | 0x0001);
                win::SetWindowPos(hwnd, -2, 0, 0, 0, 0, 0x0002 | 0x0001);
                win::BringWindowToTop(hwnd);
                win::SetForegroundWindow(hwnd);
                win::SetFocus(hwnd);
            } else {
                // Estilo de ferramenta primeiro, moldura do DWM
                // desligada, depois esconder de verdade com
                // confirmação para o DWM redesenhar a área de
                // trabalho sem a sombra antiga.
                ajustar_barra_tarefas(hwnd, false);
                politica_moldura_dwm(hwnd, false);
                win::ShowWindow(hwnd, 0); // SW_HIDE
                win::SetWindowPos(
                    hwnd,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0x0080 | 0x0010 | 0x0002 | 0x0001 | 0x0004,
                );
            }
        }
    }
    esconder_auxiliares();
}

#[cfg(not(windows))]
fn mostrar_janela(mostrar: bool) {
    VISIBILIDADE_DESEJADA.store(mostrar, std::sync::atomic::Ordering::SeqCst);
}

/// Pai do seletor de arquivos pelo HWND guardado. Existe porque
/// passar a janela do GPUI para o rfd crashava: o
/// display_handle dela no Windows é unimplemented!() no
/// vendorizado e o set_parent chama isso. Aqui os dois handles
/// são construídos direto, sem pânico possível.
#[cfg(windows)]
struct PaiSeletor(isize);

#[cfg(windows)]
impl raw_window_handle::HasWindowHandle for PaiSeletor {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let hwnd = std::num::NonZeroIsize::new(self.0)
            .ok_or(raw_window_handle::HandleError::Unavailable)?;
        let raw = raw_window_handle::Win32WindowHandle::new(hwnd).into();
        // SAFETY: o HWND é o da janela principal, conferido com
        // IsWindow antes de construir, e vive mais que o diálogo.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(raw) })
    }
}

#[cfg(windows)]
impl raw_window_handle::HasDisplayHandle for PaiSeletor {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        let raw = raw_window_handle::WindowsDisplayHandle::new().into();
        // SAFETY: handle de tela do Windows é vazio por desenho.
        Ok(unsafe { raw_window_handle::DisplayHandle::borrow_raw(raw) })
    }
}

#[cfg(windows)]
fn guardar_hwnd(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Ok(handle) = <Window as HasWindowHandle>::window_handle(window) {
        if let RawWindowHandle::Win32(win) = handle.as_raw() {
            HWND_ATUAL.store(win.hwnd.get(), std::sync::atomic::Ordering::SeqCst);
        }
    }
}

// ----------------------------------------------------------------
// Bandeja com bateria circular: anel proporcional colorido pelo
// nível, aparelho no centro, percentual embaixo e raio quando
// carregando. Um ícone por aparelho conectado na opção todas,
// ou só o escolhido. Tooltip com aparelho, percentual e
// previsão aprendida. Redesenho só quando a chave muda.
// ----------------------------------------------------------------

struct TrayInfo {
    app: bool,
    device: Device,
    /// Tipo Logitech para o glifo da bandeja seguir a família
    /// conectada, mouse, teclado ou receptor.
    kind: logitech::Kind,
    battery: Option<u8>,
    charging: bool,
    connected: bool,
    tooltip: String,
}

fn tray_infos(app: &Perin) -> Vec<TrayInfo> {
    let mouse_bateria = app.mouse_battery_display();
    let mouse_tooltip = match mouse_bateria {
        Some(b) => {
            let previsao = app.mouse_forecast(b);
            let antiga = if app.mouse_battery_stale {
                match app.mouse_battery_known {
                    Some((_, hora)) => tf(" · última leitura às {}", &[&hora_local(hora)]),
                    None => String::new(),
                }
            } else {
                String::new()
            };
            let transporte = match app.mouse.connection {
                Connection::Receiver if app.charging() => t("receptor 2,4 GHz, carregando"),
                Connection::Receiver => t("receptor 2,4 GHz"),
                Connection::Cable => t("cabo USB-C, carregando"),
                Connection::ReceiverNoLink => t("receptor sem ligação"),
                Connection::None => t("sem ligação"),
            };
            tf(
                "Perin · Darmoshark M3 · {} · {}% · {}{}",
                &[transporte, &b.to_string(), &previsao, &antiga],
            )
        }
        None => t("Perin · Darmoshark M3 · sem leitura de bateria").into(),
    };
    let mouse = TrayInfo {
        app: false,
        device: Device::Mouse,
        kind: logitech::Kind::Unknown,
        battery: mouse_bateria,
        charging: app.charging(),
        connected: matches!(
            app.mouse.connection,
            Connection::Receiver | Connection::Cable
        ),
        tooltip: mouse_tooltip,
    };
    // Teclado com bateria pelo receptor 2,4 GHz. Sem campo de
    // carregando confiável no aparelho, o raio vem da
    // inferência pelo cabo presente com bateria abaixo de 100.
    let kb_bateria = app.kb_battery_display();
    let teclado = TrayInfo {
        app: false,
        device: Device::Keyboard,
        kind: logitech::Kind::Unknown,
        battery: kb_bateria,
        charging: app.kb_charging(),
        connected: app.kb.connected || app.kb_maquina.receptor_online() || app.kb_no_cabo(),
        tooltip: match kb_bateria {
            Some(b) => {
                let previsao = app.kb_forecast(b);
                let hora = match app.kb_battery_known {
                    Some((_, hora)) => tf(" · última leitura às {}", &[&hora_local(hora)]),
                    None => String::new(),
                };
                let transporte = app.kb_rotulo();
                tf(
                    "Perin · Attack Shark K86 · {} · {}% · {}{}",
                    &[transporte, &b.to_string(), &previsao, &hora],
                )
            }
            None if app.kb_charging() => t(
                "Perin · Attack Shark K86 · carregando pelo cabo · sem leitura de bateria ainda",
            )
            .into(),
            None if app.kb_no_cabo() => {
                t("Perin · Attack Shark K86 · no cabo USB · sem leitura de bateria ainda").into()
            }
            None if app.kb_maquina.receptor_presente() && !app.kb_maquina.receptor_online() => {
                t("Perin · Attack Shark K86 · dormindo ou desligado").into()
            }
            None if app.kb.connected => {
                t("Perin · Attack Shark K86 · cabo USB · sem leitura de bateria ainda").into()
            }
            None => t("Perin · Attack Shark K86 · sem ligação").into(),
        },
    };
    // Controle com dados reais: percentual só o real do modo D,
    // sem leitura o ícone mostra traços, com dock sem previsão e
    // sem dock previsão aprendida do histórico próprio. Pelo
    // receptor o tooltip leva o nível grosseiro do XInput, sem
    // percentual inventado.
    let controle = TrayInfo {
        app: false,
        device: Device::Controller,
        kind: logitech::Kind::Unknown,
        battery: app.ctrl.battery,
        charging: app.ctrl.charging,
        connected: app.ctrl.connected,
        tooltip: match app.ctrl.battery {
            Some(b) => tf(
                "Perin · 8BitDo Pro 3 · {} · {}% · {}",
                &[
                    app.ctrl_transport_label(),
                    &b.to_string(),
                    &app.ctrl_forecast(b),
                ],
            ),
            None if app.ctrl.transport == CtrlTransport::Dock => {
                t("Perin · 8BitDo Pro 3 · no dock, carregando · sem leitura de bateria").into()
            }
            None => match app.ctrl_coarse_label() {
                Some(nivel) => tf(
                    "Perin · 8BitDo Pro 3 · {} · {}",
                    &[app.ctrl_transport_label(), nivel],
                ),
                None => tf(
                    "Perin · 8BitDo Pro 3 · {} · sem leitura de bateria",
                    &[app.ctrl_transport_label()],
                ),
            },
        },
    };
    let escolhidos = app.settings.tray_devices();
    // Ícone próprio do Perin sempre presente, independente da
    // seleção de baterias: abrir e sair nunca somem da bandeja.
    let logitech_info = TrayInfo {
        app: false,
        device: Device::Logitech,
        kind: app.logi.kind,
        battery: app.logi.battery_percent(),
        charging: app.logi.charging(),
        connected: app.logi.connected,
        tooltip: match app.logi.battery_percent() {
            Some(b) => tf(
                "Perin · {} · {} · {}% · {}",
                &[
                    app.logi.display_name(),
                    &app.logi_transport_label(),
                    &b.to_string(),
                    &app.logi_forecast(b),
                ],
            ),
            None => tf(
                "Perin · {} · {} · {}",
                &[
                    app.logi.display_name(),
                    &app.logi_transport_label(),
                    &app.logi_battery_text(),
                ],
            ),
        },
    };
    let mut infos = vec![TrayInfo {
        app: true,
        device: Device::Mouse,
        kind: logitech::Kind::Unknown,
        battery: None,
        charging: false,
        connected: true,
        tooltip: format!("Perin · {}", t("periféricos no PC")),
    }];
    if escolhidos.iter().any(|d| d == "mouse") && (mouse.connected || mouse.battery.is_some()) {
        infos.push(mouse);
    }
    if escolhidos.iter().any(|d| d == "keyboard")
        && (teclado.connected || teclado.battery.is_some())
    {
        infos.push(teclado);
    }
    // Controle entra quando escolhido nos Ajustes e conectado,
    // igual aos outros aparelhos.
    if escolhidos.iter().any(|d| d == "controller") && controle.connected {
        infos.push(controle);
    }
    if escolhidos.iter().any(|d| d == "logitech")
        && logitech_info.connected
        && !app.logi_eh_semana1()
    {
        infos.push(logitech_info);
    }
    // Headset da semana 1: ícone com bateria quando houver
    // leitura de verdade, genérica ou HID++ do mesmo aparelho.
    if escolhidos.iter().any(|d| d == "headset") {
        if let Some(a) = app.s1.da_familia(Familia::Headset) {
            let bateria = app.headset_battery();
            infos.push(TrayInfo {
                app: false,
                device: Device::Headset,
                kind: logitech::Kind::Headset,
                battery: bateria.map(|(b, _)| b),
                charging: bateria.map(|(_, c)| c).unwrap_or(false),
                connected: true,
                tooltip: match bateria {
                    Some((b, carregando)) => tf(
                        "Perin · {} · {}% · {}",
                        &[
                            &a.nome,
                            &b.to_string(),
                            &app.headset_forecast(b, carregando),
                        ],
                    ),
                    None => tf("Perin · {} · {}", &[&a.nome, &app.headset_battery_text()]),
                },
            });
        }
    }
    // Controle Sony da semana 2: ícone próprio com bateria e
    // previsão aprendida, só com conectado e escolhido.
    if escolhidos.iter().any(|d| d == "sony") && app.sony.connected {
        if let Some(modelo) = app.sony.modelo {
            infos.push(TrayInfo {
                app: false,
                device: Device::Sony,
                kind: logitech::Kind::Unknown,
                battery: app.sony.bateria,
                charging: app.sony.carregando,
                connected: true,
                tooltip: match app.sony.bateria {
                    Some(b) => tf(
                        "Perin · {} · {} · {}% · {}",
                        &[
                            modelo.nome(),
                            match app.sony.transporte {
                                sony::Transporte::Bluetooth => t("Bluetooth"),
                                _ => t("USB"),
                            },
                            &b.to_string(),
                            &app.sony_forecast(b),
                        ],
                    ),
                    None => tf("Perin · {} · sem leitura de bateria", &[modelo.nome()]),
                },
            });
        }
    }
    infos
}

/// Espera entre tentativas de registrar o ícone na bandeja:
/// curta no logon, quando o Explorer ainda está subindo, e
/// espaçada depois, sem martelar o shell a cada poll.
fn bandeja_retry_delay(tentativas: u32) -> Duration {
    match tentativas {
        0..=2 => Duration::from_secs(1),
        3..=9 => Duration::from_secs(2),
        10..=29 => Duration::from_secs(5),
        _ => Duration::from_secs(10),
    }
}

#[cfg(windows)]
fn atualizar_bandeja(app: &mut Perin) -> usize {
    use std::sync::Once;
    static HANDLERS: Once = Once::new();
    HANDLERS.call_once(|| {
        tray_icon::menu::MenuEvent::set_event_handler(Some(|event: tray_icon::menu::MenuEvent| {
            match event.id.0.as_str() {
                "perin-abrir" => mostrar_janela(true),
                "perin-sair" => std::process::exit(0),
                _ => {}
            }
        }));
        tray_icon::TrayIconEvent::set_event_handler(Some(|event| {
            // Só ao soltar o botão esquerdo: menu no botão
            // direito, sem o clique esquerdo abrir o menu junto
            // e fechar tudo na hora.
            if matches!(
                event,
                tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } | tray_icon::TrayIconEvent::DoubleClick {
                    button: tray_icon::MouseButton::Left,
                    ..
                }
            ) {
                mostrar_janela(true);
            }
        }));
    });

    // Assinatura por hash do que a bandeja mostra, campo a
    // campo, sem montar textos nem lista a cada 400 ms,
    // otimização 3 da auditoria. Sem mudança e sem tentativa
    // vencida, não remonta tooltips nem previsões. O minuto
    // entra porque previsão e hora da última leitura mudam com
    // o tempo.
    let assinatura = {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h = DefaultHasher::new();
        format!("{:?}", i18n::lang()).hash(&mut h);
        app.settings.tray_devices.hash(&mut h);
        app.settings.battery_forecast_enabled.hash(&mut h);
        app.mouse_battery_display().hash(&mut h);
        app.charging().hash(&mut h);
        format!("{:?}", app.mouse.connection).hash(&mut h);
        app.mouse_battery_stale.hash(&mut h);
        app.mouse_battery_known.hash(&mut h);
        app.kb_battery_display().hash(&mut h);
        format!("{:?}", app.kb.transport).hash(&mut h);
        app.kb_charging().hash(&mut h);
        app.kb.connected.hash(&mut h);
        app.kb_maquina.receptor_online().hash(&mut h);
        app.kb_maquina.receptor_presente().hash(&mut h);
        app.kb_rotulo().hash(&mut h);
        app.kb_battery_known.hash(&mut h);
        app.ctrl.battery.hash(&mut h);
        app.ctrl.charging.hash(&mut h);
        app.ctrl.connected.hash(&mut h);
        format!("{:?}", app.ctrl.transport).hash(&mut h);
        format!("{:?}", app.ctrl.coarse_battery).hash(&mut h);
        app.settings.controller_use_dock.hash(&mut h);
        format!("{:?}", app.logi.kind).hash(&mut h);
        app.logi.battery_percent().hash(&mut h);
        app.logi.charging().hash(&mut h);
        app.logi.connected.hash(&mut h);
        app.logi.display_name().hash(&mut h);
        app.logi_transport_label().hash(&mut h);
        for historico in [
            &app.battery_history,
            &app.kb_battery_history,
            &app.ctrl_battery_history,
            &app.logi_battery_history,
            &app.s1_battery_history,
            &app.sony_battery_history,
        ] {
            historico.len().hash(&mut h);
            historico.last().hash(&mut h);
        }
        for a in &app.s1.aparelhos {
            format!("{:?}", a.familia).hash(&mut h);
            a.vid.hash(&mut h);
            a.pid.hash(&mut h);
            a.bateria.hash(&mut h);
        }
        app.headset_battery().hash(&mut h);
        app.sony.connected.hash(&mut h);
        format!("{:?}", app.sony.modelo).hash(&mut h);
        format!("{:?}", app.sony.transporte).hash(&mut h);
        app.sony.bateria.hash(&mut h);
        app.sony.carregando.hash(&mut h);
        (now_secs() / 60).hash(&mut h);
        h.finish()
    };
    let tentativa_vencida = app
        .tray_slots
        .iter()
        .any(|slot| Instant::now() >= slot.proxima_tentativa);
    if app.tray_assinatura == Some(assinatura) && !app.tray_slots.is_empty() && !tentativa_vencida {
        return app.tray_criados;
    }
    app.tray_assinatura = Some(assinatura);
    let infos = tray_infos(app);
    // Remove ícones de aparelhos que saíram da escolha ou
    // desconectaram na opção todas.
    app.tray_slots.retain(|slot| {
        infos
            .iter()
            .any(|info| info.app == slot.app && info.device == slot.device)
    });
    let mut criados = 0usize;
    for info in infos {
        let chave = format!(
            "{}-{:?}-{:?}-{:?}-{}-{}",
            info.app, info.device, info.kind, info.battery, info.charging, info.connected
        );
        let posicao = app
            .tray_slots
            .iter()
            .position(|slot| slot.app == info.app && slot.device == info.device);
        let indice = match posicao {
            Some(indice) => indice,
            None => {
                app.tray_slots.push(TraySlot {
                    app: info.app,
                    device: info.device,
                    icon: None,
                    last_key: String::new(),
                    last_tooltip: String::new(),
                    tentativas: 0,
                    proxima_tentativa: Instant::now(),
                    presente_na_bandeja: false,
                });
                app.tray_slots.len() - 1
            }
        };
        let slot = &mut app.tray_slots[indice];
        // Tooltip do Windows tem teto: corta com reticências em
        // vez de deixar o sistema cortar no meio da previsão.
        let tooltip = if info.tooltip.chars().count() > 120 {
            format!("{}…", info.tooltip.chars().take(119).collect::<String>())
        } else {
            info.tooltip.clone()
        };
        if slot.icon.is_none() && Instant::now() >= slot.proxima_tentativa {
            use tray_icon::menu::{Menu, MenuItem};
            let menu = Menu::new();
            let abrir = MenuItem::with_id("perin-abrir", t("Abrir"), true, None);
            let sair = MenuItem::with_id("perin-sair", t("Sair"), true, None);
            let _ = menu.append(&abrir);
            let _ = menu.append(&sair);
            let tamanho = tamanho_icone_bandeja();
            let rgba = if info.app {
                tray_app_rgba(tamanho)
            } else {
                tray_battery_rgba(info.device, info.kind, info.battery, info.charging, tamanho)
            };
            match tray_icon::Icon::from_rgba(rgba, tamanho as u32, tamanho as u32) {
                Ok(icon) => {
                    match tray_icon::TrayIconBuilder::new()
                        .with_id(if info.app {
                            "perin-app".to_string()
                        } else {
                            format!("perin-{:?}", info.device)
                        })
                        .with_menu(Box::new(menu))
                        .with_menu_on_left_click(false)
                        .with_tooltip(&tooltip)
                        .with_icon(icon)
                        .build()
                    {
                        Ok(tray) => {
                            // Objeto criado não prova ícone no
                            // shell: a biblioteca engole a falha
                            // do NIM_ADD esperando um
                            // TaskbarCreated que pode já ter
                            // passado. Presença só com retângulo.
                            slot.presente_na_bandeja = tray.rect().is_some();
                            slot.icon = Some(tray);
                            slot.last_key = chave.clone();
                            slot.last_tooltip = tooltip.clone();
                            slot.proxima_tentativa =
                                Instant::now() + bandeja_retry_delay(slot.tentativas);
                            registrar_abertura(&format!(
                                "icone da bandeja criado: {:?}, presente {}",
                                info.device, slot.presente_na_bandeja
                            ));
                        }
                        Err(erro) => {
                            // Tenta de novo com espera, sem
                            // depender de o estado mudar: no
                            // logon o estado do ícone do app
                            // nunca muda e a falha antiga
                            // escondia o Perin a sessão inteira.
                            slot.tentativas += 1;
                            slot.proxima_tentativa =
                                Instant::now() + bandeja_retry_delay(slot.tentativas);
                            slot.last_key = chave.clone();
                            if slot.tentativas == 1 || slot.tentativas.is_multiple_of(10) {
                                registrar_abertura(&format!(
                                    "icone da bandeja falhou {:?} tentativa {}: {erro}",
                                    info.device, slot.tentativas
                                ));
                            }
                        }
                    }
                }
                Err(erro) => {
                    slot.tentativas += 1;
                    slot.proxima_tentativa = Instant::now() + bandeja_retry_delay(slot.tentativas);
                    slot.last_key = chave.clone();
                    if slot.tentativas == 1 || slot.tentativas.is_multiple_of(10) {
                        registrar_abertura(&format!(
                            "icone da bandeja invalido tentativa {}: {erro}",
                            slot.tentativas
                        ));
                    }
                }
            }
        } else if slot.last_key != chave {
            if let Some(tray) = &slot.icon {
                let tamanho = tamanho_icone_bandeja();
                let rgba = if info.app {
                    tray_app_rgba(tamanho)
                } else {
                    tray_battery_rgba(info.device, info.kind, info.battery, info.charging, tamanho)
                };
                let falhou = match tray_icon::Icon::from_rgba(rgba, tamanho as u32, tamanho as u32)
                {
                    Ok(icon) => tray.set_icon(Some(icon)).is_err(),
                    Err(_) => true,
                };
                if falhou {
                    slot.presente_na_bandeja = false;
                    slot.proxima_tentativa = Instant::now();
                }
            }
            slot.last_key = chave;
        }
        if slot.last_tooltip != tooltip {
            let falhou = slot
                .icon
                .as_ref()
                .map(|tray| tray.set_tooltip(Some(&tooltip)).is_err())
                .unwrap_or(false);
            if falhou {
                slot.presente_na_bandeja = false;
                slot.proxima_tentativa = Instant::now();
            }
            slot.last_tooltip = tooltip;
        }
        // Vigia de presença: ícone que o shell não conhece
        // registra de novo. Cobre logon antes do Explorer,
        // TaskbarCreated perdido e Explorer reiniciado.
        if slot.icon.is_some() && Instant::now() >= slot.proxima_tentativa {
            let presente = slot
                .icon
                .as_ref()
                .map(|tray| tray.rect().is_some())
                .unwrap_or(false);
            if presente {
                if !slot.presente_na_bandeja {
                    registrar_abertura(&format!("icone da bandeja presente: {:?}", info.device));
                }
                slot.presente_na_bandeja = true;
                slot.tentativas = 0;
                slot.proxima_tentativa = Instant::now() + Duration::from_secs(10);
            } else {
                slot.presente_na_bandeja = false;
                slot.tentativas += 1;
                if let Some(tray) = &slot.icon {
                    let _ = tray.set_visible(true);
                }
                slot.proxima_tentativa = Instant::now() + bandeja_retry_delay(slot.tentativas);
                if slot.tentativas == 1 || slot.tentativas.is_multiple_of(10) {
                    registrar_abertura(&format!(
                        "icone da bandeja ausente {:?}, registrando de novo, tentativa {}",
                        info.device, slot.tentativas
                    ));
                }
            }
        }
        if slot.presente_na_bandeja {
            criados += 1;
        }
    }
    BANDEJA_PRESENTE.store(criados > 0, std::sync::atomic::Ordering::SeqCst);
    app.tray_criados = criados;
    criados
}

/// Mistura uma cor opaca sobre o pixel com cobertura `a` de 0 a
/// 1, em alfa premultiplicado. É o antisserrilhado do ícone: cada
/// forma devolve a distância até a borda e a cobertura sai dela.
fn blend_px(px: [u8; 4], cor: [u8; 3], a: f32) -> [u8; 4] {
    let a = a.clamp(0.0, 1.0);
    if a <= 0.0 {
        return px;
    }
    let alfa = px[3] as f32 / 255.0;
    let saida = a + alfa * (1.0 - a);
    if saida <= 0.0 {
        return [0, 0, 0, 0];
    }
    let canal =
        |i: usize| ((cor[i] as f32 * a + px[i] as f32 * alfa * (1.0 - a)) / saida).round() as u8;
    [canal(0), canal(1), canal(2), (saida * 255.0).round() as u8]
}

/// Cobertura de uma forma pela distância assinada até a borda,
/// negativa dentro. `ss` é a resolução interna: um pixel interno
/// de transição, sem degrau visível depois da redução.
fn cobertura(distancia: f32, ss: f32) -> f32 {
    (0.004 - distancia) * ss
}

/// Distância até um retângulo arredondado, negativa dentro.
fn dist_retangulo(
    u: f32,
    v: f32,
    cx: f32,
    cy: f32,
    meia_larg: f32,
    meia_alt: f32,
    raio: f32,
) -> f32 {
    let qx = (u - cx).abs() - (meia_larg - raio);
    let qy = (v - cy).abs() - (meia_alt - raio);
    let (ax, ay) = (qx.max(0.0), qy.max(0.0));
    (ax * ax + ay * ay).sqrt() + qx.max(qy).min(0.0) - raio
}

/// Distância aproximada até uma elipse, negativa dentro.
fn dist_elipse(u: f32, v: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    let (x, y) = ((u - cx) / rx, (v - cy) / ry);
    let k = (x * x + y * y).sqrt();
    if k == 0.0 {
        -rx.min(ry)
    } else {
        (k - 1.0) * rx.min(ry)
    }
}

/// Distância até um segmento de reta.
fn dist_segmento(u: f32, v: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let t = (((u - x1) * dx + (v - y1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (px, py) = (u - (x1 + t * dx), v - (y1 + t * dy));
    (px * px + py * py).sqrt()
}

/// Traços de cada dígito em caixa de 0 a 1, desenhados com ponta
/// redonda e traço grosso para ler em 16 e 24 px.
const TRACOS_DIGITO: [&[(f32, f32, f32, f32)]; 10] = [
    &[
        (0.0, 0.0, 1.0, 0.0),
        (1.0, 0.0, 1.0, 1.0),
        (1.0, 1.0, 0.0, 1.0),
        (0.0, 1.0, 0.0, 0.0),
    ],
    &[
        (0.25, 0.18, 0.62, 0.0),
        (0.62, 0.0, 0.62, 1.0),
        (0.2, 1.0, 0.95, 1.0),
    ],
    &[
        (0.05, 0.12, 0.35, 0.0),
        (0.35, 0.0, 0.8, 0.0),
        (0.8, 0.0, 0.95, 0.15),
        (0.95, 0.15, 0.05, 0.92),
        (0.05, 1.0, 0.98, 1.0),
    ],
    &[
        (0.05, 0.05, 0.85, 0.0),
        (0.85, 0.0, 0.6, 0.48),
        (0.35, 0.5, 0.85, 0.5),
        (0.85, 0.5, 0.95, 0.85),
        (0.95, 0.9, 0.7, 1.0),
        (0.05, 0.95, 0.7, 1.0),
    ],
    &[
        (0.75, 1.0, 0.75, 0.0),
        (0.75, 0.0, 0.02, 0.68),
        (0.02, 0.68, 0.98, 0.68),
    ],
    &[
        (0.92, 0.0, 0.08, 0.0),
        (0.08, 0.0, 0.08, 0.45),
        (0.08, 0.45, 0.78, 0.45),
        (0.9, 0.55, 0.9, 0.88),
        (0.9, 0.95, 0.65, 1.0),
        (0.05, 0.95, 0.65, 1.0),
    ],
    &[
        (0.88, 0.08, 0.45, 0.0),
        (0.45, 0.0, 0.08, 0.35),
        (0.08, 0.35, 0.08, 0.85),
        (0.08, 0.95, 0.3, 1.0),
        (0.3, 1.0, 0.75, 1.0),
        (0.92, 0.85, 0.92, 0.62),
        (0.92, 0.5, 0.7, 0.45),
        (0.08, 0.5, 0.7, 0.45),
    ],
    &[(0.02, 0.0, 0.98, 0.0), (0.98, 0.0, 0.45, 1.0)],
    &[
        (0.2, 0.0, 0.8, 0.0),
        (0.95, 0.12, 0.95, 0.38),
        (0.8, 0.5, 0.2, 0.5),
        (0.05, 0.38, 0.05, 0.12),
        (0.05, 0.62, 0.05, 0.88),
        (0.2, 1.0, 0.8, 1.0),
        (0.95, 0.88, 0.95, 0.62),
    ],
    &[
        (0.12, 0.92, 0.55, 1.0),
        (0.55, 1.0, 0.92, 0.65),
        (0.92, 0.65, 0.92, 0.15),
        (0.92, 0.05, 0.7, 0.0),
        (0.7, 0.0, 0.25, 0.0),
        (0.08, 0.15, 0.08, 0.38),
        (0.08, 0.5, 0.3, 0.55),
        (0.92, 0.5, 0.3, 0.55),
    ],
];

/// Ícone circular de bateria da bandeja, desenhado em resolução
/// interna quatro vezes maior e reduzido por média premultiplicada
/// para o tamanho pedido, que a bandeja mostra em 16 ou 24 px.
/// Silhueta cheia e grande do aparelho, mouse, teclado ou
/// controle, anel proporcional na cor do nível, percentual em
/// traço grosso embaixo e selo de raio quando carregando. O disco
/// escuro com contorno claro lê em barra clara e escura.
/// Tamanho exato que a bandeja usa na escala atual, para o
/// Windows não reduzir um ícone grande com perda. SM_CXSMICON.
fn tamanho_icone_bandeja() -> usize {
    #[cfg(windows)]
    unsafe {
        extern "system" {
            fn GetSystemMetrics(indice: i32) -> i32;
        }
        let t = GetSystemMetrics(49);
        if t > 0 {
            return (t as usize).clamp(16, 64);
        }
    }
    32
}

/// Ícone próprio do Perin na bandeja: engrenagem verde-água em
/// disco escuro, sempre presente com abrir e sair, independente
/// dos ícones de bateria. Mesmo desenho e superamostragem deles.
fn tray_app_rgba(size: usize) -> Vec<u8> {
    const SUPER: usize = 8;
    let ss = size * SUPER;
    let ssf = ss as f32;
    let teal: [u8; 3] = [0x35, 0xe0, 0xb0];
    let escuro: [u8; 3] = [0x0b, 0x15, 0x24];
    let mut grande = vec![0u8; ss * ss * 4];
    for y in 0..ss {
        let v = (y as f32 + 0.5) / ssf;
        for x in 0..ss {
            let u = (x as f32 + 0.5) / ssf;
            let (du, dv) = (u - 0.5, v - 0.5);
            let r = (du * du + dv * dv).sqrt();
            let mut px = [0u8; 4];
            px = blend_px(px, escuro, cobertura(r - 0.495, ssf));
            let anel = cobertura(r - 0.485, ssf).clamp(0.0, 1.0)
                * cobertura(0.415 - r, ssf).clamp(0.0, 1.0);
            px = blend_px(px, teal, anel);
            let contorno = cobertura(r - 0.498, ssf).clamp(0.0, 1.0)
                * cobertura(0.488 - r, ssf).clamp(0.0, 1.0);
            px = blend_px(px, [0xdf, 0xe6, 0xf5], contorno * 0.9);
            // Engrenagem de oito dentes: raio externo maior nos
            // dentes, corpo cheio e furo escuro no centro.
            let angulo = dv.atan2(du);
            let dente = (angulo * 8.0).cos() > 0.35;
            let externo = if dente { 0.345 } else { 0.275 };
            let engrenagem = (r - externo).max(0.115 - r);
            px = blend_px(px, teal, cobertura(engrenagem, ssf));
            let i = (y * ss + x) * 4;
            grande[i..i + 4].copy_from_slice(&px);
        }
    }
    let mut rgba = vec![0u8; size * size * 4];
    let amostras = (SUPER * SUPER) as f32;
    for y in 0..size {
        for x in 0..size {
            let mut soma = [0f32; 4];
            for dy in 0..SUPER {
                for dx in 0..SUPER {
                    let i = ((y * SUPER + dy) * ss + x * SUPER + dx) * 4;
                    let alfa = grande[i + 3] as f32 / 255.0;
                    for c in 0..3 {
                        soma[c] += grande[i + c] as f32 * alfa;
                    }
                    soma[3] += alfa;
                }
            }
            let alfa = soma[3] / amostras;
            let i = (y * size + x) * 4;
            if alfa > 0.0 {
                for c in 0..3 {
                    rgba[i + c] = (soma[c] / amostras / alfa).round() as u8;
                }
                rgba[i + 3] = (alfa * 255.0).round() as u8;
            }
        }
    }
    rgba
}

fn tray_battery_rgba(
    device: Device,
    kind: logitech::Kind,
    battery: Option<u8>,
    charging: bool,
    size: usize,
) -> Vec<u8> {
    const SUPER: usize = 8;
    let ss = size * SUPER;
    let ssf = ss as f32;
    let nivel_cor: [u8; 3] = match battery {
        None => [0x5b, 0x63, 0x78],
        Some(b) if b <= 20 && !charging => [0xff, 0x5c, 0x5c],
        Some(b) if b <= 50 && !charging => [0xff, 0xd1, 0x66],
        Some(_) => [0x35, 0xe0, 0xb0],
    };
    let fracao = battery.map(|b| b as f32 / 100.0).unwrap_or(0.0);
    let branco: [u8; 3] = [0xf2, 0xf5, 0xff];
    let escuro: [u8; 3] = [0x0b, 0x15, 0x24];
    let trilho: [u8; 3] = [0x24, 0x33, 0x42];
    let mut grande = vec![0u8; ss * ss * 4];
    for y in 0..ss {
        let v = (y as f32 + 0.5) / ssf;
        for x in 0..ss {
            let u = (x as f32 + 0.5) / ssf;
            let (du, dv) = (u - 0.5, v - 0.5);
            let r = (du * du + dv * dv).sqrt();
            let mut px = [0u8; 4];
            // Disco.
            px = blend_px(px, escuro, cobertura(r - 0.495, ssf));
            // Anel: trilho apagado e arco do nível a partir do
            // topo, no sentido horário.
            let anel = cobertura(r - 0.485, ssf).clamp(0.0, 1.0)
                * cobertura(0.415 - r, ssf).clamp(0.0, 1.0);
            if anel > 0.0 {
                px = blend_px(px, trilho, anel);
                let mut angulo = du.atan2(-dv) / std::f32::consts::TAU;
                if angulo < 0.0 {
                    angulo += 1.0;
                }
                if battery.is_some() && angulo <= fracao {
                    px = blend_px(px, nivel_cor, anel);
                }
            }
            // Contorno claro fino na borda do disco.
            let contorno = cobertura(r - 0.498, ssf).clamp(0.0, 1.0)
                * cobertura(0.488 - r, ssf).clamp(0.0, 1.0);
            px = blend_px(px, [0xdf, 0xe6, 0xf5], contorno * 0.9);
            // Silhueta cheia do aparelho, grande o bastante para
            // reconhecer em 16 px.
            let glifo = match (device, kind) {
                (Device::Logitech, logitech::Kind::ReceiverOnly) => {
                    // Dongle: plugue em cima e corpo embaixo.
                    dist_retangulo(u, v, 0.5, 0.24, 0.11, 0.07, 0.02)
                        .min(dist_retangulo(u, v, 0.5, 0.44, 0.17, 0.15, 0.05))
                }
                (Device::Logitech, logitech::Kind::Keyboard) | (Device::Keyboard, _) => {
                    dist_retangulo(u, v, 0.5, 0.385, 0.30, 0.165, 0.045)
                }
                (Device::Logitech, logitech::Kind::Other(_))
                | (Device::Logitech, logitech::Kind::Unknown) => {
                    dist_retangulo(u, v, 0.5, 0.385, 0.24, 0.17, 0.06)
                }
                (Device::Headset, _) | (Device::Logitech, logitech::Kind::Headset) => {
                    // Arco com conchas dos dois lados.
                    ((u - 0.5).powi(2) + (v - 0.42).powi(2)).sqrt() - 0.24
                }
                (Device::Webcam, _) | (Device::Microfone, _) | (Device::Powerplay, _) => {
                    dist_retangulo(u, v, 0.5, 0.385, 0.24, 0.17, 0.06)
                }
                (Device::Controller, _) | (Device::Sony, _) => {
                    dist_retangulo(u, v, 0.5, 0.36, 0.27, 0.14, 0.07)
                        .min(dist_segmento(u, v, 0.30, 0.42, 0.205, 0.565) - 0.075)
                        .min(dist_segmento(u, v, 0.70, 0.42, 0.795, 0.565) - 0.075)
                }
                _ => dist_elipse(u, v, 0.5, 0.375, 0.145, 0.205).max(v - 0.575),
            };
            px = blend_px(px, branco, cobertura(glifo, ssf));
            // Detalhes escuros dentro da silhueta.
            let detalhe = match (device, kind) {
                (Device::Logitech, logitech::Kind::ReceiverOnly) => {
                    ((u - 0.5).powi(2) + (v - 0.40).powi(2)).sqrt() - 0.045
                }
                (Device::Logitech, logitech::Kind::Other(_))
                | (Device::Logitech, logitech::Kind::Unknown) => {
                    ((u - 0.5).powi(2) + (v - 0.385).powi(2)).sqrt() - 0.07
                }
                (Device::Logitech, logitech::Kind::Keyboard) => {
                    let mut d = dist_retangulo(u, v, 0.5, 0.475, 0.17, 0.032, 0.010);
                    for yy in [0.295, 0.385] {
                        for i in 0..5 {
                            let xx = 0.295 + i as f32 * 0.1025;
                            d = d.min(dist_retangulo(u, v, xx, yy, 0.036, 0.032, 0.010));
                        }
                    }
                    d
                }
                (Device::Mouse, _) | (Device::Logitech, logitech::Kind::Mouse) => {
                    dist_retangulo(u, v, 0.5, 0.285, 0.028, 0.075, 0.028)
                        .min(dist_segmento(u, v, 0.5, 0.175, 0.5, 0.33) - 0.011)
                }
                (Device::Keyboard, _) => {
                    let mut d = dist_retangulo(u, v, 0.5, 0.475, 0.17, 0.032, 0.010)
                        .min(dist_retangulo(u, v, 0.255, 0.475, 0.036, 0.032, 0.010))
                        .min(dist_retangulo(u, v, 0.745, 0.475, 0.036, 0.032, 0.010));
                    for yy in [0.295, 0.385] {
                        for i in 0..5 {
                            let xx = 0.295 + i as f32 * 0.1025;
                            d = d.min(dist_retangulo(u, v, xx, yy, 0.036, 0.032, 0.010));
                        }
                    }
                    d
                }
                (Device::Headset, _) | (Device::Logitech, logitech::Kind::Headset) => {
                    // Vazio interno do arco, sobrando arco e conchas.
                    let vazio = ((u - 0.5).powi(2) + (v - 0.44).powi(2)).sqrt() - 0.155;
                    let concha_esq = dist_retangulo(u, v, 0.27, 0.47, 0.055, 0.10, 0.03);
                    let concha_dir = dist_retangulo(u, v, 0.73, 0.47, 0.055, 0.10, 0.03);
                    vazio.max(-concha_esq.min(concha_dir) - 0.02)
                }
                (Device::Webcam, _) | (Device::Microfone, _) | (Device::Powerplay, _) => {
                    ((u - 0.5).powi(2) + (v - 0.385).powi(2)).sqrt() - 0.07
                }
                (Device::Controller, _) | (Device::Sony, _) => {
                    dist_retangulo(u, v, 0.375, 0.375, 0.024, 0.075, 0.012)
                        .min(dist_retangulo(u, v, 0.375, 0.375, 0.075, 0.024, 0.012))
                        .min(((u - 0.625).powi(2) + (v - 0.325).powi(2)).sqrt() - 0.034)
                        .min(((u - 0.69).powi(2) + (v - 0.395).powi(2)).sqrt() - 0.034)
                }
            };
            px = blend_px(px, escuro, cobertura(detalhe, ssf));
            if device == Device::Sony {
                let lightbar = dist_retangulo(u, v, 0.5, 0.245, 0.13, 0.018, 0.009);
                px = blend_px(px, [0x3b, 0x82, 0xf6], cobertura(lightbar, ssf));
            }
            // Percentual em traço grosso, menor com três dígitos
            // para não encostar no anel.
            let numero = match battery {
                Some(b) => {
                    let texto = b.to_string();
                    let (altura, largura_rel) = if texto.len() >= 3 {
                        (0.155, 0.50)
                    } else {
                        (0.205, 0.62)
                    };
                    let largura = altura * largura_rel;
                    let espaco = altura * 0.16;
                    let total = texto.len() as f32 * largura + (texto.len() - 1) as f32 * espaco;
                    let x0 = 0.5 - total / 2.0;
                    let y0 = if texto.len() >= 3 { 0.69 } else { 0.655 };
                    let mut d = f32::MAX;
                    for (i, digito) in texto.bytes().enumerate() {
                        let ox = x0 + i as f32 * (largura + espaco);
                        for &(a1, b1, a2, b2) in TRACOS_DIGITO[(digito - b'0') as usize] {
                            d = d.min(
                                dist_segmento(
                                    u,
                                    v,
                                    ox + a1 * largura,
                                    y0 + b1 * altura,
                                    ox + a2 * largura,
                                    y0 + b2 * altura,
                                ) - if texto.len() >= 3 { 0.022 } else { 0.026 },
                            );
                        }
                    }
                    d
                }
                // Dois traços: sem leitura, sem número inventado.
                None => {
                    dist_segmento(u, v, 0.38, 0.75, 0.46, 0.75)
                        .min(dist_segmento(u, v, 0.54, 0.75, 0.62, 0.75))
                        - 0.02
                }
            };
            px = blend_px(px, nivel_cor, cobertura(numero, ssf));
            if charging {
                // Selo amarelo com raio escuro no canto superior.
                let selo = ((u - 0.79).powi(2) + (v - 0.20).powi(2)).sqrt() - 0.115;
                px = blend_px(px, [0xff, 0xd1, 0x66], cobertura(selo, ssf));
                let raio = dist_segmento(u, v, 0.815, 0.125, 0.755, 0.215)
                    .min(dist_segmento(u, v, 0.755, 0.215, 0.80, 0.215))
                    .min(dist_segmento(u, v, 0.80, 0.215, 0.765, 0.285))
                    - 0.022;
                px = blend_px(px, escuro, cobertura(raio, ssf));
            }
            let i = (y * ss + x) * 4;
            grande[i..i + 4].copy_from_slice(&px);
        }
    }
    // Redução por média premultiplicada: a borda transparente não
    // escurece nem clareia o contorno.
    let mut rgba = vec![0u8; size * size * 4];
    let amostras = (SUPER * SUPER) as f32;
    for y in 0..size {
        for x in 0..size {
            let mut soma = [0f32; 4];
            for dy in 0..SUPER {
                for dx in 0..SUPER {
                    let i = ((y * SUPER + dy) * ss + x * SUPER + dx) * 4;
                    let alfa = grande[i + 3] as f32 / 255.0;
                    for c in 0..3 {
                        soma[c] += grande[i + c] as f32 * alfa;
                    }
                    soma[3] += alfa;
                }
            }
            let alfa = soma[3] / amostras;
            let i = (y * size + x) * 4;
            if alfa > 0.0 {
                for c in 0..3 {
                    rgba[i + c] = (soma[c] / amostras / alfa).round() as u8;
                }
                rgba[i + 3] = (alfa * 255.0).round() as u8;
            }
        }
    }
    rgba
}

fn main() {
    // Primeira coisa do processo, antes de qualquer outra: se nem
    // esta linha aparecer, o executável morreu antes do main.
    registrar_abertura("abertura iniciada");
    std::panic::set_hook(Box::new(|info| {
        registrar_abertura(&format!("panico: {info}"));
    }));
    registrar_aumid();
    // --minimized lido antes de tudo e instância única antes de
    // configuração e autocura, auditoria A: segunda abertura
    // minimizada sai em silêncio sem sinalizar mostrar e sem
    // autocura antes; segunda normal sinaliza a existente e
    // espera, sem abrir outra por demora.
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    #[cfg(windows)]
    instancia_unica(start_minimized);
    let (settings, config_existia, config_ilegivel) = Settings::load();
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(format!("{}:Zone.Identifier", exe.to_string_lossy()));
    }
    let autostart = autocura_autostart(&settings, config_existia, config_ilegivel);
    // Sem DirectComposition: com WS_EX_NOREDIRECTIONBITMAP a janela
    // escondida deixava uma moldura transparente enorme com sombra
    // sobre a área de trabalho, igual ao protótipo do Farol. Com a
    // troca normal do HWND, esconder some de verdade. Chave lida na
    // fonte do GPUI vendorizado, platform/windows/platform.rs.
    #[cfg(windows)]
    std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
    VISIBILIDADE_DESEJADA.store(!start_minimized, std::sync::atomic::Ordering::SeqCst);
    #[cfg(windows)]
    {
        NASCEU_ESCONDIDA.store(start_minimized, std::sync::atomic::Ordering::SeqCst);
        AUXILIARES_ATE.store(now_secs() + 10, std::sync::atomic::Ordering::SeqCst);
    }
    apply_preference(&settings.language);
    CLOSE_TO_TRAY.store(settings.close_to_tray, std::sync::atomic::Ordering::SeqCst);
    Application::new().run(move |cx: &mut App| {
        // Fonte Inter embutida, a mesma da interface anterior.
        let _ = cx.text_system().add_fonts(vec![
            std::borrow::Cow::Borrowed(
                &include_bytes!(concat!(env!("OUT_DIR"), "/Inter-Regular.otf"))[..],
            ),
            std::borrow::Cow::Borrowed(
                &include_bytes!(concat!(env!("OUT_DIR"), "/Inter-SemiBold.otf"))[..],
            ),
            std::borrow::Cow::Borrowed(
                &include_bytes!(concat!(env!("OUT_DIR"), "/Inter-Bold.otf"))[..],
            ),
        ]);
        let bounds = Bounds::centered(None, size(px(JANELA_LARGURA), px(JANELA_ALTURA)), cx);
        let janela = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Perin".into()),
                        ..Default::default()
                    }),
                    is_resizable: false,
                    show: !start_minimized,
                    focus: !start_minimized,
                    window_min_size: Some(size(px(JANELA_LARGURA), px(JANELA_ALTURA))),
                    ..Default::default()
                },
                |window, cx| {
                    #[cfg(windows)]
                    guardar_hwnd(window);
                    window.on_window_should_close(cx, |_, _| {
                        if CLOSE_TO_TRAY.load(std::sync::atomic::Ordering::SeqCst)
                            && BANDEJA_PRESENTE.load(std::sync::atomic::Ordering::SeqCst)
                        {
                            mostrar_janela(false);
                            false
                        } else if CLOSE_TO_TRAY.load(std::sync::atomic::Ordering::SeqCst) {
                            // Sem bandeja presente, fechar não
                            // esconde: janela fica aberta, com
                            // saída visível, em vez de processo
                            // invisível preso.
                            registrar_abertura(
                                "fechar sem bandeja presente, janela mantida aberta",
                            );
                            false
                        } else {
                            std::process::exit(0);
                        }
                    });
                    if start_minimized {
                        mostrar_janela(false);
                    }
                    cx.new(|cx| {
                        let mut app = Perin::new(cx, settings, autostart);
                        #[cfg(windows)]
                        {
                            // Bandeja conferida já na abertura,
                            // inclusive no início minimizado: sem
                            // ícone o app pareceria não ter iniciado.
                            let criados = atualizar_bandeja(&mut app);
                            registrar_abertura(&format!(
                                "bandeja conferida na abertura: {criados} icone(s)"
                            ));
                            if criados == 0 {
                                app.notice = Some((None, false,
                                    t("Não consegui criar o ícone da bandeja. Fechar pode esconder o Perin sem saída visível.")
                                        .into(),
                                ));
                            }
                        }
                        app
                    })
                },
            )
            .expect("abrir a janela do Perin");
        let _ = janela;
        #[cfg(windows)]
        {
            esconder_auxiliares();
            std::thread::spawn(|| {
                for _ in 0..100 {
                    esconder_auxiliares();
                    // Início minimizado sem flash: o GPUI pode
                    // mostrar a janela depois do primeiro quadro;
                    // enquanto ninguém pediu para abrir, reesconde.
                    if !visibilidade_desejada() {
                        let hwnd = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
                        if hwnd != 0
                            && unsafe {
                                win::IsWindowVisible(hwnd) != 0 || win::IsIconic(hwnd) != 0
                            }
                        {
                            mostrar_janela(false);
                        }
                    }
                    std::thread::sleep(Duration::from_millis(30));
                }
            });
        }
        registrar_abertura("janela aberta");
        if !start_minimized {
            cx.activate(true);
        }
    });
}

/// Atualização sem brigar com a origem: pacote da Microsoft
/// Store atualiza pela loja, abrindo a loja e sem baixar
/// instalador do GitHub por cima do pacote. Sem pacote, verifica
/// a versão nova no GitHub e, havendo, baixa o instalador
/// Perin-<versão>-instalador.exe do repositório mantido por
/// compatibilidade e abre no mesmo escopo já instalado, só
/// usuário atual ou todos os usuários, sem trocar de escopo em
/// silêncio nem duplicar. Escopo desconhecido, executável solto,
/// abre o instalador perguntando. Nunca termina só no aviso de
/// que há versão nova: tamanho conferido, erro com motivo e
/// tentar de novo pelo mesmo botão.
/// Atualização completa fora da interface, auditoria B:
/// loja abre a página do produto, origem desconhecida e
/// escopo duplicado não baixam nada, GitHub baixa com
/// progresso visível, prazo máximo, temporário único,
/// conferência de tamanho e de hash sha256 quando o asset
/// publica digest, recusando abrir se divergir. Falha em
/// qualquer ponto deixa o mesmo botão pronto para tentar de
/// novo. Na bandeja, o instalador recebe o sinal de
/// minimizado e relança minimizado.
fn update_flow(tx: std::sync::mpsc::Sender<AtualizacaoMsg>, minimizado: bool) {
    let fim = |tx: &std::sync::mpsc::Sender<AtualizacaoMsg>, status: String| {
        let _ = tx.send(AtualizacaoMsg::Fim(status));
    };
    match origem_instalacao() {
        OrigemInstalacao::Pacote => {
            open_url(atualizacao::LOJA_PRODUTO_URL);
            fim(
                &tx,
                t("Instalado pela Microsoft Store: a atualização é pela loja, sem baixar instalador do GitHub. Abri a página do Perin na Microsoft Store para você atualizar por lá.")
                    .into(),
            );
            return;
        }
        OrigemInstalacao::Desconhecida(codigo) => {
            fim(
                &tx,
                tf(
                    "Não consegui confirmar se esta instalação é da Microsoft Store (erro {}). Nada foi baixado; tente de novo.",
                    &[&codigo.to_string()],
                ),
            );
            return;
        }
        OrigemInstalacao::SemPacote => {}
    }
    let escopo = resolver_escopo();
    if escopo == ResolucaoEscopo::Duplicado {
        fim(
            &tx,
            t("Achei o Perin instalado para você e para todos os usuários ao mesmo tempo. Nada foi baixado: desinstale um dos dois para não duplicar a instalação.")
                .into(),
        );
        return;
    }
    // Agente com prazos: conexão e leitura sem pendurar para
    // sempre, e prazo total do download conferido bloco a
    // bloco mais abaixo.
    let agente = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(15))
        .build();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = agente.get(&url).set("User-Agent", "Perin").call();
    let json: serde_json::Value = match response {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(_) => {
                fim(&tx, t("Não consegui ler a resposta do GitHub.").into());
                return;
            }
        },
        Err(ureq::Error::Status(404, _)) => {
            fim(&tx, tf("versão {}, a mais nova publicada", &[VERSION]));
            return;
        }
        Err(_) => {
            fim(
                &tx,
                t("Sem ligação com o GitHub agora. Tente de novo depois.").into(),
            );
            return;
        }
    };
    let tag = json["tag_name"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches('v')
        .to_string();
    if !is_newer(&tag, VERSION) {
        fim(&tx, tf("versão {}, a mais nova", &[VERSION]));
        return;
    }
    let assets = json["assets"].as_array();
    let asset = assets.and_then(|assets| {
        assets
            .iter()
            .find(|a| {
                a["name"]
                    .as_str()
                    .map(|n| {
                        n.to_lowercase().starts_with("perin-")
                            && n.to_lowercase().contains("instalador")
                            && n.ends_with(".exe")
                    })
                    .unwrap_or(false)
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    a["name"]
                        .as_str()
                        .map(|n| n.to_lowercase().contains("instalador") && n.ends_with(".exe"))
                        .unwrap_or(false)
                })
            })
    });
    let Some(asset) = asset else {
        fim(
            &tx,
            tf("Há a versão {}, mas sem instalador na publicação.", &[&tag]),
        );
        return;
    };
    let Some(download_url) = asset["browser_download_url"].as_str() else {
        fim(
            &tx,
            tf("Há a versão {}, mas sem instalador na publicação.", &[&tag]),
        );
        return;
    };
    let file_name = asset["name"]
        .as_str()
        .unwrap_or("Perin-instalador.exe")
        .to_string();
    let tamanho_esperado = asset["size"].as_u64().unwrap_or(0);
    let digest_esperado = atualizacao::digest_sha256_publicado(asset["digest"].as_str());
    // Temporário único: duas tentativas nunca brigam pelo
    // mesmo arquivo, e arquivo velho de tentativa anterior
    // nunca é aberto como se fosse o novo.
    let dest = std::env::temp_dir().join(atualizacao::nome_temporario(
        &file_name,
        now_secs(),
        std::process::id(),
    ));
    let inicio_download = Instant::now();
    let resposta = agente.get(download_url).set("User-Agent", "Perin").call();
    let mut reader = match resposta {
        Ok(r) => r.into_reader(),
        Err(_) => {
            fim(
                &tx,
                t("Não consegui baixar o instalador da versão nova. Tente de novo pelo mesmo botão.")
                    .into(),
            );
            return;
        }
    };
    let mut file = match std::fs::File::create(&dest) {
        Ok(f) => f,
        Err(_) => {
            fim(&tx, t("Não consegui guardar o instalador baixado.").into());
            return;
        }
    };
    use std::io::{Read, Write};
    let mut hash = atualizacao::Sha256::new();
    let mut baixado: u64 = 0;
    let mut bloco = [0u8; 64 * 1024];
    let mut ultimo_percentual: Option<u8> = None;
    loop {
        if inicio_download.elapsed() > atualizacao::PRAZO_DOWNLOAD {
            drop(file);
            let _ = std::fs::remove_file(&dest);
            fim(
                &tx,
                t("O download do instalador passou do prazo e foi interrompido. Nada foi aberto; tente de novo pelo mesmo botão.")
                    .into(),
            );
            return;
        }
        match reader.read(&mut bloco) {
            Ok(0) => break,
            Ok(n) => {
                if file.write_all(&bloco[..n]).is_err() {
                    drop(file);
                    let _ = std::fs::remove_file(&dest);
                    fim(&tx, t("Não consegui guardar o instalador baixado.").into());
                    return;
                }
                hash.alimentar(&bloco[..n]);
                baixado += n as u64;
                let percentual = atualizacao::percentual_download(baixado, tamanho_esperado);
                if percentual != ultimo_percentual {
                    ultimo_percentual = percentual;
                    let _ = tx.send(AtualizacaoMsg::Progresso {
                        percentual,
                        texto: match percentual {
                            Some(p) => tf(
                                "baixando o instalador da versão {}: {}%",
                                &[&tag, &p.to_string()],
                            ),
                            None => tf("baixando o instalador da versão {}…", &[&tag]),
                        },
                    });
                }
            }
            Err(_) => {
                drop(file);
                let _ = std::fs::remove_file(&dest);
                fim(
                    &tx,
                    t("O download do instalador falhou no meio. Nada foi aberto; tente de novo pelo mesmo botão.")
                        .into(),
                );
                return;
            }
        }
    }
    drop(file);
    if tamanho_esperado > 0 && baixado != tamanho_esperado {
        let _ = std::fs::remove_file(&dest);
        fim(
            &tx,
            tf(
                "O instalador baixado veio com tamanho diferente do publicado, {} de {} bytes. Nada foi aberto; tente de novo pelo mesmo botão.",
                &[&baixado.to_string(), &tamanho_esperado.to_string()],
            ),
        );
        return;
    }
    if let Some(esperado) = digest_esperado {
        let calculado = hash.hex_final();
        if calculado != esperado {
            let _ = std::fs::remove_file(&dest);
            fim(
                &tx,
                t("O instalador baixado não confere com o hash sha256 publicado. Nada foi aberto; tente de novo pelo mesmo botão.")
                    .into(),
            );
            return;
        }
    }
    let mut argumentos: Vec<&str> = Vec::new();
    if let ResolucaoEscopo::Conhecido(escopo) = escopo {
        argumentos.push(escopo.argumento());
    }
    if minimizado {
        argumentos.push("/PERINMINIMIZED=1");
    }
    match abrir_instalador(&dest, &argumentos) {
        Ok(()) => fim(
            &tx,
            match escopo {
                ResolucaoEscopo::Conhecido(escopo) => tf(
                    "Instalador da versão {} baixado, conferido e aberto no mesmo escopo instalado: {}. Feche o Perin pela bandeja se ele pedir.",
                    &[&tag, escopo.rotulo()],
                ),
                _ => tf(
                    "Instalador da versão {} baixado, conferido e aberto. Feche o Perin pela bandeja se ele pedir.",
                    &[&tag],
                ),
            },
        ),
        Err(_) => fim(
            &tx,
            tf(
                "Instalador da versão {} baixado e conferido, mas não consegui abrir. Tente de novo pelo mesmo botão.",
                &[&tag],
            ),
        ),
    }
}

/// Abre o instalador baixado já com o argumento do escopo
/// instalado. Direto pelo executável, sem cmd no meio, para o
/// argumento chegar inteiro e a falha de abertura aparecer em
/// vez de a tela dizer que abriu.
fn abrir_instalador(caminho: &std::path::Path, argumentos: &[&str]) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new(caminho)
            .args(argumentos)
            .spawn()
            .map(|_| ())
            .map_err(|erro| erro.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = argumentos;
        open_file(caminho);
        Ok(())
    }
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split('.')
            .map(|p| p.trim().parse().unwrap_or(0))
            .collect()
    };
    parse(candidate) > parse(current)
}

fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn open_file(path: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", &path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

fn battery_history_path(nome: &str) -> std::path::PathBuf {
    Settings::dir().join(nome)
}

fn load_battery_history(nome: &str) -> Vec<(u64, u8, bool)> {
    // Pasta nova primeiro, antiga do GearFree como reserva da
    // renomeação, para a previsão aprendida não recomeçar do zero.
    for caminho in [
        battery_history_path(nome),
        Settings::dir_antiga().join(nome),
    ] {
        if let Ok(texto) = std::fs::read_to_string(&caminho) {
            if let Ok(historico) = serde_json::from_str(&texto) {
                return historico;
            }
        }
    }
    Vec::new()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Carregando do K86, lógica pura: evidência de cabo, presença
/// enumerada ou bateria subindo pelo receptor, e bateria
/// diferente de 100. Sem leitura o estado carregando aparece
/// sem percentual inventado, porque no modo 2,4 GHz com cabo o
/// nível pode vir zero justamente durante a carga. Com 100 é
/// carga completa e sem evidência nunca carrega.
#[cfg(test)]
fn kb_carregando(cabo_presente: bool, bateria: Option<u8>) -> bool {
    cabo_presente && bateria != Some(100)
}

/// Transição de retirada do cabo: estava presente e sumiu.
/// É o sinal que encerra o carregando inferido na hora, sem
/// esperar a bateria cair, em todos os dispositivos.
fn cabo_retirado(antes: bool, agora: bool) -> bool {
    antes && !agora
}

/// Subida de bateria como evidência de carga, lógica pura.
/// Um ponto só não basta: a leitura pelo receptor treme um
/// ponto para cima e para baixo em uso normal, e um ponto
/// ligava o carregando inferido sem cabo nenhum, preso até a
/// próxima queda. Carregando de verdade sobe sem parar, então
/// a evidência é subir dois pontos desde a menor leitura
/// depois da última queda. Queda encerra na hora e vira a
/// base nova. Igual mantém o estado. Devolve o estado novo
/// do carregando inferido, ou nada para manter o atual.
fn observar_subida(base: &mut Option<u8>, anterior: Option<u8>, nivel: u8) -> Option<bool> {
    match anterior {
        None => {
            *base = Some(nivel);
            None
        }
        Some(prev) if nivel < prev => {
            *base = Some(nivel);
            Some(false)
        }
        Some(prev) if nivel > prev => {
            let b = base.unwrap_or(prev).min(prev);
            *base = Some(b);
            (nivel >= b.saturating_add(2)).then_some(true)
        }
        Some(_) => {
            if base.is_none() {
                *base = Some(nivel);
            }
            None
        }
    }
}

/// Bytes para GiB arredondado, como o llround da fonte aberta
/// das estatísticas 0x22, nunca truncado, com teto do u16 do
/// pacote.
#[cfg_attr(not(windows), allow(dead_code))]
fn gib_arredondado(bytes: u64) -> u16 {
    const GIB: u64 = 1024 * 1024 * 1024;
    ((bytes.saturating_add(GIB / 2)) / GIB).min(u16::MAX as u64) as u16
}

/// Percentual de CPU entre duas leituras de tempos do sistema,
/// sem bloquear esperando: quem chama guarda a leitura anterior
/// e mede no intervalo natural do envio, um segundo.
#[cfg_attr(not(windows), allow(dead_code))]
fn cpu_percentual_delta(
    idle1: u64,
    kernel1: u64,
    user1: u64,
    idle2: u64,
    kernel2: u64,
    user2: u64,
) -> u8 {
    let total = kernel2
        .saturating_sub(kernel1)
        .saturating_add(user2.saturating_sub(user1));
    let idle = idle2.saturating_sub(idle1).min(total);
    ((total - idle) * 100)
        .checked_div(total)
        .unwrap_or(0)
        .min(100) as u8
}

/// Históricos de bateria unificados, otimização 4: os seis
/// aparelhos registram pelo mesmo gravador, com gravações
/// juntadas, escrita atômica fora da interface e a mesma regra
/// de amostra de sempre. Só leitura nova entra; valor mantido
/// de leitura antiga nunca vira amostra nova.
fn record_battery(st: &mut Perin) {
    let Some(b) = st.mouse.battery else { return };
    let cable = st.charging();
    bateria::registrar(
        &mut st.battery_history,
        "battery-history.json",
        now_secs(),
        b,
        cable,
    );
}

fn record_kb_battery(st: &mut Perin, b: u8) {
    let cable = st.kb_charging();
    bateria::registrar(
        &mut st.kb_battery_history,
        "battery-history-k86.json",
        now_secs(),
        b,
        cable,
    );
}

fn record_ctrl_battery(st: &mut Perin, b: u8) {
    let carregando = st.ctrl.charging;
    bateria::registrar(
        &mut st.ctrl_battery_history,
        "battery-history-pro3.json",
        now_secs(),
        b,
        carregando,
    );
}

fn record_logi_battery(st: &mut Perin, b: u8) {
    let carregando = st.logi.charging();
    bateria::registrar(
        &mut st.logi_battery_history,
        "battery-history-logitech.json",
        now_secs(),
        b,
        carregando,
    );
}

fn record_s1_battery(st: &mut Perin, b: u8) {
    bateria::registrar(
        &mut st.s1_battery_history,
        "battery-history-headset.json",
        now_secs(),
        b,
        false,
    );
}

/// Sony: só percentual lido do aparelho entra, com a marca de
/// carregando lida junto, no histórico próprio.
fn record_sony_battery(st: &mut Perin, b: u8) {
    let carregando = st.sony.carregando;
    bateria::registrar(
        &mut st.sony_battery_history,
        "battery-history-sony.json",
        now_secs(),
        b,
        carregando,
    );
}

/// Previsão aprendida genérica por aparelho, com histórico
/// próprio: soma as quedas fora do cabo e divide pelas horas
/// observadas, com peso maior para as recentes; carregando, usa
/// a velocidade de carga real aprendida. Sem dados suficientes,
/// reserva rotulada como aprendendo, nunca fator fixo fingindo
/// leitura. Aparelho com dock não chama esta função.
fn battery_forecast(
    history: &[(u64, u8, bool)],
    charging: bool,
    battery: u8,
    fallback_hours_per_percent: f64,
) -> String {
    if charging {
        if battery >= 100 {
            return t("carga completa").to_string();
        }
        let (weighted_gain, weighted_hours) = somas_ponderadas(history, true);
        let remaining = (100 - battery) as f64;
        if weighted_gain >= 3.0 && weighted_hours >= 0.25 {
            let per_hour = weighted_gain / weighted_hours;
            if per_hour > 1.0 {
                let hours = remaining / per_hour;
                return tf("carregando, 100% em cerca de {}", &[&format_hours(hours)]);
            }
        }
        let hours = remaining / 25.0;
        return tf(
            "carregando, 100% em cerca de {}, aprendendo",
            &[&format_hours(hours)],
        );
    }
    let (weighted_drop, weighted_hours) = somas_ponderadas(history, false);
    if weighted_drop >= 3.0 && weighted_hours >= 2.0 {
        let per_hour = weighted_drop / weighted_hours;
        if per_hour > 0.05 {
            let hours = battery as f64 / per_hour;
            return tf(
                "cerca de {} h pelo seu uso",
                &[&(hours.round() as u32).to_string()],
            );
        }
    }
    tf(
        "cerca de {} h, aprendendo seu uso",
        &[&((battery as f64 * fallback_hours_per_percent).round() as u32).to_string()],
    )
}

/// Somas ponderadas do histórico, com cache por aparelho: a
/// previsão é pedida a cada desenho e a cada tooltip, e
/// percorrer até 4000 amostras com potência por par era o
/// mesmo cálculo repetido. A chave leva o histórico, o
/// sentido e o minuto, porque o peso de idade muda com o
/// tempo; amostra nova muda a chave na hora.
fn somas_ponderadas(history: &[(u64, u8, bool)], charging: bool) -> (f64, f64) {
    type Chave = (
        usize,
        usize,
        Option<(u64, u8, bool)>,
        Option<(u64, u8, bool)>,
        bool,
        u64,
    );
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<(Chave, (f64, f64))>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    let now = now_secs();
    let chave: Chave = (
        history.as_ptr() as usize,
        history.len(),
        history.first().copied(),
        history.last().copied(),
        charging,
        now / 60,
    );
    if let Some(valor) = CACHE.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(k, _)| *k == chave)
            .map(|(_, v)| *v)
    }) {
        return valor;
    }
    let mut weighted_delta = 0.0f64;
    let mut weighted_hours = 0.0f64;
    for pair in history.windows(2) {
        let (t1, b1, cable1) = pair[0];
        let (t2, b2, cable2) = pair[1];
        let (delta, faixa) = if charging {
            if !cable1 || !cable2 || b2 <= b1 {
                continue;
            }
            ((b2 - b1) as f64, 0.02..=8.0)
        } else {
            if cable1 || cable2 || b2 >= b1 {
                continue;
            }
            ((b1 - b2) as f64, 0.05..=12.0)
        };
        let hours = (t2.saturating_sub(t1)) as f64 / 3600.0;
        if !faixa.contains(&hours) {
            continue;
        }
        let age_days = now.saturating_sub(t2) as f64 / 86400.0;
        let weight = 0.5f64.powf(age_days / 14.0);
        weighted_delta += delta * weight;
        weighted_hours += hours * weight;
    }
    let valor = (weighted_delta, weighted_hours);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        // Um aparelho por sentido e minuto: cache pequeno,
        // entrada velha do mesmo histórico sai.
        cache.retain(|(k, _)| k.0 != chave.0 || k.4 != chave.4);
        cache.push((chave, valor));
    });
    valor
}

fn format_hours(hours: f64) -> String {
    if hours < 1.0 {
        format!("{} min", (hours * 60.0).round().max(1.0) as u32)
    } else {
        let h = hours.floor() as u32;
        let min = ((hours - h as f64) * 60.0).round() as u32;
        if min == 0 {
            format!("{h} h")
        } else {
            format!("{h} h {min} min")
        }
    }
}

// ----------------------------------------------------------------
// Hora local sem biblioteca de data: GetLocalTime no Windows e
// conversão civil para o resto, com o fuso estimado pela
// diferença entre a hora local de agora e o relógio unix.
// ----------------------------------------------------------------

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((month + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg_attr(windows, allow(dead_code))]
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { y + 1 } else { y }, month, day)
}

#[allow(clippy::needless_return)]
fn relogio_local() -> k86::ScreenClock {
    #[cfg(windows)]
    {
        let mut campos = [0u16; 8];
        unsafe { win::GetLocalTime(campos.as_mut_ptr()) };
        return k86::ScreenClock {
            year: campos[0],
            month: campos[1] as u8,
            day: campos[3] as u8,
            hour: campos[4] as u8,
            minute: campos[5] as u8,
            second: campos[6] as u8,
        };
    }
    #[cfg(not(windows))]
    {
        let agora = now_secs() as i64;
        let (ano, mes, dia) = civil_from_days(agora.div_euclid(86400));
        let resto = agora.rem_euclid(86400);
        k86::ScreenClock {
            year: ano as u16,
            month: mes as u8,
            day: dia as u8,
            hour: (resto / 3600) as u8,
            minute: ((resto % 3600) / 60) as u8,
            second: (resto % 60) as u8,
        }
    }
}

fn fuso_offset_secs() -> i64 {
    let local = relogio_local();
    let dias = days_from_civil(local.year as i64, local.month as u32, local.day as u32);
    let local_como_unix =
        dias * 86400 + local.hour as i64 * 3600 + local.minute as i64 * 60 + local.second as i64;
    local_como_unix - now_secs() as i64
}

/// Hora local HH:MM de um instante unix, para a última leitura
/// de bateria na tela e no tooltip da bandeja.
fn hora_local(secs: u64) -> String {
    if secs == 0 {
        return "--:--".into();
    }
    let local = secs as i64 + fuso_offset_secs();
    let resto = local.rem_euclid(86400);
    format!("{:02}:{:02}", resto / 3600, (resto % 3600) / 60)
}

/// Temperatura da CPU pelo contador de zona térmica do Windows,
/// em kelvin. Nem toda placa expõe a zona, e zona não é sempre o
/// núcleo: valor fora de 0 a 120 graus vira zero, sem inventar.
/// Temperatura de verdade do núcleo pediria driver de sensor.
#[cfg(windows)]
fn cpu_temp_c() -> u8 {
    #[link(name = "pdh")]
    extern "system" {
        fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut isize) -> i32;
        fn PdhAddEnglishCounterW(
            query: isize,
            path: *const u16,
            user: usize,
            counter: *mut isize,
        ) -> i32;
        fn PdhCollectQueryData(query: isize) -> i32;
        fn PdhGetFormattedCounterValue(
            counter: isize,
            format: u32,
            kind: *mut u32,
            value: *mut [u8; 16],
        ) -> i32;
        fn PdhCloseQuery(query: isize) -> i32;
    }
    const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
    unsafe {
        let mut query: isize = 0;
        if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
            return 0;
        }
        let caminho = wide(r"\Thermal Zone Information(*)\Temperature");
        let mut counter: isize = 0;
        let mut temp = 0u8;
        if PdhAddEnglishCounterW(query, caminho.as_ptr(), 0, &mut counter) == 0
            && PdhCollectQueryData(query) == 0
        {
            let mut valor = [0u8; 16];
            // PDH_FMT_COUNTERVALUE: status u32, depois double.
            if PdhGetFormattedCounterValue(
                counter,
                PDH_FMT_DOUBLE,
                std::ptr::null_mut(),
                &mut valor,
            ) == 0
            {
                let kelvin = f64::from_le_bytes(valor[8..16].try_into().unwrap_or([0; 8]));
                let celsius = kelvin - 273.15;
                if (1.0..=120.0).contains(&celsius) {
                    temp = celsius.round() as u8;
                }
            }
        }
        PdhCloseQuery(query);
        temp
    }
}

/// Cache da coleta de estatísticas, um envio por segundo sem
/// saturar: disco, rede pelo netstat e temperatura são lentos
/// ou mudam devagar e renovam a cada 5 segundos; memória é
/// chamada barata e entra fresca; CPU é a diferença desde a
/// leitura anterior, sem bloquear esperando.
#[cfg(windows)]
#[derive(Default)]
struct CacheEstatisticas {
    disco_livre_gb: u16,
    disco_total_gb: u16,
    rede_enviada_gb: u16,
    rede_recebida_gb: u16,
    cpu_temp_c: u8,
    lento_em: Option<Instant>,
    cpu_tempos: Option<(u64, u64, u64, Instant)>,
    cpu_percent: u8,
}

/// Estatísticas do PC para a tela TFT, em GiB arredondado como
/// a fonte aberta: memória fresca, disco do sistema, rede e
/// temperatura com cache de 5 segundos e CPU medida no
/// intervalo do envio, sem pausa bloqueante.
#[allow(clippy::needless_return)]
fn estatisticas_pc() -> k86::ScreenStats {
    #[cfg(windows)]
    {
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<CacheEstatisticas>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(CacheEstatisticas::default()));
        let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
        // Memória: MEMORYSTATUSEX, total no offset 8 e disponível
        // no 16, em bytes.
        let mut memoria = [0u8; 64];
        memoria[0..4].copy_from_slice(&64u32.to_le_bytes());
        let (mem_total_gb, mem_usada_gb) =
            if unsafe { win::GlobalMemoryStatusEx(memoria.as_mut_ptr()) } != 0 {
                let total = u64::from_le_bytes(memoria[8..16].try_into().unwrap_or([0; 8]));
                let livre = u64::from_le_bytes(memoria[16..24].try_into().unwrap_or([0; 8]));
                (
                    gib_arredondado(total),
                    gib_arredondado(total.saturating_sub(livre)),
                )
            } else {
                (0, 0)
            };
        // CPU: diferença desde a leitura anterior, cerca de um
        // segundo atrás no ritmo do envio. A primeira leitura
        // só guarda os tempos e manda o percentual guardado.
        let (mut idle, mut kernel, mut user) = (0u64, 0u64, 0u64);
        unsafe { win::GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        // Pausa longa com as estatísticas desligadas não vira
        // média da pausa inteira: passado de 5 segundos, a
        // leitura só guarda os tempos de novo.
        if let Some((idle1, kernel1, user1, em)) = cache.cpu_tempos {
            if em.elapsed() <= Duration::from_secs(5) {
                cache.cpu_percent = cpu_percentual_delta(idle1, kernel1, user1, idle, kernel, user);
            }
        }
        cache.cpu_tempos = Some((idle, kernel, user, Instant::now()));
        let cpu_percent = cache.cpu_percent;
        // Lento: disco, rede e temperatura a cada 5 segundos.
        let renovar_lento = cache
            .lento_em
            .map(|em| em.elapsed() >= Duration::from_secs(5))
            .unwrap_or(true);
        if renovar_lento {
            cache.lento_em = Some(Instant::now());
            let raiz = wide("C:\\");
            let mut livre = 0u64;
            let mut total = 0u64;
            let mut total_livre = 0u64;
            if unsafe {
                win::GetDiskFreeSpaceExW(raiz.as_ptr(), &mut livre, &mut total, &mut total_livre)
            } != 0
            {
                cache.disco_livre_gb = gib_arredondado(livre);
                cache.disco_total_gb = gib_arredondado(total);
            }
            // Rede: netstat -e traz bytes recebidos e enviados
            // desde o início do Windows, na primeira linha com
            // dois números grandes, em qualquer idioma. Processo
            // externo a cada segundo saturava à toa: o total em
            // GiB muda devagar.
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                let saida = std::process::Command::new("netstat")
                    .arg("-e")
                    .creation_flags(CREATE_NO_WINDOW)
                    .output()
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                for linha in saida.lines() {
                    let numeros: Vec<u64> = linha
                        .split_whitespace()
                        .filter_map(|parte| parte.parse::<u64>().ok())
                        .collect();
                    if numeros.len() >= 2 && numeros[0] > 1_000_000 {
                        cache.rede_enviada_gb = gib_arredondado(numeros[1]);
                        cache.rede_recebida_gb = gib_arredondado(numeros[0]);
                        break;
                    }
                }
            }
            cache.cpu_temp_c = cpu_temp_c();
        }
        return k86::ScreenStats {
            disk_free_gb: cache.disco_livre_gb,
            disk_total_gb: cache.disco_total_gb,
            memory_used_gb: mem_usada_gb,
            memory_total_gb: mem_total_gb,
            cpu_percent,
            cpu_temp_c: cache.cpu_temp_c,
            network_sent_gb: cache.rede_enviada_gb,
            network_received_gb: cache.rede_recebida_gb,
        };
    }
    #[cfg(not(windows))]
    {
        k86::ScreenStats {
            disk_free_gb: 0,
            disk_total_gb: 0,
            memory_used_gb: 0,
            memory_total_gb: 0,
            cpu_percent: 0,
            cpu_temp_c: 0,
            network_sent_gb: 0,
            network_received_gb: 0,
        }
    }
}

// ----------------------------------------------------------------
// Imagem para a tela TFT sem biblioteca nova: decodificadores
// próprios de PNG, GIF e BMP, corte central e redução para
// 240 por 135 em RGB565 big-endian por coluna, como a API do
// k86.rs pede. JPG fica honesto como não suportado até entrar
// uma biblioteca de imagem no projeto.
// ----------------------------------------------------------------

struct QuadroDecodificado {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
    delay_ms: u16,
}

fn quadros_para_tela(bytes: &[u8]) -> Result<(Vec<k86::ScreenFrame>, u8), String> {
    let quadros = decodificar_imagem(bytes)?;
    if quadros.is_empty() {
        return Err("nenhum quadro na imagem".into());
    }
    // Atraso entre quadros em milissegundos no byte do
    // protocolo, como na fonte aberta: GIF manda o atraso dele
    // limitado a 255 ms, imagem parada manda zero.
    let frame_delay = if quadros.len() <= 1 {
        0
    } else {
        quadros
            .iter()
            .map(|q| q.delay_ms)
            .find(|d| *d > 0)
            .unwrap_or(100)
            .clamp(1, 255) as u8
    };
    let frames = quadros.iter().take(48).map(quadro_para_tela).collect();
    Ok((frames, frame_delay))
}

fn quadro_para_tela(quadro: &QuadroDecodificado) -> k86::ScreenFrame {
    let destino_w = k86::SCREEN_WIDTH as usize;
    let destino_h = k86::SCREEN_HEIGHT as usize;
    // Corte central na proporção da tela, depois redução por
    // vizinho mais próximo.
    let escala =
        (destino_w as f32 / quadro.width as f32).max(destino_h as f32 / quadro.height as f32);
    let corte_w = (destino_w as f32 / escala).min(quadro.width as f32);
    let corte_h = (destino_h as f32 / escala).min(quadro.height as f32);
    let origem_x = (quadro.width as f32 - corte_w) / 2.0;
    let origem_y = (quadro.height as f32 - corte_h) / 2.0;
    let mut rgb565 = Vec::with_capacity(destino_w * destino_h * 2);
    // Ordem por coluna: x por fora, y por dentro.
    for x in 0..destino_w {
        for y in 0..destino_h {
            let sx = (origem_x + (x as f32 + 0.5) * corte_w / destino_w as f32) as usize;
            let sy = (origem_y + (y as f32 + 0.5) * corte_h / destino_h as f32) as usize;
            let sx = sx.min(quadro.width - 1);
            let sy = sy.min(quadro.height - 1);
            let i = (sy * quadro.width + sx) * 4;
            let (r, g, b) = (quadro.rgba[i], quadro.rgba[i + 1], quadro.rgba[i + 2]);
            let valor: u16 =
                (((r >> 3) as u16) << 11) | (((g >> 2) as u16) << 5) | ((b >> 3) as u16);
            rgb565.extend_from_slice(&valor.to_be_bytes());
        }
    }
    k86::ScreenFrame {
        width: k86::SCREEN_WIDTH,
        height: k86::SCREEN_HEIGHT,
        rgb565_be_col_major: rgb565,
    }
}

fn decodificar_imagem(bytes: &[u8]) -> Result<Vec<QuadroDecodificado>, String> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        decodificar_png(bytes).map(|q| vec![q])
    } else if bytes.starts_with(b"GIF8") {
        decodificar_gif(bytes)
    } else if bytes.starts_with(b"BM") {
        decodificar_bmp(bytes).map(|q| vec![q])
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Err("JPG ainda não entra: converta para PNG ou GIF".into())
    } else {
        Err("formato de imagem não reconhecido".into())
    }
}

// --- Inflate (DEFLATE, RFC 1951) para o PNG ---

struct BitReader<'a> {
    bytes: &'a [u8],
    pos: usize,
    bit: u32,
}

impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            pos: 0,
            bit: 0,
        }
    }

    fn bits(&mut self, count: u32) -> Result<u32, String> {
        let mut valor = 0u32;
        for i in 0..count {
            if self.pos >= self.bytes.len() {
                return Err("dados comprimidos truncados".into());
            }
            let bit = (self.bytes[self.pos] >> self.bit) & 1;
            valor |= (bit as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(valor)
    }

    fn align_byte(&mut self) {
        if self.bit > 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
}

struct Huffman {
    // Contagem por comprimento e símbolos ordenados, decodificação
    // canônica simples, suficiente para imagem de tela.
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let mut counts = [0u16; 16];
        for &len in lengths {
            if len > 0 {
                counts[len as usize] += 1;
            }
        }
        let mut offsets = [0u16; 16];
        for len in 1..15 {
            offsets[len + 1] = offsets[len] + counts[len];
        }
        let mut symbols = vec![0u16; lengths.iter().filter(|l| **l > 0).count()];
        for (simbolo, &len) in lengths.iter().enumerate() {
            if len > 0 {
                symbols[offsets[len as usize] as usize] = simbolo as u16;
                offsets[len as usize] += 1;
            }
        }
        Self { counts, symbols }
    }

    fn decode(&self, reader: &mut BitReader) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= reader.bits(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("código Huffman inválido".into())
    }
}

fn inflate(bytes: &[u8]) -> Result<Vec<u8>, String> {
    // Zlib: 2 bytes de cabeçalho e Adler no fim, que não
    // conferimos; o DEFLATE começa no terceiro byte.
    let dados = if bytes.len() > 2 && bytes[0] & 0x0F == 8 {
        &bytes[2..]
    } else {
        bytes
    };
    let mut reader = BitReader::new(dados);
    let mut saida: Vec<u8> = Vec::new();
    const LENGTH_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LENGTH_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    loop {
        let ultimo = reader.bits(1)?;
        let tipo = reader.bits(2)?;
        match tipo {
            0 => {
                reader.align_byte();
                if reader.pos + 4 > dados.len() {
                    return Err("bloco guardado truncado".into());
                }
                let len = u16::from_le_bytes([dados[reader.pos], dados[reader.pos + 1]]) as usize;
                reader.pos += 4;
                if reader.pos + len > dados.len() {
                    return Err("bloco guardado truncado".into());
                }
                saida.extend_from_slice(&dados[reader.pos..reader.pos + len]);
                reader.pos += len;
            }
            1 | 2 => {
                let (lit, dist) = if tipo == 1 {
                    let mut lit_lengths = [0u8; 288];
                    for (i, len) in lit_lengths.iter_mut().enumerate() {
                        *len = match i {
                            0..=143 => 8,
                            144..=255 => 9,
                            256..=279 => 7,
                            _ => 8,
                        };
                    }
                    (Huffman::new(&lit_lengths), Huffman::new(&[5u8; 30]))
                } else {
                    let hlit = reader.bits(5)? as usize + 257;
                    let hdist = reader.bits(5)? as usize + 1;
                    let hclen = reader.bits(4)? as usize + 4;
                    const ORDEM: [usize; 19] = [
                        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                    ];
                    let mut code_lengths = [0u8; 19];
                    for i in 0..hclen {
                        code_lengths[ORDEM[i]] = reader.bits(3)? as u8;
                    }
                    let code_huffman = Huffman::new(&code_lengths);
                    let total = hlit + hdist;
                    let mut lengths = vec![0u8; total];
                    let mut i = 0;
                    while i < total {
                        let simbolo = code_huffman.decode(&mut reader)?;
                        match simbolo {
                            0..=15 => {
                                lengths[i] = simbolo as u8;
                                i += 1;
                            }
                            16 => {
                                if i == 0 {
                                    return Err("repetição sem anterior".into());
                                }
                                let anterior = lengths[i - 1];
                                let repete = reader.bits(2)? as usize + 3;
                                for _ in 0..repete {
                                    if i >= total {
                                        return Err("comprimentos demais".into());
                                    }
                                    lengths[i] = anterior;
                                    i += 1;
                                }
                            }
                            17 => {
                                let repete = reader.bits(3)? as usize + 3;
                                i += repete;
                            }
                            18 => {
                                let repete = reader.bits(7)? as usize + 11;
                                i += repete;
                            }
                            _ => return Err("símbolo de comprimento inválido".into()),
                        }
                    }
                    if i > total {
                        return Err("comprimentos demais".into());
                    }
                    (
                        Huffman::new(&lengths[..hlit]),
                        Huffman::new(&lengths[hlit..]),
                    )
                };
                loop {
                    let simbolo = lit.decode(&mut reader)?;
                    match simbolo {
                        0..=255 => saida.push(simbolo as u8),
                        256 => break,
                        257..=285 => {
                            let indice = (simbolo - 257) as usize;
                            let comprimento = LENGTH_BASE[indice] as usize
                                + reader.bits(LENGTH_EXTRA[indice])? as usize;
                            let dist_simbolo = dist.decode(&mut reader)? as usize;
                            if dist_simbolo >= 30 {
                                return Err("distância inválida".into());
                            }
                            let distancia = DIST_BASE[dist_simbolo] as usize
                                + reader.bits(DIST_EXTRA[dist_simbolo])? as usize;
                            if distancia > saida.len() {
                                return Err("distância além da saída".into());
                            }
                            let inicio = saida.len() - distancia;
                            for k in 0..comprimento {
                                let byte = saida[inicio + k];
                                saida.push(byte);
                            }
                        }
                        _ => return Err("símbolo literal inválido".into()),
                    }
                }
            }
            _ => return Err("tipo de bloco DEFLATE inválido".into()),
        }
        if ultimo == 1 {
            break;
        }
    }
    Ok(saida)
}

fn decodificar_png(bytes: &[u8]) -> Result<QuadroDecodificado, String> {
    let mut pos = 8usize;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut bit_depth = 8u8;
    let mut color_type = 6u8;
    let mut interlace = 0u8;
    let mut palette: Vec<(u8, u8, u8)> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = (data_start + len).min(bytes.len());
        let data = &bytes[data_start..data_end];
        match kind {
            b"IHDR" if data.len() >= 13 => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
                height = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
                bit_depth = data[8];
                color_type = data[9];
                interlace = data[12];
            }
            b"PLTE" => {
                for trio in data.as_chunks::<3>().0 {
                    palette.push((trio[0], trio[1], trio[2]));
                }
            }
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        pos = data_end + 4;
    }
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err("PNG com tamanho fora do aceito".into());
    }
    if interlace != 0 {
        return Err("PNG entrelaçado ainda não entra: salve sem entrelaçar".into());
    }
    let canais = match color_type {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return Err("tipo de cor PNG não suportado".into()),
    };
    let bruto = inflate(&idat)?;
    // Bytes por pixel para o filtro, no mínimo 1.
    let bpp = ((canais * bit_depth as usize) / 8).max(1);
    let linha_bytes = (width * canais * bit_depth as usize).div_ceil(8);
    if bruto.len() < height * (linha_bytes + 1) {
        return Err("PNG truncado".into());
    }
    let mut linhas: Vec<u8> = Vec::with_capacity(height * linha_bytes);
    for y in 0..height {
        let inicio = y * (linha_bytes + 1);
        let filtro = bruto[inicio];
        let linha = &bruto[inicio + 1..inicio + 1 + linha_bytes];
        let anterior_inicio = linhas.len().saturating_sub(linha_bytes);
        for x in 0..linha_bytes {
            let esquerda = if x >= bpp {
                linhas[linhas.len() - bpp]
            } else {
                0
            };
            let acima = if y > 0 {
                linhas[anterior_inicio + x]
            } else {
                0
            };
            let acima_esquerda = if y > 0 && x >= bpp {
                linhas[anterior_inicio + x - bpp]
            } else {
                0
            };
            let valor = match filtro {
                0 => linha[x],
                1 => linha[x].wrapping_add(esquerda),
                2 => linha[x].wrapping_add(acima),
                3 => linha[x].wrapping_add(((esquerda as u16 + acima as u16) / 2) as u8),
                4 => {
                    let p = esquerda as i32 + acima as i32 - acima_esquerda as i32;
                    let pa = (p - esquerda as i32).abs();
                    let pb = (p - acima as i32).abs();
                    let pc = (p - acima_esquerda as i32).abs();
                    let preditor = if pa <= pb && pa <= pc {
                        esquerda
                    } else if pb <= pc {
                        acima
                    } else {
                        acima_esquerda
                    };
                    linha[x].wrapping_add(preditor)
                }
                _ => return Err("filtro PNG inválido".into()),
            };
            linhas.push(valor);
        }
    }
    let amostra = |x: usize, y: usize, canal: usize| -> u8 {
        // Amostra de 8 bits, ou byte alto da de 16, ou índice
        // empacotado de 1, 2 ou 4 bits.
        match bit_depth {
            16 => {
                let i = y * linha_bytes + (x * canais + canal) * 2;
                linhas.get(i).copied().unwrap_or(0)
            }
            8 => {
                let i = y * linha_bytes + x * canais + canal;
                linhas.get(i).copied().unwrap_or(0)
            }
            1 | 2 | 4 => {
                let bits_por_pixel = bit_depth as usize;
                let bit_pos = x * bits_por_pixel;
                let byte = linhas[y * linha_bytes + bit_pos / 8];
                let deslocamento = 8 - bits_por_pixel - (bit_pos % 8);
                let mascara = ((1u16 << bits_por_pixel) - 1) as u8;
                (byte >> deslocamento) & mascara
            }
            _ => 0,
        }
    };
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let (r, g, b, a) = match color_type {
                0 => {
                    let cinza = amostra(x, y, 0);
                    let cinza = if bit_depth < 8 {
                        cinza * (255 / ((1u16 << bit_depth) - 1) as u8)
                    } else {
                        cinza
                    };
                    (cinza, cinza, cinza, 255)
                }
                2 => (amostra(x, y, 0), amostra(x, y, 1), amostra(x, y, 2), 255),
                3 => {
                    let indice = amostra(x, y, 0) as usize;
                    let (r, g, b) = palette.get(indice).copied().unwrap_or((0, 0, 0));
                    (r, g, b, 255)
                }
                4 => {
                    let cinza = amostra(x, y, 0);
                    (cinza, cinza, cinza, amostra(x, y, 1))
                }
                _ => (
                    amostra(x, y, 0),
                    amostra(x, y, 1),
                    amostra(x, y, 2),
                    amostra(x, y, 3),
                ),
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Ok(QuadroDecodificado {
        width,
        height,
        rgba,
        delay_ms: 0,
    })
}

// --- GIF com LZW ---

fn gif_lzw(dados: &[u8], min_code: u8, esperado: usize) -> Result<Vec<u8>, String> {
    let clear = 1u16 << min_code;
    let eoi = clear + 1;
    let mut reader = BitReader::new(dados);
    let mut tabela: Vec<Vec<u8>> = Vec::new();
    let reiniciar = |tabela: &mut Vec<Vec<u8>>| {
        tabela.clear();
        for i in 0..clear {
            tabela.push(vec![i as u8]);
        }
        tabela.push(Vec::new()); // clear
        tabela.push(Vec::new()); // eoi
    };
    reiniciar(&mut tabela);
    let mut code_size = min_code as u32 + 1;
    let mut anterior: Option<Vec<u8>> = None;
    let mut saida: Vec<u8> = Vec::with_capacity(esperado);
    while let Ok(codigo) = reader.bits(code_size) {
        let codigo = codigo as u16;
        if codigo == clear {
            reiniciar(&mut tabela);
            code_size = min_code as u32 + 1;
            anterior = None;
            continue;
        }
        if codigo == eoi {
            break;
        }
        let entrada: Vec<u8> = if (codigo as usize) < tabela.len() {
            tabela[codigo as usize].clone()
        } else if codigo as usize == tabela.len() {
            match &anterior {
                Some(anterior) => {
                    let mut entrada = anterior.clone();
                    entrada.push(anterior[0]);
                    entrada
                }
                None => return Err("LZW do GIF inválido".into()),
            }
        } else {
            return Err("LZW do GIF inválido".into());
        };
        saida.extend_from_slice(&entrada);
        if let Some(anterior) = &anterior {
            let mut nova = anterior.clone();
            nova.push(entrada[0]);
            tabela.push(nova);
            if tabela.len() == (1usize << code_size) && code_size < 12 {
                code_size += 1;
            }
        }
        anterior = Some(entrada);
        if saida.len() >= esperado {
            break;
        }
    }
    Ok(saida)
}

fn decodificar_gif(bytes: &[u8]) -> Result<Vec<QuadroDecodificado>, String> {
    if bytes.len() < 13 {
        return Err("GIF truncado".into());
    }
    let width = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
    let height = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err("GIF com tamanho fora do aceito".into());
    }
    let packed = bytes[10];
    let mut pos = 13usize;
    let mut paleta_global: Vec<(u8, u8, u8)> = Vec::new();
    if packed & 0x80 != 0 {
        let tamanho = 1usize << ((packed & 0x07) + 1);
        for i in 0..tamanho {
            let base = pos + i * 3;
            if base + 2 < bytes.len() {
                paleta_global.push((bytes[base], bytes[base + 1], bytes[base + 2]));
            }
        }
        pos += tamanho * 3;
    }
    let mut tela = vec![0u8; width * height * 4];
    let mut quadros = Vec::new();
    let mut atraso_ms = 100u16;
    let mut transparente: Option<u8> = None;
    let mut descarte = 0u8;
    let ler_blocos = |bytes: &[u8], pos: &mut usize| -> Vec<u8> {
        let mut dados = Vec::new();
        loop {
            if *pos >= bytes.len() {
                break;
            }
            let tamanho = bytes[*pos] as usize;
            *pos += 1;
            if tamanho == 0 {
                break;
            }
            let fim = (*pos + tamanho).min(bytes.len());
            dados.extend_from_slice(&bytes[*pos..fim]);
            *pos = fim;
        }
        dados
    };
    while pos < bytes.len() {
        match bytes[pos] {
            0x3B => break,
            0x21 => {
                // Extensão: rótulo e blocos.
                if pos + 1 >= bytes.len() {
                    break;
                }
                let rotulo = bytes[pos + 1];
                pos += 2;
                let blocos = ler_blocos(bytes, &mut pos);
                if rotulo == 0xF9 && blocos.len() >= 4 {
                    descarte = (blocos[0] >> 2) & 0x07;
                    atraso_ms = u16::from_le_bytes([blocos[1], blocos[2]]) * 10;
                    transparente = if blocos[0] & 1 != 0 {
                        Some(blocos[3])
                    } else {
                        None
                    };
                }
            }
            0x2C => {
                if pos + 9 >= bytes.len() {
                    break;
                }
                let esquerda = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]) as usize;
                let topo = u16::from_le_bytes([bytes[pos + 3], bytes[pos + 4]]) as usize;
                let largura = u16::from_le_bytes([bytes[pos + 5], bytes[pos + 6]]) as usize;
                let altura = u16::from_le_bytes([bytes[pos + 7], bytes[pos + 8]]) as usize;
                let packed_imagem = bytes[pos + 9];
                pos += 10;
                let mut paleta = paleta_global.clone();
                if packed_imagem & 0x80 != 0 {
                    let tamanho = 1usize << ((packed_imagem & 0x07) + 1);
                    paleta.clear();
                    for i in 0..tamanho {
                        let base = pos + i * 3;
                        if base + 2 < bytes.len() {
                            paleta.push((bytes[base], bytes[base + 1], bytes[base + 2]));
                        }
                    }
                    pos += tamanho * 3;
                }
                if pos >= bytes.len() {
                    break;
                }
                let min_code = bytes[pos];
                pos += 1;
                let dados = ler_blocos(bytes, &mut pos);
                let indices = gif_lzw(&dados, min_code, largura * altura)?;
                let entrelacado = packed_imagem & 0x40 != 0;
                let ordem_linhas: Vec<usize> = if entrelacado {
                    let mut ordem = Vec::with_capacity(altura);
                    for (inicio, passo) in [(0, 8), (4, 8), (2, 4), (1, 2)] {
                        let mut y = inicio;
                        while y < altura {
                            ordem.push(y);
                            y += passo;
                        }
                    }
                    ordem
                } else {
                    (0..altura).collect()
                };
                let tela_antes = tela.clone();
                for (linha_origem, &y) in ordem_linhas.iter().enumerate() {
                    for x in 0..largura {
                        let indice = indices
                            .get(linha_origem * largura + x)
                            .copied()
                            .unwrap_or(0);
                        if Some(indice) == transparente {
                            continue;
                        }
                        let (r, g, b) = paleta.get(indice as usize).copied().unwrap_or((0, 0, 0));
                        let destino_x = esquerda + x;
                        let destino_y = topo + y;
                        if destino_x < width && destino_y < height {
                            let i = (destino_y * width + destino_x) * 4;
                            tela[i..i + 4].copy_from_slice(&[r, g, b, 255]);
                        }
                    }
                }
                quadros.push(QuadroDecodificado {
                    width,
                    height,
                    rgba: tela.clone(),
                    delay_ms: atraso_ms.max(20),
                });
                if quadros.len() >= 48 {
                    break;
                }
                // Descarte 2 limpa a área, 3 volta ao quadro
                // anterior; o resto mantém a tela.
                match descarte {
                    2 => {
                        for y in topo..(topo + altura).min(height) {
                            for x in esquerda..(esquerda + largura).min(width) {
                                let i = (y * width + x) * 4;
                                tela[i..i + 4].copy_from_slice(&[0, 0, 0, 0]);
                            }
                        }
                    }
                    3 => tela = tela_antes,
                    _ => {}
                }
                transparente = None;
                descarte = 0;
            }
            _ => break,
        }
    }
    if quadros.is_empty() {
        return Err("GIF sem quadros".into());
    }
    Ok(quadros)
}

fn decodificar_bmp(bytes: &[u8]) -> Result<QuadroDecodificado, String> {
    if bytes.len() < 54 {
        return Err("BMP truncado".into());
    }
    let dados_inicio = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap());
    let height_bruto = i32::from_le_bytes(bytes[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());
    if width <= 0 || height_bruto == 0 || !(bpp == 24 || bpp == 32) {
        return Err("BMP fora do aceito: só 24 ou 32 bits sem compressão".into());
    }
    let width = width as usize;
    let height = height_bruto.unsigned_abs() as usize;
    let de_cima = height_bruto < 0;
    let bytes_pixel = (bpp / 8) as usize;
    let linha = (width * bytes_pixel).div_ceil(4) * 4;
    let mut rgba = vec![0u8; width * height * 4];
    for y in 0..height {
        let linha_origem = if de_cima { y } else { height - 1 - y };
        for x in 0..width {
            let i = dados_inicio + linha_origem * linha + x * bytes_pixel;
            if i + 2 >= bytes.len() {
                return Err("BMP truncado".into());
            }
            let destino = (y * width + x) * 4;
            rgba[destino] = bytes[i + 2];
            rgba[destino + 1] = bytes[i + 1];
            rgba[destino + 2] = bytes[i];
            rgba[destino + 3] = if bytes_pixel == 4 { bytes[i + 3] } else { 255 };
        }
    }
    Ok(QuadroDecodificado {
        width,
        height,
        rgba,
        delay_ms: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_antiga_sem_campos_novos_carrega_com_padroes() {
        let settings: Settings = serde_json::from_str(r#"{"start_with_windows":true}"#).unwrap();
        assert!(settings.start_with_windows);
        assert!(settings.close_to_tray);
        assert!(settings.low_battery_alert);
        assert_eq!(settings.low_battery_threshold, 20);
        assert_eq!(settings.language, "system");
        assert_eq!(settings.tray_battery_mode, "all");
        assert_eq!(settings.tray_device, "mouse");
        assert_eq!(settings.tray_devices().len(), 6);
        assert!(settings.tray_devices().iter().any(|d| d == "sony"));
        assert!(settings.controller_use_dock);
        assert!(settings.battery_forecast_enabled);
        assert_eq!(settings.profile_names.len(), 3);
    }

    #[test]
    fn previsao_com_cache_repete_e_acompanha_amostra_nova() {
        let agora = now_secs();
        let mut historico = vec![
            (agora - 7200, 90, false),
            (agora - 3600, 80, false),
            (agora, 70, false),
        ];
        let primeira = somas_ponderadas(&historico, false);
        assert_eq!(primeira, somas_ponderadas(&historico, false));
        assert!(primeira.0 > 19.0 && primeira.1 > 1.9);
        historico.push((agora + 3600, 60, false));
        let depois = somas_ponderadas(&historico, false);
        assert!(depois.0 > primeira.0);
    }

    #[test]
    fn menu_so_mostra_aparelho_conectado() {
        // Captura dele em 2026-12-22: mouse e teclado ligados,
        // controle e Logitech sem ligação não aparecem.
        assert_eq!(
            aparelhos_no_menu([
                (true, Device::Mouse),
                (true, Device::Keyboard),
                (false, Device::Controller),
                (false, Device::Logitech),
                (false, Device::Headset),
                (false, Device::Webcam),
                (false, Device::Microfone),
                (false, Device::Powerplay),
                (false, Device::Sony)
            ]),
            vec![Device::Mouse, Device::Keyboard]
        );
        assert!(aparelhos_no_menu([
            (false, Device::Mouse),
            (false, Device::Keyboard),
            (false, Device::Controller),
            (false, Device::Logitech),
            (false, Device::Headset),
            (false, Device::Webcam),
            (false, Device::Microfone),
            (false, Device::Powerplay),
            (false, Device::Sony)
        ])
        .is_empty());
        assert_eq!(
            aparelhos_no_menu([
                (false, Device::Mouse),
                (false, Device::Keyboard),
                (true, Device::Controller),
                (true, Device::Logitech),
                (false, Device::Headset),
                (false, Device::Webcam),
                (false, Device::Microfone),
                (false, Device::Powerplay),
                (true, Device::Sony)
            ]),
            vec![Device::Controller, Device::Logitech, Device::Sony]
        );
        // Semana 1: só família conectada aparece, marca sem
        // aparelho nunca entra.
        assert_eq!(
            aparelhos_no_menu([
                (false, Device::Mouse),
                (false, Device::Keyboard),
                (false, Device::Controller),
                (false, Device::Logitech),
                (true, Device::Headset),
                (false, Device::Webcam),
                (true, Device::Microfone),
                (false, Device::Powerplay),
                (false, Device::Sony)
            ]),
            vec![Device::Headset, Device::Microfone]
        );
    }

    #[test]
    fn ajustes_e_bandeja_so_com_conectado_incluindo_sony() {
        // Item 1 da rodada: interruptor da bandeja nos Ajustes
        // e cartão do menu só para aparelho conectado de
        // verdade. Sony catalogado ausente some dos dois, e
        // conectado entra com nome real do modelo.
        let sem_sony = aparelhos_no_menu([
            (true, Device::Mouse),
            (false, Device::Keyboard),
            (false, Device::Controller),
            (false, Device::Logitech),
            (false, Device::Headset),
            (false, Device::Webcam),
            (false, Device::Microfone),
            (false, Device::Powerplay),
            (false, Device::Sony),
        ]);
        assert_eq!(sem_sony, vec![Device::Mouse]);
        let com_sony = aparelhos_no_menu([
            (false, Device::Mouse),
            (false, Device::Keyboard),
            (false, Device::Controller),
            (false, Device::Logitech),
            (false, Device::Headset),
            (false, Device::Webcam),
            (false, Device::Microfone),
            (false, Device::Powerplay),
            (true, Device::Sony),
        ]);
        assert_eq!(com_sony, vec![Device::Sony]);
        // A escolha padrão da bandeja inclui o Sony, mas o
        // ícone só nasce com conectado, conferido em tray_infos.
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.tray_devices().iter().any(|d| d == "sony"));
    }

    #[test]
    fn segunda_abertura_minimizada_sai_em_silencio() {
        assert_eq!(
            decisao_segunda_abertura(false, false),
            AcaoSegundaAbertura::Abrir
        );
        assert_eq!(
            decisao_segunda_abertura(false, true),
            AcaoSegundaAbertura::Abrir
        );
        assert_eq!(
            decisao_segunda_abertura(true, true),
            AcaoSegundaAbertura::SairEmSilencio
        );
        assert_eq!(
            decisao_segunda_abertura(true, false),
            AcaoSegundaAbertura::SinalizarEEsperar
        );
    }

    #[test]
    fn config_vazia_e_padrao_inteiro() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(!settings.start_with_windows);
        assert!(settings.close_to_tray);
    }

    #[test]
    fn autostart_comando_com_aspas_e_estado_aprovado() {
        assert_eq!(
            comando_autostart(std::path::Path::new(
                "C:\\Users\\x\\AppData\\Local\\Perin\\Perin.exe"
            )),
            "\"C:\\Users\\x\\AppData\\Local\\Perin\\Perin.exe\" --minimized"
        );
        // Blob do Gerenciador de Tarefas: 02 ligado, 03
        // desativado, sem entrada ligado por padrão.
        assert_eq!(startup_approved_blob(true)[0], 0x02);
        assert_eq!(startup_approved_blob(false)[0], 0x03);
        assert_eq!(startup_approved_blob(true).len(), 12);
        assert!(startup_approved_ligado(None));
        assert!(startup_approved_ligado(Some(&startup_approved_blob(true))));
        assert!(!startup_approved_ligado(Some(&startup_approved_blob(
            false
        ))));
        assert!(!startup_approved_ligado(Some(&[])));
    }

    #[test]
    fn pacote_da_loja_pelo_codigo_da_microsoft() {
        // Microsoft Learn: sem buffer, 122 é com identidade de
        // pacote, 15700 é sem pacote, outro código é erro.
        assert_eq!(classificar_codigo_pacote(122), OrigemInstalacao::Pacote);
        assert_eq!(
            classificar_codigo_pacote(15700),
            OrigemInstalacao::SemPacote
        );
        assert_eq!(
            classificar_codigo_pacote(5),
            OrigemInstalacao::Desconhecida(5)
        );
    }

    #[test]
    fn escopo_respeita_o_ja_instalado_sem_duplicar() {
        let usuario = r"C:\Users\x\AppData\Local\Perin";
        let todos = r"C:\Program Files\Perin";
        // Executável dentro de uma pasta registrada decide.
        assert_eq!(
            escopo_por_pastas(&format!(r"{usuario}\Perin.exe"), Some(usuario), Some(todos)),
            ResolucaoEscopo::Conhecido(EscopoInstalacao::UsuarioAtual)
        );
        assert_eq!(
            escopo_por_pastas(&format!(r"{todos}\Perin.exe"), Some(usuario), Some(todos)),
            ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios)
        );
        // Solto com uma instalação só respeita aquela; com as
        // duas é duplicidade, sem chute; sem nenhuma pergunta.
        assert_eq!(
            escopo_por_pastas(r"D:\solto\Perin.exe", Some(usuario), None),
            ResolucaoEscopo::Conhecido(EscopoInstalacao::UsuarioAtual)
        );
        assert_eq!(
            escopo_por_pastas(r"D:\solto\Perin.exe", None, Some(todos)),
            ResolucaoEscopo::Conhecido(EscopoInstalacao::TodosUsuarios)
        );
        assert_eq!(
            escopo_por_pastas(r"D:\solto\Perin.exe", Some(usuario), Some(todos)),
            ResolucaoEscopo::Duplicado
        );
        assert_eq!(
            escopo_por_pastas(r"D:\solto\Perin.exe", None, None),
            ResolucaoEscopo::Desconhecido
        );
        // Sem registro, caminho padrão decide e pasta parecida
        // não conta como Program Files.
        assert_eq!(
            escopo_por_caminho_sistema(
                r"C:\Users\x\AppData\Local\Perin\Perin.exe",
                Some(r"C:\Users\x\AppData\Local"),
                Some(r"C:\Program Files"),
                Some(r"C:\Program Files (x86)"),
            ),
            Some(EscopoInstalacao::UsuarioAtual)
        );
        assert_eq!(
            escopo_por_caminho_sistema(
                r"C:\Program Files\Perin\Perin.exe",
                Some(r"C:\Users\x\AppData\Local"),
                Some(r"C:\Program Files"),
                Some(r"C:\Program Files (x86)"),
            ),
            Some(EscopoInstalacao::TodosUsuarios)
        );
        assert_eq!(
            escopo_por_caminho_sistema(
                r"C:\Program Files2\Perin\Perin.exe",
                Some(r"C:\Users\x\AppData\Local"),
                Some(r"C:\Program Files"),
                None,
            ),
            None
        );
        assert_eq!(EscopoInstalacao::UsuarioAtual.argumento(), "/CurrentUser");
        assert_eq!(EscopoInstalacao::TodosUsuarios.argumento(), "/AllUsers");
    }

    #[test]
    fn bandeja_tenta_de_novo_com_espera_crescente() {
        assert_eq!(bandeja_retry_delay(0), Duration::from_secs(1));
        assert_eq!(bandeja_retry_delay(3), Duration::from_secs(2));
        assert_eq!(bandeja_retry_delay(10), Duration::from_secs(5));
        assert_eq!(bandeja_retry_delay(100), Duration::from_secs(10));
    }

    #[test]
    fn caminho_legado_temporario_reconhece_zip_e_temp() {
        assert!(caminho_legado_temporario(
            "\"C:\\Users\\x\\AppData\\Local\\Temp\\zip-123\\MouseFree.exe\" --minimized"
        ));
        assert!(caminho_legado_temporario(
            "\"C:\\Users\\x\\Downloads\\GearFree.zip\\GearFree.exe\""
        ));
        assert!(!caminho_legado_temporario(
            "\"C:\\Users\\x\\AppData\\Local\\Perin\\Perin.exe\" --minimized"
        ));
    }

    #[test]
    fn icone_do_app_na_bandeja_tem_engrenagem() {
        let rgba = tray_app_rgba(128);
        assert_eq!(rgba.len(), 128 * 128 * 4);
        assert_eq!(rgba[3], 0);
        // Dente da engrenagem verde-água à direita do centro e
        // furo escuro no meio.
        let dente = (64 * 128 + 100) * 4;
        assert_eq!(&rgba[dente..dente + 3], &[0x35, 0xe0, 0xb0]);
        let centro = (64 * 128 + 64) * 4;
        assert_eq!(&rgba[centro..centro + 3], &[0x0b, 0x15, 0x24]);
    }

    #[test]
    fn icone_bandeja_tem_tamanho_e_anel() {
        let rgba = tray_battery_rgba(Device::Mouse, logitech::Kind::Unknown, Some(72), false, 128);
        assert_eq!(rgba.len(), 128 * 128 * 4);
        // Canto transparente, topo do anel colorido em 72%.
        assert_eq!(rgba[3], 0);
        let topo = (6 * 128 + 64) * 4;
        assert_eq!(&rgba[topo..topo + 3], &[0x35, 0xe0, 0xb0]);
        // Silhueta branca grande no centro, reconhecível pequena:
        // bem mais que um traço fino de pixels claros.
        let claros = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] > 220 && px[1] > 220 && px[2] > 220 && px[3] == 255)
            .count();
        assert!(claros > 800, "silhueta pequena demais: {claros}");
        for device in [
            Device::Mouse,
            Device::Keyboard,
            Device::Controller,
            Device::Logitech,
        ] {
            for kind in [
                logitech::Kind::Mouse,
                logitech::Kind::Keyboard,
                logitech::Kind::ReceiverOnly,
                logitech::Kind::Other(2),
                logitech::Kind::Unknown,
            ] {
                let icone = tray_battery_rgba(device, kind, Some(100), true, 128);
                assert_eq!(icone.len(), 128 * 128 * 4);
                let sem_leitura = tray_battery_rgba(device, kind, None, false, 128);
                assert_eq!(sem_leitura.len(), 128 * 128 * 4);
            }
        }
    }

    #[test]
    fn inflate_bloco_guardado_e_fixo() {
        // Zlib com bloco guardado de "Perin".
        let mut zlib = vec![0x78, 0x01, 0x01, 5, 0, 0xFA, 0xFF];
        zlib.extend_from_slice(b"Perin");
        zlib.extend_from_slice(&[0, 0, 0, 0]);
        assert_eq!(inflate(&zlib).unwrap(), b"Perin");
    }

    #[test]
    fn png_minimo_decodifica() {
        // PNG 2x1 RGB, linha com filtro 0: vermelho e verde.
        fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            out.extend_from_slice(kind);
            out.extend_from_slice(data);
            out.extend_from_slice(&[0, 0, 0, 0]);
            out
        }
        let mut png = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&2u32.to_be_bytes());
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
        png.extend(chunk(b"IHDR", &ihdr));
        let bruto: [u8; 7] = [0, 255, 0, 0, 0, 255, 0];
        let mut zlib = vec![0x78, 0x01, 0x01, 7, 0, 0xF8, 0xFF];
        zlib.extend_from_slice(&bruto);
        zlib.extend_from_slice(&[0, 0, 0, 0]);
        png.extend(chunk(b"IDAT", &zlib));
        png.extend(chunk(b"IEND", &[]));
        let quadro = decodificar_png(&png).unwrap();
        assert_eq!((quadro.width, quadro.height), (2, 1));
        assert_eq!(&quadro.rgba[0..4], &[255, 0, 0, 255]);
        assert_eq!(&quadro.rgba[4..8], &[0, 255, 0, 255]);
        let (frames, _) = quadros_para_tela(&png).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].rgb565_be_col_major.len(), 240 * 135 * 2);
    }

    #[test]
    fn retirada_do_cabo_encerra_carregando() {
        assert!(cabo_retirado(true, false));
        assert!(!cabo_retirado(true, true));
        assert!(!cabo_retirado(false, false));
        assert!(!cabo_retirado(false, true));
    }

    #[test]
    fn subida_de_um_ponto_nao_e_carregando() {
        // Tremida da leitura pelo receptor, captura dele na
        // 2.1.1: 93 para 94 sem cabo não liga carregando.
        let mut base = None;
        assert_eq!(observar_subida(&mut base, None, 93), None);
        assert_eq!(observar_subida(&mut base, Some(93), 94), None);
        assert_eq!(observar_subida(&mut base, Some(94), 94), None);
        // Queda encerra e vira base nova.
        assert_eq!(observar_subida(&mut base, Some(94), 93), Some(false));
        assert_eq!(observar_subida(&mut base, Some(93), 94), None);
        // Subida sustentada de dois pontos é carga de verdade.
        assert_eq!(observar_subida(&mut base, Some(94), 95), Some(true));
        // Salto direto de dois pontos também.
        let mut base = None;
        assert_eq!(observar_subida(&mut base, None, 50), None);
        assert_eq!(observar_subida(&mut base, Some(50), 52), Some(true));
    }

    #[test]
    fn kb_carregando_so_cabo_com_bateria_abaixo_de_100() {
        // Cabo presente e bateria conhecida abaixo de 100.
        assert!(kb_carregando(true, Some(0)));
        assert!(kb_carregando(true, Some(80)));
        assert!(kb_carregando(true, Some(99)));
        // Com 100 é carga completa no cabo, não carregando.
        assert!(!kb_carregando(true, Some(100)));
        // Sem leitura, carregando pela evidência do cabo, sem
        // percentual inventado.
        assert!(kb_carregando(true, None));
        // Sem cabo nunca carrega, com qualquer leitura.
        assert!(!kb_carregando(false, Some(80)));
        assert!(!kb_carregando(false, Some(100)));
        assert!(!kb_carregando(false, None));
    }

    #[test]
    fn amostra_de_bateria_do_controle_sem_repetir() {
        let historico = vec![(1000, 72, false)];
        assert!(!bateria::amostra_vale(&historico, 1100, 72, false));
        assert!(bateria::amostra_vale(&historico, 1100, 71, false));
        assert!(bateria::amostra_vale(&historico, 1100, 72, true));
        assert!(bateria::amostra_vale(&historico, 2800, 72, false));
        assert!(bateria::amostra_vale(&[], 0, 50, false));
    }

    #[test]
    fn gib_arredondado_como_a_fonte() {
        const GIB: u64 = 1024 * 1024 * 1024;
        assert_eq!(gib_arredondado(0), 0);
        assert_eq!(gib_arredondado(GIB / 2 - 1), 0);
        // Meio GiB arredonda para cima, llround da fonte.
        assert_eq!(gib_arredondado(GIB / 2), 1);
        assert_eq!(gib_arredondado(GIB + GIB / 2 - 1), 1);
        assert_eq!(gib_arredondado(GIB + GIB / 2), 2);
        assert_eq!(gib_arredondado(500 * GIB), 500);
        // Teto do u16 do pacote, sem estourar.
        assert_eq!(gib_arredondado(u64::MAX), u16::MAX);
    }

    #[test]
    fn cpu_percentual_por_delta_sem_bloquear() {
        // Metade do tempo ocioso: 50%.
        assert_eq!(cpu_percentual_delta(0, 0, 0, 50, 60, 40), 50);
        // Tudo ocioso e tudo ocupado.
        assert_eq!(cpu_percentual_delta(0, 0, 0, 100, 60, 40), 0);
        assert_eq!(cpu_percentual_delta(0, 0, 0, 0, 60, 40), 100);
        // Sem intervalo, sem divisão por zero.
        assert_eq!(cpu_percentual_delta(10, 10, 10, 10, 10, 10), 0);
    }

    #[test]
    fn civil_ida_e_volta() {
        for (ano, mes, dia) in [(2026, 12, 21), (1970, 1, 1), (2000, 2, 29)] {
            assert_eq!(
                civil_from_days(days_from_civil(ano, mes, dia)),
                (ano, mes, dia)
            );
        }
    }

    #[test]
    fn versao_nova_comparada() {
        assert!(is_newer("2.0.0", "1.2.4"));
        assert!(!is_newer("1.2.4", "1.2.4"));
        assert!(!is_newer("1.2.3", "1.2.4"));
    }

    #[test]
    fn minimizar_vira_bandeja_e_escondida_nao_ressuscita() {
        // Minimizar pelo botão com fechar para a bandeja e ícone
        // presente: esconde de verdade, a metade que faltava.
        assert_eq!(
            acao_janela(true, true, true, true, true, false),
            AcaoJanela::Esconder
        );
        // Sem ícone na bandeja, minimizar fica minimizado.
        assert_eq!(
            acao_janela(true, true, true, true, false, false),
            AcaoJanela::Nada
        );
        // Fechar para a bandeja desligado: minimizar é do usuário.
        assert_eq!(
            acao_janela(true, true, true, false, true, false),
            AcaoJanela::Nada
        );
        // Escondida desejada que apareceu visível ou minimizada
        // sem pedido: reesconde.
        assert_eq!(
            acao_janela(false, true, false, true, true, false),
            AcaoJanela::Esconder
        );
        assert_eq!(
            acao_janela(false, true, true, true, true, false),
            AcaoJanela::Esconder
        );
        // Escondida e invisível, mas a tela mudou: refaz o
        // esconder para a moldura do DWM não ficar na área de
        // trabalho mesmo sem janela visível.
        assert_eq!(
            acao_janela(false, false, false, true, true, true),
            AcaoJanela::Esconder
        );
        assert_eq!(
            acao_janela(false, false, false, true, true, false),
            AcaoJanela::Nada
        );
        // Visível normal: só corrige a área cliente.
        assert_eq!(
            acao_janela(true, true, false, true, true, false),
            AcaoJanela::CorrigirCliente
        );
    }

    #[test]
    fn area_cliente_exata_sem_faixa_transparente() {
        assert_eq!(tamanho_cliente_alvo(96), (1024, 680));
        assert_eq!(tamanho_cliente_alvo(144), (1536, 1020));
        assert_eq!(tamanho_cliente_alvo(0), (1024, 680));
        // Janela de 1026 por 712 com cliente maior que o layout
        // pela moldura: correção encolhe para o cliente exato.
        let janela = [100, 100, 100 + 1026, 100 + 712];
        assert_eq!(correcao_cliente(janela, (1024, 680), 96), None);
        assert_eq!(
            correcao_cliente(janela, (1010, 648), 96),
            Some((93, 84, 1040, 744))
        );
        // Um pixel de diferença é tolerância, não correção.
        assert_eq!(correcao_cliente(janela, (1023, 681), 96), None);
        // Centrada: cliente mais moldura medida, no meio da tela.
        assert_eq!(
            janela_centrada((1920, 1080), 96, (16, 32)),
            (440, 184, 1040, 712)
        );
        assert!(janela_fora_da_tela(
            [-32000, -32000, -31840, -31968],
            (1920, 1080)
        ));
        assert!(janela_fora_da_tela([2000, 100, 3000, 800], (1920, 1080)));
        assert!(!janela_fora_da_tela([100, 100, 1140, 812], (1920, 1080)));
    }

    #[test]
    fn auxiliar_so_menu_e_dono_de_icone_em_tamanho_proprio() {
        assert!(auxiliar_permitido("#32768", 220, 90));
        assert!(auxiliar_permitido("tray_icon_app", 0, 0));
        assert!(auxiliar_permitido("tray_icon_app", 32, 32));
        assert!(auxiliar_permitido("#32770", 900, 600));
        // Moldura grande não ganha exceção pela classe.
        assert!(!auxiliar_permitido("#32768", 1026, 712));
        assert!(!auxiliar_permitido("tray_icon_app", 1026, 712));
        // Classe comum de auxiliar do GPUI nunca fica.
        assert!(!auxiliar_permitido("Window Class", 1026, 712));
        assert!(!auxiliar_permitido("", 300, 200));
    }
}
