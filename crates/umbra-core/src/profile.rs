//! Leitura, validação e geração de perfis WireGuard (arquivos `.conf`).
//!
//! O parser é **restritivo de propósito**: só aceita as opções que o Umbra
//! entende. Isso evita, por exemplo, que um `.conf` malicioso execute comandos
//! no PC via `PostUp`, e garante que quem decide quais apps entram no túnel é
//! o Umbra (nunca o arquivo importado).

use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::fmt;
use std::net::IpAddr;

/// Motivos pelos quais um perfil é recusado. As mensagens são exibidas ao usuário.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("O arquivo está vazio ou não parece um perfil WireGuard.")]
    Empty,
    #[error("Linha {line}: formato inválido (esperado \"chave = valor\").")]
    Malformed { line: usize },
    #[error("Linha {line}: opção fora de uma seção [Interface] ou [Peer].")]
    OutsideSection { line: usize },
    #[error("Linha {line}: seção desconhecida \"{name}\".")]
    UnknownSection { line: usize, name: String },
    #[error("O perfil precisa ter exatamente uma seção [Interface].")]
    InterfaceCount,
    #[error("O perfil precisa ter exatamente uma seção [Peer].")]
    PeerCount,
    #[error("Linha {line}: \"{key}\" não é permitido porque executaria comandos no seu PC.")]
    ForbiddenDirective { line: usize, key: String },
    #[error("Linha {line}: \"{key}\" é controlado pelo Umbra; remova essa linha do perfil.")]
    ManagedByUmbra { line: usize, key: String },
    #[error("Linha {line}: opção desconhecida \"{key}\".")]
    UnknownKey { line: usize, key: String },
    #[error("Falta o campo obrigatório \"{key}\" na seção [{section}].")]
    MissingKey {
        section: &'static str,
        key: &'static str,
    },
    #[error("Valor inválido em \"{key}\": {reason}.")]
    InvalidValue { key: String, reason: String },
}

fn invalid(key: &str, reason: impl Into<String>) -> ProfileError {
    ProfileError::InvalidValue {
        key: key.to_string(),
        reason: reason.into(),
    }
}

/// Endereço do servidor (`host:porta`).
#[derive(Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

impl fmt::Debug for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Endpoint({})", self.masked())
    }
}

impl Endpoint {
    /// Versão do endereço segura para mostrar na tela e em logs.
    pub fn masked(&self) -> String {
        let host = match self.host.parse::<IpAddr>() {
            Ok(IpAddr::V4(ip)) => {
                let o = ip.octets();
                format!("{}.{}.•••.•••", o[0], o[1])
            }
            Ok(IpAddr::V6(ip)) => format!("{:x}:••••", ip.segments()[0]),
            Err(_) => self.host.clone(),
        };
        format!("{host}:{}", self.port)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct InterfaceSection {
    private_key: String,
    addresses: Vec<String>,
    dns: Vec<String>,
    mtu: Option<u16>,
    listen_port: Option<u16>,
}

#[derive(Clone, PartialEq, Eq)]
struct PeerSection {
    public_key: String,
    preshared_key: Option<String>,
    allowed_ips: Vec<String>,
    endpoint: Endpoint,
    persistent_keepalive: Option<u16>,
}

/// Perfil WireGuard validado.
///
/// `Debug` nunca imprime chaves secretas.
#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    interface: InterfaceSection,
    peer: PeerSection,
}

impl fmt::Debug for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Profile")
            .field("private_key", &"[oculta]")
            .field("endpoint", &self.peer.endpoint)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Interface,
    Peer,
}

impl Profile {
    /// Lê e valida o texto de um arquivo `.conf`.
    pub fn parse(text: &str) -> Result<Profile, ProfileError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.trim().is_empty() {
            return Err(ProfileError::Empty);
        }

        let mut interfaces: Vec<Vec<(usize, String, String)>> = Vec::new();
        let mut peers: Vec<Vec<(usize, String, String)>> = Vec::new();
        let mut current: Option<Section> = None;

