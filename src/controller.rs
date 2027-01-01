//! Controle 8BitDo Pro 3, fase 1: só leitura segura.
//!
//! Fontes: SDL (driver HIDAPI 8BitDo) para o modo D, manual do
//! Pro 3 para os modos e a bateria oficial de 1000 mAh, cerca de
//! 20 h de uso e 4 h de carga. Nada aqui grava configuração no
//! controle: sem feature report de modo aprimorado (0x06 do SDL),
//! sem ativar a telemetria 600a, que derruba o XInput do receptor,
//! e sem firmware, que é só pelo Ultimate Software V2 oficial.
//! A única escrita é a vibração de teste pelo XInput, a pedido
//! explícito na tela, com parada automática. O pacote de vibração
//! do modo D (report 0x05) está montado e testado abaixo, mas não
//! é enviado nesta fase: o tamanho exato do report de saída ainda
//! não foi provado no aparelho real, e comando chutado não entra.
//!
//! Identidades (VID 2dc8):
//! - 6009: modo D, cabo USB ou Bluetooth candidato. Report de
//!   entrada rico lido de forma passiva, com bateria real.
//! - 310b acordado e 3109 ocioso: receptor 2,4 GHz em XInput de
//!   fábrica, só quando a product string diz Pro 3 Receiver. O
//!   310b sozinho também é de outro modelo (Ultimate 2), então
//!   PID genérico nunca vira Pro 3. Fonte do dock: relato no
//!   SDL, issue 14252, 310b com o controle fora do dock e 3109
//!   com o controle no dock. Por isso 3109 é estado próprio de
//!   dock carregando, sem percentual inventado, e não um
//!   genérico sem leitura.
//! - 600a: telemetria do receptor. Reconhecida no diagnóstico e
//!   nunca ativada nesta fase.
//!
//! No Windows o manual manda cabo ou 2,4 GHz com a chave em X, ou
//! cabo em D (DInput). S é Switch e Bluetooth no Windows não é
//! caminho oficial; se o 6009 aparecer por Bluetooth, ele é lido
//! como candidato e a tela diz isso.

use std::sync::mpsc::{Receiver, Sender};

pub const VID_8BITDO: u16 = 0x2dc8;
pub const PID_MODO_D: u16 = 0x6009;
pub const PID_RECEPTOR_ACORDADO: u16 = 0x310b;
pub const PID_RECEPTOR_OCIOSO: u16 = 0x3109;
pub const PID_TELEMETRIA: u16 = 0x600a;

/// Classe de um aparelho enumerado, pela identidade e pela
/// product string. Função pura, testada sem hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// 6009: modo D, leitura passiva do report rico.
    ModoD,
    /// Receptor Pro 3 acordado, XInput de fábrica.
    ReceptorAcordado,
    /// Receptor Pro 3 ocioso, controle dormindo ou no dock.
    ReceptorOcioso,
    /// 600a: telemetria reconhecida, nunca ativada.
    Telemetria,
    /// Outro aparelho 8BitDo, incluindo 310b sem product string
    /// de Pro 3 Receiver, que é de outro modelo.
    Outro8BitDo,
    /// Nem é 8BitDo.
    NaoE8BitDo,
}

/// A product string diz Pro 3 Receiver, sem depender de maiúscula,
/// espaço ou hífen. É ela que distingue o receptor do Pro 3 do
/// 310b genérico de outro modelo.
pub fn produto_e_receptor_pro3(produto: Option<&str>) -> bool {
    let Some(produto) = produto else {
        return false;
    };
    let limpo: String = produto
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    limpo.contains("pro3") && limpo.contains("receiver")
}

pub fn classify(vid: u16, pid: u16, produto: Option<&str>) -> Class {
    if vid != VID_8BITDO {
        return Class::NaoE8BitDo;
    }
    match pid {
        PID_MODO_D => Class::ModoD,
        PID_RECEPTOR_ACORDADO if produto_e_receptor_pro3(produto) => Class::ReceptorAcordado,
        PID_RECEPTOR_OCIOSO if produto_e_receptor_pro3(produto) => Class::ReceptorOcioso,
        PID_TELEMETRIA => Class::Telemetria,
        _ => Class::Outro8BitDo,
    }
}

/// Transporte confirmado do controle, para a tela e a bandeja.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transport {
    #[default]
    None,
    /// Modo D pelo cabo USB.
    CaboD,
    /// Modo D por Bluetooth, candidato não oficial no Windows.
    BluetoothD,
    /// Modo D com barramento desconhecido na enumeração.
    ModoD,
    /// Receptor 2,4 GHz em XInput, controle acordado.
    Receptor,
    /// Receptor ocioso 3109: controle no dock, carregando.
    Dock,
    /// Só a telemetria 600a enumerada, sem ativar nada.
    SoTelemetria,
}

/// Bateria grosseira do XInput, rotulada como nível e nunca
/// convertida em percentual inventado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoarseBattery {
    Vazia,
    Baixa,
    Media,
    Cheia,
    /// Ligado por fio segundo o XInput.
    ComFio,
    Desconhecida,
}

/// Bateria grosseira a partir do XInputGetBatteryInformation:
/// tipo 0 desconectado, 1 com fio, 2 alcalina, 3 NiMH e nível de
/// 0 vazia a 3 cheia. Função pura.
pub fn coarse_battery(tipo: u8, nivel: u8) -> Option<CoarseBattery> {
    match tipo {
        0 => None,
        1 => Some(CoarseBattery::ComFio),
        2 | 3 => Some(match nivel {
            0 => CoarseBattery::Vazia,
            1 => CoarseBattery::Baixa,
            2 => CoarseBattery::Media,
            _ => CoarseBattery::Cheia,
        }),
        _ => Some(CoarseBattery::Desconhecida),
    }
}

