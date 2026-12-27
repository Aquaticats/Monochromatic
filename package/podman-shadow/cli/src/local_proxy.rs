//! What:
//! Finds whether a proxy variable names an address on this computer,
//! whether a Podman setting already chose how proxy variables are copied,
//! and where `--http-proxy=false` goes when this shadow must add it.
//! Why:
//! Podman 6.2.1 copies `HTTPS_PROXY=http://127.0.0.1:<port>` into every container,
//! where the address is the container itself and nobody answers
//! (`doc/troubleshooting/podman-copies-the-address-of-a-proxy-on-this-computer-into-every-container.md`).
//! `--http-proxy=false` stops that copy when the person named no proxy option and no containers.conf setting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function proxyUrlIsLocal(value: string): boolean
//! export function proxyInsertionIndex(words: string[], scanned: ScannedCommand, settings: ProxySettings): number | undefined
//! ```

/// Import the process-environment module for proxy variables and configuration paths.
use std::env;
/// Import the file-system module for reading a containers.conf file.
use std::fs;
/// Import the network address type whose `is_loopback` knows `127.0.0.0/8` and `::1`.
use std::net::IpAddr;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the proxy variable names.
use crate::constants::PROXY_VARIABLES;
/// Import the options and command kinds.
use crate::options::CommandFamily;
/// Import the option scans.
use crate::podman_option_scans::{
    BuildScan,
    RunLikeScan,
    scan_build,
    scan_run_like,
};
/// Import which command was typed and where its words stand,
/// because only a command that starts a container copies the proxy settings.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
};

/// What this shadow found about proxy settings before it changes an argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProxySettings {
    /// Whether any proxy variable names a loopback address on this computer.
    pub local_address: bool,
    /// Whether a Podman configuration setting was read,
    /// or could not be read,
    /// so nothing is added.
    pub chosen_elsewhere: bool,
}

/// What:
/// `pub fn proxy_url_is_local(value: &str) -> bool` answers whether a proxy URL's host is this computer.
/// Why:
/// `127.0.0.0/8`,
/// `::1` and `localhost` name this computer;
/// another host does not,
/// and then Podman copying the variable into a container is right.
pub fn proxy_url_is_local(value: &str) -> bool {
    let trimmed: &str = value.trim();
    let after_scheme: &str = match trimmed.find("://") {
        Some(at) => &trimmed[at + 3..],
        None => trimmed,
    };
    let authority: &str = match after_scheme.find('/') {
        Some(at) => &after_scheme[..at],
        None => after_scheme,
    };
    let host_port: &str = match authority.rsplit_once('@') {
        Some((_, after)) => after,
        None => authority,
    };
    let host: &str = if host_port.starts_with('[') {
        match host_port.find(']') {
            Some(at) => &host_port[1..at],
            None => return false,
        }
    } else if let Some((before, _)) = host_port.rsplit_once(':') {
        if before.contains(':') {
            host_port
        } else {
            before
        }
    } else {
        host_port
    };
    let lowered: String = host.trim_end_matches('.').to_ascii_lowercase();
    if lowered == "localhost" {
        return true;
    }
    return match lowered.parse::<IpAddr>() {
        Ok(address) => address.is_loopback(),
        Err(_) => false,
    };
}

/// What:
/// `pub fn config_files() -> Vec<PathBuf>` lists the Podman configuration files in the order Podman reads them.
/// Why:
/// A later file overrides an earlier one;
/// `CONTAINERS_CONF_OVERRIDE` is what `secret-store` names for a terminal with stand-ins.
pub fn config_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = vec![
        PathBuf::from("/usr/share/containers/containers.conf"),
        PathBuf::from("/etc/containers/containers.conf"),
    ];
    let user_config: Option<PathBuf> = match env::var_os("XDG_CONFIG_HOME") {
        Some(value) if Path::new(&value).is_absolute() => Some(
            PathBuf::from(value)
                .join("containers")
                .join("containers.conf"),
        ),
        _ => env::var_os("HOME").map(|home| {
            return PathBuf::from(home)
                .join(".config")
                .join("containers")
                .join("containers.conf");
        }),
    };
    if let Some(path) = user_config {
        files.push(path);
    }
    for name in ["CONTAINERS_CONF", "CONTAINERS_CONF_OVERRIDE"] {
        if let Some(value) = env::var_os(name) {
            files.push(PathBuf::from(value));
        }
    }
    return files;
}