        for (idx, raw) in text.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') {
                let name = line
                    .strip_suffix(']')
                    .map(|s| s.trim_start_matches('[').trim())
                    .ok_or(ProfileError::Malformed { line: line_no })?;
                match name.to_ascii_lowercase().as_str() {
                    "interface" => {
                        interfaces.push(Vec::new());
                        current = Some(Section::Interface);
                    }
                    "peer" => {
                        peers.push(Vec::new());
                        current = Some(Section::Peer);
                    }
                    _ => {
                        return Err(ProfileError::UnknownSection {
                            line: line_no,
                            name: name.to_string(),
                        })
                    }
                }
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or(ProfileError::Malformed { line: line_no })?;
            let entry = (line_no, key.trim().to_string(), value.trim().to_string());
            match current {
                Some(Section::Interface) => interfaces.last_mut().map(|s| s.push(entry)),
                Some(Section::Peer) => peers.last_mut().map(|s| s.push(entry)),
                None => return Err(ProfileError::OutsideSection { line: line_no }),
            };
        }

        if interfaces.len() != 1 {
            return Err(ProfileError::InterfaceCount);
        }
        if peers.len() != 1 {
            return Err(ProfileError::PeerCount);
        }

        Ok(Profile {
            interface: parse_interface(&interfaces[0])?,
            peer: parse_peer(&peers[0])?,
        })
    }

    /// Endereço do servidor.
    pub fn endpoint(&self) -> &Endpoint {
        &self.peer.endpoint
    }

    /// Perfil em formato canônico (sem apps), próprio para guardar no disco.
    pub fn to_canonical(&self) -> String {
        self.render_inner(None)
    }

    /// Gera o `.conf` que será entregue ao WireSock, limitando o túnel aos
    /// aplicativos informados (`AllowedApps`).
    pub fn render(&self, allowed_apps: &[String]) -> Result<String, ProfileError> {
        if allowed_apps.is_empty() {
            return Err(invalid("AllowedApps", "nenhum aplicativo informado"));
        }
        for app in allowed_apps {
            validate_app_name(app)?;
        }
        Ok(self.render_inner(Some(allowed_apps)))
    }

    fn render_inner(&self, apps: Option<&[String]>) -> String {
        let i = &self.interface;
        let p = &self.peer;
        let mut out = String::new();
        out.push_str("[Interface]\n");
        out.push_str(&format!("PrivateKey = {}\n", i.private_key));
        out.push_str(&format!("Address = {}\n", i.addresses.join(", ")));
        if !i.dns.is_empty() {
            out.push_str(&format!("DNS = {}\n", i.dns.join(", ")));
        }
        if let Some(mtu) = i.mtu {
            out.push_str(&format!("MTU = {mtu}\n"));
        }
        if let Some(port) = i.listen_port {
            out.push_str(&format!("ListenPort = {port}\n"));
        }
        out.push_str("\n[Peer]\n");
        out.push_str(&format!("PublicKey = {}\n", p.public_key));
        if let Some(psk) = &p.preshared_key {
            out.push_str(&format!("PresharedKey = {psk}\n"));
        }
        out.push_str(&format!("AllowedIPs = {}\n", p.allowed_ips.join(", ")));
        out.push_str(&format!("Endpoint = {}\n", p.endpoint));
        if let Some(keepalive) = p.persistent_keepalive {
            out.push_str(&format!("PersistentKeepalive = {keepalive}\n"));
        }
        if let Some(apps) = apps {
            out.push_str(&format!("AllowedApps = {}\n", apps.join(", ")));
        }
        out
    }
}

fn validate_app_name(name: &str) -> Result<(), ProfileError> {
    let ok = !name.trim().is_empty()
        && name.trim() == name
        && !name.chars().any(|c| c == ',' || c == '#' || c.is_control());
    if ok {
        Ok(())
    } else {
        Err(invalid(
            "AllowedApps",
            format!("nome de aplicativo inválido: {name:?}"),
        ))
    }
}

fn parse_interface(entries: &[(usize, String, String)]) -> Result<InterfaceSection, ProfileError> {
    let mut private_key = None;
    let mut addresses = Vec::new();
    let mut dns = Vec::new();
    let mut mtu = None;
    let mut listen_port = None;

    for (line, key, value) in entries {
        match key.to_ascii_lowercase().as_str() {
            "privatekey" => private_key = Some(validate_key("PrivateKey", value)?),
            "address" => addresses.extend(parse_cidr_list("Address", value)?),
            "dns" => dns.extend(parse_ip_list("DNS", value)?),
            "mtu" => {
                let v: u16 = value
                    .parse()
                    .map_err(|_| invalid("MTU", "não é um número"))?;
                if !(576..=1500).contains(&v) {
                    return Err(invalid("MTU", "deve estar entre 576 e 1500"));
                }
                mtu = Some(v);
            }
            "listenport" => {
                listen_port = Some(parse_port("ListenPort", value)?);
            }
            "preup" | "postup" | "predown" | "postdown" => {
                return Err(ProfileError::ForbiddenDirective {
                    line: *line,
                    key: key.clone(),
                })
            }
            _ => {
                return Err(ProfileError::UnknownKey {
                    line: *line,
                    key: key.clone(),
                })
            }
        }
    }

    if addresses.is_empty() {
        return Err(ProfileError::MissingKey {
            section: "Interface",
            key: "Address",
        });
    }
    Ok(InterfaceSection {
        private_key: private_key.ok_or(ProfileError::MissingKey {
            section: "Interface",
            key: "PrivateKey",
        })?,
        addresses,
        dns,
        mtu,
        listen_port,
    })
}

