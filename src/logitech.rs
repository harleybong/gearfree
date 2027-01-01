//! Logitech por HID++, descoberta por capacidades, sem tabela
//! de modelos: o aparelho diz o que sabe pela feature set e o
//! Perin só usa o que ele declarou. Suporte catalogado e não
//! testado em hardware real, ele não tem aparelho Logitech, e a
//! tela diz isso sem fingir prova.
//!
//! Base da pesquisa, fontes abertas do protocolo HID++ 2.0
//! (especificação pública da Logitech, Solaar, kernel Linux e
//! libratbag, implementação própria a partir dos fatos):
//! - VID 046D, coleção HID++ na página de uso FF00, uso 1 para
//!   report curto 0x10 de 7 bytes e uso 2 para report longo
//!   0x11 de 20 bytes. Bluetooth de alguns modelos usa FF43 e
//!   entra como candidato não catalogado, mesma moldura.
//! - Índice de aparelho FF direto no cabo ou Bluetooth, e 1 a 6
//!   atrás de receptor. Receptores catalogados: Unifying C52B e
//!   C532, Bolt C548, Lightspeed C539, C547, C54D e C541, Nano
//!   C52F e C534. Receptor ou aparelho fora da lista entra pelo
//!   mesmo caminho, rotulado não catalogado, nunca recusado só
//!   por não estar na tabela.
//! - Root 0x0000 no índice 0: função 1 é ping e devolve a
//!   versão do protocolo, função 0 resolve feature por ID.
//!   Feature set 0x0001 lista as features com índice e versão.
//! - Identidade 0x0005 nome e tipo, 0x0003 entidades de
//!   firmware. Número de série nunca é lido nem mostrado.
//! - Bateria 0x1004 unificada e 0x1000 clássica. Percentual só
//!   quando o aparelho declara carga em percentual; nível
//!   grosseiro continua nível, nunca vira número inventado.
//! - DPI 0x2201 clássico e 0x2202 estendido, taxa 0x8060
//!   clássica e 0x8061 estendida, botões 0x1B04 só listagem e
//!   iluminação pela presença declarada das features dela.
//! - Escrita só experimental e reversível nos formatos
//!   clássicos provados na fonte, DPI 0x2201 e taxa 0x8060,
//!   apenas com valor dentro da lista que o próprio aparelho
//!   declarou e com leitura de volta conferindo. Estendidos
//!   ficam só leitura nesta versão.

use std::sync::mpsc::{Receiver, Sender};

pub const VID_LOGITECH: u16 = 0x046d;

/// Família do receptor pelo PID catalogado. Fora da lista é
/// receptor não catalogado, que entra pelo mesmo caminho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReceiverFamily {
    Unifying,
    Bolt,
    Lightspeed,
    Nano,
    #[default]
    NaoCatalogado,
}

impl ReceiverFamily {
    pub fn label(self) -> &'static str {
        match self {
            ReceiverFamily::Unifying => "Unifying",
            ReceiverFamily::Bolt => "Bolt",
            ReceiverFamily::Lightspeed => "Lightspeed",
            ReceiverFamily::Nano => "Nano",
            ReceiverFamily::NaoCatalogado => "não catalogado",
        }
    }
}

pub fn receiver_family(pid: u16) -> Option<ReceiverFamily> {
    match pid {
        0xc52b | 0xc532 => Some(ReceiverFamily::Unifying),
        0xc548 => Some(ReceiverFamily::Bolt),
        0xc539 | 0xc547 | 0xc54d | 0xc541 => Some(ReceiverFamily::Lightspeed),
        0xc52f | 0xc534 => Some(ReceiverFamily::Nano),
        _ => None,
    }
}

/// Classe de uma coleção enumerada, função pura testada sem
/// hardware. Só coleção HID++ interessa; o resto do aparelho,
/// mouse, teclado e mídia, nunca é aberto por aqui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Receptor catalogado, aparelhos nos índices 1 a 6.
    Receptor(ReceiverFamily),
    /// Coleção HID++ direta, índice FF, cabo ou Bluetooth.
    Direto,
    /// Coleção HID++ de receptor fora da tabela, pelo nome do
    /// produto, índices 1 a 6 do mesmo jeito.
    ReceptorNaoCatalogado,
    /// Logitech sem coleção HID++, ou nem é Logitech.
    Ignorado,
}

pub fn classify(vid: u16, pid: u16, usage_page: u16, usage: u16, produto: Option<&str>) -> Class {
    if vid != VID_LOGITECH {
        return Class::Ignorado;
    }
    // FF00 é a página HID++ documentada, uso 1 curto e uso 2
    // longo. FF43 aparece no Bluetooth de modelos recentes e
    // entra como candidato com a mesma moldura de reports.
    let hidpp = (usage_page == 0xff00 && matches!(usage, 1 | 2))
        || (usage_page == 0xff43 && usage == 0x0202);
    if !hidpp {
        return Class::Ignorado;
    }
    if let Some(familia) = receiver_family(pid) {
        return Class::Receptor(familia);
    }
    let nome = produto.unwrap_or("").to_lowercase();
    if nome.contains("receiver") || nome.contains("receptor") {
        return Class::ReceptorNaoCatalogado;
    }
    Class::Direto
}

/// Tipo do aparelho pela feature 0x0005. É ele que escolhe o
/// desenho fiel por família, mouse, teclado ou receptor, nunca
/// um desenho genérico para todos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Mouse,
    Keyboard,
    /// Headset G ou ASTRO, pela feature de sidetone ou de
    /// equalizador declarada, semana 1 de marcas.
    Headset,
    /// Só o receptor presente, sem aparelho respondendo.
    ReceiverOnly,
    /// Outro tipo declarado, numpad, apresentador, trackball.
    Other(u8),
    #[default]
    Unknown,
}

pub fn kind_from_type(tipo: u8) -> Kind {
    match tipo {
        0 => Kind::Keyboard,
        1 => Kind::Mouse,
        outro => Kind::Other(outro),
    }
}

/// Transporte confirmado para a tela, o menu e a bandeja.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transport {
    #[default]
    None,
    /// Cabo USB direto, índice FF.
    Cable,
    /// Bluetooth direto, índice FF.
    Bluetooth,
    /// Direto com barramento não identificado.
    Direct,
    /// Atrás de receptor, com família e índice de 1 a 6.
    Receiver { family: ReceiverFamily, slot: u8 },
    /// Receptor presente sem aparelho respondendo nos índices.
    ReceiverOnly { family: ReceiverFamily },
}

/// Nível grosseiro de bateria, rotulado e nunca convertido em
/// percentual inventado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryLevel {
    Critico,
    Baixo,
    Bom,
    Cheio,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChargeState {
    #[default]
    Desconhecido,
    Descarregando,
    Carregando,
    Cheia,
    Erro,
}

