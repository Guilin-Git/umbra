//! Partes que dependem do Windows: pastas, DPAPI e montagem do estado do app.

use crate::commands::AppState;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use umbra_core::controller::Controller;
use umbra_core::discord::{DiscordProcess, SystemRunner};
use umbra_core::store::{DirRuntimeFiles, FileProfileStore, Protect, RuntimeFiles};
use umbra_core::tunnel::LocatingTunnel;
use umbra_core::LogBuffer;

/// Criptografia DPAPI do Windows (só a sua conta de usuário consegue ler),
/// chamada pelo PowerShell para não depender de código `unsafe`.
/// Os dados trafegam por stdin, nunca pela linha de comando.
pub struct PowerShellDpapi;

const PROTECT_SCRIPT: &str = "$ErrorActionPreference='Stop'; \
$plain=[Console]::In.ReadToEnd(); \
$secure=ConvertTo-SecureString -String $plain -AsPlainText -Force; \
[Console]::Out.Write((ConvertFrom-SecureString -SecureString $secure))";

const UNPROTECT_SCRIPT: &str = "$ErrorActionPreference='Stop'; \
$enc=[Console]::In.ReadToEnd().Trim(); \
$secure=ConvertTo-SecureString -String $enc; \
$bstr=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure); \
try { [Console]::Out.Write([Runtime.InteropServices.Marshal]::PtrToStringBSTR($bstr)) } \
finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr) }";

impl Protect for PowerShellDpapi {
    fn protect(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
        run_powershell(PROTECT_SCRIPT, plain).map(|out| out.trim().as_bytes().to_vec())
    }

    fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        run_powershell(UNPROTECT_SCRIPT, data).map(String::into_bytes)
    }
}

fn run_powershell(script: &str, input: &[u8]) -> Result<String, String> {
    let utf16: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut command = Command::new("powershell.exe");
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &STANDARD.encode(utf16),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    no_window(&mut command);

    let mut child = command
        .spawn()
        .map_err(|e| format!("não consegui iniciar o PowerShell: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input)
            .map_err(|e| format!("falha ao enviar dados ao PowerShell: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("falha ao esperar o PowerShell: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "o PowerShell falhou (código {}): {}",
            output.status.code().unwrap_or(-1),
            umbra_core::redact(String::from_utf8_lossy(&output.stderr).trim())
        ))
    }
}

#[cfg(windows)]
fn no_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn no_window(_command: &mut Command) {}

fn env_path(key: &str) -> PathBuf {
    std::env::var_os(key).map(PathBuf::from).unwrap_or_default()
}

/// Pastas "Program Files" onde o WireSock pode estar instalado.
fn program_files_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for key in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
        if let Some(value) = std::env::var_os(key) {
            let path = PathBuf::from(value);
            if !roots.contains(&path) {
                roots.push(path);
            }
        }
    }
    roots
}

pub fn build_state(app: &AppHandle) -> Result<AppState, Box<dyn std::error::Error>> {
    let data_dir = app.path().app_local_data_dir()?;
    let log = LogBuffer::default();

    let runtime_dir = data_dir.join("runtime");
    // Sobras de uma execução anterior que travou: o arquivo contém a chave privada.
    let _ = DirRuntimeFiles::new(runtime_dir.clone()).remove();

    let store = FileProfileStore::new(data_dir.join("profile.bin"), PowerShellDpapi);
    let profile_endpoint = match umbra_core::store::ProfileStore::load(&store) {
        Ok(profile) => profile.map(|p| p.endpoint().masked()),
        Err(error) => {
            log.push(format!("Não consegui ler o perfil salvo: {error}"));
            None
        }
    };

    let discord = DiscordProcess::new(SystemRunner, env_path("LOCALAPPDATA"), env_path("APPDATA"));
    let tunnel = LocatingTunnel::new(program_files_roots(), log.clone());
    let controller = Controller::new(
        tunnel,
        discord,
        DirRuntimeFiles::new(runtime_dir),
        log.clone(),
    );

    log.push("Umbra iniciado.");
    Ok(AppState {
        controller: Mutex::new(controller),
        store,
        log,
        local_app_data: env_path("LOCALAPPDATA"),
        program_roots: program_files_roots(),
        profile_endpoint: Mutex::new(profile_endpoint),
        installing: AtomicBool::new(false),
    })
}
