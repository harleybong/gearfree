//! Semana 1 de marcas: headsets USB genéricos e Logitech
//! completa, catalogado e não testado em aparelho real.
//!
//! O que esta camada faz, sem fingir o resto:
//! - Reconhecimento por VID e PID, chave nunca só pelo nome,
//!   com capacidade por modelo e selo catalogado, não testado.
//!   Modelo irmão não herda capacidade de outro.
//! - Headset fora do catálogo entra pelo uso padrão HID
//!   Telephony Headset (página 0x0B, uso 0x05), rotulado
//!   genérico, com o nome que o próprio aparelho declarar.
//! - Bateria só onde houver leitura de verdade: uso padrão HID
//!   Battery Strength (página 0x06, uso 0x20) ou Absolute State
//!   of Charge (página 0x85, uso 0x66), com o campo localizado
//!   pelo descritor de relatório do aparelho, nunca por chute
//!   de posição. Headset Logitech HID++ lê a bateria pela
//!   camada HID++ que já existia, na tela do headset.
//! - Sidetone, ChatMix, EQ, LED e tempo ocioso aparecem como
//!   capacidade catalogada do modelo, sem controle nesta
//!   versão: sem formato provado com leitura de volta para cada
//!   família, nenhum byte de escrita é chutado. O botão leva ao
//!   programa oficial da marca, que também cuida do firmware.
//! - Webcam Brio e C920, microfone Blue Yeti e Powerplay entram
//!   por reconhecimento e desenho da família. Ajuste UVC de
//!   imagem e ganho USB Audio deslizam para as semanas próprias
//!   dessas camadas, sem duplicar trabalho.
//!
//! Fonte dos fatos de catálogo, conferida em 2026-12-25:
//! tabela pública de aparelhos suportados do HeadsetControl
//! (capacidades por modelo, comportamento aprendido, nenhum
//! código nem tabela copiados; o projeto é GPL-3.0 e o Perin é
//! MIT), registro público de USB IDs e páginas de suporte das
//! marcas para os pares VID e PID. Modelo sem par conferido
//! não entra no catálogo: entra, se entrar, pelo caminho
//! genérico acima, e a tela diz genérico.

use std::sync::mpsc::{Receiver, Sender};

/// Família do aparelho da semana 1. É ela que escolhe o
/// desenho fiel e a tela, nunca um desenho genérico para todos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Familia {
    Headset,
    Webcam,
    Microfone,
    Powerplay,
}

/// Capacidades catalogadas por modelo, bits combináveis. É
/// fato de catálogo da fonte, não promessa de controle: a tela
/// mostra a capacidade e diz que o controle ainda não existe
/// no Perin, com o programa oficial ao lado.
pub mod cap {
    pub const BATERIA: u16 = 1 << 0;
    pub const SIDETONE: u16 = 1 << 1;
    pub const CHATMIX: u16 = 1 << 2;
    pub const EQ: u16 = 1 << 3;
    pub const LED: u16 = 1 << 4;
    pub const TEMPO_OCIOSO: u16 = 1 << 5;
    pub const MICROFONE: u16 = 1 << 6;
    pub const VOZ: u16 = 1 << 7;
}

/// Um modelo catalogado. `pids` são os produtos conferidos na
/// fonte; `pid_fim` fecha faixa quando a fonte declara faixa,
/// caso do transmissor ASTRO A20.
pub struct Modelo {
    pub vid: u16,
    pub pids: &'static [u16],
    pub pid_fim: Option<u16>,
    pub nome: &'static str,
    pub marca: &'static str,
    pub familia: Familia,
    pub caps: u16,
    pub oficial: &'static str,
}

const LOGITECH_G: &str = "https://www.logitechg.com";
const LOGITECH: &str = "https://www.logitech.com";

