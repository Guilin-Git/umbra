//! Túnel WireGuard por aplicativo, feito pelo `wiresock-client.exe`.

use crate::log::LogBuffer;
use crate::sys::no_window;
use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TunnelError {
    #[error("O WireSock Secure Connect não foi encontrado. Instale-o e tente de novo.")]
    NotInstalled,
    #[error("Não consegui iniciar o túnel: {0}")]
    StartFailed(String),
    #[error("O túnel encerrou logo após iniciar (código de saída: {}). Veja o diagnóstico.", .code.map_or("desconhecido".to_string(), |c| c.to_string()))]
    ExitedEarly { code: Option<i32> },
    #[error("Não consegui parar o túnel: {0}")]
    StopFailed(String),
}

/// O que o controlador precisa de um túnel.
pub trait Tunnel {
    fn start(&mut self, config: &Path) -> Result<(), TunnelError>;
    fn stop(&mut self) -> Result<(), TunnelError>;
    fn is_running(&mut self) -> bool;
}

/// Pastas (relativas a `Program Files`) onde o `wiresock-client.exe` costuma ficar.
/// A mais nova vem primeiro: o WireSock Secure Connect 3.x o instala em `sdk`;
/// as versões antigas do "WireSock VPN Client" o instalavam em `bin`.
const WIRESOCK_CANDIDATES: [&[&str]; 2] = [
    &["WireSock Secure Connect", "sdk"],
    &["WireSock VPN Client", "bin"],
];

/// Procura o `wiresock-client.exe` nas instalações conhecidas dentro das pastas dadas
/// (normalmente `Program Files`).
pub fn locate_wiresock(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .flat_map(|root| {
            WIRESOCK_CANDIDATES.iter().map(move |parts| {
                let mut path = root.clone();
                path.extend(parts.iter());
                path.join("wiresock-client.exe")
            })
        })
        .find(|path| path.is_file())
}

/// Túnel real: roda o `wiresock-client.exe` como processo filho.
pub struct WireSockProcess {
    exe: PathBuf,
    child: Option<Child>,
    log: LogBuffer,
    grace: Duration,
}

impl WireSockProcess {
    pub fn new(exe: PathBuf, log: LogBuffer) -> Self {
        Self {
            exe,
            child: None,
            log,
            grace: Duration::from_millis(1500),
        }
    }

    /// Quanto esperar antes de considerar que o processo subiu.
    pub fn with_grace(mut self, grace: Duration) -> Self {
        self.grace = grace;
        self
    }
}

fn pipe_to_log<R: Read + Send + 'static>(stream: R, log: LogBuffer, tag: &'static str) {
    thread::spawn(move || {
        let mut reader = BufReader::new(stream);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let line = String::from_utf8_lossy(&buf);
                    let line = line.trim_end();
                    if !line.is_empty() {
                        log.push(format!("{tag}: {line}"));
                    }
                }
            }
        }
    });
}

impl Tunnel for WireSockProcess {
    fn start(&mut self, config: &Path) -> Result<(), TunnelError> {
        if self.is_running() {
            return Err(TunnelError::StartFailed("o túnel já está ativo".into()));
        }
        let mut cmd = Command::new(&self.exe);
        cmd.arg("run")
            .arg("-config")
            .arg(config)
            .args(["-log-level", "error"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        no_window(&mut cmd);

        let mut child = cmd.spawn().map_err(|e| match e.kind() {
            ErrorKind::NotFound => TunnelError::NotInstalled,
            _ => TunnelError::StartFailed(e.to_string()),
        })?;
        if let Some(out) = child.stdout.take() {
            pipe_to_log(out, self.log.clone(), "wiresock");
        }
        if let Some(err) = child.stderr.take() {
            pipe_to_log(err, self.log.clone(), "wiresock");
        }

        thread::sleep(self.grace);
        match child.try_wait() {
            Ok(Some(status)) => Err(TunnelError::ExitedEarly {
                code: status.code(),
            }),
            Ok(None) => {
                self.child = Some(child);
                Ok(())
            }
            Err(e) => {
                let _ = child.kill();
                Err(TunnelError::StartFailed(e.to_string()))
            }
        }
    }

    fn stop(&mut self) -> Result<(), TunnelError> {
        let Some(mut child) = self.child.take() else {
            return Ok(());
        };
        if matches!(child.try_wait(), Ok(Some(_))) {
            return Ok(());
        }
        if let Err(e) = child.kill() {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return Ok(());
            }
            self.child = Some(child);
            return Err(TunnelError::StopFailed(e.to_string()));
        }
        child
            .wait()
            .map(|_| ())
            .map_err(|e| TunnelError::StopFailed(e.to_string()))
    }

    fn is_running(&mut self) -> bool {
        let alive = match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => return false,
        };
        if !alive {
            self.child = None;
        }
        alive
    }
}

