//! The anonymous remote URL,
//! for plain addresses only,
//! and the push command.
//!
//! A plain address has an `http`,
//! `https`,
//! `ssh` or `git` scheme
//! (or the short `git@host:path` form),
//! a plain host of letters,
//! digits,
//! dots and hyphens,
//! an optional port and a plain path.
//! User name,
//! password,
//! query and fragment are cut off as today;
//! every other remote is answered `NotPlainAddress`
//! and the caller hands the whole call to today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-remote.ts: anonymousRemoteUrlOf, pushCommandOf
//! ```

/// Import the leading-slash cut.
use crate::the_pushed_commit::text_and_hashes::without_leading_slashes_of;
/// Import the trim that removes what JavaScript `trim` removes.
use monochromatic_javascript_text::trim_javascript;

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

/// The variants this folder builds.
use AnonymousRemoteUrl::{
    Anonymous,
    NotPlainAddress,
    Refused,
};

/// One port text:
/// empty for no port,
/// digits for its number,
/// anything else not plain.
fn plain_port_of(text: &str) -> Option<Option<u32>> {
    if text.is_empty() {
        return Some(None);
    }
    return text
        .bytes()
        .all(|byte| return byte.is_ascii_digit())
        .then(|| {
            return text
                .parse::<u32>()
                .ok()
                .filter(|number| return *number <= 65_535);
        })
        .flatten()
        .map(Some);
}

/// One plain host spelled as today's program spells it,
/// or nothing when the host is not plain.
/// Special-scheme hosts (http and https) are lowercased,
/// and a host that is numeric or ends in a number is not plain.
fn plain_host_of(
    host: &str,
    special: bool,
) -> Option<String> {
    let plain_chars: bool = !host.is_empty()
        && host
            .bytes()
            .all(|b| return b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    if !plain_chars {
        return None;
    }
    if !special {
        return Some(host.to_owned());
    }
    let lowered: String = host.to_ascii_lowercase();
    let last_label: &str = lowered
        .split('.')
        .rev()
        .find(|label| return !label.is_empty())
        .unwrap_or("");
    let numeric: bool = lowered
        .bytes()
        .all(|b| return b.is_ascii_digit() || b == b'.')
        || (!last_label.is_empty() && last_label.bytes().all(|b| return b.is_ascii_digit()));
    if numeric {
        return None;
    }
    return Some(lowered);
}

/// Whether one path stands plain:
/// printable ASCII
/// that today leaves as written,
/// and no dot segment (`.` or `..`,
/// `%2e` in either case and its mixtures).
fn is_plain_path_of(path: &str) -> bool {
    let plain_bytes: bool = !path.is_empty()
        && path.bytes().all(|byte| {
            return (0x21..=0x7e).contains(&byte)
                && !matches!(
                    byte,
                    b'"' | b'<' | b'>' | b'?' | b'#' | b'\\' | b'`' | b'^' | b'{' | b'}'
                );
        });
    if !plain_bytes {
        return false;
    }
    let dot_segment = |segment: &str| {
        return matches!(
            segment.to_ascii_lowercase().as_str(),
            "." | ".." | "%2e" | ".%2e" | "%2e." | "%2e%2e"
        );
    };
    return !path.split('/').any(dot_segment);
}

/// One authority without its user name:
/// the host text and
/// its port text when one stands;
/// a bracketed host is not plain.
fn split_host_port_of(host_port: &str) -> Option<(&str, Option<&str>)> {
    if host_port.starts_with('[') {
        return None;
    }
    return match host_port.find(':') {
        Some(at) => Some((&host_port[..at], Some(&host_port[at + 1..]))),
        None => Some((host_port, None)),
    };
}

/// The anonymous URL of one plain `scheme://` text,
/// `rest` being what stands after `://`,
/// or nothing when the address is not plain.
fn url_form_of(
    scheme: &str,
    rest: &str,
) -> Option<AnonymousRemoteUrl> {
    let special: bool = scheme == "http" || scheme == "https";
    let authority_end: usize = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority: &str = &rest[..authority_end];
    let after: &str = &rest[authority_end..];
    let path: &str = if after.starts_with('/') {
        let path_end: usize = after.find(['?', '#']).unwrap_or(after.len());
        &after[..path_end]
    } else {
        ""
    };
    let host_port: &str = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| return host);
    if host_port.is_empty() {
        return None;
    }
    let (host_text, port_text) = split_host_port_of(host_port)?;
    let host_out: String = plain_host_of(host_text, special)?;
    let port: Option<u32> = match port_text {
        None => None,
        Some(text) => plain_port_of(text)?,
    };
    let scheme_out: &str = if special { scheme } else { "https" };
    let default_port: u32 = if scheme == "http" { 80 } else { 443 };
    let authority_out: String = match port {
        Some(number) if special && number != default_port => format!("{host_out}:{number}"),
        _other => host_out,
    };
    if path == "/" || (special && path.is_empty()) {
        return Some(Refused);
    }
    if !path.is_empty() && !is_plain_path_of(path) {
        return None;
    }
    return Some(Anonymous {
        url: format!("{scheme_out}://{authority_out}{path}"),
    });
}

/// The anonymous URL of one short `git@host:path` text,
/// or nothing when the text is not that plain form.
fn scp_form_of(text: &str) -> Option<AnonymousRemoteUrl> {
    let colon: usize = text.find(':')?;
    if colon == 0 {
        return None;
    }
    let before: &str = &text[..colon];
    let host: &str = before
        .rsplit_once('@')
        .map_or(before, |(_, host)| return host);
    let host_out: String = plain_host_of(host, false)?;
    let path: &str = without_leading_slashes_of(&text[colon + 1..]);
    if path.is_empty() {
        return Some(Refused);
    }
    if !is_plain_path_of(path) {
        return None;
    }
    return Some(Anonymous {
        url: format!("https://{host_out}/{path}"),
    });
}

/// The anonymous URL of a configured remote,
/// with no credential in it,
/// for a plain address.
/// SSH and Git URLs become HTTPS and drop their port,
/// as today's program writes them;
/// an HTTP or HTTPS port stands unless it is that scheme's default.
pub fn anonymous_remote_url_of(url: &str) -> AnonymousRemoteUrl {
    let trimmed: &str = trim_javascript(url);
    if trimmed.is_empty() {
        return Refused;
    }
    if trimmed
        .chars()
        .any(|character| return character <= ' ' || character == '\u{7f}')
    {
        return NotPlainAddress;
    }
    if let Some(at) = trimmed.find("://") {
        let scheme: String = trimmed[..at].to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https" | "ssh" | "git") {
            return NotPlainAddress;
        }
        return url_form_of(scheme.as_str(), &trimmed[at + 3..]).unwrap_or(NotPlainAddress);
    }
    return scp_form_of(trimmed).unwrap_or(NotPlainAddress);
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