/// Catálogo da semana 1. Só entra par VID e PID conferido em
/// fonte pública; capacidade é a da linha do modelo na fonte,
/// sem herdar de irmão. Ausente daqui não é recusado: headset
/// com uso Telephony padrão entra como genérico.
pub const CATALOGO: &[Modelo] = &[
    // Logitech G e ASTRO, headset por modelo.
    Modelo {
        vid: 0x046d,
        pids: &[0x0a1f],
        pid_fim: None,
        nome: "Logitech G930",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0a66],
        pid_fim: None,
        nome: "Logitech G533",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0a89],
        pid_fim: None,
        nome: "Logitech G635",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0a5b],
        pid_fim: None,
        nome: "Logitech G933",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0ab5, 0x0afe, 0x0b1f],
        pid_fim: None,
        nome: "Logitech G733",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0aba],
        pid_fim: None,
        nome: "Logitech G PRO X Wireless",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0af7],
        pid_fim: None,
        nome: "Logitech G PRO X 2 LIGHTSPEED",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::EQ,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0b18],
        pid_fim: None,
        nome: "Logitech G522 LIGHTSPEED",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED | cap::TEMPO_OCIOSO | cap::VOZ | cap::EQ,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0b21],
        pid_fim: None,
        nome: "Logitech G325 LIGHTSPEED",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::VOZ | cap::EQ,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0b35],
        pid_fim: None,
        nome: "Logitech ASTRO A20 X",
        marca: "Logitech ASTRO",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0b1c],
        pid_fim: None,
        nome: "Logitech ASTRO A50 Gen 5",
        marca: "Logitech ASTRO",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED | cap::CHATMIX | cap::EQ,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x9886,
        pids: &[0x002a, 0x002c, 0x002d],
        pid_fim: None,
        nome: "ASTRO A50 Gen 4",
        marca: "ASTRO",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::CHATMIX | cap::EQ | cap::MICROFONE,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x9886,
        pids: &[0x0037],
        pid_fim: Some(0x0045),
        nome: "ASTRO A20",
        marca: "ASTRO",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: LOGITECH_G,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0aad],
        pid_fim: None,
        nome: "Logitech Zone Wired",
        marca: "Logitech",
        familia: Familia::Headset,
        caps: cap::SIDETONE | cap::VOZ | cap::MICROFONE,
        oficial: LOGITECH,
    },
    // Logitech completa: webcam, microfone e Powerplay.
    Modelo {
        vid: 0x046d,
        pids: &[0x085e, 0x086b],
        pid_fim: None,
        nome: "Logitech Brio",
        marca: "Logitech",
        familia: Familia::Webcam,
        caps: 0,
        oficial: LOGITECH,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x082d, 0x0892],
        pid_fim: None,
        nome: "Logitech C920",
        marca: "Logitech",
        familia: Familia::Webcam,
        caps: 0,
        oficial: LOGITECH,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x085c],
        pid_fim: None,
        nome: "Logitech C922",
        marca: "Logitech",
        familia: Familia::Webcam,
        caps: 0,
        oficial: LOGITECH,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0x0ad1],
        pid_fim: None,
        nome: "Blue Yeti X",
        marca: "Blue",
        familia: Familia::Microfone,
        caps: cap::MICROFONE,
        oficial: LOGITECH,
    },
    Modelo {
        vid: 0x046d,
        pids: &[0xc53a],
        pid_fim: None,
        nome: "Logitech Powerplay",
        marca: "Logitech",
        familia: Familia::Powerplay,
        caps: 0,
        oficial: LOGITECH_G,
    },
    // SteelSeries Arctis e Nova, por modelo.
    Modelo {
        vid: 0x1038,
        pids: &[0x12b3, 0x12b6, 0x12d5, 0x12d7],
        pid_fim: None,
        nome: "SteelSeries Arctis 1/7X/7P Wireless",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x1260, 0x12ad, 0x1252, 0x1280],
        pid_fim: None,
        nome: "SteelSeries Arctis 7/Pro",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED | cap::TEMPO_OCIOSO | cap::CHATMIX,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x220e, 0x2212, 0x2216, 0x2236],
        pid_fim: None,
        nome: "SteelSeries Arctis 7+",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::CHATMIX | cap::EQ,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x1290, 0x1294],
        pid_fim: None,
        nome: "SteelSeries Arctis Pro Wireless",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x12e0, 0x12e5],
        pid_fim: None,
        nome: "SteelSeries Arctis Nova Pro Wireless",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED | cap::TEMPO_OCIOSO | cap::EQ,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x2290],
        pid_fim: None,
        nome: "SteelSeries Arctis Nova Pro Omni",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE,
        oficial: "https://steelseries.com",
    },
    Modelo {
        vid: 0x1038,
        pids: &[0x227e],
        pid_fim: None,
        nome: "SteelSeries Arctis Nova 7 Gen 2",
        marca: "SteelSeries",
        familia: Familia::Headset,
        caps: cap::BATERIA
            | cap::SIDETONE
            | cap::TEMPO_OCIOSO
            | cap::CHATMIX
            | cap::EQ
            | cap::MICROFONE,
        oficial: "https://steelseries.com",
    },
    // Corsair Void, HS e Virtuoso, por modelo.
    Modelo {
        vid: 0x1b1c,
        pids: &[0x0a1d],
        pid_fim: None,
        nome: "Corsair VOID Pro USB",
        marca: "Corsair",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED,
        oficial: "https://www.corsair.com",
    },
    Modelo {
        vid: 0x1b1c,
        pids: &[0x0a42, 0x0a43, 0x0a44, 0x0a5c],
        pid_fim: None,
        nome: "Corsair Virtuoso",
        marca: "Corsair",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::LED | cap::TEMPO_OCIOSO,
        oficial: "https://www.corsair.com",
    },
    Modelo {
        vid: 0x1b1c,
        pids: &[0x0a62, 0x0a64],
        pid_fim: None,
        nome: "Corsair Virtuoso XT",
        marca: "Corsair",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::LED | cap::TEMPO_OCIOSO,
        oficial: "https://www.corsair.com",
    },
    Modelo {
        vid: 0x1b1c,
        pids: &[0x0a69, 0x0a6a, 0x0a6b],
        pid_fim: None,
        nome: "Corsair HS80",
        marca: "Corsair",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE,
        oficial: "https://www.corsair.com",
    },
    Modelo {
        vid: 0x1b1c,
        pids: &[0x2a08],
        pid_fim: None,
        nome: "Corsair VOID Wireless v2",
        marca: "Corsair",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO,
        oficial: "https://www.corsair.com",
    },
    // HyperX Cloud, por modelo.
    Modelo {
        vid: 0x03f0,
        pids: &[0x098d],
        pid_fim: None,
        nome: "HyperX Cloud Alpha Wireless",
        marca: "HyperX",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::VOZ,
        oficial: "https://hyperx.com",
    },
    Modelo {
        vid: 0x03f0,
        pids: &[0x0696, 0x018b],
        pid_fim: None,
        nome: "HyperX Cloud II Wireless",
        marca: "HyperX",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::TEMPO_OCIOSO,
        oficial: "https://hyperx.com",
    },
    Modelo {
        vid: 0x03f0,
        pids: &[0x02cc],
        pid_fim: None,
        nome: "HyperX Cloud III S Wireless",
        marca: "HyperX",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::EQ,
        oficial: "https://hyperx.com",
    },
    Modelo {
        vid: 0x03f0,
        pids: &[0x08be],
        pid_fim: None,
        nome: "HyperX Cloud Alpha 2 Wireless",
        marca: "HyperX",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::CHATMIX | cap::EQ,
        oficial: "https://hyperx.com",
    },
    Modelo {
        vid: 0x03f0,
        pids: &[0x0c8c],
        pid_fim: None,
        nome: "HyperX Cloud Flight",
        marca: "HyperX",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: "https://hyperx.com",
    },
    // Razer, Audeze, Sony e MCHOSE, por modelo.
    Modelo {
        vid: 0x1532,
        pids: &[0x1014],
        pid_fim: None,
        nome: "Razer BlackShark V2 Pro (PlayStation)",
        marca: "Razer",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: "https://www.razer.com",
    },
    Modelo {
        vid: 0x3329,
        pids: &[0x4b18, 0x4b19, 0x4b1a, 0x4b1e],
        pid_fim: None,
        nome: "Audeze Maxwell",
        marca: "Audeze",
        familia: Familia::Headset,
        caps: cap::BATERIA
            | cap::SIDETONE
            | cap::TEMPO_OCIOSO
            | cap::CHATMIX
            | cap::VOZ
            | cap::EQ
            | cap::MICROFONE,
        oficial: "https://www.audeze.com",
    },
    Modelo {
        vid: 0x3329,
        pids: &[0x4b29],
        pid_fim: None,
        nome: "Audeze Maxwell 2",
        marca: "Audeze",
        familia: Familia::Headset,
        caps: cap::BATERIA | cap::SIDETONE | cap::TEMPO_OCIOSO | cap::CHATMIX | cap::VOZ,
        oficial: "https://www.audeze.com",
    },
    Modelo {
        vid: 0x054c,
        pids: &[0x0e53],
        pid_fim: None,
        nome: "Sony INZONE H7/H9",
        marca: "Sony",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: "https://www.sony.com",
    },
    Modelo {
        vid: 0x291d,
        pids: &[0x385d],
        pid_fim: None,
        nome: "MCHOSE V9 Pro Wireless",
        marca: "MCHOSE",
        familia: Familia::Headset,
        caps: cap::BATERIA,
        oficial: "https://www.mchose.store",
    },
];

