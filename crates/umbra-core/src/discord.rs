//! Descoberta e controle do Discord (versões Estável, PTB e Canary).

use crate::sys::no_window;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Nome do atualizador do Discord, que também precisa passar pelo túnel.
pub const UPDATER_EXE: &str = "Update.exe";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Channel {
    Stable,
    Ptb,
    Canary,
}

impl Channel {
    pub const ALL: [Channel; 3] = [Channel::Stable, Channel::Ptb, Channel::Canary];

    /// Pasta de instalação dentro de `%LOCALAPPDATA%`.
    pub fn dir_name(self) -> &'static str {
        match self {
            Channel::Stable => "Discord",
            Channel::Ptb => "DiscordPTB",
            Channel::Canary => "DiscordCanary",
        }
    }

    pub fn exe_name(self) -> &'static str {
        match self {
            Channel::Stable => "Discord.exe",
            Channel::Ptb => "DiscordPTB.exe",
            Channel::Canary => "DiscordCanary.exe",
        }
    }

    fn shortcut_name(self) -> &'static str {
        match self {
            Channel::Stable => "Discord.lnk",
            Channel::Ptb => "Discord PTB.lnk",
            Channel::Canary => "Discord Canary.lnk",
        }
    }
}

/// Versões do Discord instaladas em `%LOCALAPPDATA%`.
pub fn detect_installed(local_app_data: &Path) -> Vec<Channel> {
    Channel::ALL
        .into_iter()
        .filter(|c| {
            local_app_data
                .join(c.dir_name())
                .join(UPDATER_EXE)
                .is_file()
        })
        .collect()
}

/// Executáveis que devem usar o túnel para as versões informadas.
pub fn tunneled_apps(channels: &[Channel]) -> Vec<String> {
    let mut apps: Vec<String> = Vec::new();
    for channel in channels {
        let exe = channel.exe_name().to_string();
        if !apps.contains(&exe) {
            apps.push(exe);
        }
    }
    if !apps.is_empty() {
        apps.push(UPDATER_EXE.to_string());
    }
    apps
}

/// Executa programas do sistema. Existe para os testes não dependerem do Windows.
pub trait Runner {
    /// Roda o programa, espera terminar e devolve (código de saída, saída padrão).
    fn capture(&self, program: &str, args: &[String]) -> Result<(i32, String), String>;
    /// Inicia o programa sem esperar.
    fn spawn(&self, program: &str, args: &[String]) -> Result<(), String>;
}

/// Implementação real de [`Runner`].
pub struct SystemRunner;

impl Runner for SystemRunner {
    fn capture(&self, program: &str, args: &[String]) -> Result<(i32, String), String> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        no_window(&mut cmd);
        let out = cmd.output().map_err(|e| format!("{program}: {e}"))?;
        Ok((
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ))
    }

    fn spawn(&self, program: &str, args: &[String]) -> Result<(), String> {
        let mut cmd = Command::new(program);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        no_window(&mut cmd);
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("{program}: {e}"))
    }
}

/// O que o controlador precisa saber fazer com o Discord.
pub trait DiscordControl {
    fn installed(&self) -> Vec<Channel>;
    /// Fecha e reabre as versões que estiverem abertas, para que passem a usar
    /// (ou deixem de usar) o túnel.
    fn restart(&self, channels: &[Channel]) -> Result<(), String>;
}

pub struct DiscordProcess<R: Runner> {
    runner: R,
    local_app_data: PathBuf,
    app_data: PathBuf,
    settle: Duration,
}

impl<R: Runner> DiscordProcess<R> {
    pub fn new(runner: R, local_app_data: PathBuf, app_data: PathBuf) -> Self {
        Self {
            runner,
            local_app_data,
            app_data,
            settle: Duration::from_millis(1000),
        }
    }

    /// Pausa entre fechar e reabrir o Discord.
    pub fn with_settle(mut self, settle: Duration) -> Self {
        self.settle = settle;
        self
    }

    fn is_running(&self, channel: Channel) -> Result<bool, String> {
        let exe = channel.exe_name();
        let args = vec![
            "/FI".to_string(),
            format!("IMAGENAME eq {exe}"),
            "/NH".to_string(),
        ];
        let (_, out) = self.runner.capture("tasklist", &args)?;
        Ok(out.to_lowercase().contains(&exe.to_lowercase()))
    }

    fn stop(&self, channel: Channel) -> Result<(), String> {
        let args = vec![
            "/F".to_string(),
            "/T".to_string(),
            "/IM".to_string(),
            channel.exe_name().to_string(),
        ];
        match self.runner.capture("taskkill", &args)? {
            // 128 = "processo não encontrado": já estava fechado.
            (0, _) | (128, _) => Ok(()),
            (code, _) => Err(format!(
                "não consegui fechar {} (código {code})",
                channel.exe_name()
            )),
        }
    }

    fn start(&self, channel: Channel) -> Result<(), String> {
        let shortcut = self
            .app_data
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Discord Inc")
            .join(channel.shortcut_name());
        if shortcut.is_file() {
            // Abrir o atalho pelo Explorer inicia o Discord sem privilégios de administrador.
            return self
                .runner
                .spawn("explorer.exe", &[shortcut.to_string_lossy().into_owned()]);
        }
        let updater = self
            .local_app_data
            .join(channel.dir_name())
            .join(UPDATER_EXE);
        self.runner.spawn(
            &updater.to_string_lossy(),
            &["--processStart".to_string(), channel.exe_name().to_string()],
        )
    }
}

impl<R: Runner> DiscordControl for DiscordProcess<R> {
    fn installed(&self) -> Vec<Channel> {
        detect_installed(&self.local_app_data)
    }

