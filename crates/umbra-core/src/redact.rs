//! Remoção de dados pessoais de textos de log antes de exibir ou exportar.
//!
//! Remove chaves WireGuard, e-mails, endereços IP e o nome de usuário do
//! Windows em caminhos. É deliberadamente agressivo: na dúvida, esconde.

use regex::Regex;
use std::sync::LazyLock;

static KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9+/]{43}=").unwrap());
static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap());
static USER_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)([a-z]:[\\/]+users[\\/]+)[^\\/\s]+").unwrap());
static IPV6: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:[0-9a-f]{1,4}:){1,7}:(?:[0-9a-f]{1,4}(?::[0-9a-f]{1,4}){0,6})?|::[0-9a-f]{1,4}(?::[0-9a-f]{1,4}){0,6}|(?:[0-9a-f]{1,4}:){7}[0-9a-f]{1,4}",
    )
    .unwrap()
});
static IPV4: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap());

/// Devolve o texto sem dados pessoais.
pub fn redact(text: &str) -> String {
    let text = KEY.replace_all(text, "[chave]");
    let text = EMAIL.replace_all(&text, "[email]");
    let text = USER_PATH.replace_all(&text, "${1}[usuário]");
    let text = IPV6.replace_all(&text, "[ipv6]");
    let text = IPV4.replace_all(&text, "[ip]");
    text.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_wireguard_keys() {
        let out = redact("PrivateKey = AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8= fim");
        assert_eq!(out, "PrivateKey = [chave] fim");
    }

    #[test]
    fn hides_emails() {
        assert_eq!(redact("login de voce@proton.me ok"), "login de [email] ok");
    }

    #[test]
    fn hides_ipv4_addresses_with_ports() {
        assert_eq!(
            redact("endpoint 146.70.170.18:51820"),
            "endpoint [ip]:51820"
        );
    }

    #[test]
    fn hides_ipv6_addresses() {
        assert_eq!(redact("addr fd42:42:42::2/128"), "addr [ipv6]/128");
        assert_eq!(redact("loopback ::1 ok"), "loopback [ipv6] ok");
        assert_eq!(redact("2001:db8::1"), "[ipv6]");
    }

    #[test]
    fn keeps_clock_times_untouched() {
        assert_eq!(redact("00:42:17 conectado"), "00:42:17 conectado");
        assert_eq!(redact("[12:00:05] iniciado"), "[12:00:05] iniciado");
    }

    #[test]
    fn hides_windows_user_names_in_paths() {
        assert_eq!(
            redact(r"C:\Users\Guilherme\AppData\Local\Umbra"),
            r"C:\Users\[usuário]\AppData\Local\Umbra"
        );
        assert_eq!(redact("c:/users/joao/x"), "c:/users/[usuário]/x");
    }

    #[test]
    fn leaves_harmless_text_alone() {
        let text = "Túnel iniciado para Discord.exe";
        assert_eq!(redact(text), text);
    }

    #[test]
    fn handles_several_secrets_in_one_line() {
        let out =
            redact("ip 10.2.0.2 mail a@b.co chave AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=");
        assert_eq!(out, "ip [ip] mail [email] chave [chave]");
    }
}
