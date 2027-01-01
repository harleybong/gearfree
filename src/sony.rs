//! Semana 2, Sony PlayStation: DualSense, DualSense Edge e
//! DualShock 4 v1 e v2. Catalogado, não testado: nenhum aparelho
//! Sony passou por hardware real nesta rodada, e a tela diz isso.
//!
//! Fatos de fonte aberta, sem copiar código de projeto aberto:
//! VID 054C, PIDs 0CE6 DualSense, 0DF2 Edge, 05C4 DualShock 4 v1
//! e 09CC v2. DualSense USB report de entrada 01 de 64 bytes,
//! Bluetooth completo 31 de 78 bytes com CRC32 IEEE de semente A1
//! na entrada, A2 na saída e A3 em feature, campos de entrada
//! deslocados de um byte no Bluetooth. DualShock 4 USB entrada 01
//! de 64 bytes, Bluetooth completo 11 de 78 bytes com CRC, campos
//! deslocados de dois bytes. Modo completo Bluetooth ativa com a
//! leitura de feature report, 0x05 no DualSense e 0x02 no
//! DualShock 4. Saída DualSense USB report 02 no comprimento das
//! capacidades HID e Bluetooth 31 com CRC, gatilhos adaptativos
//! nos modos oficiais 05 desligado, 21 resistência, 25 arma e 26
//! vibração, com limites documentados de posição, força e
//! frequência. Saída DualShock 4 USB report 05 de 32 bytes e
//! Bluetooth 11 com CRC. Headset INZONE já entrou na semana 1 e
//! não duplica aqui.
//!
//! Sem leitura de volta de saída: lightbar e gatilho adaptativo
//! alteram o estado do controle e o Perin não restaura o
//! anterior. Apagar e liberar voltam ao repouso. Vibração de
//! teste é curta, com parada automática garantida na própria
//! thread mesmo se a tela fechar. Firmware só pelo programa
//! oficial PlayStation Accessories.

use std::sync::mpsc::{Receiver, Sender};

pub const VID_SONY: u16 = 0x054c;
pub const PID_DUALSENSE: u16 = 0x0ce6;
pub const PID_DUALSENSE_EDGE: u16 = 0x0df2;
pub const PID_DS4_V1: u16 = 0x05c4;
pub const PID_DS4_V2: u16 = 0x09cc;

/// Página oficial de suporte de acessórios PlayStation, onde o
/// programa PlayStation Accessories atualiza o firmware.
pub const URL_OFICIAL: &str = "https://www.playstation.com/pt-br/support/hardware/accessories/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modelo {
    DualSense,
    DualSenseEdge,
    DualShock4V1,
    DualShock4V2,
}

impl Modelo {
    pub fn nome(self) -> &'static str {
        match self {
            Self::DualSense => "DualSense",
            Self::DualSenseEdge => "DualSense Edge",
            Self::DualShock4V1 => "DualShock 4 v1",
            Self::DualShock4V2 => "DualShock 4 v2",
        }
    }

    pub fn dualsense(self) -> bool {
        matches!(self, Self::DualSense | Self::DualSenseEdge)
    }

    pub fn edge(self) -> bool {
        matches!(self, Self::DualSenseEdge)
    }
}

/// Classificação pura por VID e PID. Outro aparelho Sony, como
/// headset INZONE da semana 1, não vira controle aqui.
pub fn classificar(vid: u16, pid: u16) -> Option<Modelo> {
    if vid != VID_SONY {
        return None;
    }
    match pid {
        PID_DUALSENSE => Some(Modelo::DualSense),
        PID_DUALSENSE_EDGE => Some(Modelo::DualSenseEdge),
        PID_DS4_V1 => Some(Modelo::DualShock4V1),
        PID_DS4_V2 => Some(Modelo::DualShock4V2),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transporte {
    #[default]
    Nenhum,
    Usb,
    Bluetooth,
}

/// Estado da bateria como o report diz, sem percentual
/// inventado em estado de erro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BateriaEstado {
    #[default]
    Desconhecida,
    Descarregando,
    Carregando,
    Completa,
    /// Erro de tensão, temperatura ou carga: sem percentual.
    Erro,
}

// Botões no mapa comum dos modelos, para o teste ao vivo acender
// o mesmo nome no DualSense e no DualShock 4.
pub const BTN_TRIANGULO: u32 = 1 << 0;
pub const BTN_CIRCULO: u32 = 1 << 1;
pub const BTN_CRUZ: u32 = 1 << 2;
pub const BTN_QUADRADO: u32 = 1 << 3;
pub const BTN_L1: u32 = 1 << 4;
pub const BTN_R1: u32 = 1 << 5;
pub const BTN_L2: u32 = 1 << 6;
pub const BTN_R2: u32 = 1 << 7;
pub const BTN_CRIAR: u32 = 1 << 8;
pub const BTN_OPCOES: u32 = 1 << 9;
pub const BTN_L3: u32 = 1 << 10;
pub const BTN_R3: u32 = 1 << 11;
pub const BTN_PS: u32 = 1 << 12;
pub const BTN_TOUCHPAD: u32 = 1 << 13;
pub const BTN_MUDO: u32 = 1 << 14;
pub const BTN_FN_ESQ: u32 = 1 << 15;
pub const BTN_FN_DIR: u32 = 1 << 16;
pub const BTN_PA_ESQ: u32 = 1 << 17;
pub const BTN_PA_DIR: u32 = 1 << 18;

/// Toque no touchpad, espaço do modelo: DualSense 1920x1080,
/// DualShock 4 1920x942.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Toque {
    pub ativo: bool,
    pub x: u16,
    pub y: u16,
}

