//! Conversa com o teclado Attack Shark K86 pelo cabo USB e pelo
//! receptor 2,4 GHz.
//!
//! Os fatos do protocolo (opcodes, offsets, checksums e tabelas de
//! slots) vêm de documentação aberta de projetos GPL e MIT. Esta é
//! uma reimplementação própria em Rust: nenhum código de terceiros
//! foi copiado, só os fatos do protocolo foram usados.
//!
//! Transporte: HID com usage page 0xFFFF, usage 0x02, interface 2.
//! Relatório de recurso de 64 bytes com report ID 0, ou seja, um
//! buffer de 65 bytes no hidapi com 0x00 na frente. A resposta ecoa
//! o opcode no primeiro byte do payload. Há uma pausa de 10 ms
//! antes de cada envio e antes de cada leitura.
//!
//! Segurança: escrita só sai se o id de firmware lido pelo opcode
//! 0x8F for um dos dois documentados, 1168 ou 2730. Toda escrita de
//! configuração espera o fim da gravação e é lida de volta quando
//! existe leitura correspondente. O aviso diz o que foi conferido
//! e o que não foi, sem inventar confirmação.
//!
//! Receptor 2,4 GHz 3151:4011: a ponte interna exige selecionar
//! o alvo teclado (F6 0A), definir o comprimento RF (FE 40),
//! esperar escrita pronta e resposta pronta no status F7 e buscar
//! a resposta bufferizada com FC, fatos documentados no projeto
//! aberto ashk86, MIT, testados ao vivo na família YC3121. Pelo
//! receptor entram leitura, iluminação principal, sono e relógio
//! da tela, com gravação conferida por leitura de volta. Perfil,
//! lateral, debounce, remapeamento, macros, cor por tecla,
//! estatísticas, imagem e apagar tela ficam pelo cabo até prova
//! no aparelho real, e a interface diz isso por função.
//!
//! Tela TFT: relógio 0x28, estatísticas 0x22 e páginas de imagem
//! 0x25 são envio sem resposta na fonte aberta, sem eco para
//! conferir; ler depois deles devolve o eco velho do comando
//! anterior, como o 0x8F da identificação. Só o anúncio 0xA5 e o
//! apagar 0xAC respondem. O anúncio vai uma vez, do primeiro
//! quadro, e as páginas de todos os quadros seguem em sequência. Família
//! pelo receptor só pelo id do 8F, nunca pelo pid do receptor, e
//! escrita pelo receptor só na YC3121 de id 1168.
//!
//! Estatísticas 0x22, fonte aberta ashk86 e K86-Software-Linux:
//! pacote igual byte a byte ao da fonte, opcode, zeros nos bytes
//! 1 a 6, checksum Bit7 0xDD no byte 7, disco livre e total,
//! memória usada e total e rede enviada e recebida em GiB
//! arredondado u16 little-endian, CPU no byte 16 e temperatura
//! no 17. A interface da fonte envia uma vez por segundo, com
//! temporizador de 1000 ms, e o programa do fabricante no máximo
//! a cada 600 ms: enviar a cada 5 segundos era lento demais e o
//! painel pode expirar. Não há comando de anúncio, modo ou
//! página para as estatísticas; se a tela precisa estar na
//! página de informações, é navegação pelo botão giratório no
//! teclado. Na fonte, canSyncSystemInfo é falso na YC3121, a de
//! pid 3151:4015 e id 1168, e verdadeiro só na YC3123: a
//! codificação é a mesma, mas a exibição na YC3121 não é provada
//! e o programa original não oferece estatísticas nesse modelo.
//! Só o envio é confirmado, nunca a exibição.
//!
//! Bateria: pelo cabo não há leitura, mas o receptor 2,4 GHz
//! 3151:4011 responde ao status 0xF7 na coleção FFFF:0002 com o
//! nível do teclado no byte 2 e offline no byte 4 da resposta
//! com report ID, fato documentado no BatteryTray aberto, MIT,
//! vindo do driver web oficial. Sem campo de carregando confiável
//! no K86 em fonte aberta: carregando é inferência da interface
//! pela presença do cabo enumerado, em qualquer forma do cabo, ou
//! pela bateria subindo entre leituras pelo receptor, porque no
//! modo 2,4 GHz com o cabo ligado só para carregar o teclado
//! pode não enumerar como aparelho com fio. O percentual
//! continua sendo o lido, com a hora da leitura.
//! Com cabo carregando em modo 2,4 GHz o nível pode vir inflado
//! em alguns modelos da plataforma.

use hidapi::{HidApi, HidDevice};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

pub const VID: u16 = 0x3151;
pub const PID_YC3121: u16 = 0x4015;
pub const PID_YC3123: u16 = 0x5002;
/// Receptor 2,4 GHz do K86, onde mora a leitura de bateria.
pub const PID_RECEIVER: u16 = 0x4011;
/// Bluetooth do K86: aparelho pareado pode continuar enumerado
/// no HID do Windows sem cabo nenhum, nunca é presença de cabo.
pub const PID_BLUETOOTH: u16 = 0x4012;
/// Terceira família citada em projeto aberto como não suportada
/// para configuração, mas a presença dela no USB ainda é o cabo
/// do teclado ligado, sinal para inferir carregando.
pub const PID_CABO_EXTRA: u16 = 0x5056;
pub const FIRMWARE_ID_YC3121: u32 = 1168;
pub const FIRMWARE_ID_YC3123: u32 = 2730;
pub const USAGE_PAGE: u16 = 0xFFFF;
pub const USAGE: u16 = 0x02;
pub const INTERFACE: i32 = 2;

/// Perfis aceitos na escrita. O protocolo usa um byte; o limite
/// aqui é uma trava de sanidade, não um fato do aparelho.
pub const PROFILE_MAX: u8 = 7;
pub const MACRO_SLOTS: u8 = 50;
pub const PER_KEY_SLOTS: usize = 128;
pub const SCREEN_WIDTH: u16 = 240;
pub const SCREEN_HEIGHT: u16 = 135;
/// Modo de iluminação personalizado, o das cores por tecla.
pub const LIGHTING_MODE_CUSTOM: u8 = 13;

pub const PACKET_LEN: usize = 64;
const PAGE_DATA: usize = 56;
const PAUSE_MS: u64 = 10;
const FLASH_WAIT_MAX: Duration = Duration::from_millis(4000);
const FLASH_FAST_QUERY: Duration = Duration::from_millis(60);

/// Família do controlador do teclado. Cada família tem opcodes
/// próprios para quase tudo, então nada aqui é compartilhado sem
/// conferir a família antes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Yc3121,
    Yc3123,
}

impl Family {
    #[cfg(test)]
    pub fn pid(self) -> u16 {
        match self {
            Family::Yc3121 => PID_YC3121,
            Family::Yc3123 => PID_YC3123,
        }
    }

    pub fn expected_firmware_id(self) -> u32 {
        match self {
            Family::Yc3121 => FIRMWARE_ID_YC3121,
            Family::Yc3123 => FIRMWARE_ID_YC3123,
        }
    }

    pub fn from_firmware_id(id: u32) -> Option<Family> {
        match id {
            FIRMWARE_ID_YC3121 => Some(Family::Yc3121),
            FIRMWARE_ID_YC3123 => Some(Family::Yc3123),
            _ => None,
        }
    }

    pub fn from_pid(pid: u16) -> Option<Family> {
        match pid {
            PID_YC3121 => Some(Family::Yc3121),
            PID_YC3123 => Some(Family::Yc3123),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Family::Yc3121 => "YC3121",
            Family::Yc3123 => "YC3123",
        }
    }

    /// Estatísticas do sistema na tela, canSyncSystemInfo da
    /// fonte aberta: verdadeiro só na YC3123. Na YC3121 o pacote
    /// 0x22 tem a mesma codificação, mas a exibição não é
    /// provada e o programa original não oferece a função.
    pub fn can_sync_system_info(self) -> bool {
        matches!(self, Family::Yc3123)
    }

    /// Pausa depois de uma escrita, antes de esperar o fim da
    /// gravação: 500 ms na YC3121 e 100 ms na YC3123.
    fn write_pause(self) -> Duration {
        match self {
            Family::Yc3121 => Duration::from_millis(500),
            Family::Yc3123 => Duration::from_millis(100),
        }
    }

    /// Teto do byte de velocidade da iluminação principal, que é
    /// invertido no fio: byte igual a este teto menos a velocidade.
    fn lighting_speed_byte_max(self) -> u8 {
        match self {
            Family::Yc3121 => 5,
            Family::Yc3123 => 4,
        }
    }
}

/// Iluminação principal ou lateral. Velocidade de 0 a 4 na
/// principal e de 0 a 3 na lateral, brilho de 0 a 4. Cor `None`
/// significa arco-íris. No modo personalizado 13 não há cor única:
/// a leitura devolve a cor fixa do pacote, (0, 200, 200), e a
/// escrita força esse valor ignorando o campo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lighting {
    pub mode: u8,
    pub speed: u8,
    pub brightness: u8,
    pub color: Option<(u8, u8, u8)>,
    /// Nibble alto do byte de opção, guardado cru porque o sentido
    /// muda conforme o modo.
    pub option: u8,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            mode: 0,
            speed: 2,
            brightness: 4,
            color: None,
            option: 0,
        }
    }
}

/// Opções do teclado, com os bytes crus de cada família. Campo
/// `None` significa não lido ou não aplicável à família. Na
/// escrita, só os campos `Some` mudam: o resto vem da leitura
/// atual do aparelho, nunca de zero inventado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// YC3121: byte de flags. O bit 1 é sempre gravado como 0.
    pub flags: Option<u8>,
    /// YC3121: byte da tecla Fn. YC3123: camada Fn.
    pub fn_layer: Option<u8>,
    /// YC3121: byte de energia.
    pub power: Option<u8>,
    /// YC3123: sistema, lido mas sem escrita documentada aqui.
    pub system_os: Option<u8>,
    /// YC3123: anti-ghosting, byte cru.
    pub anti_ghosting: Option<u8>,
    /// YC3123: byte de rapid trigger, guardado cru.
    pub rapid_trigger: Option<u8>,
    /// YC3123: troca WASD, byte cru.
    pub wasd_swap: Option<u8>,
    /// YC3123: baixo consumo, lido mas sem escrita documentada.
    pub low_power: Option<bool>,
}

/// Tempos de sono em segundos, nesta ordem documentada: Bluetooth,
/// 2,4 GHz, Bluetooth profundo e 2,4 GHz profundo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sleep {
    pub bluetooth_secs: u16,
    pub radio24_secs: u16,
    pub bluetooth_deep_secs: u16,
    pub radio24_deep_secs: u16,
}

impl Sleep {
    fn values(&self) -> [u16; 4] {
        [
            self.bluetooth_secs,
            self.radio24_secs,
            self.bluetooth_deep_secs,
            self.radio24_deep_secs,
        ]
    }

    fn from_values(values: [u16; 4]) -> Sleep {
        Sleep {
            bluetooth_secs: values[0],
            radio24_secs: values[1],
            bluetooth_deep_secs: values[2],
            radio24_deep_secs: values[3],
        }
    }
}

/// Ação de uma tecla: 4 bytes crus no aparelho. Os ajudantes
/// `action_key`, `action_consumer`, `action_macro` e
/// `action_disabled` montam os formatos documentados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub slot: u8,
    pub action: [u8; 4],
}

/// Leitura de uma ação crua para a tela. O que não é um formato
/// documentado volta como `Raw`, sem chute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Disabled,
    /// Tecla comum pelo usage HID: 00 00 usage 00.
    Key(u8),
    /// Tecla de consumidor: 03 00 usage baixo, usage alto.
    Consumer(u16),
    /// Macro: 09 tipo índice 00.
    Macro {
        repeat_type: u8,
        index: u8,
    },
    Raw([u8; 4]),
}

pub fn action_disabled() -> [u8; 4] {
    [0, 0, 0, 0]
}

pub fn action_key(usage: u8) -> [u8; 4] {
    [0, 0, usage, 0]
}

pub fn action_consumer(usage: u16) -> [u8; 4] {
    [3, 0, (usage & 0xFF) as u8, (usage >> 8) as u8]
}

pub fn action_macro(index: u8, repeat_type: u8) -> [u8; 4] {
    [9, repeat_type, index, 0]
}

pub fn decode_action(action: [u8; 4]) -> Action {
    match action {
        [0, 0, 0, 0] => Action::Disabled,
        [0, 0, usage, 0] => Action::Key(usage),
        [3, 0, lo, hi] => Action::Consumer(u16::from_le_bytes([lo, hi])),
        [9, repeat_type, index, 0] => Action::Macro { repeat_type, index },
        raw => Action::Raw(raw),
    }
}

#[cfg(test)]
pub fn encode_action(action: Action) -> [u8; 4] {
    match action {
        Action::Disabled => action_disabled(),
        Action::Key(usage) => action_key(usage),
        Action::Consumer(usage) => action_consumer(usage),
        Action::Macro { repeat_type, index } => action_macro(index, repeat_type),
        Action::Raw(raw) => raw,
    }
}

/// Um evento de macro. O código é tratado como usage HID. Registro
/// de incerteza: a documentação aberta não fecha essa dúvida para
/// todos os códigos especiais, então a tela deve mostrar o código
/// cru quando ele não for uma tecla conhecida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroEvent {
    pub code: u8,
    pub pressed: bool,
    pub delay_ms: u16,
}

/// Uma macro inteira: índice do slot, repetições e eventos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    pub index: u8,
    pub repeat: u16,
    pub events: Vec<MacroEvent>,
}

/// Um quadro da tela TFT já convertido: RGB565 big-endian, em
/// ordem por coluna, com `width * height * 2` bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenFrame {
    pub width: u16,
    pub height: u16,
    pub rgb565_be_col_major: Vec<u8>,
}

/// Relógio para a tela. Quem chama monta a partir da hora do PC,
/// porque este módulo não depende de biblioteca de data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenClock {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// Estatísticas para a tela, nos campos documentados do pacote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenStats {
    pub disk_free_gb: u16,
    pub disk_total_gb: u16,
    pub memory_used_gb: u16,
    pub memory_total_gb: u16,
    pub cpu_percent: u8,
    pub cpu_temp_c: u8,
    pub network_sent_gb: u16,
    pub network_received_gb: u16,
}

/// Lista de cores por tecla, slot e RGB, como a tela recebe.
pub type PerKeyColors = Vec<(u8, (u8, u8, u8))>;

/// Por onde a sessão falou com o teclado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Cable,
    Receiver,
}

impl Transport {
    pub fn label(self) -> &'static str {
        match self {
            Transport::Cable => "cabo USB",
            Transport::Receiver => "receptor 2,4 GHz",
        }
    }
}

/// Foto do teclado depois de um comando. Campo `None` é leitura
/// que falhou ou não se aplica, nunca valor inventado. A bateria
/// vem do receptor 2,4 GHz, não do cabo.
#[derive(Clone, Debug, Default)]
pub struct K86State {
    pub connected: bool,
    /// Transporte da sessão que leu esta foto, quando conectado.
    pub transport: Option<Transport>,
    pub family: Option<Family>,
    pub firmware_id: Option<u32>,
    pub firmware_version: Option<u16>,
    pub profile: Option<u8>,
    pub lighting: Option<Lighting>,
    pub side_lighting: Option<Lighting>,
    pub options: Option<Options>,
    pub sleep: Option<Sleep>,
    /// Debounce em milissegundos, no byte cru do aparelho.
    pub debounce: Option<u8>,
    /// Cores por tecla lidas, na ordem dos slots. A leitura
    /// documentada cobre 6 páginas de 56 bytes, ou seja, os slots
    /// 0 a 111. Os slots 112 a 127 não voltam na leitura.
    pub per_key_colors: PerKeyColors,
    /// Matriz de teclas do perfil atual, slots 0 a 111 lidos.
    pub keys: Vec<KeyBinding>,
    /// Matriz da camada Fn do perfil atual, slots 0 a 111 lidos.
    pub fn_keys: Vec<KeyBinding>,
    /// Última macro lida por `Command::ReadMacro`, quando houver.
    pub last_macro: Option<Macro>,
    /// Bateria lida pelo receptor 2,4 GHz, 1 a 100. Zero do
    /// receptor é sem leitura ainda, nunca bateria vazia.
    pub battery: Option<u8>,
    /// Teclado ligado ao receptor segundo o status 0xF7.
    pub battery_online: bool,
    /// Receptor 3151:4011 presente e respondendo.
    pub battery_receiver: bool,
    /// Hora unix da leitura de bateria, zero sem leitura.
    pub battery_last_read_secs: u64,
    /// Cabo do teclado enumerado no USB nesta leitura, mesmo
    /// quando a sessão falou pelo receptor: é o sinal fresco de
    /// presença do cabo para inferir carregando na interface.
    pub cable_present: bool,
    /// Vínculo do receptor com o teclado, byte de vínculo do
    /// status 0xF7: receptor online com vínculo prova o modo
    /// 2,4 GHz mesmo com cabo presente e sessão pelo cabo.
    pub link: bool,
    /// Receptor 3151:4011 enumerado, mesmo sem responder.
    pub receptor_presente: bool,
    /// Sequência da foto, atribuída no início da leitura: foto
    /// velha que chega depois de leitura leve nova não apaga a
    /// presença mais fresca na máquina de estados.
    pub seq: u64,
    /// Sequência da leitura de bateria dentro da foto.
    pub bateria_seq: u64,
    /// Hora da observação em milissegundos unix.
    pub hora_ms: u64,
    /// PIDs 3151 enumerados, para o diagnóstico de evidências.
    pub pids: String,
    /// Leitura leve fora das telas do teclado: presença, bateria
    /// e reconhecimento, sem matriz, cores e diagnóstico
    /// completo. A interface funde sem apagar a foto anterior.
    #[allow(dead_code)]
    pub leve: bool,
    /// Diagnóstico da última leitura, para copiar nos Ajustes.
    pub diagnostic: String,
}

/// Comandos que a tela pode pedir. Ligar macro numa tecla é um
/// `SetKey` com ação `action_macro(índice, tipo)`, sem comando
/// separado. Imagem estática é `ScreenImage` com um quadro só e
/// GIF é a lista de quadros já convertidos.
pub enum Command {
    Refresh,
    /// Leitura leve fora das telas do teclado, otimização 2 da
    /// auditoria: presença, bateria e reconhecimento sem a foto
    /// completa. Ao entrar na tela do teclado vai Refresh.
    RefreshLeve,
    /// Página do teclado visível ou não: a sonda de presença só
    /// dispara foto completa com a página dele na tela, fora dela
    /// dispara a leitura leve.
    Contexto {
        pagina_teclado: bool,
    },
    SetLighting(Lighting),
    SetSideLighting(Lighting),
    SetProfile(u8),
    /// Troca a iluminação para o modo personalizado 13 antes de
    /// gravar, como o protocolo pede.
    SetPerKeyColors(PerKeyColors),
    SetKey {
        profile: u8,
        fn_layer: bool,
        slot: u8,
        action: [u8; 4],
    },
    SetMacro {
        index: u8,
        repeat: u16,
        events: Vec<MacroEvent>,
    },
    ReadMacro {
        index: u8,
    },
    SetSleep(Sleep),
    /// Debounce em milissegundos.
    SetDebounce(u8),
    ScreenClock(ScreenClock),
    ScreenStats(ScreenStats),
    ScreenImage {
        frames: Vec<ScreenFrame>,
        /// Atraso entre quadros em milissegundos, 1 a 255 no
        /// byte do protocolo; imagem parada manda zero.
        frame_delay: u8,
        /// Progresso página a página para a interface mostrar
        /// sem travar, enquanto o envio roda nesta thread.
        progresso: Option<Sender<ProgressoImagem>>,
        /// Cancelamento pedido na interface, conferido a cada
        /// página: parar no meio deixa a imagem parcial na tela
        /// e o aviso diz isso.
        cancelado: std::sync::Arc<std::sync::atomic::AtomicBool>,
    },
    ScreenErase,
}

pub struct Report {
    pub state: K86State,
    /// Aviso para mostrar na tela: (deu certo, texto).
    pub notice: Option<(bool, String)>,
    /// Verdadeiro nos comandos de tela: eles não relêem a foto
    /// completa do teclado depois, então a interface mantém o
    /// estado que já tinha em vez de trocar pelo vazio daqui.
    /// Relêer tudo a cada estatística, uma por segundo,
    /// saturava a thread do teclado e enfileirava o envio de
    /// imagem atrás de leituras pesadas.
    pub manter_estado: bool,
    /// Verdadeiro no relatório de um envio de estatísticas: a
    /// interface não deixa o aviso de rotina, uma vez por
    /// segundo, apagar o aviso de ligação nem encerrar o envio
    /// de imagem em andamento. Erro de estatísticas continua
    /// aparecendo.
    pub estatisticas: bool,
    /// Verdadeiro no reconhecimento rápido: conectado,
    /// transporte, família, firmware, perfil e iluminação já
    /// lidos, foto completa ainda a caminho no mesmo comando.
    /// A interface funde só esses campos, sem apagar matriz,
    /// cores e bateria que já estavam na tela.
    pub parcial: bool,
    /// Verdadeiro na leitura leve: a interface funde presença,
    /// bateria e reconhecimento e mantém matriz, cores e opções
    /// da foto completa anterior.
    pub leve: bool,
}