/// Modelo catalogado do par VID e PID, se houver. Faixa só
/// onde a fonte declarou faixa.
pub fn catalogo(vid: u16, pid: u16) -> Option<&'static Modelo> {
    CATALOGO.iter().find(|m| {
        m.vid == vid
            && (m.pids.contains(&pid)
                || m.pid_fim
                    .map(|fim| pid >= m.pids[0] && pid <= fim)
                    .unwrap_or(false))
    })
}

/// Uso padrão HID de headset genérico: página Telephony
/// 0x0B, uso Headset 0x05. Aparelho dos outros donos do Perin
/// nunca entra por aqui, mouse Darmoshark, teclado K86 e
/// controle 8BitDo têm camada própria.
pub fn uso_headset_generico(vid: u16, usage_page: u16, usage: u16) -> bool {
    usage_page == 0x0b && usage == 0x05 && !matches!(vid, 0x248a | 0x3151 | 0x2dc8)
}

/// Aparelho da semana 1 encontrado na enumeração HID.
#[derive(Clone, Debug, PartialEq)]
pub struct Encontrado {
    pub familia: Familia,
    /// Nome do catálogo, ou o produto que o aparelho declara
    /// no caminho genérico.
    pub nome: String,
    pub marca: String,
    pub vid: u16,
    pub pid: u16,
    /// Produto USB declarado pelo aparelho, sem serial.
    pub produto: String,
    pub colecoes: usize,
    /// Capacidades catalogadas do modelo, zero no genérico.
    pub caps: u16,
    pub oficial: &'static str,
    /// Entrou pelo uso padrão, fora do catálogo por modelo.
    pub generico: bool,
    /// Bateria lida pelo uso padrão HID, quando o aparelho
    /// expuser e responder. Sem leitura é `None`, nunca chute.
    pub bateria: Option<u8>,
    /// Outros aparelhos da mesma família enumerados.
    pub outros: usize,
    pub diagnostic: String,
}