/// Estado ao vivo lido de um report de entrada completo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadSony {
    pub botoes: u32,
    /// Chapéu direcional: 0 cima até 7 cima-esquerda, 8 neutro.
    pub chapeu: u8,
    pub lx: u8,
    pub ly: u8,
    pub rx: u8,
    pub ry: u8,
    pub l2: u8,
    pub r2: u8,
    pub toque0: Toque,
    pub toque1: Toque,
    pub giroscopio: [i16; 3],
    pub acelerometro: [i16; 3],
}

impl PadSony {
    pub fn pressionado(&self, botao: u32) -> bool {
        self.botoes & botao != 0
    }
}

/// Report de entrada já lido: comandos ao vivo e bateria.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeituraSony {
    pub pad: PadSony,
    pub bateria: Option<u8>,
    pub bateria_estado: BateriaEstado,
    pub carregando: bool,
}

/// CRC32 IEEE, o mesmo de zlib, código próprio. As sementes dos
/// reports Bluetooth Sony entram como primeiro byte do cálculo:
/// A1 entrada, A2 saída, A3 feature.
pub fn crc32(dados: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in dados {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mascara = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mascara);
        }
    }
    !crc
}

/// Confere o CRC dos últimos quatro bytes de um report Bluetooth
/// completo, com a semente do tipo de report.
pub fn crc_confere(semente: u8, report: &[u8]) -> bool {
    if report.len() < 5 {
        return false;
    }
    let (corpo, cauda) = report.split_at(report.len() - 4);
    let esperado = u32::from_le_bytes([cauda[0], cauda[1], cauda[2], cauda[3]]);
    let mut com_semente = Vec::with_capacity(corpo.len() + 1);
    com_semente.push(semente);
    com_semente.extend_from_slice(corpo);
    crc32(&com_semente) == esperado
}

fn toque(dados: &[u8], deslocamento: usize) -> Toque {
    if dados.len() < deslocamento + 4 {
        return Toque::default();
    }
    let b = &dados[deslocamento..deslocamento + 4];
    Toque {
        ativo: b[0] & 0x80 == 0,
        x: b[1] as u16 | ((b[2] as u16 & 0x0f) << 8),
        y: (b[2] as u16 >> 4) | ((b[3] as u16) << 4),
    }
}

fn eixo_i16(dados: &[u8], deslocamento: usize) -> i16 {
    if dados.len() < deslocamento + 2 {
        return 0;
    }
    i16::from_le_bytes([dados[deslocamento], dados[deslocamento + 1]])
}

fn botoes_face_e_ombros(face: u8, ombros: u8, botoes: &mut u32) {
    let mapa = [
        (face, 0x10, BTN_QUADRADO),
        (face, 0x20, BTN_CRUZ),
        (face, 0x40, BTN_CIRCULO),
        (face, 0x80, BTN_TRIANGULO),
        (ombros, 0x01, BTN_L1),
        (ombros, 0x02, BTN_R1),
        (ombros, 0x04, BTN_L2),
        (ombros, 0x08, BTN_R2),
        (ombros, 0x10, BTN_CRIAR),
        (ombros, 0x20, BTN_OPCOES),
        (ombros, 0x40, BTN_L3),
        (ombros, 0x80, BTN_R3),
    ];
    for (byte, bit, botao) in mapa {
        if byte & bit != 0 {
            *botoes |= botao;
        }
    }
}

/// Bateria do DualSense pelo byte 53 do USB, 54 do Bluetooth:
/// nibble baixo nível de 0 a 10, nibble alto estado. Percentual
/// nível vezes 10 mais 5 com teto 100. Estado de erro não mostra
/// percentual. Função pura.
pub fn bateria_dualsense(byte: u8) -> (Option<u8>, BateriaEstado, bool) {
    let nivel = byte & 0x0f;
    let estado = byte >> 4;
    match estado {
        0 => (
            Some((nivel * 10 + 5).min(100)),
            BateriaEstado::Descarregando,
            false,
        ),
        1 => (
            Some((nivel * 10 + 5).min(100)),
            BateriaEstado::Carregando,
            true,
        ),
        2 => (Some(100), BateriaEstado::Completa, false),
        _ => (None, BateriaEstado::Erro, false),
    }
}

/// Bateria do DualShock 4 pelo byte de estado 30 do USB, 32 do
/// Bluetooth: nível nos bits 0 a 3, cabo no bit 4. Nível 11 com
/// cabo é carga completa. Função pura.
pub fn bateria_ds4(byte: u8) -> (Option<u8>, BateriaEstado, bool) {
    let nivel = byte & 0x0f;
    let cabo = byte & 0x10 != 0;
    if cabo && nivel >= 11 {
        (Some(100), BateriaEstado::Completa, false)
    } else if cabo {
        (Some((nivel * 10).min(100)), BateriaEstado::Carregando, true)
    } else {
        (
            Some((nivel * 10).min(100)),
            BateriaEstado::Descarregando,
            false,
        )
    }
}