/// Bateria lida: percentual só quando declarado, nível quando é
/// só isso que o aparelho sabe, e estado de carga.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Battery {
    pub percent: Option<u8>,
    pub level: Option<BatteryLevel>,
    pub charge: ChargeState,
    /// Feature de onde veio, 0x1004 ou 0x1000.
    pub feature: u16,
}

impl Battery {
    pub fn charging(&self) -> bool {
        self.charge == ChargeState::Carregando
    }
}

/// Lê a resposta da bateria unificada 0x1004 função 1: carga,
/// nível em bits e estado. Percentual só entra se a capacidade
/// declarar carga percentual, ou, sem capacidade lida, se o
/// valor for plausível e diferente de zero fora do nível
/// crítico, porque aparelho sem medidor devolve zero aí.
pub fn parse_unified_battery(p: &[u8], soc_declarado: Option<bool>) -> Option<Battery> {
    if p.len() < 3 {
        return None;
    }
    let nivel = if p[1] & 0x08 != 0 {
        Some(BatteryLevel::Cheio)
    } else if p[1] & 0x04 != 0 {
        Some(BatteryLevel::Bom)
    } else if p[1] & 0x02 != 0 {
        Some(BatteryLevel::Baixo)
    } else if p[1] & 0x01 != 0 {
        Some(BatteryLevel::Critico)
    } else {
        None
    };
    let percent = match soc_declarado {
        Some(true) if p[0] <= 100 => Some(p[0]),
        Some(false) => None,
        None if (1..=100).contains(&p[0]) => Some(p[0]),
        _ => None,
    };
    let charge = match p[2] {
        0 => ChargeState::Descarregando,
        1 | 2 => ChargeState::Carregando,
        3 => ChargeState::Cheia,
        _ => ChargeState::Erro,
    };
    Some(Battery {
        percent,
        level: nivel,
        charge,
        feature: 0x1004,
    })
}

/// Capacidade da 0x1004 função 0: níveis suportados e se há
/// carga em percentual declarada. Sem essa prova, percentual
/// nenhum é inventado a partir do nível.
pub fn unified_soc_declared(p: &[u8]) -> Option<bool> {
    if p.len() < 2 {
        return None;
    }
    Some(p[1] & 0x02 != 0)
}

/// Bateria clássica 0x1000 função 0: nível, próximo nível e
/// estado. Nível acima de 100 não é percentual, vira só estado.
pub fn parse_classic_battery(p: &[u8]) -> Option<Battery> {
    if p.len() < 3 {
        return None;
    }
    let percent = (p[0] <= 100).then_some(p[0]);
    let charge = match p[2] {
        0 => ChargeState::Descarregando,
        1 | 4 => ChargeState::Carregando,
        2 | 3 => ChargeState::Cheia,
        _ => ChargeState::Erro,
    };
    Some(Battery {
        percent,
        level: None,
        charge,
        feature: 0x1000,
    })
}

/// DPI lido do sensor 0, com os valores que o aparelho declarou
/// suportar. Escrita experimental só no clássico 0x2201 e só
/// com valor desta lista.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DpiInfo {
    pub feature: u16,
    pub current: Option<u16>,
    pub default: Option<u16>,
    pub current_y: Option<u16>,
    pub supported: Vec<u16>,
    pub range: Option<(u16, u16)>,
}

impl DpiInfo {
    pub fn writable(&self) -> bool {
        self.feature == 0x2201 && self.current.is_some() && !self.supported.is_empty()
    }
}

/// Lista de DPI do 0x2201 função 1: sensor ecoado e valores de
/// 16 bits big-endian, com marcador de passo 0xE000 e fim em
/// zero. Passo vira faixa resumida, sem expandir milhares de
/// valores para a tela.
pub fn parse_dpi_list(p: &[u8]) -> (Vec<u16>, Option<(u16, u16)>) {
    let mut valores = Vec::new();
    let mut faixa = None;
    let mut anterior: Option<u16> = None;
    for par in p.get(1..).unwrap_or(&[]).as_chunks::<2>().0 {
        let v = u16::from_be_bytes([par[0], par[1]]);
        if v == 0 {
            break;
        }
        if v & 0xe000 == 0xe000 {
            // Marcador de passo: a faixa vai do valor anterior
            // até o próximo, resumida como mínimo e máximo
            // quando o próximo aparecer.
            if let Some(inicio) = anterior {
                faixa = Some((inicio, inicio));
            }
            continue;
        }
        if let Some((inicio, _)) = faixa {
            faixa = Some((inicio, v));
        }
        if (50..=50_000).contains(&v) && !valores.contains(&v) {
            valores.push(v);
        }
        anterior = Some(v);
    }
    valores.sort_unstable();
    (valores, faixa.filter(|(a, b)| b > a))
}

/// DPI atual do 0x2201 função 2: sensor, atual e padrão.
pub fn parse_dpi_current(p: &[u8]) -> Option<(u16, Option<u16>)> {
    if p.len() < 3 {
        return None;
    }
    let atual = u16::from_be_bytes([p[1], p[2]]);
    if !(50..=50_000).contains(&atual) {
        return None;
    }
    let padrao = if p.len() >= 5 {
        let v = u16::from_be_bytes([p[3], p[4]]);
        (50..=50_000).contains(&v).then_some(v)
    } else {
        None
    };
    Some((atual, padrao))
}

/// Parâmetros do DPI estendido 0x2202, só leitura: sensor e
/// valores big-endian plausíveis na ordem atual, padrão e Y.
/// Formato que não bater não vira número na tela.
pub fn parse_extended_dpi(p: &[u8]) -> Option<(u16, Option<u16>, Option<u16>)> {
    if p.len() < 3 {
        return None;
    }
    let ler = |i: usize| -> Option<u16> {
        let v = u16::from_be_bytes([*p.get(i)?, *p.get(i + 1)?]);
        (50..=50_000).contains(&v).then_some(v)
    };
    Some((ler(1)?, ler(3), ler(5)))
}

/// Taxa de resposta lida, com as taxas declaradas. Escrita
/// experimental só na clássica 0x8060, em intervalo de
/// milissegundos, e só com taxa da lista declarada.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RateInfo {
    pub feature: u16,
    pub current_hz: Option<u16>,
    pub supported_hz: Vec<u16>,
}

impl RateInfo {
    pub fn writable(&self) -> bool {
        self.feature == 0x8060 && self.current_hz.is_some() && !self.supported_hz.is_empty()
    }
}

pub fn hz_from_interval_ms(ms: u8) -> Option<u16> {
    match ms {
        1 => Some(1000),
        2 => Some(500),
        4 => Some(250),
        8 => Some(125),
        _ => None,
    }
}

pub fn interval_ms_from_hz(hz: u16) -> Option<u8> {
    match hz {
        1000 => Some(1),
        500 => Some(2),
        250 => Some(4),
        125 => Some(8),
        _ => None,
    }
}

