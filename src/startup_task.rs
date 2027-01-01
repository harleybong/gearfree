//! Tarefa de inicialização do pacote da Microsoft Store.
//!
//! Auditoria A aprovada em 2026-12-30: instalado pela loja, o
//! início com o Windows é a StartupTask declarada no manifesto
//! do pacote, PerinStartup com --minimized, e não a chave Run
//! do registro. O interruptor dos Ajustes lê, liga e desliga a
//! tarefa de verdade pela API do Windows, e os estados que só o
//! usuário ou a política podem mudar são ditos na tela.
//!
//! A chamada WinRT é manual, com carregamento dinâmico de
//! combase.dll: sem dependência nova, sem importação nova no
//! executável e sem quebrar o build gnu. Fora de um pacote com
//! identidade a API não tem tarefa para devolver, e o erro é
//! dito em vez de fingido. A prova completa pede o pacote
//! instalado da loja, registrada como limite da rodada.

/// Estado da tarefa como o Windows devolve, StartupTaskState.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EstadoStartupTask {
    /// Desligada, pode ser ligada pelo app.
    Desligada,
    /// Desligada pelo usuário no Windows: só ele religa lá.
    DesligadaPeloUsuario,
    /// Ligada.
    Ligada,
    /// Desligada por política do administrador.
    DesligadaPorPolitica,
    /// Ligada por política do administrador.
    LigadaPorPolitica,
}

impl EstadoStartupTask {
    pub fn ligada(self) -> bool {
        matches!(self, Self::Ligada | Self::LigadaPorPolitica)
    }

    /// Código numérico do StartupTaskState, lógica pura.
    pub fn de_codigo(codigo: i32) -> Option<Self> {
        Some(match codigo {
            0 => Self::Desligada,
            1 => Self::DesligadaPeloUsuario,
            2 => Self::Ligada,
            3 => Self::DesligadaPorPolitica,
            4 => Self::LigadaPorPolitica,
            _ => return None,
        })
    }
}

#[cfg(not(windows))]
pub fn ler_estado() -> Result<EstadoStartupTask, String> {
    Err("tarefa de inicialização só existe no Windows".into())
}

#[cfg(not(windows))]
pub fn definir_ligada(_ligar: bool) -> Result<EstadoStartupTask, String> {
    Err("tarefa de inicialização só existe no Windows".into())
}

#[cfg(windows)]
pub use win::{definir_ligada, ler_estado};

#[cfg(windows)]
mod win {
    use super::EstadoStartupTask;
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    type HResult = i32;
    const S_OK: HResult = 0;
    const RO_INIT_MULTITHREADED: i32 = 1;
    // IAsyncStatus: Started 0, Completed 1, Canceled 2, Error 3.
    const ASYNC_COMPLETED: i32 = 1;

    #[repr(C)]
    struct Guid {
        dados1: u32,
        dados2: u16,
        dados3: u16,
        dados4: [u8; 8],
    }

