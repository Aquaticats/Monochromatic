//! What:
//!     Naming the job a run report belongs to:
//!     its repository,
//!     the package folder the caller stood in,
//!     and the command with commit hashes and temporary machine names replaced.
//! Why:
//!     Runs of the same work must share one record file and one job key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalisedCommand({ commit, temporaryNames, words }); jobKeyOf(job); jobOfRun({ ... });
//! ```

/// Import the job key length the key function cuts to.
/// What:
///     `JOB_HASH_HEX_LENGTH` is the number of key digits a record file name keeps.
///     Its sibling is the full digest,
/// which is longer.
/// Why:
///     The key function keeps only the first digits of the digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOB_HASH_HEX_LENGTH } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::command_normalising::JOB_HASH_HEX_LENGTH;
/// Import the command normaliser.
/// What:
///     `normalised_command` removes commit hashes and temporary machine names from a command line.
///     Its sibling is the job identity,
/// which carries the normalised command.
/// Why:
///     The job identity's command is normalised before it is recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalisedCommand } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::command_normalising::normalised_command;
/// Import JavaScript's whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Git's output and the remote URL are trimmed as the TypeScript trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;
/// Import the SHA-256 digest.
/// What:
///     `Sha256` and `Digest` compute the digest Node's `createHash('sha256')` computes.
///     Its sibling `sha1` is another digest the job key never used.
/// Why:
///     The record file name is the first digits of this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest as _,
    Sha256,
};

/// What:
///     Identity of one job a run belongs to.
/// Why:
///     The record file stores it and the key hashes its three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunJob = { repository: string; packageFolder: string; command: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RunJob {
    /// Anonymous remote URL when known,
    /// else the checkout folder's name.
    pub repository: String,
    /// Folder of the package relative to the checkout top,
    /// `.` at the top.
    pub package_folder: String,
    /// Command line with commit hashes and temporary machine names removed.
    pub command: String,
}

/// What:
///     One text with every leading slash removed.
/// Why:
///     An scp-like URL's path carries no leading slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/^\/+/, '');
/// ```
fn without_leading_slashes(text: &str) -> &str {
    return text.trim_start_matches('/');
}

/// What:
///     Whether a host holds a character an scp-like host cannot.
/// Why:
///     A colon before any path is an scp-like URL only when the text before it is a host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isNoScpHostOf(host);
/// ```
fn is_no_scp_host(host: &str) -> bool {
    if host.is_empty() {
        return true;
    }
    for character in host.chars() {
        if character == ' '
            || character == '\t'
            || character == '/'
            || character == ':'
            || character == '@'
        {
            return true;
        }
    }
    return false;
}

/// What:
///     The anonymous URL of a configured remote.
/// Why:
///     A job record keeps no credential,
///     query or fragment of a remote URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anonymousRemoteUrlOf(url);
/// ```
pub fn anonymous_remote_url_of(url: &str) -> Option<String> {
    let trimmed = trim_javascript(url);
    if trimmed.is_empty() {
        return None;
    }
    if !trimmed.contains("://") {
        let colon = trimmed.find(':')?;
        if colon == 0 {
            return None;
        }
        // The part before the colon, holding an optional account and the host.
        let before = &trimmed[..colon];
        // The host after an optional account's at sign.
        let host = match before.rsplit_once('@') {
            Some((_account, host_part)) => host_part,
            None => before,
        };
        if is_no_scp_host(host) {
            return None;
        }
        // The repository path without leading slashes.
        let path = without_leading_slashes(&trimmed[colon + 1..]);
        if path.is_empty() {
            return None;
        }
        return Some(format!("https://{host}/{path}"));
    }
    // Where the scheme's separator stands.
    let scheme_end = trimmed.find("://")?;
    // The lowercased scheme without its colon.
    let scheme = trimmed[..scheme_end].to_ascii_lowercase();
    let is_http = scheme == "http" || scheme == "https";
    let is_ssh_or_git = scheme == "ssh" || scheme == "git";
    if !is_http && !is_ssh_or_git {
        return None;
    }
    // Everything after the scheme separator.
    let rest = &trimmed[scheme_end + 3..];
    // Where the authority ends: the first slash, query or fragment.
    let authority_end = rest
        .find(|character| return character == '/' || character == '?' || character == '#')
        .unwrap_or(rest.len());
    // The authority between the separator and the path.
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }
    // The text after the authority.
    let tail = &rest[authority_end..];
    // The path without query or fragment.
    let path_end = tail
        .find(|character| return character == '?' || character == '#')
        .unwrap_or(tail.len());
    // The pathname, which is `/` when nothing follows the authority.
    let pathname = if tail.is_empty() {
        "/"
    } else {
        &tail[..path_end]
    };
    // The host and optional port after any userinfo.
    let host_port = match authority.rsplit_once('@') {
        Some((_userinfo, host_port_part)) => host_port_part,
        None => authority,
    };
    if host_port.is_empty() {
        return None;
    }
    // Split host from port, keeping brackets of an IPv6 host together.
    let (hostname, port) = if host_port.starts_with('[') {
        // Position of the closing bracket of the IPv6 host.
        let close = host_port.find(']')?;
        // The text after the bracket, holding an optional port.
        let after = &host_port[close + 1..];
        // The port after its colon, when present.
        let port_part = after.strip_prefix(':');
        (&host_port[..=close], port_part)
    } else {
        match host_port.rsplit_once(':') {
            Some((host_part, port_part)) => (host_part, Some(port_part)),
            None => (host_port, None),
        }
    };
    if hostname.is_empty() || pathname == "/" {
        return None;
    }
    // The lowercased hostname.
    let lowered = hostname.to_ascii_lowercase();
    // The scheme the machine fetches over.
    let output_scheme = if scheme == "http" { "http" } else { "https" };
    // The authority written after the scheme.
    let output_authority = if is_http {
        match port {
            Some(port_text) => {
                let is_default = (scheme == "http" && port_text == "80")
                    || (scheme == "https" && port_text == "443");
                if is_default || port_text.is_empty() {
                    lowered
                } else {
                    format!("{lowered}:{port_text}")
                }
            }
            None => lowered,
        }
    } else {
        lowered
    };
    return Some(format!("{output_scheme}://{output_authority}{pathname}"));
}

