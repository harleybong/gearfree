//! Conversa com o M3 pelo receptor 2,4 GHz ou pelo cabo.
//!
//! Regra de segurança: só saem daqui comandos documentados no
//! protocolo aberto e confirmados em aparelho real. Pelo receptor,
//! toda gravação é lida de volta e só é dada como feita quando o
//! mouse mostra o valor novo. Pelo cabo a escrita é silenciosa por
//! desenho do aparelho, então o aviso diz isso e pede a conferência
//! pela cor do LED.

use crate::i18n::{t, tf};
use crate::protocol::*;
use hidapi::{HidApi, HidDevice};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Connection {
    Receiver,
    Cable,
    ReceiverNoLink,
    None,
}

#[derive(Clone, Debug)]
pub struct MouseState {
    pub connection: Connection,
    /// Cabo USB-C presente, mesmo com a leitura vindo pelo receptor:
    /// é o sinal de carregamento, separado da conexão ativa.
    pub cable_present: bool,
    /// Receptor 2,4 GHz enumerado no USB, mesmo sem ligação com
    /// o mouse. Junto do cabo, é a assinatura que a sonda de
    /// troca de transporte observa.
    pub receiver_present: bool,
    /// Percentual escolhido para a tela: o do cabo quando ele lê,
    /// senão o do receptor. Vazio quer dizer que nenhuma identidade
    /// leu nesta rodada, mesmo se a foto veio; nesse caso a tela
    /// mantém a última bateria conhecida, marcada como leitura
    /// antiga, e não registra o valor mantido como leitura nova.
    pub battery: Option<u8>,
    /// Hora unix da leitura de bateria desta rodada. Zero quando
    /// nenhuma identidade leu, para a tela saber que o percentual
    /// mantido é antigo e qual era a hora dele.
    pub last_read_secs: u64,
    /// Evidência de carregamento: cabo enumerado no USB, mesmo com
    /// a leitura ativa vindo pelo receptor.
    pub charging_evidence: bool,
    pub firmware: Option<String>,
    pub snapshot: Option<Snapshot>,
    /// Diagnóstico da última leitura, para copiar nos Ajustes.
    pub diagnostic: String,
}

impl Default for MouseState {
    fn default() -> Self {
        Self {
            connection: Connection::None,
            cable_present: false,
            receiver_present: false,
            battery: None,
            last_read_secs: 0,
            charging_evidence: false,
            firmware: None,
            snapshot: None,
            diagnostic: String::new(),
        }
    }
}

pub enum Command {
    Refresh,
    /// Leitura leve fora das páginas do mouse, otimização 2 da
    /// auditoria: presença e bateria sem vínculo, sem foto de
    /// configuração e sem diagnóstico completo. Ao entrar numa
    /// página do mouse vai Refresh completo.
    RefreshLeve,
    /// Página do mouse visível ou não, para a sonda de presença
    /// disparar leitura completa só com a página dele na tela.
    Contexto {
        pagina_mouse: bool,
    },
    SaveDpi {
        levels: [u16; DPI_LEVELS],
        active: usize,
        rate_index: usize,
    },
    SaveSettings {
        lift_off_high: bool,
        debounce_ms: u8,
        sensor_bits: Option<u8>,
    },
    SwitchProfile(u8),
}

pub struct Report {
    pub state: MouseState,
    /// Aviso para mostrar na tela: (deu certo, texto).
    pub notice: Option<(bool, String)>,
    /// Leitura leve: a interface mantém foto e firmware da
    /// leitura completa anterior.
    pub leve: bool,
}

/// Sonda leve de presença do mouse: só enumera o USB, sem abrir
/// aparelho nem mandar comando. Cabo é qualquer aparelho do
/// fabricante que não seja o receptor, receptor é FF30 ou FF31.
fn sonda_presenca(api: &mut Option<HidApi>) -> Option<(bool, bool)> {
    // HidApi reaproveitada com refresh_devices, igual ao
    // teclado: criar uma nova a cada sonda reenumerava o HID
    // inteiro do zero.
    if api.is_none() {
        *api = HidApi::new().ok();
    }
    crate::sonda::registrar_enumeracao();
    let refresh_ok = api.as_mut()?.refresh_devices().is_ok();
    if !refresh_ok {
        *api = None;
        return None;
    }
    let api = api.as_ref()?;
    let mut cabo = false;
    let mut receptor = false;
    for d in api.device_list().filter(|d| d.vendor_id() == VID) {
        if d.product_id() == PID_RECEIVER || d.product_id() == 0xFF31 {
            receptor = true;
        } else {
            cabo = true;
        }
    }
    Some((cabo, receptor))
}

