//! Protocolo de configuração do Darmoshark M3 (contrato `dms`).
//!
//! Fatos documentados em PROTOCOL.md do projeto aberto
//! Barba2k2/darmoshark-m3-configurator (MIT), confirmado lá em um M3
//! real, e no driver darmoshark do Wireless-Device-Battery-Monitor.
//! Implementado aqui a partir desses fatos, sem copiar código.
//!
//! Resumo que importa para não errar:
//! - Mouse no cabo: VID:PID 248A:FF12, interface 2, página de uso 0x8C.
//!   Configuração sai no relatório de recurso 0x52 (64 bytes de dados),
//!   escrita silenciosa, leitura de configuração não existe no cabo.
//! - Receptor 2,4 GHz: 248A:FF30, interface 1, página 0x8C.
//!   Comandos de 20 bytes no relatório de recurso 0x51, confirmações no
//!   relatório de entrada 0x54 (54 E4 <status> 00) e a resposta da
//!   leitura fica no próprio relatório de recurso.
//! - Status 2 na confirmação é mouse dormindo, não receptor quebrado.
//! - O buffer de recurso guarda a resposta anterior até a nova chegar:
//!   só vale resposta com o opcode ecoado, e antes de repetir uma
//!   leitura do mesmo opcode é preciso uma leitura de outro opcode no
//!   meio para o eco provar que a resposta é nova.

pub const VID: u16 = 0x248A;
pub const PID_MOUSE: u16 = 0xFF12;
pub const PID_RECEIVER: u16 = 0xFF30;
pub const USAGE_PAGE_CONFIG: u16 = 0x008C;

pub const REPORT_FEATURE_SHORT: u8 = 0x51; // 20 bytes de dados
pub const REPORT_FEATURE_LONG: u8 = 0x52; // 64 bytes de dados
pub const REPORT_INPUT_ACK: u8 = 0x54;

pub const OP_BOND: u8 = 3;
pub const OP_IDENTITY: u8 = 6;
pub const OP_SNAPSHOT: u8 = 7;
pub const OP_PROFILE_SWITCH: u8 = 14;
pub const OP_SET_DPI: u8 = 64;
pub const OP_SET_REPORT_RATE: u8 = 65;
pub const OP_SET_SENSOR: u8 = 66;
pub const OP_SET_DEBOUNCE: u8 = 67;

pub const DPI_MIN: u16 = 50;
pub const DPI_MAX: u16 = 26_000;
pub const DPI_LEVELS: usize = 5;
pub const RATES_HZ: [u16; 3] = [125, 500, 1000];
pub const DEBOUNCE_MAX_MS: u8 = 20;

/// Configuração lida do mouse pelo receptor (opcode 7).
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub profile: u8,
    /// Nível de DPI ativo (0 a 4) no modo em uso.
    pub active_level: usize,
    /// Índice da taxa (0=125, 1=500, 2=1000 Hz) no modo em uso.
    pub rate_index: usize,
    pub dpi: [u16; DPI_LEVELS],
    /// Bits do sensor: [1:0] levantamento, [2] wave, [3] line,
    /// [4] motion, [6] scroll, [7] eSports.
    pub sensor_bits: u8,
    pub enabled_levels: u8,
    pub debounce_ms: u8,
    pub sleep_minutes: u8,
}

impl Snapshot {
    pub fn lift_off_high(&self) -> bool {
        // 1 = baixa, 2 = alta, confirmado no projeto de referência.
        (self.sensor_bits & 0b11) >= 2
    }
    pub fn rate_hz(&self) -> u16 {
        RATES_HZ[self.rate_index.min(2)]
    }
    pub fn active_dpi(&self) -> u16 {
        self.dpi[self.active_level.min(DPI_LEVELS - 1)]
    }
}