/// What:
///     Resolve a path lexically against the filesystem root,
///     as `path.resolve` does for an absolute path.
/// Why:
///     The package folder is the cwd relative to the checkout top,
///     and the caller hands both in as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(cwd);
/// ```
fn normalized_absolute(path: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            parts.pop();
            continue;
        }
        parts.push(String::from(part));
    }
    return parts;
}

/// What:
///     The path of one folder relative to another,
///     `.` when they are the same.
/// Why:
///     The package folder a job records is the caller's folder relative to the checkout top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relativeFolder = path.relative(checkoutTop, path.resolve(cwd));
/// relativeFolder === '' ? '.' : relativeFolder;
/// ```
fn relative_package_folder(
    cwd: &str,
    checkout_top: &str,
) -> String {
    let from = normalized_absolute(checkout_top);
    let to = normalized_absolute(cwd);
    let mut common: usize = 0;
    while common < from.len() && common < to.len() && from[common] == to[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from.len() {
        parts.push(String::from(".."));
    }
    for part in to.iter().skip(common) {
        parts.push(part.clone());
    }
    if parts.is_empty() {
        return String::from(".");
    }
    return parts.join("/");
}

/// What:
///     The last component of one path,
///     as `path.basename` answers it.
/// Why:
///     A checkout with no usable remote is named by its folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(checkoutTop);
/// ```
fn basename_of(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    return trimmed
        .rsplit('/')
        .next()
        .map_or_else(String::new, String::from);
}

/// What:
///     Derive the job identity of one run from its working folder,
///     command and Git answers.
/// Why:
///     The caller walks to the checkout top and reads Git,
///     and this function names the job without touching the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// jobOfRun({ commit, cwd, knownRemoteUrl, temporaryNames, words });
/// ```
pub fn job_of_run(
    cwd: &str,
    checkout_top: &str,
    words: &[&str],
    commit: Option<&str>,
    temporary_names: &[&str],
    known_remote_url: Option<&str>,
    git_remote_answer: Option<(i32, &str)>,
) -> RunJob {
    // The repository word: the known anonymous URL, else Git's configured remote made anonymous, else the folder name.
    let repository = match known_remote_url {
        Some(url) if !url.is_empty() => String::from(url),
        _none => match git_remote_answer {
            Some((0, stdout)) => match anonymous_remote_url_of(trim_javascript(stdout)) {
                Some(url) => url,
                None => basename_of(checkout_top),
            },
            _failed => basename_of(checkout_top),
        },
    };
    return RunJob {
        repository,
        package_folder: relative_package_folder(cwd, checkout_top),
        command: normalised_command(words, commit, temporary_names),
    };
}

/// What:
///     Stable file key of one job,
///     derived from its repository,
///     package folder and command.
/// Why:
///     Runs of one job read and write the same record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// jobKeyOf(job);
/// ```
pub fn job_key_of(job: &RunJob) -> String {
    // The JSON array the digest covers.
    let payload = serde_json::to_string(&[
        job.repository.as_str(),
        job.package_folder.as_str(),
        job.command.as_str(),
    ])
    .expect("an array of strings always serializes to JSON");
    // The digest bytes of the payload.
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    let digest = hasher.finalize();
    // The lowercase hexadecimal text of the digest.
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return hex[..JOB_HASH_HEX_LENGTH].to_owned();
}