    fn restart(&self, channels: &[Channel]) -> Result<(), String> {
        for &channel in channels {
            if self.is_running(channel)? {
                self.stop(channel)?;
                std::thread::sleep(self.settle);
                self.start(channel)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeRunner {
        calls: RefCell<Vec<String>>,
        running: Vec<&'static str>,
        kill_code: i32,
    }

    impl FakeRunner {
        fn new(running: &[&'static str]) -> Self {
            Self {
                calls: RefCell::new(Vec::new()),
                running: running.to_vec(),
                kill_code: 0,
            }
        }
    }

    impl Runner for &FakeRunner {
        fn capture(&self, program: &str, args: &[String]) -> Result<(i32, String), String> {
            self.calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            if program == "tasklist" {
                let out = self
                    .running
                    .iter()
                    .find(|exe| args.iter().any(|a| a.contains(*exe)))
                    .map(|exe| format!("{exe}   1234 Console"))
                    .unwrap_or_else(|| "INFO: nenhuma tarefa".to_string());
                return Ok((0, out));
            }
            Ok((self.kill_code, String::new()))
        }

        fn spawn(&self, program: &str, args: &[String]) -> Result<(), String> {
            self.calls
                .borrow_mut()
                .push(format!("spawn {program} {}", args.join(" ")));
            Ok(())
        }
    }

    fn process<'a>(runner: &'a FakeRunner, root: &Path) -> DiscordProcess<&'a FakeRunner> {
        DiscordProcess::new(runner, root.join("local"), root.join("roaming"))
            .with_settle(Duration::ZERO)
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }

    #[test]
    fn detects_only_installed_channels() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("Discord/Update.exe"));
        touch(&dir.path().join("DiscordCanary/Update.exe"));
        std::fs::create_dir_all(dir.path().join("DiscordPTB")).unwrap(); // sem Update.exe
        assert_eq!(
            detect_installed(dir.path()),
            vec![Channel::Stable, Channel::Canary]
        );
    }

    #[test]
    fn detects_nothing_in_an_empty_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert!(detect_installed(dir.path()).is_empty());
    }

    #[test]
    fn tunneled_apps_lists_each_exe_once_plus_the_updater() {
        assert_eq!(
            tunneled_apps(&[Channel::Stable]),
            vec!["Discord.exe", "Update.exe"]
        );
        assert_eq!(
            tunneled_apps(&[Channel::Stable, Channel::Ptb, Channel::Stable]),
            vec!["Discord.exe", "DiscordPTB.exe", "Update.exe"]
        );
        assert!(tunneled_apps(&[]).is_empty());
    }

    #[test]
    fn restart_does_nothing_when_discord_is_closed() {
        let dir = tempfile::tempdir().unwrap();
        let runner = FakeRunner::new(&[]);
        process(&runner, dir.path())
            .restart(&[Channel::Stable])
            .unwrap();
        let calls = runner.calls.borrow();
        assert_eq!(
            calls.len(),
            1,
            "só deve consultar a lista de processos: {calls:?}"
        );
        assert!(calls[0].starts_with("tasklist"));
    }

    #[test]
    fn restart_closes_then_reopens_a_running_discord_via_updater() {
        let dir = tempfile::tempdir().unwrap();
        let runner = FakeRunner::new(&["Discord.exe"]);
        process(&runner, dir.path())
            .restart(&[Channel::Stable])
            .unwrap();
        let calls = runner.calls.borrow();
        assert_eq!(calls[1], "taskkill /F /T /IM Discord.exe");
        assert!(calls[2].starts_with("spawn "));
        assert!(calls[2].ends_with("Update.exe --processStart Discord.exe"));
    }

    #[test]
    fn restart_prefers_the_start_menu_shortcut_via_explorer() {
        let dir = tempfile::tempdir().unwrap();
        touch(
            &dir.path()
                .join("roaming/Microsoft/Windows/Start Menu/Programs/Discord Inc/Discord.lnk"),
        );
        let runner = FakeRunner::new(&["Discord.exe"]);
        process(&runner, dir.path())
            .restart(&[Channel::Stable])
            .unwrap();
        let calls = runner.calls.borrow();
        assert!(calls[2].starts_with("spawn explorer.exe "));
        assert!(calls[2].ends_with("Discord.lnk"));
    }

    #[test]
    fn restart_only_touches_channels_that_are_running() {
        let dir = tempfile::tempdir().unwrap();
        let runner = FakeRunner::new(&["DiscordPTB.exe"]);
        process(&runner, dir.path())
            .restart(&[Channel::Stable, Channel::Ptb])
            .unwrap();
        let calls = runner.calls.borrow();
        assert!(calls
            .iter()
            .any(|c| c == "taskkill /F /T /IM DiscordPTB.exe"));
        assert!(!calls.iter().any(|c| c.contains("/IM Discord.exe")));
    }

    #[test]
    fn restart_treats_process_not_found_as_success() {
        let dir = tempfile::tempdir().unwrap();
        let mut runner = FakeRunner::new(&["Discord.exe"]);
        runner.kill_code = 128;
        assert!(process(&runner, dir.path())
            .restart(&[Channel::Stable])
            .is_ok());
    }

    #[test]
    fn restart_reports_a_failed_kill() {
        let dir = tempfile::tempdir().unwrap();
        let mut runner = FakeRunner::new(&["Discord.exe"]);
        runner.kill_code = 5;
        let err = process(&runner, dir.path())
            .restart(&[Channel::Stable])
            .unwrap_err();
        assert!(err.contains("Discord.exe"));
        assert!(!runner.calls.borrow().iter().any(|c| c.starts_with("spawn")));
    }
}
