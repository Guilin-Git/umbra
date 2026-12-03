//! Lógica central do Umbra, sem dependência de interface gráfica.
//!
//! Tudo que toca o sistema operacional (processos, arquivos, criptografia)
//! fica atrás de *traits*, para que a lógica seja testável em qualquer
//! sistema, sem precisar do Windows nem do WireSock.

pub mod profile;
pub mod redact;

pub use profile::{Profile, ProfileError};
pub use redact::redact;