/// Lê o report de entrada do DualSense ou do Edge. USB report 01
/// de 64 bytes; Bluetooth completo 31 de 78 bytes com CRC de
/// semente A1 e campos deslocados de um byte. Report simples
/// Bluetooth 01 não traz bateria nem sensores e não entra aqui:
/// o modo completo ativa pela leitura de feature 0x05.
pub fn ler_dualsense(dados: &[u8]) -> Option<LeituraSony> {
    let base = match (dados.first(), dados.len()) {
        (Some(0x01), 64..) => 0usize,
        (Some(0x31), 78) => {
            if !crc_confere(0xA1, dados) {
                return None;
            }
            1
        }
        _ => return None,
    };
    let mut botoes = 0u32;
    botoes_face_e_ombros(dados[base + 8], dados[base + 9], &mut botoes);
    let extras = dados[base + 10];
    if extras & 0x01 != 0 {
        botoes |= BTN_PS;
    }
    if extras & 0x02 != 0 {
        botoes |= BTN_TOUCHPAD;
    }
    if extras & 0x04 != 0 {
        botoes |= BTN_MUDO;
    }
    // Edge: Fn e pás nos bits 4 a 7 do mesmo byte.
    if extras & 0x10 != 0 {
        botoes |= BTN_FN_ESQ;
    }
    if extras & 0x20 != 0 {
        botoes |= BTN_FN_DIR;
    }
    if extras & 0x40 != 0 {
        botoes |= BTN_PA_ESQ;
    }
    if extras & 0x80 != 0 {
        botoes |= BTN_PA_DIR;
    }
    let (bateria, bateria_estado, carregando) = bateria_dualsense(dados[base + 53]);
    Some(LeituraSony {
        pad: PadSony {
            botoes,
            chapeu: dados[base + 8] & 0x0f,
            lx: dados[base + 1],
            ly: dados[base + 2],
            rx: dados[base + 3],
            ry: dados[base + 4],
            l2: dados[base + 5],
            r2: dados[base + 6],
            toque0: toque(dados, base + 33),
            toque1: toque(dados, base + 37),
            giroscopio: [
                eixo_i16(dados, base + 16),
                eixo_i16(dados, base + 18),
                eixo_i16(dados, base + 20),
            ],
            acelerometro: [
                eixo_i16(dados, base + 22),
                eixo_i16(dados, base + 24),
                eixo_i16(dados, base + 26),
            ],
        },
        bateria,
        bateria_estado,
        carregando,
    })
}

/// Lê o report de entrada do DualShock 4 v1 ou v2. USB report 01
/// de 64 bytes; Bluetooth completo 11 de 78 bytes com CRC de
/// semente A1 e campos deslocados de dois bytes. O modo completo
/// Bluetooth ativa pela leitura de feature 0x02.
pub fn ler_ds4(dados: &[u8]) -> Option<LeituraSony> {
    let base = match (dados.first(), dados.len()) {
        (Some(0x01), 64..) => 0usize,
        (Some(0x11), 78) => {
            if !crc_confere(0xA1, dados) {
                return None;
            }
            2
        }
        _ => return None,
    };
    let mut botoes = 0u32;
    botoes_face_e_ombros(dados[base + 5], dados[base + 6], &mut botoes);
    let extras = dados[base + 7];
    if extras & 0x01 != 0 {
        botoes |= BTN_PS;
    }
    if extras & 0x02 != 0 {
        botoes |= BTN_TOUCHPAD;
    }
    let (bateria, bateria_estado, carregando) = bateria_ds4(dados[base + 30]);
    Some(LeituraSony {
        pad: PadSony {
            botoes,
            chapeu: dados[base + 5] & 0x0f,
            lx: dados[base + 1],
            ly: dados[base + 2],
            rx: dados[base + 3],
            ry: dados[base + 4],
            l2: dados[base + 8],
            r2: dados[base + 9],
            toque0: toque(dados, base + 35),
            toque1: toque(dados, base + 39),
            giroscopio: [
                eixo_i16(dados, base + 13),
                eixo_i16(dados, base + 15),
                eixo_i16(dados, base + 17),
            ],
            acelerometro: [
                eixo_i16(dados, base + 19),
                eixo_i16(dados, base + 21),
                eixo_i16(dados, base + 23),
            ],
        },
        bateria,
        bateria_estado,
        carregando,
    })
}

/// Preset de gatilho adaptativo do DualSense e do Edge, só nos
/// modos oficiais. Os valores ficam dentro dos limites
/// documentados: posição de 0 a 9, força de 0 a 8, arma começando
/// entre 2 e 7 e terminando até 8, frequência de vibração até
/// 255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EfeitoGatilho {
    #[default]
    Liberado,
    /// Modo 21: resistência constante da posição até o fim.
    Resistencia { posicao: u8, forca: u8 },
    /// Modo 25: curso macio e clique firme entre início e fim.
    Arma { inicio: u8, fim: u8, forca: u8 },
    /// Modo 26: vibração do gatilho a partir da posição.
    Vibracao {
        posicao: u8,
        forca: u8,
        frequencia: u8,
    },
}

impl EfeitoGatilho {
    /// Bloco de 11 bytes de um gatilho: modo, zonas ativas em 10
    /// bits, força de 3 bits por zona e frequência no byte 9.
    /// Função pura, valores cortados nos limites documentados.
    pub fn bloco(self) -> [u8; 11] {
        let mut bloco = [0u8; 11];
        let zonas = |bloco: &mut [u8; 11], de: u8, ate: u8, forca: u8| {
            let forca = forca.min(8);
            if forca == 0 {
                return;
            }
            let valor = (forca - 1) as u32 & 0x07;
            let mut ativas = 0u16;
            let mut forcas = 0u32;
            for zona in de.min(9)..=ate.min(9) {
                ativas |= 1u16 << zona;
                forcas |= valor << (3 * zona);
            }
            bloco[1..3].copy_from_slice(&ativas.to_le_bytes());
            bloco[3..7].copy_from_slice(&forcas.to_le_bytes());
        };
        match self {
            Self::Liberado => {
                bloco[0] = 0x05;
            }
            Self::Resistencia { posicao, forca } => {
                bloco[0] = 0x21;
                zonas(&mut bloco, posicao, 9, forca);
            }
            Self::Arma { inicio, fim, forca } => {
                bloco[0] = 0x25;
                let inicio = inicio.clamp(2, 7);
                let fim = fim.clamp(inicio + 1, 8);
                zonas(&mut bloco, inicio, fim, forca);
            }
            Self::Vibracao {
                posicao,
                forca,
                frequencia,
            } => {
                bloco[0] = 0x26;
                zonas(&mut bloco, posicao, 9, forca);
                bloco[9] = frequencia;
            }
        }
        bloco
    }
}

