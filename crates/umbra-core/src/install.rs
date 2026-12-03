//! Instalação guiada do WireSock Secure Connect SDK, que traz o `wiresock-client.exe`.
//!
//! O Umbra não embute nem redistribui o WireSock: pede ao `winget` (que baixa do
//! fornecedor e confere o hash) que instale o pacote oficial.

use crate::discord::Runner;
use crate::log::LogBuffer;
use std::path::PathBuf;

/// Id do pacote winget "WireSock Secure Connect SDK".
pub const WIRESOCK_PACKAGE: &str = "NTKERNEL.WireSockVPNClientCLI";

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum InstallError {
    #[error("Não encontrei o winget neste PC. Instale o WireSock manualmente: veja o README.")]
    WingetMissing,
    #[error("Não consegui iniciar o winget: {0}")]
    Launch(String),
    #[error("O winget terminou com erro (código {0}). Veja o Diagnóstico para os detalhes.")]
    Failed(i32),
    #[error("A instalação terminou, mas o wiresock-client.exe não apareceu. Veja o Diagnóstico.")]
    StillMissing,
}

/// Argumentos do `winget` para instalar o pacote sem perguntas. A interface só os
/// usa depois de a pessoa aceitar a licença do WireSock.
pub fn winget_args() -> Vec<String> {
    [
        "install",
        "--id",
        WIRESOCK_PACKAGE,
        "--exact",
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
    ]
    .map(String::from)
    .to_vec()
}

/// Quantas linhas finais da saída do winget vão para o log.
const LOG_TAIL: usize = 8;

/// O que o Umbra precisa saber fazer para instalar o WireSock.
pub trait WireSockInstaller {
    fn install(&self) -> Result<(), InstallError>;
}

pub struct WingetInstaller<R: Runner> {
    runner: R,
    log: LogBuffer,
}

impl<R: Runner> WingetInstaller<R> {
    pub fn new(runner: R, log: LogBuffer) -> Self {
        Self { runner, log }
    }
}

impl<R: Runner> WireSockInstaller for WingetInstaller<R> {
    fn install(&self) -> Result<(), InstallError> {
        self.log
            .push("Instalando o WireSock Secure Connect SDK pelo winget…");
        let (code, output) = self.runner.capture("winget", &winget_args()).map_err(|e| {
            // "os error 2" = arquivo não encontrado, tanto no Windows quanto no Unix.
            if e.contains("os error 2") {
                InstallError::WingetMissing
            } else {
                InstallError::Launch(e)
            }
        })?;
        output
            .lines()
            .map(str::trim)
            // O winget redesenha barras de progresso com `\r`; só interessam as linhas de texto.
            .filter(|l| l.chars().any(|c| c.is_alphabetic()))
            .rev()
            .take(LOG_TAIL)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .for_each(|l| self.log.push(format!("winget: {l}")));
        if code == 0 {
            Ok(())
        } else {
            self.log.push(format!("winget terminou com código {code}."));
            Err(InstallError::Failed(code))
        }
    }
}

