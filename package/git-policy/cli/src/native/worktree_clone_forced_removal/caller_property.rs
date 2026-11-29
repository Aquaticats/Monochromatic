//! What:
//!  The two clone-local properties a forced removal writes before its intent,
//!  what each value says,
//!  and how a reader checks one.
//! Why:
//!  The handler proves the wrapper that asked is alive and is the process the
//!  property names,
//!  so the request carries the wrapper's number,
//!  start time,
//!  recorded parent and parent's start time,
//!  the boot,
//!  and the intent's own nonce
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The caller and its protected set",
//!  and V3).
//!  The force property carries the same nonce and nothing else,
//!  and the design fixes the order:
//!  "the caller property,
//!  the force property and then the intent,
//!  all with one nonce",
//!  so a matching nonce proves the three belong to one request.
//!  The byte length is bounded before any field is split,
//!  because a value of another account's choosing would otherwise decide how
//!  long one split runs.
//!  The writer this round built is the detached child of a two-force removal
//!  (`the_detached_child.rs`),
//!  which reads its own number and start time from the kernel and records the command it was
//!  forked from as its parent,
//!  so "the command that asked" in the paragraph above is that child once the removal detaches:
//!  it writes the request and it runs until the act's last step.
//!  The child reads the identity before anything else acts,
//!  because a property that named a process which has gone proves nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const value = callerPropertyValue({ nonce, pid, started, parent, parentStarted, boot });
//! const identity = parseCallerProperty(value);
//! ```

use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_mount_protocol::clone_mount_property_names::{
    FIELD_SEPARATOR,
    NONCE_HEX_DIGITS,
    VALUE_VERSION,
};
use crate::worktree_clone_mount_protocol::request_nonce::{
    NonceRefusal,
    RequestNonce,
};
use crate::worktree_clone_unmount::staging_calls::BOOT_ID_PATH;

/// The longest caller value the grammar admits,
/// in bytes:
/// `v1:`,
/// the nonce,
/// a ten-digit number each for the four numbers,
/// and the boot id's 36 bytes.
pub const MAXIMUM_CALLER_PROPERTY_BYTES: usize = VALUE_VERSION.len()
    + 1
    + NONCE_HEX_DIGITS
    + (1 + 10)
    + (1 + 20)
    + (1 + 10)
    + (1 + 20)
    + (1 + 36);

/// The longest force value the grammar admits,
/// in bytes:
/// `v1:` and the nonce.
pub const MAXIMUM_FORCE_PROPERTY_BYTES: usize = VALUE_VERSION.len() + 1 + NONCE_HEX_DIGITS;

/// How many bytes the kernel's boot id occupies,
/// as `/proc/sys/kernel/random/boot_id` prints it:
/// eight,
/// four,
/// four,
/// four and twelve hexadecimal digits with four dashes.
pub const BOOT_ID_BYTES: usize = 36;

/// What:
///  Why a caller property is not one this arm can prove.
/// Why:
///  Each cause is separate because the report names what it could not read,
///  and a malformed value "sets nothing":
///  the handler declines the force word
///  rather than reading a field it could not parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallerPropertyRefusal = { kind: 'too-long' | 'version' | 'fields' | 'number' | 'nonce' | 'boot'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallerPropertyRefusal {
    /// The value is longer than the grammar admits,
    /// so it was not split at all.
    TooLong {
        /// How many bytes the value holds.
        found: usize,
    },
    /// The value does not begin with the version word this grammar writes.
    Version {
        /// The first field,
        /// cut to the version word's own length.
        found: String,
    },
    /// The value holds another number of fields than the grammar writes.
    Fields {
        /// How many fields were found.
        found: usize,
    },
    /// A field that must be a decimal number is not one.
    Number {
        /// The field's own name,
        /// as the design's value spells it.
        field: &'static str,
    },
    /// The nonce field is not 32 lowercase hexadecimal digits.
    Nonce(NonceRefusal),
    /// The boot field is not the kernel's boot id.
    Boot,
}

/// What:
///  Who asked for a forced removal,
///  proved by the handler against the live process.
/// Why:
///  The wrapper is the `git` binary here,
///  so the command the person or the harness ran is that process,
///  and these seven values are what prove it still is
///  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
///  F27).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallerIdentity = { nonce; pid; started; parent; parentStarted; boot };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallerIdentity {
    /// The intent's nonce,
    /// which the force property and the intent carry too.
    pub nonce: RequestNonce,
    /// The wrapper's process number.
    pub pid: i32,
    /// The wrapper's start time,
    /// which proves at the next read that the number still names it.
    pub started: u64,
    /// The parent the kernel recorded for the wrapper when the value was written.
    pub parent: i32,
    /// That parent's start time.
    pub parent_started: u64,
    /// The boot the writing ran in.
    pub boot: String,
}