/// Estado de saída guardado na thread, para um comando não apagar
/// o outro: lightbar não zera motor, gatilho não apaga lightbar.
/// Sem leitura de volta, este é o estado que o Perin pediu, e a
/// tela diz isso.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaidaSony {
    pub motor_fraco: u8,
    pub motor_forte: u8,
    pub lightbar: Option<[u8; 3]>,
    pub gatilho_esq: EfeitoGatilho,
    pub gatilho_dir: EfeitoGatilho,
}

/// Report de saída DualSense USB 02 no comprimento das
/// capacidades HID do aparelho, com reserva de 48 bytes quando a
/// capacidade não é conhecida. valid_flag0 no byte 1, valid_flag1
/// no byte 2, motores 3 e 4, gatilho direito no bloco 11 a 21,
/// esquerdo 22 a 32, lightbar 45 a 47. Função pura.
pub fn saida_dualsense_usb(saida: &SaidaSony, comprimento: usize) -> Vec<u8> {
    let comprimento = comprimento.clamp(48, 256);
    let mut report = vec![0u8; comprimento];
    report[0] = 0x02;
    montar_comum_dualsense(&mut report[1..], saida);
    report
}

/// Report de saída DualSense Bluetooth 31 de 78 bytes: byte 1 de
/// sequência, byte 2 com a marca 0x10, corpo comum a partir do
/// byte 3 e CRC de semente A2 nos últimos quatro bytes.
pub fn saida_dualsense_bluetooth(saida: &SaidaSony, sequencia: u8) -> [u8; 78] {
    let mut report = [0u8; 78];
    report[0] = 0x31;
    report[1] = (sequencia & 0x0f) << 4;
    report[2] = 0x10;
    montar_comum_dualsense(&mut report[3..74], saida);
    let mut com_semente = Vec::with_capacity(75);
    com_semente.push(0xA2);
    com_semente.extend_from_slice(&report[..74]);
    report[74..].copy_from_slice(&crc32(&com_semente).to_le_bytes());
    report
}

fn montar_comum_dualsense(comum: &mut [u8], saida: &SaidaSony) {
    // valid_flag0: motor compatível, gatilho direito e esquerdo.
    comum[0] = 0x01 | 0x04 | 0x08;
    comum[2] = saida.motor_fraco;
    comum[3] = saida.motor_forte;
    comum[10..21].copy_from_slice(&saida.gatilho_dir.bloco());
    comum[21..32].copy_from_slice(&saida.gatilho_esq.bloco());
    if let Some([r, g, b]) = saida.lightbar {
        // valid_flag1 bit 2: lightbar.
        comum[1] |= 0x04;
        comum[44] = r;
        comum[45] = g;
        comum[46] = b;
    }
}

/// Report de saída DualShock 4 USB 05 de 32 bytes: valid_flag0 no
/// byte 1, motores 4 e 5, lightbar 6 a 8.
pub fn saida_ds4_usb(saida: &SaidaSony) -> [u8; 32] {
    let mut report = [0u8; 32];
    report[0] = 0x05;
    montar_comum_ds4(&mut report[1..], saida);
    report
}

/// Report de saída DualShock 4 Bluetooth 11 de 78 bytes: byte 1
/// com 0xC0, corpo comum deslocado de dois bytes a partir do byte
/// 3 e CRC de semente A2 nos últimos quatro bytes.
pub fn saida_ds4_bluetooth(saida: &SaidaSony) -> [u8; 78] {
    let mut report = [0u8; 78];
    report[0] = 0x11;
    report[1] = 0xC0;
    montar_comum_ds4(&mut report[3..74], saida);
    let mut com_semente = Vec::with_capacity(75);
    com_semente.push(0xA2);
    com_semente.extend_from_slice(&report[..74]);
    report[74..].copy_from_slice(&crc32(&com_semente).to_le_bytes());
    report
}

fn montar_comum_ds4(comum: &mut [u8], saida: &SaidaSony) {
    // valid_flag0: motores e, quando pedida, lightbar.
    comum[0] = 0x01;
    comum[3] = saida.motor_fraco;
    comum[4] = saida.motor_forte;
    if let Some([r, g, b]) = saida.lightbar {
        comum[0] |= 0x02;
        comum[5] = r;
        comum[6] = g;
        comum[7] = b;
    }
}

/// Comprimento do report de saída pelo descritor HID do
/// aparelho, respeitando as capacidades declaradas: soma
/// tamanho vezes quantidade de cada item Output do report
/// pedido, mais o byte do identificador. Sem declaração
/// legível devolve None e quem chama usa a reserva dita no
/// diagnóstico. Itens curtos HID: prefixo com tamanho nos
/// dois bits baixos, tipo nos dois seguintes e etiqueta nos
/// quatro altos. Report Size é etiqueta global 7, Report
/// Count 9, Report ID 8, Output é item principal 9.
pub fn comprimento_saida_descritor(descritor: &[u8], report_id: u8) -> Option<usize> {
    let mut tamanho_bits: u32 = 0;
    let mut quantidade: u32 = 0;
    let mut id_atual: u8 = 0;
    let mut bits: u32 = 0;
    let mut i = 0usize;
    while i < descritor.len() {
        let prefixo = descritor[i];
        i += 1;
        if prefixo == 0xfe {
            // Item longo: tamanho e etiqueta, pula o conteúdo.
            if i + 1 >= descritor.len() {
                break;
            }
            let n = descritor[i] as usize;
            i += 2 + n;
            continue;
        }
        let n = match prefixo & 0x03 {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 4,
        };
        if i + n > descritor.len() {
            break;
        }
        let mut valor: u32 = 0;
        for (j, byte) in descritor[i..i + n].iter().enumerate() {
            valor |= (*byte as u32) << (8 * j);
        }
        i += n;
        let tipo = (prefixo >> 2) & 0x03;
        let etiqueta = prefixo >> 4;
        match (tipo, etiqueta) {
            // Global: Report Size, Report ID, Report Count.
            (1, 7) => tamanho_bits = valor,
            (1, 8) => id_atual = valor as u8,
            (1, 9) => quantidade = valor,
            // Principal Output do report pedido.
            (0, 9) if id_atual == report_id => {
                bits = bits.saturating_add(tamanho_bits.saturating_mul(quantidade));
            }
            _ => {}
        }
    }
    if bits == 0 {
        None
    } else {
        Some(1 + bits.div_ceil(8) as usize)
    }
}