fn parse_peer(entries: &[(usize, String, String)]) -> Result<PeerSection, ProfileError> {
    let mut public_key = None;
    let mut preshared_key = None;
    let mut allowed_ips = Vec::new();
    let mut endpoint = None;
    let mut persistent_keepalive = None;

    for (line, key, value) in entries {
        match key.to_ascii_lowercase().as_str() {
            "publickey" => public_key = Some(validate_key("PublicKey", value)?),
            "presharedkey" => preshared_key = Some(validate_key("PresharedKey", value)?),
            "allowedips" => allowed_ips.extend(parse_cidr_list("AllowedIPs", value)?),
            "endpoint" => endpoint = Some(parse_endpoint(value)?),
            "persistentkeepalive" => {
                persistent_keepalive = Some(
                    value
                        .parse::<u16>()
                        .map_err(|_| invalid("PersistentKeepalive", "não é um número"))?,
                )
            }
            "allowedapps" | "disallowedapps" => {
                return Err(ProfileError::ManagedByUmbra {
                    line: *line,
                    key: key.clone(),
                })
            }
            _ => {
                return Err(ProfileError::UnknownKey {
                    line: *line,
                    key: key.clone(),
                })
            }
        }
    }

    if allowed_ips.is_empty() {
        allowed_ips = vec!["0.0.0.0/0".to_string(), "::/0".to_string()];
    }
    Ok(PeerSection {
        public_key: public_key.ok_or(ProfileError::MissingKey {
            section: "Peer",
            key: "PublicKey",
        })?,
        preshared_key,
        allowed_ips,
        endpoint: endpoint.ok_or(ProfileError::MissingKey {
            section: "Peer",
            key: "Endpoint",
        })?,
        persistent_keepalive,
    })
}

fn validate_key(name: &str, value: &str) -> Result<String, ProfileError> {
    match STANDARD.decode(value) {
        Ok(bytes) if bytes.len() == 32 => Ok(value.to_string()),
        Ok(_) => Err(invalid(name, "a chave deve ter 32 bytes")),
        Err(_) => Err(invalid(name, "a chave não está em base64 válido")),
    }
}

fn parse_port(name: &str, value: &str) -> Result<u16, ProfileError> {
    match value.parse::<u16>() {
        Ok(p) if p > 0 => Ok(p),
        _ => Err(invalid(name, "porta inválida")),
    }
}

fn parse_ip_list(name: &str, value: &str) -> Result<Vec<String>, ProfileError> {
    value
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse::<IpAddr>()
                .map(|ip| ip.to_string())
                .map_err(|_| invalid(name, format!("\"{s}\" não é um endereço IP")))
        })
        .collect()
}

fn parse_cidr_list(name: &str, value: &str) -> Result<Vec<String>, ProfileError> {
    value
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (ip, prefix) = s.split_once('/').ok_or_else(|| {
                invalid(name, format!("\"{s}\" precisa estar no formato IP/prefixo"))
            })?;
            let ip: IpAddr = ip
                .parse()
                .map_err(|_| invalid(name, format!("\"{ip}\" não é um endereço IP")))?;
            let max = if ip.is_ipv4() { 32 } else { 128 };
            let prefix: u8 = prefix
                .parse()
                .ok()
                .filter(|p| *p <= max)
                .ok_or_else(|| invalid(name, format!("prefixo inválido em \"{s}\"")))?;
            Ok(format!("{ip}/{prefix}"))
        })
        .collect()
}

