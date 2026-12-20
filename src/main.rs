#![cfg_attr(windows, windows_subsystem = "windows")]

//! GearFree: configurador leve e aberto para periféricos,
//! começando pelo mouse Darmoshark M3 e crescendo para o
//! controle 8BitDo Pro 3. Sem conta, sem nuvem, tudo fica
//! no aparelho. Interface GPUI viva, janela fixa e bandeja
//! de verdade, sumindo da barra de tarefas ao fechar.

mod device;
mod i18n;
use i18n::{apply_preference, t, tf};
mod protocol;

use device::{Command, Connection, MouseState};
use gpui::{
    div, ease_out_quint, linear_color_stop, linear_gradient, prelude::*, px, rgb, size, Animation,
    AnimationExt, App, Application, Bounds, Context, FontWeight, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};
use protocol::{DPI_LEVELS, RATES_HZ};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "harleybong/gearfree";

// Paleta verde-água e grafite do GearFree.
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
const NIVEL_CORES: [u32; DPI_LEVELS] = [0xff5c5c, 0x4da3ff, 0x35d07f, 0xc084fc, 0xffd166];
const NIVEL_NOMES: [&str; DPI_LEVELS] = ["vermelho", "azul", "verde", "roxo", "amarelo"];

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Inicio,
    Dpi,
    Botoes,
    Perfis,
    Ajustes,
    Controle,
}

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "system".into()
}

#[derive(Serialize, Deserialize)]
struct Settings {
    start_with_windows: bool,
    #[serde(default = "default_true")]
    close_to_tray: bool,
    low_battery_alert: bool,
    #[serde(default = "default_language")]
    language: String,
    profile_names: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            close_to_tray: true,
            low_battery_alert: true,
            language: default_language(),
            profile_names: vec!["Trabalho".into(), "Jogo".into(), "Edição".into()],
        }
    }
}

impl Settings {
    fn path() -> std::path::PathBuf {
        #[cfg(windows)]
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        #[cfg(not(windows))]
        let base = std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join(".config"))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        base.join("GearFree").join("config.json")
    }

    fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn save(&self) {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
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
    profile_names: Vec<String>,
}

struct GearFree {
    page: Page,
    settings: Settings,
    cmd_tx: Sender<Command>,
    rep_rx: Receiver<device::Report>,
    mouse: MouseState,
    levels: [u16; DPI_LEVELS],
    active_level: usize,
    rate_index: usize,
    lift_off_high: bool,
    debounce_ms: u8,
    fine_dpi: u16,
    editor_dirty: bool,
    notice: Option<(bool, String)>,
    update_status: String,
    update_rx: Option<Receiver<String>>,
    last_refresh: Instant,
    low_battery_warned: bool,
    battery_history: Vec<(u64, u8, bool)>,
    /// Carga inferida por evidência: bateria subiu entre leituras
    /// com o receptor ativo, mesmo sem aparelho cabo enumerado.
    charging_inferred: bool,
    last_battery_seen: Option<u8>,
    #[cfg(windows)]
    tray: Option<tray_icon::TrayIcon>,
}

impl GearFree {
    fn new(cx: &mut Context<Self>) -> Self {
        let (cmd_tx, rep_rx) = device::spawn();
        let _ = cmd_tx.send(Command::Refresh);
        // Laço de leitura: relatórios do aparelho, atualização
        // e vigia de bateria, sem travar a interface.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            if this
                .update(cx, |app, cx| {
                    app.poll();
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        })
        .detach();
        Self {
            page: Page::Inicio,
            settings: Settings::load(),
            cmd_tx,
            rep_rx,
            mouse: MouseState::default(),
            levels: [400, 800, 1600, 3200, 4800],
            active_level: 2,
            rate_index: 2,
            lift_off_high: false,
            debounce_ms: 8,
            fine_dpi: 1600,
            editor_dirty: false,
            notice: None,
            update_status: tf("versão {}", &[VERSION]),
            update_rx: None,
            last_refresh: Instant::now(),
            low_battery_warned: false,
            battery_history: load_battery_history(),
            charging_inferred: false,
            last_battery_seen: None,
            #[cfg(windows)]
            tray: None,
        }
    }

    fn poll(&mut self) {
        while let Ok(report) = self.rep_rx.try_recv() {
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
            if let (Some(prev), Some(now)) = (self.last_battery_seen, report.state.battery) {
                if now > prev {
                    self.charging_inferred = true;
                } else if now < prev {
                    self.charging_inferred = false;
                }
            }
            if report.state.battery.is_some() {
                self.last_battery_seen = report.state.battery;
            }
            if matches!(report.state.connection, Connection::None) {
                self.charging_inferred = false;
            }
            self.mouse = report.state;
            record_battery(self);
            if let Some(notice) = report.notice {
                self.notice = Some(notice);
            }
            if self.settings.low_battery_alert {
                if let Some(b) = self.mouse.battery {
                    if b < 20 && !self.low_battery_warned {
                        self.low_battery_warned = true;
                        let _ = notify_rust::Notification::new()
                            .summary("GearFree")
                            .body(&tf(
                                "Bateria do M3 em {}%. Hora de carregar.",
                                &[&b.to_string()],
                            ))
                            .show();
                    } else if b >= 25 {
                        self.low_battery_warned = false;
                    }
                }
            }
            #[cfg(windows)]
            if let Some(tray) = &self.tray {
                let tip = match self.mouse.battery {
                    Some(b) => tf("GearFree · bateria {}%", &[&b.to_string()]),
                    None => "GearFree".to_string(),
                };
                let _ = tray.set_tooltip(Some(tip));
            }
        }
        if let Some(rx) = &self.update_rx {
            if let Ok(status) = rx.try_recv() {
                self.update_status = status;
                self.update_rx = None;
            }
        }
        #[cfg(windows)]
        esconder_auxiliares();
        if self.last_refresh.elapsed() > Duration::from_secs(10) {
            self.last_refresh = Instant::now();
            let _ = self.cmd_tx.send(Command::Refresh);
        }
    }