/// Vigia de troca de transporte ao vivo, lógica pura: observa a
/// assinatura de presença, cabo e receptor enumerados no USB, e
/// só dispara leitura nova quando a assinatura muda e fica
/// estável em duas observações seguidas. Troca de chave ou de
/// cabo enumera e desenumera por instantes, e disparar na
/// primeira observação leria o aparelho no meio da troca. Vale
/// nos dois sentidos, receptor para cabo e cabo para receptor,
/// e também para plugar e desplugar o cabo carregando.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VigiaTransporte {
    confirmado: Option<(bool, bool)>,
    candidato: Option<(bool, bool)>,
}

impl VigiaTransporte {
    /// Registra a assinatura sem disparar, depois de uma leitura
    /// completa que já reflete o estado atual.
    pub fn confirmar(&mut self, assinatura: (bool, bool)) {
        self.confirmado = Some(assinatura);
        self.candidato = None;
    }

    /// Observa a assinatura da sonda. Verdadeiro uma única vez,
    /// quando a troca estabilizou e pede leitura nova.
    pub fn observar(&mut self, assinatura: (bool, bool)) -> bool {
        match self.confirmado {
            None => {
                self.confirmado = Some(assinatura);
                false
            }
            Some(atual) if atual == assinatura => {
                self.candidato = None;
                false
            }
            Some(_) => {
                if self.candidato == Some(assinatura) {
                    self.confirmar(assinatura);
                    true
                } else {
                    self.candidato = Some(assinatura);
                    false
                }
            }
        }
    }
}

/// Modo ativo provável do K86, separado de cabo presente,
/// receptor online e carregando. Cabo presente sozinho prova
/// carga possível, não modo cabo. Receptor online com vínculo
/// prova 2,4 GHz mesmo com cabo presente e sessão pelo cabo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModoK86 {
    Receptor,
    Cabo,
    /// Cabo enumerado sem sessão nem vínculo fresco: o modo não
    /// está confirmado e o rótulo diz isso.
    CaboSemConfirmar,
    /// Receptor enumerado sem teclado online: dormindo ou
    /// desligado, sem fingir ligação.
    ReceptorDormindo,
    #[default]
    SemLigacao,
}

/// Uma observação de estado com fonte, hora e sequência. Campo
/// ausente é grupo que esta fonte não observou: a máquina só
/// atualiza os grupos presentes e só quando a sequência não é
/// mais velha que a última daquele grupo.
#[derive(Clone, Debug, Default)]
pub struct ObservacaoK86 {
    pub seq: u64,
    pub fonte: &'static str,
    pub hora_ms: u64,
    pub cabo_presente: Option<bool>,
    pub receptor_presente: Option<bool>,
    pub receptor_online: Option<bool>,
    pub link: Option<bool>,
    pub tem_sessao: bool,
    pub sessao: Option<Transport>,
    pub tem_bateria: bool,
    pub bateria: Option<u8>,
    pub pids: Option<String>,
}

/// Máquina de estados única do K86. Antes, thread leve de
/// bateria, reconhecimento parcial e foto completa escreviam nos
/// mesmos campos sem hora nem sequência, e leitura velha apagava
/// a nova. Agora cada grupo de evidência guarda a sequência da
/// última observação aceita, presença do cabo tem histerese de
/// duas observações seguidas e o rótulo combinado sai de um
/// lugar só para pílula, menu, tela e bandeja.
#[derive(Clone, Debug, Default)]
pub struct MaquinaK86 {
    cabo_seq: u64,
    receptor_seq: u64,
    sessao_seq: u64,
    bateria_seq: u64,
    cabo_confirmado: Option<bool>,
    cabo_candidato: Option<bool>,
    receptor_presente: bool,
    receptor_online: bool,
    link: bool,
    link_hora_ms: u64,
    sessao: Option<Transport>,
    bateria: Option<u8>,
    inferido: bool,
    base_subida: Option<u8>,
    ultima_bateria_vista: Option<u8>,
    pids: String,
    evidencia_cabo: String,
    evidencia_receptor: String,
    evidencia_sessao: String,
    evidencia_bateria: String,
}

impl MaquinaK86 {
    pub fn observar(&mut self, obs: ObservacaoK86) {
        if let Some(cabo) = obs.cabo_presente {
            if obs.seq >= self.cabo_seq {
                self.cabo_seq = obs.seq;
                self.evidencia_cabo = format!(
                    "cabo presente {cabo} por {} seq {} hora {}",
                    obs.fonte, obs.seq, obs.hora_ms
                );
                self.observar_cabo(cabo);
            }
        }
        if (obs.receptor_presente.is_some() || obs.receptor_online.is_some() || obs.link.is_some())
            && obs.seq >= self.receptor_seq
        {
            self.receptor_seq = obs.seq;
            if let Some(presente) = obs.receptor_presente {
                self.receptor_presente = presente;
            }
            if let Some(online) = obs.receptor_online {
                self.receptor_online = online;
            }
            if let Some(link) = obs.link {
                self.link = link;
                if link {
                    self.link_hora_ms = obs.hora_ms;
                }
            }
            self.evidencia_receptor = format!(
                "receptor presente {} online {} vínculo {} por {} seq {} hora {}",
                self.receptor_presente,
                self.receptor_online,
                self.link,
                obs.fonte,
                obs.seq,
                obs.hora_ms
            );
        }
        if obs.tem_sessao && obs.seq >= self.sessao_seq {
            self.sessao_seq = obs.seq;
            self.sessao = obs.sessao;
            self.evidencia_sessao = format!(
                "sessão {} por {} seq {} hora {}",
                match obs.sessao {
                    Some(Transport::Cable) => "cabo USB",
                    Some(Transport::Receiver) => "receptor 2,4 GHz",
                    None => "nenhuma",
                },
                obs.fonte,
                obs.seq,
                obs.hora_ms
            );
        }
        if obs.tem_bateria && obs.seq >= self.bateria_seq {
            self.bateria_seq = obs.seq;
            self.bateria = obs.bateria;
            self.evidencia_bateria = format!(
                "bateria {} por {} seq {} hora {}",
                match obs.bateria {
                    Some(nivel) => format!("{nivel}%"),
                    None => "sem leitura".into(),
                },
                obs.fonte,
                obs.seq,
                obs.hora_ms
            );
            if let Some(nivel) = obs.bateria {
                self.observar_subida(nivel);
            }
        }
        if let Some(pids) = obs.pids {
            if !pids.is_empty() {
                self.pids = pids;
            }
        }
    }

    /// Histerese de presença e retirada do cabo: a primeira
    /// observação define direto, para não atrasar a abertura;
    /// depois, só duas observações seguidas iguais mudam o
    /// confirmado. Tremida isolada de enumeração não liga nem
    /// desliga carregando, e retirada confirmada encerra o
    /// carregando inferido.
    fn observar_cabo(&mut self, cabo: bool) {
        match self.cabo_confirmado {
            None => {
                self.cabo_confirmado = Some(cabo);
            }
            Some(atual) if atual == cabo => {
                self.cabo_candidato = None;
            }
            Some(_) => {
                if self.cabo_candidato == Some(cabo) {
                    self.cabo_confirmado = Some(cabo);
                    self.cabo_candidato = None;
                    if !cabo {
                        self.inferido = false;
                    }
                } else {
                    self.cabo_candidato = Some(cabo);
                }
            }
        }
    }

    /// Carregando inferido por subida sustentada de dois pontos
    /// desde a menor leitura depois da última queda, para o cabo
    /// que não enumera. Queda encerra e vira a base nova. Um
    /// ponto só é tremida de leitura e não liga nada.
    fn observar_subida(&mut self, nivel: u8) {
        // Carga completa encerra o inferido: 100 não é
        // carregando, mesmo com subida sustentada antes.
        if nivel >= 100 {
            self.inferido = false;
            self.base_subida = Some(nivel);
            self.ultima_bateria_vista = Some(nivel);
            return;
        }
        match self.ultima_bateria_vista {
            None => {
                self.base_subida = Some(nivel);
            }
            Some(anterior) if nivel < anterior => {
                self.base_subida = Some(nivel);
                self.inferido = false;
            }
            Some(_) => {
                let base = *self.base_subida.get_or_insert(nivel);
                if nivel >= base.saturating_add(2) {
                    self.inferido = true;
                }
            }
        }
        self.ultima_bateria_vista = Some(nivel);
    }

    pub fn cabo_presente(&self) -> bool {
        self.cabo_confirmado.unwrap_or(false)
    }

    pub fn receptor_online(&self) -> bool {
        self.receptor_online
    }

    pub fn receptor_presente(&self) -> bool {
        self.receptor_presente
    }

    #[allow(dead_code)]
    pub fn bateria(&self) -> Option<u8> {
        self.bateria
    }

    /// Modo ativo provável agora. Vínculo fresco do receptor,
    /// online com link há no máximo 30 segundos, prova 2,4 GHz
    /// mesmo com cabo presente e sessão pelo cabo: era esse o
    /// defeito, a sessão cabo apagava o 2,4 GHz da tela.
    pub fn modo(&self, agora_ms: u64) -> ModoK86 {
        let link_fresco = self.link
            && self.receptor_online
            && agora_ms.saturating_sub(self.link_hora_ms) <= 30_000;
        if link_fresco {
            return ModoK86::Receptor;
        }
        match self.sessao {
            Some(Transport::Cable) => ModoK86::Cabo,
            Some(Transport::Receiver) => ModoK86::Receptor,
            None => {
                if self.receptor_online {
                    ModoK86::Receptor
                } else if self.cabo_presente() {
                    ModoK86::CaboSemConfirmar
                } else if self.receptor_presente {
                    ModoK86::ReceptorDormindo
                } else {
                    ModoK86::SemLigacao
                }
            }
        }
    }

    pub fn carga_completa(&self) -> bool {
        self.cabo_presente() && self.bateria == Some(100)
    }

    pub fn carregando(&self) -> bool {
        (self.cabo_presente() && self.bateria != Some(100)) || self.inferido
    }

    #[allow(dead_code)]
    pub fn inferido(&self) -> bool {
        self.inferido
    }

    /// Rótulo combinado único, chave em português para o i18n,
    /// usado igual em pílula, menu, tela e bandeja.
    pub fn rotulo(&self, agora_ms: u64) -> &'static str {
        match self.modo(agora_ms) {
            ModoK86::Receptor => {
                if self.carga_completa() {
                    "receptor 2,4 GHz carga completa pelo cabo"
                } else if self.carregando() {
                    "receptor 2,4 GHz carregando pelo cabo"
                } else {
                    "receptor 2,4 GHz"
                }
            }
            ModoK86::Cabo => {
                if self.carga_completa() {
                    "cabo USB carga completa"
                } else if self.carregando() {
                    "cabo USB carregando"
                } else {
                    "cabo USB"
                }
            }
            ModoK86::CaboSemConfirmar => "cabo presente, modo não confirmado",
            ModoK86::ReceptorDormindo => "receptor presente, teclado dormindo",
            ModoK86::SemLigacao => {
                if self.inferido {
                    "carregando, cabo não enumerado"
                } else {
                    "sem ligação"
                }
            }
        }
    }

    /// Diagnóstico copiável com as evidências separadas, cada
    /// uma com fonte, sequência e hora, e o estado final.
    pub fn diagnostico(&self, agora_ms: u64) -> String {
        format!(
            "K86 máquina de estados: modo {:?}, rótulo {}, cabo confirmado {}, candidato {:?}, carregando {}, inferido {}\nPIDs 3151 enumerados: {}\n{}\n{}\n{}\n{}",
            self.modo(agora_ms),
            self.rotulo(agora_ms),
            self.cabo_presente(),
            self.cabo_candidato,
            self.carregando(),
            self.inferido,
            if self.pids.is_empty() { "nenhum" } else { &self.pids },
            self.evidencia_cabo,
            self.evidencia_receptor,
            self.evidencia_sessao,
            self.evidencia_bateria,
        )
    }
}

/// Progresso do envio de imagem ou GIF para a tela TFT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgressoImagem {
    pub quadro: usize,
    pub quadros: usize,
    pub pagina: usize,
    pub paginas: usize,
}

impl ProgressoImagem {
    /// Percentual de 0 a 100 pelo total de páginas de todos os
    /// quadros, função pura para testar sem teclado.
    pub fn percentual(&self) -> u8 {
        let total = self.quadros.max(1) * self.paginas.max(1);
        let feito =
            self.quadro.min(self.quadros) * self.paginas.max(1) + self.pagina.min(self.paginas);
        ((feito * 100) / total).min(100) as u8
    }
}

/// Slots documentados da YC3121: índice e nome da tecla física.
const SLOT_LABELS_YC3121: &[(u8, &str)] = &[
    (0, "Esc"),
    (1, "`"),
    (2, "Tab"),
    (3, "Caps"),
    (4, "LShift"),
    (5, "LCtrl"),
    (6, "F1"),
    (7, "1"),
    (8, "Q"),
    (9, "A"),
    (10, "\\ (extra)"),
    (12, "F2"),
    (13, "2"),
    (14, "W"),
    (15, "S"),
    (16, "Z"),
    (17, "LWin"),
    (18, "F3"),
    (19, "3"),
    (20, "E"),
    (21, "D"),
    (22, "X"),
    (23, "LAlt"),
    (24, "F4"),
    (25, "4"),
    (26, "R"),
    (27, "F"),
    (28, "C"),
    (30, "F5"),
    (31, "5"),
    (32, "T"),
    (33, "G"),
    (34, "V"),
    (36, "F6"),
    (37, "6"),
    (38, "Y"),
    (39, "H"),
    (40, "B"),
    (41, "Space"),
    (42, "F7"),
    (43, "7"),
    (44, "U"),
    (45, "J"),
    (46, "N"),
    (48, "F8"),
    (49, "8"),
    (50, "I"),
    (51, "K"),
    (52, "M"),
    (54, "F9"),
    (55, "9"),
    (56, "O"),
    (57, "L"),
    (58, ","),
    (59, "RAlt"),
    (60, "F10"),
    (61, "0"),
    (62, "P"),
    (63, ";"),
    (64, "."),
    (65, "Fn"),
    (66, "F11"),
    (67, "-"),
    (68, "["),
    (69, "'"),
    (70, "/"),
    (71, "Menu"),
    (72, "F12"),
    (73, "="),
    (74, "]"),
    (75, "Usage 50"),
    (76, "RShift"),
    (77, "RCtrl"),
    (78, "Mute"),
    (79, "Backspace"),
    (80, "\\"),
    (81, "Enter"),
    (83, "Left"),
    (84, "PrtSc"),
    (85, "Ins"),
    (86, "Del"),
    (87, "Pause"),
    (88, "Up"),
    (89, "Down"),
    (90, "ScrLk"),
    (91, "Home"),
    (92, "End"),
    (93, "PgUp"),
    (94, "PgDn"),
    (95, "Right"),
    (96, "Vol-"),
    (97, "Vol+"),
];

/// Slots documentados da YC3123: índice e nome da tecla física.
const SLOT_LABELS_YC3123: &[(u8, &str)] = &[
    (0, "Esc"),
    (1, "`"),
    (2, "Tab"),
    (3, "Caps"),
    (4, "LShift"),
    (5, "LCtrl"),
    (7, "1"),
    (8, "Q"),
    (9, "A"),
    (11, "LWin"),
    (12, "F1"),
    (13, "2"),
    (14, "W"),
    (15, "S"),
    (16, "Z"),
    (17, "LAlt"),
    (18, "F2"),
    (19, "3"),
    (20, "E"),
    (21, "D"),
    (22, "X"),
    (24, "F3"),
    (25, "4"),
    (26, "R"),
    (27, "F"),
    (28, "C"),
    (30, "F4"),
    (31, "5"),
    (32, "T"),
    (33, "G"),
    (34, "V"),
    (36, "F5"),
    (37, "6"),
    (38, "Y"),
    (39, "H"),
    (40, "B"),
    (41, "Space"),
    (42, "F6"),
    (43, "7"),
    (44, "U"),
    (45, "J"),
    (46, "N"),
    (48, "F7"),
    (49, "8"),
    (50, "I"),
    (51, "K"),
    (52, "M"),
    (54, "F8"),
    (55, "9"),
    (56, "O"),
    (57, "L"),
    (58, ","),
    (60, "F9"),
    (61, "0"),
    (62, "P"),
    (63, ";"),
    (64, "."),
    (65, "RAlt"),
    (66, "F10"),
    (67, "-"),
    (68, "["),
    (69, "'"),
    (70, "/"),
    (71, "Fn"),
    (72, "F11"),
    (73, "="),
    (74, "]"),
    (77, "Menu"),
    (78, "F12"),
    (79, "Backspace"),
    (80, "\\"),
    (81, "Enter"),
    (82, "RShift"),
    (83, "RCtrl"),
    (85, "PrtSc"),
    (86, "Ins"),
    (87, "Del"),
    (89, "Left"),
    (91, "ScrLk"),
    (92, "Home"),
    (93, "End"),
    (94, "Up"),
    (95, "Down"),
    (96, "Mute"),
    (97, "Pause"),
    (98, "PgUp"),
    (99, "PgDn"),
    (101, "Right"),
    (102, "Vol-"),
    (103, "Vol+"),
];

/// Tabela de slots da família, na ordem dos índices.
pub fn slot_labels(family: Family) -> &'static [(u8, &'static str)] {
    match family {
        Family::Yc3121 => SLOT_LABELS_YC3121,
        Family::Yc3123 => SLOT_LABELS_YC3123,
    }
}

// ----------------------------------------------------------------
// Pacotes: montagem e leitura, sem tocar no aparelho. Tudo aqui é
// função pura para dar para testar sem teclado ligado.
// ----------------------------------------------------------------

/// Pacote de 64 bytes, sem o report ID.
pub(crate) type Packet = [u8; PACKET_LEN];

/// Checksum Bit7: byte 7 igual a 255 menos a soma dos bytes 0 a 6.
fn checksum_bit7(packet: &Packet) -> u8 {
    let sum: u32 = packet[0..=6].iter().map(|&b| b as u32).sum();
    (255 - (sum & 0xFF)) as u8
}

/// Checksum Bit8, o da iluminação: byte 8 igual a 255 menos a soma
/// dos bytes 0 a 7, porque o RGB ocupa os bytes 5, 6 e 7.
fn checksum_bit8(packet: &Packet) -> u8 {
    let sum: u32 = packet[0..=7].iter().map(|&b| b as u32).sum();
    (255 - (sum & 0xFF)) as u8
}

fn with_bit7(mut packet: Packet) -> Packet {
    packet[7] = checksum_bit7(&packet);
    packet
}

fn with_bit8(mut packet: Packet) -> Packet {
    packet[8] = checksum_bit8(&packet);
    packet
}

fn packet(opcode: u8) -> Packet {
    let mut packet = [0u8; PACKET_LEN];
    packet[0] = opcode;
    packet
}

fn put_u16_le(packet: &mut Packet, offset: usize, value: u16) {
    packet[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn get_u16_le(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// Pacote de leitura do id de firmware, igual nas duas famílias.
fn firmware_id_packet() -> Packet {
    with_bit7(packet(0x8F))
}

/// Id de firmware da resposta do 0x8F: u32 little-endian nos
/// bytes 1 a 4.
fn parse_firmware_id(response: &Packet) -> u32 {
    u32::from_le_bytes([response[1], response[2], response[3], response[4]])
}

/// Versão de firmware. YC3121: opcode 0x80, versão nos bytes 1 e 2
/// com o alto no byte 2. YC3123: vem na própria resposta do 0x8F,
/// bytes 7 e 8 com o alto no byte 8.
fn parse_firmware_version(family: Family, response: &Packet) -> u16 {
    match family {
        Family::Yc3121 => ((response[2] as u16) << 8) | response[1] as u16,
        Family::Yc3123 => ((response[8] as u16) << 8) | response[7] as u16,
    }
}

fn profile_read_packet(family: Family) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x85,
        Family::Yc3123 => 0x84,
    };
    with_bit7(packet(opcode))
}

fn profile_write_packet(family: Family, profile: u8) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x05,
        Family::Yc3123 => 0x04,
    };
    let mut packet = packet(opcode);
    packet[1] = profile;
    with_bit7(packet)
}

fn debounce_read_packet(family: Family) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x91,
        Family::Yc3123 => 0x86,
    };
    with_bit7(packet(opcode))
}

fn parse_debounce(family: Family, response: &Packet) -> u8 {
    match family {
        Family::Yc3121 => response[2],
        Family::Yc3123 => response[1],
    }
}

fn debounce_write_packet(family: Family, ms: u8) -> Packet {
    match family {
        Family::Yc3121 => {
            let mut packet = packet(0x11);
            packet[1] = 0;
            packet[2] = ms;
            with_bit7(packet)
        }
        Family::Yc3123 => {
            let mut packet = packet(0x06);
            packet[1] = ms;
            with_bit7(packet)
        }
    }
}

fn sleep_read_packet(family: Family) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x92,
        Family::Yc3123 => 0x91,
    };
    with_bit7(packet(opcode))
}

/// Sono na escrita: os quatro tempos em u16 little-endian nos
/// bytes 8 a 15, nas duas famílias. Só o opcode muda.
pub(crate) fn sleep_write_packet(family: Family, sleep: &Sleep) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x12,
        Family::Yc3123 => 0x11,
    };
    let mut packet = packet(opcode);
    for (i, value) in sleep.values().iter().enumerate() {
        put_u16_le(&mut packet, 8 + i * 2, *value);
    }
    with_bit7(packet)
}