/// Estado da semana 1 para a interface: no máximo um aparelho
/// por família, o primeiro enumerado, com os demais contados.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Semana1State {
    pub aparelhos: Vec<Encontrado>,
}

impl Semana1State {
    pub fn da_familia(&self, familia: Familia) -> Option<&Encontrado> {
        self.aparelhos.iter().find(|a| a.familia == familia)
    }
}

pub enum Command {
    Refresh,
}

/// Campo de bateria localizado no descritor de relatório:
/// relatório de entrada, posição em bits e escala declarada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampoBateria {
    pub report_id: u8,
    pub bit_offset: usize,
    pub bit_size: usize,
    pub logical_max: i64,
}

/// Lê o descritor HID e localiza o campo Battery Strength
/// (página 0x06, uso 0x20) ou Absolute State of Charge
/// (página 0x85, uso 0x66) em relatório de entrada. Função
/// pura, testada sem hardware: sem campo declarado, sem
/// leitura, e posição nunca é chutada.
pub fn campo_bateria(descritor: &[u8]) -> Option<CampoBateria> {
    let mut usage_page: u32 = 0;
    let mut logical_max: i64 = 0;
    let mut report_size: usize = 0;
    let mut report_count: usize = 0;
    let mut report_id: u8 = 0;
    let mut usages: Vec<u32> = Vec::new();
    let mut usage_min: Option<u32> = None;
    // Deslocamento em bits por relatório de entrada.
    let mut offsets: std::collections::HashMap<u8, usize> = std::collections::HashMap::new();
    let mut i = 0usize;
    while i < descritor.len() {
        let prefixo = descritor[i];
        if prefixo == 0xfe {
            // Item longo: tamanho e etiqueta, pula o conteúdo.
            let tamanho = *descritor.get(i + 1)? as usize;
            i += 3 + tamanho;
            continue;
        }
        let tamanho = match prefixo & 0x03 {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 4,
        };
        let dados = descritor.get(i + 1..i + 1 + tamanho)?;
        let valor: u32 = dados
            .iter()
            .enumerate()
            .fold(0u32, |acc, (j, b)| acc | ((*b as u32) << (8 * j)));
        let valor_sinal: i64 = match tamanho {
            1 => dados[0] as i8 as i64,
            2 => i16::from_le_bytes([dados[0], dados[1]]) as i64,
            4 => i32::from_le_bytes([dados[0], dados[1], dados[2], dados[3]]) as i64,
            _ => 0,
        };
        match prefixo & 0xfc {
            // Globais.
            0x04 => usage_page = valor,
            0x14 => {}
            0x24 => logical_max = valor_sinal,
            0x74 => report_size = valor as usize,
            0x84 => report_id = valor as u8,
            0x94 => report_count = valor as usize,
            // Locais.
            0x08 => usages.push(valor),
            0x18 => usage_min = Some(valor),
            0x28 => {
                if let Some(min) = usage_min.take() {
                    for u in min..=valor.min(min + 64) {
                        usages.push(u);
                    }
                }
            }
            // Principal: entrada.
            0x80 => {
                let offset = offsets.entry(report_id).or_insert(0);
                for indice in 0..report_count {
                    let uso = usages
                        .get(indice)
                        .copied()
                        .or_else(|| usages.last().copied());
                    let eh_bateria =
                        matches!((usage_page, uso), (0x06, Some(0x20)) | (0x85, Some(0x66)));
                    if eh_bateria && report_size > 0 {
                        return Some(CampoBateria {
                            report_id,
                            bit_offset: *offset + indice * report_size,
                            bit_size: report_size,
                            logical_max,
                        });
                    }
                }
                *offset += report_size * report_count;
                usages.clear();
                usage_min = None;
            }
            // Principal: saída, recurso e coleção limpam locais.
            0x90 | 0xb0 | 0xa0 | 0xc0 => {
                usages.clear();
                usage_min = None;
            }
            _ => {}
        }
        i += 1 + tamanho;
    }
    None
}