// Botões no mapa comum dos dois caminhos, modo D e XInput, para
// o teste ao vivo acender o mesmo nome nos dois.
pub const BTN_A: u32 = 1 << 0;
pub const BTN_B: u32 = 1 << 1;
pub const BTN_X: u32 = 1 << 2;
pub const BTN_Y: u32 = 1 << 3;
pub const BTN_L1: u32 = 1 << 4;
pub const BTN_R1: u32 = 1 << 5;
pub const BTN_L2: u32 = 1 << 6;
pub const BTN_R2: u32 = 1 << 7;
pub const BTN_PL: u32 = 1 << 8;
pub const BTN_PR: u32 = 1 << 9;
pub const BTN_SELECT: u32 = 1 << 10;
pub const BTN_START: u32 = 1 << 11;
pub const BTN_HOME: u32 = 1 << 12;
pub const BTN_L3: u32 = 1 << 13;
pub const BTN_R3: u32 = 1 << 14;
pub const BTN_L4: u32 = 1 << 15;
pub const BTN_R4: u32 = 1 << 16;

/// Nomes dos botões para o teste ao vivo, na ordem da tela. São os
/// nomes gravados no controle, iguais nos três idiomas.
pub const BUTTONS: &[(u32, &str)] = &[
    (BTN_A, "A"),
    (BTN_B, "B"),
    (BTN_X, "X"),
    (BTN_Y, "Y"),
    (BTN_L1, "L1"),
    (BTN_R1, "R1"),
    (BTN_L2, "L2"),
    (BTN_R2, "R2"),
    (BTN_L4, "L4"),
    (BTN_R4, "R4"),
    (BTN_PL, "PL"),
    (BTN_PR, "PR"),
    (BTN_SELECT, "Select"),
    (BTN_START, "Start"),
    (BTN_HOME, "Home"),
    (BTN_L3, "L3"),
    (BTN_R3, "R3"),
];

/// Estado ao vivo dos comandos. Eixos em coordenada de tela:
/// X para a direita e Y para baixo, positivos, nos dois caminhos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadState {
    pub buttons: u32,
    /// Direcional em chapéu: 0 cima, 1 cima-direita, até 7
    /// cima-esquerda, 8 ou mais neutro.
    pub hat: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    pub l2: u8,
    pub r2: u8,
}

impl PadState {
    pub fn pressed(&self, botao: u32) -> bool {
        self.buttons & botao != 0
    }
}

/// Report de entrada do modo D já lido: comandos, bateria real e
/// carregando, pelo byte 14, bit 7 carregando e bits 0 a 6 nível.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DReport {
    pub report_id: u8,
    pub pad: PadState,
    pub battery: u8,
    pub charging: bool,
}

fn eixo_u8(valor: u8) -> i16 {
    // Centro 0x7f segundo a fonte, escala para a faixa do XInput.
    ((valor as i32 - 0x7f) * 257).clamp(-32768, 32767) as i16
}

/// Lê o report rico do modo D, byte a byte, sem tocar no aparelho.
/// Report 0x04 no cabo USB, 0x01 no Bluetooth e 0x03 também
/// aceito. Byte 1 chapéu, 2 a 5 analógicos com centro 0x7f, 6 R2
/// e 7 L2, 8 face, L1, R1, PL e PR, 9 select, start, home, L3 e
/// R3, 10 L4 e R4, 14 bateria. A ordem dos bits dentro de cada
/// byte segue o mapa do SDL e ainda pede conferência no aparelho
/// real, por isso o diagnóstico guarda o report cru.
pub fn parse_d_report(dados: &[u8]) -> Option<DReport> {
    if dados.len() < 15 {
        return None;
    }
    let report_id = dados[0];
    if !matches!(report_id, 0x04 | 0x01 | 0x03) {
        return None;
    }
    let b8 = dados[8];
    let b9 = dados[9];
    let b10 = dados[10];
    let mut buttons = 0u32;
    let mapa: [(u8, u8, u32); 15] = [
        (b8, 0x01, BTN_A),
        (b8, 0x02, BTN_B),
        (b8, 0x04, BTN_X),
        (b8, 0x08, BTN_Y),
        (b8, 0x10, BTN_L1),
        (b8, 0x20, BTN_R1),
        (b8, 0x40, BTN_PL),
        (b8, 0x80, BTN_PR),
        (b9, 0x01, BTN_SELECT),
        (b9, 0x02, BTN_START),
        (b9, 0x04, BTN_HOME),
        (b9, 0x10, BTN_L3),
        (b9, 0x20, BTN_R3),
        (b10, 0x01, BTN_L4),
        (b10, 0x02, BTN_R4),
    ];
    for (byte, bit, botao) in mapa {
        if byte & bit != 0 {
            buttons |= botao;
        }
    }
    let r2 = dados[6];
    let l2 = dados[7];
    if l2 > 10 {
        buttons |= BTN_L2;
    }
    if r2 > 10 {
        buttons |= BTN_R2;
    }
    let bateria = dados[14];
    Some(DReport {
        report_id,
        pad: PadState {
            buttons,
            hat: dados[1],
            lx: eixo_u8(dados[2]),
            ly: eixo_u8(dados[3]),
            rx: eixo_u8(dados[4]),
            ry: eixo_u8(dados[5]),
            l2,
            r2,
        },
        battery: (bateria & 0x7f).min(100),
        charging: bateria & 0x80 != 0,
    })
}

#[allow(dead_code)]
/// Pacote de vibração do modo D, report de saída 0x05 com motor
/// baixo e alto. Montado e testado, mas não enviado nesta fase,
/// até o tamanho do report ser provado no aparelho real.
pub fn rumble_packet(motor_baixo: u8, motor_alto: u8) -> [u8; 8] {
    [0x05, motor_baixo, motor_alto, 0, 0, 0, 0, 0]
}