/// What:
/// `pub fn http_proxy_choice_in_file(path: &Path) -> Result<Option<bool>, String>` reads one containers.conf file
/// and answers its `[containers]` `http_proxy` setting when the file names one.
/// Why:
/// A file that is not there is no choice;
/// a file that exists and cannot be read leaves the question open,
/// and the caller then changes nothing.
pub fn http_proxy_choice_in_file(path: &Path) -> Result<Option<bool>, String> {
    let text: String = match fs::read_to_string(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{} could not be read: {error}", path.display())),
    };
    let mut in_containers: bool = false;
    let mut choice: Option<bool> = None;
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_containers = trimmed == "[containers]";
            continue;
        }
        if !in_containers {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        if key.trim() != "http_proxy" {
            continue;
        }
        let lowered: String = value.trim().to_ascii_lowercase();
        if lowered == "false" {
            choice = Some(false);
        } else if lowered == "true" {
            choice = Some(true);
        }
    }
    return Ok(choice);
}

/// What:
/// `pub fn read_settings() -> ProxySettings` reads the process environment and the Podman configuration files.
/// Why:
/// The answer is gathered once before the argument decision,
/// so the decision function stays pure and a test states its settings directly.
pub fn read_settings() -> ProxySettings {
    let mut local_address: bool = false;
    for name in PROXY_VARIABLES {
        if let Some(value) = env::var_os(name)
            && value.to_str().is_some_and(proxy_url_is_local)
        {
            local_address = true;
        }
    }
    let mut chosen_elsewhere: bool = false;
    for path in config_files() {
        match http_proxy_choice_in_file(&path) {
            Ok(Some(_)) => chosen_elsewhere = true,
            Ok(None) => {}
            Err(_) => chosen_elsewhere = true,
        }
    }
    return ProxySettings {
        local_address,
        chosen_elsewhere,
    };
}

/// What:
/// `pub fn proxy_insertion_index(words: &[&str], scanned: &ScannedCommand, settings: ProxySettings) -> Option<usize>`
/// answers where `--http-proxy=false` is inserted after the command words,
/// or `None` when nothing is added.
/// Why:
/// The option is a container or build option,
/// so it stands after `run`,
/// `create` or `build` and before their own
/// options and the image or context.
/// A command with `--network=host` already reaches a proxy on this computer,
/// so its proxy is left working.
pub fn proxy_insertion_index(
    words: &[&str],
    scanned: &ScannedCommand,
    settings: ProxySettings,
) -> Option<usize> {
    if !settings.local_address || settings.chosen_elsewhere {
        return None;
    }
    match scanned.kind {
        CommandKind::Run | CommandKind::Create => {
            let family: CommandFamily = if scanned.kind == CommandKind::Run {
                CommandFamily::Run
            } else {
                CommandFamily::Create
            };
            let scan: RunLikeScan = scan_run_like(words, scanned.options_start, family)?;
            if scan.saw_help
                || scan.saw_http_proxy
                || scan.saw_network_host
                || scan.image_index.is_none()
            {
                return None;
            }
            return Some(scanned.options_start);
        }
        CommandKind::Build => {
            let scan: BuildScan = scan_build(words, scanned.options_start)?;
            if scan.saw_help || scan.saw_http_proxy || scan.saw_network_host {
                return None;
            }
            return Some(scanned.options_start);
        }
        _ => return None,
    }
}