/// Extrai o percentual de um relatório de entrada pelo campo
/// localizado. Relatório com ID declarado traz o ID no
/// primeiro byte; sem ID, o dado começa no primeiro byte.
/// Escala pela faixa lógica declarada, teto de 100.
pub fn bateria_do_relatorio(campo: CampoBateria, relatorio: &[u8]) -> Option<u8> {
    let dados = if campo.report_id != 0 {
        if relatorio.first() != Some(&campo.report_id) {
            return None;
        }
        &relatorio[1..]
    } else {
        relatorio
    };
    if campo.bit_size == 0 || campo.bit_size > 32 {
        return None;
    }
    let mut bruto: u64 = 0;
    for bit in 0..campo.bit_size {
        let posicao = campo.bit_offset + bit;
        let byte = *dados.get(posicao / 8)?;
        if byte & (1 << (posicao % 8)) != 0 {
            bruto |= 1u64 << bit;
        }
    }
    let percentual = if campo.logical_max > 0 && campo.logical_max != 100 {
        bruto.saturating_mul(100) / campo.logical_max as u64
    } else {
        bruto
    };
    Some(percentual.min(100) as u8)
}

#[cfg(not(windows))]
pub fn spawn() -> (Sender<Command>, Receiver<Semana1State>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<Semana1State>();
    std::thread::spawn(move || {
        if rep_tx.send(Semana1State::default()).is_err() {
            return;
        }
        while cmd_rx.recv().is_ok() {}
    });
    (cmd_tx, rep_rx)
}

