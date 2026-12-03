//! Lógica central do Umbra, sem dependência de interface gráfica.
//!
//! Tudo que toca o sistema operacional (processos, arquivos, criptografia)
//! fica atrás de *traits*, para que a lógica seja testável em qualquer
//! sistema, sem precisar do Windows nem do WireSock.

pub mod controller;
pub mod discord;
pub mod install;
pub mod log;
pub mod profile;
pub mod redact;
pub mod store;
mod sys;
pub mod tunnel;

pub use controller::{ConnectionState, Controller, ControllerError};
pub use log::LogBuffer;
pub use profile::{Profile, ProfileError};
pub use redact::redact;
