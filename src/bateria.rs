//! Histórico de bateria unificado dos aparelhos.
//!
//! Otimização 4 da auditoria aprovada em 2026-12-30: antes eram
//! cinco cópias da mesma lógica, cada amostra aceita reescrevendo
//! o arquivo inteiro, até 4.000 amostras e cerca de 88 KB, na
//! thread da interface. Agora um gravador só, com fila própria:
//! gravações próximas do mesmo aparelho são juntadas na mais
//! nova, a escrita é atômica por temporário e rename, e roda
//! fora da thread da interface. Nenhuma amostra se perde: a
//! fila guarda o histórico completo mais novo de cada aparelho
//! e a previsão aprendida lê o mesmo vetor de sempre.

#[cfg(not(test))]
use std::collections::HashMap;
#[cfg(not(test))]
use std::sync::mpsc::{Receiver, Sender};
#[cfg(not(test))]
use std::sync::OnceLock;
#[cfg(not(test))]
use std::time::Duration;

/// Amostra nova vale registrar: percentual ou marca de carga
/// diferentes da última, ou meia hora desde ela. Mesma regra
/// que os cinco aparelhos já usavam, agora num lugar só.
pub fn amostra_vale(
    historico: &[(u64, u8, bool)],
    agora: u64,
    nivel: u8,
    carregando: bool,
) -> bool {
    match historico.last() {
        Some((t, ultimo, ultima_marca)) => {
            *ultimo != nivel || *ultima_marca != carregando || agora.saturating_sub(*t) >= 1800
        }
        None => true,
    }
}

/// Registra a amostra no histórico em memória e enfileira a
/// gravação. Devolve verdadeiro quando a amostra entrou. A poda
/// de 60 dias e o teto de 4.000 amostras são os de sempre.
pub fn registrar(
    historico: &mut Vec<(u64, u8, bool)>,
    nome_arquivo: &str,
    agora: u64,
    nivel: u8,
    carregando: bool,
) -> bool {
    if !amostra_vale(historico, agora, nivel, carregando) {
        return false;
    }
    historico.push((agora, nivel, carregando));
    let corte = agora.saturating_sub(60 * 24 * 3600);
    historico.retain(|(t, _, _)| *t >= corte);
    if historico.len() > 4000 {
        let excesso = historico.len() - 4000;
        historico.drain(..excesso);
    }
    #[cfg(not(test))]
    enfileirar(nome_arquivo, historico.clone());
    #[cfg(test)]
    let _ = nome_arquivo;
    true
}

#[cfg(not(test))]
type Pedido = (String, Vec<(u64, u8, bool)>);

#[cfg(not(test))]
fn fila() -> &'static Sender<Pedido> {
    static FILA: OnceLock<Sender<Pedido>> = OnceLock::new();
    FILA.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Pedido>();
        std::thread::spawn(move || gravador(rx));
        tx
    })
}

#[cfg(not(test))]
fn enfileirar(nome_arquivo: &str, historico: Vec<(u64, u8, bool)>) {
    let _ = fila().send((nome_arquivo.to_string(), historico));
}

/// Thread gravadora: espera o primeiro pedido, junta os que
/// chegarem numa janela curta ficando com o mais novo de cada
/// arquivo, e grava um por vez. Amostra nenhuma se perde
/// porque cada pedido carrega o histórico completo até ela.
#[cfg(not(test))]
fn gravador(rx: Receiver<Pedido>) {
    while let Ok(primeiro) = rx.recv() {
        let mut pendentes: HashMap<String, Vec<(u64, u8, bool)>> = HashMap::new();
        pendentes.insert(primeiro.0, primeiro.1);
        // Janela curta para juntar gravações próximas, como as
        // de vários aparelhos lidos no mesmo ciclo da interface.
        while let Ok(pedido) = rx.recv_timeout(Duration::from_millis(250)) {
            pendentes.insert(pedido.0, pedido.1);
        }
        for (nome, historico) in pendentes {
            gravar(&nome, &historico);
        }
    }
}

/// Escrita atômica: temporário na mesma pasta, sincroniza e
/// renomeia por cima. Cair no meio nunca deixa histórico
/// truncado para a previsão ler na abertura seguinte.
#[cfg(not(test))]
fn gravar(nome_arquivo: &str, historico: &[(u64, u8, bool)]) {
    use std::io::Write;
    let Ok(texto) = serde_json::to_string(historico) else {
        return;
    };
    let caminho = crate::Settings::dir().join(nome_arquivo);
    if let Some(dir) = caminho.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let temporario = caminho.with_extension("json.tmp");
    let gravado = (|| -> std::io::Result<()> {
        let mut arquivo = std::fs::File::create(&temporario)?;
        arquivo.write_all(texto.as_bytes())?;
        arquivo.sync_all()
    })();
    if gravado.is_ok() {
        let _ = std::fs::rename(&temporario, &caminho);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amostra_vale_sem_repetir() {
        let historico = vec![(1000, 80, false)];
        assert!(!amostra_vale(&historico, 1100, 80, false));
        assert!(amostra_vale(&historico, 1100, 79, false));
        assert!(amostra_vale(&historico, 1100, 80, true));
        assert!(amostra_vale(&historico, 1000 + 1800, 80, false));
        assert!(amostra_vale(&[], 0, 50, false));
    }

    #[test]
    fn registrar_poda_e_teto_sem_perder_a_nova() {
        let mut historico: Vec<(u64, u8, bool)> = (0..4005u64)
            .map(|i| (1_000_000 + i * 60, 50, false))
            .collect();
        // Amostra velha demais sai na poda de 60 dias.
        historico.insert(0, (10, 90, false));
        let agora = 1_000_000 + 4005 * 60;
        assert!(registrar(
            &mut historico,
            "teste-historico.json",
            agora,
            49,
            false
        ));
        assert!(historico.len() <= 4000);
        assert_eq!(historico.last(), Some(&(agora, 49, false)));
        assert!(historico.iter().all(|(t, _, _)| *t > 10));
        // Repetida no mesmo instante não entra de novo.
        assert!(!registrar(
            &mut historico,
            "teste-historico.json",
            agora + 10,
            49,
            false
        ));
    }
}
