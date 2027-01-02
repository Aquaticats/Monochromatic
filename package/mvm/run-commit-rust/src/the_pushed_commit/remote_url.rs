//! The anonymous remote URL,
//! for plain addresses only,
//! and the push command.
//!
//! A plain address has an `http`,
//! `https`,
//! `ssh` or `git` scheme
//! (or the short `git@host:path` form),
//! a plain host (letters,
//! digits,
//! dots and hyphens,
//! or an IPv6
//! address in brackets),
//! an optional port and a plain path.
//! User name,
//! password,
//! query and fragment are cut off as today.
//! Every other remote is answered `NotPlainAddress` here,
//! and the caller then hands the whole call to today's program.
//! No address standard is read by hand in this file beyond that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-remote.ts: anonymousRemoteUrlOf, pushCommandOf
//! ```

/// Import the trimmed text and leading-slash cut.
use crate::the_pushed_commit::text_and_hashes::{
    js_trim,
    without_leading_slashes_of,
};
/// Import an IPv6 address for the bracketed-host spelling.
use std::net::Ipv6Addr;

/// The anonymous URL of a configured remote,
/// or why there is none.
pub enum AnonymousRemoteUrl {
    /// The machine can fetch this URL with no credential.
    Anonymous {
        /// The URL without credentials,
        /// query or fragment.
        url: String,
    },
    /// A plain address today refuses:
    /// empty text,
    /// a root or missing path where today refuses one,
    /// or a short form with no path.
    Refused,
    /// Not a plain address.
    /// The caller hands the whole call to today's program,
    /// which reads the address with the full URL standard.
    NotPlainAddress,
}

/// One plain port text:
/// empty for no port,
/// digits for its number,
/// anything else refused as not plain.
fn plain_port_of(text: &str) -> Option<Option<u32>> {
    if text.is_empty() {
        return Some(None);
    }
    let mut value: u32 = 0;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
        if value > 65_535 {
            return None;
        }
    }
    return Some(Some(value));
}

/// Whether one host is a dotted decimal IPv4 address in canonical spelling:
/// four parts,
/// no leading zero,
/// each at most 255.
fn is_canonical_ipv4_of(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    return parts.len() == 4
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 3
                && !(part.len() > 1 && part.starts_with('0'))
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && part.parse::<u32>().map_or(false, |number| number <= 255)
        });
}

/// One plain host spelled as today's program spells it,
/// or nothing when the host is not plain.
/// `special` hosts (http and https) are lowercased and must not
/// end in a number;
/// other hosts stand as written.
fn plain_host_of(
    host: &str,
    special: bool,
) -> Option<String> {
    if host.is_empty() {
        return None;
    }
    let plain_chars: bool = host
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-');
    if !plain_chars {
        return None;
    }
    if !special {
        return Some(host.to_owned());
    }
    if host
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        if is_canonical_ipv4_of(host) {
            return Some(host.to_owned());
        }
        return None;
    }
    let last_label: &str = host
        .split('.')
        .rev()
        .find(|label| !label.is_empty())
        .unwrap_or("");
    if !last_label.is_empty() && last_label.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let hex_part: Option<&str> = last_label
        .strip_prefix("0x")
        .or_else(|| last_label.strip_prefix("0X"));
    if let Some(hex_digits) = hex_part {
        if !hex_digits.is_empty() && hex_digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
    }
    return Some(host.to_ascii_lowercase());
}

/// One bracketed IPv6 address as today's program writes it:
/// lowercase hexadecimal groups,
/// the longest run of at least two zero groups replaced by `::`,
/// the first such run when two have the same length.
fn canonical_ipv6_of(text: &str) -> Option<String> {
    let address: Ipv6Addr = text.parse().ok()?;
    let groups: [u16; 8] = address.segments();
    let mut best_start: usize = 8;
    let mut best_len: usize = 0;
    for start in 0..8 {
        let len: usize = groups[start..]
            .iter()
            .take_while(|group| **group == 0)
            .count();
        if len > best_len {
            best_len = len;
            best_start = start;
        }
    }
    if best_len < 2 {
        best_start = 8;
        best_len = 0;
    }
    let mut out: String = String::new();
    let mut at: usize = 0;
    while at < 8 {
        if at == best_start {
            out.push_str("::");
            at += best_len;
            continue;
        }
        if !out.is_empty() && !out.ends_with(':') {
            out.push(':');
        }
        out.push_str(format!("{:x}", groups[at]).as_str());
        at += 1;
    }
    return Some(out);
}

/// Whether one path stands plain:
/// printable ASCII today leaves as written,
/// and no segment is a dot segment today resolves (`.` or `..`,
/// `%2e` in either case and its mixtures).
fn is_plain_path_of(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    for byte in path.bytes() {
        if !(0x21..=0x7eu8).contains(&byte) {
            return false;
        }
        if matches!(
            byte,
            b'"' | b'<' | b'>' | b'?' | b'#' | b'\\' | b'`' | b'^' | b'{' | b'}'
        ) {
            return false;
        }
    }
    for segment in path.split('/') {
        if segment == "." || segment == ".." {
            return false;
        }
        let lowered: String = segment.to_ascii_lowercase();
        if matches!(lowered.as_str(), "%2e" | ".%2e" | "%2e." | "%2e%2e") {
            return false;
        }
    }
    return true;
}