/// Garante que o `wiresock-client.exe` existe: se já existe, não faz nada; senão
/// instala e confere de novo. Só o resultado final importa: se o arquivo apareceu,
/// um código de erro do winget (por exemplo "já instalado") não atrapalha.
pub fn ensure_wiresock(
    installer: &impl WireSockInstaller,
    locate: impl Fn() -> Option<PathBuf>,
) -> Result<PathBuf, InstallError> {
    if let Some(path) = locate() {
        return Ok(path);
    }
    let result = installer.install();
    match locate() {
        Some(path) => Ok(path),
        None => match result {
            Err(e) => Err(e),
            Ok(()) => Err(InstallError::StillMissing),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    struct FakeRunner {
        reply: Result<(i32, String), String>,
        calls: RefCell<Vec<(String, Vec<String>)>>,
    }

    impl FakeRunner {
        fn new(reply: Result<(i32, String), String>) -> Self {
            Self {
                reply,
                calls: RefCell::new(vec![]),
            }
        }
    }

    impl Runner for &FakeRunner {
        fn capture(&self, program: &str, args: &[String]) -> Result<(i32, String), String> {
            self.calls
                .borrow_mut()
                .push((program.to_string(), args.to_vec()));
            self.reply.clone()
        }
        fn spawn(&self, _: &str, _: &[String]) -> Result<(), String> {
            unreachable!("a instalação não usa spawn")
        }
    }

    #[test]
    fn asks_winget_to_install_the_exact_package_without_prompts() {
        let args = winget_args();
        assert_eq!(
            &args[..3],
            ["install", "--id", "NTKERNEL.WireSockVPNClientCLI"]
        );
        for flag in [
            "--exact",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ] {
            assert!(args.iter().any(|a| a == flag), "faltou {flag}");
        }
    }

    #[test]
    fn runs_winget_and_logs_the_last_text_lines() {
        let runner = FakeRunner::new(Ok((
            0,
            "Encontrado WireSock\n  ████░░ 20%\nBaixando\nInstalado com êxito\n".into(),
        )));
        let log = LogBuffer::default();
        let installer = WingetInstaller::new(&runner, log.clone());
        assert_eq!(installer.install(), Ok(()));

        let calls = runner.calls.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, "winget");
        let lines = log.lines().join("\n");
        assert!(lines.contains("winget: Instalado com êxito"));
        assert!(
            !lines.contains('█'),
            "barra de progresso não deve ir para o log"
        );
    }

    #[test]
    fn reports_a_missing_winget() {
        let runner = FakeRunner::new(Err("winget: arquivo (os error 2)".into()));
        let installer = WingetInstaller::new(&runner, LogBuffer::default());
        assert_eq!(installer.install(), Err(InstallError::WingetMissing));
    }

    #[test]
    fn reports_other_launch_failures() {
        let runner = FakeRunner::new(Err("winget: acesso negado (os error 5)".into()));
        let installer = WingetInstaller::new(&runner, LogBuffer::default());
        assert!(matches!(installer.install(), Err(InstallError::Launch(_))));
    }

    #[test]
    fn reports_a_failing_exit_code_and_logs_it() {
        let runner = FakeRunner::new(Ok((-1978335189, "Erro de rede\n".into())));
        let log = LogBuffer::default();
        let installer = WingetInstaller::new(&runner, log.clone());
        assert_eq!(installer.install(), Err(InstallError::Failed(-1978335189)));
        assert!(log.lines().join("\n").contains("código -1978335189"));
    }

    struct FakeInstaller {
        result: Result<(), InstallError>,
        runs: Cell<u32>,
    }

    impl FakeInstaller {
        fn new(result: Result<(), InstallError>) -> Self {
            Self {
                result,
                runs: Cell::new(0),
            }
        }
    }

    impl WireSockInstaller for FakeInstaller {
        fn install(&self) -> Result<(), InstallError> {
            self.runs.set(self.runs.get() + 1);
            self.result.clone()
        }
    }

    fn exe() -> PathBuf {
        PathBuf::from("wiresock-client.exe")
    }

    #[test]
    fn does_nothing_when_the_client_is_already_there() {
        let installer = FakeInstaller::new(Ok(()));
        assert_eq!(ensure_wiresock(&installer, || Some(exe())), Ok(exe()));
        assert_eq!(installer.runs.get(), 0);
    }

    #[test]
    fn installs_and_finds_the_client() {
        let installer = FakeInstaller::new(Ok(()));
        let seen = Cell::new(0);
        let locate = || {
            seen.set(seen.get() + 1);
            (seen.get() > 1).then(exe)
        };
        assert_eq!(ensure_wiresock(&installer, locate), Ok(exe()));
        assert_eq!(installer.runs.get(), 1);
    }

    #[test]
    fn a_winget_error_is_ignored_when_the_client_showed_up_anyway() {
        let installer = FakeInstaller::new(Err(InstallError::Failed(1)));
        let seen = Cell::new(0);
        let locate = || {
            seen.set(seen.get() + 1);
            (seen.get() > 1).then(exe)
        };
        assert_eq!(ensure_wiresock(&installer, locate), Ok(exe()));
    }

    #[test]
    fn surfaces_the_install_error_when_nothing_appeared() {
        let installer = FakeInstaller::new(Err(InstallError::WingetMissing));
        assert_eq!(
            ensure_wiresock(&installer, || None),
            Err(InstallError::WingetMissing)
        );
    }

    #[test]
    fn complains_when_winget_succeeds_but_the_client_is_missing() {
        let installer = FakeInstaller::new(Ok(()));
        assert_eq!(
            ensure_wiresock(&installer, || None),
            Err(InstallError::StillMissing)
        );
    }
}
