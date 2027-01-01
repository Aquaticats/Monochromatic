//! What:
//!     Reads the hosts file that names the computers `mvm` reaches over SSH,
//!     parses JSON with comments,
//!     checks every entry,
//!     and picks the hosts one backend call asks.
//! Why:
//!     Host backends choose their computer from this file before any host is asked,
//!     and a missing or damaged file keeps today's sentence without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/config.ts
//! ```

/// Import the environment reader for the hosts-file override and home folder.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     `MVM_HOSTS_FILE` and `HOME` name the file and the fallback folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem reader for the hosts file.
/// What:
///     `std::fs::read` reads every byte of a file.
///     Its sibling `read_to_string` refuses bytes that are not UTF-8.
/// Why:
///     Node decodes the file with replacement characters rather than failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.promises.readFile(path, 'utf8').
/// ```
use std::fs;

/// Import the error kind that tells a missing file from another read failure.
/// What:
///     `ErrorKind::NotFound` is the operating system's name for a missing path.
///     Its sibling `ErrorKind::PermissionDenied` names a path that may not be read.
/// Why:
///     A missing file gets the example sentence and another failure gets the unreadable sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The hosts file path is joined from the home folder and its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's override and host text are trimmed with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type the hosts file parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse unknown fields and report its own wording.
/// Why:
///     Today's parser checks each field by hand and names the file and entry in its errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// The three backends that make machines on a host computer,
/// copied from `HOST_BACKEND_KINDS` in `package/mvm/cli/src/backend/host-backend-kind.ts:12`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_BACKEND_KINDS = ['hyper-v', 'utm', 'windows-sandbox'] as const;
/// ```
const HOST_BACKEND_KINDS: [&str; 3] = ["hyper-v", "utm", "windows-sandbox"];

/// Environment variable naming a hosts file other than the account's own,
/// copied from `HOSTS_FILE_ENV` in `package/mvm/cli/src/backend/hosts/config.ts:33`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTS_FILE_ENV = 'MVM_HOSTS_FILE';
/// ```
const HOSTS_FILE_ENV: &str = "MVM_HOSTS_FILE";

/// Example content shown when the hosts file is missing,
/// copied from `HOSTS_FILE_EXAMPLE` in `package/mvm/cli/src/backend/hosts/config.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTS_FILE_EXAMPLE = `{\n  "hosts": {\n    "<ssh-alias>": { "backends": ["hyper-v", "windows-sandbox"] }\n  }\n}`;
/// ```
const HOSTS_FILE_EXAMPLE: &str = "{\n  \"hosts\": {\n    \"<ssh-alias>\": { \"backends\": [\"hyper-v\", \"windows-sandbox\"] }\n  }\n}";

/// One host entry read from the hosts file.
/// What:
///     `HostEntry` holds the SSH alias and the backends it offers.
///     Its sibling is today's TypeScript `HostEntry`.
/// Why:
///     Backend selection needs both the alias to reach and which backends may ask it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostEntry = { alias: string; backends: string[] };
/// ```
#[derive(Clone)]
pub(crate) struct HostEntry {
    /// SSH alias as the hosts file spells it.
    pub(crate) alias: String,
    /// Backends this host may be used for,
    /// in file order without repeats.
    pub(crate) backends: Vec<String>,
}

/// What reading the hosts file and selecting hosts came to.
/// What:
///     `Ready` carries the selected hosts,
///     `Refusal` carries today's failure sentence,
///     and `HandOver` asks for today's program because the file is damaged in a way this reader does not word.
///     Its sibling is today's thrown errors and host list.
/// Why:
///     A refusal prints under `mvm: ` with status one,
/// while a hand-over starts Node unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostsSelection = { kind: 'ready'; hosts: HostEntry[] } | { kind: 'refusal'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum HostsSelection {
    /// The hosts to ask,
    /// in file order.
    Ready {
        /// Selected host entries.
        hosts: Vec<HostEntry>,
    },
    /// Today's failure sentence without the `mvm: ` prefix.
    Refusal {
        /// Failure sentence.
        message: String,
    },
    /// This program does not word this damaged file itself.
    HandOver,
}

