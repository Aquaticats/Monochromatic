//! What:
//!     Waits until two reads an interval apart find a Google Cloud machine and its boot disk gone from the listings,
//!     builds today's sentence when the bound passes first,
//!     and checks whether a kept SSH connection socket stands for the machine.
//! Why:
//!     A destroy answers done only after Google Cloud's listings let the machine go,
//!     and a kept connection socket needs today's SSH client to end it,
//!     so that call is handed over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{wait-until-a-gcloud-machine-is-gone,kept-ssh-connection-socket}.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's poll override is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_GCLOUD_DESTROY_POLL_MS ?? '');
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The poll wait,
/// warnings and socket folder come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the thread sleep and span the wait between reads uses.
/// What:
///     `thread::sleep` stops this thread for a span of time and `Duration` names that span.
///     Their sibling `tokio::time::sleep` awaits inside an async task,
/// which this synchronous wait is not.
/// Why:
///     Today's wait reads the listings an interval apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(pollMs);
/// ```
use std::thread;
/// Import the span type.
use std::time::Duration;

/// Import the instance listing reader.
use crate::gcloud::gcloud_list_requests::read_instances;

/// Import the disk listing reader.
use crate::gcloud::gcloud_disk_reading::read_disks;

/// Import the read context of the listings.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the warning line formatter for unreadable records beside readable ones.
/// What:
///     `warning_line_for` formats today's logger warning line or nothing when warnings are suppressed.
///     Its sibling is `say_mvm_info_line_for`,
/// which writes info lines.
/// Why:
///     An incomplete instance listing prints its problems before its summary refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warningLine } from './gcloud-logger-warning.ts';
/// ```
use crate::reading_words_and_printing::warning_line_of_logger::warning_line_for;

/// Import the clock that reads the current moment.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the destroy's not-confirmed sentence builder.
use crate::gcloud::gcloud_destroy_text::destroy_not_confirmed;

/// Longest a destroy keeps reading the listing for a machine its delete was accepted for,
/// copied from `DESTROY_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/config.ts:586`.
pub(crate) const DESTROY_TIMEOUT_MS: u64 = 300_000;

/// Delay between two reads of the listing while a destroy waits,
/// copied from `DESTROY_POLL_MS` in `package/mvm/cli/src/backend/gcloud/config.ts:592`.
const DESTROY_POLL_MS: u64 = 1_000;

/// Environment variable overriding the delay between listing reads.
const DESTROY_POLL_ENV: &str = "MVM_GCLOUD_DESTROY_POLL_MS";

/// How many reads in a row must find the machine and its boot disk gone,
/// copied from `SETTLED_GONE_READS` in `package/mvm/cli/src/backend/gcloud/config.ts:607`.
pub(crate) const SETTLED_GONE_READS: u32 = 2;

/// Safe words naming an incomplete machine listing without any machine name,
/// copied from `INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE` in `package/mvm/cli/src/backend/gcloud/machine-presence.ts:63`.
const INCOMPLETE_UNAVAILABLE: &str = "every instance record in the selected zones";

/// Label marking a disk as a kept `run-commit` worktree template,
/// copied from `RUN_COMMIT_TEMPLATE_LABEL` in `package/mvm/cli/src/backend/gcloud/run-commit-disk-owner.ts:42`.
pub(crate) const RUN_COMMIT_TEMPLATE_LABEL: &str = "mvm-template";

/// Label key naming the run a disk or machine was made for,
/// copied from `RUN_COMMIT_RUN_LABEL` in `package/mvm/cli/src/backend/gcloud/run-commit-disk-owner.ts:30`.
pub(crate) const RUN_COMMIT_RUN_LABEL: &str = "mvm-run-commit";

