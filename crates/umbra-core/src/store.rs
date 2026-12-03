//! Armazenamento do perfil importado e do arquivo temporário usado na conexão.

use crate::profile::Profile;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("Erro ao acessar o disco: {0}")]
    Io(String),
    #[error("Não consegui proteger o perfil: {0}")]
    Protect(String),
    #[error("O perfil salvo está ilegível. Importe o arquivo .conf de novo.")]
    Corrupt,
}

fn io_err(e: std::io::Error) -> StoreError {
    StoreError::Io(e.to_string())
}

/// Criptografia dos dados em repouso (no Windows, DPAPI: só a sua conta lê).
pub trait Protect {
    fn protect(&self, plain: &[u8]) -> Result<Vec<u8>, String>;
    fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>, String>;
}

/// Onde o perfil importado fica guardado.
pub trait ProfileStore {
    fn save(&self, profile: &Profile) -> Result<(), StoreError>;
    fn load(&self) -> Result<Option<Profile>, StoreError>;
    fn clear(&self) -> Result<(), StoreError>;
}

pub struct FileProfileStore<P: Protect> {
    path: PathBuf,
    protect: P,
}

impl<P: Protect> FileProfileStore<P> {
    pub fn new(path: PathBuf, protect: P) -> Self {
        Self { path, protect }
    }
}

impl<P: Protect> ProfileStore for FileProfileStore<P> {
    fn save(&self, profile: &Profile) -> Result<(), StoreError> {
        let sealed = self
            .protect
            .protect(profile.to_canonical().as_bytes())
            .map_err(StoreError::Protect)?;
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(io_err)?;
        }
        // Grava num arquivo temporário e troca, para nunca deixar o perfil pela metade.
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, sealed).map_err(io_err)?;
        fs::rename(&tmp, &self.path).map_err(io_err)
    }

    fn load(&self) -> Result<Option<Profile>, StoreError> {
        let sealed = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_err(e)),
        };
        let plain = self
            .protect
            .unprotect(&sealed)
            .map_err(|_| StoreError::Corrupt)?;
        let text = String::from_utf8(plain).map_err(|_| StoreError::Corrupt)?;
        Profile::parse(&text)
            .map(Some)
            .map_err(|_| StoreError::Corrupt)
    }

    fn clear(&self) -> Result<(), StoreError> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io_err(e)),
        }
    }
}

/// Arquivo `.conf` temporário entregue ao WireSock durante a conexão.
pub trait RuntimeFiles {
    fn write(&self, text: &str) -> Result<PathBuf, String>;
    fn remove(&self) -> Result<(), String>;
}

pub struct DirRuntimeFiles {
    dir: PathBuf,
}

impl DirRuntimeFiles {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn path(&self) -> PathBuf {
        self.dir.join("runtime.conf")
    }
}

impl RuntimeFiles for DirRuntimeFiles {
    fn write(&self, text: &str) -> Result<PathBuf, String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.path();
        fs::write(&path, text).map_err(|e| e.to_string())?;
        restrict_permissions(&path);
        Ok(path)
    }

    fn remove(&self) -> Result<(), String> {
        match fs::remove_file(self.path()) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

// No Windows a pasta em %LOCALAPPDATA% já é restrita à conta do usuário.
#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    const PROTON: &str = include_str!("../../../tests/fixtures/proton.conf");

    /// "Criptografia" de mentira, só para provar que o armazenamento a usa.
    struct Xor;
    impl Protect for Xor {
        fn protect(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
            Ok(plain.iter().map(|b| b ^ 0x5a).collect())
        }
        fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>, String> {
            self.protect(data)
        }
    }

    struct Failing;
    impl Protect for Failing {
        fn protect(&self, _: &[u8]) -> Result<Vec<u8>, String> {
            Err("falhou".into())
        }
        fn unprotect(&self, _: &[u8]) -> Result<Vec<u8>, String> {
            Err("falhou".into())
        }
    }

    fn profile() -> Profile {
        Profile::parse(PROTON).unwrap()
    }

    #[test]
    fn saves_and_loads_a_profile() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileProfileStore::new(dir.path().join("sub/profile.bin"), Xor);
        store.save(&profile()).unwrap();
        assert_eq!(store.load().unwrap(), Some(profile()));
    }

    #[test]
    fn the_file_on_disk_is_not_plain_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.bin");
        FileProfileStore::new(path.clone(), Xor)
            .save(&profile())
            .unwrap();
        let raw = String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned();
        assert!(!raw.contains("PrivateKey"));
        assert!(!raw.contains("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8="));
    }

    #[test]
    fn loading_without_a_saved_profile_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileProfileStore::new(dir.path().join("nada.bin"), Xor);
        assert_eq!(store.load().unwrap(), None);
    }

    #[test]
    fn clear_removes_the_profile_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileProfileStore::new(dir.path().join("profile.bin"), Xor);
        store.save(&profile()).unwrap();
        store.clear().unwrap();
        store.clear().unwrap();
        assert_eq!(store.load().unwrap(), None);
    }

    #[test]
    fn garbage_on_disk_is_reported_as_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.bin");
        fs::write(&path, b"isto nao e um perfil").unwrap();
        let store = FileProfileStore::new(path, Xor);
        assert_eq!(store.load(), Err(StoreError::Corrupt));
    }

    #[test]
    fn undecryptable_data_is_reported_as_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.bin");
        fs::write(&path, b"qualquer coisa").unwrap();
        assert_eq!(
            FileProfileStore::new(path, Failing).load(),
            Err(StoreError::Corrupt)
        );
    }

    #[test]
    fn a_failing_protection_never_writes_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.bin");
        let store = FileProfileStore::new(path.clone(), Failing);
        assert!(matches!(
            store.save(&profile()),
            Err(StoreError::Protect(_))
        ));
        assert!(!path.exists());
    }

    #[test]
    fn runtime_file_is_written_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let files = DirRuntimeFiles::new(dir.path().join("runtime"));
        let path = files.write("[Interface]\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "[Interface]\n");
        files.remove().unwrap();
        assert!(!path.exists());
        files.remove().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn runtime_file_is_private_to_the_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let files = DirRuntimeFiles::new(dir.path().to_path_buf());
        let path = files.write("x").unwrap();
        let mode = fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