#[cfg(windows)]
pub fn spawn() -> (Sender<Command>, Receiver<Semana1State>) {
    win::spawn()
}

#[cfg(windows)]
mod win {
    use super::*;
    use hidapi::HidApi;
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    struct Grupo {
        familia: Familia,
        nome: String,
        marca: String,
        vid: u16,
        pid: u16,
        produto: String,
        colecoes: usize,
        caps: u16,
        oficial: &'static str,
        generico: bool,
        /// Coleções que podem declarar bateria padrão, página
        /// 0x06 ou 0x85. Só essas são abertas, e só para ler.
        caminhos_bateria: Vec<String>,
        linhas: Vec<(u16, u16, i32)>,
    }

    /// Leitura passiva da bateria padrão: abre a coleção que
    /// declara página de bateria, localiza o campo pelo
    /// descritor e espera o relatório de entrada. Nada é
    /// escrito no aparelho.
    fn ler_bateria(api: &HidApi, caminhos: &[String]) -> Option<u8> {
        for caminho in caminhos {
            let Ok(aparelho) =
                api.open_path(std::ffi::CString::new(caminho.as_str()).ok()?.as_c_str())
            else {
                continue;
            };
            let mut descritor = [0u8; 4096];
            let Ok(n) = aparelho.get_report_descriptor(&mut descritor) else {
                continue;
            };
            let Some(campo) = campo_bateria(&descritor[..n]) else {
                continue;
            };
            let mut buf = [0u8; 64];
            for _ in 0..4 {
                match aparelho.read_timeout(&mut buf, 250) {
                    Ok(lidos) if lidos > 0 => {
                        if let Some(b) = bateria_do_relatorio(campo, &buf[..lidos]) {
                            return Some(b);
                        }
                    }
                    _ => break,
                }
            }
        }
        None
    }