/// Sono na leitura: YC3121 devolve os tempos nos bytes 1 a 8 e a
/// YC3123 nos bytes 8 a 15, sempre u16 little-endian na mesma
/// ordem da escrita.
pub(crate) fn parse_sleep(family: Family, response: &Packet) -> Sleep {
    let base = match family {
        Family::Yc3121 => 1,
        Family::Yc3123 => 8,
    };
    let mut values = [0u16; 4];
    for (i, value) in values.iter_mut().enumerate() {
        *value = get_u16_le(response, base + i * 2);
    }
    Sleep::from_values(values)
}

fn lighting_read_packet(side: bool) -> Packet {
    with_bit7(packet(if side { 0x88 } else { 0x87 }))
}

/// Pacote de escrita da iluminação: opcode, modo, byte de
/// velocidade, brilho, opção e tipo de cor, RGB e checksum Bit8
/// no byte 8. A velocidade principal é invertida no fio e a
/// lateral não. Tipo de cor 7 é cor própria e 8 é arco-íris. No
/// modo personalizado 13 o nibble do tipo vai 0 e o RGB vai fixo
/// em 00 C8 C8. Branco puro FFFFFF vira FAFFFA na escrita.
pub(crate) fn lighting_write_packet(family: Family, side: bool, lighting: &Lighting) -> Packet {
    let mut packet = packet(if side { 0x08 } else { 0x07 });
    packet[1] = lighting.mode;
    packet[2] = if side {
        lighting.speed.min(3)
    } else {
        family
            .lighting_speed_byte_max()
            .saturating_sub(lighting.speed.min(4))
    };
    packet[3] = lighting.brightness.min(4);
    let option = (lighting.option & 0x0F) << 4;
    if lighting.mode == LIGHTING_MODE_CUSTOM {
        packet[4] = option;
        packet[5] = 0x00;
        packet[6] = 0xC8;
        packet[7] = 0xC8;
    } else {
        match lighting.color {
            Some((r, g, b)) => {
                packet[4] = option | 7;
                let (r, g, b) = if (r, g, b) == (0xFF, 0xFF, 0xFF) {
                    (0xFA, 0xFF, 0xFA)
                } else {
                    (r, g, b)
                };
                packet[5] = r;
                packet[6] = g;
                packet[7] = b;
            }
            None => {
                packet[4] = option | 8;
            }
        }
    }
    with_bit8(packet)
}

/// Iluminação da resposta de leitura, no mesmo desenho do pacote
/// de escrita. FAFFFA volta a ser branco puro FFFFFF.
pub(crate) fn parse_lighting(family: Family, side: bool, response: &Packet) -> Lighting {
    let mode = response[1];
    let speed = if side {
        response[2].min(3)
    } else {
        family
            .lighting_speed_byte_max()
            .saturating_sub(response[2])
            .min(4)
    };
    let color_type = response[4] & 0x0F;
    let rgb = (response[5], response[6], response[7]);
    let color = if color_type == 8 {
        None
    } else if rgb == (0xFA, 0xFF, 0xFA) {
        Some((0xFF, 0xFF, 0xFF))
    } else {
        Some(rgb)
    };
    Lighting {
        mode,
        speed,
        brightness: response[3].min(4),
        color,
        option: response[4] >> 4,
    }
}

/// O que a leitura de volta deve mostrar depois de gravar esta
/// iluminação. No modo personalizado a cor volta fixa, então a
/// comparação usa o valor normalizado e não o pedido cru.
fn expected_lighting(lighting: &Lighting) -> Lighting {
    let mut expected = *lighting;
    if expected.mode == LIGHTING_MODE_CUSTOM {
        expected.color = Some((0x00, 0xC8, 0xC8));
    }
    expected
}

fn options_read_packet(family: Family) -> Packet {
    match family {
        Family::Yc3121 => {
            let mut packet = packet(0x86);
            packet[1] = 0;
            with_bit7(packet)
        }
        Family::Yc3123 => with_bit7(packet(0x89)),
    }
}

fn parse_options(family: Family, response: &Packet) -> Options {
    match family {
        Family::Yc3121 => Options {
            flags: Some(response[2]),
            fn_layer: Some(response[3]),
            power: Some(response[4]),
            ..Options::default()
        },
        Family::Yc3123 => Options {
            system_os: Some(response[1]),
            fn_layer: Some(response[2]),
            anti_ghosting: Some(response[3]),
            rapid_trigger: Some(response[4]),
            wasd_swap: Some(response[5]),
            ..Options::default()
        },
    }
}

/// Baixo consumo da YC3123: leitura separada, opcode 0x85 com o
/// valor no byte 1 da resposta.
fn low_power_read_packet() -> Packet {
    with_bit7(packet(0x85))
}

/// Escrita das opções a partir dos valores já mesclados com a
/// leitura atual. YC3121: 06 00 flags fn energia, com o bit 1 das
/// flags sempre 0. YC3123: 09 00 fn anti-ghosting rapid trigger
/// WASD. Sistema e baixo consumo da YC3123 não têm escrita
/// documentada e não entram aqui.
#[cfg(test)]
fn options_write_packet(family: Family, merged: &Options) -> Packet {
    match family {
        Family::Yc3121 => {
            let mut packet = packet(0x06);
            packet[1] = 0;
            packet[2] = merged.flags.unwrap_or(0) & !0x02;
            packet[3] = merged.fn_layer.unwrap_or(0);
            packet[4] = merged.power.unwrap_or(0);
            with_bit7(packet)
        }
        Family::Yc3123 => {
            let mut packet = packet(0x09);
            packet[1] = 0;
            packet[2] = merged.fn_layer.unwrap_or(0);
            packet[3] = merged.anti_ghosting.unwrap_or(0);
            packet[4] = merged.rapid_trigger.unwrap_or(0);
            packet[5] = merged.wasd_swap.unwrap_or(0);
            with_bit7(packet)
        }
    }
}

/// Página da matriz de teclas. YC3121: 89 perfil página, e 90 na
/// camada Fn. YC3123: 8A perfil FF página 00, e na Fn 90 sistema
/// perfil FF página.
fn matrix_read_packet(
    family: Family,
    profile: u8,
    fn_layer: bool,
    system_os: u8,
    page: u8,
) -> Packet {
    let mut packet = match (family, fn_layer) {
        (Family::Yc3121, false) => {
            let mut packet = packet(0x89);
            packet[1] = profile;
            packet[2] = page;
            packet
        }
        (Family::Yc3121, true) => {
            let mut packet = packet(0x90);
            packet[1] = profile;
            packet[2] = page;
            packet
        }
        (Family::Yc3123, false) => {
            let mut packet = packet(0x8A);
            packet[1] = profile;
            packet[2] = 0xFF;
            packet[3] = page;
            packet[4] = 0;
            packet
        }
        (Family::Yc3123, true) => {
            let mut packet = packet(0x90);
            packet[1] = system_os;
            packet[2] = profile;
            packet[3] = 0xFF;
            packet[4] = page;
            packet
        }
    };
    packet[7] = checksum_bit7(&packet);
    packet
}

/// Escrita de uma tecla só, com a ação nos bytes 8 a 11. YC3121:
/// 13 perfil slot na matriz comum e 15 na Fn. YC3123: 0A perfil
/// slot 00 00 01 00 na comum e 10 sistema perfil slot na Fn, com
/// o mesmo miolo deslocado pelo byte de sistema.
fn key_write_packet(
    family: Family,
    profile: u8,
    fn_layer: bool,
    system_os: u8,
    slot: u8,
    action: [u8; 4],
) -> Packet {
    let mut packet = match (family, fn_layer) {
        (Family::Yc3121, false) => {
            let mut packet = packet(0x13);
            packet[1] = profile;
            packet[2] = slot;
            packet
        }
        (Family::Yc3121, true) => {
            let mut packet = packet(0x15);
            packet[1] = profile;
            packet[2] = slot;
            packet
        }
        (Family::Yc3123, false) => {
            let mut packet = packet(0x0A);
            packet[1] = profile;
            packet[2] = slot;
            packet[5] = 1;
            packet
        }
        (Family::Yc3123, true) => {
            let mut packet = packet(0x10);
            packet[1] = system_os;
            packet[2] = profile;
            packet[3] = slot;
            packet[5] = 1;
            packet
        }
    };
    packet[8..12].copy_from_slice(&action);
    with_bit7(packet)
}

/// Página das cores por tecla. YC3121: 8C 00 página. YC3123: 8C
/// perfil FF página.
fn per_key_read_packet(family: Family, profile: u8, page: u8) -> Packet {
    let mut packet = packet(0x8C);
    match family {
        Family::Yc3121 => {
            packet[1] = 0;
            packet[2] = page;
        }
        Family::Yc3123 => {
            packet[1] = profile;
            packet[2] = 0xFF;
            packet[3] = page;
        }
    }
    with_bit7(packet)
}

/// Página de escrita das cores por tecla, com 56 bytes de dados
/// nos bytes 8 a 63. YC3121: 0C 00 80 01 página, onde 80 01 é o
/// total de 384 bytes em little-endian. YC3123: 0C perfil FF
/// página tamanho última. Registro de incerteza: a documentação
/// fala em total anunciado de 378 na YC3123, que não fecha com os
/// 384 bytes dos 128 slots. Aqui o tamanho anunciado é o da
/// página, 56 nas cheias e 42 na última, e a leitura de volta é
/// quem confirma o que entrou.
fn per_key_write_packet(family: Family, profile: u8, page: u8, data: &[u8], last: bool) -> Packet {
    let mut packet = packet(0x0C);
    match family {
        Family::Yc3121 => {
            packet[1] = 0;
            packet[2] = 0x80;
            packet[3] = 0x01;
            packet[4] = page;
        }
        Family::Yc3123 => {
            packet[1] = profile;
            packet[2] = 0xFF;
            packet[3] = page;
            packet[4] = data.len().min(PAGE_DATA) as u8;
            packet[5] = last as u8;
        }
    }
    let copy = data.len().min(PAGE_DATA);
    packet[8..8 + copy].copy_from_slice(&data[..copy]);
    with_bit7(packet)
}

/// Bloco de macro de 256 bytes: repetições em u16 little-endian,
/// eventos em seguida e terminador de 4 zeros. Evento com atraso
/// de 1 a 127 ms vai em 2 bytes, código e atraso com o bit alto
/// marcando apertando. Atraso 0 ou maior que 127 vai em 4 bytes,
/// código, marcador 0x80 apertando ou 0x00 soltando e o atraso em
/// u16 little-endian. O atraso 0 usa a forma longa porque a curta
/// colidiria com o marcador.
pub(crate) fn encode_macro_block(repeat: u16, events: &[MacroEvent]) -> Result<[u8; 256], String> {
    let mut block = [0u8; 256];
    block[0..2].copy_from_slice(&repeat.to_le_bytes());
    let mut pos = 2usize;
    for event in events {
        if event.code == 0 {
            return Err("evento de macro com código 0 não é gravável".into());
        }
        if (1..=127).contains(&event.delay_ms) {
            if pos + 2 + 4 > block.len() {
                return Err("a macro não cabe no bloco de 256 bytes".into());
            }
            block[pos] = event.code;
            block[pos + 1] = event.delay_ms as u8 | if event.pressed { 0x80 } else { 0 };
            pos += 2;
        } else {
            if pos + 4 + 4 > block.len() {
                return Err("a macro não cabe no bloco de 256 bytes".into());
            }
            block[pos] = event.code;
            block[pos + 1] = if event.pressed { 0x80 } else { 0x00 };
            block[pos + 2..pos + 4].copy_from_slice(&event.delay_ms.to_le_bytes());
            pos += 4;
        }
    }
    // O resto já é zero, o que inclui o terminador de 4 zeros.
    Ok(block)
}

/// Leitura de um bloco de macro. Para no terminador de 4 zeros, no
/// código 0 ou no fim do bloco, o que vier primeiro. Devolve as
/// repetições, os eventos e se o terminador foi achado, para quem
/// chama saber se a leitura pode estar cortada.
pub(crate) fn decode_macro_block(block: &[u8]) -> (u16, Vec<MacroEvent>, bool) {
    if block.len() < 2 {
        return (0, Vec::new(), false);
    }
    let repeat = get_u16_le(block, 0);
    let mut events = Vec::new();
    let mut pos = 2usize;
    loop {
        if pos + 4 <= block.len() && block[pos..pos + 4] == [0, 0, 0, 0] {
            return (repeat, events, true);
        }
        if pos + 2 > block.len() || block[pos] == 0 {
            return (repeat, events, false);
        }
        let code = block[pos];
        let marker = block[pos + 1];
        if marker == 0x80 || marker == 0x00 {
            if pos + 4 > block.len() {
                return (repeat, events, false);
            }
            events.push(MacroEvent {
                code,
                pressed: marker == 0x80,
                delay_ms: get_u16_le(block, pos + 2),
            });
            pos += 4;
        } else {
            events.push(MacroEvent {
                code,
                pressed: marker & 0x80 != 0,
                delay_ms: (marker & 0x7F) as u16,
            });
            pos += 2;
        }
    }
}

fn macro_read_packet(index: u8, page: u8) -> Packet {
    let mut packet = packet(0x8B);
    packet[1] = index;
    packet[2] = page;
    with_bit7(packet)
}

/// Página de escrita de macro, com 56 bytes de dados nos bytes 8
/// a 63. YC3121: 16 índice página 38 última. YC3123: 0B índice
/// página 38 última. O 0x38 é 56, o tamanho da página.
fn macro_write_packet(family: Family, index: u8, page: u8, data: &[u8], last: bool) -> Packet {
    let opcode = match family {
        Family::Yc3121 => 0x16,
        Family::Yc3123 => 0x0B,
    };
    let mut packet = packet(opcode);
    packet[1] = index;
    packet[2] = page;
    packet[3] = 0x38;
    packet[4] = last as u8;
    let copy = data.len().min(PAGE_DATA);
    packet[8..8 + copy].copy_from_slice(&data[..copy]);
    with_bit7(packet)
}

/// Anúncio de um quadro da tela: A5 quadro total atraso tamanho
/// baixo, tamanho médio, 00, checksum, caixa nos bytes 8 a 15 com
/// x, y, largura e altura em u16 little-endian, e o tamanho alto
/// nos bytes 16 e 17.
fn screen_announce_packet(
    frame_index: u8,
    frame_count: u8,
    frame_delay: u8,
    frame: &ScreenFrame,
) -> Packet {
    let mut packet = packet(0xA5);
    let len = frame.rgb565_be_col_major.len() as u32;
    packet[1] = frame_index;
    packet[2] = frame_count;
    packet[3] = frame_delay;
    packet[4] = (len & 0xFF) as u8;
    packet[5] = ((len >> 8) & 0xFF) as u8;
    packet[6] = 0;
    // Caixa da imagem na fonte aberta: esquerda, topo, direita e
    // baixo com o byte baixo nos bytes 8 a 11 e o alto nos 12 a
    // 15. Quadro inteiro: esquerda e topo zero, direita e baixo
    // no tamanho do quadro. Gravar largura e altura como u16 nos
    // bytes 12 e 14 punha a caixa errada no fio.
    packet[8] = 0;
    packet[9] = 0;
    packet[10] = (frame.width & 0xFF) as u8;
    packet[11] = (frame.height & 0xFF) as u8;
    packet[12] = (frame.width >> 8) as u8;
    packet[13] = (frame.height >> 8) as u8;
    packet[14] = 0;
    packet[15] = 0;
    packet[16] = ((len >> 16) & 0xFF) as u8;
    packet[17] = ((len >> 24) & 0xFF) as u8;
    with_bit7(packet)
}

/// Página de dados da tela: 25 quadro total atraso página baixa,
/// página alta, tamanho, checksum e 56 bytes de dados.
fn screen_data_packet(
    frame_index: u8,
    frame_count: u8,
    frame_delay: u8,
    page: u16,
    data: &[u8],
) -> Packet {
    let mut packet = packet(0x25);
    packet[1] = frame_index;
    packet[2] = frame_count;
    packet[3] = frame_delay;
    put_u16_le(&mut packet, 4, page);
    packet[6] = data.len().min(PAGE_DATA) as u8;
    let copy = data.len().min(PAGE_DATA);
    packet[8..8 + copy].copy_from_slice(&data[..copy]);
    with_bit7(packet)
}

/// Relógio da tela: 28, ano alto no byte 8 e baixo no byte 9, mês
/// no 10, dia no 11 e hora, minuto e segundo nos bytes 12 a 14.
fn screen_clock_packet(clock: &ScreenClock) -> Packet {
    let mut packet = packet(0x28);
    packet[8] = (clock.year >> 8) as u8;
    packet[9] = (clock.year & 0xFF) as u8;
    packet[10] = clock.month;
    packet[11] = clock.day;
    packet[12] = clock.hour;
    packet[13] = clock.minute;
    packet[14] = clock.second;
    with_bit7(packet)
}

/// Estatísticas da tela: 22, disco livre e total em GB nos bytes
/// 8 a 11, memória usada e total nos bytes 12 a 15, CPU em
/// percentual no byte 16, temperatura no 17 e rede enviada e
/// recebida em GB nos bytes 18 a 21. Tudo u16 little-endian.
fn screen_stats_packet(stats: &ScreenStats) -> Packet {
    let mut packet = packet(0x22);
    put_u16_le(&mut packet, 8, stats.disk_free_gb);
    put_u16_le(&mut packet, 10, stats.disk_total_gb);
    put_u16_le(&mut packet, 12, stats.memory_used_gb);
    put_u16_le(&mut packet, 14, stats.memory_total_gb);
    packet[16] = stats.cpu_percent;
    packet[17] = stats.cpu_temp_c;
    put_u16_le(&mut packet, 18, stats.network_sent_gb);
    put_u16_le(&mut packet, 20, stats.network_received_gb);
    with_bit7(packet)
}

fn screen_erase_packet() -> Packet {
    with_bit7(packet(0xAC))
}

// ----------------------------------------------------------------
// Transporte e leitura do aparelho.
// ----------------------------------------------------------------

