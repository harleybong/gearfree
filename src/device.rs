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
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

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
    pub battery: Option<u8>,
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
            battery: None,
            firmware: None,
            snapshot: None,
            diagnostic: String::new(),
        }
    }
}

pub enum Command {
    Refresh,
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
}

pub fn spawn() -> (Sender<Command>, Receiver<Report>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<Report>();
    std::thread::spawn(move || {
        while let Ok(command) = cmd_rx.recv() {
            // Leitura do mouse nunca derruba o app: pânico aqui vira
            // relatório vazio com diagnóstico e a thread segue viva.
            let report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(command)))
                .unwrap_or_else(|_| Report {
                    state: MouseState {
                        diagnostic: "leitura do mouse falhou e foi contida".into(),
                        ..Default::default()
                    },
                    notice: None,
                });
            if rep_tx.send(report).is_err() {
                break;
            }
        }
    });
    (cmd_tx, rep_rx)
}

fn handle(command: Command) -> Report {
    let (notice, state) = match command {
        Command::Refresh => (None, refresh()),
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
    Report { state, notice }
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

/// Leitura pelo receptor com a proteção contra resposta velha:
/// se o buffer já ecoa o opcode pedido, uma leitura de outro opcode
/// vai antes, e o eco novo só pode ser da resposta nova.
/// Comando oficial de entrada no modo de configuração, mandado
/// pelo driver do M3 antes das leituras: 51 0C 02, aguardando a
/// confirmação de entrada 54 E3, ou 54 E4 com status menor que 2.
/// Sem ele o receptor aceita o envio e não responde nada.
fn receiver_wake(dev: &HidDevice) -> String {
    let mut payload = [0u8; 20];
    payload[0] = 0x0C;
    payload[1] = 0x02;
    drain_input(dev);
    if let Err(e) = send_short_size(dev, &payload, 21) {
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
        if let Some(p) = get_feature_size(dev, 21) {
            if p.first() == Some(&0x0C) {
                return format!("acordar: eco no relatório {}", hex(&p));
            }
        }
    }
    "acordar: sem confirmação".into()
}

fn receiver_query(dev: &HidDevice, opcode: u8) -> Result<Vec<u8>, QueryError> {
    // Cada tamanho de quadro é tentado até o receptor ecoar: o
    // Windows aceita envio em tamanho errado e o aparelho ignora
    // em silêncio, então sucesso do envio não prova nada.
    let mut last = QueryError::Timeout;
    for size in FRAME_SIZES {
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
                return Ok(payload);
            }
        }
    }
    Err(QueryError::Timeout)
}

fn receiver_write(dev: &HidDevice, payload: &[u8; 20]) -> Result<(), QueryError> {
    // Fluxo do driver oficial: acordar o canal, gravar no quadro de
    // 21 bytes e esperar a confirmação E4. Sem confirmação, repetir
    // acordando de novo, até três tentativas.
    for _ in 0..3 {
        let _ = receiver_wake(dev);
        drain_input(dev);
        send_short_size(dev, payload, 21)?;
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

fn refresh() -> MouseState {
    let Ok(api) = HidApi::new() else {
        return MouseState {
            diagnostic: "hidapi não iniciou".into(),
            ..Default::default()
        };
    };
    let mut diag: Vec<String> = Vec::new();
    for d in api.device_list().filter(|d| d.vendor_id() == VID) {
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
        let snapshot = receiver_query(dev, OP_SNAPSHOT);
        diag.push(match &snapshot {
            Ok(p) => format!("foto: {}", hex(p)),
            Err(e) => format!("foto falhou: {e:?}"),
        });
        let identity = receiver_query(dev, OP_IDENTITY);
        diag.push(match &identity {
            Ok(p) => format!("identidade: {}", hex(p)),
            Err(e) => format!("identidade falhou: {e:?}"),
        });
        let bond = receiver_query(dev, OP_BOND);
        diag.push(match &bond {
            Ok(p) => format!("vínculo: {}", hex(p)),
            Err(e) => format!("vínculo falhou: {e:?}"),
        });
        let snapshot = snapshot.ok().and_then(|p| parse_snapshot(&p));
        let identity = identity.ok().and_then(|p| parse_identity(&p));
        if snapshot.is_some() || identity.is_some() {
            return MouseState {
                connection: Connection::Receiver,
                cable_present,
                battery: identity.as_ref().map(|i| i.0),
                firmware: identity.map(|i| i.1),
                snapshot,
                diagnostic: diag.join("\n"),
            };
        }
    }
    if let Some(dev) = open_cable(&api) {
        diag.push("cabo presente".into());
        if let Some((battery, firmware)) = cable_identity(&dev) {
            return MouseState {
                connection: Connection::Cable,
                cable_present: true,
                battery: Some(battery),
                firmware: Some(firmware),
                snapshot: None,
                diagnostic: diag.join("\n"),
            };
        }
        return MouseState {
            connection: Connection::Cable,
            cable_present: true,
            diagnostic: diag.join("\n"),
            ..Default::default()
        };
    }
    MouseState {
        cable_present,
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
}