/// Lista da taxa clássica 0x8060 função 0: intervalos em
/// milissegundos declarados pelo aparelho.
pub fn parse_rate_list(p: &[u8]) -> Vec<u16> {
    let mut taxas: Vec<u16> = p.iter().filter_map(|ms| hz_from_interval_ms(*ms)).collect();
    taxas.sort_unstable();
    taxas.dedup();
    taxas
}

/// Máscara da taxa estendida 0x8061: bits das taxas conhecidas,
/// da menor para a maior, como no relato de hardware da fonte.
pub fn parse_extended_rate_mask(mask: u16) -> Vec<u16> {
    let conhecidas = [125u16, 250, 500, 1000, 2000, 4000, 8000];
    conhecidas
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, hz)| *hz)
        .collect()
}

/// Controle da listagem 0x1B04, só leitura: IDs e flags como o
/// aparelho declarou, sem remapear nada nesta versão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlInfo {
    pub cid: u16,
    pub tid: u16,
    pub flags: u8,
    pub pos: u8,
    pub group: u8,
}

impl ControlInfo {
    pub fn reprogrammable(&self) -> bool {
        self.flags & 0x10 != 0
    }
    pub fn virtual_control(&self) -> bool {
        self.flags & 0x80 != 0
    }
}

pub fn parse_control_info(p: &[u8]) -> Option<ControlInfo> {
    if p.len() < 7 {
        return None;
    }
    Some(ControlInfo {
        cid: u16::from_be_bytes([p[0], p[1]]),
        tid: u16::from_be_bytes([p[2], p[3]]),
        flags: p[4],
        pos: p[5],
        group: p[6],
    })
}

/// Nome conhecido de feature para a tela e o diagnóstico.
/// Desconhecida aparece pelo ID, sem nome inventado.
pub fn feature_name(id: u16) -> Option<&'static str> {
    Some(match id {
        0x0000 => "Root",
        0x0001 => "FeatureSet",
        0x0003 => "DeviceFwVersion",
        0x0005 => "DeviceName",
        0x0020 => "ConfigChange",
        0x1000 => "BatteryStatus",
        0x1001 => "BatteryVoltage",
        0x1004 => "UnifiedBattery",
        0x1300 => "LedControl",
        0x1814 => "ChangeHost",
        0x1815 => "HostsInfo",
        0x1981..=0x1983 => "Backlight",
        0x1990 => "Illumination",
        0x1b04 => "ReprogControlsV4",
        0x1d4b => "WirelessDeviceStatus",
        0x1f20 => "AdcMeasurement",
        0x8300 => "Sidetone",
        0x8310 => "Equalizer",
        0x2121 => "HiResWheel",
        0x2201 => "AdjustableDpi",
        0x2202 => "ExtendedAdjustableDpi",
        0x8060 => "AdjustableReportRate",
        0x8061 => "ExtendedAdjustableReportRate",
        0x8070 => "ColorLedEffects",
        0x8071 => "RgbEffects",
        0x8080 | 0x8081 => "PerKeyLighting",
        0x8100 => "OnboardProfiles",
        0x8110 => "MouseButtonSpy",
        _ => return None,
    })
}

/// Feature de iluminação declarada, leitura da capacidade. Sem
/// formato de efeito provado para cada uma, nada é gravado e
/// nenhum efeito é inventado na tela.
pub fn is_lighting_feature(id: u16) -> bool {
    matches!(
        id,
        0x1300 | 0x1981..=0x1983 | 0x1990 | 0x8040 | 0x8070 | 0x8071 | 0x8080 | 0x8081
    )
}

/// Feature descoberta: ID, índice no aparelho e versão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureInfo {
    pub id: u16,
    pub index: u8,
    pub version: u8,
}

/// Aviso da escrita experimental, traduzido na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    DpiOk(u16),
    DpiFail,
    RateOk(u16),
    RateFail,
}

/// Estado Logitech para a interface, montado na thread de
/// sonda e entregue por canal, igual ao controle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogitechState {
    /// Coleção HID++ enumerada, mesmo sem resposta.
    pub present: bool,
    /// Ping respondeu e a identidade foi lida.
    pub connected: bool,
    pub transport: Transport,
    pub kind: Kind,
    /// Nome do modelo pela feature 0x0005, ou produto USB.
    pub name: String,
    pub product: String,
    pub pid: u16,
    /// Versão do protocolo HID++ do ping.
    pub protocol: Option<(u8, u8)>,
    pub firmware: String,
    pub features: Vec<FeatureInfo>,
    pub battery: Option<Battery>,
    pub dpi: Option<DpiInfo>,
    pub rate: Option<RateInfo>,
    pub controls: Vec<ControlInfo>,
    pub lighting: Vec<u16>,
    /// Outros aparelhos Logitech enumerados, só contagem.
    pub others: usize,
    pub last_read_secs: u64,
    pub notice: Option<Notice>,
    pub notice_seq: u64,
    /// Enumeração e leitura cruas, sem serial e sem caminho.
    pub diagnostic: String,
}

impl LogitechState {
    pub fn battery_percent(&self) -> Option<u8> {
        self.battery.and_then(|b| b.percent)
    }
    pub fn charging(&self) -> bool {
        self.battery.map(|b| b.charging()).unwrap_or(false)
    }
    pub fn display_name(&self) -> &str {
        if !self.name.is_empty() {
            &self.name
        } else if !self.product.is_empty() {
            &self.product
        } else {
            "Logitech"
        }
    }
}

pub enum Command {
    Refresh,
    /// Escrita experimental reversível, só clássico com lista.
    SetDpi(u16),
    SetRateHz(u16),
}

#[cfg(not(windows))]
pub fn spawn() -> (Sender<Command>, Receiver<LogitechState>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<LogitechState>();
    std::thread::spawn(move || {
        let estado = LogitechState {
            diagnostic: "logitech: leitura só no Windows nesta fase".into(),
            ..Default::default()
        };
        if rep_tx.send(estado).is_err() {
            return;
        }
        while cmd_rx.recv().is_ok() {}
    });
    (cmd_tx, rep_rx)
}

#[cfg(windows)]
pub fn spawn() -> (Sender<Command>, Receiver<LogitechState>) {
    win::spawn()
}

#[cfg(windows)]
mod win {
    use super::*;
    use hidapi::{BusType, HidApi, HidDevice};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const SW_ID: u8 = 0x0d;

    fn agora_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    #[derive(Clone)]
    struct Colecao {
        caminho: String,
        pid: u16,
        usage_page: u16,
        usage: u16,
        produto: String,
        barramento: BusType,
        classe: Class,
    }

    impl Colecao {
        fn curto(&self) -> bool {
            self.usage_page == 0xff00 && self.usage == 1
        }
        fn prioridade(&self) -> u8 {
            // Coleção longa primeiro: ela carrega qualquer
            // função. A curta só entra se for a única.
            if self.usage == 2 || self.usage_page == 0xff43 {
                0
            } else {
                1
            }
        }
    }

    enum Resp {
        Ok(Vec<u8>),
        Erro,
        SemResposta,
    }