impl Drop for WireSockProcess {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Procura o WireSock só na hora de conectar, para que instalá-lo com o Umbra
/// já aberto funcione sem reiniciar o app.
pub struct LocatingTunnel {
    roots: Vec<PathBuf>,
    log: LogBuffer,
    inner: Option<WireSockProcess>,
}

impl LocatingTunnel {
    pub fn new(roots: Vec<PathBuf>, log: LogBuffer) -> Self {
        Self {
            roots,
            log,
            inner: None,
        }
    }
}

impl Tunnel for LocatingTunnel {
    fn start(&mut self, config: &Path) -> Result<(), TunnelError> {
        if self.is_running() {
            return Err(TunnelError::StartFailed("o túnel já está ativo".into()));
        }
        let exe = locate_wiresock(&self.roots).ok_or(TunnelError::NotInstalled)?;
        let mut process = WireSockProcess::new(exe, self.log.clone());
        process.start(config)?;
        self.inner = Some(process);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), TunnelError> {
        if let Some(process) = self.inner.as_mut() {
            process.stop()?;
            self.inner = None;
        }
        Ok(())
    }

    fn is_running(&mut self) -> bool {
        self.inner.as_mut().is_some_and(|p| p.is_running())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(root: &Path, parts: &[&str]) -> PathBuf {
        let mut dir = root.to_path_buf();
        dir.extend(parts.iter());
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("wiresock-client.exe");
        std::fs::write(&exe, b"").unwrap();
        exe
    }

    #[test]
    fn locates_the_secure_connect_install_folder() {
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let exe = install(dir.path(), &["WireSock Secure Connect", "sdk"]);
        let found = locate_wiresock(&[other.path().to_path_buf(), dir.path().to_path_buf()]);
        assert_eq!(found, Some(exe));
    }

    #[test]
    fn locates_the_legacy_vpn_client_folder() {
        let dir = tempfile::tempdir().unwrap();
        let exe = install(dir.path(), &["WireSock VPN Client", "bin"]);
        assert_eq!(locate_wiresock(&[dir.path().to_path_buf()]), Some(exe));
    }

    #[test]
    fn prefers_secure_connect_when_both_are_installed() {
        let dir = tempfile::tempdir().unwrap();
        let _legacy = install(dir.path(), &["WireSock VPN Client", "bin"]);
        let current = install(dir.path(), &["WireSock Secure Connect", "sdk"]);
        assert_eq!(locate_wiresock(&[dir.path().to_path_buf()]), Some(current));
    }

    #[test]
    fn reports_nothing_when_not_installed() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(locate_wiresock(&[dir.path().to_path_buf()]), None);
        assert_eq!(locate_wiresock(&[]), None);
    }

    #[test]
    fn a_missing_program_means_not_installed() {
        let dir = tempfile::tempdir().unwrap();
        let mut tunnel =
            WireSockProcess::new(dir.path().join("nao-existe.exe"), LogBuffer::default())
                .with_grace(Duration::from_millis(50));
        assert_eq!(
            tunnel.start(&dir.path().join("x.conf")),
            Err(TunnelError::NotInstalled)
        );
        assert!(!tunnel.is_running());
    }

    #[test]
    fn locating_tunnel_reports_not_installed_without_the_program() {
        let dir = tempfile::tempdir().unwrap();
        let mut t = LocatingTunnel::new(vec![dir.path().to_path_buf()], LogBuffer::default());
        assert_eq!(
            t.start(&dir.path().join("x.conf")),
            Err(TunnelError::NotInstalled)
        );
        assert!(!t.is_running());
        assert!(t.stop().is_ok());
    }