pub fn spawn() -> (Sender<Command>, Receiver<Report>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<Report>();
    std::thread::spawn(move || {
        // Sem comando, sonda a presença a cada segundo e meio:
        // troca de método de conexão ao vivo, receptor para cabo
        // e cabo para receptor, e plugar ou desplugar o cabo
        // carregando, disparam leitura nova sozinhos, sem
        // reabrir o programa. Pílula, menu lateral e bandeja
        // seguem o estado novo no próximo relatório.
        let mut vigia = crate::k86::VigiaTransporte::default();
        let mut sonda_api: Option<HidApi> = None;
        let mut pagina_mouse = false;
        let mut ausencias = 0u32;
        let mut presente = false;
        loop {
            // Presente e visível, um segundo e meio como sempre.
            // Ausente ou escondido, recuo até 12 segundos.
            let espera = crate::sonda::intervalo_sonda(
                1500,
                presente,
                crate::visibilidade_desejada(),
                ausencias,
                12000,
            );
            let first = match cmd_rx.recv_timeout(Duration::from_millis(espera)) {
                Ok(command) => command,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    match sonda_presenca(&mut sonda_api) {
                        Some(assinatura) => {
                            presente = assinatura.0 || assinatura.1;
                            if presente {
                                ausencias = 0;
                            } else {
                                ausencias = ausencias.saturating_add(1);
                            }
                            if vigia.observar(assinatura) {
                                if pagina_mouse {
                                    Command::Refresh
                                } else {
                                    Command::RefreshLeve
                                }
                            } else {
                                continue;
                            }
                        }
                        None => continue,
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            };
            // Drena o que já está pendente e junta Refresh repetidos
            // seguidos num só: a leitura periódica não acumula fila
            // atrás de uma leitura lenta. Comandos de escrita ficam
            // todos, na ordem em que chegaram.
            let mut pending = vec![first];
            while let Ok(command) = cmd_rx.try_recv() {
                pending.push(command);
            }
            pending.retain(|command| match command {
                Command::Contexto { pagina_mouse: v } => {
                    pagina_mouse = *v;
                    false
                }
                _ => true,
            });
            if pending.is_empty() {
                continue;
            }
            // Assinatura de antes da leitura: troca durante uma
            // leitura longa continua diferente dela e a sonda
            // dispara a leitura nova depois.
            let assinatura_antes = sonda_presenca(&mut sonda_api);
            for command in coalesce_commands(pending) {
                // Leitura do mouse nunca derruba o app: pânico aqui vira
                // relatório vazio com diagnóstico e a thread segue viva.
                let report =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(command)))
                        .unwrap_or_else(|_| Report {
                            state: MouseState {
                                diagnostic: "leitura do mouse falhou e foi contida; bateria devolvida vazia, manter a última conhecida com marca de leitura antiga".into(),
                                ..Default::default()
                            },
                            notice: None,
                            leve: false,
                        });
                if rep_tx.send(report).is_err() {
                    return;
                }
            }
            if let Some(assinatura) = assinatura_antes {
                vigia.confirmar(assinatura);
            }
        }
    });
    (cmd_tx, rep_rx)
}

/// Junta Refresh repetidos seguidos num só, mantendo cada comando
/// de escrita e a ordem entre eles. Um Refresh antes e outro depois
/// de uma escrita continuam os dois, porque a escrita separa os
/// contextos e a ordem pedida é respeitada.
fn coalesce_commands(commands: Vec<Command>) -> Vec<Command> {
    let mut kept: Vec<Command> = Vec::with_capacity(commands.len());
    for command in commands {
        if matches!(command, Command::Refresh) && matches!(kept.last(), Some(Command::Refresh)) {
            continue;
        }
        kept.push(command);
    }
    kept
}

fn handle(command: Command) -> Report {
    let leve = matches!(command, Command::RefreshLeve);
    let (notice, state) = match command {
        Command::Refresh => (None, refresh()),
        Command::RefreshLeve => (None, refresh_modo(false)),
        // Contexto é interceptado na thread; aqui só confirma.
        Command::Contexto { .. } => (None, refresh_modo(false)),
        Command::SaveDpi {
            levels,
            active,
            rate_index,
        } => {
            let result = save_dpi(&levels, active, rate_index);
            (Some(result), refresh())
        }
        Command::SaveSettings {
            lift_off_high,
            debounce_ms,
            sensor_bits,
        } => {
            let result = save_settings(lift_off_high, debounce_ms, sensor_bits);
            (Some(result), refresh())
        }
        Command::SwitchProfile(index) => {
            let result = switch_profile(index);
            (Some(result), refresh())
        }
    };
    Report {
        state,
        notice,
        leve,
    }
}

/// Todas as interfaces candidatas de um produto, a esperada primeiro.
/// No Windows o número da interface nem sempre vem como no descritor,
/// então quem chama tenta uma a uma até alguma responder.
fn config_candidates(api: &HidApi, pid: u16, interface: i32) -> Vec<(String, HidDevice)> {
    let mut infos: Vec<_> = api
        .device_list()
        .filter(|d| d.vendor_id() == VID && d.product_id() == pid)
        .filter(|d| d.usage_page() == USAGE_PAGE_CONFIG || d.usage_page() >= 0xFF00)
        .collect();
    infos.sort_by_key(|d| {
        (
            d.usage_page() != USAGE_PAGE_CONFIG,
            d.interface_number() != interface,
        )
    });
    infos
        .iter()
        .filter_map(|d| {
            let label = format!(
                "pid {:04X} uso {:04X}:{:04X} interface {}",
                d.product_id(),
                d.usage_page(),
                d.usage(),
                d.interface_number()
            );
            d.open_device(api).ok().map(|dev| (label, dev))
        })
        .collect()
}

/// Receptores conhecidos do M3: tipo A FF30 e tipo G FF31, os dois
/// na interface 1, segundo o config.xml do driver oficial.
fn receiver_candidates(api: &HidApi) -> Vec<(String, HidDevice)> {
    let mut all = config_candidates(api, PID_RECEIVER, 1);
    all.extend(config_candidates(api, 0xFF31, 1));
    all
}

fn open_cable(api: &HidApi) -> Option<HidDevice> {
    config_candidates(api, PID_MOUSE, 2)
        .into_iter()
        .next()
        .map(|(_, dev)| dev)
}

#[derive(Debug)]
#[allow(dead_code)] // o texto do erro fica para diagnóstico
enum QueryError {
    NoLink,
    Timeout,
    Io(String),
}

