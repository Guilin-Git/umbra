//! Pequenos ajustes de sistema compartilhados entre os módulos.

use std::process::Command;

/// No Windows, impede que um console pisque na tela ao iniciar um programa.
#[cfg(windows)]
pub(crate) fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub(crate) fn no_window(_cmd: &mut Command) {}