/// What:
///  The caller property's value for one identity.
/// Why:
///  The handler proves the wrapper's number,
///  start time and recorded parent before it walks the chain,
///  so the value carries the parent's identity as well as the wrapper's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${version}:${nonce}:${pid}:${started}:${parent}:${parentStarted}:${boot}`
/// ```
pub fn caller_property_value(identity: &CallerIdentity) -> String {
    return format!(
        "{VALUE_VERSION}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}",
        identity.nonce.as_str(),
        identity.pid,
        identity.started,
        identity.parent,
        identity.parent_started,
        identity.boot
    );
}

/// What:
///  The force property's value for one request.
/// Why:
///  The word carries the nonce and nothing else,
///  so a handler that finds the three values agreeing knows they are one
///  request's,
///  and a value without the caller property proves nothing about who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${version}:${nonce}`
/// ```
pub fn force_property_value(nonce: &RequestNonce) -> String {
    return format!("{VALUE_VERSION}{FIELD_SEPARATOR}{}", nonce.as_str());
}

/// What:
///  Read one caller property value.
/// Why:
///  A value that is too long is refused before it is split,
///  a malformed one sets nothing,
///  and every refusal names the field it could not read,
///  so a stale or damaged property declines the force word instead of acting
///  on half a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = parseCallerProperty(text); // throws a refusal
/// ```
pub fn parse_caller_property(text: &str) -> Result<CallerIdentity, CallerPropertyRefusal> {
    if text.len() > MAXIMUM_CALLER_PROPERTY_BYTES {
        return Err(CallerPropertyRefusal::TooLong {
            found: text.len(),
        });
    }
    let fields: Vec<&str> = text.split(FIELD_SEPARATOR).collect();
    if fields.first() != Some(&VALUE_VERSION) {
        return Err(CallerPropertyRefusal::Version {
            found: String::from(fields.first().copied().unwrap_or("")),
        });
    }
    if fields.len() != 7 {
        return Err(CallerPropertyRefusal::Fields {
            found: fields.len(),
        });
    }
    let nonce: RequestNonce =
        RequestNonce::parse(fields[1]).map_err(CallerPropertyRefusal::Nonce)?;
    let pid: i32 = fields[2].parse().map_err(|_error| {
        return CallerPropertyRefusal::Number {
            field: "pid",
        };
    })?;
    let started: u64 = fields[3].parse().map_err(|_error| {
        return CallerPropertyRefusal::Number {
            field: "starttime",
        };
    })?;
    let parent: i32 = fields[4].parse().map_err(|_error| {
        return CallerPropertyRefusal::Number {
            field: "parent-pid",
        };
    })?;
    let parent_started: u64 = fields[5].parse().map_err(|_error| {
        return CallerPropertyRefusal::Number {
            field: "parent-starttime",
        };
    })?;
    let boot: String = String::from(fields[6]);
    if !is_boot_id(boot.as_str()) {
        return Err(CallerPropertyRefusal::Boot);
    }
    return Ok(CallerIdentity {
        nonce,
        pid,
        started,
        parent,
        parent_started,
        boot,
    });
}

/// What:
///  Why a force value is not one this arm can prove.
/// Why:
///  The word is two fields and its only possible faults are a wrong version and
///  a nonce that is not the grammar's,
///  which are kept apart so a report says which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForceWordRefusal = { kind: 'version' } | { kind: 'nonce'; why };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForceWordRefusal {
    /// The value is longer than the grammar admits.
    TooLong {
        /// How many bytes the value holds.
        found: usize,
    },
    /// The value does not begin with the version word.
    Version {
        /// The first field.
        found: String,
    },
    /// The value holds another number of fields than the grammar writes.
    Fields {
        /// How many fields were found.
        found: usize,
    },
    /// The nonce field is not 32 lowercase hexadecimal digits.
    Nonce(NonceRefusal),
}

/// What:
///  Read one force property value and answer the nonce it carries.
/// Why:
///  The nonce is what the caller property and the intent must carry too,
///  so a handler compares three values rather than trusting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonce = parseForceProperty(text);
/// ```
pub fn parse_force_property(text: &str) -> Result<RequestNonce, ForceWordRefusal> {
    if text.len() > MAXIMUM_FORCE_PROPERTY_BYTES {
        return Err(ForceWordRefusal::TooLong {
            found: text.len(),
        });
    }
    let fields: Vec<&str> = text.split(FIELD_SEPARATOR).collect();
    if fields.first() != Some(&VALUE_VERSION) {
        return Err(ForceWordRefusal::Version {
            found: String::from(fields.first().copied().unwrap_or("")),
        });
    }
    if fields.len() != 2 {
        return Err(ForceWordRefusal::Fields {
            found: fields.len(),
        });
    }
    return RequestNonce::parse(fields[1]).map_err(ForceWordRefusal::Nonce);
}

/// What:
///  Whether a text is the kernel's boot id.
/// Why:
///  The value carries the boot so a handler on another boot declines a request
///  whose numbers mean other processes there;
///  a text of the wrong shape is not the kernel's answer and proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(text)
/// ```
pub fn is_boot_id(text: &str) -> bool {
    if text.len() != BOOT_ID_BYTES {
        return false;
    }
    let dashes: [usize; 4] = [8, 13, 18, 23];
    for (index, byte) in text.bytes().enumerate() {
        let dashed: bool = dashes.contains(&index);
        if dashed {
            if byte != b'-' {
                return false;
            }
            continue;
        }
        let hexadecimal: bool = byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if !hexadecimal {
            return false;
        }
    }
    return true;
}

