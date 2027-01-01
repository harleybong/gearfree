//! Peças puras da atualização pelo GitHub.
//!
//! Auditoria B aprovada em 2026-12-30: download com progresso
//! visível, prazo máximo, tentar de novo pelo mesmo botão,
//! arquivo temporário único e conferência de tamanho e de hash
//! SHA-256 quando a release publicar o digest do asset. Hash
//! divergente recusa abrir o instalador. O SHA-256 é código
//! próprio, sem dependência nova, conferido contra vetores
//! conhecidos nos testes.

use std::time::Duration;

/// Prazo máximo do download inteiro do instalador. Passou
/// disso, a tentativa falha com motivo e o mesmo botão tenta
/// de novo, em vez de ficar pendurado para sempre.
pub const PRAZO_DOWNLOAD: Duration = Duration::from_secs(180);

/// Página do Perin na Microsoft Store, produto publicado.
/// Versão da loja abre esta página, nunca a inicial genérica.
pub const LOJA_PRODUTO_URL: &str = "ms-windows-store://pdp/?ProductId=9PH4BJN5HLND";

/// Digest publicado no asset da release, no formato
/// "sha256:<hex>". Devolve o hex em minúsculas quando o formato
/// fecha, e nada quando o asset não publica digest utilizável:
/// sem digest não há conferência de hash, só a de tamanho.
pub fn digest_sha256_publicado(digest: Option<&str>) -> Option<String> {
    let hex = digest?.strip_prefix("sha256:")?.trim().to_ascii_lowercase();
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hex)
    } else {
        None
    }
}

/// Percentual do download para a tela, sem passar de 100 e sem
/// inventar total quando o tamanho esperado é desconhecido.
pub fn percentual_download(baixado: u64, esperado: u64) -> Option<u8> {
    if esperado == 0 {
        return None;
    }
    Some(((baixado.saturating_mul(100)) / esperado).min(100) as u8)
}

/// Nome do arquivo temporário único do download: versão, hora e
/// processo no nome, para duas tentativas nunca pisarem uma na
/// outra nem reusarem resto de download anterior.
pub fn nome_temporario(file_name: &str, agora_secs: u64, processo: u32) -> String {
    let base = file_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("Perin-instalador.exe");
    let tronco = base.strip_suffix(".exe").unwrap_or(base);
    format!("{tronco}-{agora_secs}-{processo}.download.exe")
}

/// SHA-256 incremental, código próprio pela especificação
/// FIPS 180-4. Alimenta com os pedaços do download e fecha com
/// o hex para conferir contra o digest publicado.
pub struct Sha256 {
    estado: [u32; 8],
    bloco: [u8; 64],
    no_bloco: usize,
    total: u64,
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            estado: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            bloco: [0; 64],
            no_bloco: 0,
            total: 0,
        }
    }

    pub fn alimentar(&mut self, mut dados: &[u8]) {
        self.total = self.total.saturating_add(dados.len() as u64);
        if self.no_bloco > 0 {
            let falta = 64 - self.no_bloco;
            let pegar = falta.min(dados.len());
            self.bloco[self.no_bloco..self.no_bloco + pegar].copy_from_slice(&dados[..pegar]);
            self.no_bloco += pegar;
            dados = &dados[pegar..];
            if self.no_bloco == 64 {
                let bloco = self.bloco;
                self.comprimir(&bloco);
                self.no_bloco = 0;
            }
        }
        while dados.len() >= 64 {
            let mut bloco = [0u8; 64];
            bloco.copy_from_slice(&dados[..64]);
            self.comprimir(&bloco);
            dados = &dados[64..];
        }
        if !dados.is_empty() {
            self.bloco[..dados.len()].copy_from_slice(dados);
            self.no_bloco = dados.len();
        }
    }

    fn comprimir(&mut self, bloco: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloco[i * 4],
                bloco[i * 4 + 1],
                bloco[i * 4 + 2],
                bloco[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            self.estado[0],
            self.estado[1],
            self.estado[2],
            self.estado[3],
            self.estado[4],
            self.estado[5],
            self.estado[6],
            self.estado[7],
        );
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (estado, valor) in self.estado.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *estado = estado.wrapping_add(valor);
        }
    }

    /// Fecha o hash e devolve o hex em minúsculas.
    pub fn hex_final(mut self) -> String {
        let bits = self.total.saturating_mul(8);
        self.alimentar(&[0x80]);
        while self.no_bloco != 56 {
            self.alimentar(&[0]);
        }
        // O comprimento entra sem passar pelo contador de total.
        let mut bloco = self.bloco;
        bloco[56..64].copy_from_slice(&bits.to_be_bytes());
        self.comprimir(&bloco);
        self.estado
            .iter()
            .map(|palavra| format!("{palavra:08x}"))
            .collect()
    }
}

/// Hash de um bloco inteiro de uma vez, para teste e conferência.
#[cfg(test)]
pub fn sha256_hex(dados: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.alimentar(dados);
    hash.hex_final()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vetores_conhecidos() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Incremental em pedaços irregulares, atravessando blocos.
        let dados = vec![b'a'; 100_000];
        let mut hash = Sha256::new();
        for pedaco in dados.chunks(777) {
            hash.alimentar(pedaco);
        }
        assert_eq!(hash.hex_final(), sha256_hex(&dados));
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn digest_publicado_so_no_formato_certo() {
        let hex = "a".repeat(64);
        assert_eq!(
            digest_sha256_publicado(Some(&format!("sha256:{hex}"))),
            Some(hex.clone())
        );
        assert_eq!(
            digest_sha256_publicado(Some(&format!("sha256:{}", hex.to_uppercase()))),
            Some(hex)
        );
        assert_eq!(digest_sha256_publicado(None), None);
        assert_eq!(digest_sha256_publicado(Some("sha256:curto")), None);
        assert_eq!(digest_sha256_publicado(Some(&"b".repeat(64))), None);
    }

    #[test]
    fn progresso_e_temporario_unico() {
        assert_eq!(percentual_download(50, 200), Some(25));
        assert_eq!(percentual_download(300, 200), Some(100));
        assert_eq!(percentual_download(50, 0), None);
        let a = nome_temporario("Perin-2.7.0-instalador.exe", 100, 42);
        let b = nome_temporario("Perin-2.7.0-instalador.exe", 101, 42);
        assert_ne!(a, b);
        assert!(a.ends_with(".download.exe"));
        assert!(!a.contains('/') && !a.contains('\\'));
    }
}