fn pause() {
    std::thread::sleep(Duration::from_millis(PAUSE_MS));
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Envia um pacote como relatório de recurso com report ID 0:
/// buffer de 65 bytes, 0x00 na frente e o pacote de 64 atrás.
fn send_packet(dev: &HidDevice, packet: &Packet) -> Result<(), String> {
    send_packet_com_pausa(dev, packet, PAUSE_MS)
}

/// Envio com pausa escolhida: página de imagem 0x25 espera só
/// 1 ms antes de cada envio na fonte aberta, sem ler resposta.
/// Com a pausa comum de 10 ms e leitura de eco a cada página,
/// um quadro de 1158 páginas levava dezenas de segundos e o
/// programa parecia travado.
fn send_packet_com_pausa(dev: &HidDevice, packet: &Packet, pausa_ms: u64) -> Result<(), String> {
    let mut buf = [0u8; PACKET_LEN + 1];
    buf[0] = 0;
    buf[1..].copy_from_slice(packet);
    std::thread::sleep(Duration::from_millis(pausa_ms));
    dev.send_feature_report(&buf)
        .map(|_| ())
        .map_err(|e| format!("envio falhou: {e}"))
}

/// Lê a resposta e confere o eco do opcode. O hidapi pode devolver
/// o buffer com o report ID na frente ou já sem ele conforme a
/// plataforma, então os dois desenhos são aceitos: o que decide é
/// onde o opcode ecoado está. O tamanho devolvido nunca passa do
/// buffer.
fn read_response(dev: &HidDevice, opcode: u8) -> Result<Packet, String> {
    let mut buf = [0u8; PACKET_LEN + 1];
    buf[0] = 0;
    pause();
    let n = dev
        .get_feature_report(&mut buf)
        .map_err(|e| format!("leitura falhou: {e}"))?;
    parse_response_buffer(&buf, n, opcode)
}

/// Recorte puro da resposta, separado para testar os limites sem
/// teclado: `n` de fora nunca passa do buffer (o hidapi no Windows
/// já devolveu n maior que o buffer no mouse), resposta curta com
/// eco volta completada com zeros e sem eco é erro, nunca pânico.
fn parse_response_buffer(buf: &[u8], n: usize, opcode: u8) -> Result<Packet, String> {
    let fim = n.min(buf.len());
    let mut response = [0u8; PACKET_LEN];
    if fim >= 2 && buf[1] == opcode {
        let copy = (fim - 1).min(PACKET_LEN);
        response[..copy].copy_from_slice(&buf[1..1 + copy]);
        Ok(response)
    } else if fim >= 1 && buf[0] == opcode {
        let copy = fim.min(PACKET_LEN);
        response[..copy].copy_from_slice(&buf[..copy]);
        Ok(response)
    } else {
        Err(format!(
            "resposta sem o eco do opcode {opcode:02X}: {}",
            hex(&buf[..fim.min(16)])
        ))
    }
}

/// Envia e lê a resposta ecoada.
fn transact(dev: &HidDevice, packet: &Packet) -> Result<Packet, String> {
    send_packet(dev, packet)?;
    read_response(dev, packet[0])
}

/// Espera o fim da gravação depois de uma escrita: pausa da
/// família e consultas repetidas ao 0x8F até duas seguidas
/// responderem rápido, abaixo de 60 ms, com teto de 4 segundos.
/// Vale nas duas famílias por segurança, mesmo onde a gravação
/// costuma ser rápida.
fn wait_flash(dev: &HidDevice, family: Family) -> Result<(), String> {
    std::thread::sleep(family.write_pause());
    let deadline = Instant::now() + FLASH_WAIT_MAX;
    let mut fast = 0u8;
    let mut last_error = String::new();
    while Instant::now() < deadline {
        let started = Instant::now();
        match transact(dev, &firmware_id_packet()) {
            Ok(_) => {
                if started.elapsed() < FLASH_FAST_QUERY {
                    fast += 1;
                    if fast >= 2 {
                        return Ok(());
                    }
                } else {
                    fast = 0;
                }
            }
            Err(e) => {
                fast = 0;
                last_error = e;
            }
        }
    }
    Err(format!(
        "o teclado não confirmou o fim da gravação em 4 segundos. {last_error}"
    ))
}

/// Trava de escrita, função pura para testar: só grava se o id de
/// firmware for um dos documentados E a família do id for a mesma
/// do pid enumerado. Id de uma família num pid da outra é sinal de
/// aparelho ou leitura estranha, e opcode da família errada não
/// sai daqui.
fn write_allowed(firmware_id: u32, pid_family: Family) -> bool {
    pid_family.expected_firmware_id() == firmware_id
}

/// Sessão aberta com o teclado identificado pelo 0x8F.
struct Session {
    dev: HidDevice,
    transport: Transport,
    family: Family,
    /// Família do pid enumerado, só no cabo. No receptor o pid é
    /// do receptor e não diz a família do teclado.
    pid_family: Option<Family>,
    firmware_id: u32,
    /// Ponte do receptor já inicializada nesta sessão.
    receiver_ready: std::cell::Cell<bool>,
    /// Resposta do 0x8F guardada, porque a versão da YC3123 vem
    /// nela.
    id_response: Packet,
    diagnostic: Vec<String>,
}

impl Session {
    /// Trava de escrita: só os ids documentados gravam, e só na
    /// família do pid. Id fora disso, ou de outra família, lê mas
    /// não escreve nada.
    fn check_write_allowed(&self) -> Result<(), String> {
        match self.transport {
            Transport::Cable => {
                let pid_family = self.pid_family.expect("cabo tem família do pid");
                if write_allowed(self.firmware_id, pid_family) {
                    Ok(())
                } else {
                    Err(format!(
                        "não gravei nada: o id de firmware {} não fecha com o pid da família {} (documentados: 1168 na YC3121 e 2730 na YC3123)",
                        self.firmware_id,
                        pid_family.label()
                    ))
                }
            }
            // Pelo receptor só a YC3121 de id 1168 tem prova ao
            // vivo em fonte aberta. A YC3123 lê pelo receptor,
            // mas gravar nela sem fio espera comparação com o
            // cabo no aparelho real.
            Transport::Receiver => {
                if self.firmware_id == FIRMWARE_ID_YC3121 {
                    Ok(())
                } else {
                    Err(format!(
                        "não gravei nada pelo receptor: o id de firmware {} não é o 1168 da YC3121, único com prova aberta sem fio. Ligue o cabo USB para gravar.",
                        self.firmware_id
                    ))
                }
            }
        }
    }

    /// Função sem prova pelo receptor fica pelo cabo, com aviso
    /// honesto em vez de tentativa silenciosa.
    fn require_cable(&self, funcao: &str) -> Result<(), String> {
        if self.transport == Transport::Receiver {
            Err(format!(
                "{funcao} pelo receptor 2,4 GHz ainda não tem prova no aparelho real, então não tentei. Ligue o cabo USB para usar."
            ))
        } else {
            Ok(())
        }
    }

    fn query(&self, packet: &Packet) -> Result<Packet, String> {
        match self.transport {
            Transport::Cable => transact(&self.dev, packet),
            Transport::Receiver => receiver_query(&self.dev, packet, &self.receiver_ready),
        }
    }

    /// Envio sem esperar eco, para comando que a fonte aberta
    /// mostra sem resposta: relógio 0x28 e estatísticas 0x22.
    /// Ler depois deles devolve o eco velho do comando anterior,
    /// o 0x8F da identificação, e dar isso como recusa era o erro
    /// das estatísticas na tela. No receptor, envio pela ponte.
    fn send_only(&self, packet: &Packet) -> Result<(), String> {
        match self.transport {
            Transport::Cable => send_packet(&self.dev, packet),
            Transport::Receiver => receiver_send(&self.dev, packet, &self.receiver_ready),
        }
    }

    /// Escrita de configuração de um pacote só: envia, espera o
    /// fim da gravação e devolve o erro do eco, se houve, para o
    /// diagnóstico. Quem chama lê de volta e decide o aviso pelo
    /// valor lido, não pelo eco.
    fn write_and_wait(&self, packet: &Packet) -> Result<Option<String>, String> {
        self.check_write_allowed()?;
        match self.transport {
            Transport::Cable => {
                let echo_error = transact(&self.dev, packet).err();
                wait_flash(&self.dev, self.family)?;
                Ok(echo_error)
            }
            // Escrita pelo receptor é envio único, sem repetir por
            // falta de eco: espera a ponte ficar pronta e quem
            // chama decide pelo valor lido de volta.
            Transport::Receiver => {
                receiver_send(&self.dev, packet, &self.receiver_ready)?;
                std::thread::sleep(self.family.write_pause() + Duration::from_millis(200));
                receiver_wait_write_ready(&self.dev)?;
                Ok(None)
            }
        }
    }
}

/// Status da ponte do receptor, já sem report ID: resposta
/// pronta, bateria, offline, escrita terminada e vínculo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ReceiverStatus {
    response_ready: bool,
    keyboard_battery: u8,
    keyboard_offline: bool,
    write_done: bool,
    link_mask: u8,
}

/// Recorte puro do status F7, com ou sem report ID na frente. O
/// tamanho decide: mais de 64 bytes com zero na frente é report
/// ID, porque sem ele o byte 0 é o sinal de resposta pronta.
fn parse_receiver_bridge_status(buf: &[u8], n: usize) -> Option<ReceiverStatus> {
    let fim = n.min(buf.len());
    let dados = if fim > PACKET_LEN && buf[0] == 0 {
        &buf[1..fim]
    } else {
        &buf[..fim]
    };
    if dados.len() < 7 {
        return None;
    }
    Some(ReceiverStatus {
        response_ready: dados[0] == 1,
        keyboard_battery: dados[1],
        keyboard_offline: dados[3] != 0,
        write_done: dados[5] == 1,
        link_mask: dados[6],
    })
}

fn receiver_control(dev: &HidDevice, byte0: u8, byte1: u8) -> Result<(), String> {
    let mut packet = [0u8; PACKET_LEN];
    packet[0] = byte0;
    packet[1] = byte1;
    send_packet(dev, &packet)?;
    pause();
    Ok(())
}

fn receiver_status(dev: &HidDevice) -> Result<ReceiverStatus, String> {
    let mut command = [0u8; PACKET_LEN + 1];
    command[1] = 0xF7;
    dev.send_feature_report(&command)
        .map_err(|e| format!("status do receptor não saiu: {e}"))?;
    pause();
    let mut buf = [0u8; PACKET_LEN + 1];
    let n = dev
        .get_feature_report(&mut buf)
        .map_err(|e| format!("status do receptor não voltou: {e}"))?;
    parse_receiver_bridge_status(&buf, n)
        .ok_or_else(|| "status do receptor veio curto demais".to_string())
}

/// Inicializa a ponte uma vez por sessão: comprimento RF de 64
/// bytes e alvo teclado. Sem isso o pacote de configuração não
/// chega ao teclado.
fn receiver_init(dev: &HidDevice, ready: &std::cell::Cell<bool>) -> Result<(), String> {
    if ready.get() {
        return Ok(());
    }
    receiver_control(dev, 0xFE, 0x40)?;
    receiver_control(dev, 0xF6, 0x0A)?;
    ready.set(true);
    Ok(())
}

fn receiver_wait_write_ready(dev: &HidDevice) -> Result<ReceiverStatus, String> {
    for _ in 0..200 {
        let status = receiver_status(dev)?;
        if status.keyboard_offline || status.link_mask & 1 == 0 {
            return Err(
                "o teclado está dormindo, desligado ou fora do receptor. Acorde com uma tecla e confira a chave em 2,4 GHz."
                    .into(),
            );
        }
        if status.write_done {
            return Ok(status);
        }
        pause();
    }
    Err("o receptor não ficou pronto para escrever".into())
}

/// Envio único pela ponte: espera escrita pronta, inicializa e
/// manda o pacote do teclado sem esperar eco.
fn receiver_send(
    dev: &HidDevice,
    packet: &Packet,
    ready: &std::cell::Cell<bool>,
) -> Result<(), String> {
    receiver_wait_write_ready(dev)?;
    receiver_init(dev, ready)?;
    send_packet(dev, packet)
}

/// Leitura pela ponte: drena resposta velha, envia, espera o
/// status dizer resposta pronta e busca com FC conferindo o eco.
/// Até três tentativas da transação inteira, como na fonte.
fn receiver_query(
    dev: &HidDevice,
    packet: &Packet,
    ready: &std::cell::Cell<bool>,
) -> Result<Packet, String> {
    let mut last_error = String::new();
    for _ in 0..3 {
        match receiver_query_once(dev, packet, ready) {
            Ok(response) => return Ok(response),
            Err(e) => last_error = e,
        }
    }
    Err(last_error)
}

fn receiver_query_once(
    dev: &HidDevice,
    packet: &Packet,
    ready: &std::cell::Cell<bool>,
) -> Result<Packet, String> {
    // Drena resposta bufferizada de transação anterior.
    if receiver_status(dev)?.response_ready {
        receiver_control(dev, 0xFC, 0)?;
        let mut buf = [0u8; PACKET_LEN + 1];
        let _ = dev.get_feature_report(&mut buf);
    }
    receiver_send(dev, packet, ready)?;
    for _ in 0..50 {
        if receiver_status(dev)?.response_ready {
            receiver_control(dev, 0xFC, 0)?;
            return read_response(dev, packet[0]);
        }
        pause();
    }
    Err(format!(
        "o teclado não respondeu pelo receptor ao opcode {:02X}",
        packet[0]
    ))
}

/// Acha e abre o teclado pelo cabo. Candidatos são os aparelhos 3151:4015 e
/// 3151:5002, com a interface documentada, usage page 0xFFFF,
/// usage 0x02 e interface 2, tentada primeiro. Como no Windows o
/// número da interface nem sempre vem como no descritor, as outras
/// interfaces do mesmo aparelho são tentadas depois, e só vale
/// quem responder ao 0x8F com eco.
fn open_cable_session() -> Result<Session, String> {
    let api = HidApi::new().map_err(|e| format!("hidapi não iniciou: {e}"))?;
    let mut diagnostic: Vec<String> = Vec::new();
    let mut infos: Vec<_> = api
        .device_list()
        .filter(|d| d.vendor_id() == VID && Family::from_pid(d.product_id()).is_some())
        .collect();
    for d in &infos {
        diagnostic.push(format!(
            "aparelho pid {:04X} uso {:04X}:{:04X} interface {} {}",
            d.product_id(),
            d.usage_page(),
            d.usage(),
            d.interface_number(),
            d.product_string().unwrap_or("")
        ));
    }
    if infos.is_empty() {
        diagnostic.push("nenhum aparelho 3151:4015 ou 3151:5002 na lista USB".into());
        return Err(diagnostic.join("\n"));
    }
    infos.sort_by_key(|d| {
        (
            !(d.usage_page() == USAGE_PAGE && d.usage() == USAGE),
            d.interface_number() != INTERFACE,
        )
    });
    for info in infos {
        let pid_family = Family::from_pid(info.product_id()).expect("pid filtrado");
        let dev = match info.open_device(&api) {
            Ok(dev) => dev,
            Err(e) => {
                diagnostic.push(format!(
                    "interface {} não abriu: {e}",
                    info.interface_number()
                ));
                continue;
            }
        };
        match transact(&dev, &firmware_id_packet()) {
            Ok(response) => {
                let firmware_id = parse_firmware_id(&response);
                let family = Family::from_firmware_id(firmware_id).unwrap_or(pid_family);
                diagnostic.push(format!(
                    "identificado: família {} pelo {}, id de firmware {}",
                    family.label(),
                    if Family::from_firmware_id(firmware_id).is_some() {
                        "id"
                    } else {
                        "pid, com id fora do documentado"
                    },
                    firmware_id
                ));
                if family != pid_family {
                    diagnostic.push(format!(
                        "atenção: o pid é da {} mas o id é da {}",
                        pid_family.label(),
                        family.label()
                    ));
                }
                return Ok(Session {
                    dev,
                    transport: Transport::Cable,
                    family,
                    pid_family: Some(pid_family),
                    firmware_id,
                    receiver_ready: std::cell::Cell::new(false),
                    id_response: response,
                    diagnostic,
                });
            }
            Err(e) => {
                diagnostic.push(format!(
                    "interface {} não respondeu ao 8F: {e}",
                    info.interface_number()
                ));
            }
        }
    }
    diagnostic.push("nenhuma interface respondeu ao 8F".into());
    Err(diagnostic.join("\n"))
}

/// Abre pelo receptor 2,4 GHz: só a interface de configuração
/// documentada, status conferido antes de qualquer pacote e
/// família só pelo id do 8F. Offline falha rápido, sem gastar
/// as consultas de espera.
fn open_receiver_session() -> Result<Session, String> {
    let api = HidApi::new().map_err(|e| format!("hidapi não iniciou: {e}"))?;
    let mut diagnostic: Vec<String> = Vec::new();
    let infos: Vec<_> = api
        .device_list()
        .filter(|d| {
            d.vendor_id() == VID
                && d.product_id() == PID_RECEIVER
                && d.usage_page() == USAGE_PAGE
                && d.usage() == USAGE
                && d.interface_number() == INTERFACE
        })
        .collect();
    if infos.is_empty() {
        diagnostic.push("receptor 3151:4011 interface 2 não está no USB".into());
        return Err(diagnostic.join("\n"));
    }
    for info in infos {
        let dev = match info.open_device(&api) {
            Ok(dev) => dev,
            Err(e) => {
                diagnostic.push(format!("receptor não abriu: {e}"));
                continue;
            }
        };
        let status = match receiver_status(&dev) {
            Ok(status) => status,
            Err(e) => {
                diagnostic.push(e);
                continue;
            }
        };
        diagnostic.push(format!(
            "receptor: teclado {}, vínculo {}, bateria {}",
            if status.keyboard_offline {
                "dormindo ou desligado"
            } else {
                "ligado"
            },
            status.link_mask,
            status.keyboard_battery
        ));
        if status.keyboard_offline || status.link_mask & 1 == 0 {
            diagnostic.push(
                "teclado fora do receptor: acorde com uma tecla e confira a chave em 2,4 GHz"
                    .into(),
            );
            continue;
        }
        let ready = std::cell::Cell::new(false);
        match receiver_query(&dev, &firmware_id_packet(), &ready) {
            Ok(response) => {
                let firmware_id = parse_firmware_id(&response);
                let Some(family) = Family::from_firmware_id(firmware_id) else {
                    diagnostic.push(format!(
                        "id de firmware {firmware_id} fora do documentado pelo receptor: sem sessão"
                    ));
                    continue;
                };
                diagnostic.push(format!(
                    "identificado pelo receptor: família {} pelo id {}",
                    family.label(),
                    firmware_id
                ));
                return Ok(Session {
                    dev,
                    transport: Transport::Receiver,
                    family,
                    pid_family: None,
                    firmware_id,
                    receiver_ready: ready,
                    id_response: response,
                    diagnostic,
                });
            }
            Err(e) => diagnostic.push(format!("receptor não respondeu ao 8F: {e}")),
        }
    }
    Err(diagnostic.join("\n"))
}

/// Cabo primeiro, receptor depois, sem troca silenciosa no meio
/// de uma operação: a sessão nasce num transporte só.
fn open_session() -> Result<Session, String> {
    match open_cable_session() {
        Ok(session) => Ok(session),
        Err(cable_diagnostic) => match open_receiver_session() {
            Ok(mut session) => {
                session
                    .diagnostic
                    .insert(0, format!("cabo: {cable_diagnostic}"));
                Ok(session)
            }
            Err(receiver_diagnostic) => Err(format!("{cable_diagnostic}\n{receiver_diagnostic}")),
        },
    }
}

fn read_profile(session: &Session) -> Result<u8, String> {
    let response = session.query(&profile_read_packet(session.family))?;
    Ok(response[1])
}

fn read_lighting(session: &Session, side: bool) -> Result<Lighting, String> {
    let response = session.query(&lighting_read_packet(side))?;
    Ok(parse_lighting(session.family, side, &response))
}

fn read_options(session: &Session) -> Result<Options, String> {
    let response = session.query(&options_read_packet(session.family))?;
    let mut options = parse_options(session.family, &response);
    if session.family == Family::Yc3123 {
        if let Ok(low) = session.query(&low_power_read_packet()) {
            options.low_power = Some(low[1] != 0);
        }
    }
    Ok(options)
}

fn read_sleep(session: &Session) -> Result<Sleep, String> {
    let response = session.query(&sleep_read_packet(session.family))?;
    Ok(parse_sleep(session.family, &response))
}

fn read_debounce(session: &Session) -> Result<u8, String> {
    let response = session.query(&debounce_read_packet(session.family))?;
    Ok(parse_debounce(session.family, &response))
}

/// Matriz de teclas: 8 páginas de 56 bytes de dados, 112 ações de
/// 4 bytes. Slots acima de 111 não voltam nesta leitura.
fn read_matrix(
    session: &Session,
    profile: u8,
    fn_layer: bool,
    system_os: u8,
) -> Result<Vec<KeyBinding>, String> {
    let mut data: Vec<u8> = Vec::with_capacity(8 * PAGE_DATA);
    for page in 0..8u8 {
        let response = session.query(&matrix_read_packet(
            session.family,
            profile,
            fn_layer,
            system_os,
            page,
        ))?;
        data.extend_from_slice(&response[8..8 + PAGE_DATA]);
    }
    let mut keys = Vec::with_capacity(112);
    for slot in 0..112usize {
        let base = slot * 4;
        keys.push(KeyBinding {
            slot: slot as u8,
            action: [data[base], data[base + 1], data[base + 2], data[base + 3]],
        });
    }
    Ok(keys)
}

/// Cores por tecla: 6 páginas de 56 bytes, 112 slots RGB na ordem
/// dos slots. Os slots 112 a 127 não voltam nesta leitura.
fn read_per_key_colors(session: &Session, profile: u8) -> Result<PerKeyColors, String> {
    let mut data: Vec<u8> = Vec::with_capacity(6 * PAGE_DATA);
    for page in 0..6u8 {
        let response = session.query(&per_key_read_packet(session.family, profile, page))?;
        data.extend_from_slice(&response[8..8 + PAGE_DATA]);
    }
    let mut colors = Vec::with_capacity(112);
    for slot in 0..112usize {
        let base = slot * 3;
        colors.push((slot as u8, (data[base], data[base + 1], data[base + 2])));
    }
    Ok(colors)
}

/// Macro: até 4 páginas de 56 bytes, parando quando o terminador
/// aparece. Macro com eventos além de 224 bytes volta cortada, e
/// o diagnóstico de quem chama precisa dizer isso.
fn read_macro(session: &Session, index: u8) -> Result<(Macro, bool), String> {
    let mut data: Vec<u8> = Vec::with_capacity(4 * PAGE_DATA);
    let mut terminated = false;
    for page in 0..4u8 {
        let response = session.query(&macro_read_packet(index, page))?;
        data.extend_from_slice(&response[8..8 + PAGE_DATA]);
        let (_, _, found) = decode_macro_block(&data);
        if found {
            terminated = true;
            break;
        }
    }
    let (repeat, events, found) = decode_macro_block(&data);
    Ok((
        Macro {
            index,
            repeat,
            events,
        },
        terminated || found,
    ))
}

/// Leitura de bateria pelo receptor, para a thread leve que
/// alimenta tela e bandeja sem a foto completa do teclado.
#[derive(Clone, Debug, Default)]
pub struct BatteryReading {
    pub level: Option<u8>,
    pub online: bool,
    pub receiver: bool,
    pub last_read_secs: u64,
    /// Cabo do teclado enumerado no USB nesta leitura, para a
    /// inferência de carregando seguir fresca mesmo com a
    /// sessão pelo receptor.
    pub cable_present: bool,
    /// Vínculo do byte 6 do status 0xF7, 7 com report ID na
    /// frente: prova o modo 2,4 GHz com o receptor online.
    pub link: bool,
    /// Receptor enumerado, mesmo sem responder ao status.
    pub receptor_presente: bool,
    /// Sequência e hora da observação, para a máquina de estados
    /// nunca deixar leitura velha sobrescrever a nova.
    pub seq: u64,
    pub hora_ms: u64,
    /// PIDs 3151 enumerados nesta leitura.
    pub pids: String,
    pub diagnostic: String,
}