/// Read the delay between listing reads from the environment as today's `gcloudDestroyPollMs` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyPollMs(): number { const configured = Math.trunc(Number(process.env.MVM_GCLOUD_DESTROY_POLL_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 1_000; }
/// ```
pub(crate) fn destroy_poll_ms(who: &WhoAsked) -> u64 {
    let raw: &str = who.environment_text(DESTROY_POLL_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw);
    let parsed: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse::<f64>().unwrap_or(f64::NAN)
    };
    let truncated: f64 = parsed.trunc();
    if truncated.is_finite() && truncated > 0.0 {
        return truncated as u64;
    }
    return DESTROY_POLL_MS;
}

/// What one read of the listings found.
/// What:
///     `GoneRead` says the machine and its boot disk are gone,
///     still present with a status to quote,
///     or a listing could not be read with its detail.
///     Its sibling is today's `GoneRead` union.
/// Why:
///     The wait counts only two gone reads in a row and quotes the last present or failed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GoneRead = { kind: 'gone' } | { kind: 'present'; status: string } | { kind: 'failed'; detail: string };
/// ```
enum GoneRead {
    /// The machine and its boot disk are absent from the listings.
    Gone,
    /// One of them is still listed,
    /// with the status the wait quotes.
    Present {
        /// State of the listed machine or boot disk to quote.
        status: String,
    },
    /// A listing could not be read,
    /// with its failure text.
    Failed {
        /// Failure text of the unreadable listing.
        detail: String,
    },
}

/// Read the instance and disk listings once.
/// What:
///     `fn read_gone(full_name, project, zones, base, warnings) -> GoneRead` reads both listings,
///     looks for the machine with mvm's label and its boot disk without the template label,
///     and turns any listing failure into a failed read.
///     Its sibling is today's `readGone`.
/// Why:
///     One poll costs one interval and counts a gone read only when both are absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readGone({ fullName, project, zones }): Promise<GoneRead> { ... }
/// ```
fn read_gone(
    who: &WhoAsked,
    full_name: &str,
    project: &str,
    zones: &[String],
    base: &GcloudReadContext,
    warnings: &mut Vec<String>,
) -> GoneRead {
    let machines_result = read_instances(who, project, zones, base);
    let disks_result = read_disks(who, project, zones, base);
    let machines = match machines_result {
        Ok(found) => found,
        Err(message) => {
            return GoneRead::Failed {
                detail: message,
            };
        }
    };
    let disks = match disks_result {
        Ok(found) => found,
        Err(message) => {
            return GoneRead::Failed {
                detail: message,
            };
        }
    };
    if !machines.problems.is_empty() {
        if machines.machines.is_empty() {
            return GoneRead::Failed {
                detail: machines.problems[0].clone(),
            };
        }
        for problem in &machines.problems {
            if let Some(line) = warning_line_for(who, "[mvm]", problem.as_str()) {
                warnings.push(line);
            }
        }
        return GoneRead::Failed {
            detail: format!(
                "VM listing incomplete. Could not read {INCOMPLETE_UNAVAILABLE}. Additional machines may exist. Retry the listing before relying on a name being free."
            ),
        };
    }
    let found_machine = machines.machines.iter().find(|machine| {
        return machine.full_name == full_name
            && machine.labels.get("mvm").map(String::as_str) == Some("true");
    });
    if let Some(machine) = found_machine {
        let status: String = if machine.status.is_empty() {
            String::from("listed")
        } else {
            machine.status.clone()
        };
        return GoneRead::Present {
            status,
        };
    }
    let boot_disk = disks.iter().find(|disk| {
        return disk.name == full_name && !disk.labels.contains_key(RUN_COMMIT_TEMPLATE_LABEL);
    });
    if let Some(disk) = boot_disk {
        let status: String = if disk.status.is_empty() {
            String::from("its boot disk is still listed")
        } else {
            format!("its boot disk is listed as {}", disk.status)
        };
        return GoneRead::Present {
            status,
        };
    }
    return GoneRead::Gone;
}

