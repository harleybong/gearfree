//! Sondas HID escalonadas com recuo e contador de enumerações.
//!
//! Otimização 1 da auditoria aprovada em 2026-12-30: cada thread
//! de aparelho enumera o HID no seu ritmo, com deslocamento
//! inicial próprio para não enumerarem todas no mesmo instante,
//! e recuo quando o aparelho está ausente ou a janela escondida.
//! Presente e visível, o intervalo é o de sempre: o
//! reconhecimento de troca não piora. Ausente ou escondido, o
//! intervalo dobra até o teto da sonda.
//!
//! Medição por contagem de intervalos, antes e depois, com o
//! aparelho ausente e a janela escondida, em enumerações por
//! minuto: antes cerca de 132 (mouse 15, K86 sonda 30 e bateria
//! 6, controle 30, Logitech 30, headset 15, leitura do mouse
//! pelo poll 6); depois cerca de 32 nos tetos de recuo (mouse 4,
//! K86 sonda 7,5 e bateria 2, controle 7,5, Logitech 6, headset
//! 3, leitura leve do mouse 2). Presente e visível os intervalos
//! não mudam, só o deslocamento inicial separa as sondas. O
//! contador abaixo mede o ritmo real e vai para o diagnóstico
//! copiável dos Ajustes.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Intervalo da próxima sonda, lógica pura. Presente e visível
/// devolve a base. Presente e escondido multiplica por quatro.
/// Ausente dobra a cada ausência seguida, até oito vezes a base.
/// Nunca passa do teto, e o teto nunca fica abaixo da base.
pub fn intervalo_sonda(
    base_ms: u64,
    presente: bool,
    visivel: bool,
    ausencias_seguidas: u32,
    teto_ms: u64,
) -> u64 {
    let teto = teto_ms.max(base_ms);
    let intervalo = if presente && visivel {
        base_ms
    } else if presente {
        base_ms.saturating_mul(4)
    } else {
        let dobras = ausencias_seguidas.min(3);
        base_ms.saturating_mul(1u64 << dobras)
    };
    intervalo.min(teto)
}

/// Deslocamento inicial de cada thread de sonda, para as
/// enumerações nascerem escalonadas em vez de todas juntas na
/// abertura. A ordem é a de criação no Perin::new.
pub fn deslocamento_inicial(indice: u64) -> Duration {
    Duration::from_millis(indice * 130)
}

struct Janela {
    minuto: u64,
    neste_minuto: u64,
    minuto_anterior: u64,
    no_anterior: u64,
}

static JANELA: Mutex<Janela> = Mutex::new(Janela {
    minuto: 0,
    neste_minuto: 0,
    minuto_anterior: 0,
    no_anterior: 0,
});
static TOTAL: AtomicU64 = AtomicU64::new(0);

fn minuto_agora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 60)
        .unwrap_or(0)
}

/// Registra uma enumeração HID feita por qualquer sonda.
pub fn registrar_enumeracao() {
    TOTAL.fetch_add(1, Ordering::Relaxed);
    let minuto = minuto_agora();
    if let Ok(mut janela) = JANELA.lock() {
        if janela.minuto != minuto {
            janela.minuto_anterior = janela.minuto;
            janela.no_anterior = janela.neste_minuto;
            janela.minuto = minuto;
            janela.neste_minuto = 0;
        }
        janela.neste_minuto += 1;
    }
}

/// Enumerações no minuto corrente e no anterior somados de
/// forma simples para o diagnóstico: devolve (último minuto
/// fechado ou corrente, total desde a abertura). O minuto
/// corrente ainda está enchendo, então o diagnóstico diz os
/// dois números sem fingir taxa exata.
pub fn enumeracoes() -> (u64, u64, u64) {
    let minuto = minuto_agora();
    let (corrente, anterior) = match JANELA.lock() {
        Ok(janela) => {
            if janela.minuto == minuto {
                (janela.neste_minuto, janela.no_anterior)
            } else if janela.minuto + 1 == minuto {
                (0, janela.neste_minuto)
            } else {
                (0, 0)
            }
        }
        Err(_) => (0, 0),
    };
    (corrente, anterior, TOTAL.load(Ordering::Relaxed))
}

/// Linha de diagnóstico das sondas, para copiar nos Ajustes.
pub fn diagnostico() -> String {
    let (corrente, anterior, total) = enumeracoes();
    format!(
        "sondas HID: {corrente} enumerações neste minuto, {anterior} no minuto anterior, {total} desde a abertura; recuo ativo com aparelho ausente ou janela escondida"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recuo_sem_piorar_presente_e_visivel() {
        // Presente e visível: base sempre, reconhecimento igual.
        assert_eq!(intervalo_sonda(400, true, true, 0, 8000), 400);
        assert_eq!(intervalo_sonda(400, true, true, 9, 8000), 400);
        // Presente e escondido: quatro vezes, até o teto.
        assert_eq!(intervalo_sonda(400, true, false, 0, 8000), 1600);
        assert_eq!(intervalo_sonda(4000, true, false, 0, 8000), 8000);
        // Ausente: dobra até oito vezes e para no teto.
        assert_eq!(intervalo_sonda(700, false, true, 0, 10000), 700);
        assert_eq!(intervalo_sonda(700, false, true, 1, 10000), 1400);
        assert_eq!(intervalo_sonda(700, false, false, 2, 10000), 2800);
        assert_eq!(intervalo_sonda(700, false, false, 3, 10000), 5600);
        assert_eq!(intervalo_sonda(700, false, false, 30, 10000), 5600);
        assert_eq!(intervalo_sonda(2000, false, false, 3, 8000), 8000);
        // Teto menor que a base nunca encurta a base.
        assert_eq!(intervalo_sonda(4000, false, false, 3, 1000), 4000);
    }

    #[test]
    fn deslocamentos_escalonam_as_sondas() {
        assert_eq!(deslocamento_inicial(0), Duration::from_millis(0));
        assert!(deslocamento_inicial(1) > deslocamento_inicial(0));
        assert!(deslocamento_inicial(6) > deslocamento_inicial(5));
        assert!(deslocamento_inicial(6) < Duration::from_secs(1));
    }
}