/// Sequência global das observações do K86, atribuída no início
/// de cada leitura: foto completa que demora tem sequência menor
/// que a leitura leve que começou depois dela.
pub fn proxima_sequencia() -> u64 {
    static SEQUENCIA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    SEQUENCIA.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Hora unix em milissegundos, para datar cada evidência.
pub fn agora_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Este aparelho enumerado é o cabo do K86? Lógica pura: pid de
/// família, pid extra documentado ou nome de produto com K86,
/// sempre no VID do teclado e nunca o receptor 4011. No modo
/// 2,4 GHz com o cabo ligado só para carregar, o teclado pode
/// não enumerar como aparelho com fio das famílias conhecidas,
/// então a presença precisa aceitar essas outras formas sem
/// confundir o receptor com cabo.
pub fn eh_cabo_k86(vendor_id: u16, product_id: u16, produto: Option<&str>) -> bool {
    vendor_id == VID
        && product_id != PID_RECEIVER
        && product_id != PID_BLUETOOTH
        && (Family::from_pid(product_id).is_some()
            || product_id == PID_CABO_EXTRA
            || produto.is_some_and(|nome| nome.to_ascii_uppercase().contains("K86")))
}

/// Cabo do teclado enumerado no USB agora, sem abrir aparelho
/// nem mandar comando.
fn cable_present_usb() -> bool {
    crate::sonda::registrar_enumeracao();
    HidApi::new()
        .map(|api| {
            api.device_list()
                .any(|d| eh_cabo_k86(d.vendor_id(), d.product_id(), d.product_string()))
        })
        .unwrap_or(false)
}

/// Aparelhos 3151 enumerados agora, para o diagnóstico mostrar
/// exatamente o que o USB vê com o cabo ligado no modo 2,4 GHz.
fn aparelhos_3151() -> String {
    match HidApi::new() {
        Ok(api) => {
            let mut vistos: Vec<String> = Vec::new();
            for d in api.device_list().filter(|d| d.vendor_id() == VID) {
                let item = format!(
                    "3151:{:04X} interface {} {}",
                    d.product_id(),
                    d.interface_number(),
                    d.product_string().unwrap_or("")
                );
                if !vistos.contains(&item) {
                    vistos.push(item);
                }
            }
            if vistos.is_empty() {
                "nenhum aparelho 3151 enumerado".into()
            } else {
                vistos.join("; ")
            }
        }
        Err(e) => format!("hidapi não iniciou: {e}"),
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Recorte puro da resposta do status 0xF7 com report ID:
/// [00 canRead kbBattery mouseBattery kbOffline mouseOffline].
/// Tudo zero é receptor sem resposta pronta. Nível fora de
/// 1 a 100 é sem leitura, e offline diferente de zero é
/// teclado dormindo ou desligado.
pub fn parse_receiver_status(reply: &[u8]) -> Option<(bool, Option<u8>)> {
    if reply.len() < 6 || reply[0] != 0 {
        return None;
    }
    if reply[1..6].iter().all(|b| *b == 0) {
        return None;
    }
    let online = reply[4] == 0;
    let level = if online && (1..=100).contains(&reply[2]) {
        Some(reply[2])
    } else {
        None
    };
    Some((online, level))
}

/// Pergunta a bateria ao receptor 3151:4011: SetFeature com
/// 0xF7 na interface 2, coleção FFFF:0002, espera curta e
/// GetFeature, até três tentativas como na fonte aberta.
pub fn query_receiver_battery() -> BatteryReading {
    crate::sonda::registrar_enumeracao();
    let mut reading = BatteryReading {
        seq: proxima_sequencia(),
        hora_ms: agora_ms(),
        ..BatteryReading::default()
    };
    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            reading.diagnostic = format!("bateria do K86: hidapi não iniciou: {e}");
            return reading;
        }
    };
    reading.cable_present = api
        .device_list()
        .any(|d| eh_cabo_k86(d.vendor_id(), d.product_id(), d.product_string()));
    let mut pids: Vec<String> = Vec::new();
    for d in api.device_list().filter(|d| d.vendor_id() == VID) {
        let pid = format!("{:04X}", d.product_id());
        if !pids.contains(&pid) {
            pids.push(pid);
        }
    }
    reading.pids = pids.join(" ");
    reading.receptor_presente = api
        .device_list()
        .any(|d| d.vendor_id() == VID && d.product_id() == PID_RECEIVER);
    let mut infos: Vec<_> = api
        .device_list()
        .filter(|d| d.vendor_id() == VID && d.product_id() == PID_RECEIVER)
        .collect();
    if infos.is_empty() {
        reading.diagnostic = "bateria do K86: receptor 3151:4011 não está no USB".into();
        return reading;
    }
    infos.sort_by_key(|d| {
        (
            !(d.usage_page() == USAGE_PAGE && d.usage() == USAGE),
            d.interface_number() != INTERFACE,
        )
    });
    for info in infos {
        if info.usage_page() != USAGE_PAGE || info.usage() != USAGE {
            continue;
        }
        let dev = match info.open_device(&api) {
            Ok(dev) => dev,
            Err(e) => {
                reading.diagnostic = format!("bateria do K86: receptor não abriu: {e}");
                continue;
            }
        };
        for attempt in 0..3 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(100));
            }
            let mut command = [0u8; PACKET_LEN + 1];
            command[1] = 0xF7;
            if dev.send_feature_report(&command).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            let mut buf = [0u8; PACKET_LEN + 1];
            if let Ok(n) = dev.get_feature_report(&mut buf) {
                let fim = n.min(buf.len());
                if let Some((online, level)) = parse_receiver_status(&buf[..fim]) {
                    // Byte de vínculo do status 0xF7, já lido em
                    // parse_receiver_bridge_status: com report ID
                    // na frente ele fica no byte 7 do buffer.
                    reading.link = parse_receiver_bridge_status(&buf, fim)
                        .map(|status| status.link_mask != 0)
                        .unwrap_or(false);
                    reading.online = online;
                    reading.level = level;
                    reading.receiver = true;
                    if level.is_some() {
                        reading.last_read_secs = now_secs();
                    }
                    reading.diagnostic = format!(
                        "bateria do K86 pelo receptor: {}",
                        match level {
                            Some(b) => format!("{b}%"),
                            None if online => "ligado, sem nível ainda".into(),
                            None => "teclado dormindo ou desligado".into(),
                        }
                    );
                    return reading;
                }
            }
        }
        reading.diagnostic = "bateria do K86: receptor presente, sem resposta ao status".into();
    }
    reading
}

/// Thread leve da bateria do teclado: pergunta ao receptor a
/// cada 10 segundos, sem acordar a foto completa do teclado na
/// bandeja. O ritmo mais curto é para a inferência de
/// carregando pela bateria subindo aparecer logo no modo
/// 2,4 GHz com o cabo ligado, quando o cabo não enumera.
pub fn spawn_battery() -> Receiver<BatteryReading> {
    let (tx, rx) = std::sync::mpsc::channel::<BatteryReading>();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(65));
        let mut ausencias = 0u32;
        loop {
            let reading = std::panic::catch_unwind(query_receiver_battery).unwrap_or_else(|_| {
                BatteryReading {
                    diagnostic: "bateria do K86: leitura contida depois de falha".into(),
                    ..BatteryReading::default()
                }
            });
            let presente = reading.receptor_presente || reading.cable_present;
            if presente {
                ausencias = 0;
            } else {
                ausencias = ausencias.saturating_add(1);
            }
            if tx.send(reading).is_err() {
                break;
            }
            // Presente, o ritmo de 10 segundos de sempre. Ausente
            // ou janela escondida, recuo até 30 segundos.
            let intervalo = crate::sonda::intervalo_sonda(
                10_000,
                presente,
                crate::visibilidade_desejada(),
                ausencias,
                30_000,
            );
            std::thread::sleep(Duration::from_millis(intervalo));
        }
    });
    rx
}

/// Foto completa do teclado. Cada leitura que falha vira linha de
/// diagnóstico e o campo fica vazio, sem derrubar as outras.
/// Reconhecimento em duas fases: assim que a sessão abre e
/// perfil e iluminação voltam, um relatório parcial sai na hora
/// e a tela já mostra teclado conectado e transporte certo,
/// enquanto matriz, cores e o resto terminam atrás. Antes a
/// tela só sabia do teclado depois das cerca de 30 consultas da
/// foto completa, 22 delas páginas de matriz e cores, cada uma
/// com pausas de 10 ms e, pelo receptor, cerca de 90 ms de
/// pausas por consulta: segundos de espera ao abrir e ao trocar
/// de conexão, a demora relatada.
fn refresh(reconhecimento: Option<&Sender<Report>>) -> K86State {
    refresh_modo(reconhecimento, false)
}

/// Leitura leve fora das telas do teclado: sessão, perfil e
/// iluminação reconhecem o aparelho e a bateria vem do receptor,
/// sem matriz, cores, opções, sono e debounce da foto completa.
fn refresh_leve() -> K86State {
    refresh_modo(None, true)
}

fn refresh_modo(reconhecimento: Option<&Sender<Report>>, leve: bool) -> K86State {
    let seq = proxima_sequencia();
    let hora_ms = agora_ms();
    let cabo_presente = cable_present_usb();
    let session = match open_session() {
        Ok(session) => session,
        Err(diagnostic) => {
            if let Some(tx) = reconhecimento {
                let _ = tx.send(Report {
                    state: K86State {
                        diagnostic: diagnostic.clone(),
                        ..K86State::default()
                    },
                    notice: None,
                    manter_estado: false,
                    parcial: true,
                    estatisticas: false,
                    leve: false,
                });
            }
            let bateria = query_receiver_battery();
            return K86State {
                battery: bateria.level,
                battery_online: bateria.online,
                battery_receiver: bateria.receiver,
                battery_last_read_secs: bateria.last_read_secs,
                cable_present: cabo_presente || bateria.cable_present,
                link: bateria.link,
                receptor_presente: bateria.receptor_presente,
                seq,
                bateria_seq: bateria.seq,
                hora_ms,
                pids: bateria.pids,
                leve,
                diagnostic: format!("{diagnostic}\n{}", bateria.diagnostic),
                ..K86State::default()
            };
        }
    };
    let mut diagnostic = session.diagnostic.clone();
    diagnostic.push(format!("aparelhos 3151 no USB: {}", aparelhos_3151()));
    let mut state = K86State {
        connected: true,
        transport: Some(session.transport),
        family: Some(session.family),
        firmware_id: Some(session.firmware_id),
        cable_present: cabo_presente || session.transport == Transport::Cable,
        seq,
        hora_ms,
        leve,
        ..K86State::default()
    };
    if session.check_write_allowed().is_err() {
        diagnostic.push(
            "escrita recusada neste transporte e id: leitura liberada, gravação só pelo cabo ou na YC3121 pelo receptor"
                .into(),
        );
    }
    state.firmware_version = match session.family {
        Family::Yc3121 => match session.query(&with_bit7(packet(0x80))) {
            Ok(response) => Some(parse_firmware_version(session.family, &response)),
            Err(e) => {
                diagnostic.push(format!("versão de firmware não lida: {e}"));
                None
            }
        },
        Family::Yc3123 => Some(parse_firmware_version(session.family, &session.id_response)),
    };
    match read_profile(&session) {
        Ok(profile) => state.profile = Some(profile),
        Err(e) => diagnostic.push(format!("perfil não lido: {e}")),
    }
    match read_lighting(&session, false) {
        Ok(lighting) => state.lighting = Some(lighting),
        Err(e) => diagnostic.push(format!("iluminação não lida: {e}")),
    }
    if let Some(tx) = reconhecimento {
        let mut parcial = state.clone();
        parcial.diagnostic = diagnostic.join("\n");
        let _ = tx.send(Report {
            state: parcial,
            notice: None,
            manter_estado: false,
            parcial: true,
            estatisticas: false,
            leve: false,
        });
    }
    if leve {
        let bateria = query_receiver_battery();
        state.cable_present = bateria.cable_present || session.transport == Transport::Cable;
        state.battery = bateria.level;
        state.battery_online = bateria.online;
        state.battery_receiver = bateria.receiver;
        state.battery_last_read_secs = bateria.last_read_secs;
        state.link = bateria.link;
        state.receptor_presente = bateria.receptor_presente;
        state.bateria_seq = bateria.seq;
        state.pids = bateria.pids;
        diagnostic.push(format!("transporte: {}", session.transport.label()));
        diagnostic.push(bateria.diagnostic);
        diagnostic.push("leitura leve fora das telas do teclado".into());
        state.diagnostic = diagnostic.join("\n");
        return state;
    }
    match read_lighting(&session, true) {
        Ok(lighting) => state.side_lighting = Some(lighting),
        Err(e) => diagnostic.push(format!("iluminação lateral não lida: {e}")),
    }
    match read_options(&session) {
        Ok(options) => state.options = Some(options),
        Err(e) => diagnostic.push(format!("opções não lidas: {e}")),
    }
    match read_sleep(&session) {
        Ok(sleep) => state.sleep = Some(sleep),
        Err(e) => diagnostic.push(format!("sono não lido: {e}")),
    }
    match read_debounce(&session) {
        Ok(debounce) => state.debounce = Some(debounce),
        Err(e) => diagnostic.push(format!("debounce não lido: {e}")),
    }
    if let Some(profile) = state.profile {
        let system_os = state
            .options
            .and_then(|options| options.system_os)
            .unwrap_or(0);
        match read_matrix(&session, profile, false, system_os) {
            Ok(keys) => state.keys = keys,
            Err(e) => diagnostic.push(format!("matriz de teclas não lida: {e}")),
        }
        match read_matrix(&session, profile, true, system_os) {
            Ok(keys) => state.fn_keys = keys,
            Err(e) => diagnostic.push(format!("matriz Fn não lida: {e}")),
        }
        match read_per_key_colors(&session, profile) {
            Ok(colors) => state.per_key_colors = colors,
            Err(e) => diagnostic.push(format!("cores por tecla não lidas: {e}")),
        }
    } else {
        diagnostic.push("sem perfil lido, matriz e cores por tecla não foram lidas".into());
    }
    let bateria = query_receiver_battery();
    // Presença do fim da leitura, não a do começo: cabo
    // retirado durante a foto completa não fica presente.
    state.cable_present = bateria.cable_present || session.transport == Transport::Cable;
    state.battery = bateria.level;
    state.battery_online = bateria.online;
    state.battery_receiver = bateria.receiver;
    state.battery_last_read_secs = bateria.last_read_secs;
    state.link = bateria.link;
    state.receptor_presente = bateria.receptor_presente;
    state.bateria_seq = bateria.seq;
    state.pids = bateria.pids;
    diagnostic.push(format!("transporte: {}", session.transport.label()));
    diagnostic.push(bateria.diagnostic);
    state.diagnostic = diagnostic.join("\n");
    state
}

// ----------------------------------------------------------------
// Comandos: escrita com espera de gravação e leitura de volta.
// ----------------------------------------------------------------

struct OpOutcome {
    notice: (bool, String),
    diagnostic: String,
    last_macro: Option<Macro>,
}

impl OpOutcome {
    fn new(ok: bool, message: String) -> OpOutcome {
        OpOutcome {
            notice: (ok, message),
            diagnostic: String::new(),
            last_macro: None,
        }
    }

    fn fail(message: String) -> OpOutcome {
        OpOutcome::new(false, message)
    }
}

/// Abre a sessão ou devolve o aviso de teclado não achado, com o
/// detalhe guardado no diagnóstico.
fn open_or_notice() -> Result<Session, OpOutcome> {
    open_session().map_err(|diagnostic| {
        let mut outcome = OpOutcome::fail(
            "Não achei o K86 pelo cabo nem pelo receptor, ou ele não respondeu. Confira o cabo, ou acorde o teclado no receptor 2,4 GHz, e tente de novo."
                .into(),
        );
        outcome.diagnostic = diagnostic;
        outcome
    })
}

/// Aviso a partir da leitura de volta: conferido, valor diferente
/// ou leitura que falhou. O eco do envio não decide nada sozinho.
fn verified_outcome(
    what: &str,
    success: String,
    verified: Result<bool, String>,
    echo_error: Option<String>,
) -> OpOutcome {
    let mut outcome = match verified {
        Ok(true) => OpOutcome::new(true, success),
        Ok(false) => OpOutcome::fail(format!(
            "Enviei {what}, mas a leitura de volta mostrou outro valor. Confira o teclado e tente de novo."
        )),
        Err(e) => OpOutcome::fail(format!(
            "Enviei {what}, mas não consegui ler de volta para conferir: {e}"
        )),
    };
    if let Some(e) = echo_error {
        outcome.diagnostic = format!("eco da escrita falhou: {e}");
    }
    outcome
}