/// Remove JSON comments while keeping strings intact.
/// What:
///     `fn without_comments(text: &str) -> String` copies the file text and drops `//` and `/* */` comments outside strings.
///     Its sibling is JavaScript's JSONC comment stripper.
/// Why:
///     Today's hosts file is JSON with comments,
/// which strict JSON parsing refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutComments(text) { let out = ''; let inString = false; let escaped = false; ... }
/// ```
fn without_comments(text: &str) -> String {
    // What: characters of the output collected in order.
    // Why:  each kept character is appended once.
    let mut out: String = String::new();
    // What: the file's characters collected once for indexed lookahead.
    // Why:  comments need the next character and a closing pair.
    let characters: Vec<char> = text.chars().collect();
    // What: the scan cursor over the characters.
    // Why:  every branch moves it forward.
    let mut index: usize = 0;
    // What: whether the cursor is inside a quoted string.
    // Why:  comment markers inside strings stay text.
    let mut in_string: bool = false;
    // What: whether the previous string character was a backslash.
    // Why:  an escaped quote does not end the string.
    let mut escaped: bool = false;
    while index < characters.len() {
        // What: the character at the cursor.
        // Why:  every branch decides what to keep or skip.
        let character: char = characters[index];
        // What: the next character, or NUL at the end.
        // Why:  comment openers are two characters.
        let next: char = if index + 1 < characters.len() {
            characters[index + 1]
        } else {
            '\0'
        };
        if in_string {
            out.push(character);
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if character == '"' {
            in_string = true;
            out.push(character);
            index += 1;
            continue;
        }
        if character == '/' && next == '/' {
            while index < characters.len() && characters[index] != '\n' {
                index += 1;
            }
            out.push('\n');
            continue;
        }
        if character == '/' && next == '*' {
            index += 2;
            while index < characters.len()
                && !(characters[index] == '*'
                    && index + 1 < characters.len()
                    && characters[index + 1] == '/')
            {
                if characters[index] == '\n' {
                    out.push('\n');
                }
                index += 1;
            }
            index += 1;
            continue;
        }
        out.push(character);
        index += 1;
    }
    return out;
}

/// Whether a host alias is usable in the hosts file.
/// What:
///     `fn is_valid_host_alias(alias: &str) -> bool` requires a non-empty alias of ASCII letters,
/// digits,
/// dot,
/// underscore and hyphen with no leading hyphen.
///     Its sibling is today's `isValidHostAlias`.
/// Why:
///     `ssh` would read a leading dash as an option and other punctuation breaks the alias rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isValidHostAlias(alias) { return alias !== '' && !alias.startsWith('-') && /^[A-Za-z0-9._-]+$/.test(alias); }
/// ```
fn is_valid_host_alias(alias: &str) -> bool {
    if alias.is_empty() || alias.starts_with('-') {
        return false;
    }
    for character in alias.chars() {
        let allowed: bool = character.is_ascii_alphanumeric()
            || character == '.'
            || character == '_'
            || character == '-';
        if !allowed {
            return false;
        }
    }
    return true;
}

/// Whether a word names a host backend kind.
/// What:
///     `fn is_host_backend_kind(word: &str) -> bool` checks membership in the three kinds.
///     Its sibling is today's `isHostBackendKind`.
/// Why:
///     An unknown backend in the hosts file gets today's refusal naming all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHostBackendKind = (word) => HOST_BACKEND_KINDS.includes(word);
/// ```
fn is_host_backend_kind(word: &str) -> bool {
    return HOST_BACKEND_KINDS.contains(&word);
}

/// Read one host entry's backends from its parsed value.
/// What:
///     `fn backends_of(alias: &str, value: &Value) -> Result<Vec<String>, HostsSelection>` checks the object and backend list,
///     removes repeats and words today's errors.
///     Its sibling is today's `hostEntryOf`.
/// Why:
///     A damaged entry is refused with the alias it names before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostEntryOf({ alias, value }) { ... }
/// ```
fn backends_of(
    alias: &str,
    value: &Value,
) -> Result<Vec<String>, HostsSelection> {
    let Some(object) = value.as_object() else {
        return Err(HostsSelection::Refusal {
            message: format!(
                "host {alias} in the hosts file must be an object with a backends list"
            ),
        });
    };
    let Some(list) = object.get("backends").and_then(Value::as_array) else {
        return Err(HostsSelection::Refusal {
            message: format!("host {alias} in the hosts file names no backends list"),
        });
    };
    // What: the backends collected so far in file order.
    // Why:  repeats are dropped while order stays as written.
    let mut backends: Vec<String> = Vec::new();
    for entry in list {
        let Some(word) = entry.as_str() else {
            return Err(HostsSelection::HandOver);
        };
        if !is_host_backend_kind(word) {
            return Err(HostsSelection::Refusal {
                message: format!(
                    "host {alias} in the hosts file names an unknown backend {word}; the host backends are {}",
                    HOST_BACKEND_KINDS.join(", ")
                ),
            });
        }
        if !backends.iter().any(|held| return held == word) {
            backends.push(word.to_owned());
        }
    }
    if backends.is_empty() {
        return Err(HostsSelection::Refusal {
            message: format!("host {alias} in the hosts file names no backend it may be used for"),
        });
    }
    return Ok(backends);
}

/// Order host aliases as today's `localeCompare` orders small ASCII aliases.
/// What:
///     `fn compare_host_aliases(left: &str, right: &str) -> std::cmp::Ordering` compares lower-case letters first and puts lower case before upper case on a tie.
///     Its sibling is `localeCompare` in today's parser.
/// Why:
///     Error messages and multi-host ordering follow the file's sorted alias order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byAlias = (left, right) => left.alias.localeCompare(right.alias);
/// ```
fn compare_host_aliases(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    // What: the lower-cased forms compared first.
    // Why:  locale collation compares letters without regard to case first.
    let lower_left: String = left.to_lowercase();
    let lower_right: String = right.to_lowercase();
    match lower_left.cmp(&lower_right) {
        std::cmp::Ordering::Equal => {
            // What: the original spellings, lower case sorted before upper case.
            // Why:  today's collation puts a lower-case letter of the same value first.
            for (left_char, right_char) in left.chars().zip(right.chars()) {
                if left_char == right_char {
                    continue;
                }
                let left_lower: bool = left_char.is_ascii_lowercase();
                let right_lower: bool = right_char.is_ascii_lowercase();
                if left_lower && right_char.is_ascii_uppercase() {
                    return std::cmp::Ordering::Less;
                }
                if right_lower && left_char.is_ascii_uppercase() {
                    return std::cmp::Ordering::Greater;
                }
                return left_char.cmp(&right_char);
            }
            return left.len().cmp(&right.len());
        }
        other => return other,
    }
}

/// Parse the hosts file's text into sorted entries.
/// What:
///     `fn parse_hosts_file(text: &str) -> Result<Vec<HostEntry>, HostsSelection>` strips comments,
///     parses JSON and checks the top-level object and every entry.
///     Its sibling is today's `parseHostsFile`.
/// Why:
///     Every backend reads the same file and needs the same checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHostsFile(text) { ... }
/// ```
fn parse_hosts_file(text: &str) -> Result<Vec<HostEntry>, HostsSelection> {
    let stripped: String = without_comments(text);
    let Ok(parsed) = serde_json::from_str::<Value>(stripped.as_str()) else {
        return Err(HostsSelection::HandOver);
    };
    let Some(root) = parsed.as_object() else {
        return Err(HostsSelection::Refusal {
            message: String::from("the hosts file must be an object with a hosts field"),
        });
    };
    let Some(hosts_value) = root.get("hosts") else {
        return Err(HostsSelection::Refusal {
            message: String::from(
                "the hosts file must hold a hosts object mapping each SSH alias to its backends",
            ),
        });
    };
    let Some(hosts_object) = hosts_value.as_object() else {
        return Err(HostsSelection::Refusal {
            message: String::from(
                "the hosts file must hold a hosts object mapping each SSH alias to its backends",
            ),
        });
    };
    // What: entries read so far.
    // Why:  each key and value of the hosts object becomes one checked entry.
    let mut entries: Vec<HostEntry> = Vec::with_capacity(hosts_object.len());
    for (alias, value) in hosts_object.iter() {
        if !is_valid_host_alias(alias) {
            return Err(HostsSelection::Refusal {
                message: format!(
                    "the hosts file names \"{alias}\", which is not an SSH alias: use letters, digits, dots, underscores and hyphens, without a leading hyphen"
                ),
            });
        }
        let backends: Vec<String> = backends_of(alias.as_str(), value)?;
        entries.push(HostEntry {
            alias: alias.to_owned(),
            backends,
        });
    }
    entries.sort_by(|left, right| {
        return compare_host_aliases(left.alias.as_str(), right.alias.as_str());
    });
    return Ok(entries);
}

/// Where the hosts file stands.
/// What:
///     `fn hosts_file_path() -> Option<PathBuf>` answers the resolved `MVM_HOSTS_FILE` when set,
///     else `<HOME>/.config/mvm/hosts.jsonc`.
///     Its sibling is today's `hostsFilePath`.
/// Why:
///     Tests and throwaway homes move the file with one environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostsFilePath() { const override = (process.env.MVM_HOSTS_FILE ?? '').trim(); return override === '' ? join(homedir(), '.config/mvm/hosts.jsonc') : resolve(override); }
/// ```
fn hosts_file_path() -> Option<PathBuf> {
    let override_text: String = env::var(HOSTS_FILE_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(override_text.as_str());
    if !trimmed.is_empty() {
        return std::path::absolute(Path::new(trimmed)).ok();
    }
    let home: String = env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    return Some(
        Path::new(home.as_str())
            .join(".config")
            .join("mvm")
            .join("hosts.jsonc"),
    );
}

/// Read and parse the hosts file.
/// What:
///     `fn read_hosts_file() -> Result<Vec<HostEntry>, HostsSelection>` gives a missing file today's example sentence and another read failure today's unreadable sentence.
///     Its sibling is today's `readHostsFile`.
/// Why:
///     Both sentences name the path and are printed before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHostsFile() { ... }
/// ```
fn read_hosts_file() -> Result<Vec<HostEntry>, HostsSelection> {
    let Some(path) = hosts_file_path() else {
        return Err(HostsSelection::HandOver);
    };
    let path_text: String = path.to_string_lossy().into_owned();
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(HostsSelection::Refusal {
                    message: format!(
                        "no hosts file at {path_text}: write it naming your SSH aliases and the backends each may be used for, for example:\n{HOSTS_FILE_EXAMPLE}"
                    ),
                });
            }
            return Err(HostsSelection::Refusal {
                message: format!("the hosts file at {path_text} could not be read"),
            });
        }
    };
    return parse_hosts_file(String::from_utf8_lossy(bytes.as_slice()).as_ref());
}