    /// Uma chamada HID++: drena o que estiver velho, escreve no
    /// report do tamanho da coleção e espera a resposta casando
    /// índice, feature e função com o nosso software ID. Erro
    /// 0xFF é resposta do aparelho, não silêncio, e notificação
    /// com software ID zero nunca vira resposta nossa.
    fn chamar(
        aparelho: &HidDevice,
        indice: u8,
        feature: u8,
        funcao: u8,
        params: &[u8],
        curto: bool,
    ) -> Resp {
        let mut buf = [0u8; 64];
        for _ in 0..16 {
            match aparelho.read_timeout(&mut buf, 0) {
                Ok(n) if n > 0 => continue,
                _ => break,
            }
        }
        let byte_funcao = (funcao << 4) | SW_ID;
        let pacote: Vec<u8> = if curto && params.len() <= 3 {
            let mut p = vec![0x10, indice, feature, byte_funcao];
            p.extend_from_slice(params);
            p.resize(7, 0);
            p
        } else {
            let mut p = vec![0x11, indice, feature, byte_funcao];
            p.extend_from_slice(&params[..params.len().min(16)]);
            p.resize(20, 0);
            p
        };
        if aparelho.write(&pacote).is_err() {
            return Resp::SemResposta;
        }
        let limite = Instant::now() + Duration::from_millis(450);
        loop {
            let restante = limite.saturating_duration_since(Instant::now());
            if restante.is_zero() {
                return Resp::SemResposta;
            }
            match aparelho.read_timeout(&mut buf, restante.as_millis() as i32) {
                Ok(n) if n >= 4 => {
                    let n = n.min(buf.len());
                    let dados = &buf[..n];
                    if dados[1] != indice {
                        continue;
                    }
                    if dados[2] == 0xff && n >= 6 && dados[3] == feature && dados[4] == byte_funcao
                    {
                        return Resp::Erro;
                    }
                    if dados[2] == feature && dados[3] == byte_funcao {
                        return Resp::Ok(dados[4..].to_vec());
                    }
                }
                Ok(_) => continue,
                Err(_) => return Resp::SemResposta,
            }
        }
    }

    fn ok(resp: Resp) -> Option<Vec<u8>> {
        match resp {
            Resp::Ok(p) => Some(p),
            _ => None,
        }
    }

    /// Ping do root: função 1 com marca, resposta com a versão
    /// do protocolo e a marca de volta.
    fn ping(aparelho: &HidDevice, indice: u8, curto: bool) -> Option<(u8, u8)> {
        let p = ok(chamar(aparelho, indice, 0, 1, &[0, 0, 0x5a], curto))?;
        if p.len() >= 2 && (2..=9).contains(&p[0]) {
            Some((p[0], p[1]))
        } else {
            None
        }
    }

    fn indice_feature(
        aparelho: &HidDevice,
        indice: u8,
        curto: bool,
        id: u16,
    ) -> Option<FeatureInfo> {
        let p = ok(chamar(
            aparelho,
            indice,
            0,
            0,
            &[(id >> 8) as u8, id as u8],
            curto,
        ))?;
        if p.is_empty() || (p[0] == 0 && id != 0) {
            return None;
        }
        Some(FeatureInfo {
            id,
            index: p[0],
            version: p.get(2).copied().unwrap_or(0),
        })
    }

    struct Contexto {
        caminho: String,
        indice: u8,
        curto: bool,
        features: Vec<FeatureInfo>,
    }

    impl Contexto {
        fn feature(&self, id: u16) -> Option<FeatureInfo> {
            self.features.iter().find(|f| f.id == id).copied()
        }
    }

    fn ler_bateria(aparelho: &HidDevice, ctx: &Contexto) -> Option<Battery> {
        if let Some(f) = ctx.feature(0x1004) {
            let soc = ok(chamar(aparelho, ctx.indice, f.index, 0, &[], ctx.curto))
                .and_then(|p| unified_soc_declared(&p));
            if let Some(p) = ok(chamar(aparelho, ctx.indice, f.index, 1, &[], ctx.curto)) {
                if let Some(b) = parse_unified_battery(&p, soc) {
                    return Some(b);
                }
            }
        }
        if let Some(f) = ctx.feature(0x1000) {
            if let Some(p) = ok(chamar(aparelho, ctx.indice, f.index, 0, &[], ctx.curto)) {
                return parse_classic_battery(&p);
            }
        }
        None
    }

    fn ler_dpi(aparelho: &HidDevice, ctx: &Contexto) -> Option<DpiInfo> {
        if let Some(f) = ctx.feature(0x2201) {
            let atual = ok(chamar(aparelho, ctx.indice, f.index, 2, &[0], ctx.curto))
                .and_then(|p| parse_dpi_current(&p));
            let (supported, range) = ok(chamar(aparelho, ctx.indice, f.index, 1, &[0], ctx.curto))
                .map(|p| parse_dpi_list(&p))
                .unwrap_or_default();
            return Some(DpiInfo {
                feature: 0x2201,
                current: atual.map(|a| a.0),
                default: atual.and_then(|a| a.1),
                current_y: None,
                supported,
                range,
            });
        }
        if let Some(f) = ctx.feature(0x2202) {
            // Estendido só leitura: parâmetros plausíveis ou
            // nada, sem escrita em formato não provado aqui.
            let parametros = ok(chamar(aparelho, ctx.indice, f.index, 3, &[0], ctx.curto))
                .and_then(|p| parse_extended_dpi(&p));
            return Some(DpiInfo {
                feature: 0x2202,
                current: parametros.map(|a| a.0),
                default: parametros.and_then(|a| a.1),
                current_y: parametros.and_then(|a| a.2),
                supported: Vec::new(),
                range: None,
            });
        }
        None
    }