    /// Carregando por evidência combinada: aparelho cabo presente
    /// ou bateria subindo entre leituras.
    fn charging(&self) -> bool {
        self.mouse.cable_present || self.charging_inferred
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
        self.notice = Some((true, t("Salvando no mouse…").into()));
    }

    fn save_settings_device(&mut self) {
        let sensor_bits = self.mouse.snapshot.as_ref().map(|s| s.sensor_bits);
        let _ = self.cmd_tx.send(Command::SaveSettings {
            lift_off_high: self.lift_off_high,
            debounce_ms: self.debounce_ms,
            sensor_bits,
        });
    }
}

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

fn texto(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    div()
        .text_size(px(tamanho))
        .text_color(rgb(cor))
        .child(t.into())
}

fn texto_forte(t: impl Into<String>, tamanho: f32, cor: u32) -> gpui::Div {
    texto(t, tamanho, cor).font_weight(FontWeight::BOLD)
}

fn cartao() -> gpui::Div {
    div()
        .bg(degrade(160.0, CARTAO_ALTO, CARTAO))
        .border_1()
        .border_color(rgb(BORDA))
        .rounded(px(20.0))
        .shadow_lg()
        .hover(|s| s.border_color(rgb(BORDA_HOVER)).shadow_xl())
}

fn barra(fracao: f32, largura: f32, altura: f32) -> gpui::Div {
    div()
        .w(px(largura))
        .h(px(altura))
        .rounded_full()
        .bg(rgb(0x1e2a33))
        .child(
            div()
                .w(px(largura * fracao.clamp(0.0, 1.0)))
                .h(px(altura))
                .rounded_full()
                .bg(degrade(90.0, ACENTO, ACENTO_CLARO))
                .shadow_md(),
        )
}