/// Pick the hosts one backend call asks.
/// What:
///     `pub(crate) fn select_hosts(backend: &str, host: Option<&str>) -> HostsSelection` answers the named host,
///     or every host offering the backend when none was named,
///     with today's refusals for unknown aliases and missing offerings.
///     Its sibling is today's `hostsForBackend` with `askAll: true`.
/// Why:
///     A listing asks every host the file names for its backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostsForBackend({ askAll: true, backend, host }) { ... }
/// ```
pub(crate) fn select_hosts(
    backend: &str,
    host: Option<&str>,
) -> HostsSelection {
    let hosts: Vec<HostEntry> = match read_hosts_file() {
        Ok(entries) => entries,
        Err(outcome) => return outcome,
    };
    if let Some(named) = host {
        let Some(entry) = hosts.iter().find(|item| return item.alias == named) else {
            let names: String = if hosts.is_empty() {
                String::from("no host")
            } else {
                hosts
                    .iter()
                    .map(|item| return item.alias.as_str())
                    .collect::<Vec<&str>>()
                    .join(", ")
            };
            return HostsSelection::Refusal {
                message: format!("the hosts file names no host \"{named}\"; it names: {names}"),
            };
        };
        if !entry.backends.iter().any(|item| return item == backend) {
            return HostsSelection::Refusal {
                message: format!(
                    "host {named} does not offer the {backend} backend; it offers: {}",
                    entry.backends.join(", ")
                ),
            };
        }
        return HostsSelection::Ready {
            hosts: vec![entry.clone()],
        };
    }
    // What: every host offering the backend in sorted alias order.
    // Why:  a listing asks all those hosts.
    let offering: Vec<HostEntry> = hosts
        .into_iter()
        .filter(|entry| return entry.backends.iter().any(|item| return item == backend))
        .collect();
    if offering.is_empty() {
        return HostsSelection::Refusal {
            message: format!("no host in the hosts file offers the {backend} backend"),
        };
    }
    return HostsSelection::Ready {
        hosts: offering,
    };
}