    // IStartupTaskStatics, interface da fábrica de ativação de
    // Windows.ApplicationModel.StartupTask.
    const IID_STATICS: Guid = Guid {
        dados1: 0xEE5B60BD,
        dados2: 0xA148,
        dados3: 0x41A7,
        dados4: [0xB2, 0x6E, 0xE8, 0xB8, 0x8A, 0x1E, 0x62, 0xF8],
    };
    // IAsyncInfo, para esperar a operação terminar.
    const IID_ASYNC_INFO: Guid = Guid {
        dados1: 0x00000036,
        dados2: 0x0000,
        dados3: 0x0000,
        dados4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    type FnRoInitialize = unsafe extern "system" fn(i32) -> HResult;
    type FnRoUninitialize = unsafe extern "system" fn();
    type FnCreateString = unsafe extern "system" fn(*const u16, u32, *mut *mut c_void) -> HResult;
    type FnDeleteString = unsafe extern "system" fn(*mut c_void) -> HResult;
    type FnGetFactory =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;

    extern "system" {
        #[link_name = "LoadLibraryW"]
        fn carregar_biblioteca(nome: *const u16) -> isize;
        #[link_name = "GetProcAddress"]
        fn endereco_funcao(modulo: isize, nome: *const u8) -> usize;
    }

    fn largo(texto: &str) -> Vec<u16> {
        texto.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Função da vtable de um objeto COM ou WinRT pelo índice:
    /// 0 a 2 IUnknown, 3 a 5 IInspectable, métodos próprios a
    /// partir de 6.
    unsafe fn metodo<T>(objeto: *mut c_void, indice: usize) -> T {
        let vtable = *(objeto as *const *const *const c_void);
        let endereco = *vtable.add(indice);
        std::mem::transmute_copy(&endereco)
    }

    unsafe fn liberar(objeto: *mut c_void) {
        if !objeto.is_null() {
            let release: unsafe extern "system" fn(*mut c_void) -> u32 = metodo(objeto, 2);
            release(objeto);
        }
    }

    unsafe fn consultar(objeto: *mut c_void, iid: &Guid) -> Result<*mut c_void, String> {
        let query: unsafe extern "system" fn(
            *mut c_void,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult = metodo(objeto, 0);
        let mut saida: *mut c_void = std::ptr::null_mut();
        let hr = query(objeto, iid, &mut saida);
        if hr == S_OK && !saida.is_null() {
            Ok(saida)
        } else {
            Err(format!("interface WinRT não respondeu (0x{hr:08X})"))
        }
    }

    /// Espera uma operação assíncrona WinRT terminar e devolve o
    /// resultado dela. Prazo de 15 segundos: passou disso, erro
    /// dito, nunca espera infinita na abertura nem no clique.
    unsafe fn esperar_resultado(operacao: *mut c_void) -> Result<*mut c_void, String> {
        let info = consultar(operacao, &IID_ASYNC_INFO)?;
        let status_fn: unsafe extern "system" fn(*mut c_void, *mut i32) -> HResult =
            metodo(info, 7);
        let limite = Instant::now() + Duration::from_secs(15);
        let resultado = loop {
            let mut status = 0i32;
            let hr = status_fn(info, &mut status);
            if hr != S_OK {
                break Err(format!("estado da operação WinRT falhou (0x{hr:08X})"));
            }
            if status == ASYNC_COMPLETED {
                // IAsyncOperation<T>.GetResults, índice 8.
                let get_results: unsafe extern "system" fn(
                    *mut c_void,
                    *mut *mut c_void,
                ) -> HResult = metodo(operacao, 8);
                let mut valor: *mut c_void = std::ptr::null_mut();
                let hr = get_results(operacao, &mut valor);
                break if hr == S_OK {
                    Ok(valor)
                } else {
                    Err(format!("resultado da operação WinRT falhou (0x{hr:08X})"))
                };
            }
            if status == 2 || status == 3 {
                let erro_fn: unsafe extern "system" fn(*mut c_void, *mut HResult) -> HResult =
                    metodo(info, 8);
                let mut codigo: HResult = 0;
                erro_fn(info, &mut codigo);
                break Err(format!("operação WinRT terminou em erro (0x{codigo:08X})"));
            }
            if Instant::now() >= limite {
                break Err("operação WinRT passou do prazo de 15 segundos".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        };
        liberar(info);
        resultado
    }

    struct Combase {
        ro_uninitialize: FnRoUninitialize,
        create_string: FnCreateString,
        delete_string: FnDeleteString,
        get_factory: FnGetFactory,
    }

    fn carregar_combase() -> Result<Combase, String> {
        unsafe {
            let nome = largo("combase.dll");
            let modulo = carregar_biblioteca(nome.as_ptr());
            if modulo == 0 {
                return Err("combase.dll não carregou".into());
            }
            let buscar = |nome: &[u8]| -> Result<usize, String> {
                let endereco = endereco_funcao(modulo, nome.as_ptr());
                if endereco == 0 {
                    Err(format!(
                        "{} não existe na combase.dll",
                        String::from_utf8_lossy(&nome[..nome.len() - 1])
                    ))
                } else {
                    Ok(endereco)
                }
            };
            let ro_initialize: FnRoInitialize =
                std::mem::transmute_copy(&buscar(b"RoInitialize\0")?);
            let hr = ro_initialize(RO_INIT_MULTITHREADED);
            // S_FALSE, já inicializada nesta thread, também serve.
            if hr != S_OK && hr != 1 {
                return Err(format!("RoInitialize falhou (0x{hr:08X})"));
            }
            Ok(Combase {
                ro_uninitialize: std::mem::transmute_copy(&buscar(b"RoUninitialize\0")?),
                create_string: std::mem::transmute_copy(&buscar(b"WindowsCreateString\0")?),
                delete_string: std::mem::transmute_copy(&buscar(b"WindowsDeleteString\0")?),
                get_factory: std::mem::transmute_copy(&buscar(b"RoGetActivationFactory\0")?),
            })
        }
    }

    /// Abre a tarefa PerinStartup do pacote atual. Devolve o
    /// objeto da tarefa e a combase carregada, para o chamador
    /// liberar os dois na ordem certa.
    fn abrir_tarefa() -> Result<(Combase, *mut c_void), String> {
        let combase = carregar_combase()?;
        unsafe {
            let classe_texto: Vec<u16> = "Windows.ApplicationModel.StartupTask"
                .encode_utf16()
                .collect();
            let mut classe: *mut c_void = std::ptr::null_mut();
            let hr = (combase.create_string)(
                classe_texto.as_ptr(),
                classe_texto.len() as u32,
                &mut classe,
            );
            if hr != S_OK {
                (combase.ro_uninitialize)();
                return Err(format!("nome da classe WinRT falhou (0x{hr:08X})"));
            }
            let mut fabrica: *mut c_void = std::ptr::null_mut();
            let hr = (combase.get_factory)(classe, &IID_STATICS, &mut fabrica);
            (combase.delete_string)(classe);
            if hr != S_OK || fabrica.is_null() {
                (combase.ro_uninitialize)();
                return Err(format!(
                    "fábrica da StartupTask não respondeu (0x{hr:08X}); fora de um pacote com identidade não há tarefa"
                ));
            }
            // IStartupTaskStatics.GetAsync(taskId), índice 7.
            let get_async: unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> HResult = metodo(fabrica, 7);
            let id_texto: Vec<u16> = "PerinStartup".encode_utf16().collect();
            let mut id: *mut c_void = std::ptr::null_mut();
            let hr = (combase.create_string)(id_texto.as_ptr(), id_texto.len() as u32, &mut id);
            if hr != S_OK {
                liberar(fabrica);
                (combase.ro_uninitialize)();
                return Err(format!("nome da tarefa falhou (0x{hr:08X})"));
            }
            let mut operacao: *mut c_void = std::ptr::null_mut();
            let hr = get_async(fabrica, id, &mut operacao);
            (combase.delete_string)(id);
            liberar(fabrica);
            if hr != S_OK || operacao.is_null() {
                (combase.ro_uninitialize)();
                return Err(format!("GetAsync da StartupTask falhou (0x{hr:08X})"));
            }
            let tarefa = esperar_resultado(operacao);
            liberar(operacao);
            match tarefa {
                Ok(tarefa) if !tarefa.is_null() => Ok((combase, tarefa)),
                Ok(_) => {
                    (combase.ro_uninitialize)();
                    Err("tarefa PerinStartup não existe neste pacote".into())
                }
                Err(erro) => {
                    (combase.ro_uninitialize)();
                    Err(erro)
                }
            }
        }
    }

    unsafe fn estado_da_tarefa(tarefa: *mut c_void) -> Result<EstadoStartupTask, String> {
        // IStartupTask.get_State, índice 8.
        let get_state: unsafe extern "system" fn(*mut c_void, *mut i32) -> HResult =
            metodo(tarefa, 8);
        let mut codigo = -1i32;
        let hr = get_state(tarefa, &mut codigo);
        if hr != S_OK {
            return Err(format!("leitura do estado da tarefa falhou (0x{hr:08X})"));
        }
        EstadoStartupTask::de_codigo(codigo)
            .ok_or_else(|| format!("estado da tarefa desconhecido: {codigo}"))
    }

    /// Lê o estado real da tarefa PerinStartup do pacote.
    pub fn ler_estado() -> Result<EstadoStartupTask, String> {
        let (combase, tarefa) = abrir_tarefa()?;
        let estado = unsafe { estado_da_tarefa(tarefa) };
        unsafe {
            liberar(tarefa);
            (combase.ro_uninitialize)();
        }
        estado
    }

    /// Liga ou desliga a tarefa e relê o estado real. Ligar usa
    /// RequestEnableAsync: em pacote desktop empacotado o
    /// Windows não mostra diálogo de consentimento, e quando o
    /// usuário ou a política desligaram, o estado relido diz
    /// isso sem fingir que ligou.
    pub fn definir_ligada(ligar: bool) -> Result<EstadoStartupTask, String> {
        let (combase, tarefa) = abrir_tarefa()?;
        let resultado = unsafe {
            if ligar {
                // IStartupTask.RequestEnableAsync, índice 6. O
                // resultado é o estado novo, relido abaixo pela
                // mesma via da leitura.
                let request: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult =
                    metodo(tarefa, 6);
                let mut operacao: *mut c_void = std::ptr::null_mut();
                let hr = request(tarefa, &mut operacao);
                if hr != S_OK || operacao.is_null() {
                    Err(format!("RequestEnableAsync falhou (0x{hr:08X})"))
                } else {
                    let espera = esperar_resultado(operacao);
                    liberar(operacao);
                    espera.map(|_| ())
                }
            } else {
                // IStartupTask.Disable, índice 7.
                let disable: unsafe extern "system" fn(*mut c_void) -> HResult = metodo(tarefa, 7);
                let hr = disable(tarefa);
                if hr == S_OK {
                    Ok(())
                } else {
                    Err(format!("Disable da tarefa falhou (0x{hr:08X})"))
                }
            }
            .and_then(|()| estado_da_tarefa(tarefa))
        };
        unsafe {
            liberar(tarefa);
            (combase.ro_uninitialize)();
        }
        resultado
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estados_da_tarefa_pelos_codigos_do_windows() {
        assert_eq!(
            EstadoStartupTask::de_codigo(0),
            Some(EstadoStartupTask::Desligada)
        );
        assert_eq!(
            EstadoStartupTask::de_codigo(1),
            Some(EstadoStartupTask::DesligadaPeloUsuario)
        );
        assert_eq!(
            EstadoStartupTask::de_codigo(2),
            Some(EstadoStartupTask::Ligada)
        );
        assert_eq!(
            EstadoStartupTask::de_codigo(3),
            Some(EstadoStartupTask::DesligadaPorPolitica)
        );
        assert_eq!(
            EstadoStartupTask::de_codigo(4),
            Some(EstadoStartupTask::LigadaPorPolitica)
        );
        assert_eq!(EstadoStartupTask::de_codigo(5), None);
        assert!(EstadoStartupTask::Ligada.ligada());
        assert!(EstadoStartupTask::LigadaPorPolitica.ligada());
        assert!(!EstadoStartupTask::DesligadaPeloUsuario.ligada());
        assert!(!EstadoStartupTask::DesligadaPorPolitica.ligada());
    }
}