    fn sondar(
        api: &mut Option<HidApi>,
        baterias: &mut HashMap<(u16, u16), (Option<u8>, Instant)>,
        diagnosticos: &mut HashMap<(u16, u16), (usize, Option<u8>, String)>,
        forcar_bateria: bool,
    ) -> Semana1State {
        if api.is_none() {
            *api = HidApi::new().ok();
        }
        let Some(api_ref) = api.as_mut() else {
            return Semana1State::default();
        };
        crate::sonda::registrar_enumeracao();
        if api_ref.refresh_devices().is_err() {
            *api = HidApi::new().ok();
            return Semana1State::default();
        }
        let mut grupos: Vec<Grupo> = Vec::new();
        for d in api_ref.device_list() {
            let (vid, pid) = (d.vendor_id(), d.product_id());
            let modelo = catalogo(vid, pid);
            let generico = modelo.is_none() && uso_headset_generico(vid, d.usage_page(), d.usage());
            if modelo.is_none() && !generico {
                continue;
            }
            let produto = d.product_string().unwrap_or("").trim().to_string();
            let posicao = grupos
                .iter()
                .position(|g: &Grupo| g.vid == vid && g.pid == pid);
            let grupo = match posicao {
                Some(i) => &mut grupos[i],
                None => {
                    let (familia, nome, marca, caps, oficial) = match modelo {
                        Some(m) => (
                            m.familia,
                            m.nome.to_string(),
                            m.marca.to_string(),
                            m.caps,
                            m.oficial,
                        ),
                        None => (
                            Familia::Headset,
                            if produto.is_empty() {
                                "Headset USB".to_string()
                            } else {
                                produto.clone()
                            },
                            d.manufacturer_string().unwrap_or("").trim().to_string(),
                            0,
                            "",
                        ),
                    };
                    grupos.push(Grupo {
                        familia,
                        nome,
                        marca,
                        vid,
                        pid,
                        produto: String::new(),
                        colecoes: 0,
                        caps,
                        oficial,
                        generico,
                        caminhos_bateria: Vec::new(),
                        linhas: Vec::new(),
                    });
                    grupos.last_mut().expect("grupo recém-criado")
                }
            };
            grupo.colecoes += 1;
            if grupo.produto.is_empty() && !produto.is_empty() {
                grupo.produto = produto;
            }
            if matches!(d.usage_page(), 0x06 | 0x85) {
                grupo
                    .caminhos_bateria
                    .push(d.path().to_string_lossy().into_owned());
            }
            // Sem formatar texto na enumeração: o diagnóstico só
            // é montado quando a assinatura do aparelho muda.
            grupo
                .linhas
                .push((d.usage_page(), d.usage(), d.interface_number()));
        }
        // Um por família na tela, demais contados. Ordem do
        // catálogo primeiro, genérico depois.
        grupos.sort_by_key(|g| (g.generico, g.vid, g.pid));
        let mut aparelhos: Vec<Encontrado> = Vec::new();
        for grupo in grupos {
            if let Some(existente) = aparelhos
                .iter_mut()
                .find(|a: &&mut Encontrado| a.familia == grupo.familia)
            {
                existente.outros += 1;
                continue;
            }
            let bateria = if grupo.familia == Familia::Headset && !grupo.caminhos_bateria.is_empty()
            {
                let chave = (grupo.vid, grupo.pid);
                let fresco = baterias
                    .get(&chave)
                    .map(|(_, quando)| quando.elapsed() < Duration::from_secs(30))
                    .unwrap_or(false);
                if fresco && !forcar_bateria {
                    baterias.get(&chave).and_then(|(b, _)| *b)
                } else {
                    let lida = api
                        .as_ref()
                        .and_then(|a| ler_bateria(a, &grupo.caminhos_bateria));
                    baterias.insert(chave, (lida, Instant::now()));
                    lida
                }
            } else {
                None
            };
            // Diagnóstico em cache por aparelho: sem mudança de
            // coleções e bateria, o texto anterior é reusado em
            // vez de remontado a cada sonda.
            let chave_diag = (grupo.vid, grupo.pid);
            let diagnostic = match diagnosticos.get(&chave_diag) {
                Some((colecoes, bateria_cache, texto))
                    if *colecoes == grupo.colecoes && *bateria_cache == bateria =>
                {
                    texto.clone()
                }
                _ => {
                    let mut diagnostic = format!(
                        "semana1 {} {:04X}:{:04X} coleções {} genérico {} bateria {:?}",
                        grupo.nome, grupo.vid, grupo.pid, grupo.colecoes, grupo.generico, bateria
                    );
                    for (pagina, uso, interface) in &grupo.linhas {
                        diagnostic.push_str(&format!(
                            "\n{:04X}:{:04X} página {:04X} uso {:04X} interface {}",
                            grupo.vid, grupo.pid, pagina, uso, interface
                        ));
                    }
                    diagnosticos.insert(chave_diag, (grupo.colecoes, bateria, diagnostic.clone()));
                    diagnostic
                }
            };
            aparelhos.push(Encontrado {
                familia: grupo.familia,
                nome: grupo.nome,
                marca: grupo.marca,
                vid: grupo.vid,
                pid: grupo.pid,
                produto: grupo.produto,
                colecoes: grupo.colecoes,
                caps: grupo.caps,
                oficial: grupo.oficial,
                generico: grupo.generico,
                bateria,
                outros: 0,
                diagnostic,
            });
        }
        Semana1State { aparelhos }
    }

