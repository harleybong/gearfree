//! Recursos do executável Windows: manifesto de controles comuns
//! versão 6, sem o qual o GPUI nem abre (TaskDialogIndirect só
//! existe no comctl32 v6), o ícone de engrenagem do Perin e o
//! VERSIONINFO com nome Perin, que aparece nas propriedades do
//! Perin.exe. O bloco VERSIONINFO do caminho MinGW fica em
//! manifest.rc; manter os dois iguais ao trocar a versão.
//!
//! Fontes Inter e ícone ficam no repositório em base64 texto e são
//! gerados aqui, para o código subir inteiro sem binários soltos.

fn decode_b64(text: &str) -> Vec<u8> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for &c in text.as_bytes() {
        if c == b'=' {
            break;
        }
        if let Some(v) = val(c) {
            acc = (acc << 6) | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
            }
        }
    }
    out
}

fn gerar(origem_b64: &str, destino: &std::path::Path) {
    println!("cargo:rerun-if-changed={origem_b64}");
    let texto = std::fs::read_to_string(origem_b64).expect("ler arquivo base64");
    std::fs::write(destino, decode_b64(&texto)).expect("gerar arquivo a partir do base64");
}

/// Bloco VERSIONINFO do Perin para o rc gerado no caminho MSVC,
/// com a versão vinda do Cargo.toml. Só ASCII, para o rc.exe e o
/// windres lerem igual. O mesmo bloco, com a versão escrita, fica
/// em manifest.rc para o caminho MinGW.
fn versioninfo_rc() -> String {
    let versao = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "2.0.0".into());
    let mut partes = versao.split('.');
    let maior = partes.next().unwrap_or("2");
    let menor = partes.next().unwrap_or("0");
    let patch = partes.next().unwrap_or("0");
    format!(
        "1 VERSIONINFO\n\
         FILEVERSION {maior},{menor},{patch},0\n\
         PRODUCTVERSION {maior},{menor},{patch},0\n\
         FILEFLAGSMASK 0x3fL\n\
         FILEFLAGS 0x0L\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         FILESUBTYPE 0x0L\n\
         BEGIN\n\
         BLOCK \"StringFileInfo\"\n\
         BEGIN\n\
         BLOCK \"040904b0\"\n\
         BEGIN\n\
         VALUE \"CompanyName\", \"Harley Nascimento\"\n\
         VALUE \"FileDescription\", \"Perin, configurador de perifericos no PC\"\n\
         VALUE \"FileVersion\", \"{versao}.0\"\n\
         VALUE \"InternalName\", \"Perin\"\n\
         VALUE \"OriginalFilename\", \"Perin.exe\"\n\
         VALUE \"ProductName\", \"Perin\"\n\
         VALUE \"ProductVersion\", \"{versao}.0\"\n\
         END\n\
         END\n\
         BLOCK \"VarFileInfo\"\n\
         BEGIN\n\
         VALUE \"Translation\", 0x409, 1200\n\
         END\n\
         END\n"
    )
}

fn main() {
    println!("cargo:rerun-if-changed=manifest.xml");
    println!("cargo:rerun-if-changed=manifest.rc");
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let out_dir = std::path::Path::new(&out);
    for fonte in ["Inter-Regular.otf", "Inter-SemiBold.otf", "Inter-Bold.otf"] {
        gerar(&format!("ui/fonts/{fonte}.b64"), &out_dir.join(fonte));
    }
    // O instalador e o manifest.rc usam assets/icon.ico; gera se faltar.
    let ico = std::path::Path::new("assets/icon.ico");
    if !ico.exists() {
        gerar("assets/icon.ico.b64", ico);
    } else {
        println!("cargo:rerun-if-changed=assets/icon.ico.b64");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // No MSVC o manifesto não entra pelo recurso rc: o link.exe
        // gera o dele e colide com o nosso MANIFEST 1 (CVTRES
        // CVT1100, LNK1123 no CI). Aqui o rc leva só o ícone e o
        // manifesto de controles comuns versão 6 vai pelo próprio
        // link.exe. O rustc-link-arg genérico alcança o executável
        // e o binário de testes unitários; a variante
        // rustc-link-arg-tests é inválida neste pacote, que não
        // tem alvo de teste de integração (CI #4).
        let raiz = std::env::current_dir().expect("pasta do projeto");
        let manifesto = raiz.join("manifest.xml");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            manifesto.display()
        );
        let icone = raiz.join("assets").join("icon.ico");
        let rc_icon = out_dir.join("icone.rc");
        std::fs::write(
            &rc_icon,
            format!(
                "1 ICON \"{}\"\n{}",
                icone.display().to_string().replace('\\', "\\\\"),
                versioninfo_rc()
            ),
        )
        .expect("gerar rc só com ícone");
        let res = format!("{out}/recursos.res");
        let rc = achar_rc().expect("rc.exe não encontrado para embutir o ícone");
        let s = std::process::Command::new(&rc)
            .args(["/nologo", &format!("/fo{res}"), &rc_icon.to_string_lossy()])
            .status()
            .expect("rodar o rc.exe");
        assert!(s.success(), "rc.exe falhou ao gerar os recursos");
        println!("cargo:rustc-link-arg={res}");
        return;
    }
    let obj = format!("{out}/recursos.o");
    let windres = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") {
        "x86_64-w64-mingw32-windres"
    } else {
        "windres"
    };
    let status = std::process::Command::new(windres)
        .args(["manifest.rc", "-O", "coff", "-o", &obj])
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={obj}");
        }
        _ => {
            // Runner Windows do GitHub com MSVC: usa o rc.exe do SDK.
            let res = format!("{out}/recursos.res");
            let rc = achar_rc()
                .expect("windres e rc.exe não encontrados para embutir manifesto e ícone");
            let s = std::process::Command::new(&rc)
                .args(["/nologo", &format!("/fo{res}"), "manifest.rc"])
                .status()
                .expect("rodar o rc.exe");
            assert!(s.success(), "rc.exe falhou ao gerar os recursos");
            println!("cargo:rustc-link-arg={res}");
        }
    }
}

fn achar_rc() -> Option<std::path::PathBuf> {
    if std::process::Command::new("rc.exe")
        .arg("/?")
        .output()
        .is_ok()
    {
        return Some("rc.exe".into());
    }
    let base = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut candidatos: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(versoes) = std::fs::read_dir(base) {
        for v in versoes.flatten() {
            let p = v.path().join(r"x64\rc.exe");
            if p.exists() {
                candidatos.push(p);
            }
        }
    }
    candidatos.sort();
    candidatos.pop()
}
