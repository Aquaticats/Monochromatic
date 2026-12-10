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

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::FORCE_PROPERTY;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::{
    FIELD_SEPARATOR,
    NONCE_HEX_DIGITS,
    VALUE_VERSION,
};
// What: the reading one clone's own property reply answers, which tells a local value from an inherited one.
// Why:  the force word is the clone's own request and nothing an ancestor set, so the two decisions must be the one
//       reader the mount intent already uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readLocalProperty } from './localUserProperty.js';
// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::local_user_property::{
    PropertyReading,
    read_local_property,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::{
    NonceRefusal,
    RequestNonce,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

/// The path the kernel prints its boot identifier into,
/// which every caller's value carries and a control replaces with a fixture's file.
pub(crate) const THE_BOOTS_RECORD: &str = BOOT_ID_PATH;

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
    let pid: i32 = a_decimal_field(fields[2], "pid")?;
    let started: u64 = a_decimal_field(fields[3], "starttime")?;
    let parent: i32 = a_decimal_field(fields[4], "parent-pid")?;
    let parent_started: u64 = a_decimal_field(fields[5], "parent-starttime")?;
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
///  One decimal field of a caller's value,
///  read into the number its caller names.
/// Why:
///  The value carries four numbers,
///  and one reader for all four keeps the field each refusal names beside the read that named it,
///  rather than four copies of the same five lines drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid: number = aDecimalField(fields[2], 'pid');
/// ```
fn a_decimal_field<T: std::str::FromStr>(
    text: &str,
    field: &'static str,
) -> Result<T, CallerPropertyRefusal> {
    return text.parse().map_err(|_error| {
        return CallerPropertyRefusal::Number {
            field,
        };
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
///  The force word one clone's own property carries,
///  or nothing where the property is absent,
///  inherited or malformed.
/// Why:
///  A two-force removal is the count its holder read and its refusals are reached at,
///  so the handler asks this before the unmount turn acts,
///  and a value this grammar cannot read authorizes nothing:
///  the removal then behaves as an ordinary one rather than acting on half a
///  request.
///  The text and the value come from the functions that build them,
///  never from a spelling written again here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const force = theForceWordACloneCarries(reply, 'pool/clones/one');   // undefined unless the clone set it
/// ```
pub(crate) fn the_force_word_a_clone_carries(
    properties: Option<&NvList>,
    clone: &str,
) -> Option<RequestNonce> {
    let reading: PropertyReading<'_> = read_local_property(properties, clone, FORCE_PROPERTY);
    let PropertyReading::Local {
        value,
    } = reading
    else {
        return None;
    };
    return parse_force_property(value).ok();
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
        path: String,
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
///  The identity of this process,
///  with the boot the kernel printed into its own boot file.
/// Why:
///  Every caller in this crate reads the machine it runs on,
///  so the one release entry reads the kernel's own file and no caller spells that path again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = theRequesterOfThisProcess(nonce, '/proc', pid);   // uses the kernel's own boot file
/// ```
pub(crate) fn the_requester_of_this_process(
    nonce: RequestNonce,
    proc_root: &std::path::Path,
    number: i32,
) -> Result<CallerIdentity, OwnIdentityRefusal> {
    // What: the release's own boot file, which no caller outside this file spells again.
    // Why:  every caller of this entry reads the machine it runs on, and a control reads the other entry.
    return the_requester_of_this_process_reading(
        nonce,
        proc_root,
        std::path::Path::new(THE_BOOTS_RECORD),
        number,
    );
}

/// What:
///  The same identity read,
///  with the boot file the caller states.
/// Why:
///  A control points both places at fixtures,
///  so no control reads this machine's own boot identifier and the boot refusal has a file it can remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = theRequesterOfThisProcessReading(nonce, table, fixtureBoot, pid);
/// ```
pub(crate) fn the_requester_of_this_process_reading(
    nonce: RequestNonce,
    proc_root: &std::path::Path,
    boot_path: &std::path::Path,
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
        // What: a parent that has gone and one whose record this process may not read share one refusal.
        // Why:  both leave the parent's start time unknown, and the value cannot be written either way.
        ReadOutcome::Gone
        | ReadOutcome::Blind {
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
        // What: the boot identifier, read from the file the caller names through the plain reader.
        // Why:  a value written without the boot it ran in proves nothing to a handler on another boot,
        //  and a plain read opens without blocking, which `checking_the_source_tree_against_the_rules` keeps every release read to.
        boot: crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(boot_path)
            .map(|text| return text.trim().to_string())
            .map_err(|error| {
                return OwnIdentityRefusal::Boot {
                    path: boot_path.display().to_string(),
                    said: error.to_string(),
                };
            })?,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "caller_property_tests.rs"]
mod tests;
