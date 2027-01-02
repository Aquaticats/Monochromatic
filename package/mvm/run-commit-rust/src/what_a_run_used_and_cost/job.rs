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
///     Length of the hexadecimal commit identity a record's job keeps.
/// Why:
///     The record file name is this many lowercase hexadecimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JOB_HASH_HEX_LENGTH = 16;
/// ```
const JOB_HASH_HEX_LENGTH: usize = 16;

/// What:
///     Shortest commit hash prefix treated as a commit named in a command.
/// Why:
///     A command may name the commit by its short seven-digit prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_COMMIT_PREFIX_LENGTH = 7;
/// ```
const SHORT_COMMIT_PREFIX_LENGTH: usize = 7;

/// What:
///     Longest commit hash prefix tried before only the full hash is replaced.
/// Why:
///     Git's abbreviations are read up to this length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_COMMIT_PREFIX_LENGTH = 12;
/// ```
const LONG_COMMIT_PREFIX_LENGTH: usize = 12;

/// What:
///     Digits in a full Git object hash,
///     both SHA-1 and SHA-256 forms.
/// Why:
///     A whole 40 to 64 digit lowercase hexadecimal run is replaced by the placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_COMMIT_HASH_MIN_LENGTH = 40;
/// ```
const FULL_COMMIT_HASH_MIN_LENGTH: usize = 40;

/// What:
///     Longest Git object hash spelling treated as a full commit hash.
/// Why:
///     Both SHA-1 and SHA-256 hashes are recognized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_COMMIT_HASH_MAX_LENGTH = 64;
/// ```
const FULL_COMMIT_HASH_MAX_LENGTH: usize = 64;

/// What:
///     Placeholder a normalized command carries where a commit hash stood.
/// Why:
///     Runs of the same command at different commits share one job key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_PLACEHOLDER = '<commit>';
/// ```
pub const COMMIT_PLACEHOLDER: &str = "<commit>";

/// What:
///     Placeholder a normalized command carries where a temporary machine name stood.
/// Why:
///     Runs of the same command on different machines share one job key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_PLACEHOLDER = '<machine>';
/// ```
pub const MACHINE_PLACEHOLDER: &str = "<machine>";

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
///     Whether one character is excluded beside a whole-token match.
/// Why:
///     The token boundaries in the TypeScript patterns exclude ASCII letters,
///     digits,
///     underscore and hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_-]/.test(character);
/// ```
fn is_token_boundary_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_' || character == '-';
}

/// What:
///     Whether one character is a JavaScript regular-expression word character.
/// Why:
///     `\b` in the generated machine-name pattern splits on these characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
fn is_word_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_';
}