    fn ler_taxa(aparelho: &HidDevice, ctx: &Contexto) -> Option<RateInfo> {
        if let Some(f) = ctx.feature(0x8060) {
            let supported = ok(chamar(aparelho, ctx.indice, f.index, 0, &[], ctx.curto))
                .map(|p| parse_rate_list(&p))
                .unwrap_or_default();
            let current = ok(chamar(aparelho, ctx.indice, f.index, 1, &[], ctx.curto))
                .and_then(|p| p.first().copied())
                .and_then(hz_from_interval_ms);
            // Sem lista e sem atual plausível, o formato não se
            // provou neste aparelho: feature presente, taxa não.
            if supported.is_empty() && current.is_none() {
                return Some(RateInfo {
                    feature: 0x8060,
                    current_hz: None,
                    supported_hz: Vec::new(),
                });
            }
            return Some(RateInfo {
                feature: 0x8060,
                current_hz: current,
                supported_hz: supported,
            });
        }
        if let Some(f) = ctx.feature(0x8061) {
            let supported = ok(chamar(aparelho, ctx.indice, f.index, 0, &[], ctx.curto))
                .and_then(|p| {
                    if p.len() >= 2 {
                        Some(parse_extended_rate_mask(u16::from_be_bytes([p[0], p[1]])))
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            let current =
                ok(chamar(aparelho, ctx.indice, f.index, 1, &[], ctx.curto)).and_then(|p| {
                    if p.len() >= 2 {
                        let hz = u16::from_be_bytes([p[0], p[1]]);
                        if [125, 250, 500, 1000, 2000, 4000, 8000].contains(&hz) {
                            return Some(hz);
                        }
                    }
                    p.first().copied().and_then(hz_from_interval_ms)
                });
            return Some(RateInfo {
                feature: 0x8061,
                current_hz: current,
                supported_hz: supported,
            });
        }
        None
    }

    /// Leitura completa de um índice que respondeu ao ping:
    /// feature set, identidade, firmware, bateria, DPI, taxa,
    /// botões e iluminação declarada. Serial nunca é pedido.
    fn ler_aparelho(
        aparelho: &HidDevice,
        colecao: &Colecao,
        indice: u8,
        transporte: Transport,
        protocolo: (u8, u8),
        linhas: &[String],
        outros: usize,
    ) -> (LogitechState, Contexto) {
        let curto = colecao.curto();
        let mut features: Vec<FeatureInfo> = Vec::new();
        if let Some(set) = indice_feature(aparelho, indice, curto, 0x0001) {
            if let Some(contagem) = ok(chamar(aparelho, indice, set.index, 0, &[], curto))
                .and_then(|p| p.first().copied())
            {
                for i in 0..contagem.min(64) {
                    if let Some(p) = ok(chamar(aparelho, indice, set.index, 1, &[i], curto)) {
                        if p.len() >= 2 {
                            let id = u16::from_be_bytes([p[0], p[1]]);
                            if id != 0 && !features.iter().any(|f| f.id == id) {
                                features.push(FeatureInfo {
                                    id,
                                    index: i,
                                    version: p.get(3).copied().unwrap_or(0),
                                });
                            }
                        }
                    }
                }
            }
        }
        let ctx = Contexto {
            caminho: colecao.caminho.clone(),
            indice,
            curto,
            features: features.clone(),
        };

        // Nome e tipo 0x0005: contagem, nome em pedaços e tipo.
        let mut nome = String::new();
        let mut kind = Kind::Unknown;
        if let Some(f) = ctx.feature(0x0005) {
            if let Some(tamanho) = ok(chamar(aparelho, indice, f.index, 0, &[], curto))
                .and_then(|p| p.first().copied())
            {
                let mut bytes: Vec<u8> = Vec::new();
                let mut inicio = 0u8;
                while (bytes.len() as u16) < tamanho.min(64) as u16 {
                    match ok(chamar(aparelho, indice, f.index, 1, &[inicio], curto)) {
                        Some(p) if !p.is_empty() => {
                            inicio = inicio.saturating_add(p.len() as u8);
                            bytes.extend_from_slice(&p);
                        }
                        _ => break,
                    }
                }
                bytes.truncate(tamanho.min(64) as usize);
                nome = String::from_utf8_lossy(&bytes)
                    .trim_matches(char::from(0))
                    .trim()
                    .to_string();
            }
            if let Some(p) = ok(chamar(aparelho, indice, f.index, 2, &[], curto)) {
                if let Some(tipo) = p.first() {
                    kind = kind_from_type(*tipo);
                }
            }
        }

        // Firmware 0x0003: entidades com prefixo e versão. Só
        // prefixo, versão e build, nenhum identificador único.
        let mut firmware = String::new();
        if let Some(f) = ctx.feature(0x0003) {
            if let Some(entidades) = ok(chamar(aparelho, indice, f.index, 0, &[], curto))
                .and_then(|p| p.first().copied())
            {
                let mut partes: Vec<String> = Vec::new();
                for entidade in 0..entidades.min(4) {
                    if let Some(p) = ok(chamar(aparelho, indice, f.index, 1, &[entidade], curto)) {
                        if p.len() >= 8 && p[1..4].iter().all(|b| b.is_ascii_alphanumeric()) {
                            let prefixo = String::from_utf8_lossy(&p[1..4]).to_string();
                            let versao = format!(
                                "{:02x}.{:02x}.{:04}",
                                p[4],
                                p[5],
                                u16::from_be_bytes([p[6], p[7]])
                            );
                            partes.push(format!("{prefixo} {versao}"));
                        }
                    }
                }
                firmware = partes.join(", ");
            }
        }

        // Botões 0x1B04 só listagem, teto para não travar a
        // sonda num aparelho com tabela enorme.
        let mut controls = Vec::new();
        if let Some(f) = ctx.feature(0x1b04) {
            if let Some(contagem) = ok(chamar(aparelho, indice, f.index, 0, &[], curto))
                .and_then(|p| p.first().copied())
            {
                for i in 0..contagem.min(32) {
                    if let Some(p) = ok(chamar(aparelho, indice, f.index, 1, &[i], curto)) {
                        if let Some(controle) = parse_control_info(&p) {
                            controls.push(controle);
                        }
                    }
                }
            }
        }

        // Headset se declara pelas features de áudio: sidetone
        // 0x8300 ou equalizador 0x8310, fatos da documentação
        // pública de features HID++. O tipo 0x0005 de headset
        // não é documentado, então a feature manda no desenho.
        if features.iter().any(|f| matches!(f.id, 0x8300 | 0x8310)) {
            kind = Kind::Headset;
        }
        let lighting: Vec<u16> = features
            .iter()
            .map(|f| f.id)
            .filter(|id| is_lighting_feature(*id))
            .collect();
        let battery = ler_bateria(aparelho, &ctx);
        let dpi = ler_dpi(aparelho, &ctx);
        let rate = ler_taxa(aparelho, &ctx);

        let mut diagnostico = vec![format!(
            "logitech: ligado true transporte {:?} tipo {:?} nome {:?} pid {:04x} protocolo {}.{} firmware {:?}",
            transporte, kind, nome, colecao.pid, protocolo.0, protocolo.1, firmware
        )];
        diagnostico.push(format!(
            "features: {}",
            features
                .iter()
                .map(|f| format!(
                    "{:04x} v{} {}",
                    f.id,
                    f.version,
                    feature_name(f.id).unwrap_or("desconhecida")
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        diagnostico.push(format!(
            "bateria {:?} dpi {:?} taxa {:?} controles {} iluminacao {:04x?}",
            battery,
            dpi.as_ref().map(|d| (d.feature, d.current)),
            rate.as_ref().map(|r| (r.feature, r.current_hz)),
            controls.len(),
            lighting
        ));
        diagnostico.extend(linhas.iter().cloned());

        (
            LogitechState {
                present: true,
                connected: true,
                transport: transporte,
                kind,
                name: nome,
                product: colecao.produto.clone(),
                pid: colecao.pid,
                protocol: Some(protocolo),
                firmware,
                features,
                battery,
                dpi,
                rate,
                controls,
                lighting,
                others: outros,
                last_read_secs: agora_secs(),
                notice: None,
                notice_seq: 0,
                diagnostic: diagnostico.join("\n"),
            },
            ctx,
        )
    }

    fn enumerar(api: &HidApi) -> (Vec<Colecao>, Vec<String>) {
        let mut colecoes = Vec::new();
        let mut linhas = Vec::new();
        for d in api.device_list().filter(|d| d.vendor_id() == VID_LOGITECH) {
            let produto = d.product_string().unwrap_or("").to_string();
            let classe = classify(
                d.vendor_id(),
                d.product_id(),
                d.usage_page(),
                d.usage(),
                Some(&produto),
            );
            linhas.push(format!(
                "{:04x}:{:04x} produto {:?} uso {:04x}:{:04x} interface {} classe {:?}",
                d.vendor_id(),
                d.product_id(),
                produto,
                d.usage_page(),
                d.usage(),
                d.interface_number(),
                classe
            ));
            if classe != Class::Ignorado {
                colecoes.push(Colecao {
                    caminho: d.path().to_string_lossy().into_owned(),
                    pid: d.product_id(),
                    usage_page: d.usage_page(),
                    usage: d.usage(),
                    produto,
                    barramento: d.bus_type(),
                    classe,
                });
            }
        }
        colecoes.sort_by(|a, b| {
            a.prioridade()
                .cmp(&b.prioridade())
                .then_with(|| a.caminho.cmp(&b.caminho))
        });
        (colecoes, linhas)
    }

    fn abrir(api: &HidApi, colecao: &Colecao) -> Option<HidDevice> {
        let caminho = std::ffi::CString::new(colecao.caminho.clone()).ok()?;
        let aparelho = api.open_path(caminho.as_c_str()).ok()?;
        let _ = aparelho.set_blocking_mode(false);
        Some(aparelho)
    }

    /// Sonda completa: direto primeiro, depois cada receptor nos
    /// índices 1 a 6, e por fim receptor sozinho ou coleção sem
    /// resposta, sempre com estado honesto.
    fn sondar(api: &HidApi) -> (LogitechState, Option<Contexto>) {
        let (colecoes, linhas) = enumerar(api);
        let outros = colecoes.len().saturating_sub(1);
        // Direto, índice FF.
        for colecao in colecoes.iter().filter(|c| c.classe == Class::Direto) {
            if let Some(aparelho) = abrir(api, colecao) {
                if let Some(protocolo) = ping(&aparelho, 0xff, colecao.curto()) {
                    let transporte = match colecao.barramento {
                        BusType::Usb => Transport::Cable,
                        BusType::Bluetooth => Transport::Bluetooth,
                        _ => Transport::Direct,
                    };
                    let (estado, ctx) = ler_aparelho(
                        &aparelho, colecao, 0xff, transporte, protocolo, &linhas, outros,
                    );
                    return (estado, Some(ctx));
                }
            }
        }
        // Receptores, índices 1 a 6.
        let mut receptor_sozinho: Option<(Colecao, ReceiverFamily)> = None;
        for colecao in &colecoes {
            let familia = match colecao.classe {
                Class::Receptor(familia) => familia,
                Class::ReceptorNaoCatalogado => ReceiverFamily::NaoCatalogado,
                _ => continue,
            };
            if receptor_sozinho.is_none() {
                receptor_sozinho = Some((colecao.clone(), familia));
            }
            if let Some(aparelho) = abrir(api, colecao) {
                for indice in 1..=6u8 {
                    if let Some(protocolo) = ping(&aparelho, indice, colecao.curto()) {
                        let (estado, ctx) = ler_aparelho(
                            &aparelho,
                            colecao,
                            indice,
                            Transport::Receiver {
                                family: familia,
                                slot: indice,
                            },
                            protocolo,
                            &linhas,
                            outros,
                        );
                        return (estado, Some(ctx));
                    }
                }
            }
        }
        if let Some((colecao, familia)) = receptor_sozinho {
            return (
                LogitechState {
                    present: true,
                    connected: false,
                    transport: Transport::ReceiverOnly { family: familia },
                    kind: Kind::ReceiverOnly,
                    product: colecao.produto.clone(),
                    pid: colecao.pid,
                    others: outros,
                    diagnostic: format!(
                        "logitech: receptor {} presente, nenhum aparelho respondeu nos indices 1 a 6\n{}",
                        familia.label(),
                        linhas.join("\n")
                    ),
                    ..Default::default()
                },
                None,
            );
        }
        if let Some(colecao) = colecoes.first() {
            return (
                LogitechState {
                    present: true,
                    connected: false,
                    product: colecao.produto.clone(),
                    pid: colecao.pid,
                    others: outros,
                    diagnostic: format!(
                        "logitech: colecao HID++ enumerada sem resposta ao ping\n{}",
                        linhas.join("\n")
                    ),
                    ..Default::default()
                },
                None,
            );
        }
        (
            LogitechState {
                diagnostic: if linhas.is_empty() {
                    "logitech: nenhum aparelho 046d enumerado".into()
                } else {
                    format!(
                        "logitech: nenhum aparelho HID++ enumerado\n{}",
                        linhas.join("\n")
                    )
                },
                ..Default::default()
            },
            None,
        )
    }

    struct Thread {
        api: Option<HidApi>,
        estado: LogitechState,
        ctx: Option<Contexto>,
        assinatura: u64,
        candidata: Option<u64>,
        ultima_sonda: Option<Instant>,
        ultima_leve: Option<Instant>,
        notice_seq: u64,
    }

    impl Thread {
        fn novo() -> Self {
            Self {
                api: HidApi::new().ok(),
                estado: LogitechState::default(),
                ctx: None,
                assinatura: 0xcbf29ce484222325,
                candidata: None,
                ultima_sonda: None,
                ultima_leve: None,
                notice_seq: 0,
            }
        }

        fn assinatura_atual(&mut self) -> u64 {
            let Some(api) = &mut self.api else {
                self.api = HidApi::new().ok();
                return 0;
            };
            crate::sonda::registrar_enumeracao();
            if api.refresh_devices().is_err() {
                self.api = HidApi::new().ok();
                return 0;
            }
            // Hash da enumeração sem montar texto: a assinatura
            // só precisa dizer se mudou, não ser lida por gente.
            let (colecoes, _) = enumerar(api);
            let mut hash = 0xcbf29ce484222325u64;
            for c in &colecoes {
                for byte in c.pid.to_le_bytes().iter().chain(c.caminho.as_bytes()) {
                    hash ^= *byte as u64;
                    hash = hash.wrapping_mul(0x100000001b3);
                }
                hash ^= 0xff;
                hash = hash.wrapping_mul(0x100000001b3);
            }
            hash
        }

        fn sonda_completa(&mut self) {
            let Some(api) = &self.api else {
                return;
            };
            let (mut estado, ctx) = sondar(api);
            estado.notice = self.estado.notice;
            estado.notice_seq = self.notice_seq;
            self.estado = estado;
            self.ctx = ctx;
            self.ultima_sonda = Some(Instant::now());
            self.ultima_leve = Some(Instant::now());
        }

        /// Leitura leve periódica: só bateria, DPI e taxa do
        /// aparelho já descoberto, sem reenumerar features nem
        /// botões a cada volta.
        fn leitura_leve(&mut self) {
            let (Some(api), Some(ctx)) = (&self.api, &self.ctx) else {
                return;
            };
            let colecao = Colecao {
                caminho: ctx.caminho.clone(),
                pid: self.estado.pid,
                usage_page: 0xff00,
                usage: if ctx.curto { 1 } else { 2 },
                produto: self.estado.product.clone(),
                barramento: BusType::Unknown,
                classe: Class::Direto,
            };
            if let Some(aparelho) = abrir(api, &colecao) {
                if ping(&aparelho, ctx.indice, ctx.curto).is_some() {
                    self.estado.battery = ler_bateria(&aparelho, ctx);
                    self.estado.dpi = ler_dpi(&aparelho, ctx);
                    self.estado.rate = ler_taxa(&aparelho, ctx);
                    self.estado.connected = true;
                    self.estado.last_read_secs = agora_secs();
                } else {
                    self.estado.connected = false;
                }
            }
            self.ultima_leve = Some(Instant::now());
        }

        fn avisar(&mut self, aviso: Notice) {
            self.notice_seq += 1;
            self.estado.notice = Some(aviso);
            self.estado.notice_seq = self.notice_seq;
        }

        /// Escrita experimental reversível: só formato clássico,
        /// só valor da lista declarada, leitura de volta na hora
        /// e aviso honesto se não confirmar. Voltar é escolher o
        /// valor anterior na mesma tela.
        fn escrever_dpi(&mut self, dpi: u16) {
            let permitido = self
                .estado
                .dpi
                .as_ref()
                .map(|d| d.writable() && d.supported.contains(&dpi))
                .unwrap_or(false);
            if !permitido {
                self.avisar(Notice::DpiFail);
                return;
            }
            let (Some(api), Some(ctx)) = (&self.api, &self.ctx) else {
                self.avisar(Notice::DpiFail);
                return;
            };
            let Some(feature) = ctx.feature(0x2201) else {
                self.avisar(Notice::DpiFail);
                return;
            };
            let colecao = Colecao {
                caminho: ctx.caminho.clone(),
                pid: self.estado.pid,
                usage_page: 0xff00,
                usage: if ctx.curto { 1 } else { 2 },
                produto: String::new(),
                barramento: BusType::Unknown,
                classe: Class::Direto,
            };
            let Some(aparelho) = abrir(api, &colecao) else {
                self.avisar(Notice::DpiFail);
                return;
            };
            let escreveu = ok(chamar(
                &aparelho,
                ctx.indice,
                feature.index,
                3,
                &[0, (dpi >> 8) as u8, dpi as u8],
                ctx.curto,
            ))
            .is_some();
            let lido = ler_dpi(&aparelho, ctx);
            let confirmou = escreveu
                && lido
                    .as_ref()
                    .map(|d| d.current == Some(dpi))
                    .unwrap_or(false);
            if lido.is_some() {
                self.estado.dpi = lido;
            }
            self.avisar(if confirmou {
                Notice::DpiOk(dpi)
            } else {
                Notice::DpiFail
            });
        }

        fn escrever_taxa(&mut self, hz: u16) {
            let permitido = self
                .estado
                .rate
                .as_ref()
                .map(|r| r.writable() && r.supported_hz.contains(&hz))
                .unwrap_or(false);
            let Some(intervalo) = interval_ms_from_hz(hz) else {
                self.avisar(Notice::RateFail);
                return;
            };
            if !permitido {
                self.avisar(Notice::RateFail);
                return;
            }
            let (Some(api), Some(ctx)) = (&self.api, &self.ctx) else {
                self.avisar(Notice::RateFail);
                return;
            };
            let Some(feature) = ctx.feature(0x8060) else {
                self.avisar(Notice::RateFail);
                return;
            };
            let colecao = Colecao {
                caminho: ctx.caminho.clone(),
                pid: self.estado.pid,
                usage_page: 0xff00,
                usage: if ctx.curto { 1 } else { 2 },
                produto: String::new(),
                barramento: BusType::Unknown,
                classe: Class::Direto,
            };
            let Some(aparelho) = abrir(api, &colecao) else {
                self.avisar(Notice::RateFail);
                return;
            };
            let escreveu = ok(chamar(
                &aparelho,
                ctx.indice,
                feature.index,
                2,
                &[intervalo],
                ctx.curto,
            ))
            .is_some();
            let lido = ler_taxa(&aparelho, ctx);
            let confirmou = escreveu
                && lido
                    .as_ref()
                    .map(|r| r.current_hz == Some(hz))
                    .unwrap_or(false);
            if lido.is_some() {
                self.estado.rate = lido;
            }
            self.avisar(if confirmou {
                Notice::RateOk(hz)
            } else {
                Notice::RateFail
            });
        }

        fn passo(&mut self, comando: Option<Command>) {
            match comando {
                Some(Command::Refresh) => {
                    self.assinatura = self.assinatura_atual();
                    self.sonda_completa();
                    return;
                }
                Some(Command::SetDpi(dpi)) => {
                    self.escrever_dpi(dpi);
                    return;
                }
                Some(Command::SetRateHz(hz)) => {
                    self.escrever_taxa(hz);
                    return;
                }
                None => {}
            }
            // Troca de transporte ao vivo: assinatura nova só
            // vira sonda completa na segunda observação igual,
            // piscada de enumeração não troca a tela.
            let atual = self.assinatura_atual();
            if atual != self.assinatura {
                if self.candidata == Some(atual) {
                    self.assinatura = atual;
                    self.candidata = None;
                    self.sonda_completa();
                    return;
                }
                self.candidata = Some(atual);
                return;
            }
            self.candidata = None;
            if self.ultima_sonda.is_none() {
                self.sonda_completa();
                return;
            }
            if self
                .ultima_leve
                .map(|em| em.elapsed() >= Duration::from_secs(15))
                .unwrap_or(true)
            {
                if self.estado.connected {
                    self.leitura_leve();
                } else {
                    // Receptor sozinho ou sem resposta: tenta de
                    // novo no ritmo leve, aparelho pode acordar
                    // sem mudar a enumeração.
                    self.sonda_completa();
                }
            }
        }
    }

    pub fn spawn() -> (Sender<Command>, Receiver<LogitechState>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
        let (rep_tx, rep_rx) = std::sync::mpsc::channel::<LogitechState>();
        std::thread::spawn(move || {
            std::thread::sleep(crate::sonda::deslocamento_inicial(3));
            let mut thread = Thread::novo();
            let mut enviado: Option<LogitechState> = None;
            let mut ausencias = 0u32;
            loop {
                // Presente e visível, 700 ms como sempre.
                // Ausente ou escondido, recuo até 10 segundos.
                if thread.estado.connected {
                    ausencias = 0;
                } else {
                    ausencias = ausencias.saturating_add(1);
                }
                let espera = crate::sonda::intervalo_sonda(
                    700,
                    thread.estado.connected,
                    crate::visibilidade_desejada(),
                    ausencias,
                    10000,
                );
                let comando = match cmd_rx.recv_timeout(Duration::from_millis(espera)) {
                    Ok(comando) => Some(comando),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                };
                // Leitura Logitech nunca derruba o app: pânico
                // contido, contexto solto e sonda de novo.
                let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    thread.passo(comando);
                }));
                if resultado.is_err() {
                    thread.ctx = None;
                    thread.ultima_sonda = None;
                    thread.estado.diagnostic =
                        "logitech: leitura falhou e foi contida; sondando de novo".into();
                }
                if enviado.as_ref() != Some(&thread.estado) {
                    if rep_tx.send(thread.estado.clone()).is_err() {
                        return;
                    }
                    enviado = Some(thread.estado.clone());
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
    fn classificador_por_capacidade_e_receptor() {
        assert_eq!(
            classify(0x046d, 0xc52b, 0xff00, 2, None),
            Class::Receptor(ReceiverFamily::Unifying)
        );
        assert_eq!(
            classify(0x046d, 0xc532, 0xff00, 1, None),
            Class::Receptor(ReceiverFamily::Unifying)
        );
        assert_eq!(
            classify(0x046d, 0xc548, 0xff00, 2, None),
            Class::Receptor(ReceiverFamily::Bolt)
        );
        for pid in [0xc539, 0xc547, 0xc54d, 0xc541] {
            assert_eq!(
                classify(0x046d, pid, 0xff00, 2, None),
                Class::Receptor(ReceiverFamily::Lightspeed)
            );
        }
        for pid in [0xc52f, 0xc534] {
            assert_eq!(
                classify(0x046d, pid, 0xff00, 2, None),
                Class::Receptor(ReceiverFamily::Nano)
            );
        }
        // Direto catalogado ou não: coleção HID++ manda.
        assert_eq!(
            classify(0x046d, 0xc098, 0xff00, 2, Some("G502 X")),
            Class::Direto
        );
        assert_eq!(
            classify(0x046d, 0xb369, 0xff43, 0x0202, Some("MX Keys Mini")),
            Class::Direto
        );
        // Receptor fora da tabela entra, rotulado.
        assert_eq!(
            classify(0x046d, 0xc999, 0xff00, 2, Some("Logitech USB Receiver")),
            Class::ReceptorNaoCatalogado
        );
        // Sem coleção HID++ nunca abre, nem sendo Logitech.
        assert_eq!(
            classify(0x046d, 0xc52b, 0x0001, 0x0002, None),
            Class::Ignorado
        );
        assert_eq!(
            classify(0x046d, 0xc098, 0x0001, 0x0006, None),
            Class::Ignorado
        );
        assert_eq!(classify(0x2dc8, 0xc52b, 0xff00, 2, None), Class::Ignorado);
    }

    #[test]
    fn bateria_sem_percentual_inventado() {
        // Declarado: percentual vale.
        let b = parse_unified_battery(&[86, 0x04, 1], Some(true)).unwrap();
        assert_eq!(b.percent, Some(86));
        assert_eq!(b.level, Some(BatteryLevel::Bom));
        assert!(b.charging());
        // Não declarado: só nível, mesmo com byte plausível.
        let b = parse_unified_battery(&[86, 0x02, 0], Some(false)).unwrap();
        assert_eq!(b.percent, None);
        assert_eq!(b.level, Some(BatteryLevel::Baixo));
        // Sem capacidade lida, zero não vira percentual.
        let b = parse_unified_battery(&[0, 0x04, 0], None).unwrap();
        assert_eq!(b.percent, None);
        assert_eq!(unified_soc_declared(&[0x0f, 0x02]), Some(true));
        assert_eq!(unified_soc_declared(&[0x0f, 0x00]), Some(false));
        // Clássica acima de 100 não é percentual.
        let b = parse_classic_battery(&[255, 0, 1]).unwrap();
        assert_eq!(b.percent, None);
        assert!(b.charging());
        let b = parse_classic_battery(&[42, 0, 0]).unwrap();
        assert_eq!(b.percent, Some(42));
    }

    #[test]
    fn dpi_lista_passo_e_atual() {
        // Sensor 0, 400, 800, passo, 3200, fim.
        let p = [0, 0x01, 0x90, 0x03, 0x20, 0xe0, 0x32, 0x0c, 0x80, 0, 0];
        let (valores, faixa) = parse_dpi_list(&p);
        assert_eq!(valores, vec![400, 800, 3200]);
        assert_eq!(faixa, Some((800, 3200)));
        assert_eq!(
            parse_dpi_current(&[0, 0x06, 0x40, 0x03, 0x20]),
            Some((1600, Some(800)))
        );
        assert_eq!(parse_dpi_current(&[0, 0, 10]), None);
        assert_eq!(
            parse_extended_dpi(&[0, 0x06, 0x40, 0x06, 0x40, 0x03, 0x20]),
            Some((1600, Some(1600), Some(800)))
        );
        let info = DpiInfo {
            feature: 0x2202,
            current: Some(1600),
            supported: vec![1600],
            ..Default::default()
        };
        assert!(!info.writable(), "estendido nunca escreve nesta versao");
    }

    #[test]
    fn taxa_classica_e_estendida() {
        assert_eq!(parse_rate_list(&[8, 4, 2, 1, 0]), vec![125, 250, 500, 1000]);
        assert_eq!(hz_from_interval_ms(1), Some(1000));
        assert_eq!(interval_ms_from_hz(500), Some(2));
        assert_eq!(interval_ms_from_hz(333), None);
        assert_eq!(parse_extended_rate_mask(0x000f), vec![125, 250, 500, 1000]);
        let info = RateInfo {
            feature: 0x8061,
            current_hz: Some(1000),
            supported_hz: vec![1000],
        };
        assert!(!info.writable());
    }

    #[test]
    fn controles_e_features() {
        let c = parse_control_info(&[0x00, 0x53, 0x00, 0x53, 0x11, 0, 1, 0x01, 0]).unwrap();
        assert_eq!(c.cid, 0x0053);
        assert!(c.reprogrammable());
        assert!(!c.virtual_control());
        assert_eq!(feature_name(0x2201), Some("AdjustableDpi"));
        assert_eq!(feature_name(0x9999), None);
        assert!(is_lighting_feature(0x8071));
        assert!(!is_lighting_feature(0x2201));
        assert_eq!(kind_from_type(0), Kind::Keyboard);
        assert_eq!(kind_from_type(1), Kind::Mouse);
    }
}