fn drain_input(dev: &HidDevice) {
    let mut buf = [0u8; 64];
    for _ in 0..32 {
        match dev.read_timeout(&mut buf, 0) {
            Ok(n) if n > 0 => continue,
            _ => break,
        }
    }
}

/// Tamanhos de quadro tentados no relatório 0x51, com o id incluído.
/// O Windows exige o tamanho exato do descritor e ele varia entre
/// revisões do receptor; os zeros a mais são ignorados pelo aparelho.
const FRAME_SIZES: [usize; 6] = [21, 65, 33, 20, 64, 32];

/// Tamanho de quadro que o receptor já provou responder, com eco do
/// opcode pedido. Zero é nenhum provado ainda. Guardado entre
/// leituras para tentar esse tamanho primeiro e não gastar tempo
/// nos tamanhos que este receptor ignora em silêncio.
static PROVEN_RECEIVER_FRAME_SIZE: AtomicUsize = AtomicUsize::new(0);

/// Ordem de tentativa dos tamanhos: o provado primeiro, depois os
/// demais na ordem conhecida, sem repetir. Valor guardado fora da
/// lista conhecida é ignorado.
fn ordered_frame_sizes(proven: usize) -> Vec<usize> {
    let mut sizes: Vec<usize> = Vec::with_capacity(FRAME_SIZES.len());
    if FRAME_SIZES.contains(&proven) {
        sizes.push(proven);
    }
    for size in FRAME_SIZES {
        if size != proven {
            sizes.push(size);
        }
    }
    sizes
}

/// Tamanho para acordar e gravar: o que o receptor já provou
/// responder na leitura, ou 21, o do fluxo oficial, enquanto
/// nenhum foi provado. Acordar e gravar sempre em 21 num receptor
/// que só responde em outro tamanho era envio ignorado em silêncio.
fn preferred_frame_size(proven: usize) -> usize {
    if FRAME_SIZES.contains(&proven) {
        proven
    } else {
        21
    }
}

fn proven_frame_size() -> usize {
    preferred_frame_size(PROVEN_RECEIVER_FRAME_SIZE.load(Ordering::Relaxed))
}

fn get_feature_payload(dev: &HidDevice) -> Option<Vec<u8>> {
    FRAME_SIZES
        .iter()
        .find_map(|&size| get_feature_size(dev, size))
}

/// Payload de um relatório de recurso lido: o hidapi no Windows
/// devolve n maior que o buffer, 22 para quadro de 21 no PC real,
/// e fatiar buf[1..n] derrubava o app na abertura. O limite é o
/// buffer, nunca o n que veio de fora.
fn feature_payload(buf: &[u8], n: usize) -> Option<Vec<u8>> {
    let fim = n.min(buf.len());
    if fim >= 2 && buf[1..fim].iter().any(|&b| b != 0) {
        Some(buf[1..fim].to_vec())
    } else {
        None
    }
}

/// Fatia de entrada com o mesmo limite: n de fora nunca passa do
/// buffer, em leitura de confirmação ou qualquer quadro curto.
fn input_slice(buf: &[u8], n: usize) -> &[u8] {
    &buf[..n.min(buf.len())]
}

fn get_feature_size(dev: &HidDevice, size: usize) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; size];
    buf[0] = REPORT_FEATURE_SHORT;
    match dev.get_feature_report(&mut buf) {
        Ok(n) => feature_payload(&buf, n),
        _ => None,
    }
}