/// Wait until two reads in a row find the machine and its boot disk gone.
/// What:
///     `pub(crate) fn wait_until_gone(name, project, zones, base, warnings) -> Result<(), String>`
///     polls the listings an interval apart until two gone reads in a row or today's five-minute bound,
///     and answers today's not-confirmed sentence on timeout.
///     Its sibling is today's `waitUntilGcloudGone`.
/// Why:
///     The destroy returns and says the machine is destroyed only after this confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitUntilGcloudGone({ name, project, rl, zones }): Promise<void> { ... }
/// ```
pub(crate) fn wait_until_gone(
    who: &WhoAsked,
    name: &str,
    project: &str,
    zones: &[String],
    base: &GcloudReadContext,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let full_name: String = format!("mvm-{name}");
    let deadline: i64 = system_clock_ms() + i64::try_from(DESTROY_TIMEOUT_MS).unwrap_or(i64::MAX);
    let poll_ms: u64 = destroy_poll_ms(who);
    let mut gone_reads: u32 = 0;
    let mut last_status: String = String::new();
    let mut last_failure: String = String::new();
    while system_clock_ms() < deadline {
        let read: GoneRead = read_gone(who, full_name.as_str(), project, zones, base, warnings);
        match read {
            GoneRead::Failed {
                detail,
            } => {
                last_failure = detail;
                last_status = String::new();
                gone_reads = 0;
            }
            GoneRead::Present {
                status,
            } => {
                last_status = status;
                last_failure = String::new();
                gone_reads = 0;
            }
            GoneRead::Gone => {
                gone_reads += 1;
                last_failure = String::new();
                if gone_reads >= SETTLED_GONE_READS {
                    return Ok(());
                }
            }
        }
        thread::sleep(Duration::from_millis(poll_ms));
    }
    let reason: String = if !last_failure.is_empty() {
        format!("the listing could not be read ({last_failure})")
    } else if !last_status.is_empty() {
        format!("the listing still showed it as {last_status} after {DESTROY_TIMEOUT_MS}ms")
    } else {
        format!("the listing gave no confirming answer within {DESTROY_TIMEOUT_MS}ms")
    };
    return Err(destroy_not_confirmed(name, reason.as_str()));
}

/// Import the digest that makes the socket name's first part.
/// What:
///     `Sha256` is a stateful digest and `Digest` gives `new`,
/// `update` and `finalize`.
///     Their sibling is `sha1`,
/// which is weaker and not in this crate's dependencies.
/// Why:
///     Today's socket name begins with the first twelve hex digits of the machine name's SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// Import the filesystem call that reads the socket folder.
use std::fs;

/// Import the permission-bits reader of a folder's metadata on Unix.
/// What:
///     `MetadataExt::mode` answers a folder's Unix permission bits.
///     Its sibling `std::fs::PermissionsExt` sets bits rather than reading them.
/// Why:
///     Today's program uses the socket folder only when this account alone may enter it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const othersBits = found.mode & 0o077;
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Name of the folder under the runtime folder holding kept connection sockets,
/// copied from `GCLOUD_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:45`.
const GCLOUD_SOCKET_FOLDER_NAME: &str = "mvm-gcloud-ssh";

/// Longest path a Unix socket takes on Linux:
/// `sun_path` in `man 7 unix` holds 108 bytes with its NUL.
const SOCKET_PATH_MAX_BYTES: usize = 107;

/// Bytes OpenSSH adds to `ControlPath` while it makes the socket,
/// copied from `SOCKET_TEMPORARY_SUFFIX_BYTES` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:53`.
const SOCKET_TEMPORARY_SUFFIX_BYTES: usize = 17;

/// Hexadecimal characters of each half of a socket's name,
/// copied from `NAME_HASH_CHARACTERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:58`.
const NAME_HASH_CHARACTERS: usize = 12;

/// Permission bits of the group and of everybody else.
const OTHERS_MODE_BITS: u32 = 0o077;