fn botao(rotulo: &'static str, primario: bool) -> gpui::Div {
    let base = div()
        .rounded(px(12.0))
        .px(px(18.0))
        .py(px(10.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .shadow_md()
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

fn interruptor(ligado: bool) -> gpui::Div {
    div()
        .w(px(48.0))
        .h(px(27.0))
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

impl Render for GearFree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let (pill, conn_text, conn_big, conn_sub) = match self.mouse.connection {
            Connection::Receiver if self.charging() => (
                t("Carregando pelo cabo USB-C"),
                t("receptor 2,4 GHz, carregando pelo cabo"),
                t("Carregando"),
                t("leitura pelo receptor, carga pelo cabo"),
            ),
            Connection::Receiver => (
                t("Receptor 2,4 GHz ligado"),
                t("receptor 2,4 GHz"),
                t("Receptor"),
                t("2,4 GHz, sem fio"),
            ),
            Connection::Cable => (
                t("Carregando pelo cabo USB-C"),
                t("cabo USB-C, carregando"),
                t("Carregando"),
                t("na bateria, pelo cabo"),
            ),
            Connection::ReceiverNoLink => (
                t("Receptor sem ligação, mova o mouse"),
                t("receptor sem ligação"),
                t("Dormindo"),
                t("mova o mouse para acordar"),
            ),
            Connection::None => (
                t("Mouse não encontrado"),
                t("sem ligação"),
                t("Nenhuma"),
                t("ligue o receptor ou o cabo"),
            ),
        };
        let ligado = matches!(
            self.mouse.connection,
            Connection::Receiver | Connection::Cable
        );
        let battery = self.mouse.battery;
        let battery_sub = match battery {
            Some(b) => battery_forecast(self, b),
            None => t("sem leitura agora").to_string(),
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
        let titulo = match page {
            Page::Inicio => t("Início"),
            Page::Dpi => t("DPI e taxa"),
            Page::Botoes => t("Botões"),
            Page::Perfis => t("Perfis"),
            Page::Ajustes => t("Ajustes"),
            Page::Controle => t("Controle"),
        };

        let menu = |rotulo: &'static str, destino: Page, cx: &mut Context<Self>| {
            let ativo = page == destino;
            let base = div()
                .id(rotulo)
                .rounded(px(13.0))
                .px(px(16.0))
                .py(px(11.0))
                .text_size(px(14.5))
                .cursor_pointer()
                .child(rotulo)
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.page = destino;
                    cx.notify();
                }));
            if ativo {
                base.bg(degrade(90.0, 0x0e4a42, VERDE_ESCURO))
                    .shadow_md()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
            } else {
                base.text_color(rgb(0xaab2d5))
                    .hover(|s| s.bg(rgb(CARTAO)).text_color(rgb(TEXTO)).shadow_md())
            }
        };

        let conteudo = match page {
            Page::Inicio => self.tela_inicio(
                cx,
                conn_text,
                conn_big,
                conn_sub,
                battery,
                battery_sub.clone(),
                dpi_now,
                rate_now,
                firmware.clone(),
                profile_name.clone(),
            ),
            Page::Dpi => self.tela_dpi(cx),
            Page::Botoes => self.tela_botoes(),
            Page::Perfis => self.tela_perfis(cx),
            Page::Ajustes => self.tela_ajustes(cx),
            Page::Controle => self.tela_controle(),
        };

        div()
            .flex()
            .size_full()
            .bg(degrade(160.0, 0x0a1220, FUNDO))
            .font_family("Inter")
            .child(
                div()
                    .w(px(212.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .p(px(20.0))
                    .bg(degrade(180.0, 0x0d1626, 0x08101c))
                    .shadow_xl()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(11.0))
                            .mb(px(18.0))
                            .child(
                                div()
                                    .w(px(44.0))
                                    .h(px(44.0))
                                    .rounded(px(13.0))
                                    .bg(degrade(150.0, 0x123a3a, CARTAO))
                                    .border_1()
                                    .border_color(rgb(ACENTO))
                                    .shadow_lg()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(26.0))
                                    .text_color(rgb(0x5eead4))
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
                                    .flex()
                                    .flex_col()
                                    .child(texto_forte("GearFree", 19.0, TEXTO))
                                    .child(texto(t("periféricos livres"), 12.0, SUAVE)),
                            ),
                    )
                    .child(menu(t("Início"), Page::Inicio, cx))
                    .child(menu(t("DPI e taxa"), Page::Dpi, cx))
                    .child(menu(t("Botões"), Page::Botoes, cx))
                    .child(menu(t("Perfis"), Page::Perfis, cx))
                    .child(menu(t("Ajustes"), Page::Ajustes, cx))
                    .child(
                        div()
                            .mt(px(14.0))
                            .mb(px(4.0))
                            .text_size(px(10.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0x5b6378))
                            .child(t("DISPOSITIVOS")),
                    )
                    .child(menu(t("Mouse · M3"), Page::Inicio, cx))
                    .child(menu(t("Controle · em breve"), Page::Controle, cx))
                    .child(div().flex_1())
                    .child(texto(
                        t("Sem conta, sem nuvem.\nTudo fica no aparelho."),
                        11.5,
                        0x6b7288,
                    ))
                    .child(
                        div()
                            .id("kofi-menu")
                            .mt(px(10.0))
                            .rounded(px(11.0))
                            .py(px(9.0))
                            .bg(rgb(0x12352e))
                            .border_1()
                            .border_color(rgb(0x1d5c4d))
                            .shadow_md()
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(ACENTO_CLARO))
                            .flex()
                            .justify_center()
                            .hover(|s| s.bg(rgb(0x17463b)).shadow_lg())
                            .child(t("Apoie no Ko-fi"))
                            .on_click(|_, _, _| open_url("https://ko-fi.com/harleynascimento")),
                    ),
            )
            .child(
                div()
                    .flex_1()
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
                            .absolute()
                            .bottom(px(-190.0))
                            .left(px(-80.0))
                            .w(px(380.0))
                            .h(px(280.0))
                            .rounded_full()
                            .bg(rgb(0x0c3a34))
                            .opacity(0.30),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .p(px(22.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(texto_forte(titulo, 22.0, TEXTO))
                                    .child(
                                        div()
                                            .rounded_full()
                                            .border_1()
                                            .border_color(rgb(0x1d5c4d))
                                            .bg(rgb(0x12352e))
                                            .shadow_lg()
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .w(px(8.0))
                                                    .h(px(8.0))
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
                                            .child(texto_forte(pill, 12.5, ACENTO_CLARO)),
                                    ),
                            )
                            .child(conteudo)
                            .children(self.notice.as_ref().map(|(ok, texto_aviso)| {
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(if *ok { ACENTO_CLARO } else { AMARELO }))
                                    .child(texto_aviso.clone())
                            })),
                    ),
            )
    }
}