/// One authority without its user name:
/// the host text,
/// its port text when one stands,
/// and whether the host stood in brackets.
fn split_host_port_of(host_port: &str) -> Option<(&str, Option<&str>, bool)> {
    if let Some(rest) = host_port.strip_prefix('[') {
        let close: usize = rest.find(']')?;
        let tail: &str = &rest[close + 1..];
        let port: Option<&str> = if tail.is_empty() {
            None
        } else {
            Some(tail.strip_prefix(':')?)
        };
        return Some((&rest[..close], port, true));
    }
    return match host_port.find(':') {
        Some(at) => Some((&host_port[..at], Some(&host_port[at + 1..]), false)),
        None => Some((host_port, None, false)),
    };
}

/// The anonymous URL of one plain `scheme://…` text,
/// `rest` being what stands after `://`.
fn url_form_of(
    scheme: &str,
    rest: &str,
) -> AnonymousRemoteUrl {
    let special: bool = scheme == "http" || scheme == "https";
    let authority_end: usize = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority: &str = &rest[..authority_end];
    let after_authority: &str = &rest[authority_end..];
    let path: &str = if after_authority.starts_with('/') {
        let path_end: usize = after_authority
            .find(['?', '#'])
            .unwrap_or(after_authority.len());
        &after_authority[..path_end]
    } else {
        ""
    };
    let host_port: &str = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };
    if host_port.is_empty() {
        return AnonymousRemoteUrl::NotPlainAddress;
    }
    let (host_text, port_text, bracketed) = match split_host_port_of(host_port) {
        Some(parts) => parts,
        None => return AnonymousRemoteUrl::NotPlainAddress,
    };
    let host_out: String = if bracketed {
        match canonical_ipv6_of(host_text) {
            Some(groups) => format!("[{groups}]"),
            None => return AnonymousRemoteUrl::NotPlainAddress,
        }
    } else {
        match plain_host_of(host_text, special) {
            Some(host) => host,
            None => return AnonymousRemoteUrl::NotPlainAddress,
        }
    };
    let port: Option<u32> = match port_text {
        None => None,
        Some(text) => match plain_port_of(text) {
            Some(parsed) => parsed,
            None => return AnonymousRemoteUrl::NotPlainAddress,
        },
    };
    let scheme_out: &str = if scheme == "http" { "http" } else { "https" };
    let default_port: u32 = if scheme == "http" { 80 } else { 443 };
    let authority_out: String = if special {
        match port {
            Some(number) if number != default_port => format!("{host_out}:{number}"),
            _other => host_out,
        }
    } else {
        host_out
    };
    if path == "/" || (special && path.is_empty()) {
        return AnonymousRemoteUrl::Refused;
    }
    if path.is_empty() {
        return AnonymousRemoteUrl::Anonymous {
            url: format!("{scheme_out}://{authority_out}"),
        };
    }
    if !is_plain_path_of(path) {
        return AnonymousRemoteUrl::NotPlainAddress;
    }
    return AnonymousRemoteUrl::Anonymous {
        url: format!("{scheme_out}://{authority_out}{path}"),
    };
}

/// The anonymous URL of one short `git@host:path` text,
/// or its answer when the text is not that plain form.
fn scp_form_of(text: &str) -> AnonymousRemoteUrl {
    let colon: usize = match text.find(':') {
        Some(at) => at,
        None => return AnonymousRemoteUrl::NotPlainAddress,
    };
    if colon == 0 {
        return AnonymousRemoteUrl::NotPlainAddress;
    }
    let before: &str = &text[..colon];
    let host: &str = match before.rfind('@') {
        Some(at) => &before[at + 1..],
        None => before,
    };
    let host_out: String = match plain_host_of(host, false) {
        Some(plain) => plain,
        None => return AnonymousRemoteUrl::NotPlainAddress,
    };
    let path: &str = without_leading_slashes_of(&text[colon + 1..]);
    if path.is_empty() {
        return AnonymousRemoteUrl::Refused;
    }
    if !is_plain_path_of(path) {
        return AnonymousRemoteUrl::NotPlainAddress;
    }
    return AnonymousRemoteUrl::Anonymous {
        url: format!("https://{host_out}/{path}"),
    };
}

/// The anonymous URL of a configured remote,
/// with no credential in it,
/// for a plain address.
/// SSH and Git URLs become HTTPS and drop their port,
/// as today's program writes them;
/// an HTTP or HTTPS port stands unless it is that scheme's default.
pub fn anonymous_remote_url_of(url: &str) -> AnonymousRemoteUrl {
    let trimmed: &str = js_trim(url);
    if trimmed.is_empty() {
        return AnonymousRemoteUrl::Refused;
    }
    if trimmed
        .chars()
        .any(|character| character <= ' ' || character == '\u{7f}')
    {
        return AnonymousRemoteUrl::NotPlainAddress;
    }
    if let Some(at) = trimmed.find("://") {
        let scheme: String = trimmed[..at].to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https" | "ssh" | "git") {
            return AnonymousRemoteUrl::NotPlainAddress;
        }
        return url_form_of(scheme.as_str(), &trimmed[at + 3..]);
    }
    return scp_form_of(trimmed);
}

/// The command a person runs to push the commit.
pub fn push_command_of(
    remote: &str,
    commit: &str,
    branch: &str,
) -> String {
    if branch.is_empty() {
        return format!("git push {remote} {commit}:refs/heads/run-commit-{commit}");
    }
    return format!("git push {remote} {branch}");
}
