//! What:
//!  The durable request of one ZFS worktree add that its origin snapshot be mounted read-only at a private path,
//!  or taken away again:
//!  its grammar,
//!  its text,
//!  its reading and its refusals.
//! Why:
//!  The owner chose on 2026-12-25 that a new worktree is checked against the frozen copy:
//!  the snapshot comes first and the notes are read from it
//!  (`doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md`,
//!  "A new worktree is checked against the frozen copy").
//!  The account writes this local user property on the clone dataset;
//!  ZED's history event reaches the root handler,
//!  which proves the identity from the pool before it mounts anything.
//!  The older intent grammar is untouched,
//!  so an account half that does not write this property sees exactly what it saw before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request = parseOriginSnapshotMountRequest('v1|<nonce>|mount|<guid>|...');
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::VALUE_VERSION;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::local_user_property::{
    PropertyReading,
    read_local_property,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

/// The clone-local property carrying one add's origin snapshot mount request.
pub(crate) const ORIGIN_SNAPSHOT_MOUNT_PROPERTY: &str =
    "org.monochromatic:git-worktree-origin-snapshot-mount-request";

/// The separator between this request's fields.
/// A colon is used by the nonce version word and by a process birth identity,
/// so this grammar separates its fields with a pipe.
const REQUEST_SEPARATOR: char = '|';

/// The most bytes one request value may take.
const MAXIMUM_REQUEST_BYTES: usize = 224;

/// The most bytes a process birth identity field may take.
const MAXIMUM_BIRTH_BYTES: usize = 64;

/// The marker the root handler's `--help` text carries when it knows this request.
/// An account half checks the installed root file's help for this marker before it asks for a snapshot mount,
/// so an older root half gives it words it can act on.
pub(crate) const ROOT_HELP_MARKER: &str = "origin-snapshot-mount-request";

/// One validated request of one add.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OriginSnapshotMountRequest {
    /// What the add asks for.
    pub(crate) operation: MountOperation,
    /// The request's nonce,
    /// which its receipt carries.
    pub(crate) nonce: RequestNonce,
    /// The clone's dataset GUID the handler must find in the pool.
    pub(crate) dataset_guid: DatasetGuid,
    /// The origin snapshot's GUID the handler must find in the pool.
    pub(crate) snapshot_guid: DatasetGuid,
    /// The creation transaction group of the origin snapshot.
    pub(crate) snapshot_createtxg: u64,
    /// The account that owns the checkout and may read the private mount.
    pub(crate) account: u32,
    /// The add process's id,
    /// for taking the mount away when it is killed.
    pub(crate) owner_pid: i64,
    /// The add process's birth identity,
    /// proving that id still names it.
    pub(crate) owner_birth: String,
}

/// Why a value was not an origin snapshot mount request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum RequestRefusal {
    /// The value is over the bound.
    TooLong {
        /// How many bytes it holds.
        bytes: usize,
        /// The bound.
        bound: usize,
    },
    /// The value does not have the grammar's field count.
    FieldCount {
        /// How many fields were found.
        fields: usize,
    },
    /// The first field is not this grammar's version.
    WrongVersion {
        /// The field as read.
        word: String,
    },
    /// The operation word is neither `mount` nor `unmount`.
    UnknownOperation {
        /// The field as read.
        word: String,
    },
    /// The nonce is malformed.
    Nonce(String),
    /// A GUID field is not canonical decimal digits.
    Guid(String),
    /// A decimal field is not a canonical nonnegative decimal count.
    Count {
        /// The field's name.
        field: &'static str,
        /// The value as read.
        value: String,
    },
    /// The owner process id is not a positive decimal count.
    OwnerPid {
        /// The value as read.
        value: String,
    },
    /// The birth identity is not a bounded single word.
    OwnerBirth {
        /// The value as read.
        value: String,
    },
    /// The property could not be read as local.
    Property(String),
}

