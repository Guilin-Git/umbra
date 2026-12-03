//! Orquestra conectar e desconectar, garantindo que nada fique pela metade.

use crate::discord::{tunneled_apps, DiscordControl};
use crate::log::LogBuffer;
use crate::profile::Profile;
use crate::store::RuntimeFiles;
use crate::tunnel::{Tunnel, TunnelError};
use serde::Serialize;

/// Estado enviado à interface (o formato JSON faz parte do contrato com o front-end).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected { since: u64, apps: Vec<String> },
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ControllerError {
    #[error("Já existe uma conexão ativa ou em andamento.")]
    Busy,
    #[error("Não encontrei o Discord instalado neste PC.")]
    NoDiscord,
    #[error("Não consegui preparar a configuração: {0}")]
    Config(String),
    #[error(transparent)]
    Tunnel(#[from] TunnelError),
    #[error("O túnel subiu, mas não consegui reiniciar o Discord: {0}")]
    Discord(String),
}

pub struct Controller<T: Tunnel, D: DiscordControl, F: RuntimeFiles> {
    tunnel: T,
    discord: D,
    files: F,
    log: LogBuffer,
    state: ConnectionState,
}

impl<T: Tunnel, D: DiscordControl, F: RuntimeFiles> Controller<T, D, F> {
    pub fn new(tunnel: T, discord: D, files: F, log: LogBuffer) -> Self {
        Self {
            tunnel,
            discord,
            files,
            log,
            state: ConnectionState::Disconnected,
        }
    }

    pub fn status(&self) -> ConnectionState {
        self.state.clone()
    }

    /// Conecta o Discord ao túnel. `now` é o horário atual (segundos Unix).
    pub fn connect(&mut self, profile: &Profile, now: u64) -> Result<(), ControllerError> {
        if matches!(
            self.state,
            ConnectionState::Connecting | ConnectionState::Connected { .. }
        ) {
            return Err(ControllerError::Busy);
        }
        self.state = ConnectionState::Connecting;
        self.log.push("Iniciando conexão.");

        match self.try_connect(profile, now) {
            Ok(state) => {
                self.state = state;
                self.log.push("Conectado: só o Discord usa o túnel.");
                Ok(())
            }
            Err(error) => {
                self.log.push(format!("Falha ao conectar: {error}"));
                self.state = ConnectionState::Failed {
                    message: error.to_string(),
                };
                Err(error)
            }
        }
    }

    fn try_connect(
        &mut self,
        profile: &Profile,
        now: u64,
    ) -> Result<ConnectionState, ControllerError> {
        let channels = self.discord.installed();
        if channels.is_empty() {
            return Err(ControllerError::NoDiscord);
        }
        let apps = tunneled_apps(&channels);
        let config = profile
            .render(&apps)
            .map_err(|e| ControllerError::Config(e.to_string()))?;
        let path = self.files.write(&config).map_err(ControllerError::Config)?;

        if let Err(error) = self.tunnel.start(&path) {
            self.cleanup_config();
            return Err(error.into());
        }
        self.log.push("Túnel iniciado. Reiniciando o Discord.");

        if let Err(error) = self.discord.restart(&channels) {
            if let Err(stop_error) = self.tunnel.stop() {
                self.log
                    .push(format!("Também falhou ao parar o túnel: {stop_error}"));
            }
            self.cleanup_config();
            return Err(ControllerError::Discord(error));
        }
        Ok(ConnectionState::Connected { since: now, apps })
    }

    /// Desconecta e limpa tudo. Pode ser chamado a qualquer momento.
    pub fn disconnect(&mut self) -> Result<(), ControllerError> {
        self.log.push("Desconectando.");
        let was_connected = matches!(self.state, ConnectionState::Connected { .. });
        let stop_result = self.tunnel.stop();
        self.cleanup_config();

        match stop_result {
            Ok(()) => {
                // Só reinicia o Discord se ele estava no túnel; assim sair do Umbra
                // sem estar conectado nunca mexe no Discord aberto.
                if was_connected {
                    let channels = self.discord.installed();
                    if let Err(error) = self.discord.restart(&channels) {
                        self.log
                            .push(format!("Não consegui reiniciar o Discord: {error}"));
                    }
                }
                self.state = ConnectionState::Disconnected;
                self.log.push("Desconectado.");
                Ok(())
            }
            Err(error) => {
                self.log.push(format!("Falha ao desconectar: {error}"));
                self.state = ConnectionState::Failed {
                    message: error.to_string(),
                };
                Err(error.into())
            }
        }
    }

    /// Confere se o túnel continua de pé; se caiu sozinho, marca como falha e limpa.
    pub fn refresh(&mut self) {
        if matches!(self.state, ConnectionState::Connected { .. }) && !self.tunnel.is_running() {
            self.cleanup_config();
            self.log.push("O túnel foi encerrado inesperadamente.");
            self.state = ConnectionState::Failed {
                message: "O túnel foi encerrado inesperadamente. Conecte de novo.".to_string(),
            };
        }
    }

    fn cleanup_config(&self) {
        if let Err(error) = self.files.remove() {
            self.log.push(format!(
                "Não consegui apagar a configuração temporária: {error}"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discord::Channel;
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    type Calls = Rc<RefCell<Vec<String>>>;

    struct FakeTunnel {
        calls: Calls,
        running: bool,
        start_error: Option<TunnelError>,
        stop_error: Option<TunnelError>,
    }

    impl Tunnel for FakeTunnel {
        fn start(&mut self, config: &Path) -> Result<(), TunnelError> {
            self.calls
                .borrow_mut()
                .push(format!("tunnel.start {}", config.display()));
            match &self.start_error {
                Some(e) => Err(e.clone()),
                None => {
                    self.running = true;
                    Ok(())
                }
            }
        }
        fn stop(&mut self) -> Result<(), TunnelError> {
            self.calls.borrow_mut().push("tunnel.stop".into());
            match &self.stop_error {
                Some(e) => Err(e.clone()),
                None => {
                    self.running = false;
                    Ok(())
                }
            }
        }
        fn is_running(&mut self) -> bool {
            self.running
        }
    }

    struct FakeDiscord {
        calls: Calls,
        installed: Vec<Channel>,
        restart_error: Option<String>,
    }

    impl DiscordControl for FakeDiscord {
        fn installed(&self) -> Vec<Channel> {
            self.installed.clone()
        }
        fn restart(&self, channels: &[Channel]) -> Result<(), String> {
            self.calls
                .borrow_mut()
                .push(format!("discord.restart {}", channels.len()));
            self.restart_error.clone().map_or(Ok(()), Err)
        }
    }

    struct FakeFiles {
        calls: Calls,
        written: Rc<RefCell<Vec<String>>>,
    }

    impl RuntimeFiles for FakeFiles {
        fn write(&self, text: &str) -> Result<PathBuf, String> {
            self.calls.borrow_mut().push("files.write".into());
            self.written.borrow_mut().push(text.to_string());
            Ok(PathBuf::from("runtime.conf"))
        }
        fn remove(&self) -> Result<(), String> {
            self.calls.borrow_mut().push("files.remove".into());
            Ok(())
        }
    }

    struct Setup {
        controller: Controller<FakeTunnel, FakeDiscord, FakeFiles>,
        calls: Calls,
        written: Rc<RefCell<Vec<String>>>,
        log: LogBuffer,
    }

    fn setup(
        installed: &[Channel],
        start_error: Option<TunnelError>,
        stop_error: Option<TunnelError>,
        restart_error: Option<&str>,
    ) -> Setup {
        let calls: Calls = Rc::default();
        let written: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = LogBuffer::default();
        let controller = Controller::new(
            FakeTunnel {
                calls: calls.clone(),
                running: false,
                start_error,
                stop_error,
            },
            FakeDiscord {
                calls: calls.clone(),
                installed: installed.to_vec(),
                restart_error: restart_error.map(str::to_string),
            },
            FakeFiles {
                calls: calls.clone(),
                written: written.clone(),
            },
            log.clone(),
        );
        Setup {
            controller,
            calls,
            written,
            log,
        }
    }

    fn profile() -> Profile {
        Profile::parse(include_str!("../../../tests/fixtures/proton.conf")).unwrap()
    }

    fn calls(s: &Setup) -> Vec<String> {
        s.calls.borrow().clone()
    }

    #[test]
    fn connects_in_the_right_order_and_reports_connected() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1000).unwrap();
        assert_eq!(
            calls(&s),
            vec![
                "files.write",
                "tunnel.start runtime.conf",
                "discord.restart 1"
            ]
        );
        assert_eq!(
            s.controller.status(),
            ConnectionState::Connected {
                since: 1000,
                apps: vec!["Discord.exe".into(), "Update.exe".into()]
            }
        );
    }

    #[test]
    fn the_runtime_config_limits_the_tunnel_to_discord() {
        let mut s = setup(&[Channel::Stable, Channel::Ptb], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        let config = s.written.borrow()[0].clone();
        assert!(config.contains("AllowedApps = Discord.exe, DiscordPTB.exe, Update.exe"));
    }

    #[test]
    fn fails_cleanly_when_discord_is_not_installed() {
        let mut s = setup(&[], None, None, None);
        assert_eq!(
            s.controller.connect(&profile(), 1),
            Err(ControllerError::NoDiscord)
        );
        assert!(
            calls(&s).is_empty(),
            "nada deveria ser tocado: {:?}",
            calls(&s)
        );
        assert!(matches!(
            s.controller.status(),
            ConnectionState::Failed { .. }
        ));
    }

    #[test]
    fn a_tunnel_failure_removes_the_config_and_leaves_discord_alone() {
        let mut s = setup(
            &[Channel::Stable],
            Some(TunnelError::NotInstalled),
            None,
            None,
        );
        let err = s.controller.connect(&profile(), 1).unwrap_err();
        assert_eq!(err, ControllerError::Tunnel(TunnelError::NotInstalled));
        assert_eq!(
            calls(&s),
            vec!["files.write", "tunnel.start runtime.conf", "files.remove"]
        );
        assert!(matches!(
            s.controller.status(),
            ConnectionState::Failed { .. }
        ));
    }

    #[test]
    fn a_discord_restart_failure_rolls_everything_back() {
        let mut s = setup(&[Channel::Stable], None, None, Some("boom"));
        let err = s.controller.connect(&profile(), 1).unwrap_err();
        assert_eq!(err, ControllerError::Discord("boom".into()));
        assert_eq!(
            calls(&s),
            vec![
                "files.write",
                "tunnel.start runtime.conf",
                "discord.restart 1",
                "tunnel.stop",
                "files.remove"
            ]
        );
    }

    #[test]
    fn refuses_to_connect_twice() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        let before = calls(&s).len();
        assert_eq!(
            s.controller.connect(&profile(), 2),
            Err(ControllerError::Busy)
        );
        assert_eq!(calls(&s).len(), before);
    }

    #[test]
    fn can_reconnect_after_a_failure() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.state = ConnectionState::Failed {
            message: "x".into(),
        };
        assert!(s.controller.connect(&profile(), 5).is_ok());
    }

    #[test]
    fn disconnect_stops_cleans_up_and_restarts_discord() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        s.calls.borrow_mut().clear();
        s.controller.disconnect().unwrap();
        assert_eq!(
            calls(&s),
            vec!["tunnel.stop", "files.remove", "discord.restart 1"]
        );
        assert_eq!(s.controller.status(), ConnectionState::Disconnected);
    }

    #[test]
    fn disconnect_is_safe_when_already_disconnected_and_leaves_discord_alone() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        assert!(s.controller.disconnect().is_ok());
        assert_eq!(s.controller.status(), ConnectionState::Disconnected);
        assert_eq!(calls(&s), vec!["tunnel.stop", "files.remove"]);
    }

    #[test]
    fn a_failed_stop_is_reported_but_the_config_is_still_removed() {
        let mut s = setup(
            &[Channel::Stable],
            None,
            Some(TunnelError::StopFailed("negado".into())),
            None,
        );
        s.controller.connect(&profile(), 1).unwrap();
        s.calls.borrow_mut().clear();
        assert!(s.controller.disconnect().is_err());
        assert_eq!(calls(&s), vec!["tunnel.stop", "files.remove"]);
        assert!(matches!(
            s.controller.status(),
            ConnectionState::Failed { .. }
        ));
    }

    #[test]
    fn refresh_detects_a_tunnel_that_died() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        s.controller.tunnel.running = false;
        s.calls.borrow_mut().clear();
        s.controller.refresh();
        assert!(matches!(
            s.controller.status(),
            ConnectionState::Failed { .. }
        ));
        assert_eq!(calls(&s), vec!["files.remove"]);
    }

    #[test]
    fn refresh_leaves_a_healthy_connection_alone() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        s.controller.refresh();
        assert!(matches!(
            s.controller.status(),
            ConnectionState::Connected { .. }
        ));
    }

    #[test]
    fn events_are_logged_without_secrets() {
        let mut s = setup(&[Channel::Stable], None, None, None);
        s.controller.connect(&profile(), 1).unwrap();
        let log = s.log.export();
        assert!(log.contains("Conectado"));
        assert!(!log.contains("AAECAwQ"));
    }

    #[test]
    fn state_serializes_to_the_json_shape_the_ui_expects() {
        let json = |s: &ConnectionState| serde_json::to_string(s).unwrap();
        assert_eq!(
            json(&ConnectionState::Disconnected),
            r#"{"state":"disconnected"}"#
        );
        assert_eq!(
            json(&ConnectionState::Connecting),
            r#"{"state":"connecting"}"#
        );
        assert_eq!(
            json(&ConnectionState::Connected {
                since: 7,
                apps: vec!["Discord.exe".into()]
            }),
            r#"{"state":"connected","since":7,"apps":["Discord.exe"]}"#
        );
        assert_eq!(
            json(&ConnectionState::Failed {
                message: "ops".into()
            }),
            r#"{"state":"failed","message":"ops"}"#
        );
    }
}