    pub fn spawn() -> (Sender<Command>, Receiver<Semana1State>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
        let (rep_tx, rep_rx) = std::sync::mpsc::channel::<Semana1State>();
        std::thread::spawn(move || {
            std::thread::sleep(crate::sonda::deslocamento_inicial(4));
            let mut api: Option<HidApi> = None;
            let mut baterias: HashMap<(u16, u16), (Option<u8>, Instant)> = HashMap::new();
            let mut diagnosticos: HashMap<(u16, u16), (usize, Option<u8>, String)> = HashMap::new();
            let mut ultimo = Semana1State::default();
            let mut primeiro = true;
            let mut ausencias = 0u32;
            loop {
                // Presente, sonda a cada 4 segundos como sempre.
                // Ausente ou escondido, recuo até 20 segundos.
                let presente = !ultimo.aparelhos.is_empty();
                if presente {
                    ausencias = 0;
                } else {
                    ausencias = ausencias.saturating_add(1);
                }
                let espera = crate::sonda::intervalo_sonda(
                    4000,
                    presente,
                    crate::visibilidade_desejada(),
                    ausencias,
                    20000,
                );
                let forcar = match cmd_rx.recv_timeout(Duration::from_millis(espera)) {
                    Ok(Command::Refresh) => true,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                };
                let estado = sondar(&mut api, &mut baterias, &mut diagnosticos, forcar);
                if primeiro || estado != ultimo {
                    primeiro = false;
                    ultimo = estado.clone();
                    if rep_tx.send(estado).is_err() {
                        return;
                    }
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
    fn catalogo_sem_par_duplicado_e_por_modelo() {
        let mut pares: Vec<(u16, u16)> = Vec::new();
        for modelo in CATALOGO {
            assert!(!modelo.nome.is_empty() && !modelo.marca.is_empty());
            for pid in modelo.pids {
                assert!(
                    !pares.contains(&(modelo.vid, *pid)),
                    "par duplicado {:04X}:{:04X}",
                    modelo.vid,
                    pid
                );
                pares.push((modelo.vid, *pid));
                assert_eq!(
                    catalogo(modelo.vid, *pid).map(|m| m.nome),
                    Some(modelo.nome)
                );
            }
        }
        // Irmão fora do catálogo não herda nada.
        assert!(catalogo(0x046d, 0x0a00).is_none());
        // Faixa do A20 fecha nos dois extremos e não vaza.
        assert_eq!(catalogo(0x9886, 0x0045).map(|m| m.nome), Some("ASTRO A20"));
        assert!(catalogo(0x9886, 0x0046).is_none());
        // Famílias da Logitech completa presentes.
        assert_eq!(
            catalogo(0x046d, 0x085e).map(|m| m.familia),
            Some(Familia::Webcam)
        );
        assert_eq!(
            catalogo(0x046d, 0x0ad1).map(|m| m.familia),
            Some(Familia::Microfone)
        );
        assert_eq!(
            catalogo(0x046d, 0xc53a).map(|m| m.familia),
            Some(Familia::Powerplay)
        );
    }

    #[test]
    fn generico_so_uso_telephony_e_fora_dos_donos() {
        assert!(uso_headset_generico(0x1234, 0x0b, 0x05));
        assert!(!uso_headset_generico(0x1234, 0x0c, 0x01));
        assert!(!uso_headset_generico(0x248a, 0x0b, 0x05));
        assert!(!uso_headset_generico(0x3151, 0x0b, 0x05));
        assert!(!uso_headset_generico(0x2dc8, 0x0b, 0x05));
    }

    #[test]
    fn campo_bateria_pelo_descritor() {
        // Página 0x06, uso 0x20, lógico 0..100, 8 bits, entrada.
        let descritor = [
            0x05, 0x06, 0x09, 0x20, 0x15, 0x00, 0x25, 0x64, 0x75, 0x08, 0x95, 0x01, 0x81, 0x02,
        ];
        let campo = campo_bateria(&descritor).expect("campo declarado");
        assert_eq!(campo.report_id, 0);
        assert_eq!(bateria_do_relatorio(campo, &[72]), Some(72));
        // Com report ID e campo depois de um byte de outro uso.
        let descritor_id = [
            0x85, 0x07, 0x05, 0x0c, 0x09, 0xe9, 0x75, 0x08, 0x95, 0x01, 0x81, 0x02, 0x05, 0x85,
            0x09, 0x66, 0x15, 0x00, 0x25, 0x64, 0x75, 0x08, 0x95, 0x01, 0x81, 0x02,
        ];
        let campo_id = campo_bateria(&descritor_id).expect("campo com ID");
        assert_eq!(campo_id.report_id, 7);
        assert_eq!(campo_id.bit_offset, 8);
        assert_eq!(bateria_do_relatorio(campo_id, &[7, 0, 55]), Some(55));
        assert_eq!(bateria_do_relatorio(campo_id, &[8, 0, 55]), None);
        // Sem uso de bateria declarado, nada é lido.
        assert!(campo_bateria(&[0x05, 0x0c, 0x09, 0xe9, 0x81, 0x02]).is_none());
        assert!(campo_bateria(&[]).is_none());
    }
}