fn set_profile(profile: u8) -> OpOutcome {
    if profile > PROFILE_MAX {
        return OpOutcome::fail(format!(
            "Perfil {profile} fora do aceito, de 0 a {PROFILE_MAX}."
        ));
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.require_cable("A troca de perfil") {
        return OpOutcome::fail(e);
    }
    let echo_error = match session.write_and_wait(&profile_write_packet(session.family, profile)) {
        Ok(echo_error) => echo_error,
        Err(e) => return OpOutcome::fail(e),
    };
    let verified = read_profile(&session).map(|read| read == profile);
    verified_outcome(
        "a troca de perfil",
        format!("Perfil {} ativo no teclado, conferido.", profile + 1),
        verified,
        echo_error,
    )
}

fn set_lighting(side: bool, lighting: Lighting) -> OpOutcome {
    let speed_max = if side { 3 } else { 4 };
    if lighting.speed > speed_max || lighting.brightness > 4 || lighting.option > 15 {
        return OpOutcome::fail(format!(
            "Iluminação fora do aceito: velocidade até {speed_max}, brilho até 4 e opção até 15."
        ));
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if side {
        if let Err(e) = session.require_cable("A iluminação lateral") {
            return OpOutcome::fail(e);
        }
    }
    let packet = lighting_write_packet(session.family, side, &lighting);
    let echo_error = match session.write_and_wait(&packet) {
        Ok(echo_error) => echo_error,
        Err(e) => return OpOutcome::fail(e),
    };
    let verified = read_lighting(&session, side).map(|read| read == expected_lighting(&lighting));
    let what = if side {
        "a iluminação lateral"
    } else {
        "a iluminação"
    };
    verified_outcome(
        what,
        format!(
            "{} gravada no teclado e conferida.",
            if side {
                "Iluminação lateral"
            } else {
                "Iluminação"
            }
        ),
        verified,
        echo_error,
    )
}

fn set_debounce(ms: u8) -> OpOutcome {
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.require_cable("O debounce") {
        return OpOutcome::fail(e);
    }
    let echo_error = match session.write_and_wait(&debounce_write_packet(session.family, ms)) {
        Ok(echo_error) => echo_error,
        Err(e) => return OpOutcome::fail(e),
    };
    let verified = read_debounce(&session).map(|read| read == ms);
    verified_outcome(
        "o debounce",
        format!("Debounce de {ms} ms gravado no teclado e conferido."),
        verified,
        echo_error,
    )
}

fn set_sleep(sleep: Sleep) -> OpOutcome {
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    let echo_error = match session.write_and_wait(&sleep_write_packet(session.family, &sleep)) {
        Ok(echo_error) => echo_error,
        Err(e) => return OpOutcome::fail(e),
    };
    let verified = read_sleep(&session).map(|read| read == sleep);
    verified_outcome(
        "os tempos de sono",
        "Tempos de sono gravados no teclado e conferidos.".into(),
        verified,
        echo_error,
    )
}

fn slot_name(family: Family, slot: u8) -> String {
    slot_labels(family)
        .iter()
        .find(|(index, _)| *index == slot)
        .map(|(_, label)| label.to_string())
        .unwrap_or_else(|| format!("slot {slot}"))
}

fn set_key(profile: u8, fn_layer: bool, slot: u8, action: [u8; 4]) -> OpOutcome {
    if profile > PROFILE_MAX {
        return OpOutcome::fail(format!(
            "Perfil {profile} fora do aceito, de 0 a {PROFILE_MAX}."
        ));
    }
    if slot as usize >= PER_KEY_SLOTS {
        return OpOutcome::fail(format!("Slot {slot} fora do aceito, de 0 a 127."));
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.require_cable("O remapeamento") {
        return OpOutcome::fail(e);
    }
    // Na camada Fn da YC3123 o pacote leva o byte de sistema atual.
    // Sem ler esse byte, gravar seria chute, então não grava.
    let system_os = if session.family == Family::Yc3123 && fn_layer {
        match read_options(&session).ok().and_then(|o| o.system_os) {
            Some(system_os) => system_os,
            None => {
                return OpOutcome::fail(
                    "Não consegui ler o byte de sistema antes de gravar a camada Fn, então não gravei nada."
                        .into(),
                );
            }
        }
    } else {
        0
    };
    let packet = key_write_packet(session.family, profile, fn_layer, system_os, slot, action);
    let echo_error = match session.write_and_wait(&packet) {
        Ok(echo_error) => echo_error,
        Err(e) => return OpOutcome::fail(e),
    };
    let verified = if slot < 112 {
        read_matrix(&session, profile, fn_layer, system_os).map(|keys| {
            keys.iter()
                .find(|key| key.slot == slot)
                .map(|key| key.action == action)
                .unwrap_or(false)
        })
    } else {
        Err("o slot fica fora das 8 páginas de leitura da matriz".into())
    };
    verified_outcome(
        "a tecla",
        format!(
            "Tecla {} gravada no perfil {} e conferida{}.",
            slot_name(session.family, slot),
            profile + 1,
            if fn_layer { ", na camada Fn" } else { "" }
        ),
        verified,
        echo_error,
    )
}

fn set_macro(index: u8, repeat: u16, events: Vec<MacroEvent>) -> OpOutcome {
    if index >= MACRO_SLOTS {
        return OpOutcome::fail(format!(
            "Macro {index} fora do aceito, de 0 a {}.",
            MACRO_SLOTS - 1
        ));
    }
    let block = match encode_macro_block(repeat, &events) {
        Ok(block) => block,
        Err(e) => return OpOutcome::fail(format!("Não gravei a macro: {e}.")),
    };
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    if let Err(e) = session.require_cable("A macro") {
        return OpOutcome::fail(e);
    }
    // Páginas em sequência, sem consulta no meio para não quebrar
    // a transferência. A espera de gravação é no fim, uma vez.
    let pages = block.len().div_ceil(PAGE_DATA);
    for page in 0..pages {
        let start = page * PAGE_DATA;
        let end = (start + PAGE_DATA).min(block.len());
        let packet = macro_write_packet(
            session.family,
            index,
            page as u8,
            &block[start..end],
            page + 1 == pages,
        );
        if let Err(e) = transact(&session.dev, &packet) {
            return OpOutcome::fail(format!(
                "Parei na página {} de {} da macro {}: {e}. A macro pode ter ficado pela metade no teclado.",
                page + 1,
                pages,
                index + 1
            ));
        }
    }
    if let Err(e) = wait_flash(&session.dev, session.family) {
        return OpOutcome::fail(format!("Enviei a macro {}, mas {e}", index + 1));
    }
    let verified = read_macro(&session, index)
        .map(|(read, terminated)| terminated && read.repeat == repeat && read.events == events);
    verified_outcome(
        "a macro",
        format!(
            "Macro {} gravada e conferida, com {} evento(s).",
            index + 1,
            events.len()
        ),
        verified,
        None,
    )
}

fn read_macro_command(index: u8) -> OpOutcome {
    if index >= MACRO_SLOTS {
        return OpOutcome::fail(format!(
            "Macro {index} fora do aceito, de 0 a {}.",
            MACRO_SLOTS - 1
        ));
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    match read_macro(&session, index) {
        Ok((read, terminated)) => {
            let count = read.events.len();
            let mut outcome = if terminated {
                OpOutcome::new(
                    true,
                    format!("Macro {} lida, com {} evento(s).", index + 1, count),
                )
            } else {
                OpOutcome::fail(format!(
                    "Macro {} lida até onde a leitura alcança, com {} evento(s). O terminador não apareceu nas 4 páginas, então a leitura pode estar cortada.",
                    index + 1,
                    count
                ))
            };
            outcome.last_macro = Some(read);
            outcome
        }
        Err(e) => OpOutcome::fail(format!("Não consegui ler a macro {}: {e}", index + 1)),
    }
}

fn set_per_key_colors(requested: PerKeyColors) -> OpOutcome {
    if requested.is_empty() {
        return OpOutcome::fail("Nenhuma cor por tecla para gravar.".into());
    }
    if let Some((slot, _)) = requested
        .iter()
        .find(|(slot, _)| *slot as usize >= PER_KEY_SLOTS)
    {
        return OpOutcome::fail(format!("Slot {slot} fora do aceito, de 0 a 127."));
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    if let Err(e) = session.require_cable("A cor por tecla") {
        return OpOutcome::fail(e);
    }
    let profile = match read_profile(&session) {
        Ok(profile) => profile,
        Err(e) => {
            if session.family == Family::Yc3123 {
                return OpOutcome::fail(format!(
                    "Não consegui ler o perfil atual antes de gravar as cores, então não gravei nada: {e}"
                ));
            }
            0
        }
    };
    // O bloco gravado é o mapa inteiro de 128 slots. O que não foi
    // pedido mantém a cor lida do aparelho. Sem leitura atual, só
    // grava se o pedido cobrir todos os slots, para não apagar cor
    // que eu não vi.
    let mut buffer = [0u8; PER_KEY_SLOTS * 3];
    match read_per_key_colors(&session, profile) {
        Ok(current) => {
            for (slot, (r, g, b)) in current {
                let base = slot as usize * 3;
                buffer[base] = r;
                buffer[base + 1] = g;
                buffer[base + 2] = b;
            }
        }
        Err(e) => {
            let distinct: std::collections::HashSet<u8> =
                requested.iter().map(|(slot, _)| *slot).collect();
            if distinct.len() < PER_KEY_SLOTS {
                return OpOutcome::fail(format!(
                    "Não consegui ler as cores atuais antes de gravar, então não gravei nada para não apagar cor que eu não vi: {e}"
                ));
            }
        }
    }
    for (slot, (r, g, b)) in &requested {
        let base = *slot as usize * 3;
        buffer[base] = *r;
        buffer[base + 1] = *g;
        buffer[base + 2] = *b;
    }
    // Antes das cores, a iluminação vai para o modo personalizado
    // 13 mantendo velocidade, brilho e opção atuais.
    let current_lighting = match read_lighting(&session, false) {
        Ok(lighting) => lighting,
        Err(e) => {
            return OpOutcome::fail(format!(
                "Não consegui ler a iluminação atual antes de trocar para o modo personalizado, então não gravei nada: {e}"
            ));
        }
    };
    let custom = Lighting {
        mode: LIGHTING_MODE_CUSTOM,
        color: Some((0x00, 0xC8, 0xC8)),
        ..current_lighting
    };
    if let Err(e) = session.write_and_wait(&lighting_write_packet(session.family, false, &custom)) {
        return OpOutcome::fail(e);
    }
    let pages = buffer.len().div_ceil(PAGE_DATA);
    for page in 0..pages {
        let start = page * PAGE_DATA;
        let end = (start + PAGE_DATA).min(buffer.len());
        let packet = per_key_write_packet(
            session.family,
            profile,
            page as u8,
            &buffer[start..end],
            page + 1 == pages,
        );
        if let Err(e) = transact(&session.dev, &packet) {
            return OpOutcome::fail(format!(
                "Parei na página {} de {} das cores por tecla: {e}. A iluminação já foi trocada para o modo personalizado e as cores podem ter ficado pela metade.",
                page + 1,
                pages
            ));
        }
    }
    if let Err(e) = wait_flash(&session.dev, session.family) {
        return OpOutcome::fail(format!("Enviei as cores por tecla, mas {e}"));
    }
    let unverifiable = requested.iter().filter(|(slot, _)| *slot >= 112).count();
    // O bloco gravado tem os 128 slots, mas a leitura só alcança
    // 0 a 111: slot de 112 a 127 não pedido vai zerado no bloco,
    // porque a cor atual dele não volta na leitura para preservar.
    // Isso é efeito colateral e o aviso precisa dizer.
    let distinct_high: std::collections::HashSet<u8> = requested
        .iter()
        .map(|(slot, _)| *slot)
        .filter(|slot| *slot >= 112)
        .collect();
    let zeroed_high = (PER_KEY_SLOTS - 112) - distinct_high.len();
    let verified = read_per_key_colors(&session, profile).map(|read| {
        requested
            .iter()
            .filter(|(slot, _)| *slot < 112)
            .all(|(slot, color)| {
                read.iter()
                    .find(|(read_slot, _)| read_slot == slot)
                    .map(|(_, read_color)| read_color == color)
                    .unwrap_or(false)
            })
    });
    let mut outcome = verified_outcome(
        "as cores por tecla",
        "Cores por tecla gravadas e conferidas, com a iluminação no modo personalizado.".into(),
        verified,
        None,
    );
    if outcome.notice.0 && (unverifiable > 0 || zeroed_high > 0) {
        let mut message =
            "Cores por tecla gravadas e conferidas nos slots que a leitura alcança.".to_string();
        if unverifiable > 0 {
            message.push_str(&format!(
                " {unverifiable} slot(s) acima de 111 não voltam na leitura, então esses não foram conferidos."
            ));
        }
        if zeroed_high > 0 {
            message.push_str(&format!(
                " {zeroed_high} slot(s) acima de 111 não pedidos foram zerados, porque a cor atual deles não volta na leitura para preservar."
            ));
        }
        outcome.notice = (false, message);
    }
    outcome
}

fn screen_clock(clock: ScreenClock) -> OpOutcome {
    if !(1970..=2100).contains(&clock.year)
        || !(1..=12).contains(&clock.month)
        || !(1..=31).contains(&clock.day)
        || clock.hour > 23
        || clock.minute > 59
        || clock.second > 59
    {
        return OpOutcome::fail("Data ou hora fora do aceito para a tela.".into());
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    match session.send_only(&screen_clock_packet(&clock)) {
        Ok(()) => OpOutcome::new(
            true,
            "Relógio enviado para a tela do teclado. Não há leitura de volta para conferir.".into(),
        ),
        Err(e) => OpOutcome::fail(format!("O relógio não foi aceito pela tela: {e}")),
    }
}

fn screen_stats(stats: ScreenStats) -> OpOutcome {
    if stats.cpu_percent > 100 {
        return OpOutcome::fail("CPU acima de 100 por cento não é aceita para a tela.".into());
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    if let Err(e) = session.require_cable("As estatísticas da tela") {
        return OpOutcome::fail(e);
    }
    // Estatísticas 0x22 não respondem: a fonte aberta só envia,
    // uma vez por segundo na interface dela e no máximo a cada
    // 600 ms no programa do fabricante. A resposta 00 8F 90 04
    // vista no aparelho real era o eco velho da identificação
    // 0x8F ainda no buffer, não recusa da tela. Sem comando de
    // modo ou página: nada inventado aqui.
    match session.send_only(&screen_stats_packet(&stats)) {
        Ok(()) => OpOutcome::new(
            true,
            "Estatísticas enviadas para a tela do teclado. Não há leitura de volta para conferir."
                .into(),
        ),
        Err(e) => OpOutcome::fail(format!("As estatísticas não foram aceitas pela tela: {e}")),
    }
}

/// Prazo total do envio de imagem: base para abrir e anunciar,
/// mais folga por quadro bem acima do ritmo da fonte aberta,
/// cerca de 1,2 s por quadro cheio a 1 ms por página. Passou
/// disso, o envio para com motivo em vez de prender a thread do
/// teclado para sempre. Função pura para testar.
fn prazo_imagem(quadros: usize) -> Duration {
    Duration::from_secs(15 + 5 * quadros.max(1) as u64)
}

/// Decisão pura a cada página do envio: seguir, parar por
/// cancelamento ou parar por prazo. Separada para testar a
/// lógica sem teclado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PassoImagem {
    Seguir,
    Cancelado,
    PrazoEsgotado,
}

fn passo_imagem(cancelado: bool, decorrido: Duration, prazo: Duration) -> PassoImagem {
    if cancelado {
        PassoImagem::Cancelado
    } else if decorrido > prazo {
        PassoImagem::PrazoEsgotado
    } else {
        PassoImagem::Seguir
    }
}

fn screen_image(
    frames: Vec<ScreenFrame>,
    frame_delay: u8,
    progresso: Option<Sender<ProgressoImagem>>,
    cancelado: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> OpOutcome {
    if frames.is_empty() || frames.len() > 255 {
        return OpOutcome::fail("A imagem precisa ter de 1 a 255 quadros.".into());
    }
    for (index, frame) in frames.iter().enumerate() {
        let expected = frame.width as usize * frame.height as usize * 2;
        if frame.width == 0
            || frame.width > SCREEN_WIDTH
            || frame.height == 0
            || frame.height > SCREEN_HEIGHT
            || frame.rgb565_be_col_major.len() != expected
        {
            return OpOutcome::fail(format!(
                "Quadro {} fora do aceito: até {} por {}, em RGB565 com largura vezes altura vezes 2 bytes.",
                index + 1,
                SCREEN_WIDTH,
                SCREEN_HEIGHT
            ));
        }
    }
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    if let Err(e) = session.require_cable("A imagem da tela") {
        return OpOutcome::fail(e);
    }
    let inicio = Instant::now();
    let prazo = prazo_imagem(frames.len());
    let count = frames.len() as u8;
    // Anúncio uma vez só, do primeiro quadro, como na fonte
    // aberta: imagem parada anuncia o quadro zero com contagem
    // um, GIF anuncia contagem e atraso e as páginas de todos
    // os quadros seguem em sequência. Anunciar cada quadro de
    // novo reiniciava a gravação na tela a cada quadro.
    let announce = screen_announce_packet(0, count, frame_delay, &frames[0]);
    let mut accepted = false;
    let mut last_error = String::new();
    for _ in 0..10 {
        if cancelado.load(std::sync::atomic::Ordering::SeqCst) {
            return OpOutcome::fail(
                "Envio cancelado antes de começar. Nada foi enviado para a tela.".into(),
            );
        }
        match transact(&session.dev, &announce) {
            Ok(response) => {
                if response[1] == 1 {
                    accepted = true;
                    break;
                }
                last_error = format!("resposta do anúncio com byte 1 igual a {}", response[1]);
            }
            Err(e) => last_error = e,
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if !accepted {
        return OpOutcome::fail(format!(
            "A tela não aceitou o anúncio da imagem depois de 10 tentativas. Nada foi enviado. Último erro: {last_error}"
        ));
    }
    std::thread::sleep(Duration::from_millis(100));
    for (index, frame) in frames.iter().enumerate() {
        let pages = frame.rgb565_be_col_major.len().div_ceil(PAGE_DATA);
        for page in 0..pages {
            match passo_imagem(
                cancelado.load(std::sync::atomic::Ordering::SeqCst),
                inicio.elapsed(),
                prazo,
            ) {
                PassoImagem::Seguir => {}
                PassoImagem::Cancelado => {
                    return OpOutcome::fail(format!(
                        "Envio cancelado na página {} de {} do quadro {} de {}. A imagem pode ter ficado pela metade na tela.",
                        page + 1,
                        pages,
                        index + 1,
                        frames.len()
                    ));
                }
                PassoImagem::PrazoEsgotado => {
                    return OpOutcome::fail(format!(
                        "Envio parado por prazo de {} segundos na página {} de {} do quadro {} de {}. A imagem pode ter ficado pela metade na tela. Confira o cabo e tente de novo.",
                        prazo.as_secs(),
                        page + 1,
                        pages,
                        index + 1,
                        frames.len()
                    ));
                }
            }
            let start = page * PAGE_DATA;
            let end = (start + PAGE_DATA).min(frame.rgb565_be_col_major.len());
            let packet = screen_data_packet(
                index as u8,
                count,
                frame_delay,
                page as u16,
                &frame.rgb565_be_col_major[start..end],
            );
            // Página 0x25 é envio sem resposta, 1 ms antes de
            // cada uma na fonte aberta. Esperar eco aqui, com
            // pausa de 10 ms na ida e 10 ms na leitura, era o
            // travamento: 1158 páginas por quadro cheio.
            if let Err(e) = send_packet_com_pausa(&session.dev, &packet, 1) {
                return OpOutcome::fail(format!(
                    "Parei na página {} de {} do quadro {}: {e}. A imagem pode ter ficado pela metade na tela.",
                    page + 1,
                    pages,
                    index + 1
                ));
            }
            if let Some(tx) = &progresso {
                if page % 16 == 0 || page + 1 == pages {
                    let _ = tx.send(ProgressoImagem {
                        quadro: index,
                        quadros: frames.len(),
                        pagina: page + 1,
                        paginas: pages,
                    });
                }
            }
        }
    }
    if let Err(e) = wait_flash(&session.dev, session.family) {
        return OpOutcome::fail(format!("Enviei a imagem para a tela, mas {e}"));
    }
    OpOutcome::new(
        true,
        format!(
            "Imagem enviada para a tela do teclado, com {} quadro(s). Não há leitura de volta para conferir.",
            frames.len()
        ),
    )
}

fn screen_erase() -> OpOutcome {
    let session = match open_or_notice() {
        Ok(session) => session,
        Err(outcome) => return outcome,
    };
    if let Err(e) = session.check_write_allowed() {
        return OpOutcome::fail(e);
    }
    if let Err(e) = session.require_cable("Apagar a tela") {
        return OpOutcome::fail(e);
    }
    match transact(&session.dev, &screen_erase_packet()) {
        Ok(response) => {
            if response[0..5] == [0xAC, 0xAA, 0xAA, 0x55, 0x55] {
                match wait_flash(&session.dev, session.family) {
                    Ok(()) => OpOutcome::new(
                        true,
                        "Tela do teclado apagada, com a resposta esperada do aparelho.".into(),
                    ),
                    Err(e) => OpOutcome::fail(format!("A tela respondeu ao apagar, mas {e}")),
                }
            } else {
                OpOutcome::fail(format!(
                    "A tela respondeu diferente do esperado ao apagar: {}. Não dou o apagar como feito.",
                    hex(&response[0..5])
                ))
            }
        }
        Err(e) => OpOutcome::fail(format!("O apagar não foi aceito pela tela: {e}")),
    }
}

fn handle(command: Command, reconhecimento: &Sender<Report>) -> Report {
    // Comandos de tela não relêem a foto completa depois: a
    // estatística de segundo em segundo relendo matriz e cores
    // saturava esta thread e o envio de imagem ficava na fila
    // atrás dela, com o programa parecendo travado.
    let de_tela = matches!(
        command,
        Command::ScreenClock(_)
            | Command::ScreenStats(_)
            | Command::ScreenImage { .. }
            | Command::ScreenErase
    );
    let outcome = match command {
        Command::Refresh => {
            return Report {
                state: refresh(Some(reconhecimento)),
                notice: None,
                manter_estado: false,
                parcial: false,
                estatisticas: false,
                leve: false,
            };
        }
        Command::RefreshLeve => {
            return Report {
                state: refresh_leve(),
                notice: None,
                manter_estado: false,
                parcial: false,
                estatisticas: false,
                leve: true,
            };
        }
        // Contexto é interceptado na thread; aqui só confirma.
        Command::Contexto { .. } => {
            return Report {
                state: K86State::default(),
                notice: None,
                manter_estado: true,
                parcial: false,
                estatisticas: false,
                leve: false,
            };
        }
        Command::SetLighting(lighting) => set_lighting(false, lighting),
        Command::SetSideLighting(lighting) => set_lighting(true, lighting),
        Command::SetProfile(profile) => set_profile(profile),
        Command::SetPerKeyColors(colors) => set_per_key_colors(colors),
        Command::SetKey {
            profile,
            fn_layer,
            slot,
            action,
        } => set_key(profile, fn_layer, slot, action),
        Command::SetMacro {
            index,
            repeat,
            events,
        } => set_macro(index, repeat, events),
        Command::ReadMacro { index } => read_macro_command(index),
        Command::SetSleep(sleep) => set_sleep(sleep),
        Command::SetDebounce(ms) => set_debounce(ms),
        Command::ScreenClock(clock) => screen_clock(clock),
        Command::ScreenStats(stats) => screen_stats(stats),
        Command::ScreenImage {
            frames,
            frame_delay,
            progresso,
            cancelado,
        } => screen_image(frames, frame_delay, progresso, cancelado),
        Command::ScreenErase => screen_erase(),
    };
    if de_tela {
        return Report {
            state: K86State {
                diagnostic: outcome.diagnostic,
                ..K86State::default()
            },
            notice: Some(outcome.notice),
            manter_estado: true,
            parcial: false,
            estatisticas: false,
            leve: false,
        };
    }
    let mut state = refresh(None);
    if !outcome.diagnostic.is_empty() {
        state.diagnostic = format!("{}\n{}", outcome.diagnostic, state.diagnostic);
    }
    state.last_macro = outcome.last_macro;
    Report {
        state,
        notice: Some(outcome.notice),
        manter_estado: false,
        parcial: false,
        estatisticas: false,
        leve: false,
    }
}

/// Sobe a thread serial do K86, no mesmo padrão do mouse: um
/// comando por vez, pânico contido virando relatório com aviso e
/// leituras repetidas pendentes juntadas numa só, para a tela não
/// enfileirar atualização atrás de atualização.
/// Sonda leve de presença do teclado: só enumera o USB, sem
/// abrir aparelho nem mandar comando. Cabo é pid de família,
/// receptor é o 3151:4011. Sem hidapi, sem sonda nesta rodada.
fn sonda_presenca(api: &mut Option<HidApi>) -> Option<(bool, bool)> {
    // HidApi reaproveitada com refresh_devices: criar uma nova a
    // cada sonda reenumerava o HID inteiro do zero e pesava no
    // intervalo. Sem hidapi, sem sonda nesta rodada.
    if api.is_none() {
        *api = HidApi::new().ok();
    }
    let api = api.as_mut()?;
    crate::sonda::registrar_enumeracao();
    api.refresh_devices().ok()?;
    let mut cabo = false;
    let mut receptor = false;
    for d in api.device_list().filter(|d| d.vendor_id() == VID) {
        if eh_cabo_k86(d.vendor_id(), d.product_id(), d.product_string()) {
            cabo = true;
        }
        if d.product_id() == PID_RECEIVER {
            receptor = true;
        }
    }
    Some((cabo, receptor))
}

/// Sobe a thread serial do K86, no mesmo padrão do mouse: um
/// comando por vez, pânico contido virando relatório com aviso e
/// leituras repetidas pendentes juntadas numa só, para a tela não
/// enfileirar atualização atrás de atualização. Sem comando, a
/// thread sonda a presença a cada 400 ms, com duas observações
/// estáveis antes de disparar, 0,4 a 0,8 segundo no total: troca de
/// método de conexão ao vivo, cabo para receptor e receptor
/// para cabo, dispara leitura nova sozinha, sem reabrir o
/// programa, e pílula, menu lateral e bandeja seguem o estado
/// novo no próximo relatório.
pub fn spawn() -> (Sender<Command>, Receiver<Report>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (rep_tx, rep_rx) = std::sync::mpsc::channel::<Report>();
    std::thread::spawn(move || {
        // Sonda escalonada em relação às outras threads.
        std::thread::sleep(crate::sonda::deslocamento_inicial(1));
        let mut pending: Option<Command> = None;
        let mut vigia = VigiaTransporte::default();
        let mut sonda_api: Option<HidApi> = None;
        let mut pagina_teclado = false;
        let mut ausencias = 0u32;
        let mut presente = false;
        loop {
            let command = match pending.take() {
                Some(command) => command,
                None => match cmd_rx.recv_timeout(Duration::from_millis(
                    // Presente e visível, os 400 ms de sempre.
                    // Ausente ou escondido, recuo até 8 segundos.
                    crate::sonda::intervalo_sonda(
                        400,
                        presente,
                        crate::visibilidade_desejada(),
                        ausencias,
                        8000,
                    ),
                )) {
                    Ok(Command::Contexto { pagina_teclado: v }) => {
                        pagina_teclado = v;
                        continue;
                    }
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
                                    // Foto completa só com a página
                                    // do teclado na tela; fora dela
                                    // a leitura leve reconhece.
                                    if pagina_teclado {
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
                },
            };
            if let Command::Contexto { pagina_teclado: v } = command {
                pagina_teclado = v;
                continue;
            }
            if matches!(command, Command::Refresh) {
                loop {
                    match cmd_rx.try_recv() {
                        Ok(Command::Refresh) => continue,
                        Ok(other) => {
                            pending = Some(other);
                            break;
                        }
                        Err(_) => break,
                    }
                }
            }
            // Assinatura de antes da leitura: troca de conexão
            // durante uma leitura longa continua diferente dela
            // e a sonda dispara a leitura nova depois.
            let assinatura_antes = sonda_presenca(&mut sonda_api);
            let era_estatisticas = matches!(command, Command::ScreenStats(_));
            let mut report =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(command, &rep_tx)))
                    .unwrap_or_else(|_| Report {
                        state: K86State {
                            diagnostic: "leitura do teclado falhou e foi contida".into(),
                            ..K86State::default()
                        },
                        notice: Some((
                            false,
                            "A leitura do teclado falhou e foi contida. Tente de novo.".into(),
                        )),
                        manter_estado: true,
                        parcial: false,
                        estatisticas: false,
                        leve: false,
                    });
            report.estatisticas = era_estatisticas;
            if rep_tx.send(report).is_err() {
                break;
            }
            // A leitura que acabou de sair já reflete a presença
            // atual: confirma a assinatura para a sonda só
            // disparar na próxima troca de verdade.
            if let Some(assinatura) = assinatura_antes {
                vigia.confirmar(assinatura);
            }
        }
    });
    (cmd_tx, rep_rx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabo_k86_reconhece_formas_sem_confundir_receptor() {
        assert!(eh_cabo_k86(VID, PID_YC3121, None));
        assert!(eh_cabo_k86(VID, PID_YC3123, None));
        assert!(eh_cabo_k86(VID, PID_CABO_EXTRA, None));
        assert!(eh_cabo_k86(VID, 0x9999, Some("Attack Shark K86")));
        assert!(!eh_cabo_k86(VID, PID_RECEIVER, Some("K86 receiver")));
        assert!(!eh_cabo_k86(VID, PID_BLUETOOTH, Some("Attack Shark K86")));
        assert!(!eh_cabo_k86(VID, 0x9999, Some("outro aparelho")));
        assert!(!eh_cabo_k86(0x248A, PID_YC3121, Some("K86")));
    }

    #[test]
    fn checksum_bit7_no_byte7() {
        let packet = profile_write_packet(Family::Yc3121, 1);
        assert_eq!(packet[0], 0x05);
        assert_eq!(packet[1], 1);
        // Soma dos bytes 0 a 6 igual a 6, checksum 255 menos 6.
        assert_eq!(packet[7], 249);
        let packet = firmware_id_packet();
        assert_eq!(packet[0], 0x8F);
        assert_eq!(packet[7], 255 - 0x8F);
    }

    #[test]
    fn checksum_bit8_no_byte8_da_iluminacao() {
        let lighting = Lighting {
            mode: 2,
            speed: 4,
            brightness: 3,
            color: Some((10, 20, 30)),
            option: 1,
        };
        let packet = lighting_write_packet(Family::Yc3123, false, &lighting);
        let sum: u32 = packet[0..=7].iter().map(|&b| b as u32).sum();
        assert_eq!(packet[8] as u32, 255 - (sum & 0xFF));
        assert_eq!(packet[7], 30);
    }

    #[test]
    fn iluminacao_ida_e_volta_nas_duas_familias() {
        for family in [Family::Yc3121, Family::Yc3123] {
            for side in [false, true] {
                let lighting = Lighting {
                    mode: 5,
                    speed: if side { 3 } else { 4 },
                    brightness: 2,
                    color: Some((200, 30, 90)),
                    option: 2,
                };
                let packet = lighting_write_packet(family, side, &lighting);
                // A resposta de leitura tem o mesmo desenho, com o
                // opcode de leitura no lugar do de escrita.
                let mut response = packet;
                response[0] = if side { 0x88 } else { 0x87 };
                assert_eq!(parse_lighting(family, side, &response), lighting);
            }
        }
    }

    #[test]
    fn velocidade_principal_invertida_e_lateral_nao() {
        let lighting = Lighting {
            speed: 0,
            ..Lighting::default()
        };
        assert_eq!(
            lighting_write_packet(Family::Yc3121, false, &lighting)[2],
            5
        );
        assert_eq!(
            lighting_write_packet(Family::Yc3123, false, &lighting)[2],
            4
        );
        assert_eq!(lighting_write_packet(Family::Yc3121, true, &lighting)[2], 0);
        let fast = Lighting {
            speed: 4,
            ..Lighting::default()
        };
        assert_eq!(lighting_write_packet(Family::Yc3121, false, &fast)[2], 1);
        assert_eq!(lighting_write_packet(Family::Yc3123, false, &fast)[2], 0);
    }

    #[test]
    fn arco_iris_branco_e_modo_personalizado() {
        let rainbow = Lighting {
            mode: 1,
            color: None,
            option: 3,
            ..Lighting::default()
        };
        let packet = lighting_write_packet(Family::Yc3121, false, &rainbow);
        assert_eq!(packet[4], (3 << 4) | 8);
        assert_eq!(parse_lighting(Family::Yc3121, false, &packet).color, None);

        let white = Lighting {
            mode: 1,
            color: Some((0xFF, 0xFF, 0xFF)),
            ..Lighting::default()
        };
        let packet = lighting_write_packet(Family::Yc3121, false, &white);
        assert_eq!(&packet[5..8], &[0xFA, 0xFF, 0xFA]);
        assert_eq!(
            parse_lighting(Family::Yc3121, false, &packet).color,
            Some((0xFF, 0xFF, 0xFF))
        );

        let custom = Lighting {
            mode: LIGHTING_MODE_CUSTOM,
            color: Some((1, 2, 3)),
            option: 2,
            ..Lighting::default()
        };
        let packet = lighting_write_packet(Family::Yc3123, false, &custom);
        assert_eq!(packet[4], 2 << 4);
        assert_eq!(&packet[5..8], &[0x00, 0xC8, 0xC8]);
        assert_eq!(
            parse_lighting(Family::Yc3123, false, &packet),
            expected_lighting(&custom)
        );
    }

    #[test]
    fn macro_ida_e_volta_curta_longa_e_zero() {
        let events = vec![
            MacroEvent {
                code: 0x04,
                pressed: true,
                delay_ms: 10,
            },
            MacroEvent {
                code: 0x04,
                pressed: false,
                delay_ms: 127,
            },
            MacroEvent {
                code: 0x05,
                pressed: true,
                delay_ms: 128,
            },
            MacroEvent {
                code: 0x05,
                pressed: false,
                delay_ms: 0,
            },
            MacroEvent {
                code: 0x28,
                pressed: true,
                delay_ms: 5000,
            },
        ];
        let block = encode_macro_block(3, &events).expect("macro cabe");
        assert_eq!(&block[0..2], &[3, 0]);
        // Curta apertando: atraso com o bit alto.
        assert_eq!(&block[2..4], &[0x04, 10 | 0x80]);
        // Longa apertando: marcador 0x80 e atraso em u16.
        let long_at = 2 + 2 + 2;
        assert_eq!(block[long_at], 0x05);
        assert_eq!(block[long_at + 1], 0x80);
        assert_eq!(&block[long_at + 2..long_at + 4], &128u16.to_le_bytes());
        let (repeat, read, terminated) = decode_macro_block(&block);
        assert_eq!(repeat, 3);
        assert_eq!(read, events);
        assert!(terminated);
    }

    #[test]
    fn macro_vazia_e_estourada() {
        let block = encode_macro_block(1, &[]).expect("macro vazia cabe");
        let (repeat, events, terminated) = decode_macro_block(&block);
        assert_eq!(repeat, 1);
        assert!(events.is_empty());
        assert!(terminated);

        let many: Vec<MacroEvent> = (0..200)
            .map(|_| MacroEvent {
                code: 0x04,
                pressed: true,
                delay_ms: 10,
            })
            .collect();
        assert!(encode_macro_block(1, &many).is_err());
        let zero_code = vec![MacroEvent {
            code: 0,
            pressed: true,
            delay_ms: 10,
        }];
        assert!(encode_macro_block(1, &zero_code).is_err());
    }

    #[test]
    fn ajudantes_de_acao() {
        assert_eq!(action_key(0x04), [0, 0, 0x04, 0]);
        assert_eq!(action_consumer(0x00E9), [3, 0, 0xE9, 0x00]);
        assert_eq!(action_consumer(0x1234), [3, 0, 0x34, 0x12]);
        assert_eq!(action_macro(7, 2), [9, 2, 7, 0]);
        assert_eq!(action_disabled(), [0, 0, 0, 0]);
        assert_eq!(decode_action(action_key(0x04)), Action::Key(0x04));
        assert_eq!(
            decode_action(action_consumer(0x00E9)),
            Action::Consumer(0x00E9)
        );
        assert_eq!(
            decode_action(action_macro(7, 2)),
            Action::Macro {
                repeat_type: 2,
                index: 7
            }
        );
        assert_eq!(decode_action(action_disabled()), Action::Disabled);
        assert_eq!(decode_action([1, 2, 3, 4]), Action::Raw([1, 2, 3, 4]));
        for action in [
            Action::Disabled,
            Action::Key(0x28),
            Action::Consumer(0x00EA),
            Action::Macro {
                repeat_type: 1,
                index: 49,
            },
            Action::Raw([9, 9, 9, 9]),
        ] {
            assert_eq!(decode_action(encode_action(action)), action);
        }
    }

    #[test]
    fn sono_codifica_e_le_nas_duas_familias() {
        let sleep = Sleep {
            bluetooth_secs: 60,
            radio24_secs: 120,
            bluetooth_deep_secs: 3600,
            radio24_deep_secs: 7200,
        };
        let packet = sleep_write_packet(Family::Yc3121, &sleep);
        assert_eq!(packet[0], 0x12);
        assert_eq!(&packet[8..10], &60u16.to_le_bytes());
        assert_eq!(&packet[14..16], &7200u16.to_le_bytes());
        assert_eq!(packet[7], checksum_bit7(&packet));

        let packet = sleep_write_packet(Family::Yc3123, &sleep);
        assert_eq!(packet[0], 0x11);
        assert_eq!(
            &packet[8..16],
            &sleep_write_packet(Family::Yc3121, &sleep)[8..16]
        );

        // Leitura YC3121: tempos nos bytes 1 a 8.
        let mut response = [0u8; PACKET_LEN];
        response[0] = 0x92;
        for (i, value) in sleep.values().iter().enumerate() {
            put_u16_le(&mut response, 1 + i * 2, *value);
        }
        assert_eq!(parse_sleep(Family::Yc3121, &response), sleep);

        // Leitura YC3123: tempos nos bytes 8 a 15.
        let mut response = [0u8; PACKET_LEN];
        response[0] = 0x91;
        for (i, value) in sleep.values().iter().enumerate() {
            put_u16_le(&mut response, 8 + i * 2, *value);
        }
        assert_eq!(parse_sleep(Family::Yc3123, &response), sleep);
    }

    #[test]
    fn opcoes_bit1_das_flags_sempre_zero() {
        let options = Options {
            flags: Some(0xFF),
            fn_layer: Some(1),
            power: Some(2),
            ..Options::default()
        };
        let packet = options_write_packet(Family::Yc3121, &options);
        assert_eq!(&packet[0..5], &[0x06, 0, 0xFD, 1, 2]);

        let options = Options {
            fn_layer: Some(1),
            anti_ghosting: Some(1),
            rapid_trigger: Some(25),
            wasd_swap: Some(0),
            ..Options::default()
        };
        let packet = options_write_packet(Family::Yc3123, &options);
        assert_eq!(&packet[0..6], &[0x09, 0, 1, 1, 25, 0]);
    }

    #[test]
    fn tela_pacotes_nos_offsets_documentados() {
        let clock = ScreenClock {
            year: 2026,
            month: 12,
            day: 21,
            hour: 17,
            minute: 5,
            second: 9,
        };
        let packet = screen_clock_packet(&clock);
        assert_eq!(packet[0], 0x28);
        assert_eq!(packet[8], (2026 >> 8) as u8);
        assert_eq!(packet[9], (2026 & 0xFF) as u8);
        assert_eq!(&packet[10..15], &[12, 21, 17, 5, 9]);

        let stats = ScreenStats {
            disk_free_gb: 100,
            disk_total_gb: 500,
            memory_used_gb: 8,
            memory_total_gb: 16,
            cpu_percent: 42,
            cpu_temp_c: 61,
            network_sent_gb: 3,
            network_received_gb: 9,
        };
        let packet = screen_stats_packet(&stats);
        assert_eq!(packet[0], 0x22);
        assert_eq!(get_u16_le(&packet, 8), 100);
        assert_eq!(get_u16_le(&packet, 10), 500);
        assert_eq!(get_u16_le(&packet, 12), 8);
        assert_eq!(get_u16_le(&packet, 14), 16);
        assert_eq!(packet[16], 42);
        assert_eq!(packet[17], 61);
        assert_eq!(get_u16_le(&packet, 18), 3);
        assert_eq!(get_u16_le(&packet, 20), 9);
        // Pacote dourado da fonte aberta, byte a byte: opcode,
        // zeros nos bytes 1 a 6, checksum Bit7 0xDD no byte 7,
        // disco livre e total, memória usada e total, CPU,
        // temperatura e rede enviada e recebida, tudo u16
        // little-endian em GiB, e o resto zero.
        let dourado: [u8; 22] = [
            0x22, 0, 0, 0, 0, 0, 0, 0xDD, // opcode, zeros, checksum
            100, 0, 0xF4, 0x01, // disco livre 100, total 500
            8, 0, 16, 0, // memória usada 8, total 16
            42, 61, // CPU e temperatura
            3, 0, 9, 0, // rede enviada 3, recebida 9
        ];
        assert_eq!(&packet[..22], &dourado);
        assert!(packet[22..].iter().all(|b| *b == 0));
        // canSyncSystemInfo da fonte: só a YC3123 oferece
        // estatísticas no programa original.
        assert!(!Family::Yc3121.can_sync_system_info());
        assert!(Family::Yc3123.can_sync_system_info());

        let frame = ScreenFrame {
            width: 240,
            height: 135,
            rgb565_be_col_major: vec![0xAB; 240 * 135 * 2],
        };
        let packet = screen_announce_packet(0, 1, 5, &frame);
        assert_eq!(&packet[0..4], &[0xA5, 0, 1, 5]);
        let len = 240u32 * 135 * 2;
        assert_eq!(packet[4], (len & 0xFF) as u8);
        assert_eq!(packet[5], ((len >> 8) & 0xFF) as u8);
        // Caixa na fonte aberta: byte baixo de esquerda, topo,
        // direita e baixo nos bytes 8 a 11, alto nos 12 a 15.
        assert_eq!(&packet[8..12], &[0, 0, 240, 135]);
        assert_eq!(&packet[12..16], &[0, 0, 0, 0]);
        assert_eq!(packet[16], ((len >> 16) & 0xFF) as u8);
        assert_eq!(packet[17], ((len >> 24) & 0xFF) as u8);

        let packet = screen_data_packet(0, 1, 5, 0x0102, &[7u8; 56]);
        assert_eq!(&packet[0..4], &[0x25, 0, 1, 5]);
        assert_eq!(get_u16_le(&packet, 4), 0x0102);
        assert_eq!(packet[6], 56);
        assert_eq!(packet[8], 7);
        assert_eq!(packet[63], 7);
    }

    #[test]
    fn tabelas_de_slots_ordenadas_e_sem_repetir() {
        for family in [Family::Yc3121, Family::Yc3123] {
            let labels = slot_labels(family);
            assert!(labels.len() > 80);
            for pair in labels.windows(2) {
                assert!(pair[0].0 < pair[1].0, "slots fora de ordem ou repetidos");
            }
            assert_eq!(labels[0], (0, "Esc"));
        }
        assert!(slot_labels(Family::Yc3121).contains(&(65, "Fn")));
        assert!(slot_labels(Family::Yc3121).contains(&(97, "Vol+")));
        assert!(slot_labels(Family::Yc3123).contains(&(71, "Fn")));
        assert!(slot_labels(Family::Yc3123).contains(&(103, "Vol+")));
    }

    #[test]
    fn id_e_versao_de_firmware() {
        let mut response = [0u8; PACKET_LEN];
        response[0] = 0x8F;
        response[1..5].copy_from_slice(&1168u32.to_le_bytes());
        assert_eq!(parse_firmware_id(&response), 1168);
        assert_eq!(Family::from_firmware_id(1168), Some(Family::Yc3121));
        assert_eq!(Family::from_firmware_id(2730), Some(Family::Yc3123));
        assert_eq!(Family::from_firmware_id(999), None);

        response[7] = 0x34;
        response[8] = 0x12;
        assert_eq!(parse_firmware_version(Family::Yc3123, &response), 0x1234);

        let mut response = [0u8; PACKET_LEN];
        response[0] = 0x80;
        response[1] = 0x34;
        response[2] = 0x12;
        assert_eq!(parse_firmware_version(Family::Yc3121, &response), 0x1234);
    }

    #[test]
    fn resposta_limites_de_quadro() {
        // Com report ID na frente: 65 bytes, eco no byte 1.
        let mut buf = [0u8; PACKET_LEN + 1];
        buf[1] = 0x87;
        buf[2] = 5;
        buf[64] = 0xAB;
        let response = parse_response_buffer(&buf, 65, 0x87).expect("eco válido");
        assert_eq!(response[0], 0x87);
        assert_eq!(response[1], 5);
        assert_eq!(response[63], 0xAB);
        // n maior que o buffer, até o maior usize, corta no buffer.
        assert_eq!(
            parse_response_buffer(&buf, usize::MAX, 0x87).expect("eco válido"),
            response
        );
        // Sem report ID: eco no byte 0, 64 bytes.
        let mut sem_id = [0u8; PACKET_LEN];
        sem_id[0] = 0x87;
        sem_id[63] = 0xCD;
        let response = parse_response_buffer(&sem_id, 64, 0x87).expect("eco válido");
        assert_eq!(response[63], 0xCD);
        // Resposta curta com eco volta completada com zeros.
        let curta = parse_response_buffer(&[0, 0x87, 9], 3, 0x87).expect("eco curto");
        assert_eq!(&curta[..2], &[0x87, 9]);
        assert!(curta[2..].iter().all(|&b| b == 0));
        // Sem eco, vazia ou só o report ID: erro, nunca pânico.
        assert!(parse_response_buffer(&buf, 65, 0x88).is_err());
        assert!(parse_response_buffer(&buf, 0, 0x87).is_err());
        assert!(parse_response_buffer(&buf, 1, 0x87).is_err());
        assert!(parse_response_buffer(&[], usize::MAX, 0x87).is_err());
        assert!(parse_response_buffer(&[0x87], 1, 0x87).is_ok());
    }

    #[test]
    fn trava_de_escrita_exige_id_da_familia_do_pid() {
        assert!(write_allowed(FIRMWARE_ID_YC3121, Family::Yc3121));
        assert!(write_allowed(FIRMWARE_ID_YC3123, Family::Yc3123));
        // Id documentado na família errada não grava.
        assert!(!write_allowed(FIRMWARE_ID_YC3121, Family::Yc3123));
        assert!(!write_allowed(FIRMWARE_ID_YC3123, Family::Yc3121));
        assert!(!write_allowed(0, Family::Yc3121));
        assert!(!write_allowed(9999, Family::Yc3123));
        assert_eq!(Family::from_pid(PID_YC3121), Some(Family::Yc3121));
        assert_eq!(Family::from_pid(PID_YC3123), Some(Family::Yc3123));
        assert_eq!(Family::from_pid(0x4016), None);
        assert_eq!(Family::Yc3121.pid(), 0x4015);
        assert_eq!(Family::Yc3123.pid(), 0x5002);
    }

    #[test]
    fn opcodes_por_familia_perfil_debounce_opcoes() {
        assert_eq!(profile_read_packet(Family::Yc3121)[0], 0x85);
        assert_eq!(profile_read_packet(Family::Yc3123)[0], 0x84);
        assert_eq!(profile_write_packet(Family::Yc3121, 2)[0], 0x05);
        assert_eq!(profile_write_packet(Family::Yc3123, 2)[0], 0x04);
        assert_eq!(debounce_read_packet(Family::Yc3121)[0], 0x91);
        assert_eq!(debounce_read_packet(Family::Yc3123)[0], 0x86);
        let packet = debounce_write_packet(Family::Yc3121, 8);
        assert_eq!(&packet[0..3], &[0x11, 0, 8]);
        let packet = debounce_write_packet(Family::Yc3123, 8);
        assert_eq!(&packet[0..2], &[0x06, 8]);

        let mut response = [0u8; PACKET_LEN];
        response[1] = 7;
        response[2] = 9;
        assert_eq!(parse_debounce(Family::Yc3121, &response), 9);
        assert_eq!(parse_debounce(Family::Yc3123, &response), 7);

        assert_eq!(options_read_packet(Family::Yc3121)[0], 0x86);
        assert_eq!(options_read_packet(Family::Yc3123)[0], 0x89);
        let mut response = [0u8; PACKET_LEN];
        response[1] = 1;
        response[2] = 2;
        response[3] = 3;
        response[4] = 4;
        response[5] = 5;
        let options = parse_options(Family::Yc3121, &response);
        assert_eq!(options.flags, Some(2));
        assert_eq!(options.fn_layer, Some(3));
        assert_eq!(options.power, Some(4));
        assert_eq!(options.system_os, None);
        let options = parse_options(Family::Yc3123, &response);
        assert_eq!(options.system_os, Some(1));
        assert_eq!(options.fn_layer, Some(2));
        assert_eq!(options.anti_ghosting, Some(3));
        assert_eq!(options.rapid_trigger, Some(4));
        assert_eq!(options.wasd_swap, Some(5));
        assert_eq!(options.flags, None);
        assert_eq!(options.low_power, None);
    }

    #[test]
    fn opcodes_matriz_tecla_e_cores_por_familia() {
        // Matriz comum e Fn, com o byte de sistema na YC3123 Fn.
        let packet = matrix_read_packet(Family::Yc3121, 1, false, 0, 3);
        assert_eq!(&packet[0..3], &[0x89, 1, 3]);
        let packet = matrix_read_packet(Family::Yc3121, 1, true, 0, 3);
        assert_eq!(&packet[0..3], &[0x90, 1, 3]);
        let packet = matrix_read_packet(Family::Yc3123, 1, false, 0, 3);
        assert_eq!(&packet[0..5], &[0x8A, 1, 0xFF, 3, 0]);
        let packet = matrix_read_packet(Family::Yc3123, 1, true, 2, 3);
        assert_eq!(&packet[0..5], &[0x90, 2, 1, 0xFF, 3]);
        for family in [Family::Yc3121, Family::Yc3123] {
            for fn_layer in [false, true] {
                let packet = matrix_read_packet(family, 0, fn_layer, 0, 0);
                assert_eq!(packet[7], checksum_bit7(&packet));
            }
        }

        let action = action_key(0x04);
        let packet = key_write_packet(Family::Yc3121, 1, false, 0, 8, action);
        assert_eq!(&packet[0..3], &[0x13, 1, 8]);
        assert_eq!(&packet[8..12], &action);
        let packet = key_write_packet(Family::Yc3121, 1, true, 0, 8, action);
        assert_eq!(&packet[0..3], &[0x15, 1, 8]);
        let packet = key_write_packet(Family::Yc3123, 1, false, 0, 8, action);
        assert_eq!(&packet[0..6], &[0x0A, 1, 8, 0, 0, 1]);
        assert_eq!(&packet[8..12], &action);
        let packet = key_write_packet(Family::Yc3123, 1, true, 2, 8, action);
        assert_eq!(&packet[0..6], &[0x10, 2, 1, 8, 0, 1]);
        assert_eq!(&packet[8..12], &action);

        let packet = per_key_read_packet(Family::Yc3121, 1, 2);
        assert_eq!(&packet[0..3], &[0x8C, 0, 2]);
        let packet = per_key_read_packet(Family::Yc3123, 1, 2);
        assert_eq!(&packet[0..4], &[0x8C, 1, 0xFF, 2]);
    }

    #[test]
    fn paginas_cortam_dados_no_limite_de_56() {
        let dados = [0x5Au8; 200];
        // Dados maiores que a página: só 56 entram, sem estourar.
        let packet = per_key_write_packet(Family::Yc3121, 0, 0, &dados, false);
        assert_eq!(&packet[0..5], &[0x0C, 0, 0x80, 0x01, 0]);
        assert!(packet[8..].iter().all(|&b| b == 0x5A));
        let packet = per_key_write_packet(Family::Yc3123, 1, 6, &dados, true);
        assert_eq!(&packet[0..6], &[0x0C, 1, 0xFF, 6, 56, 1]);
        // Última página curta: tamanho anunciado é o real.
        let packet = per_key_write_packet(Family::Yc3123, 1, 6, &dados[..42], true);
        assert_eq!(packet[4], 42);
        assert!(packet[8 + 42..].iter().all(|&b| b == 0));
        // Página vazia não quebra.
        let packet = per_key_write_packet(Family::Yc3123, 0, 0, &[], false);
        assert_eq!(packet[4], 0);

        let packet = macro_write_packet(Family::Yc3121, 3, 4, &dados, true);
        assert_eq!(&packet[0..5], &[0x16, 3, 4, 0x38, 1]);
        assert!(packet[8..].iter().all(|&b| b == 0x5A));
        let packet = macro_write_packet(Family::Yc3123, 3, 4, &dados[..32], true);
        assert_eq!(&packet[0..5], &[0x0B, 3, 4, 0x38, 1]);
        assert!(packet[8 + 32..].iter().all(|&b| b == 0));
        assert_eq!(macro_read_packet(3, 2)[0..3], [0x8B, 3, 2]);

        let packet = screen_data_packet(0, 1, 5, 0, &dados);
        assert_eq!(packet[6], 56);
        let packet = screen_data_packet(0, 1, 5, 0, &dados[..10]);
        assert_eq!(packet[6], 10);
        assert!(packet[8 + 10..].iter().all(|&b| b == 0));
    }

    #[test]
    fn macro_limites_exatos_do_bloco() {
        // 125 eventos curtos enchem o bloco com o terminador justo.
        let curtos: Vec<MacroEvent> = (0..125)
            .map(|_| MacroEvent {
                code: 0x04,
                pressed: true,
                delay_ms: 1,
            })
            .collect();
        let block = encode_macro_block(1, &curtos).expect("125 curtos cabem");
        let (_, read, terminated) = decode_macro_block(&block);
        assert_eq!(read.len(), 125);
        assert!(terminated);
        let mut demais = curtos.clone();
        demais.push(MacroEvent {
            code: 0x04,
            pressed: true,
            delay_ms: 1,
        });
        assert!(encode_macro_block(1, &demais).is_err());

        // Atraso no máximo do u16 vai e volta na forma longa.
        let events = vec![MacroEvent {
            code: 0x04,
            pressed: false,
            delay_ms: 65_535,
        }];
        let block = encode_macro_block(65_535, &events).expect("cabe");
        let (repeat, read, terminated) = decode_macro_block(&block);
        assert_eq!(repeat, 65_535);
        assert_eq!(read, events);
        assert!(terminated);
    }

    #[test]
    fn macro_leitura_cortada_nos_limites() {
        // Blocos curtos demais não derrubam e não fingem terminador.
        for tamanho in 0..8usize {
            let block = vec![0x04u8; tamanho];
            let _ = decode_macro_block(&block);
        }
        assert_eq!(decode_macro_block(&[]), (0, Vec::new(), false));
        assert_eq!(decode_macro_block(&[1]), (0, Vec::new(), false));
        // Só repetições e terminador parcial.
        let (_, events, terminated) = decode_macro_block(&[1, 0, 0, 0]);
        assert!(events.is_empty());
        assert!(!terminated);
        let (_, _, terminated) = decode_macro_block(&[1, 0, 0, 0, 0, 0]);
        assert!(terminated);
        // Evento longo cortado no meio do atraso.
        let (_, events, terminated) = decode_macro_block(&[1, 0, 0x04, 0x80, 0x10]);
        assert!(events.is_empty());
        assert!(!terminated);
        // Evento curto no último byte, sem terminador depois.
        let (_, events, terminated) = decode_macro_block(&[1, 0, 0x04, 0x8A]);
        assert_eq!(events.len(), 1);
        assert!(!terminated);
    }

    #[test]
    fn iluminacao_leitura_com_bytes_no_maximo() {
        // Resposta toda 0xFF: velocidade e brilho limitados, opção
        // é o nibble alto e a cor volta como veio.
        let response = [0xFFu8; PACKET_LEN];
        for family in [Family::Yc3121, Family::Yc3123] {
            let lighting = parse_lighting(family, false, &response);
            assert_eq!(lighting.mode, 0xFF);
            assert_eq!(lighting.speed, 0);
            assert_eq!(lighting.brightness, 4);
            assert_eq!(lighting.option, 15);
            assert_eq!(lighting.color, Some((0xFF, 0xFF, 0xFF)));
            let side = parse_lighting(family, true, &response);
            assert_eq!(side.speed, 3);
        }
        // Escrita limita velocidade, brilho e opção acima da faixa.
        let lighting = Lighting {
            mode: 1,
            speed: 255,
            brightness: 255,
            color: None,
            option: 255,
        };
        let packet = lighting_write_packet(Family::Yc3123, false, &lighting);
        assert_eq!(packet[2], 0);
        assert_eq!(packet[3], 4);
        assert_eq!(packet[4], (15 << 4) | 8);
        let packet = lighting_write_packet(Family::Yc3123, true, &lighting);
        assert_eq!(packet[2], 3);
    }
    #[test]
    fn bateria_do_receptor_byte2_e_offline_byte4() {
        // [00 canRead kb mouse kbOffline mouseOffline canSend]
        assert_eq!(
            parse_receiver_status(&[0, 1, 72, 55, 0, 0, 1]),
            Some((true, Some(72)))
        );
        assert_eq!(
            parse_receiver_status(&[0, 1, 72, 55, 1, 0, 1]),
            Some((false, None))
        );
        assert_eq!(
            parse_receiver_status(&[0, 1, 0, 55, 0, 0, 1]),
            Some((true, None))
        );
        assert_eq!(parse_receiver_status(&[0, 0, 0, 0, 0, 0]), None);
        assert_eq!(
            parse_receiver_status(&[0, 1, 140, 55, 0, 0, 1]),
            Some((true, None))
        );
        assert_eq!(parse_receiver_status(&[1, 1, 72]), None);
    }

    #[test]
    fn status_da_ponte_com_e_sem_report_id() {
        // Sem report ID: [pronta, bateria kb, bateria mouse,
        // offline kb, offline mouse, escrita pronta, vínculo].
        let mut sem_id = [0u8; PACKET_LEN];
        sem_id[..7].copy_from_slice(&[1, 72, 55, 0, 0, 1, 3]);
        let status = parse_receiver_bridge_status(&sem_id, PACKET_LEN).unwrap();
        assert!(status.response_ready && status.write_done);
        assert_eq!(status.keyboard_battery, 72);
        assert!(!status.keyboard_offline);
        assert_eq!(status.link_mask, 3);
        // Com report ID na frente, tudo desloca um byte.
        let mut com_id = [0u8; PACKET_LEN + 1];
        com_id[1..8].copy_from_slice(&[0, 45, 55, 1, 0, 1, 1]);
        let status = parse_receiver_bridge_status(&com_id, PACKET_LEN + 1).unwrap();
        assert!(!status.response_ready && status.keyboard_offline);
        assert_eq!(status.keyboard_battery, 45);
        assert_eq!(parse_receiver_bridge_status(&[1, 72], 2), None);
        assert_eq!(
            parse_receiver_bridge_status(&sem_id, 999)
                .unwrap()
                .keyboard_battery,
            72
        );
    }

    #[test]
    fn troca_de_transporte_ao_vivo_nos_dois_sentidos() {
        // Assinatura é cabo, receptor. Começa no receptor.
        let mut vigia = VigiaTransporte::default();
        assert!(!vigia.observar((false, true)));
        assert!(!vigia.observar((false, true)));
        // Pluga o cabo e troca para cabo: primeira observação é
        // candidata, segunda estável dispara a leitura nova.
        assert!(!vigia.observar((true, true)));
        assert!(vigia.observar((true, true)));
        assert!(!vigia.observar((true, true)));
        // Despluga e volta para o receptor: mesmo caminho.
        assert!(!vigia.observar((false, true)));
        assert!(vigia.observar((false, true)));
        // Cabo sozinho para receptor sozinho, receptor tirado.
        assert!(!vigia.observar((true, false)));
        assert!(vigia.observar((true, false)));
        assert!(!vigia.observar((false, true)));
        assert!(vigia.observar((false, true)));
        // Tremida de enumeração no meio da troca não dispara:
        // candidato que volta ao confirmado é esquecido.
        assert!(!vigia.observar((true, true)));
        assert!(!vigia.observar((false, true)));
        assert!(!vigia.observar((true, true)));
        assert!(vigia.observar((true, true)));
        // Confirmar depois de leitura completa não dispara de
        // novo na mesma assinatura.
        vigia.confirmar((false, false));
        assert!(!vigia.observar((false, false)));
    }

    #[test]
    fn estatisticas_sem_eco_e_resposta_velha_do_8f() {
        // Recorte da captura real: depois de enviar 0x22, ler
        // devolveu o eco velho da identificação. Isso não é eco
        // do 22 nem recusa: 0x22 é envio sem resposta, e o
        // caminho certo é send_only, sem ler depois.
        let velha = [
            0x00, 0x8F, 0x90, 0x04, 0, 0, 0, 0, 0, 0x70, 0, 0, 0, 0, 0, 0, 0,
        ];
        assert!(parse_response_buffer(&velha, velha.len(), 0x22).is_err());
        let id = parse_response_buffer(&velha, velha.len(), 0x8F).expect("eco do 8F");
        assert_eq!(id[0], 0x8F);
        assert_eq!(parse_firmware_id(&id), 0x0490);
    }

    #[test]
    fn imagem_progresso_cancelamento_e_prazo() {
        let meio = ProgressoImagem {
            quadro: 0,
            quadros: 2,
            pagina: 579,
            paginas: 1158,
        };
        assert_eq!(meio.percentual(), 25);
        let fim = ProgressoImagem {
            quadro: 1,
            quadros: 2,
            pagina: 1158,
            paginas: 1158,
        };
        assert_eq!(fim.percentual(), 100);
        assert_eq!(prazo_imagem(1), Duration::from_secs(20));
        assert_eq!(prazo_imagem(48), Duration::from_secs(255));
        assert_eq!(
            passo_imagem(false, Duration::from_secs(1), prazo_imagem(1)),
            PassoImagem::Seguir
        );
        assert_eq!(
            passo_imagem(true, Duration::from_secs(1), prazo_imagem(1)),
            PassoImagem::Cancelado
        );
        assert_eq!(
            passo_imagem(false, Duration::from_secs(21), prazo_imagem(1)),
            PassoImagem::PrazoEsgotado
        );
        // Cancelamento manda mesmo com o prazo estourado.
        assert_eq!(
            passo_imagem(true, Duration::from_secs(99), prazo_imagem(1)),
            PassoImagem::Cancelado
        );
    }

    fn obs(seq: u64, hora_ms: u64) -> ObservacaoK86 {
        ObservacaoK86 {
            seq,
            fonte: "teste",
            hora_ms,
            ..ObservacaoK86::default()
        }
    }

    #[test]
    fn maquina_k86_cenarios_do_estado() {
        // 2,4 GHz sem cabo.
        let mut m = MaquinaK86::default();
        let mut o = obs(1, 1000);
        o.cabo_presente = Some(false);
        o.receptor_presente = Some(true);
        o.receptor_online = Some(true);
        o.link = Some(true);
        o.tem_bateria = true;
        o.bateria = Some(70);
        m.observar(o);
        assert_eq!(m.modo(1000), ModoK86::Receptor);
        assert_eq!(m.rotulo(1000), "receptor 2,4 GHz");
        assert!(!m.carregando());

        // 2,4 GHz com cabo carregando e sessão pelo cabo: o
        // vínculo fresco prova o receptor, era o defeito.
        let mut o = obs(2, 2000);
        o.cabo_presente = Some(true);
        m.observar(o.clone());
        m.observar(obs(3, 3000));
        let mut o = obs(3, 3000);
        o.cabo_presente = Some(true);
        o.receptor_online = Some(true);
        o.link = Some(true);
        o.tem_sessao = true;
        o.sessao = Some(Transport::Cable);
        o.tem_bateria = true;
        o.bateria = Some(71);
        m.observar(o);
        assert_eq!(m.modo(3000), ModoK86::Receptor);
        assert_eq!(m.rotulo(3000), "receptor 2,4 GHz carregando pelo cabo");

        // Cabo ativo sem vínculo: modo cabo carregando, e a 100
        // carga completa.
        let mut m = MaquinaK86::default();
        let mut o = obs(1, 1000);
        o.cabo_presente = Some(true);
        o.tem_sessao = true;
        o.sessao = Some(Transport::Cable);
        o.tem_bateria = true;
        o.bateria = Some(80);
        m.observar(o);
        assert_eq!(m.rotulo(1000), "cabo USB carregando");
        let mut o = obs(2, 2000);
        o.tem_bateria = true;
        o.bateria = Some(100);
        m.observar(o);
        assert_eq!(m.rotulo(2000), "cabo USB carga completa");
        assert!(!m.carregando());

        // Retirada do cabo com histerese: uma ausência isolada
        // não muda, duas seguidas retiram e encerram inferido.
        let mut o = obs(3, 3000);
        o.cabo_presente = Some(false);
        m.observar(o);
        assert!(m.cabo_presente());
        let mut o = obs(4, 4000);
        o.cabo_presente = Some(false);
        o.tem_sessao = true;
        o.sessao = None;
        m.observar(o);
        assert!(!m.cabo_presente());
        assert_eq!(m.modo(4000), ModoK86::SemLigacao);

        // Receptor dormindo com cabo e sessão cabo: cabo manda.
        let mut m = MaquinaK86::default();
        let mut o = obs(1, 1000);
        o.cabo_presente = Some(true);
        o.receptor_presente = Some(true);
        o.receptor_online = Some(false);
        o.link = Some(false);
        o.tem_sessao = true;
        o.sessao = Some(Transport::Cable);
        o.tem_bateria = true;
        o.bateria = Some(60);
        m.observar(o);
        assert_eq!(m.rotulo(1000), "cabo USB carregando");

        // Receptor presente sem online e sem cabo: dormindo.
        let mut m = MaquinaK86::default();
        let mut o = obs(1, 1000);
        o.cabo_presente = Some(false);
        o.receptor_presente = Some(true);
        o.receptor_online = Some(false);
        m.observar(o);
        assert_eq!(m.rotulo(1000), "receptor presente, teclado dormindo");

        // Cabo sozinho sem sessão: modo não confirmado.
        let mut m = MaquinaK86::default();
        let mut o = obs(1, 1000);
        o.cabo_presente = Some(true);
        m.observar(o);
        assert_eq!(m.rotulo(1000), "cabo presente, modo não confirmado");
    }

    #[test]
    fn maquina_k86_fora_de_ordem_e_tremida() {
        // Leitura velha não sobrescreve a nova, grupo a grupo:
        // foto velha ainda traz a sessão que a leve não tinha.
        let mut m = MaquinaK86::default();
        let mut o = obs(10, 10000);
        o.cabo_presente = Some(true);
        o.receptor_online = Some(true);
        o.link = Some(true);
        o.tem_bateria = true;
        o.bateria = Some(75);
        m.observar(o);
        let mut velha = obs(5, 5000);
        velha.cabo_presente = Some(false);
        velha.receptor_online = Some(false);
        velha.link = Some(false);
        velha.tem_sessao = true;
        velha.sessao = Some(Transport::Cable);
        velha.tem_bateria = true;
        velha.bateria = Some(70);
        m.observar(velha);
        assert!(m.cabo_presente());
        assert!(m.receptor_online());
        assert_eq!(m.bateria(), Some(75));
        assert_eq!(m.modo(10000), ModoK86::Receptor);

        // Tremida de enumeração: ausência isolada entre
        // presenças não desliga o carregando.
        let mut o = obs(11, 11000);
        o.cabo_presente = Some(false);
        m.observar(o);
        let mut o = obs(12, 12000);
        o.cabo_presente = Some(true);
        m.observar(o);
        assert!(m.cabo_presente());
        assert!(m.carregando());
    }

    #[test]
    fn maquina_k86_subida_sem_cabo_enumerado() {
        let mut m = MaquinaK86::default();
        for (seq, nivel) in [(1, 50), (2, 51), (3, 52)] {
            let mut o = obs(seq, seq * 1000);
            o.cabo_presente = Some(false);
            o.receptor_presente = Some(true);
            o.receptor_online = Some(true);
            o.link = Some(true);
            o.tem_bateria = true;
            o.bateria = Some(nivel);
            m.observar(o);
        }
        // Subiu dois pontos desde a base: carregando inferido,
        // sem cabo enumerado, e o modo segue receptor.
        assert!(m.inferido());
        assert!(m.carregando());
        assert_eq!(m.modo(3000), ModoK86::Receptor);
        // Queda encerra a inferência.
        let mut o = obs(4, 4000);
        o.tem_bateria = true;
        o.bateria = Some(51);
        m.observar(o);
        assert!(!m.inferido());
        assert!(m.diagnostico(4000).contains("máquina de estados"));
    }
}