fn send_short(dev: &HidDevice, payload: &[u8; 20]) -> Result<(), QueryError> {
    let mut last = String::new();
    for size in FRAME_SIZES {
        match send_short_size(dev, payload, size) {
            Ok(()) => return Ok(()),
            Err(QueryError::Io(e)) => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(QueryError::Io(last))
}

fn send_short_size(dev: &HidDevice, payload: &[u8; 20], size: usize) -> Result<(), QueryError> {
    if size == 0 {
        return Err(QueryError::Io("quadro de tamanho zero".into()));
    }
    let mut buf = vec![0u8; size];
    buf[0] = REPORT_FEATURE_SHORT;
    let copy = payload.len().min(size - 1);
    buf[1..1 + copy].copy_from_slice(&payload[..copy]);
    dev.send_feature_report(&buf)
        .map_err(|e| QueryError::Io(e.to_string()))
}

/// Comando oficial de entrada no modo de configuração, mandado
/// pelo driver do M3 antes das leituras: 51 0C 02, aguardando a
/// confirmação de entrada 54 E3, ou 54 E4 com status menor que 2.
/// Sem ele o receptor aceita o envio e não responde nada. O quadro
/// é o provado deste receptor, ou 21 enquanto nenhum foi provado.
fn receiver_wake(dev: &HidDevice) -> String {
    let mut payload = [0u8; 20];
    payload[0] = 0x0C;
    payload[1] = 0x02;
    let size = proven_frame_size();
    drain_input(dev);
    if let Err(e) = send_short_size(dev, &payload, size) {
        return format!("acordar falhou no envio: {e:?}");
    }
    let deadline = Instant::now() + Duration::from_millis(900);
    let mut input = [0u8; 64];
    while Instant::now() < deadline {
        if let Ok(n) = dev.read_timeout(&mut input, 20) {
            let lido = input_slice(&input, n);
            if lido.len() >= 2 && lido[0] == REPORT_INPUT_ACK {
                if lido[1] == 0xE3 {
                    return "acordar: confirmação E3".into();
                }
                if lido.len() >= 3 && lido[1] == 0xE4 {
                    return format!("acordar: confirmação E4 status {}", lido[2]);
                }
            }
        }
        if let Some(p) = get_feature_size(dev, size) {
            if p.first() == Some(&0x0C) {
                return format!("acordar: eco no relatório {}", hex(&p));
            }
        }
    }
    "acordar: sem confirmação".into()
}

/// Leitura pelo receptor com a proteção contra resposta velha:
/// se o buffer já ecoa o opcode pedido, uma leitura de outro opcode
/// vai antes, e o eco novo só pode ser da resposta nova.
fn receiver_query(dev: &HidDevice, opcode: u8) -> Result<Vec<u8>, QueryError> {
    // Cada tamanho de quadro é tentado até o receptor ecoar: o
    // Windows aceita envio em tamanho errado e o aparelho ignora
    // em silêncio, então sucesso do envio não prova nada.
    let mut last = QueryError::Timeout;
    for size in ordered_frame_sizes(PROVEN_RECEIVER_FRAME_SIZE.load(Ordering::Relaxed)) {
        match receiver_query_size(dev, opcode, size) {
            Ok(payload) => return Ok(payload),
            Err(QueryError::NoLink) => return Err(QueryError::NoLink),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn receiver_query_size(dev: &HidDevice, opcode: u8, size: usize) -> Result<Vec<u8>, QueryError> {
    drain_input(dev);
    if let Some(current) = get_feature_size(dev, size) {
        if current.first() == Some(&opcode) {
            let primer = if opcode == OP_BOND {
                OP_SNAPSHOT
            } else {
                OP_BOND
            };
            let _ = receiver_query_once(dev, primer, size);
        }
    }
    receiver_query_once(dev, opcode, size)
}

fn receiver_query_once(dev: &HidDevice, opcode: u8, size: usize) -> Result<Vec<u8>, QueryError> {
    drain_input(dev);
    send_short_size(dev, &payload_read(opcode), size)?;
    let deadline = Instant::now() + Duration::from_millis(700);
    let mut input = [0u8; 64];
    while Instant::now() < deadline {
        if let Ok(n) = dev.read_timeout(&mut input, 15) {
            if n > 0 && parse_ack(input_slice(&input, n)) == Some(2) {
                return Err(QueryError::NoLink);
            }
        }
        if let Some(payload) = get_feature_size(dev, size) {
            if payload.first() == Some(&opcode) {
                // Eco do opcode pedido é a prova de que este tamanho
                // de quadro funciona neste receptor.
                PROVEN_RECEIVER_FRAME_SIZE.store(size, Ordering::Relaxed);
                return Ok(payload);
            }
        }
    }
    Err(QueryError::Timeout)
}

fn receiver_write(dev: &HidDevice, payload: &[u8; 20]) -> Result<(), QueryError> {
    // Fluxo do driver oficial: acordar o canal, gravar e esperar a
    // confirmação E4. Sem confirmação, repetir acordando de novo,
    // até três tentativas. O quadro é o provado deste receptor, ou
    // 21, o do fluxo oficial, enquanto nenhum foi provado.
    for _ in 0..3 {
        let _ = receiver_wake(dev);
        drain_input(dev);
        send_short_size(dev, payload, proven_frame_size())?;
        let deadline = Instant::now() + Duration::from_millis(900);
        let mut input = [0u8; 64];
        while Instant::now() < deadline {
            if let Ok(n) = dev.read_timeout(&mut input, 25) {
                if n > 0 && parse_ack(input_slice(&input, n)) == Some(2) {
                    return Err(QueryError::NoLink);
                }
                if n > 0 && parse_ack(input_slice(&input, n)).is_some() {
                    return Ok(());
                }
            }
        }
    }
    Err(QueryError::Timeout)
}

fn cable_write(dev: &HidDevice, payload: &[u8; 20]) -> Result<(), QueryError> {
    let mut buf = [0u8; 65];
    buf[0] = REPORT_FEATURE_LONG;
    buf[1..21].copy_from_slice(payload);
    dev.send_feature_report(&buf)
        .map_err(|e| QueryError::Io(e.to_string()))
}

fn cable_identity(dev: &HidDevice) -> Option<(u8, String)> {
    send_short(dev, &payload_read(OP_IDENTITY)).ok()?;
    std::thread::sleep(Duration::from_millis(30));
    let payload = get_feature_payload(dev)?;
    parse_identity(&payload)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Percentual da tela: o cabo manda quando lê, porque com o cabo
/// ligado o percentual do receptor pode ficar parado enquanto o
/// mouse carrega. Sem cabo, vale o do receptor.
fn choose_battery(cable: Option<u8>, receiver: Option<u8>) -> Option<u8> {
    cable.or(receiver)
}

/// Hora da leitura só existe se alguma identidade leu nesta rodada.
/// Sem leitura, zero sinaliza para a tela manter a última bateria
/// conhecida com a marca e a hora dela, sem fingir leitura nova.
fn last_read_secs(battery: Option<u8>, now: u64) -> u64 {
    if battery.is_some() {
        now
    } else {
        0
    }
}

fn battery_text(value: Option<u8>) -> String {
    match value {
        Some(v) => format!("{v}%"),
        None => "sem leitura".into(),
    }
}

/// Linha de diagnóstico com os dois percentuais, o escolhido, a
/// fonte, a hora unix e a evidência de carregamento.
fn diag_battery(
    diag: &mut Vec<String>,
    battery_cable: Option<u8>,
    battery_receiver: Option<u8>,
    battery: Option<u8>,
    read_secs: u64,
    charging_evidence: bool,
) {
    let fonte = if battery_cable.is_some() {
        "cabo"
    } else if battery_receiver.is_some() {
        "receptor"
    } else {
        "nenhuma"
    };
    diag.push(format!(
        "bateria: cabo {}, receptor {}, escolhida {} pela fonte {}, hora unix da leitura {}, carregando por cabo enumerado: {}",
        battery_text(battery_cable),
        battery_text(battery_receiver),
        battery_text(battery),
        fonte,
        read_secs,
        charging_evidence
    ));
    let proven = PROVEN_RECEIVER_FRAME_SIZE.load(Ordering::Relaxed);
    if proven == 0 {
        diag.push("quadro do receptor provado: nenhum ainda".into());
    } else {
        diag.push(format!("quadro do receptor provado: {proven} bytes"));
    }
}

/// Identidade pelo cabo, com o motivo no diagnóstico quando não lê.
/// Cabo enumerado nem sempre abre a interface de configuração: com
/// a chave em 2,4 GHz ele pode enumerar só para carregar.
fn read_cable_identity(api: &HidApi, diag: &mut Vec<String>) -> Option<(u8, String)> {
    match open_cable(api) {
        Some(dev) => match cable_identity(&dev) {
            Some((battery, firmware)) => {
                diag.push(format!(
                    "identidade pelo cabo: bateria {battery}% firmware {firmware}"
                ));
                Some((battery, firmware))
            }
            None => {
                diag.push(
                    "identidade pelo cabo falhou; sem percentual do cabo nesta rodada".into(),
                );
                None
            }
        },
        None => {
            diag.push("cabo enumerado, mas a interface de configuração do cabo não abriu; sem percentual do cabo nesta rodada".into());
            None
        }
    }
}

fn refresh() -> MouseState {
    refresh_modo(true)
}

fn refresh_modo(completo: bool) -> MouseState {
    crate::sonda::registrar_enumeracao();
    let Ok(api) = HidApi::new() else {
        return MouseState {
            diagnostic: "hidapi não iniciou; bateria devolvida vazia, manter a última conhecida com marca de leitura antiga".into(),
            ..Default::default()
        };
    };
    let mut diag: Vec<String> = Vec::new();
    if !completo {
        diag.push("leitura leve fora das páginas do mouse".into());
    }
    for d in api
        .device_list()
        .filter(|d| completo && d.vendor_id() == VID)
    {
        diag.push(format!(
            "aparelho pid {:04X} uso {:04X}:{:04X} interface {} {}",
            d.product_id(),
            d.usage_page(),
            d.usage(),
            d.interface_number(),
            d.product_string().unwrap_or("")
        ));
    }
    // Presença do cabo enumerada antes e separada da conexão ativa:
    // com receptor ligado a leitura volta por ele, mas o cabo ligado
    // continua significando carregando.
    // Qualquer aparelho 248A que não seja o receptor conta como
    // cabo: com a chave em 2,4 GHz o mouse pode enumerar com outro
    // PID ou interface enquanto carrega, não só FF12.
    let cable_present = api.device_list().any(|d| {
        d.vendor_id() == VID && d.product_id() != PID_RECEIVER && d.product_id() != 0xFF31
    });
    diag.push(format!("cabo presente: {cable_present}"));
    let receivers = receiver_candidates(&api);
    let receiver_seen = !receivers.is_empty();
    diag.push(format!("interfaces do receptor: {}", receivers.len()));
    for (label, dev) in &receivers {
        diag.push(label.clone());
        diag.push(receiver_wake(dev));
        // A foto da configuração prova a ligação sozinha; o vínculo
        // é só uma leitura a mais e não trava as outras.
        // Leve fora das páginas do mouse: sem foto de
        // configuração e sem vínculo, só identidade e bateria.
        let snapshot = if completo {
            receiver_query(dev, OP_SNAPSHOT)
        } else {
            Err(QueryError::Timeout)
        };
        diag.push(match &snapshot {
            Ok(p) => format!("foto: {}", hex(p)),
            Err(e) => format!("foto falhou: {e:?}"),
        });
        let identity = receiver_query(dev, OP_IDENTITY);
        diag.push(match &identity {
            Ok(p) => format!("identidade: {}", hex(p)),
            Err(e) => format!("identidade falhou: {e:?}"),
        });
        let bond = if completo {
            receiver_query(dev, OP_BOND)
        } else {
            Err(QueryError::Timeout)
        };
        diag.push(match &bond {
            Ok(p) => format!("vínculo: {}", hex(p)),
            Err(e) => format!("vínculo falhou: {e:?}"),
        });
        let snapshot = snapshot.ok().and_then(|p| parse_snapshot(&p));
        let identity = identity.ok().and_then(|p| parse_identity(&p));
        if snapshot.is_some() || identity.is_some() {
            // Receptor presente e cabo presente: lê a identidade
            // também pelo cabo e prefere o percentual dele, porque
            // o do receptor pode ficar parado durante a carga.
            // Os dois valores vão para o diagnóstico e o escolhido para a tela.
            let battery_receiver = identity.as_ref().map(|i| i.0);
            let cable_identity = if cable_present {
                read_cable_identity(&api, &mut diag)
            } else {
                None
            };
            let battery_cable = cable_identity.as_ref().map(|i| i.0);
            let battery = choose_battery(battery_cable, battery_receiver);
            let read_secs = last_read_secs(battery, now_secs());
            let charging_evidence = cable_present;
            if snapshot.is_some() && battery.is_none() {
                diag.push("foto lida, mas a identidade falhou no receptor e no cabo; bateria devolvida vazia nesta rodada para a tela manter a última conhecida com marca de leitura antiga, sem registrar como leitura nova".into());
            }
            diag_battery(
                &mut diag,
                battery_cable,
                battery_receiver,
                battery,
                read_secs,
                charging_evidence,
            );
            return MouseState {
                connection: Connection::Receiver,
                cable_present,
                receiver_present: true,
                battery,
                last_read_secs: read_secs,
                charging_evidence,
                firmware: cable_identity
                    .map(|i| i.1)
                    .or_else(|| identity.map(|i| i.1)),
                snapshot,
                diagnostic: diag.join("\n"),
            };
        }
    }
    if let Some(dev) = open_cable(&api) {
        diag.push("leitura pelo cabo".into());
        if let Some((battery, firmware)) = cable_identity(&dev) {
            let read_secs = last_read_secs(Some(battery), now_secs());
            diag.push(format!(
                "identidade pelo cabo: bateria {battery}% firmware {firmware}"
            ));
            diag_battery(
                &mut diag,
                Some(battery),
                None,
                Some(battery),
                read_secs,
                true,
            );
            return MouseState {
                connection: Connection::Cable,
                cable_present: true,
                receiver_present: receiver_seen,
                battery: Some(battery),
                last_read_secs: read_secs,
                charging_evidence: true,
                firmware: Some(firmware),
                snapshot: None,
                diagnostic: diag.join("\n"),
            };
        }
        diag.push("identidade pelo cabo falhou; bateria devolvida vazia nesta rodada para a tela manter a última conhecida com marca de leitura antiga, sem registrar como leitura nova".into());
        diag_battery(&mut diag, None, None, None, 0, true);
        return MouseState {
            connection: Connection::Cable,
            cable_present: true,
            receiver_present: receiver_seen,
            charging_evidence: true,
            diagnostic: diag.join("\n"),
            ..Default::default()
        };
    }
    if cable_present {
        diag.push("cabo enumerado, mas a interface de configuração do cabo não abriu; sem percentual do cabo nesta rodada".into());
    }
    diag.push("nenhuma identidade leu nesta rodada; bateria devolvida vazia para a tela manter a última conhecida com marca de leitura antiga, sem registrar como leitura nova".into());
    diag_battery(&mut diag, None, None, None, 0, cable_present);
    MouseState {
        cable_present,
        receiver_present: receiver_seen,
        charging_evidence: cable_present,
        connection: if receiver_seen {
            Connection::ReceiverNoLink
        } else {
            Connection::None
        },
        diagnostic: diag.join("\n"),
        ..Default::default()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Escolhe o caminho de gravação: receptor ligado primeiro, porque
/// ele permite ler de volta; cabo depois.
enum WritePath {
    Receiver(HidDevice),
    Cable(HidDevice),
}

fn write_path(api: &HidApi) -> Option<WritePath> {
    for (_, dev) in receiver_candidates(api) {
        let _ = receiver_wake(&dev);
        let linked = receiver_query(&dev, OP_SNAPSHOT)
            .map(|p| parse_snapshot(&p).is_some())
            .unwrap_or(false)
            || receiver_query(&dev, OP_BOND)
                .map(|p| parse_bond_linked(&p))
                .unwrap_or(false);
        if linked {
            return Some(WritePath::Receiver(dev));
        }
    }
    open_cable(api).map(WritePath::Cable)
}

fn no_device_notice() -> (bool, String) {
    (
        false,
        t("Não achei o M3 ligado. Mova o mouse para acordar, confira o receptor ou ligue o cabo e tente de novo.").into(),
    )
}

fn save_dpi(levels: &[u16; DPI_LEVELS], active: usize, rate_index: usize) -> (bool, String) {
    // Normaliza antes de gravar e de conferir: o pacote já limita
    // cada nível, e conferir contra o pedido cru fora da faixa
    // nunca fecharia, dando gravação boa como falha.
    let levels = &levels.map(|value| value.clamp(DPI_MIN, DPI_MAX));
    let active = active.min(DPI_LEVELS - 1);
    let rate_index = rate_index.min(RATES_HZ.len() - 1);
    let Ok(api) = HidApi::new() else {
        return (
            false,
            t("Não consegui acessar os aparelhos USB do PC.").into(),
        );
    };
    match write_path(&api) {
        Some(WritePath::Receiver(dev)) => {
            if receiver_write(&dev, &payload_set_dpi(levels, active)).is_err() {
                return (
                    false,
                    t("O receptor não confirmou a gravação do DPI. Mova o mouse e tente de novo.")
                        .into(),
                );
            }
            if receiver_write(&dev, &payload_set_rate(rate_index)).is_err() {
                return (
                    false,
                    t("O DPI foi enviado, mas a taxa não confirmou. Tente salvar de novo.").into(),
                );
            }
            // Ler de volta até o mouse mostrar os valores novos.
            for _ in 0..6 {
                std::thread::sleep(Duration::from_millis(120));
                if let Ok(payload) = receiver_query(&dev, OP_SNAPSHOT) {
                    if let Some(s) = parse_snapshot(&payload) {
                        if &s.dpi == levels
                            && s.active_level == active
                            && s.rate_index == rate_index
                        {
                            return (
                                true,
                                tf(
                                    "Salvo no mouse e conferido: {} DPI ativo, {} Hz.",
                                    &[
                                        &levels[active].to_string(),
                                        &RATES_HZ[rate_index].to_string(),
                                    ],
                                ),
                            );
                        }
                    }
                }
            }
            (
                false,
                t("Enviei pelo receptor, mas a leitura de volta ainda não mostrou os valores novos. Confira na tela inicial em alguns segundos.").into(),
            )
        }
        Some(WritePath::Cable(dev)) => {
            let dpi_ok = cable_write(&dev, &payload_set_dpi(levels, active)).is_ok();
            let rate_ok = cable_write(&dev, &payload_set_rate(rate_index)).is_ok();
            if dpi_ok && rate_ok {
                (
                    true,
                    t("Enviado pelo cabo. O mouse não confirma pelo cabo: confira pela cor do LED do nível ativo.").into(),
                )
            } else {
                (
                    false,
                    t("O cabo não aceitou a gravação. Tire e ponha o cabo e tente de novo.").into(),
                )
            }
        }
        None => no_device_notice(),
    }
}

fn save_settings(lift_off_high: bool, debounce_ms: u8, sensor_bits: Option<u8>) -> (bool, String) {
    // Mesmo motivo do DPI: pacote limita, conferência usa o valor
    // já limitado.
    let debounce_ms = debounce_ms.min(DEBOUNCE_MAX_MS);
    let Ok(api) = HidApi::new() else {
        return (
            false,
            t("Não consegui acessar os aparelhos USB do PC.").into(),
        );
    };
    match write_path(&api) {
        Some(WritePath::Receiver(dev)) => {
            // Pelo receptor dá para ler os interruptores atuais, então
            // o levantamento muda sem arrastar o resto do sensor.
            let bits = match sensor_bits {
                Some(b) => Some(b),
                None => receiver_query(&dev, OP_SNAPSHOT)
                    .ok()
                    .and_then(|p| parse_snapshot(&p))
                    .map(|s| s.sensor_bits),
            };
            let Some(bits) = bits else {
                return (
                    false,
                    t("Não consegui ler o sensor do mouse antes de gravar, então não gravei nada.")
                        .into(),
                );
            };
            if receiver_write(&dev, &payload_set_sensor(lift_off_high, bits)).is_err()
                || receiver_write(&dev, &payload_set_debounce(debounce_ms)).is_err()
            {
                return (
                    false,
                    t("O receptor não confirmou os ajustes. Mova o mouse e tente de novo.").into(),
                );
            }
            for _ in 0..6 {
                std::thread::sleep(Duration::from_millis(120));
                if let Ok(payload) = receiver_query(&dev, OP_SNAPSHOT) {
                    if let Some(s) = parse_snapshot(&payload) {
                        if s.lift_off_high() == lift_off_high && s.debounce_ms == debounce_ms {
                            return (true, t("Ajustes salvos no mouse e conferidos.").into());
                        }
                    }
                }
            }
            (
                false,
                t("Enviei os ajustes, mas a leitura de volta ainda não mostrou os valores novos.")
                    .into(),
            )
        }
        Some(WritePath::Cable(dev)) => {
            let Some(bits) = sensor_bits else {
                return (
                    false,
                    t("Pelo cabo eu não consigo ler os interruptores do sensor, e mudar o levantamento sem isso mexeria neles. Ligue pelo receptor para salvar os ajustes.").into(),
                );
            };
            let sensor_ok = cable_write(&dev, &payload_set_sensor(lift_off_high, bits)).is_ok();
            let debounce_ok = cable_write(&dev, &payload_set_debounce(debounce_ms)).is_ok();
            if sensor_ok && debounce_ok {
                (
                    true,
                    t("Ajustes enviados pelo cabo, sem confirmação do mouse.").into(),
                )
            } else {
                (
                    false,
                    t("O cabo não aceitou os ajustes. Tire e ponha o cabo e tente de novo.").into(),
                )
            }
        }
        None => no_device_notice(),
    }
}

fn switch_profile(index: u8) -> (bool, String) {
    let Ok(api) = HidApi::new() else {
        return (
            false,
            t("Não consegui acessar os aparelhos USB do PC.").into(),
        );
    };
    match write_path(&api) {
        Some(WritePath::Receiver(dev)) => {
            if receiver_write(&dev, &payload_profile_switch(index)).is_err() {
                return (
                    false,
                    t("O receptor não confirmou a troca de perfil.").into(),
                );
            }
            for _ in 0..6 {
                std::thread::sleep(Duration::from_millis(120));
                if let Ok(payload) = receiver_query(&dev, OP_SNAPSHOT) {
                    if let Some(s) = parse_snapshot(&payload) {
                        if s.profile == index {
                            return (
                                true,
                                tf(
                                    "Perfil {} ativo no mouse, conferido.",
                                    &[&(index + 1).to_string()],
                                ),
                            );
                        }
                    }
                }
            }
            (
                false,
                t("Enviei a troca de perfil, mas a leitura de volta ainda não mostrou o perfil novo.")
                    .into(),
            )
        }
        Some(WritePath::Cable(dev)) => {
            if cable_write(&dev, &payload_profile_switch(index)).is_ok() {
                (
                    true,
                    t("Troca de perfil enviada pelo cabo, sem confirmação do mouse.").into(),
                )
            } else {
                (false, t("O cabo não aceitou a troca de perfil.").into())
            }
        }
        None => no_device_notice(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadro_de_21_com_n_22_nao_derruba() {
        // Caso real do PC do Harley: hidapi devolveu 22 para buffer
        // de 21 e buf[1..22] panikava na abertura, três vezes.
        let mut buf = [0u8; 21];
        buf[0] = REPORT_FEATURE_SHORT;
        buf[1] = OP_SNAPSHOT;
        let payload = feature_payload(&buf, 22).expect("payload válido");
        assert_eq!(payload.len(), 20);
        assert_eq!(payload[0], OP_SNAPSHOT);
    }

    #[test]
    fn quadros_curtos_e_n_absurdo() {
        for tamanho in [0usize, 1, 2, 3, 20, 21, 32, 64, 65] {
            let mut buf = vec![0u8; tamanho];
            if tamanho > 1 {
                buf[1] = 7;
            }
            for n in [0usize, 1, 2, 21, 22, 65, 1000] {
                let _ = feature_payload(&buf, n);
                assert!(input_slice(&buf, n).len() <= tamanho);
            }
        }
        assert_eq!(feature_payload(&[0x51], 22), None);
        assert_eq!(feature_payload(&[0x51, 0, 0], 22), None);
        assert_eq!(input_slice(&[0x54, 0xE4], 99), &[0x54, 0xE4]);
    }

    fn rotulos(commands: &[Command]) -> Vec<String> {
        commands
            .iter()
            .map(|c| match c {
                Command::Refresh => "refresh".to_string(),
                Command::RefreshLeve => "refresh-leve".to_string(),
                Command::Contexto { .. } => "contexto".to_string(),
                Command::SwitchProfile(i) => format!("perfil {i}"),
                Command::SaveDpi { .. } => "dpi".to_string(),
                Command::SaveSettings { .. } => "ajustes".to_string(),
            })
            .collect()
    }

    #[test]
    fn refresh_repetido_pendente_vira_um_so() {
        let kept = coalesce_commands(vec![Command::Refresh, Command::Refresh, Command::Refresh]);
        assert_eq!(rotulos(&kept), ["refresh"]);
    }

    #[test]
    fn coalescing_mantem_escritas_na_ordem() {
        let kept = coalesce_commands(vec![
            Command::Refresh,
            Command::Refresh,
            Command::SwitchProfile(1),
            Command::Refresh,
            Command::Refresh,
            Command::SwitchProfile(2),
            Command::Refresh,
        ]);
        assert_eq!(
            rotulos(&kept),
            ["refresh", "perfil 1", "refresh", "perfil 2", "refresh"]
        );
        // Sem Refresh repetido, nada muda.
        let kept = coalesce_commands(vec![Command::SwitchProfile(0), Command::Refresh]);
        assert_eq!(rotulos(&kept), ["perfil 0", "refresh"]);
        assert!(coalesce_commands(Vec::new()).is_empty());
    }

    #[test]
    fn quadro_provado_vai_primeiro_sem_repetir() {
        assert_eq!(ordered_frame_sizes(65), [65, 21, 33, 20, 64, 32]);
        assert_eq!(ordered_frame_sizes(21), FRAME_SIZES);
        // Zero e valor fora da lista conhecida: ordem padrão.
        assert_eq!(ordered_frame_sizes(0), FRAME_SIZES);
        assert_eq!(ordered_frame_sizes(999), FRAME_SIZES);
    }

    #[test]
    fn limites_de_quadro_nos_extremos() {
        // n absurdo, inclusive o maior usize, nunca passa do buffer.
        let mut buf = [0u8; 65];
        buf[0] = REPORT_FEATURE_SHORT;
        buf[1] = OP_IDENTITY;
        buf[64] = 0xAB;
        let payload = feature_payload(&buf, usize::MAX).expect("payload válido");
        assert_eq!(payload.len(), 64);
        assert_eq!(payload[63], 0xAB);
        assert_eq!(input_slice(&buf, usize::MAX).len(), 65);
        assert_eq!(input_slice(&buf, 0).len(), 0);
        // Quadro de um byte só, o id, não tem payload.
        assert_eq!(feature_payload(&buf[..1], 1), None);
        // Dois bytes com o segundo diferente de zero já é payload.
        assert_eq!(feature_payload(&buf[..2], 2), Some(vec![OP_IDENTITY]));
        // n menor que o buffer corta no n, não no buffer.
        assert_eq!(feature_payload(&buf, 2), Some(vec![OP_IDENTITY]));
        assert_eq!(feature_payload(&buf, 0), None);
        assert_eq!(feature_payload(&[], usize::MAX), None);
        assert!(input_slice(&[], usize::MAX).is_empty());
    }

    #[test]
    fn quadro_preferido_para_acordar_e_gravar() {
        assert_eq!(preferred_frame_size(65), 65);
        assert_eq!(preferred_frame_size(32), 32);
        // Nenhum provado ou valor fora da lista: 21, o do oficial.
        assert_eq!(preferred_frame_size(0), 21);
        assert_eq!(preferred_frame_size(999), 21);
        // O preferido é sempre o primeiro da ordem de leitura.
        for proven in [0usize, 21, 65, 33, 20, 64, 32, 999] {
            assert_eq!(preferred_frame_size(proven), ordered_frame_sizes(proven)[0]);
        }
    }

    #[test]
    fn bateria_do_cabo_manda_e_sem_leitura_hora_zero() {
        assert_eq!(choose_battery(Some(42), Some(4)), Some(42));
        assert_eq!(choose_battery(None, Some(4)), Some(4));
        assert_eq!(choose_battery(Some(42), None), Some(42));
        assert_eq!(choose_battery(None, None), None);
        assert_eq!(last_read_secs(Some(42), 1234), 1234);
        assert_eq!(last_read_secs(None, 1234), 0);
    }
}