fn parse_endpoint(value: &str) -> Result<Endpoint, ProfileError> {
    let (host, port) = if let Some(rest) = value.strip_prefix('[') {
        let (host, rest) = rest
            .split_once(']')
            .ok_or_else(|| invalid("Endpoint", "colchete de IPv6 não fechado"))?;
        let port = rest
            .strip_prefix(':')
            .ok_or_else(|| invalid("Endpoint", "falta a porta"))?;
        (host, port)
    } else {
        value
            .rsplit_once(':')
            .ok_or_else(|| invalid("Endpoint", "falta a porta (formato host:porta)"))?
    };
    let host_ok = !host.is_empty()
        && (host.parse::<IpAddr>().is_ok()
            || host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'));
    if !host_ok {
        return Err(invalid("Endpoint", "endereço do servidor inválido"));
    }
    Ok(Endpoint {
        host: host.to_string(),
        port: parse_port("Endpoint", port)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_A: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    const KEY_B: &str = "ICEiIyQlJicoKSorLC0uLzAxMjM0NTY3ODk6Ozw9Pj8=";

    fn proton() -> String {
        include_str!("../../../tests/fixtures/proton.conf").to_string()
    }

    fn with_extra(interface: &str, peer: &str) -> String {
        format!(
            "[Interface]\nPrivateKey = {KEY_A}\nAddress = 10.2.0.2/32\n{interface}\n[Peer]\nPublicKey = {KEY_B}\nEndpoint = 1.2.3.4:51820\n{peer}\n"
        )
    }

    #[test]
    fn parses_a_proton_style_profile() {
        let p = Profile::parse(&proton()).expect("perfil válido");
        assert_eq!(p.endpoint().host, "146.70.170.18");
        assert_eq!(p.endpoint().port, 51820);
        assert_eq!(p.interface.dns, vec!["10.2.0.1"]);
        assert_eq!(p.peer.allowed_ips, vec!["0.0.0.0/0", "::/0"]);
    }

    #[test]
    fn accepts_windows_line_endings_and_bom() {
        let text = format!("\u{feff}{}", proton().replace('\n', "\r\n"));
        assert!(Profile::parse(&text).is_ok());
    }

    #[test]
    fn ignores_comments_including_wiresock_extension_comments() {
        let text = with_extra("", "#@ws:AllowedApps = chrome\n; outro comentário\n");
        let p = Profile::parse(&text).expect("comentários não contam");
        assert!(!p.to_canonical().contains("chrome"));
    }

    #[test]
    fn empty_input_is_rejected() {
        assert_eq!(Profile::parse("  \n\n"), Err(ProfileError::Empty));
    }

    #[test]
    fn rejects_command_execution_directives_in_any_case() {
        for key in ["PostUp", "postdown", "PREUP", "PreDown"] {
            let text = with_extra(&format!("{key} = calc.exe"), "");
            assert!(
                matches!(
                    Profile::parse(&text),
                    Err(ProfileError::ForbiddenDirective { .. })
                ),
                "{key} deveria ser recusado"
            );
        }
    }

    #[test]
    fn rejects_app_lists_because_umbra_controls_them() {
        let text = with_extra("", "AllowedApps = chrome");
        assert!(matches!(
            Profile::parse(&text),
            Err(ProfileError::ManagedByUmbra { .. })
        ));
    }

    #[test]
    fn rejects_unknown_keys_and_sections() {
        assert!(matches!(
            Profile::parse(&with_extra("Table = off", "")),
            Err(ProfileError::UnknownKey { .. })
        ));
        assert!(matches!(
            Profile::parse("[Foo]\nA = b\n"),
            Err(ProfileError::UnknownSection { .. })
        ));
    }

    #[test]
    fn requires_exactly_one_interface_and_one_peer() {
        let only_interface = format!("[Interface]\nPrivateKey = {KEY_A}\nAddress = 10.0.0.2/32\n");
        assert_eq!(
            Profile::parse(&only_interface),
            Err(ProfileError::PeerCount)
        );
        let two_peers = format!(
            "{}\n[Peer]\nPublicKey = {KEY_B}\nEndpoint = 1.2.3.4:1\n",
            proton()
        );
        assert_eq!(Profile::parse(&two_peers), Err(ProfileError::PeerCount));
        let two_interfaces = format!("{}\n{}", proton(), proton());
        assert_eq!(
            Profile::parse(&two_interfaces),
            Err(ProfileError::InterfaceCount)
        );
    }

    #[test]
    fn rejects_options_outside_a_section() {
        assert!(matches!(
            Profile::parse("PrivateKey = x\n"),
            Err(ProfileError::OutsideSection { line: 1 })
        ));
    }

    #[test]
    fn rejects_lines_without_equals_sign() {
        assert!(matches!(
            Profile::parse("[Interface]\nlixo\n"),
            Err(ProfileError::Malformed { line: 2 })
        ));
    }

    #[test]
    fn validates_key_format() {
        let bad_base64 = proton().replace(KEY_A, "isso-nao-e-base64!");
        assert!(matches!(
            Profile::parse(&bad_base64),
            Err(ProfileError::InvalidValue { .. })
        ));
        let short = proton().replace(KEY_A, "AAECAwQ=");
        assert!(matches!(
            Profile::parse(&short),
            Err(ProfileError::InvalidValue { .. })
        ));
    }

    #[test]
    fn requires_mandatory_fields() {
        let no_private = format!("[Interface]\nAddress = 10.0.0.2/32\n[Peer]\nPublicKey = {KEY_B}\nEndpoint = 1.2.3.4:1\n");
        assert!(matches!(
            Profile::parse(&no_private),
            Err(ProfileError::MissingKey {
                key: "PrivateKey",
                ..
            })
        ));
        let no_endpoint = format!("[Interface]\nPrivateKey = {KEY_A}\nAddress = 10.0.0.2/32\n[Peer]\nPublicKey = {KEY_B}\n");
        assert!(matches!(
            Profile::parse(&no_endpoint),
            Err(ProfileError::MissingKey {
                key: "Endpoint",
                ..
            })
        ));
    }

    #[test]
    fn validates_endpoint_forms() {
        let ipv6 = proton().replace("146.70.170.18:51820", "[2001:db8::1]:51820");
        let p = Profile::parse(&ipv6).expect("IPv6 válido");
        assert_eq!(p.endpoint().host, "2001:db8::1");
        assert_eq!(p.endpoint().to_string(), "[2001:db8::1]:51820");

        let host = proton().replace("146.70.170.18:51820", "node-ch.example.com:443");
        assert!(Profile::parse(&host).is_ok());

        for bad in [
            "146.70.170.18",
            "146.70.170.18:0",
            "146.70.170.18:99999",
            "bad host:1",
            ":51820",
        ] {
            let text = proton().replace("146.70.170.18:51820", bad);
            assert!(Profile::parse(&text).is_err(), "{bad} deveria ser recusado");
        }
    }

    #[test]
    fn validates_cidr_dns_and_mtu() {
        for (from, to) in [
            ("10.2.0.2/32", "10.2.0.2"),
            ("10.2.0.2/32", "10.2.0.2/33"),
            ("10.2.0.1", "dns.google"),
        ] {
            let text = proton().replace(from, to);
            assert!(Profile::parse(&text).is_err(), "{to} deveria ser recusado");
        }
        assert!(Profile::parse(&with_extra("MTU = 100", "")).is_err());
        assert!(Profile::parse(&with_extra("MTU = 1420", "")).is_ok());
    }

    #[test]
    fn allowed_ips_default_to_everything_when_absent() {
        let p = Profile::parse(&with_extra("", "")).unwrap();
        assert_eq!(p.peer.allowed_ips, vec!["0.0.0.0/0", "::/0"]);
    }

    #[test]
    fn render_adds_allowed_apps_to_the_peer_section() {
        let p = Profile::parse(&proton()).unwrap();
        let apps = vec!["Discord.exe".to_string(), "Update.exe".to_string()];
        let out = p.render(&apps).unwrap();
        let peer = out.split("[Peer]").nth(1).expect("seção [Peer]");
        assert!(peer.contains("AllowedApps = Discord.exe, Update.exe"));
        assert!(out.contains("Endpoint = 146.70.170.18:51820"));
        assert!(!out.contains("PostUp"));
    }

    #[test]
    fn render_rejects_empty_or_unsafe_app_names() {
        let p = Profile::parse(&proton()).unwrap();
        assert!(p.render(&[]).is_err());
        for bad in ["", " Discord.exe", "a,b", "x\ny", "app # comentário"] {
            assert!(p.render(&[bad.to_string()]).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn canonical_form_round_trips() {
        let p = Profile::parse(&proton()).unwrap();
        let again = Profile::parse(&p.to_canonical()).unwrap();
        assert_eq!(p, again);
        assert!(!p.to_canonical().contains("AllowedApps"));
    }

    #[test]
    fn debug_output_never_contains_secret_keys() {
        let p = Profile::parse(&proton()).unwrap();
        let shown = format!("{p:?}");
        assert!(!shown.contains(KEY_A));
        assert!(!shown.contains("146.70.170.18"));
    }

    #[test]
    fn masks_endpoints_for_display() {
        let p = Profile::parse(&proton()).unwrap();
        assert_eq!(p.endpoint().masked(), "146.70.•••.•••:51820");
        let host = Endpoint {
            host: "node.example.com".into(),
            port: 443,
        };
        assert_eq!(host.masked(), "node.example.com:443");
    }
}