impl RequestRefusal {
    /// The refusal in words,
    /// naming the property and every way forward.
    pub(crate) fn message(&self) -> String {
        let reason: String = match self {
            RequestRefusal::TooLong {
                bytes,
                bound,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} is {bytes} bytes long, and the longest this route reads is {bound} bytes"
            ),
            RequestRefusal::FieldCount {
                fields,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} has {fields} fields, and this grammar has nine separated by `{REQUEST_SEPARATOR}`"
            ),
            RequestRefusal::WrongVersion {
                word,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} begins with `{word}`, and this build reads only `{VALUE_VERSION}`"
            ),
            RequestRefusal::UnknownOperation {
                word,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} asks for `{word}`, and the only operations are `mount` and `unmount`"
            ),
            RequestRefusal::Nonce(said) => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} carries no valid nonce ({said})"
            ),
            RequestRefusal::Guid(said) => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} carries no valid dataset or snapshot GUID: {said}"
            ),
            RequestRefusal::Count {
                field,
                value,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} carries `{value}` in its `{field}` field, which is one or more decimal digits with no leading zero"
            ),
            RequestRefusal::OwnerPid {
                value,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} carries `{value}` as its add process id, which is a positive decimal count"
            ),
            RequestRefusal::OwnerBirth {
                value,
            } => format!(
                "the origin snapshot mount request under {ORIGIN_SNAPSHOT_MOUNT_PROPERTY} carries `{value}` as its add process birth identity, which is one bounded word with no separator, space or control character"
            ),
            RequestRefusal::Property(said) => said.clone(),
        };
        return format!(
            "{reason}. Nothing was mounted, unmounted or recorded on its behalf. Ways forward: write the request again in the grammar this build makes, or leave the property absent so no snapshot is mounted."
        );
    }
}

/// Read one canonical decimal count,
/// refusing a sign or leading zero.
fn canonical_count(text: &str) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
    }
    if text.len() > 1 && text.starts_with('0') {
        return None;
    }
    return text.parse::<u64>().ok();
}

/// The value text one request is written as.
/// Why:
/// the account half writes this text into the request property.
pub(crate) fn request_text(request: &OriginSnapshotMountRequest) -> String {
    return format!(
        "{VALUE_VERSION}{sep}{nonce}{sep}{operation}{sep}{dataset}{sep}{snapshot}{sep}{createtxg}{sep}{account}{sep}{pid}{sep}{birth}",
        sep = REQUEST_SEPARATOR,
        nonce = request.nonce.as_str(),
        operation = request.operation.word(),
        dataset = request.dataset_guid.file_name(),
        snapshot = request.snapshot_guid.file_name(),
        createtxg = request.snapshot_createtxg,
        account = request.account,
        pid = request.owner_pid,
        birth = request.owner_birth
    );
}

/// Read one value as an origin snapshot mount request.
pub(crate) fn parse_request(text: &str) -> Result<OriginSnapshotMountRequest, RequestRefusal> {
    if text.len() > MAXIMUM_REQUEST_BYTES {
        return Err(RequestRefusal::TooLong {
            bytes: text.len(),
            bound: MAXIMUM_REQUEST_BYTES,
        });
    }
    let fields: Vec<&str> = text.split(REQUEST_SEPARATOR).collect();
    let [
        version,
        digits,
        operation_word,
        dataset,
        snapshot,
        createtxg,
        account,
        pid,
        birth,
    ] = fields.as_slice()
    else {
        return Err(RequestRefusal::FieldCount {
            fields: fields.len(),
        });
    };
    if *version != VALUE_VERSION {
        return Err(RequestRefusal::WrongVersion {
            word: String::from(*version),
        });
    }
    let Some(operation) = MountOperation::from_word(operation_word) else {
        return Err(RequestRefusal::UnknownOperation {
            word: String::from(*operation_word),
        });
    };
    let nonce: RequestNonce = match RequestNonce::parse(digits) {
        Ok(nonce) => nonce,
        Err(refusal) => return Err(RequestRefusal::Nonce(refusal.message())),
    };
    let dataset_guid: DatasetGuid = match DatasetGuid::parse(dataset) {
        Ok(guid) => guid,
        Err(refusal) => return Err(RequestRefusal::Guid(refusal.message())),
    };
    let snapshot_guid: DatasetGuid = match DatasetGuid::parse(snapshot) {
        Ok(guid) => guid,
        Err(refusal) => return Err(RequestRefusal::Guid(refusal.message())),
    };
    let snapshot_createtxg: u64 = match canonical_count(createtxg) {
        Some(value) => value,
        None => {
            return Err(RequestRefusal::Count {
                field: "snapshot creation transaction",
                value: String::from(*createtxg),
            });
        }
    };
    let account_number: u64 = match canonical_count(account) {
        Some(value) => value,
        None => {
            return Err(RequestRefusal::Count {
                field: "account",
                value: String::from(*account),
            });
        }
    };
    let read_account: u32 = match u32::try_from(account_number) {
        Ok(value) => value,
        Err(_too_large) => {
            return Err(RequestRefusal::Count {
                field: "account",
                value: String::from(*account),
            });
        }
    };
    let owner_pid: i64 = match canonical_count(pid) {
        Some(value) => match i64::try_from(value) {
            Ok(pid_value) if pid_value > 0 => pid_value,
            _ => {
                return Err(RequestRefusal::OwnerPid {
                    value: String::from(*pid),
                });
            }
        },
        None => {
            return Err(RequestRefusal::OwnerPid {
                value: String::from(*pid),
            });
        }
    };
    let mut birth_is_valid: bool =
        !birth.is_empty() && birth.len() <= MAXIMUM_BIRTH_BYTES;
    if birth_is_valid {
        for byte in birth.bytes() {
            if byte.is_ascii_control() || byte == b' ' || byte == REQUEST_SEPARATOR as u8 {
                birth_is_valid = false;
                break;
            }
        }
    }
    if !birth_is_valid {
        return Err(RequestRefusal::OwnerBirth {
            value: String::from(*birth),
        });
    }
    return Ok(OriginSnapshotMountRequest {
        operation,
        nonce,
        dataset_guid,
        snapshot_guid,
        snapshot_createtxg,
        account: read_account,
        owner_pid,
        owner_birth: String::from(*birth),
    });
}

