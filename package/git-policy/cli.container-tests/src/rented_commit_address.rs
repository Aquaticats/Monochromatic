//! What:
//!  Which remote URL a rented machine may fetch anonymously,
//!  and what a full commit hash looks like.
//! Why:
//!  The configured remote URL is stripped of userinfo,
//!  query and fragment before it reaches a machine,
//!  so no credential leaves the workstation.
//!  SSH and Git URLs become HTTPS because the machine has no key;
//!  a local path or file URL is refused so the archive path answers instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! anonymousRemoteUrlOf({ url }); // { kind: 'anonymous', url } | { kind: 'refused' }
//! ```

/// Import the URL reader that supplies protocol,
/// host,
/// hostname and pathname.
/// What:
///     `parse_url` is this crate's subset of Node's URL parser.
///     Its sibling raw string splitting would miss userinfo and default ports.
/// Why:
///     the anonymous URL is composed from the parsed parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = new URL(trimmed);
/// ```
use crate::rented_commit_url::ParsedWebUrl;
/// What:
///  `parse_url` reads one URL word and answers its protocol,
///  host,
///  hostname and pathname,
///  or none when the word is not a URL.
///  Its sibling splitting the text by hand would miss userinfo and default ports.
/// Why:
///  the anonymous URL is composed from its parsed parts,
///  which never include credentials,
///  query or fragment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = new URL(trimmed);
/// ```
use crate::rented_commit_url::parse_url;

/// What:
///     `SHA1_HEX_LENGTH` is the number of hexadecimal characters in a SHA-1 commit hash.
///     Its sibling sixty-four names the SHA-256 width.
/// Why:
///     Git uses forty or sixty-four lowercase hexadecimal characters for a full commit hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA1_HEX_LENGTH = 40;
/// ```
const SHA1_HEX_LENGTH: usize = 40;

/// What:
///     `SHA256_HEX_LENGTH` is the number of hexadecimal characters in a SHA-256 commit hash.
///     Its sibling forty names the SHA-1 width.
/// Why:
///     Git uses forty or sixty-four lowercase hexadecimal characters for a full commit hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_HEX_LENGTH = 64;
/// ```
const SHA256_HEX_LENGTH: usize = 64;

/// What:
///     `AnonymousRemoteUrl` is either a fetchable credential-free URL or the refusal.
///     Its siblings an `Option<String>` would lose why a URL was refused and a plain `String` would allow empty.
/// Why:
///     callers branch on the fetched URL or fall back to the archive path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnonymousRemoteUrl = { kind: 'anonymous'; url: string } | { kind: 'refused' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnonymousRemoteUrl {
    /// The URL the machine can fetch with no credential.
    Anonymous {
        /// What:
        ///     `url` is the owned credential-free URL text.
        ///     Its sibling `&str` would borrow the caller's configured value.
        /// Why:
        ///     the URL outlives the configuration lookup.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// url: string;
        /// ```
        url: String,
    },
    /// The URL is local or unsupported,
    /// so the archive path answers.
    Refused,
}

/// Whether one text is a full Git commit hash of forty or sixty-four lowercase hexadecimal characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isFullCommitHashOf({ text });
/// ```
pub fn is_full_commit_hash_of(text: &str) -> bool {
    let length: usize = text.len();
    if length != SHA1_HEX_LENGTH && length != SHA256_HEX_LENGTH {
        return false;
    }
    for byte in text.bytes() {
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return false;
        }
    }
    return true;
}

/// What:
///     `without_leading_slashes` trims every leading slash from one path word.
///     Its sibling `trim_start_matches` would need the same slash character and is equivalent here.
/// Why:
///     Git's scp-like URL removes leading slashes before the path is placed after a host slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = text.split('').findIndex((character) => character !== '/');
/// return at === -1 ? '' : text.slice(at);
/// ```
fn without_leading_slashes(text: &str) -> &str {
    let first_non_slash: usize = text
        .find(|character: char| {
            return character != '/';
        })
        .unwrap_or(text.len());
    return &text[first_non_slash..];
}