/// What:
///  Why the identity of the process that writes the request could not be read.
/// Why:
///  A property that named a process the kernel does not answer for proves nothing,
///  and a writer that guessed would hand the handler a number that may name another process
///  by the time it is read,
///  so each of the four reads below answers this rather than a made-up value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnIdentityRefusal = { kind: 'gone' | 'blind' | 'parent-gone' | 'boot'; pid; errno? };
/// ```
#[allow(
    dead_code,
    reason = "the child that reads its own identity is the detach's, and no release call reaches the detach yet"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum OwnIdentityRefusal {
    /// The process the request would name has gone.
    Gone {
        /// The number that was read.
        pid: i32,
    },
    /// The record of the process the request would name could not be read.
    Blind {
        /// The number that was read.
        pid: i32,
        /// The errno the read answered.
        errno: i32,
    },
    /// The record of the process that recorded this one as its parent could not be read,
    /// so the parent's start time is unknown.
    ParentGone {
        /// The number the parent field names.
        pid: i32,
    },
    /// The boot the writing ran in could not be read.
    Boot {
        /// The path that was read.
        path: &'static str,
        /// What the read answered.
        said: String,
    },
}

impl std::fmt::Display for OwnIdentityRefusal {
    /// One sentence naming the number or the path and what the read found.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            OwnIdentityRefusal::Gone {
                pid,
            } => write!(
                formatter,
                "the process {pid} the request would name has gone, so no request names a live writer"
            ),
            OwnIdentityRefusal::Blind {
                pid,
                errno,
            } => write!(
                formatter,
                "the record of the process {pid} the request would name could not be read (errno {errno})"
            ),
            OwnIdentityRefusal::ParentGone {
                pid,
            } => write!(
                formatter,
                "the record of the parent {pid} could not be read, so the parent's start time is unknown"
            ),
            OwnIdentityRefusal::Boot {
                path,
                said,
            } => write!(
                formatter,
                "the boot identifier at {path} could not be read: {said}"
            ),
        };
    }
}

/// What:
///  The boot this machine is in,
///  as the kernel's own file spells it.
/// Why:
///  The caller property carries the boot so a handler on another boot declines the numbers it
///  reads,
///  and the child that writes the property is the one process that must read it after the
///  parent is gone.
///
/// # Errors
/// The kernel's file could not be read.
#[allow(
    dead_code,
    reason = "the child that reads the boot it writes the property in is the detach's, and no release call reaches the detach yet"
)]
pub(crate) fn the_boots_own_identifier() -> Result<String, OwnIdentityRefusal> {
    return crate::plain_file::read_plain_text(std::path::Path::new(BOOT_ID_PATH))
        .map(|text| return text.trim().to_string())
        .map_err(|error| {
            return OwnIdentityRefusal::Boot {
                path: BOOT_ID_PATH,
                said: error.to_string(),
            };
        });
}

/// What:
///  The identity of one process,
///  read from the kernel now:
///  its number,
///  its start time,
///  its recorded parent and that parent's
///  start time.
/// Why:
///  The project's fifth answer makes the process that writes the request the requester of record,
///  and after the detach that process is the child,
///  not the command,
///  so the identity is read rather than taken from the command that started the process.
///  The parent's start time is read while the parent still answers,
///  which is why a caller reads this before it forks:
///  a request whose parent has gone proves nothing about who asked.
///
/// # Errors
/// The process has gone,
/// its record or its parent's could not be read,
/// or the boot identifier could not be read.
#[allow(
    dead_code,
    reason = "the child that records itself as the requester is the detach's, and no release call reaches the detach yet"
)]
pub(crate) fn the_requester_of_this_process(
    nonce: RequestNonce,
    proc_root: &std::path::Path,
    number: i32,
) -> Result<CallerIdentity, OwnIdentityRefusal> {
    let record: ProcessRecord = match read_process_record(proc_root, number) {
        ReadOutcome::Found(record) => record,
        ReadOutcome::Gone => {
            return Err(OwnIdentityRefusal::Gone {
                pid: number,
            });
        }
        ReadOutcome::Blind {
            errno,
            ..
        } => {
            return Err(OwnIdentityRefusal::Blind {
                pid: number,
                errno,
            });
        }
    };
    let parent: ProcessRecord = match read_process_record(proc_root, record.parent) {
        ReadOutcome::Found(parent) => parent,
        ReadOutcome::Gone => {
            return Err(OwnIdentityRefusal::ParentGone {
                pid: record.parent,
            });
        }
        ReadOutcome::Blind {
            ..
        } => {
            return Err(OwnIdentityRefusal::ParentGone {
                pid: record.parent,
            });
        }
    };
    return Ok(CallerIdentity {
        nonce,
        pid: record.pid,
        started: record.started,
        parent: record.parent,
        parent_started: parent.started,
        boot: the_boots_own_identifier()?,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "caller_property_tests.rs"]
mod tests;
