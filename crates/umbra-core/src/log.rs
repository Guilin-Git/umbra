//! Registro de eventos em memória, sempre sem dados pessoais.

use crate::redact::redact;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const DEFAULT_CAPACITY: usize = 500;

/// Buffer circular compartilhável entre threads.
///
/// Toda linha passa por [`redact`] **antes** de ser guardada, então o buffer
/// nunca contém chaves, IPs, e-mails ou nomes de usuário.
#[derive(Clone)]
pub struct LogBuffer {
    inner: Arc<Mutex<VecDeque<String>>>,
    capacity: usize,
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new(DEFAULT_CAPACITY)
    }
}

impl LogBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(VecDeque::new())),
            capacity: capacity.max(1),
        }
    }

    pub fn push(&self, line: impl AsRef<str>) {
        let line = redact(line.as_ref());
        let mut lines = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if lines.len() == self.capacity {
            lines.pop_front();
        }
        lines.push_back(line);
    }

    pub fn lines(&self) -> Vec<String> {
        let lines = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        lines.iter().cloned().collect()
    }

    /// Texto pronto para exportar.
    pub fn export(&self) -> String {
        let mut text = self.lines().join("\n");
        text.push('\n');
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_lines_in_order() {
        let log = LogBuffer::new(10);
        log.push("primeira");
        log.push("segunda");
        assert_eq!(log.lines(), vec!["primeira", "segunda"]);
    }

    #[test]
    fn drops_the_oldest_line_when_full() {
        let log = LogBuffer::new(2);
        for n in 1..=3 {
            log.push(format!("linha {n}"));
        }
        assert_eq!(log.lines(), vec!["linha 2", "linha 3"]);
    }

    #[test]
    fn redacts_before_storing() {
        let log = LogBuffer::new(5);
        log.push("conectando em 146.70.170.18 como voce@proton.me");
        let stored = log.lines().join(" ");
        assert!(!stored.contains("146.70"));
        assert!(!stored.contains("proton.me"));
    }

    #[test]
    fn clones_share_the_same_storage() {
        let log = LogBuffer::new(5);
        let other = log.clone();
        other.push("vinda do clone");
        assert_eq!(log.lines(), vec!["vinda do clone"]);
    }

    #[test]
    fn export_ends_with_a_newline() {
        let log = LogBuffer::new(5);
        log.push("a");
        log.push("b");
        assert_eq!(log.export(), "a\nb\n");
    }
}