/// Characters OpenSSH reads as something else inside `ControlPath`,
/// copied from `UNUSABLE_PATH_CHARACTERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-socket.ts:66`.
const UNUSABLE_PATH_CHARACTERS: [char; 7] = ['%', ' ', '\t', '\n', '"', '\'', '\\'];

/// First characters of the SHA-256 of one text in lowercase hexadecimal.
/// What:
///     `fn short_hash(text) -> String` computes the digest and keeps its first twelve hex digits.
///     Its sibling is the socket prefix that appends a hyphen.
/// Why:
///     Today's socket name begins with this part for a machine's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortHash(text: string): string { return createHash('sha256').update(text).digest('hex').slice(0, 12); }
/// ```
fn short_hash(text: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(text.as_bytes());
    let bytes = digest.finalize();
    let mut hex: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return hex.chars().take(NAME_HASH_CHARACTERS).collect();
}

/// Whether no kept connection socket of one machine stands.
/// What:
///     `pub(crate) fn no_kept_connection_for(name) -> Option<bool>` reads the socket folder,
///     answers `Some(true)` when no entry begins with the machine's hash prefix,
///     and nothing when the folder or its entries cannot be read as today's program reads them.
///     Its sibling is today's `endConnectionsOf`.
/// Why:
///     A standing socket needs an SSH client to end it,
/// which today's program runs and this one hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endConnectionsOf(name: string): Promise<void> { const folder = await gcloudSocketFolder(); if (folder === NO_SOCKET_FOLDER) return; const prefix = gcloudSocketNamePrefix(name); for (const entry of await readdir(folder)) if (entry.startsWith(prefix)) await endKeptConnection({ socket: join(folder, entry), operation: 'exit' }); }
/// ```
pub(crate) fn no_kept_connection_for(
    who: &WhoAsked,
    name: &str,
) -> Option<bool> {
    let runtime: &str = match who.environment_text("XDG_RUNTIME_DIR") {
        Some(value) => value,
        None => return Some(true),
    };
    let runtime_path: &Path = Path::new(runtime);
    if !runtime_path.is_absolute() {
        return Some(true);
    }
    // What: the folder today's program keeps its connection sockets in.
    // Why:  only sockets in this folder belong to kept connections.
    let folder: PathBuf = runtime_path.join(GCLOUD_SOCKET_FOLDER_NAME);
    // What: the longest socket path OpenSSH would bind in this folder.
    // Why:  a path over the socket limit makes today's program warn and keep no connection.
    let sample_name: String = format!(
        "{}-{}",
        "0".repeat(NAME_HASH_CHARACTERS),
        "0".repeat(NAME_HASH_CHARACTERS)
    );
    let longest: usize = folder.join(sample_name).as_os_str().len() + SOCKET_TEMPORARY_SUFFIX_BYTES;
    let folder_text: String = folder.to_string_lossy().into_owned();
    let unusable_text: bool = UNUSABLE_PATH_CHARACTERS
        .iter()
        .any(|character| return folder_text.contains(*character));
    if longest > SOCKET_PATH_MAX_BYTES || unusable_text {
        return None;
    }
    let metadata = match fs::metadata(folder.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(true),
        Err(_) => return None,
    };
    if !metadata.is_dir() {
        return None;
    }
    #[cfg(unix)]
    {
        if (metadata.mode() & OTHERS_MODE_BITS) != 0 {
            return None;
        }
    }
    let entries = match fs::read_dir(folder.as_path()) {
        Ok(found) => found,
        Err(_) => return None,
    };
    let prefix: String = format!("{}-", short_hash(name));
    for entry in entries {
        let Ok(item) = entry else {
            return None;
        };
        let file_name: String = item.file_name().to_string_lossy().into_owned();
        if file_name.starts_with(prefix.as_str()) {
            return Some(false);
        }
    }
    return Some(true);
}