/// Whether an scp-like host is empty or holds whitespace or a separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// host.length === 0 || [...host].some((c) => c <= ' ' || c === '/' || c === ':' || c === '@');
/// ```
fn is_no_scp_host(host: &str) -> bool {
    if host.is_empty() {
        return true;
    }
    for character in host.chars() {
        if character <= ' ' || matches!(character, '/' | ':' | '@') {
            return true;
        }
    }
    return false;
}

/// Whether an scp-like account part holds only characters Git accepts there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...account].every((c) => '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._~-'.includes(c));
/// ```
fn is_account_text(account: &str) -> bool {
    for character in account.chars() {
        if !(character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '~' | '-')) {
            return false;
        }
    }
    return true;
}

/// What:
///     `scp_parts_of` reads the host and path of an scp-like Git URL.
///     Its sibling returning `Option<(&str, &str)>` would be the same two borrowed words.
/// Why:
///     a URL without `://` is treated as Git's scp-like form,
///     whose path follows the first colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scpPartsOf({ text }); // { kind: 'scp', host, path } | { kind: 'not-scp' }
/// ```
fn scp_parts_of(text: &str) -> Option<(&str, &str)> {
    let colon: usize = text.find(':')?;
    if colon == 0 {
        return None;
    }
    let before: &str = &text[..colon];
    let at_index: Option<usize> = before.rfind('@');
    let host: &str = match at_index {
        Some(at) => &before[at + 1..],
        None => before,
    };
    if is_no_scp_host(host) {
        return None;
    }
    if let Some(at) = at_index {
        let account: &str = &before[..at];
        if !is_account_text(account) {
            return None;
        }
    }
    let path: &str = without_leading_slashes(&text[colon + 1..]);
    if path.is_empty() {
        return None;
    }
    // What: `Some` wraps the borrowed host and path into the found scp-like URL answer.
    // Why:  the caller composes the anonymous HTTPS URL from these two words.
    return Some((host, path));
}

/// The anonymous URL of a configured remote,
/// with userinfo,
/// query and fragment removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anonymousRemoteUrlOf({ url });
/// ```
pub fn anonymous_remote_url_of(url: &str) -> AnonymousRemoteUrl {
    // What: `trim` borrows the configured URL without surrounding whitespace.
    // Why:  the TypeScript trims before deciding whether the text is empty or an URL.
    let trimmed: &str = url.trim();
    if trimmed.is_empty() {
        return AnonymousRemoteUrl::Refused;
    }
    if !trimmed.contains("://") {
        let Some((host, path)) = scp_parts_of(trimmed) else {
            return AnonymousRemoteUrl::Refused;
        };
        // What: `format!` builds the owned anonymous URL from the scp-like host and path.
        // Why:  the rewritten URL is HTTPS because the machine has no SSH key.
        return AnonymousRemoteUrl::Anonymous {
            url: format!("https://{host}/{path}"),
        };
    }
    let Some(parsed): Option<ParsedWebUrl> = parse_url(trimmed) else {
        return AnonymousRemoteUrl::Refused;
    };
    let is_http: bool = parsed.protocol == "http:" || parsed.protocol == "https:";
    let is_ssh_or_git: bool = parsed.protocol == "ssh:" || parsed.protocol == "git:";
    if !is_http && !is_ssh_or_git {
        return AnonymousRemoteUrl::Refused;
    }
    let scheme: &str = if parsed.protocol == "http:" {
        "http:"
    } else {
        "https:"
    };
    let authority: &str = if is_http {
        parsed.host.as_str()
    } else {
        parsed.hostname.as_str()
    };
    if authority.is_empty() || parsed.pathname == "/" {
        return AnonymousRemoteUrl::Refused;
    }
    // What: `format!` builds the final URL from scheme, authority and parsed pathname.
    // Why:  credentials, query and fragment are absent from these parsed parts.
    return AnonymousRemoteUrl::Anonymous {
        url: format!("{scheme}//{authority}{}", parsed.pathname),
    };
}