/// What one clone's origin snapshot property says.
pub(crate) enum RequestReading {
    /// No local request.
    Absent,
    /// The value is inherited and authorizes nothing.
    Inherited {
        /// The dataset the property is set on.
        from: String,
    },
    /// One request reached the grammar.
    Request(OriginSnapshotMountRequest),
    /// The local value is malformed.
    Refused(RequestRefusal),
}

/// Read a clone's origin snapshot mount property as a local request.
pub(crate) fn read_request(
    properties: Option<&NvList>,
    clone: &str,
) -> RequestReading {
    let reading: PropertyReading<'_> =
        read_local_property(properties, clone, ORIGIN_SNAPSHOT_MOUNT_PROPERTY);
    return match reading {
        PropertyReading::Absent => RequestReading::Absent,
        PropertyReading::Inherited {
            from,
        } => RequestReading::Inherited {
            from,
        },
        PropertyReading::Local {
            value,
        } => match parse_request(value) {
            Ok(request) => RequestReading::Request(request),
            Err(refusal) => RequestReading::Refused(refusal),
        },
        PropertyReading::Malformed(refusal) => RequestReading::Refused(RequestRefusal::Property(
            refusal.message(ORIGIN_SNAPSHOT_MOUNT_PROPERTY),
        )),
    };
}

/// What an account half says when the installed root half does not know this request.
/// Why:
/// the account half calls this when the installed root half's help lacks the marker.
pub(crate) fn root_half_does_not_know_request(said: &str) -> String {
    return format!(
        "the installed root half does not know the origin snapshot mount request ({said}), so this add cannot read the frozen copy from the snapshot. Nothing was mounted, and this add goes on in today's order: the capture is taken before the snapshot and the proof window is the one earlier releases used. Ways forward: install a root half of this release beside the account half, or keep today's order until one is installed."
    );
}

/// Whether a root half's help text names the origin snapshot mount request.
/// Why:
/// the account half calls this before writing the request property.
pub(crate) fn root_half_help_names_the_request(help: &str) -> bool {
    return help.contains(ROOT_HELP_MARKER);
}

/// The lines a root handler's help prints for this request.
pub(crate) fn help_lines() -> String {
    return format!(
        "                     {ROOT_HELP_MARKER} listens for a clone's `{ORIGIN_SNAPSHOT_MOUNT_PROPERTY}` property and mounts\n                     that clone's origin snapshot read-only at a private path under /run for the add, then unmounts it on its unmount request"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "origin_snapshot_mount_tests.rs"]
mod tests;