/// Decodifica a resposta do opcode 7. `payload` é sem o id do relatório.
pub fn parse_snapshot(payload: &[u8]) -> Option<Snapshot> {
    if payload.len() < 19 || payload[0] != OP_SNAPSHOT {
        return None;
    }
    // Slots: [2] cabo, [3] 2,4 GHz, [4] bluetooth. Nibble baixo é o
    // nível ativo, nibble alto é o índice da taxa. A leitura só existe
    // pelo receptor, então o slot que vale é o do 2,4 GHz.
    let slot = payload[3];
    let mut dpi = [0u16; DPI_LEVELS];
    for (i, value) in dpi.iter_mut().enumerate() {
        *value = u16::from_le_bytes([payload[5 + i * 2], payload[6 + i * 2]]);
    }
    Some(Snapshot {
        profile: payload[1],
        active_level: (slot & 0x0F) as usize,
        rate_index: (slot >> 4) as usize,
        dpi,
        sensor_bits: payload[15],
        enabled_levels: payload[16],
        debounce_ms: payload[17],
        sleep_minutes: payload[18],
    })
}

/// Bateria e firmware da resposta do opcode 6 (sem o id do relatório).
/// Devolve (bateria %, firmware como "2.0.9").
pub fn parse_identity(payload: &[u8]) -> Option<(u8, String)> {
    if payload.len() < 11 || payload[0] != OP_IDENTITY || payload[1] != 1 {
        return None;
    }
    let vid = u16::from_le_bytes([payload[3], payload[4]]);
    let pid = u16::from_le_bytes([payload[5], payload[6]]);
    if vid != VID || pid != PID_MOUSE {
        return None;
    }
    let battery = payload[10];
    if battery > 100 {
        return None;
    }
    let fw = u16::from_le_bytes([payload[7], payload[8]]);
    Some((
        battery,
        format!("{}.{}.{}", fw >> 8, (fw >> 4) & 0xF, fw & 0xF),
    ))
}

/// Resposta do opcode 3: o receptor está ligado ao M3?
pub fn parse_bond_linked(payload: &[u8]) -> bool {
    payload.len() >= 7
        && payload[0] == OP_BOND
        && u16::from_le_bytes([payload[2], payload[3]]) == VID
        && u16::from_le_bytes([payload[4], payload[5]]) == PID_MOUSE
        && payload[6] != 0
}

/// Confirmação do receptor no relatório de entrada 0x54.
/// Devolve o status: 0 enfileirado, 1 pronto, 2 sem ligação, 4 ocupado.
pub fn parse_ack(report: &[u8]) -> Option<u8> {
    if report.len() >= 3 && report[0] == REPORT_INPUT_ACK && report[1] == 0xE4 {
        Some(report[2])
    } else {
        None
    }
}

fn short_payload(opcode: u8) -> [u8; 20] {
    let mut p = [0u8; 20];
    p[0] = opcode;
    p
}

pub fn payload_read(opcode: u8) -> [u8; 20] {
    short_payload(opcode)
}

/// Opcode 64: cinco níveis de DPI e o nível ativo repetido três vezes.
pub fn payload_set_dpi(levels: &[u16; DPI_LEVELS], active: usize) -> [u8; 20] {
    let mut p = short_payload(OP_SET_DPI);
    let active = active.min(DPI_LEVELS - 1) as u8;
    p[1] = active;
    p[2] = active;
    p[3] = active;
    for (i, value) in levels.iter().enumerate() {
        let v = (*value).clamp(DPI_MIN, DPI_MAX).to_le_bytes();
        p[4 + i * 2] = v[0];
        p[5 + i * 2] = v[1];
    }
    p[14] = DPI_LEVELS as u8;
    p
}

/// Opcode 65: índice da taxa repetido duas vezes, resto zero.
pub fn payload_set_rate(rate_index: usize) -> [u8; 20] {
    let mut p = short_payload(OP_SET_REPORT_RATE);
    let idx = rate_index.min(2) as u8;
    p[1] = idx;
    p[2] = idx;
    p
}

/// Opcode 66: levantamento e os cinco interruptores do sensor de uma
/// vez. Trocar só o levantamento exige reenviar os interruptores como
/// estão, senão eles mudam junto. wave/line/motion: 1 liga, 2 desliga.
/// scroll/eSports: 2 liga, 1 desliga. Confirmado um por um contra o
/// byte 15 do snapshot no projeto de referência.
pub fn payload_set_sensor(lift_off_high: bool, sensor_bits: u8) -> [u8; 20] {
    let mut p = short_payload(OP_SET_SENSOR);
    p[1] = if lift_off_high { 2 } else { 1 };
    p[2] = if sensor_bits & (1 << 2) != 0 { 1 } else { 2 }; // wave
    p[3] = if sensor_bits & (1 << 3) != 0 { 1 } else { 2 }; // line
    p[4] = if sensor_bits & (1 << 4) != 0 { 1 } else { 2 }; // motion
    p[6] = if sensor_bits & (1 << 6) != 0 { 2 } else { 1 }; // scroll
    p[7] = if sensor_bits & (1 << 7) != 0 { 2 } else { 1 }; // eSports
    p
}