/// Estado do aparelho Sony para a interface. Um aparelho aparece
/// por vez, o primeiro conectado; outros enumerados são só
/// contados. Diagnóstico sem número de série e sem caminho HID.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SonyState {
    pub connected: bool,
    pub modelo: Option<Modelo>,
    pub transporte: Transporte,
    pub produto: String,
    pub bateria: Option<u8>,
    pub bateria_estado: BateriaEstado,
    pub carregando: bool,
    pub pad: Option<PadSony>,
    pub lightbar: Option<[u8; 3]>,
    pub gatilho: EfeitoGatilho,
    pub outros_enumerados: usize,
    pub last_read_secs: u64,
    pub rumble_active: bool,
    /// Aviso da última escrita, com sequência para mostrar uma
    /// vez só, como nos outros aparelhos.
    pub aviso: Option<(u64, bool, &'static str, String)>,
    pub diagnostic: String,
}

pub enum Command {
    Refresh,
    /// Página Sony visível: leitura no ritmo do botão.
    SetFast(bool),
    /// Vibração curta de teste, parada automática na thread.
    RumbleStart,
    RumbleStop,
    /// Cor da lightbar, ou apagar com None.
    Lightbar(Option<[u8; 3]>),
    /// Preset de gatilho adaptativo nos dois gatilhos, DualSense
    /// e Edge. Liberado volta ao repouso.
    Gatilho(EfeitoGatilho),
}