    // Os testes abaixo usam scripts de shell para imitar o WireSock.
    #[cfg(unix)]
    mod with_fake_program {
        use super::*;
        use std::os::unix::fs::PermissionsExt;
        use std::sync::Mutex;
        use std::time::Instant;

        // Evita a condição de corrida "Text file busy" ao criar e executar scripts em paralelo.
        static SERIAL: Mutex<()> = Mutex::new(());

        fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
            let path = dir.join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }

        fn tunnel(exe: PathBuf, log: &LogBuffer) -> WireSockProcess {
            WireSockProcess::new(exe, log.clone()).with_grace(Duration::from_millis(300))
        }

        #[test]
        fn starts_and_stops_a_long_running_process() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let dir = tempfile::tempdir().unwrap();
            let exe = script(dir.path(), "fake.sh", "sleep 30");
            let mut t = tunnel(exe, &LogBuffer::default());
            t.start(&dir.path().join("x.conf")).expect("deve iniciar");
            assert!(t.is_running());
            t.stop().expect("deve parar");
            assert!(!t.is_running());
        }

        #[test]
        fn reports_an_early_exit_with_its_code() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let dir = tempfile::tempdir().unwrap();
            let exe = script(dir.path(), "fail.sh", "exit 3");
            let mut t = tunnel(exe, &LogBuffer::default());
            assert_eq!(
                t.start(&dir.path().join("x.conf")),
                Err(TunnelError::ExitedEarly { code: Some(3) })
            );
            assert!(!t.is_running());
        }

        #[test]
        fn refuses_to_start_twice() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let dir = tempfile::tempdir().unwrap();
            let exe = script(dir.path(), "fake.sh", "sleep 30");
            let mut t = tunnel(exe, &LogBuffer::default());
            t.start(&dir.path().join("x.conf")).unwrap();
            assert!(matches!(
                t.start(&dir.path().join("x.conf")),
                Err(TunnelError::StartFailed(_))
            ));
            t.stop().unwrap();
        }

        #[test]
        fn stop_is_a_no_op_when_nothing_is_running() {
            let dir = tempfile::tempdir().unwrap();
            let mut t = tunnel(dir.path().join("x"), &LogBuffer::default());
            assert!(t.stop().is_ok());
        }

        #[test]
        fn passes_the_expected_command_line_and_captures_redacted_output() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let dir = tempfile::tempdir().unwrap();
            let exe = script(
                dir.path(),
                "echo.sh",
                "echo \"args: $@ ip 10.2.0.2\"\nsleep 30",
            );
            let log = LogBuffer::default();
            let mut t = tunnel(exe, &log);
            t.start(Path::new("/tmp/runtime.conf")).unwrap();

            let deadline = Instant::now() + Duration::from_secs(3);
            while log.lines().is_empty() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(20));
            }
            t.stop().unwrap();

            let text = log.lines().join("\n");
            assert!(
                text.contains("args: run -config /tmp/runtime.conf -log-level error"),
                "{text}"
            );
            assert!(
                text.contains("[ip]") && !text.contains("10.2.0.2"),
                "{text}"
            );
        }

        #[test]
        fn locating_tunnel_finds_the_program_when_connecting() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let root = tempfile::tempdir().unwrap();
            let bin = root.path().join("WireSock VPN Client").join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            script(&bin, "wiresock-client.exe", "sleep 30");

            let mut t = LocatingTunnel::new(vec![root.path().to_path_buf()], LogBuffer::default());
            t.start(&root.path().join("x.conf")).expect("deve iniciar");
            assert!(t.is_running());
            t.stop().unwrap();
            assert!(!t.is_running());
        }

        #[test]
        fn detects_when_the_process_dies_by_itself() {
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let dir = tempfile::tempdir().unwrap();
            let exe = script(dir.path(), "short.sh", "sleep 1");
            let mut t = WireSockProcess::new(exe, LogBuffer::default())
                .with_grace(Duration::from_millis(100));
            t.start(&dir.path().join("x.conf")).unwrap();
            assert!(t.is_running());
            thread::sleep(Duration::from_millis(1500));
            assert!(!t.is_running());
        }
    }
}