/// Opcode 67: debounce em milissegundos.
pub fn payload_set_debounce(ms: u8) -> [u8; 20] {
    let mut p = short_payload(OP_SET_DEBOUNCE);
    p[1] = ms.min(DEBOUNCE_MAX_MS);
    p
}

/// Opcode 14: trocar o perfil guardado no mouse.
pub fn payload_profile_switch(index: u8) -> [u8; 20] {
    let mut p = short_payload(OP_PROFILE_SWITCH);
    p[1] = index;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_do_exemplo_real() {
        // Exemplo lido de um M3 firmware 2.0.9r, sem o id 0x51.
        let payload = [
            0x07, 0x00, 0x13, 0x13, 0x03, 0x90, 0x01, 0x20, 0x03, 0x40, 0x06, 0x80, 0x0c, 0xc0,
            0x12, 0x35, 0x05, 0x08, 0x00, 0x00,
        ];
        let s = parse_snapshot(&payload).expect("snapshot válido");
        assert_eq!(s.profile, 0);
        assert_eq!(s.active_level, 3);
        assert_eq!(s.rate_index, 1);
        assert_eq!(s.rate_hz(), 500);
        assert_eq!(s.dpi, [400, 800, 1600, 3200, 4800]);
        assert_eq!(s.enabled_levels, 5);
        assert_eq!(s.debounce_ms, 8);
        assert!(!s.lift_off_high());
    }

    #[test]
    fn identidade_com_bateria() {
        let payload = [
            0x06, 0x01, 0x00, 0x8A, 0x24, 0x12, 0xFF, 0x09, 0x02, 0x00, 76,
        ];
        assert_eq!(parse_identity(&payload), Some((76, "2.0.9".to_string())));
        let mut outro = payload;
        outro[5] = 0x18; // PID do M3S não é o M3
        assert_eq!(parse_identity(&outro), None);
    }

    #[test]
    fn bond_ligado_e_desligado() {
        assert!(parse_bond_linked(&[
            0x03, 0x06, 0x8A, 0x24, 0x12, 0xFF, 0x01
        ]));
        assert!(!parse_bond_linked(&[
            0x03, 0x06, 0x8A, 0x24, 0x12, 0xFF, 0x00
        ]));
    }

    #[test]
    fn pacote_dpi_igual_ao_do_programa_oficial() {
        // Exemplo do PROTOCOL.md: 400/800/1600/3200/4800, ativo no 2.
        let p = payload_set_dpi(&[400, 800, 1600, 3200, 4800], 2);
        assert_eq!(
            &p[..15],
            &[
                0x40, 0x02, 0x02, 0x02, 0x90, 0x01, 0x20, 0x03, 0x40, 0x06, 0x80, 0x0c, 0xc0, 0x12,
                0x05
            ]
        );
    }

    #[test]
    fn pacote_sensor_preserva_interruptores() {
        // Bits do exemplo real: 0x35 = levantamento 1, wave, motion e o
        // bit 5 sem função conhecida. Trocar para alto não pode mexer
        // nos interruptores.
        let p = payload_set_sensor(true, 0x35);
        assert_eq!(p[1], 2); // levantamento alto
        assert_eq!(p[2], 1); // wave ligado continua ligado
        assert_eq!(p[3], 2); // line desligado continua desligado
        assert_eq!(p[4], 1); // motion ligado continua ligado
        assert_eq!(p[6], 1); // scroll desligado
        assert_eq!(p[7], 1); // eSports desligado
    }

    #[test]
    fn quadros_curtos_nao_derrubam() {
        for tamanho in 0..21usize {
            let quadro = vec![0xFFu8; tamanho];
            let _ = parse_snapshot(&quadro);
            let _ = parse_identity(&quadro);
            let _ = parse_bond_linked(&quadro);
            let _ = parse_ack(&quadro);
        }
        assert_eq!(parse_snapshot(&[OP_SNAPSHOT; 18]), None);
        assert_eq!(parse_identity(&[OP_IDENTITY; 10]), None);
        assert!(!parse_bond_linked(&[OP_BOND; 6]));
        assert_eq!(parse_ack(&[REPORT_INPUT_ACK, 0xE4]), None);
    }

    #[test]
    fn confirmacoes_do_receptor() {
        assert_eq!(parse_ack(&[0x54, 0xE4, 0x02, 0x00]), Some(2));
        assert_eq!(parse_ack(&[0x54, 0xE4, 0x01, 0x00]), Some(1));
        assert_eq!(parse_ack(&[0x54, 0x00, 0x00]), None);
    }

    #[test]
    fn limites_exatos_de_cada_leitura() {
        // Um byte a menos que o mínimo não lê; no mínimo exato lê.
        let mut snapshot = [0u8; 19];
        snapshot[0] = OP_SNAPSHOT;
        assert!(parse_snapshot(&snapshot).is_some());
        assert_eq!(parse_snapshot(&snapshot[..18]), None);

        let mut identidade = [0u8; 11];
        identidade[0] = OP_IDENTITY;
        identidade[1] = 1;
        identidade[3..5].copy_from_slice(&VID.to_le_bytes());
        identidade[5..7].copy_from_slice(&PID_MOUSE.to_le_bytes());
        identidade[10] = 100;
        assert_eq!(parse_identity(&identidade).map(|i| i.0), Some(100));
        assert_eq!(parse_identity(&identidade[..10]), None);
        // Bateria acima de 100 e marcador diferente de 1 não valem.
        identidade[10] = 101;
        assert_eq!(parse_identity(&identidade), None);
        identidade[10] = 50;
        identidade[1] = 2;
        assert_eq!(parse_identity(&identidade), None);

        let bond = [OP_BOND, 6, 0x8A, 0x24, 0x12, 0xFF, 1];
        assert!(parse_bond_linked(&bond));
        assert!(!parse_bond_linked(&bond[..6]));
        assert_eq!(parse_ack(&[REPORT_INPUT_ACK, 0xE4, 2]), Some(2));
    }

    #[test]
    fn snapshot_com_nibbles_no_maximo_nao_estoura() {
        // Slot 0xFF: nível 15 e taxa 15 crus, acessores limitados.
        let mut payload = [0xFFu8; 20];
        payload[0] = OP_SNAPSHOT;
        let s = parse_snapshot(&payload).expect("snapshot válido");
        assert_eq!(s.active_level, 15);
        assert_eq!(s.rate_index, 15);
        assert_eq!(s.rate_hz(), 1000);
        assert_eq!(s.active_dpi(), 0xFFFF);
        assert!(s.lift_off_high());
    }

    #[test]
    fn pacotes_limitam_valores_fora_da_faixa() {
        let p = payload_set_dpi(&[0, 49, 50, 26_000, 65_535], 99);
        assert_eq!(&p[1..4], &[4, 4, 4]);
        let niveis: Vec<u16> = (0..DPI_LEVELS)
            .map(|i| u16::from_le_bytes([p[4 + i * 2], p[5 + i * 2]]))
            .collect();
        assert_eq!(niveis, [DPI_MIN, DPI_MIN, 50, DPI_MAX, DPI_MAX]);
        assert_eq!(payload_set_rate(99)[1], 2);
        assert_eq!(payload_set_rate(0)[1], 0);
        assert_eq!(payload_set_debounce(255)[1], DEBOUNCE_MAX_MS);
        assert_eq!(payload_set_debounce(0)[1], 0);
        assert_eq!(payload_profile_switch(3), {
            let mut esperado = [0u8; 20];
            esperado[0] = OP_PROFILE_SWITCH;
            esperado[1] = 3;
            esperado
        });
        assert_eq!(payload_read(OP_BOND)[0], OP_BOND);
        assert!(payload_read(OP_BOND)[1..].iter().all(|&b| b == 0));
    }
}