/// What:
///     Replace every whole-token occurrence of one literal with a placeholder.
/// Why:
///     A commit prefix or machine name replaces only where no token character touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceToken({ placeholder, text, token });
/// ```
fn replace_token(
    text: &str,
    token: &str,
    placeholder: &str,
) -> String {
    if token.is_empty() {
        return String::from(text);
    }
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while let Some(offset) = text[search..].find(token) {
        // Start of this candidate occurrence.
        let start = search + offset;
        // End of this candidate occurrence.
        let end = start + token.len();
        // Whether the character before and after the occurrence are token boundaries.
        let before_ok = text[..start]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_token_boundary_character(character));
        let after_ok = text[end..]
            .chars()
            .next()
            .is_none_or(|character| return !is_token_boundary_character(character));
        if before_ok && after_ok {
            out.push_str(&text[cursor..start]);
            out.push_str(placeholder);
            cursor = end;
            search = end;
        } else {
            // Step one character forward so an overlapping match can still be found.
            let step = text[start..]
                .chars()
                .next()
                .map_or(1, |character| return character.len_utf8());
            search = start + step;
        }
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Replace every whole lowercase hexadecimal hash run of 40 to 64 digits.
/// Why:
///     A commit named in a command by its full hash shares no job key with another commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/(?<![A-Za-z0-9_-])[0-9a-f]{40,64}(?![A-Za-z0-9_-])/gu, '<commit>');
/// ```
fn replace_full_hashes(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while search < bytes.len() {
        let before_ok = text[..search]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_token_boundary_character(character));
        let byte = bytes[search];
        let is_hex = byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if before_ok && is_hex {
            // Length of the lowercase hexadecimal run starting here.
            let mut run_end = search;
            while run_end < bytes.len() {
                let run_byte = bytes[run_end];
                if run_byte.is_ascii_digit() || (b'a'..=b'f').contains(&run_byte) {
                    run_end += 1;
                } else {
                    break;
                }
            }
            let run_length = run_end - search;
            let after_ok = text[run_end..]
                .chars()
                .next()
                .is_none_or(|character| return !is_token_boundary_character(character));
            if (FULL_COMMIT_HASH_MIN_LENGTH..=FULL_COMMIT_HASH_MAX_LENGTH).contains(&run_length)
                && after_ok
            {
                out.push_str(&text[cursor..search]);
                out.push_str(COMMIT_PLACEHOLDER);
                cursor = run_end;
                search = run_end;
                continue;
            }
            search = run_end;
            continue;
        }
        // Step one character forward.
        let step = text[search..]
            .chars()
            .next()
            .map_or(1, |character| return character.len_utf8());
        search += step;
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Replace generated machine names such as `wt-deadbeef` and `mvm-wt-deadbeef`.
/// Why:
///     The TypeScript replaces the shape its generated machine names always have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/\b(?:mvm-)?(?:ephemeral|wt)-[0-9a-f]{8}\b/gu, '<machine>');
/// ```
fn replace_generated_machine_names(text: &str) -> String {
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while search < text.len() {
        let remainder = &text[search..];
        let before_ok = text[..search]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_word_character(character));
        // Length of the matched prefix up to the hyphen, when the word shape matches.
        let prefix_length: Option<usize> = if let Some(rest) = remainder.strip_prefix("mvm-") {
            if rest.starts_with("ephemeral") {
                Some(4 + "ephemeral".len())
            } else if rest.starts_with("wt") {
                Some(4 + 2)
            } else {
                None
            }
        } else if remainder.starts_with("ephemeral") {
            Some("ephemeral".len())
        } else if remainder.starts_with("wt") {
            Some(2)
        } else {
            None
        };
        if let Some(prefix) = prefix_length {
            if remainder.as_bytes().get(prefix) == Some(&b'-') {
                // Index just after the hyphen.
                let digits_start = prefix + 1;
                // The eight lowercase hexadecimal digits after the hyphen.
                let digits = remainder.get(digits_start..digits_start + 8);
                let digits_ok = digits.is_some_and(|digits_text| {
                    return digits_text.len() == 8
                        && digits_text.bytes().all(|byte| {
                            return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
                        });
                });
                let after_ok = remainder.get(digits_start + 8..).is_some_and(|after| {
                    return after
                        .chars()
                        .next()
                        .is_none_or(|character| return !is_word_character(character));
                });
                if digits_ok && after_ok && before_ok {
                    let end = search + digits_start + 8;
                    out.push_str(&text[cursor..search]);
                    out.push_str(MACHINE_PLACEHOLDER);
                    cursor = end;
                    search = end;
                    continue;
                }
            }
        }
        // Step one character forward.
        let step = remainder
            .chars()
            .next()
            .map_or(1, |character| return character.len_utf8());
        search += step;
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Remove commit hashes and temporary machine names from a command line.
/// Why:
///     Runs of the same command must share one record file whatever commits and machines they used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalisedCommand({ commit, temporaryNames, words });
/// ```
pub fn normalised_command(
    words: &[&str],
    commit: Option<&str>,
    temporary_names: &[&str],
) -> String {
    // Command words joined with single spaces before normalization.
    let mut text = words.join(" ");
    if let Some(commit_text) = commit {
        // Commit spellings the command may carry: the full hash and its short prefixes.
        let commit_length = commit_text.chars().count();
        if commit_length >= SHORT_COMMIT_PREFIX_LENGTH {
            let mut prefixes: Vec<String> = vec![String::from(commit_text)];
            let last = commit_length.min(LONG_COMMIT_PREFIX_LENGTH);
            for length in SHORT_COMMIT_PREFIX_LENGTH..=last {
                // The commit's first `length` characters.
                let prefix: String = commit_text.chars().take(length).collect();
                if !prefixes.contains(&prefix) {
                    prefixes.push(prefix);
                }
            }
            for prefix in prefixes.iter() {
                text = replace_token(&text, prefix.as_str(), COMMIT_PLACEHOLDER);
            }
        }
    }
    text = replace_full_hashes(&text);
    for name in temporary_names {
        text = replace_token(&text, name, MACHINE_PLACEHOLDER);
        // The name with mvm's prefix, which Beam names its machine with.
        let prefixed = format!("mvm-{name}");
        text = replace_token(&text, prefixed.as_str(), MACHINE_PLACEHOLDER);
    }
    text = replace_generated_machine_names(&text);
    return text;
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
        match host_port.find(']') {
            Some(close) => {
                let after = &host_port[close + 1..];
                let port_part = after.strip_prefix(':');
                (&host_port[..=close], port_part)
            }
            None => return None,
        }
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
        _other => match git_remote_answer {
            Some((0, stdout)) => match anonymous_remote_url_of(trim_javascript(stdout)) {
                Some(url) => url,
                None => basename_of(checkout_top),
            },
            _other => basename_of(checkout_top),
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