#[cfg(not(windows))]
pub fn spawn() -> (Sender<Command>, Receiver<SonyState>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<SonyState>();
    std::thread::spawn(move || {
        let estado = SonyState {
            diagnostic: "sony: leitura só no Windows nesta fase".into(),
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
pub fn spawn() -> (Sender<Command>, Receiver<SonyState>) {
    win::spawn()
}

#[cfg(windows)]
mod win {
    use super::*;
    use hidapi::{BusType, HidApi, HidDevice};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn agora_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    struct Colecao {
        caminho: String,
        modelo: Modelo,
        produto: String,
        barramento: BusType,
        uso_pagina: u16,
        uso: u16,
    }

    struct Thread {
        api: Option<HidApi>,
        aparelho: Option<HidDevice>,
        caminho_aberto: String,
        modelo: Option<Modelo>,
        transporte: Transporte,
        produto: String,
        outros: usize,
        saida: SaidaSony,
        sequencia_saida: u8,
        comprimento_saida: usize,
        parar_vibracao_em: Option<Instant>,
        aviso_seq: u64,
        estado: SonyState,
    }

    impl Thread {
        fn avisar(&mut self, ok: bool, chave: &'static str, detalhe: String) {
            self.aviso_seq += 1;
            self.estado.aviso = Some((self.aviso_seq, ok, chave, detalhe));
        }

        fn avisar_erro(&mut self, erro: String) {
            self.avisar(
                false,
                "Não consegui enviar o comando ao controle Sony: {}",
                erro,
            );
        }

        fn enumerar(&mut self) -> Vec<Colecao> {
            crate::sonda::registrar_enumeracao();
            if self.api.is_none() {
                self.api = HidApi::new().ok();
            }
            let Some(api) = self.api.as_mut() else {
                return Vec::new();
            };
            if api.refresh_devices().is_err() {
                self.api = HidApi::new().ok();
                let Some(api) = self.api.as_mut() else {
                    return Vec::new();
                };
                let _ = api.refresh_devices();
            }
            let Some(api) = self.api.as_ref() else {
                return Vec::new();
            };
            api.device_list()
                .filter_map(|d| {
                    let modelo = classificar(d.vendor_id(), d.product_id())?;
                    Some(Colecao {
                        caminho: d.path().to_string_lossy().into_owned(),
                        modelo,
                        produto: d.product_string().unwrap_or("").to_string(),
                        barramento: d.bus_type(),
                        uso_pagina: d.usage_page(),
                        uso: d.usage(),
                    })
                })
                .collect()
        }

        /// Sonda de presença: escolhe a coleção gamepad do
        /// primeiro aparelho, abre quando troca e ativa o modo
        /// completo Bluetooth pela leitura de feature. Outros
        /// aparelhos enumerados são só contados.
        fn sondar(&mut self) {
            let colecoes = self.enumerar();
            let mut aparelhos: Vec<String> = Vec::new();
            for colecao in &colecoes {
                let chave = format!("{:?}", colecao.modelo);
                if !aparelhos.contains(&chave) {
                    aparelhos.push(chave);
                }
            }
            // Coleção gamepad página 1 uso 5 primeiro; sem ela,
            // a primeira coleção do aparelho.
            let escolhida = colecoes
                .iter()
                .find(|c| c.uso_pagina == 1 && c.uso == 5)
                .or_else(|| colecoes.first());
            let Some(escolhida) = escolhida else {
                self.aparelho = None;
                self.caminho_aberto.clear();
                self.modelo = None;
                self.transporte = Transporte::Nenhum;
                self.outros = 0;
                self.estado = SonyState {
                    diagnostic: "sony: nenhum DualSense, Edge ou DualShock 4 enumerado; catalogado, não testado".into(),
                    ..Default::default()
                };
                return;
            };
            self.outros = aparelhos.len().saturating_sub(1);
            self.modelo = Some(escolhida.modelo);
            self.produto = escolhida.produto.clone();
            self.transporte = match escolhida.barramento {
                BusType::Usb => Transporte::Usb,
                BusType::Bluetooth => Transporte::Bluetooth,
                _ => Transporte::Usb,
            };
            if self.caminho_aberto == escolhida.caminho && self.aparelho.is_some() {
                return;
            }
            self.aparelho = None;
            self.caminho_aberto = escolhida.caminho.clone();
            let Some(api) = self.api.as_ref() else {
                return;
            };
            let caminho = std::ffi::CString::new(escolhida.caminho.clone()).unwrap_or_default();
            match api.open_path(&caminho) {
                Ok(aparelho) => {
                    // Modo completo Bluetooth: leitura de feature
                    // report, 0x05 no DualSense e 0x02 no
                    // DualShock 4. Sem ela o Bluetooth fica no
                    // report simples, sem bateria nem sensores.
                    if self.transporte == Transporte::Bluetooth {
                        let feature = if escolhida.modelo.dualsense() {
                            0x05
                        } else {
                            0x02
                        };
                        let mut buf = [0u8; 64];
                        buf[0] = feature;
                        let _ = aparelho.get_feature_report(&mut buf);
                    }
                    // Comprimento de saída pelas capacidades
                    // HID declaradas no descritor do aparelho;
                    // sem declaração legível, reserva de 48
                    // bytes dita no diagnóstico.
                    let mut descritor = [0u8; 4096];
                    let comprimento = aparelho
                        .get_report_descriptor(&mut descritor)
                        .ok()
                        .and_then(|n| comprimento_saida_descritor(&descritor[..n], 0x02));
                    let (comprimento, fonte_comprimento) = match comprimento {
                        Some(c) if (48..=256).contains(&c) => (c, "capacidades HID do descritor"),
                        _ => (48, "reserva de 48 bytes, descritor sem saída legível"),
                    };
                    self.comprimento_saida = comprimento;
                    self.aparelho = Some(aparelho);
                    self.estado.connected = true;
                    self.estado.modelo = self.modelo;
                    self.estado.transporte = self.transporte;
                    self.estado.produto = self.produto.clone();
                    self.estado.outros_enumerados = self.outros;
                    self.estado.diagnostic = format!(
                        "sony: {} enumerado por {:?}, coleção gamepad aberta; saída USB {} bytes por {}; catalogado, não testado; outros enumerados {}",
                        escolhida.modelo.nome(),
                        self.transporte,
                        self.comprimento_saida,
                        fonte_comprimento,
                        self.outros
                    );
                }
                Err(erro) => {
                    self.estado = SonyState {
                        diagnostic: format!(
                            "sony: {} enumerado, mas a coleção não abriu: {erro}; catalogado, não testado",
                            escolhida.modelo.nome()
                        ),
                        ..Default::default()
                    };
                }
            }
        }

        fn ler_reports(&mut self) {
            let Some(aparelho) = self.aparelho.as_ref() else {
                return;
            };
            let mut buf = [0u8; 78];
            // Drena o que houver sem bloquear, ficando com o
            // report completo mais novo.
            for _ in 0..32 {
                match aparelho.read_timeout(&mut buf, 0) {
                    Ok(n) if n > 0 => {
                        let dados = &buf[..n.min(buf.len())];
                        let leitura = match self.modelo {
                            Some(modelo) if modelo.dualsense() => ler_dualsense(dados),
                            Some(_) => ler_ds4(dados),
                            None => None,
                        };
                        if let Some(leitura) = leitura {
                            self.estado.connected = true;
                            self.estado.pad = Some(leitura.pad);
                            if leitura.bateria.is_some()
                                || leitura.bateria_estado == BateriaEstado::Erro
                            {
                                self.estado.bateria = leitura.bateria;
                                self.estado.bateria_estado = leitura.bateria_estado;
                                self.estado.carregando = leitura.carregando;
                                self.estado.last_read_secs = agora_secs();
                            }
                        }
                    }
                    _ => break,
                }
            }
        }

        fn enviar_saida(&mut self) -> Result<(), String> {
            let Some(aparelho) = self.aparelho.as_ref() else {
                return Err("nenhum aparelho Sony aberto".into());
            };
            let Some(modelo) = self.modelo else {
                return Err("nenhum aparelho Sony aberto".into());
            };
            self.sequencia_saida = self.sequencia_saida.wrapping_add(1);
            let resultado = match (modelo.dualsense(), self.transporte) {
                (true, Transporte::Bluetooth) => aparelho.write(&saida_dualsense_bluetooth(
                    &self.saida,
                    self.sequencia_saida,
                )),
                (true, _) => {
                    aparelho.write(&saida_dualsense_usb(&self.saida, self.comprimento_saida))
                }
                (false, Transporte::Bluetooth) => aparelho.write(&saida_ds4_bluetooth(&self.saida)),
                (false, _) => aparelho.write(&saida_ds4_usb(&self.saida)),
            };
            resultado.map(|_| ()).map_err(|e| e.to_string())
        }

        fn comando(&mut self, comando: Command) {
            match comando {
                Command::Refresh => self.sondar(),
                Command::SetFast(_) => {}
                Command::RumbleStart => {
                    self.saida.motor_fraco = 180;
                    self.saida.motor_forte = 220;
                    match self.enviar_saida() {
                        Ok(()) => {
                            self.estado.rumble_active = true;
                            // Parada automática garantida aqui na
                            // thread, mesmo se a tela fechar.
                            self.parar_vibracao_em =
                                Some(Instant::now() + Duration::from_millis(600));
                        }
                        Err(erro) => self.avisar_erro(erro),
                    }
                }
                Command::RumbleStop => self.parar_vibracao(),
                Command::Lightbar(cor) => {
                    self.saida.lightbar = cor;
                    match self.enviar_saida() {
                        Ok(()) => {
                            self.estado.lightbar = cor;
                            self.avisar(
                                true,
                                if cor.is_some() {
                                    "lightbar alterada sem leitura de volta"
                                } else {
                                    "lightbar apagada"
                                },
                                String::new(),
                            );
                        }
                        Err(erro) => self.avisar_erro(erro),
                    }
                }
                Command::Gatilho(efeito) => {
                    self.saida.gatilho_esq = efeito;
                    self.saida.gatilho_dir = efeito;
                    match self.enviar_saida() {
                        Ok(()) => {
                            self.estado.gatilho = efeito;
                            self.avisar(
                                true,
                                if efeito == EfeitoGatilho::Liberado {
                                    "gatilhos liberados"
                                } else {
                                    "gatilho adaptativo alterado sem leitura de volta"
                                },
                                String::new(),
                            );
                        }
                        Err(erro) => self.avisar_erro(erro),
                    }
                }
            }
        }

        fn parar_vibracao(&mut self) {
            self.parar_vibracao_em = None;
            if self.saida.motor_fraco != 0 || self.saida.motor_forte != 0 {
                self.saida.motor_fraco = 0;
                self.saida.motor_forte = 0;
                let _ = self.enviar_saida();
            }
            self.estado.rumble_active = false;
        }
    }

    pub fn spawn() -> (Sender<Command>, Receiver<SonyState>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
        let (rep_tx, rep_rx) = std::sync::mpsc::channel::<SonyState>();
        std::thread::spawn(move || {
            // Sonda escalonada em relação às outras threads.
            std::thread::sleep(crate::sonda::deslocamento_inicial(6));
            let mut thread = Thread {
                api: None,
                aparelho: None,
                caminho_aberto: String::new(),
                modelo: None,
                transporte: Transporte::Nenhum,
                produto: String::new(),
                outros: 0,
                saida: SaidaSony::default(),
                sequencia_saida: 0,
                comprimento_saida: 48,
                parar_vibracao_em: None,
                aviso_seq: 0,
                estado: SonyState::default(),
            };
            thread.sondar();
            let mut enviado: Option<SonyState> = None;
            let mut rapido = false;
            let mut ausencias = 0u32;
            let mut proxima_sonda = Instant::now();
            loop {
                let espera = if rapido {
                    Duration::from_millis(8)
                } else {
                    Duration::from_millis(120)
                };
                match cmd_rx.recv_timeout(espera) {
                    Ok(Command::SetFast(v)) => rapido = v,
                    Ok(comando) => thread.comando(comando),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        thread.parar_vibracao();
                        return;
                    }
                }
                if let Some(prazo) = thread.parar_vibracao_em {
                    if Instant::now() >= prazo {
                        thread.parar_vibracao();
                    }
                }
                if Instant::now() >= proxima_sonda {
                    let presente = thread.modelo.is_some();
                    if presente {
                        ausencias = 0;
                    } else {
                        ausencias = ausencias.saturating_add(1);
                    }
                    thread.sondar();
                    // Presente e página visível sonda a cada 2 s;
                    // ausente ou escondido recua até 16 s. A
                    // leitura de reports não enumera.
                    let intervalo = crate::sonda::intervalo_sonda(
                        2000,
                        thread.modelo.is_some(),
                        rapido,
                        ausencias,
                        16000,
                    );
                    proxima_sonda = Instant::now() + Duration::from_millis(intervalo);
                }
                thread.ler_reports();
                if enviado.as_ref() != Some(&thread.estado) {
                    if rep_tx.send(thread.estado.clone()).is_err() {
                        thread.parar_vibracao();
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

    fn fechar_crc(semente: u8, report: &mut [u8]) {
        let fim = report.len() - 4;
        let mut com_semente = vec![semente];
        com_semente.extend_from_slice(&report[..fim]);
        report[fim..].copy_from_slice(&crc32(&com_semente).to_le_bytes());
    }

    #[test]
    fn classificacao_so_controles_sony() {
        assert_eq!(
            classificar(VID_SONY, PID_DUALSENSE),
            Some(Modelo::DualSense)
        );
        assert_eq!(
            classificar(VID_SONY, PID_DUALSENSE_EDGE),
            Some(Modelo::DualSenseEdge)
        );
        assert_eq!(
            classificar(VID_SONY, PID_DS4_V1),
            Some(Modelo::DualShock4V1)
        );
        assert_eq!(
            classificar(VID_SONY, PID_DS4_V2),
            Some(Modelo::DualShock4V2)
        );
        assert_eq!(classificar(VID_SONY, 0x0dfd), None);
        assert_eq!(classificar(0x2dc8, PID_DUALSENSE), None);
    }

    #[test]
    fn crc32_vetor_conhecido() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn dualsense_usb_botoes_bateria_e_toque_inativo() {
        let mut dados = [0u8; 64];
        dados[0] = 0x01;
        dados[1] = 128;
        dados[5] = 200;
        dados[8] = 0x08 | 0x40;
        dados[9] = 0x01 | 0x10;
        dados[10] = 0x01 | 0x10 | 0x80;
        dados[33] = 0x80;
        dados[53] = 0x17;
        let leitura = ler_dualsense(&dados).expect("report válido");
        assert!(leitura.pad.pressionado(BTN_CIRCULO));
        assert!(leitura.pad.pressionado(BTN_L1));
        assert!(leitura.pad.pressionado(BTN_CRIAR));
        assert!(leitura.pad.pressionado(BTN_PS));
        assert!(leitura.pad.pressionado(BTN_FN_ESQ));
        assert!(leitura.pad.pressionado(BTN_PA_DIR));
        assert_eq!(leitura.pad.chapeu, 8);
        assert_eq!(leitura.pad.l2, 200);
        assert!(!leitura.pad.toque0.ativo);
        assert_eq!(leitura.bateria, Some(75));
        assert_eq!(leitura.bateria_estado, BateriaEstado::Carregando);
        assert!(leitura.carregando);
    }

    #[test]
    fn dualsense_bluetooth_crc_valido_e_invalido() {
        let mut dados = [0u8; 78];
        dados[0] = 0x31;
        dados[2] = 128;
        dados[54] = 0x0a;
        fechar_crc(0xA1, &mut dados);
        let leitura = ler_dualsense(&dados).expect("crc válido");
        assert_eq!(leitura.bateria, Some(100));
        dados[2] = 129;
        assert_eq!(ler_dualsense(&dados), None);
    }

    #[test]
    fn bateria_em_erro_sem_percentual() {
        assert_eq!(bateria_dualsense(0xA5), (None, BateriaEstado::Erro, false));
        assert_eq!(bateria_dualsense(0xF5), (None, BateriaEstado::Erro, false));
        assert_eq!(
            bateria_dualsense(0x20),
            (Some(100), BateriaEstado::Completa, false)
        );
        assert_eq!(
            bateria_ds4(0x1b),
            (Some(100), BateriaEstado::Completa, false)
        );
        assert_eq!(
            bateria_ds4(0x15),
            (Some(50), BateriaEstado::Carregando, true)
        );
        assert_eq!(
            bateria_ds4(0x05),
            (Some(50), BateriaEstado::Descarregando, false)
        );
    }

    #[test]
    fn ds4_usb_e_bluetooth() {
        let mut dados = [0u8; 64];
        dados[0] = 0x01;
        dados[5] = 0x08 | 0x20;
        dados[6] = 0x02;
        dados[7] = 0x02;
        dados[30] = 0x06;
        dados[35] = 0x01;
        dados[36] = 0x7F;
        dados[37] = 0xE7;
        dados[38] = 0x3A;
        let leitura = ler_ds4(&dados).expect("report válido");
        assert!(leitura.pad.pressionado(BTN_CRUZ));
        assert!(leitura.pad.pressionado(BTN_R1));
        assert!(leitura.pad.pressionado(BTN_TOUCHPAD));
        assert_eq!(leitura.bateria, Some(60));
        assert!(leitura.pad.toque0.ativo);
        assert_eq!(leitura.pad.toque0.x, 1919);
        assert_eq!(leitura.pad.toque0.y, 942);

        let mut bt = [0u8; 78];
        bt[0] = 0x11;
        bt[32] = 0x19;
        fechar_crc(0xA1, &mut bt);
        let leitura = ler_ds4(&bt).expect("crc válido");
        assert_eq!(leitura.bateria, Some(90));
        assert!(leitura.carregando);
        bt[32] = 0x18;
        assert_eq!(ler_ds4(&bt), None);
    }

    #[test]
    fn saida_dualsense_e_ds4_com_crc() {
        let saida = SaidaSony {
            motor_fraco: 10,
            motor_forte: 20,
            lightbar: Some([1, 2, 3]),
            gatilho_esq: EfeitoGatilho::Resistencia {
                posicao: 2,
                forca: 6,
            },
            gatilho_dir: EfeitoGatilho::Liberado,
        };
        let usb = saida_dualsense_usb(&saida, 48);
        assert_eq!(usb.len(), 48);
        assert_eq!(usb[0], 0x02);
        assert_eq!(usb[3], 10);
        assert_eq!(usb[4], 20);
        assert_eq!(usb[11], 0x05);
        assert_eq!(usb[22], 0x21);
        assert_eq!(&usb[45..48], &[1, 2, 3]);
        let bt = saida_dualsense_bluetooth(&saida, 3);
        assert_eq!(bt[0], 0x31);
        assert_eq!(bt[1], 0x30);
        assert_eq!(bt[2], 0x10);
        assert!(crc_confere(0xA2, &bt));

        let usb = saida_ds4_usb(&saida);
        assert_eq!(usb[0], 0x05);
        assert_eq!(usb[4], 10);
        assert_eq!(usb[5], 20);
        assert_eq!(&usb[6..9], &[1, 2, 3]);
        let bt = saida_ds4_bluetooth(&saida);
        assert_eq!(bt[0], 0x11);
        assert_eq!(bt[1], 0xC0);
        assert_eq!(&bt[8..11], &[1, 2, 3]);
        assert!(crc_confere(0xA2, &bt));
    }

    #[test]
    fn gatilho_nos_limites_documentados() {
        let bloco = EfeitoGatilho::Arma {
            inicio: 0,
            fim: 99,
            forca: 99,
        }
        .bloco();
        assert_eq!(bloco[0], 0x25);
        let ativas = u16::from_le_bytes([bloco[1], bloco[2]]);
        assert_eq!(ativas, 0b1_1111_1100);
        let bloco = EfeitoGatilho::Vibracao {
            posicao: 3,
            forca: 5,
            frequencia: 30,
        }
        .bloco();
        assert_eq!(bloco[0], 0x26);
        assert_eq!(bloco[9], 30);
        assert_eq!(EfeitoGatilho::Liberado.bloco()[0], 0x05);
    }

    #[test]
    fn comprimento_saida_pelo_descritor() {
        // Report ID 2, Report Size 8, Report Count 47, Output.
        let descritor = [0x85, 0x02, 0x75, 0x08, 0x95, 0x2f, 0x91, 0x02];
        assert_eq!(comprimento_saida_descritor(&descritor, 0x02), Some(48));
        assert_eq!(comprimento_saida_descritor(&descritor, 0x05), None);
        // Dois campos somam: 8x10 mais 1x16 bits, mais o ID.
        let descritor = [
            0x85, 0x02, 0x75, 0x08, 0x95, 0x0a, 0x91, 0x02, 0x75, 0x01, 0x95, 0x10, 0x91, 0x02,
        ];
        assert_eq!(comprimento_saida_descritor(&descritor, 0x02), Some(13));
        assert_eq!(comprimento_saida_descritor(&[], 0x02), None);
        assert_eq!(comprimento_saida_descritor(&[0x85], 0x02), None);
    }
}