/// Estado do XInput no mesmo mapa de botões do modo D. Função
/// pura: bits padrão do XInput, chapéu do direcional e Y virado
/// para coordenada de tela.
#[allow(clippy::too_many_arguments)]
pub fn parse_xinput(botoes: u16, l2: u8, r2: u8, lx: i16, ly: i16, rx: i16, ry: i16) -> PadState {
    let mut buttons = 0u32;
    let mapa: [(u16, u32); 10] = [
        (0x1000, BTN_A),
        (0x2000, BTN_B),
        (0x4000, BTN_X),
        (0x8000, BTN_Y),
        (0x0100, BTN_L1),
        (0x0200, BTN_R1),
        (0x0020, BTN_SELECT),
        (0x0010, BTN_START),
        (0x0040, BTN_L3),
        (0x0080, BTN_R3),
    ];
    for (bit, botao) in mapa {
        if botoes & bit != 0 {
            buttons |= botao;
        }
    }
    if l2 > 10 {
        buttons |= BTN_L2;
    }
    if r2 > 10 {
        buttons |= BTN_R2;
    }
    // Direcional do XInput: cima 0x0001, baixo 0x0002, esquerda
    // 0x0004, direita 0x0008, virando chapéu de 0 a 7.
    let cima = botoes & 0x0001 != 0;
    let baixo = botoes & 0x0002 != 0;
    let esquerda = botoes & 0x0004 != 0;
    let direita = botoes & 0x0008 != 0;
    let hat = match (cima, baixo, esquerda, direita) {
        (true, false, false, true) => 1,
        (true, false, true, false) => 7,
        (true, false, _, _) => 0,
        (false, true, false, true) => 3,
        (false, true, true, false) => 5,
        (false, true, _, _) => 4,
        (false, false, false, true) => 2,
        (false, false, true, false) => 6,
        _ => 8,
    };
    PadState {
        buttons,
        hat,
        lx,
        ly: ly.saturating_neg(),
        rx,
        ry: ry.saturating_neg(),
        l2,
        r2,
    }
}

/// Confirmação por duas observações seguidas iguais: presença que
/// pisca uma vez na enumeração não troca o transporte na tela, e
/// troca de verdade entra na segunda sonda, sem reabrir o app.
#[derive(Clone, Debug)]
pub struct Confirmador<T: Clone + PartialEq> {
    confirmado: Option<T>,
    candidato: Option<T>,
}

impl<T: Clone + PartialEq> Default for Confirmador<T> {
    fn default() -> Self {
        Self {
            confirmado: None,
            candidato: None,
        }
    }
}

impl<T: Clone + PartialEq> Confirmador<T> {
    /// Observa uma assinatura. Verdadeiro só quando ela se repete
    /// e vira o estado confirmado, diferente do anterior.
    pub fn observar(&mut self, assinatura: T) -> bool {
        if self.confirmado.as_ref() == Some(&assinatura) {
            self.candidato = None;
            return false;
        }
        if self.candidato.as_ref() == Some(&assinatura) {
            self.confirmado = Some(assinatura);
            self.candidato = None;
            return true;
        }
        self.candidato = Some(assinatura);
        false
    }

    pub fn confirmado(&self) -> Option<&T> {
        self.confirmado.as_ref()
    }
}

/// Estado do controle para a interface, montado na thread de
/// presença e entregue por canal. Percentual só quando é leitura
/// real do modo D; pelo receptor a bateria é o nível grosseiro do
/// XInput, sem percentual inventado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControllerState {
    pub connected: bool,
    pub transport: Transport,
    /// Receptor Pro 3 enumerado, acordado ou ocioso.
    pub receiver_present: bool,
    /// Product string do aparelho escolhido, quando enumerado.
    pub product: String,
    /// Percentual real, só do report do modo D.
    pub battery: Option<u8>,
    pub charging: bool,
    /// Carregando é leitura de verdade, e não ausência de dado.
    pub charging_known: bool,
    /// Nível grosseiro do XInput, pelo receptor.
    pub coarse_battery: Option<CoarseBattery>,
    /// Comandos ao vivo, quando há leitura.
    pub pad: Option<PadState>,
    /// Índice XInput em uso, de 0 a 3, pelo receptor.
    pub xinput_index: Option<u32>,
    /// Hora unix da última leitura de bateria real.
    pub last_read_secs: u64,
    pub rumble_active: bool,
    /// Enumeração e estado crus, para copiar no diagnóstico.
    pub diagnostic: String,
}

/// Estado do controle no dock, pelo receptor ocioso 3109:
/// presente e carregando nos contatos do dock, sem percentual,
/// porque nesse estado não há leitura de bateria para mostrar.
/// Função pura, testada sem hardware.
pub fn estado_dock(produto: String) -> ControllerState {
    ControllerState {
        connected: true,
        transport: Transport::Dock,
        receiver_present: true,
        product: produto,
        charging: true,
        charging_known: true,
        ..Default::default()
    }
}

pub enum Command {
    /// Vibração de teste pelo XInput, só a pedido na tela.
    RumbleStart,
    RumbleStop,
    /// Sonda de presença agora, sem esperar o ritmo da thread.
    Refresh,
    /// Página do controle visível: leitura no ritmo do botão.
    /// Fora dela, ritmo calmo, o aperto não está na tela.
    SetFast(bool),
}

#[cfg(not(windows))]
pub fn spawn() -> (Sender<Command>, Receiver<ControllerState>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<ControllerState>();
    std::thread::spawn(move || {
        let estado = ControllerState {
            diagnostic: "controle: leitura só no Windows nesta fase".into(),
            ..Default::default()
        };
        if rep_tx.send(estado).is_err() {
            return;
        }
        // Sem aparelho para ler fora do Windows: só drena os
        // comandos para o canal não acumular.
        while cmd_rx.recv().is_ok() {}
    });
    (cmd_tx, rep_rx)
}