impl GearFree {
    fn niveis(&self, cx: &mut Context<Self>, ir_para_dpi: bool) -> gpui::Div {
        let mut linha = div().flex().gap(px(8.0));
        for i in 0..DPI_LEVELS {
            let selecionado = self.active_level == i;
            let valor = self.levels[i];
            let cor = NIVEL_CORES[i];
            let cartao_nivel = div()
                .id(("nivel", i))
                .flex_1()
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
                        app.page = Page::Dpi;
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
            linha = linha.child(div().flex_1().with_animation(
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

    #[allow(clippy::too_many_arguments)]
    fn tela_inicio(
        &self,
        cx: &mut Context<Self>,
        conn_text: &'static str,
        conn_big: &'static str,
        conn_sub: &'static str,
        battery: Option<u8>,
        battery_sub: String,
        dpi_now: u16,
        rate_now: u16,
        firmware: String,
        profile_name: String,
    ) -> gpui::Div {
        let battery_frac = battery.map(|b| b as f32 / 100.0).unwrap_or(0.0);
        let battery_valor = battery.map(|b| b as f32).unwrap_or(0.0);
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
                div()
                    .flex_1()
                    .with_animation(id, entrada(duracao), move |el, delta| {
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
                                    .child(texto_forte(valor.clone(), 27.0, TEXTO))
                                    .child(texto(sub.clone(), 12.5, SUAVE)),
                            )
                    })
            };
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().with_animation("hero", entrada(800), move |el, delta| {
                    el.relative()
                        .top(px((1.0 - delta) * 26.0))
                        .opacity(delta)
                        .child(
                            div()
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
                                        .flex()
                                        .flex_col()
                                        .gap(px(9.0))
                                        .child(texto_forte("Darmoshark M3", 34.0, TEXTO))
                                        .child(texto(
                                            tf(
                                                "Sensor PAW3395 · {}
Configuração salva na memória do mouse.",
                                                &[conn_text],
                                            ),
                                            14.0,
                                            0x9aa3c7,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .gap(px(8.0))
                                                .child(tag(format!("{dpi_now} DPI")))
                                                .child(tag(format!("{rate_now} Hz")))
                                                .child(tag(format!(
                                                    "{} {profile_name}",
                                                    t("Perfil {}")
                                                        .trim_end_matches("{}")
                                                        .trim_end()
                                                )))
                                                .children(
                                                    (!firmware.is_empty()).then(|| {
                                                        tag(format!("Firmware {firmware}"))
                                                    }),
                                                ),
                                        ),
                                ),
                        )
                }),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(div().flex_1().with_animation(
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
                                            if battery.is_some() {
                                                format!("{:.0}%", battery_valor * delta)
                                            } else {
                                                "--".to_string()
                                            },
                                            27.0,
                                            TEXTO,
                                        ))
                                        .child(texto(battery_sub.clone(), 12.5, SUAVE))
                                        .child(div().mt(px(6.0)).child(barra(
                                            battery_frac * delta,
                                            150.0,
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
        let mut taxas = div().flex().gap(px(8.0)).items_center();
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
                                    .justify_between()
                                    .child(texto_forte(t("Ajuste fino do nível ativo"), 15.0, TEXTO))
                                    .child(texto_forte(
                                        format!("{fine} DPI"),
                                        15.0,
                                        ACENTO_CLARO,
                                    )),
                            )
                            .child(barra(
                                (fine as f32 - 100.0) / 25900.0 * delta,
                                700.0,
                                8.0,
                            )),
                    )
            }))
            .child(
                div()
                    .flex()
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
                    .child(texto(
                        t("de 100 a 26.000, em passos de 50"),
                        12.0,
                        SUAVE,
                    )),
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
                            .justify_between()
                            .items_center()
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
                                .justify_between()
                                .child(texto_forte(nome, 14.5, TEXTO))
                                .child(texto(funcao, 13.5, SUAVE)),
                        )
                },
            ));
        }
        tela
    }

    fn tela_perfis(&self, cx: &mut Context<Self>) -> gpui::Div {
        let atual = self.profile_index();
        let mut linha = div().flex().gap(px(12.0));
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
                    app.notice = Some((true, t("Trocando de perfil…").into()));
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
            linha = linha.child(div().flex_1().with_animation(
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
            .child(texto(
                t("Perfis guardados na memória do mouse. Toque para trocar."),
                13.0,
                SUAVE,
            ))
            .child(linha)
            .child(
                div()
                    .flex()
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
                .add_filter(t("Perfil GearFree"), &["json"])
                .set_file_name("perfil-gearfree.json")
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
                            true,
                            tf("Perfil exportado para {}.", &[&path.display().to_string()]),
                        ))
                    }
                    Err(_) => {
                        self.notice =
                            Some((false, t("Não consegui gravar o arquivo do perfil.").into()))
                    }
                }
            }
        }
    }

    fn import_profile(&mut self) {
        #[cfg(windows)]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t("Perfil GearFree"), &["json"])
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
                        if !file.profile_names.is_empty() {
                            self.settings.profile_names = file.profile_names;
                            self.settings.save();
                        }
                        self.notice = Some((
                            true,
                            t("Perfil importado. Toque em Salvar no mouse para gravar.").into(),
                        ));
                    }
                    None => {
                        self.notice =
                            Some((false, t("Esse arquivo não é um perfil do GearFree.").into()))
                    }
                }
            }
        }
    }

    fn tela_ajustes(&self, cx: &mut Context<Self>) -> gpui::Div {
        let linha_opcao =
            |titulo: &'static str,
             sub: &'static str,
             ligado: bool,
             id: &'static str,
             acao: fn(&mut GearFree, bool)| {
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(texto_forte(titulo, 15.0, TEXTO))
                            .child(texto(sub, 12.5, SUAVE)),
                    )
                    .child(interruptor(ligado).id(id).on_click(cx.listener(
                        move |app, _, _, cx| {
                            acao(app, !ligado);
                            cx.notify();
                        },
                    )))
            };
        let mut levantamento = div().flex().gap(px(8.0));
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
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                        cartao()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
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
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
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
                    .child(barra(self.debounce_ms as f32 / 20.0, 700.0, 7.0)),
            )
            .child(
                cartao()
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(linha_opcao(
                        t("Aviso de bateria fraca"),
                        t("notificação do Windows abaixo de 20%"),
                        self.settings.low_battery_alert,
                        "op-bateria",
                        |app, v| {
                            app.settings.low_battery_alert = v;
                            app.settings.save();
                        },
                    ))
                    .child(linha_opcao(
                        t("Iniciar minimizado com o Windows"),
                        t("direto na bandeja, sem abrir janela"),
                        self.settings.start_with_windows,
                        "op-iniciar",
                        |app, v| {
                            app.settings.start_with_windows = v;
                            app.settings.save();
                            set_start_with_windows(v);
                        },
                    ))
                    .child(linha_opcao(
                        t("Fechar deixa na bandeja"),
                        t("desligado, fechar encerra o GearFree"),
                        self.settings.close_to_tray,
                        "op-bandeja",
                        |app, v| {
                            app.settings.close_to_tray = v;
                            app.settings.save();
                            CLOSE_TO_TRAY.store(v, std::sync::atomic::Ordering::SeqCst);
                        },
                    )),
            )
            .child({
                let mut opcoes = div().flex().gap(px(8.0));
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
                            app.settings.save();
                            apply_preference(valor);
                            app.update_status = tf("versão {}", &[VERSION]);
                            cx.notify();
                        }));
                    opcoes = opcoes.child(if selecionado {
                        item.bg(degrade(90.0, ACENTO, 0x009e8c))
                            .border_color(rgb(ACENTO))
                    } else {
                        item.bg(rgb(CARTAO)).border_color(rgb(BORDA))
                    });
                }
                cartao()
                    .p(px(18.0))
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(texto_forte(t("Idioma"), 15.0, TEXTO))
                            .child(texto(
                                t("segue o idioma do Windows ou o escolhido aqui"),
                                12.5,
                                SUAVE,
                            )),
                    )
                    .child(opcoes)
            })
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(
                        cartao()
                            .flex_1()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(texto_forte(t("Apoie o projeto"), 15.0, TEXTO))
                            .child(texto(t("gratuito e aberto; um café ajuda"), 12.5, SUAVE))
                            .child(
                                botao("Ko-fi", true).id("kofi-ajustes").on_click(
                                    |_, _, _| {
                                        open_url("https://ko-fi.com/harleynascimento")
                                    },
                                ),
                            ),
                    )
                    .child(
                        cartao()
                            .flex_1()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(texto_forte(t("Atualização"), 15.0, TEXTO))
                            .child(texto(self.update_status.clone(), 12.5, SUAVE))
                            .child(
                                botao(t("Verificar"), false).id("atualizar").on_click(
                                    cx.listener(|app, _, _, cx| {
                                        if app.update_rx.is_none() {
                                            app.update_status = t("verificando…").into();
                                            let (tx, rx) = std::sync::mpsc::channel();
                                            app.update_rx = Some(rx);
                                            std::thread::spawn(move || {
                                                let _ = tx.send(update_flow());
                                            });
                                        }
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
                    .child(
                        cartao()
                            .flex_1()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(texto_forte(t("Diagnóstico da leitura"), 15.0, TEXTO))
                            .child(texto(t("respostas cruas do receptor"), 12.5, SUAVE))
                            .child(
                                botao(t("Copiar"), false).id("diagnostico").on_click(
                                    cx.listener(|app, _, _, cx| {
                                        if let Ok(mut clip) = arboard::Clipboard::new() {
                                            let _ =
                                                clip.set_text(format!("{}\n{}", app.mouse.diagnostic, diagnostico_janelas()));
                                            app.notice =
                                                Some((true, t("Diagnóstico copiado.").into()));
                                        }
                                        cx.notify();
                                    }),
                                ),
                            ),
                    ),
            )
            .child(texto(
                t("Fechar deixa o GearFree na bandeja. Sair de vez: botão direito no ícone, Sair."),
                12.0,
                0x6b7288,
            ))
    }

    fn tela_controle(&self) -> gpui::Div {
        div().flex().flex_col().gap(px(12.0)).child(
            div().with_animation("controle", entrada(850), |el, delta| {
                el.relative()
                    .top(px((1.0 - delta) * 22.0))
                    .opacity(delta)
                    .child(
                        cartao()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(texto_forte("8BitDo Pro 3", 26.0, TEXTO))
                            .child(texto(
                                t("Próximo módulo do GearFree. Primeiro mapeamos o protocolo com evidência e teste no seu controle, depois a tela entra com prévia aprovada. Nada de comando chutado."),
                                13.5,
                                SUAVE,
                            ))
                            .child(barra(0.12 * delta, 320.0, 7.0))
                            .child(texto(t("mapeamento do protocolo: em breve"), 12.0, SUAVE)),
                    )
            }),
        )
    }
}

// Bandeja e janela no Windows, explícitos via Win32: fechar
// esconde de verdade com ShowWindow, sumindo da barra de
// tarefas, sem confiar só no framework. Erro repetido duas
// vezes em outros apps, aqui a prova é o teste no PC real.
static CLOSE_TO_TRAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
#[cfg(windows)]
static HWND_ATUAL: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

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
        pub fn IsWindowVisible(hwnd: Hwnd) -> i32;
        pub fn GetWindowRect(hwnd: Hwnd, rect: *mut [i32; 4]) -> i32;
        pub fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    }
    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetCurrentProcessId() -> u32;
        pub fn CreateMutexW(attrs: *const u8, owner: i32, name: *const u16) -> isize;
        pub fn GetLastError() -> u32;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        pub fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const u8, size: u32) -> i32;
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Instância única: segunda abertura traz a janela existente para
/// frente e encerra, sem processo novo atrás da primeira, que era
/// a moldura fantasma vista na captura.
/// Registro de abertura em %APPDATA%\\GearFree\\abertura.log:
/// app sem console não pode fechar em silêncio sem deixar rastro.
fn registrar_abertura(etapa: &str) {
    use std::io::Write;
    let principal = Settings::path().with_file_name("abertura.log");
    let reserva = std::env::temp_dir().join("GearFree-abertura.log");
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

#[cfg(windows)]
fn instancia_unica() {
    unsafe {
        let nome = wide("GearFree-instancia-unica");
        win::CreateMutexW(std::ptr::null(), 0, nome.as_ptr());
        if win::GetLastError() != 183 {
            registrar_abertura("instancia principal");
            return;
        }
        // Já há um GearFree vivo, provavelmente na bandeja. A
        // versão anterior encerrava aqui sem conferir se a janela
        // existente apareceu: se ela estava escondida e o
        // ShowWindow não a trazia, clicar no atalho parecia abrir
        // e fechar na mesma hora. Agora só encerra depois de ver
        // a janela visível; se ela não aparecer, esta abertura
        // segue e abre a própria janela.
        registrar_abertura("segunda abertura, trazendo a existente");
        for _ in 0..40 {
            let titulo = wide("GearFree");
            let hwnd = win::FindWindowW(std::ptr::null(), titulo.as_ptr());
            if hwnd != 0 {
                win::ShowWindow(hwnd, 9); // SW_RESTORE
                win::ShowWindow(hwnd, 5); // SW_SHOW
                win::SetForegroundWindow(hwnd);
                if win::IsWindowVisible(hwnd) != 0 {
                    registrar_abertura("janela existente visivel, encerrando a segunda");
                    std::process::exit(0);
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        registrar_abertura("janela existente nao apareceu, abrindo esta");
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
    let mut linhas = vec![format!("janelas do processo, principal {principal:#x}:")];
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
/// principal: auxiliar do GPUI ou da bandeja não pode deixar
/// moldura transparente sobre a área de trabalho.
#[cfg(windows)]
fn esconder_auxiliares() {
    let principal = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    // Sem o HWND da principal guardado, esconder auxiliares
    // esconderia a própria janela do app: abre e some na hora.
    if principal == 0 {
        return;
    }
    for j in listar_janelas() {
        if j.hwnd == principal || !j.visivel || j.titulo == "GearFree" {
            continue;
        }
        if j.rect[2] - j.rect[0] <= 0 || j.rect[3] - j.rect[1] <= 0 {
            continue;
        }
        unsafe {
            // WS_EX_TOOLWINDOW e DWM sem renderização de moldura
            // tiram sombra e presença na barra de tarefas.
            let ex = win::GetWindowLongPtrW(j.hwnd, -20);
            win::SetWindowLongPtrW(j.hwnd, -20, ex | 0x80);
            let politica: i32 = 1; // DWMNCRP_DISABLED
            win::DwmSetWindowAttribute(
                j.hwnd,
                2, // DWMWA_NCRENDERING_POLICY
                &politica as *const i32 as *const u8,
                4,
            );
            win::ShowWindow(j.hwnd, 0);
            win::SetWindowPos(
                j.hwnd,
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

#[cfg(windows)]
fn mostrar_janela(mostrar: bool) {
    let hwnd = HWND_ATUAL.load(std::sync::atomic::Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            let politica: i32 = if mostrar { 0 } else { 1 };
            win::DwmSetWindowAttribute(hwnd, 2, &politica as *const i32 as *const u8, 4);
            if mostrar {
                win::ShowWindow(hwnd, 9); // SW_RESTORE
            }
            win::ShowWindow(hwnd, if mostrar { 5 } else { 0 });
            if !mostrar {
                win::SetWindowPos(
                    hwnd,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0x0080 | 0x0010 | 0x0002 | 0x0001 | 0x0004,
                );
            } else {
                win::SetForegroundWindow(hwnd);
            }
        }
    }
    esconder_auxiliares();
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

#[cfg(windows)]
fn create_tray(app: &mut GearFree) {
    use tray_icon::menu::{Menu, MenuItem};
    let menu = Menu::new();
    let open = MenuItem::new(t("Abrir"), true, None);
    let quit_item = MenuItem::new(t("Sair"), true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&quit_item);
    let open_id = open.id().clone();
    let quit_id = quit_item.id().clone();
    tray_icon::menu::MenuEvent::set_event_handler(Some(
        move |event: tray_icon::menu::MenuEvent| {
            if event.id == open_id {
                mostrar_janela(true);
            } else if event.id == quit_id {
                std::process::exit(0);
            }
        },
    ));
    tray_icon::TrayIconEvent::set_event_handler(Some(|event| {
        if matches!(
            event,
            tray_icon::TrayIconEvent::Click {
                button: tray_icon::MouseButton::Left,
                ..
            } | tray_icon::TrayIconEvent::DoubleClick { .. }
        ) {
            mostrar_janela(true);
        }
    }));
    if let Ok(icon) = tray_icon::Icon::from_rgba(tray_icon_rgba(32), 32, 32) {
        app.tray = tray_icon::TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("GearFree")
            .with_icon(icon)
            .build()
            .ok();
    }
}

fn main() {
    // Primeira coisa do processo, antes de qualquer outra: se nem
    // esta linha aparecer, o executável morreu antes do main.
    registrar_abertura("abertura iniciada");
    std::panic::set_hook(Box::new(|info| {
        registrar_abertura(&format!("panico: {info}"));
    }));
    #[cfg(windows)]
    instancia_unica();
    // Sem DirectComposition: com WS_EX_NOREDIRECTIONBITMAP a janela
    // escondida deixava uma moldura transparente enorme com sombra
    // sobre a área de trabalho, igual ao protótipo do Farol. Com a
    // troca normal do HWND, esconder some de verdade. Chave lida na
    // fonte do GPUI vendorizado, platform/windows/platform.rs.
    #[cfg(windows)]
    std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    let settings = Settings::load();
    // Autocura do autostart: versões antigas gravavam a chave Run
    // apontando para o executável extraído do zip, com marca de
    // download, e o Windows mostrava o SmartScreen a cada início.
    // Reescrever na abertura aponta para o executável instalado,
    // limpo, igual ao Recomp Save Sync. A marca de download do
    // próprio executável também sai aqui.
    #[cfg(windows)]
    {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(format!("{}:Zone.Identifier", exe.to_string_lossy()));
        }
        if settings.start_with_windows {
            set_start_with_windows(true);
        }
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
        let bounds = Bounds::centered(None, size(px(1024.0), px(680.0)), cx);
        let janela = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("GearFree".into()),
                        ..Default::default()
                    }),
                    is_resizable: false,
                    show: !start_minimized,
                    focus: !start_minimized,
                    window_min_size: Some(size(px(1024.0), px(680.0))),
                    ..Default::default()
                },
                |window, cx| {
                    #[cfg(windows)]
                    guardar_hwnd(window);
                    window.on_window_should_close(cx, |_, _| {
                        if CLOSE_TO_TRAY.load(std::sync::atomic::Ordering::SeqCst) {
                            #[cfg(windows)]
                            mostrar_janela(false);
                            false
                        } else {
                            std::process::exit(0);
                        }
                    });
                    if start_minimized {
                        #[cfg(windows)]
                        mostrar_janela(false);
                    }
                    cx.new(|cx| {
                        let mut app = GearFree::new(cx);
                        #[cfg(windows)]
                        create_tray(&mut app);
                        app
                    })
                },
            )
            .expect("abrir a janela do GearFree");
        let _ = janela;
        #[cfg(windows)]
        {
            esconder_auxiliares();
            std::thread::spawn(|| {
                for _ in 0..100 {
                    esconder_auxiliares();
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

/// Verifica a versão nova no GitHub e, havendo, baixa o instalador e
/// abre. Nunca termina só no aviso de que há versão nova.
fn update_flow() -> String {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = ureq::get(&url).set("User-Agent", "GearFree").call();
    let json: serde_json::Value = match response {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(_) => return t("Não consegui ler a resposta do GitHub.").into(),
        },
        Err(ureq::Error::Status(404, _)) => {
            return tf("versão {}, a mais nova publicada", &[VERSION])
        }
        Err(_) => return t("Sem ligação com o GitHub agora. Tente de novo depois.").into(),
    };
    let tag = json["tag_name"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches('v');
    if !is_newer(tag, VERSION) {
        return tf("versão {}, a mais nova", &[VERSION]);
    }
    let asset = json["assets"].as_array().and_then(|assets| {
        assets.iter().find(|a| {
            a["name"]
                .as_str()
                .map(|n| n.to_lowercase().contains("instalador") && n.ends_with(".exe"))
                .unwrap_or(false)
        })
    });
    let Some(download_url) = asset.and_then(|a| a["browser_download_url"].as_str()) else {
        return tf("Há a versão {}, mas sem instalador na publicação.", &[tag]);
    };
    let file_name = asset
        .and_then(|a| a["name"].as_str())
        .unwrap_or("GearFree-instalador.exe")
        .to_string();
    let dest = std::env::temp_dir().join(&file_name);
    match ureq::get(download_url).set("User-Agent", "GearFree").call() {
        Ok(r) => {
            let mut reader = r.into_reader();
            let mut file = match std::fs::File::create(&dest) {
                Ok(f) => f,
                Err(_) => return t("Não consegui guardar o instalador baixado.").into(),
            };
            if std::io::copy(&mut reader, &mut file).is_err() {
                return t("O download do instalador falhou no meio.").into();
            }
        }
        Err(_) => return t("Não consegui baixar o instalador da versão nova.").into(),
    }
    open_file(&dest);
    tf(
        "Instalador da versão {} baixado e aberto. Feche o GearFree pela bandeja se ele pedir.",
        &[tag],
    )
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

/// Engrenagem do GearFree desenhada em código para a bandeja,
/// traço grosso e contraste em barra clara e escura.
fn tray_icon_rgba(size: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32 - 0.5;
            let v = (y as f32 + 0.5) / size as f32 - 0.5;
            let r = (u * u + v * v).sqrt();
            let ang = v.atan2(u);
            // Oito dentes: raio externo oscila com o ângulo.
            let dente = (ang * 8.0).cos() > 0.25;
            let externo = if dente { 0.48 } else { 0.38 };
            let px: [u8; 4] = if r > externo || r < 0.14 {
                [0, 0, 0, 0]
            } else if r > externo - 0.045 || r < 0.185 {
                [7, 24, 32, 255]
            } else {
                [0, 191, 166, 255]
            };
            rgba.extend_from_slice(&px);
        }
    }
    rgba
}

fn set_start_with_windows(enabled: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if enabled {
            let instalado = std::env::var_os("LOCALAPPDATA")
                .map(|base| {
                    std::path::PathBuf::from(base)
                        .join("GearFree")
                        .join("GearFree.exe")
                })
                .filter(|p| p.exists());
            if let Ok(exe) = instalado.map(Ok).unwrap_or_else(std::env::current_exe) {
                let value = format!("\"{}\" --minimized", exe.to_string_lossy());
                let _ = std::process::Command::new("reg")
                    .args([
                        "add",
                        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                        "/v",
                        "GearFree",
                        "/t",
                        "REG_SZ",
                        "/d",
                        &value,
                        "/f",
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
        } else {
            let _ = std::process::Command::new("reg")
                .args([
                    "delete",
                    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                    "/v",
                    "GearFree",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    }
    #[cfg(not(windows))]
    let _ = enabled;
}

fn battery_history_path() -> std::path::PathBuf {
    Settings::path().with_file_name("battery-history.json")
}

fn load_battery_history() -> Vec<(u64, u8, bool)> {
    std::fs::read_to_string(battery_history_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Registra a bateria para aprender o desgaste real deste mouse:
/// amostras com hora, percentual e se estava no cabo (carregando).
fn record_battery(st: &mut GearFree) {
    let Some(b) = st.mouse.battery else { return };
    let cable = st.charging();
    let now = now_secs();
    if let Some((t, last, last_cable)) = st.battery_history.last() {
        if *last == b && *last_cable == cable && now.saturating_sub(*t) < 1800 {
            return;
        }
    }
    st.battery_history.push((now, b, cable));
    let cutoff = now.saturating_sub(60 * 24 * 3600);
    st.battery_history.retain(|(t, _, _)| *t >= cutoff);
    if st.battery_history.len() > 4000 {
        let excess = st.battery_history.len() - 4000;
        st.battery_history.drain(..excess);
    }
    if let Ok(text) = serde_json::to_string(&st.battery_history) {
        let path = battery_history_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, text);
    }
}

/// Previsão a partir do padrão real de descarga: soma as quedas de
/// bateria fora do cabo e divide pelas horas observadas, com peso
/// maior para as quedas recentes. Sem dados suficientes, usa a
/// medição pública a 1000 Hz (cerca de 60 h) e avisa que aprende.
fn battery_forecast(st: &GearFree, battery: u8) -> String {
    // No cabo, o mouse está carregando: previsão até 100% pela
    // velocidade de carga real aprendida das amostras no cabo.
    if st.charging() {
        if battery >= 100 {
            return t("carga completa").to_string();
        }
        let mut weighted_gain = 0.0f64;
        let mut weighted_hours = 0.0f64;
        let now = now_secs();
        for pair in st.battery_history.windows(2) {
            let (t1, b1, cable1) = pair[0];
            let (t2, b2, cable2) = pair[1];
            if !cable1 || !cable2 || b2 <= b1 {
                continue;
            }
            let hours = (t2.saturating_sub(t1)) as f64 / 3600.0;
            if !(0.02..=8.0).contains(&hours) {
                continue;
            }
            let age_days = now.saturating_sub(t2) as f64 / 86400.0;
            let weight = 0.5f64.powf(age_days / 14.0);
            weighted_gain += (b2 - b1) as f64 * weight;
            weighted_hours += hours * weight;
        }
        let remaining = (100 - battery) as f64;
        if weighted_gain >= 3.0 && weighted_hours >= 0.25 {
            let per_hour = weighted_gain / weighted_hours;
            if per_hour > 1.0 {
                let hours = remaining / per_hour;
                return tf("carregando, 100% em cerca de {}", &[&format_hours(hours)]);
            }
        }
        // Reserva honesta: especificação de carga de 3 a 5 horas,
        // meio do caminho, rotulada como aprendendo.
        let hours = remaining / 25.0;
        return tf(
            "carregando, 100% em cerca de {}, aprendendo",
            &[&format_hours(hours)],
        );
    }
    let mut weighted_drop = 0.0f64;
    let mut weighted_hours = 0.0f64;
    let now = now_secs();
    for pair in st.battery_history.windows(2) {
        let (t1, b1, cable1) = pair[0];
        let (t2, b2, cable2) = pair[1];
        if cable1 || cable2 || b2 >= b1 {
            continue;
        }
        let hours = (t2.saturating_sub(t1)) as f64 / 3600.0;
        if !(0.05..=12.0).contains(&hours) {
            continue;
        }
        let age_days = now.saturating_sub(t2) as f64 / 86400.0;
        let weight = 0.5f64.powf(age_days / 14.0);
        weighted_drop += (b1 - b2) as f64 * weight;
        weighted_hours += hours * weight;
    }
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
        &[&((battery as f32 * 0.60).round() as u32).to_string()],
    )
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
