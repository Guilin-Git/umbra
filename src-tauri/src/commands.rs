//! Comandos que a interface (React) pode chamar.

use crate::platform::PowerShellDpapi;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};
use umbra_core::controller::{ConnectionState, Controller};
use umbra_core::discord::{detect_installed, Channel, DiscordProcess, SystemRunner};
use umbra_core::install::{ensure_wiresock, WingetInstaller};
use umbra_core::store::{DirRuntimeFiles, FileProfileStore, ProfileStore};
use umbra_core::tunnel::{locate_wiresock, LocatingTunnel};
use umbra_core::{LogBuffer, Profile};

/// Tamanho máximo aceito para um arquivo de perfil (um .conf real tem ~300 bytes).
const MAX_PROFILE_BYTES: u64 = 64 * 1024;

pub type AppController = Controller<LocatingTunnel, DiscordProcess<SystemRunner>, DirRuntimeFiles>;

pub struct AppState {
    pub controller: Mutex<AppController>,
    pub store: FileProfileStore<PowerShellDpapi>,
    pub log: LogBuffer,
    pub local_app_data: PathBuf,
    pub program_roots: Vec<PathBuf>,
    /// Endereço do servidor já mascarado, em cache para não descriptografar a cada consulta.
    pub profile_endpoint: Mutex<Option<String>>,
    /// Evita duas instalações do WireSock ao mesmo tempo (clique duplo).
    pub installing: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInfo {
    endpoint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    connection: ConnectionState,
    profile: Option<ProfileInfo>,
    wiresock_installed: bool,
    discord: Vec<Channel>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Estado atual. Se uma conexão está em andamento (controlador ocupado),
/// responde "conectando" sem esperar.
fn connection(state: &AppState) -> ConnectionState {
    match state.controller.try_lock() {
        Ok(mut controller) => {
            controller.refresh();
            controller.status()
        }
        Err(TryLockError::WouldBlock) => ConnectionState::Connecting,
        Err(TryLockError::Poisoned(poisoned)) => {
            let mut controller = poisoned.into_inner();
            controller.refresh();
            controller.status()
        }
    }
}

fn is_busy(state: &AppState) -> bool {
    matches!(
        connection(state),
        ConnectionState::Connecting | ConnectionState::Connected { .. }
    )
}

fn snapshot(state: &AppState) -> Snapshot {
    Snapshot {
        connection: connection(state),
        profile: lock(&state.profile_endpoint)
            .clone()
            .map(|endpoint| ProfileInfo { endpoint }),
        wiresock_installed: locate_wiresock(&state.program_roots).is_some(),
        discord: detect_installed(&state.local_app_data),
    }
}

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Snapshot {
    snapshot(&state)
}

#[tauri::command(async)]
pub fn import_profile(path: String, state: State<'_, AppState>) -> Result<Snapshot, String> {
    if is_busy(&state) {
        return Err("Desconecte antes de trocar o perfil.".into());
    }
    let size = fs::metadata(&path)
        .map_err(|e| format!("Não consegui abrir o arquivo: {e}"))?
        .len();
    if size > MAX_PROFILE_BYTES {
        return Err("O arquivo é grande demais para ser um perfil WireGuard.".into());
    }
    let text = fs::read_to_string(&path).map_err(|_| {
        "Não consegui ler o arquivo. Ele precisa ser um .conf de texto (UTF-8).".to_string()
    })?;
    let profile = Profile::parse(&text).map_err(|e| e.to_string())?;
    state.store.save(&profile).map_err(|e| e.to_string())?;
    *lock(&state.profile_endpoint) = Some(profile.endpoint().masked());
    state.log.push("Perfil importado.");
    Ok(snapshot(&state))
}

#[tauri::command(async)]
pub fn remove_profile(state: State<'_, AppState>) -> Result<Snapshot, String> {
    if is_busy(&state) {
        return Err("Desconecte antes de remover o perfil.".into());
    }
    state.store.clear().map_err(|e| e.to_string())?;
    *lock(&state.profile_endpoint) = None;
    state.log.push("Perfil removido.");
    Ok(snapshot(&state))
}

#[tauri::command(async)]
pub fn connect(state: State<'_, AppState>) -> Result<Snapshot, String> {
    let profile = state
        .store
        .load()
        .map_err(|e| e.to_string())?
        .ok_or("Importe um perfil do Proton antes de conectar.")?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    lock(&state.controller)
        .connect(&profile, now)
        .map_err(|e| e.to_string())?;
    Ok(snapshot(&state))
}

#[tauri::command(async)]
pub fn disconnect(state: State<'_, AppState>) -> Result<Snapshot, String> {
    lock(&state.controller)
        .disconnect()
        .map_err(|e| e.to_string())?;
    Ok(snapshot(&state))
}

/// Instala o WireSock Secure Connect SDK pelo winget. A interface só chama isto depois
/// de a pessoa aceitar a licença do WireSock.
#[tauri::command(async)]
pub fn install_wiresock(state: State<'_, AppState>) -> Result<Snapshot, String> {
    if state.installing.swap(true, Ordering::SeqCst) {
        return Err("A instalação do WireSock já está em andamento.".into());
    }
    let installer = WingetInstaller::new(SystemRunner, state.log.clone());
    let result = ensure_wiresock(&installer, || locate_wiresock(&state.program_roots));
    state.installing.store(false, Ordering::SeqCst);
    match result {
        Ok(_) => {
            state.log.push("WireSock pronto.");
            Ok(snapshot(&state))
        }
        Err(e) => {
            state.log.push(format!("Falha ao instalar o WireSock: {e}"));
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub fn get_log(state: State<'_, AppState>) -> Vec<String> {
    state.log.lines()
}

#[tauri::command]
pub fn export_log(path: String, state: State<'_, AppState>) -> Result<(), String> {
    fs::write(&path, state.log.export()).map_err(|e| format!("Não consegui salvar o log: {e}"))
}

/// Chamado ao encerrar o app: derruba o túnel e apaga o arquivo temporário.
pub fn shutdown(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        let _ = lock(&state.controller).disconnect();
    }
}