#[cfg(windows)]
pub fn spawn() -> (Sender<Command>, Receiver<ControllerState>) {
    win::spawn()
}

#[cfg(windows)]
mod win {
    use super::*;
    use hidapi::{BusType, HidApi, HidDevice};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    /// Assinatura da presença: o que precisa se repetir duas
    /// vezes para trocar o transporte confirmado.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Assinatura {
        Nada,
        ModoD {
            caminho: String,
            transporte: Transport,
            produto: String,
        },
        Receptor {
            acordado: bool,
            xinput_mask: u8,
            produto: String,
        },
        SoTelemetria,
    }

    struct Enumeracao {
        assinatura: Assinatura,
        receiver_present: bool,
        linhas: Vec<String>,
    }

    fn agora_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    fn classe_nome(classe: Class) -> &'static str {
        match classe {
            Class::ModoD => "modo D 6009",
            Class::ReceptorAcordado => "receptor Pro 3 acordado",
            Class::ReceptorOcioso => "receptor Pro 3 ocioso 3109, controle no dock",
            Class::Telemetria => "telemetria 600a, nao ativada",
            Class::Outro8BitDo => "outro 8BitDo, ignorado",
            Class::NaoE8BitDo => "nao e 8BitDo",
        }
    }

    /// Enumera só o VID 2dc8, sem abrir aparelho nenhum, e escolhe
    /// a assinatura pela prioridade modo D, receptor acordado,
    /// receptor ocioso e telemetria sozinha.
    fn enumerar(api: &HidApi, xinput_mask: u8) -> Enumeracao {
        let mut linhas = Vec::new();
        let mut modo_d: Vec<(u8, String, Transport, String)> = Vec::new();
        let mut receptor: Option<(bool, String)> = None;
        let mut telemetria = false;
        let mut receiver_present = false;
        for d in api.device_list().filter(|d| d.vendor_id() == VID_8BITDO) {
            let produto = d.product_string().unwrap_or("");
            let classe = classify(d.vendor_id(), d.product_id(), Some(produto));
            let barramento = match d.bus_type() {
                BusType::Usb => "usb",
                BusType::Bluetooth => "bluetooth",
                _ => "desconhecido",
            };
            linhas.push(format!(
                "{:04x}:{:04x} produto {:?} uso {:04x}:{:04x} interface {} barramento {} classe {}",
                d.vendor_id(),
                d.product_id(),
                produto,
                d.usage_page(),
                d.usage(),
                d.interface_number(),
                barramento,
                classe_nome(classe)
            ));
            match classe {
                Class::ModoD => {
                    let transporte = match d.bus_type() {
                        BusType::Usb => Transport::CaboD,
                        BusType::Bluetooth => Transport::BluetoothD,
                        _ => Transport::ModoD,
                    };
                    // Interface de gamepad primeiro: página 1,
                    // uso 5. As outras interfaces do mesmo
                    // aparelho ficam no diagnóstico.
                    let prioridade = if d.usage_page() == 0x0001 && d.usage() == 0x0005 {
                        0
                    } else {
                        1
                    };
                    modo_d.push((
                        prioridade,
                        d.path().to_string_lossy().into_owned(),
                        transporte,
                        produto.to_string(),
                    ));
                }
                Class::ReceptorAcordado | Class::ReceptorOcioso => {
                    receiver_present = true;
                    let acordado = classe == Class::ReceptorAcordado;
                    let trocar = match &receptor {
                        None => true,
                        Some((atual, _)) => acordado && !atual,
                    };
                    if trocar {
                        receptor = Some((acordado, produto.to_string()));
                    }
                }
                Class::Telemetria => telemetria = true,
                Class::Outro8BitDo | Class::NaoE8BitDo => {}
            }
        }
        modo_d.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let assinatura = if let Some((_, caminho, transporte, produto)) = modo_d.into_iter().next()
        {
            Assinatura::ModoD {
                caminho,
                transporte,
                produto,
            }
        } else if let Some((acordado, produto)) = receptor {
            Assinatura::Receptor {
                acordado,
                xinput_mask,
                produto,
            }
        } else if telemetria {
            Assinatura::SoTelemetria
        } else {
            Assinatura::Nada
        };
        Enumeracao {
            assinatura,
            receiver_present,
            linhas,
        }
    }

    // XInput carregado na mão, sem dependência nova: xinput1_4 e,
    // se faltar, xinput1_3. A biblioteca fica aberta pelo resto
    // do processo, de propósito, para os ponteiros seguirem vivos.
    mod xinput {
        use std::sync::OnceLock;

        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        pub struct Gamepad {
            pub buttons: u16,
            pub left_trigger: u8,
            pub right_trigger: u8,
            pub thumb_lx: i16,
            pub thumb_ly: i16,
            pub thumb_rx: i16,
            pub thumb_ry: i16,
        }

        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        pub struct State {
            pub packet: u32,
            pub gamepad: Gamepad,
        }

        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        pub struct Battery {
            pub kind: u8,
            pub level: u8,
        }

        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        pub struct Vibration {
            pub left: u16,
            pub right: u16,
        }

        type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;
        type GetBattery = unsafe extern "system" fn(u32, u8, *mut Battery) -> u32;
        type SetState = unsafe extern "system" fn(u32, *mut Vibration) -> u32;

        pub struct Api {
            get_state: usize,
            get_battery: usize,
            set_state: usize,
        }

        // Ponteiros de função de uma biblioteca que nunca fecha.
        unsafe impl Send for Api {}
        unsafe impl Sync for Api {}

        #[link(name = "kernel32")]
        extern "system" {
            fn LoadLibraryW(nome: *const u16) -> isize;
            fn GetProcAddress(modulo: isize, nome: *const u8) -> usize;
        }

        fn carregar() -> Option<Api> {
            for nome in ["xinput1_4.dll", "xinput1_3.dll"] {
                let largo: Vec<u16> = nome.encode_utf16().chain([0]).collect();
                let modulo = unsafe { LoadLibraryW(largo.as_ptr()) };
                if modulo == 0 {
                    continue;
                }
                let simbolo = |nome: &[u8]| unsafe { GetProcAddress(modulo, nome.as_ptr()) };
                let get_state = simbolo(b"XInputGetState\0");
                let get_battery = simbolo(b"XInputGetBatteryInformation\0");
                let set_state = simbolo(b"XInputSetState\0");
                if get_state != 0 && get_battery != 0 && set_state != 0 {
                    return Some(Api {
                        get_state,
                        get_battery,
                        set_state,
                    });
                }
            }
            None
        }

        pub fn api() -> Option<&'static Api> {
            static API: OnceLock<Option<Api>> = OnceLock::new();
            API.get_or_init(carregar).as_ref()
        }

        impl Api {
            pub fn state(&self, indice: u32) -> Option<State> {
                let mut estado = State::default();
                let funcao: GetState = unsafe { std::mem::transmute(self.get_state) };
                let resultado = unsafe { funcao(indice, &mut estado) };
                (resultado == 0).then_some(estado)
            }

            pub fn battery(&self, indice: u32) -> Option<Battery> {
                let mut bateria = Battery::default();
                let funcao: GetBattery = unsafe { std::mem::transmute(self.get_battery) };
                // Tipo 0 é o controle em si, não o fone.
                let resultado = unsafe { funcao(indice, 0, &mut bateria) };
                (resultado == 0).then_some(bateria)
            }

            pub fn vibrate(&self, indice: u32, esquerdo: u16, direito: u16) -> bool {
                let mut vibracao = Vibration {
                    left: esquerdo,
                    right: direito,
                };
                let funcao: SetState = unsafe { std::mem::transmute(self.set_state) };
                unsafe { funcao(indice, &mut vibracao) == 0 }
            }

            /// Máscara dos índices XInput ligados, de 0 a 3.
            pub fn mask(&self) -> u8 {
                let mut mascara = 0u8;
                for indice in 0..4u32 {
                    if self.state(indice).is_some() {
                        mascara |= 1 << indice;
                    }
                }
                mascara
            }
        }
    }

    struct Thread {
        api: Option<HidApi>,
        confirmador: Confirmador<Assinatura>,
        estado: ControllerState,
        linhas: Vec<String>,
        receiver_present: bool,
        aparelho_d: Option<HidDevice>,
        caminho_d: String,
        ultimo_report_cru: Vec<u8>,
        rumble_ate: Option<Instant>,
        rumble_indice: Option<u32>,
        bateria_xinput_em: Option<Instant>,
        abrir_d_em: Option<Instant>,
    }

    impl Thread {
        fn novo() -> Self {
            Self {
                api: HidApi::new().ok(),
                confirmador: Confirmador::default(),
                estado: ControllerState::default(),
                linhas: Vec::new(),
                receiver_present: false,
                aparelho_d: None,
                caminho_d: String::new(),
                ultimo_report_cru: Vec::new(),
                rumble_ate: None,
                rumble_indice: None,
                bateria_xinput_em: None,
                abrir_d_em: None,
            }
        }

        fn parar_vibracao(&mut self) {
            if let (Some(api), Some(indice)) = (xinput::api(), self.rumble_indice) {
                let _ = api.vibrate(indice, 0, 0);
            }
            self.rumble_ate = None;
            self.rumble_indice = None;
            self.estado.rumble_active = false;
        }

        fn aplicar_assinatura(&mut self, assinatura: &Assinatura) {
            self.parar_vibracao();
            self.aparelho_d = None;
            self.caminho_d.clear();
            self.ultimo_report_cru.clear();
            self.bateria_xinput_em = None;
            self.abrir_d_em = None;
            let mut estado = ControllerState {
                receiver_present: self.receiver_present,
                ..Default::default()
            };
            match assinatura {
                Assinatura::Nada => {}
                Assinatura::ModoD {
                    caminho,
                    transporte,
                    produto,
                } => {
                    estado.connected = true;
                    estado.transport = *transporte;
                    estado.product = produto.clone();
                    self.caminho_d = caminho.clone();
                }
                Assinatura::Receptor {
                    acordado,
                    xinput_mask,
                    produto,
                } => {
                    estado.product = produto.clone();
                    estado.receiver_present = true;
                    if *acordado {
                        estado.transport = Transport::Receptor;
                        // Primeiro índice ligado; sem nenhum, o
                        // receptor está acordado e o controle
                        // dormindo, sem fingir ligação.
                        estado.xinput_index = (0..4u32).find(|i| xinput_mask & (1 << i) != 0);
                        estado.connected = estado.xinput_index.is_some();
                    } else {
                        estado = estado_dock(produto.clone());
                    }
                }
                Assinatura::SoTelemetria => {
                    estado.transport = Transport::SoTelemetria;
                }
            }
            self.estado = estado;
        }

        /// Sonda de presença: enumera, confirma por duas
        /// observações e troca o transporte ao vivo quando a
        /// assinatura nova se repete.
        fn sondar(&mut self) {
            let mascara = xinput::api().map(|api| api.mask()).unwrap_or(0);
            let Some(api) = &mut self.api else {
                self.api = HidApi::new().ok();
                return;
            };
            crate::sonda::registrar_enumeracao();
            if api.refresh_devices().is_err() {
                self.api = HidApi::new().ok();
                return;
            }
            let enumeracao = enumerar(api, mascara);
            self.linhas = enumeracao.linhas;
            self.receiver_present = enumeracao.receiver_present;
            if self.confirmador.observar(enumeracao.assinatura) {
                if let Some(assinatura) = self.confirmador.confirmado().cloned() {
                    self.aplicar_assinatura(&assinatura);
                }
            }
            self.estado.receiver_present = self.receiver_present
                || matches!(self.estado.transport, Transport::Receptor | Transport::Dock);
        }

        /// Leitura passiva do modo D: abre só o 6009 confirmado e
        /// lê reports de entrada. Sem feature, sem output.
        fn ler_modo_d(&mut self) {
            if self.aparelho_d.is_none() {
                let agora = Instant::now();
                if self.abrir_d_em.map(|em| agora < em).unwrap_or(false) {
                    return;
                }
                self.abrir_d_em = Some(agora + Duration::from_secs(2));
                if let Some(api) = &self.api {
                    let caminho = std::ffi::CString::new(self.caminho_d.clone())
                        .unwrap_or_else(|_| std::ffi::CString::default());
                    if let Ok(aparelho) = api.open_path(caminho.as_c_str()) {
                        let _ = aparelho.set_blocking_mode(false);
                        self.aparelho_d = Some(aparelho);
                    }
                }
                if self.aparelho_d.is_none() {
                    return;
                }
            }
            let Some(aparelho) = &self.aparelho_d else {
                return;
            };
            let mut buf = [0u8; 64];
            let mut ultimo: Option<DReport> = None;
            let mut cru: Vec<u8> = Vec::new();
            let mut erro = false;
            for _ in 0..32 {
                match aparelho.read_timeout(&mut buf, 0) {
                    Ok(n) if n > 0 => {
                        let n = n.min(buf.len());
                        if let Some(report) = parse_d_report(&buf[..n]) {
                            ultimo = Some(report);
                            cru = buf[..n.min(16)].to_vec();
                        }
                    }
                    Ok(_) => break,
                    Err(_) => {
                        erro = true;
                        break;
                    }
                }
            }
            if erro {
                self.aparelho_d = None;
                self.abrir_d_em = Some(Instant::now() + Duration::from_secs(2));
                return;
            }
            if let Some(report) = ultimo {
                self.estado.pad = Some(report.pad);
                self.estado.battery = Some(report.battery);
                self.estado.charging = report.charging;
                self.estado.charging_known = true;
                self.estado.last_read_secs = agora_secs();
                self.ultimo_report_cru = cru;
                // O report diz o barramento quando a enumeração
                // não disse: 0x04 cabo, 0x01 Bluetooth.
                if self.estado.transport == Transport::ModoD {
                    self.estado.transport = match report.report_id {
                        0x01 => Transport::BluetoothD,
                        _ => Transport::CaboD,
                    };
                }
            }
        }

        /// Leitura pelo receptor: XInput só porque o receptor Pro 3
        /// acordado está enumerado. Controle XInput de outro dono,
        /// sem o receptor do Pro 3, nunca vira Pro 3 aqui.
        fn ler_receptor(&mut self) {
            let (Some(api), Some(indice)) = (xinput::api(), self.estado.xinput_index) else {
                return;
            };
            match api.state(indice) {
                Some(estado) => {
                    let g = estado.gamepad;
                    self.estado.pad = Some(parse_xinput(
                        g.buttons,
                        g.left_trigger,
                        g.right_trigger,
                        g.thumb_lx,
                        g.thumb_ly,
                        g.thumb_rx,
                        g.thumb_ry,
                    ));
                    self.estado.connected = true;
                }
                None => {
                    self.estado.connected = false;
                    self.estado.pad = None;
                    self.parar_vibracao();
                    return;
                }
            }
            let agora = Instant::now();
            let renovar = self
                .bateria_xinput_em
                .map(|em| agora.duration_since(em) >= Duration::from_secs(2))
                .unwrap_or(true);
            if renovar {
                self.bateria_xinput_em = Some(agora);
                if let Some(bateria) = api.battery(indice) {
                    self.estado.coarse_battery = coarse_battery(bateria.kind, bateria.level);
                }
            }
        }

        fn ler_pad(&mut self) {
            match self.estado.transport {
                Transport::CaboD | Transport::BluetoothD | Transport::ModoD => self.ler_modo_d(),
                Transport::Receptor => self.ler_receptor(),
                _ => {}
            }
        }

        fn diagnostico(&self) -> String {
            let mut linhas = vec![format!(
                "controle: ligado {} transporte {:?} produto {:?} bateria {:?} carregando {} conhecido {} nivel xinput {:?} indice xinput {:?}",
                self.estado.connected,
                self.estado.transport,
                self.estado.product,
                self.estado.battery,
                self.estado.charging,
                self.estado.charging_known,
                self.estado.coarse_battery,
                self.estado.xinput_index
            )];
            if self.linhas.is_empty() {
                linhas.push("nenhum aparelho 2dc8 enumerado".into());
            } else {
                linhas.extend(self.linhas.iter().cloned());
            }
            if !self.ultimo_report_cru.is_empty() {
                let cru: Vec<String> = self
                    .ultimo_report_cru
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                linhas.push(format!("ultimo report modo D: {}", cru.join(" ")));
            }
            linhas.join("\n")
        }

        fn passo(&mut self, comando: Option<Command>, sondar_agora: bool) {
            match comando {
                Some(Command::RumbleStart) => {
                    if let (Some(api), Some(indice)) = (xinput::api(), self.estado.xinput_index) {
                        if self.estado.connected && api.vibrate(indice, 28000, 28000) {
                            self.rumble_indice = Some(indice);
                            // Parada automática na própria thread,
                            // mesmo se a tela fechar no meio.
                            self.rumble_ate = Some(Instant::now() + Duration::from_millis(800));
                            self.estado.rumble_active = true;
                        }
                    }
                }
                Some(Command::RumbleStop) => self.parar_vibracao(),
                Some(Command::Refresh) | Some(Command::SetFast(_)) | None => {}
            }
            // Botão primeiro: a sonda enumera HID e pode demorar,
            // ela nunca fica entre o aperto e a leitura. Depois
            // dela lê de novo, para o estado enviado ser o mais
            // novo, não o de antes da enumeração.
            self.ler_pad();
            if sondar_agora {
                self.sondar();
                self.ler_pad();
            }
            if self
                .rumble_ate
                .map(|ate| Instant::now() >= ate)
                .unwrap_or(false)
            {
                self.parar_vibracao();
            }
        }
    }

    pub fn spawn() -> (Sender<Command>, Receiver<ControllerState>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
        let (rep_tx, rep_rx) = std::sync::mpsc::channel::<ControllerState>();
        std::thread::spawn(move || {
            std::thread::sleep(crate::sonda::deslocamento_inicial(2));
            let mut thread = Thread::novo();
            let mut enviado: Option<ControllerState> = None;
            let mut diagnostico = String::new();
            let mut proxima_sonda = Instant::now();
            let mut rapido = false;
            let mut ausencias = 0u32;
            loop {
                // Na página do controle, o botão manda: leitura
                // a cada 8 ms, resposta imediata na tela. Fora
                // dela ou desconectado, ritmo calmo: ler botão
                // 125 vezes por segundo para uma tela que não
                // está aberta era CPU jogada fora.
                let espera = if thread.estado.connected && rapido {
                    Duration::from_millis(8)
                } else {
                    Duration::from_millis(120)
                };
                let comando = match cmd_rx.recv_timeout(espera) {
                    Ok(comando) => Some(comando),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        thread.parar_vibracao();
                        return;
                    }
                };
                let tinha_comando = comando.is_some();
                if let Some(Command::SetFast(v)) = comando {
                    rapido = v;
                }
                let sondar_agora =
                    Instant::now() >= proxima_sonda || matches!(comando, Some(Command::Refresh));
                if sondar_agora {
                    // Presente e visível, 500 ms como sempre.
                    // Ausente ou escondido, recuo até 8 segundos:
                    // troca de transporte aparece em poucos
                    // segundos sem enumerar HID sem parar.
                    let presente = thread.estado.connected || thread.receiver_present;
                    if presente {
                        ausencias = 0;
                    } else {
                        ausencias = ausencias.saturating_add(1);
                    }
                    let intervalo = crate::sonda::intervalo_sonda(
                        500,
                        presente,
                        crate::visibilidade_desejada(),
                        ausencias,
                        8000,
                    );
                    proxima_sonda = Instant::now() + Duration::from_millis(intervalo);
                }
                // Leitura do controle nunca derruba o app: pânico
                // aqui é contido, o aparelho é solto e a thread
                // segue sondando.
                let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    thread.passo(comando, sondar_agora);
                }));
                if resultado.is_err() {
                    thread.parar_vibracao();
                    thread.aparelho_d = None;
                    thread.estado.diagnostic =
                        "controle: leitura falhou e foi contida; sondando de novo".into();
                }
                // Diagnóstico só muda com sonda ou comando:
                // remontar o texto a cada leitura de botão era
                // trabalho jogado fora no caminho do aperto.
                if sondar_agora || tinha_comando || diagnostico.is_empty() {
                    diagnostico = thread.diagnostico();
                }
                // Comparação por referência, sem clonar estado e
                // diagnóstico a cada passo de 8 ms: clona só
                // quando mudou e vai enviar.
                if thread.estado.diagnostic != diagnostico {
                    thread.estado.diagnostic = diagnostico.clone();
                }
                if enviado.as_ref() != Some(&thread.estado) {
                    let estado = thread.estado.clone();
                    if rep_tx.send(estado.clone()).is_err() {
                        thread.parar_vibracao();
                        return;
                    }
                    enviado = Some(estado);
                }
            }
        });
        (cmd_tx, rep_rx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classificador_so_aceita_pro3_com_product_string() {
        assert_eq!(classify(0x2dc8, 0x6009, Some("8BitDo Pro 3")), Class::ModoD);
        assert_eq!(classify(0x2dc8, 0x6009, None), Class::ModoD);
        assert_eq!(
            classify(0x2dc8, 0x310b, Some("8BitDo Pro 3 Receiver")),
            Class::ReceptorAcordado
        );
        assert_eq!(
            classify(0x2dc8, 0x3109, Some("8BitDo Pro 3 Receiver")),
            Class::ReceptorOcioso
        );
        // 310b genérico, de outro modelo, nunca vira Pro 3.
        assert_eq!(
            classify(
                0x2dc8,
                0x310b,
                Some("8BitDo Ultimate 2 Wireless Controller")
            ),
            Class::Outro8BitDo
        );
        assert_eq!(classify(0x2dc8, 0x310b, None), Class::Outro8BitDo);
        assert_eq!(classify(0x2dc8, 0x3109, Some("")), Class::Outro8BitDo);
        // Telemetria reconhecida, para nunca ser ativada.
        assert_eq!(
            classify(0x2dc8, 0x600a, Some("8BitDo Pro 3 Receiver")),
            Class::Telemetria
        );
        assert_eq!(
            classify(0x045e, 0x310b, Some("Pro 3 Receiver")),
            Class::NaoE8BitDo
        );
        assert!(produto_e_receptor_pro3(Some("8BITDO PRO-3 RECEIVER")));
        assert!(!produto_e_receptor_pro3(Some("8BitDo Pro 3")));
        assert!(!produto_e_receptor_pro3(None));
    }

    #[test]
    fn report_d_byte_a_byte() {
        // Report 0x04 do cabo: chapéu direita, analógicos fora do
        // centro, R2 cheio, L2 metade, A e L1 e PL, start e L3,
        // L4, bateria 72 carregando.
        let mut dados = [0u8; 16];
        dados[0] = 0x04;
        dados[1] = 2;
        dados[2] = 0xff;
        dados[3] = 0x00;
        dados[4] = 0x7f;
        dados[5] = 0x7f;
        dados[6] = 0xff;
        dados[7] = 0x80;
        dados[8] = 0x01 | 0x10 | 0x40;
        dados[9] = 0x02 | 0x10;
        dados[10] = 0x01;
        dados[14] = 0x80 | 72;
        let report = parse_d_report(&dados).unwrap();
        assert_eq!(report.report_id, 0x04);
        assert_eq!(report.battery, 72);
        assert!(report.charging);
        assert_eq!(report.pad.hat, 2);
        assert_eq!(report.pad.lx, 32767);
        assert!(report.pad.ly < -32000);
        assert_eq!(report.pad.rx, 0);
        assert_eq!(report.pad.ry, 0);
        assert_eq!(report.pad.r2, 255);
        assert_eq!(report.pad.l2, 128);
        for botao in [
            BTN_A, BTN_L1, BTN_PL, BTN_START, BTN_L3, BTN_L4, BTN_L2, BTN_R2,
        ] {
            assert!(report.pad.pressed(botao), "botao {botao:x}");
        }
        for botao in [BTN_B, BTN_R1, BTN_PR, BTN_SELECT, BTN_HOME, BTN_R3, BTN_R4] {
            assert!(!report.pad.pressed(botao), "botao {botao:x}");
        }
        // Bluetooth 0x01 e 0x03 entram, outro report não.
        dados[0] = 0x01;
        dados[14] = 100;
        let report = parse_d_report(&dados).unwrap();
        assert_eq!(report.battery, 100);
        assert!(!report.charging);
        dados[0] = 0x03;
        assert!(parse_d_report(&dados).is_some());
        dados[0] = 0x05;
        assert!(parse_d_report(&dados).is_none());
        assert!(parse_d_report(&dados[..14]).is_none());
        assert!(parse_d_report(&[]).is_none());
        // Nível acima de 100 nos bits baixos é limitado.
        dados[0] = 0x04;
        dados[14] = 0x7f;
        assert_eq!(parse_d_report(&dados).unwrap().battery, 100);
    }

    #[test]
    fn xinput_no_mesmo_mapa_e_bateria_grosseira() {
        // A, L1, start, direcional cima-direita, gatilhos e eixos.
        let pad = parse_xinput(
            0x1000 | 0x0100 | 0x0010 | 0x0001 | 0x0008,
            0,
            200,
            1000,
            2000,
            -3000,
            -4000,
        );
        assert!(pad.pressed(BTN_A));
        assert!(pad.pressed(BTN_L1));
        assert!(pad.pressed(BTN_START));
        assert!(pad.pressed(BTN_R2));
        assert!(!pad.pressed(BTN_L2));
        assert_eq!(pad.hat, 1);
        assert_eq!((pad.lx, pad.ly, pad.rx, pad.ry), (1000, -2000, -3000, 4000));
        assert_eq!(parse_xinput(0, 0, 0, 0, 0, 0, 0).hat, 8);
        assert_eq!(coarse_battery(0, 3), None);
        assert_eq!(coarse_battery(1, 0), Some(CoarseBattery::ComFio));
        assert_eq!(coarse_battery(2, 0), Some(CoarseBattery::Vazia));
        assert_eq!(coarse_battery(3, 1), Some(CoarseBattery::Baixa));
        assert_eq!(coarse_battery(2, 2), Some(CoarseBattery::Media));
        assert_eq!(coarse_battery(2, 3), Some(CoarseBattery::Cheia));
        assert_eq!(coarse_battery(255, 0), Some(CoarseBattery::Desconhecida));
    }

    #[test]
    fn confirmador_exige_duas_observacoes() {
        let mut confirmador: Confirmador<&str> = Confirmador::default();
        assert!(!confirmador.observar("receptor"));
        assert_eq!(confirmador.confirmado(), None);
        assert!(confirmador.observar("receptor"));
        assert_eq!(confirmador.confirmado(), Some(&"receptor"));
        // Piscada de uma sonda só não troca.
        assert!(!confirmador.observar("cabo"));
        assert!(!confirmador.observar("receptor"));
        assert_eq!(confirmador.confirmado(), Some(&"receptor"));
        // Troca de verdade entra na segunda observação igual.
        assert!(!confirmador.observar("cabo"));
        assert!(confirmador.observar("cabo"));
        assert_eq!(confirmador.confirmado(), Some(&"cabo"));
    }

    #[test]
    fn dock_e_estado_proprio_carregando_sem_percentual() {
        let estado = estado_dock("8BitDo Pro 3 Receiver".into());
        assert!(estado.connected);
        assert_eq!(estado.transport, Transport::Dock);
        assert!(estado.receiver_present);
        assert!(estado.charging && estado.charging_known);
        assert_eq!(estado.battery, None);
        assert_eq!(estado.pad, None);
    }

    #[test]
    fn pacote_de_vibracao_modo_d() {
        assert_eq!(rumble_packet(0x40, 0x80), [0x05, 0x40, 0x80, 0, 0, 0, 0, 0]);
        assert_eq!(rumble_packet(0, 0), [0x05, 0, 0, 0, 0, 0, 0, 0]);
    }
}
