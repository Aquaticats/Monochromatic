//! What:
//!  The staged-folder record's fields and its one text:
//!  the JSON object one record is written as,
//!  the parse of that text back into the record,
//!  and the bounds every field is read under.
//! Why:
//!  A later sweep reads the record rather than a receipt,
//!  so the file's text and the record must round-trip through one shape
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staged-folder record").
//!  The shape sits apart from the file that holds it,
//!  so a reader of the write and the bounded read does not read the parse as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = record.encode();
//! const record = recordFromText(text, guid);
//! ```

use super::staged_folder_error::StagedFolderRefusal;
use super::staged_folder_identity::StagedFolderIdentity;
use super::staging_folder_name::staging_folder_name;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    parse_object,
    string_field,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use serde_json::{
    Map,
    Value,
};

/// The record's format version.
pub const RECORD_VERSION: &str = "v1";

/// The record's kind,
/// which tells it from another JSON file under `~/.cache`.
pub const RECORD_KIND: &str = "staged-folder-record";

/// The largest record this reader accepts.
pub const MAXIMUM_RECORD_BYTES: u64 = 8192;

/// The largest file handle `name_to_handle_at` may report,
/// which is the kernel's own `MAX_HANDLE_SZ`.
pub const MAXIMUM_HANDLE_BYTES: usize = 128;

/// The digits a 64-bit number is written with.
const MAXIMUM_INTEGER_DIGITS: usize = 20;

/// What:
///  The one record a staging folder has.
/// Why:
///  The fields travel together because every reader compares them together:
///  the component names the folder,
///  the handle reopens it after its name moved,
///  and the boot and namespace pair bound what the handle may mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedFolderRecord = { component, dataset, guid, identity, handleType, handle, nonce, namespaceDevice, namespaceInode, boot };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedFolderRecord {
    /// The folder's component,
    /// which the GUID derives.
    pub component: String,
    /// The clone's dataset name.
    pub dataset: String,
    /// The clone's dataset GUID.
    pub guid: DatasetGuid,
    /// The folder's recorded identity.
    pub identity: StagedFolderIdentity,
    /// The handle's type,
    /// as `name_to_handle_at` reports it.
    pub handle_type: i32,
    /// The handle's bytes,
    /// as `name_to_handle_at` reports them.
    pub handle: Vec<u8>,
    /// The nonce of the intent the record last served.
    pub nonce: String,
    /// The mount namespace's device the handler ran in.
    pub namespace_device: u64,
    /// The mount namespace's inode the handler ran in.
    pub namespace_inode: u64,
    /// The boot the handler ran on.
    pub boot: String,
}

/// The birth time as the record spells it.
fn birth_text(birth: Option<(i64, u32)>) -> String {
    return match birth {
        Some((seconds, nanos)) => format!("{seconds}:{nanos}"),
        None => String::from("none"),
    };
}

/// The birth time the record spells.
fn birth_of(text: &str) -> Option<Option<(i64, u32)>> {
    if text == "none" {
        return Some(None);
    }
    let (seconds, nanos) = text.split_once(':')?;
    return Some(Some((seconds.parse().ok()?, nanos.parse().ok()?)));
}

/// Whether a byte is an ASCII decimal digit.
fn is_decimal_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// Whether a byte is a digit or a lowercase hexadecimal letter.
fn is_lowercase_hex_byte(byte: u8) -> bool {
    return byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase();
}

/// One field's text,
/// refused with its own name.
fn field(
    map: &Map<String, Value>,
    key: &'static str,
) -> Result<String, StagedFolderRefusal> {
    return match string_field(map, key) {
        Some(text) => Ok(String::from(text)),
        None => Err(StagedFolderRefusal::Field {
            field: key,
            said: String::from("the field is absent or is not text"),
        }),
    };
}

/// What:
///  One optional decimal field,
///  absent from a record an earlier release wrote.
/// Why:
///  `None` means the field was not recorded,
///  while a malformed value is refused with its field's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalNumber(map: object, key: string): bigint | undefined
/// ```
fn optional_number(
    map: &Map<String, Value>,
    key: &'static str,
) -> Result<Option<u64>, StagedFolderRefusal> {
    return match string_field(map, key) {
        None | Some("none") => Ok(None),
        Some(text) => match text.parse::<u64>() {
            Ok(number) => Ok(Some(number)),
            Err(_error) => Err(StagedFolderRefusal::Field {
                field: key,
                said: String::from("it is not a decimal number"),
            }),
        },
    };
}

/// One field's number.
fn number(
    map: &Map<String, Value>,
    key: &'static str,
) -> Result<u64, StagedFolderRefusal> {
    let text: String = field(map, key)?;
    if text.is_empty() || text.len() > MAXIMUM_INTEGER_DIGITS || !text.bytes().all(is_decimal_byte)
    {
        return Err(StagedFolderRefusal::Field {
            field: key,
            said: String::from("it is not a decimal number"),
        });
    }
    return match text.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(_error) => Err(StagedFolderRefusal::Field {
            field: key,
            said: String::from("it is larger than 64 bits"),
        }),
    };
}

impl StagedFolderRecord {
    /// The record as the one JSON object the file holds.
    pub fn encode(&self) -> String {
        #[allow(
            clippy::disallowed_methods,
            reason = "the JSON macro builds one object of every field; no fallible read is made here"
        )]
        let object: Value = serde_json::json!({
            "version": RECORD_VERSION,
            "kind": RECORD_KIND,
            "component": self.component,
            "dataset": self.dataset,
            "guid": self.guid.file_name(),
            "device": self.identity.device.to_string(),
            // What: the filesystem's own identifier as decimal text, or `none` when unrecorded.
            // Why:  a record of an earlier release lacks the field and reads as unrecorded,
            //       while a new record keeps a folder on another filesystem refused after a device renumbering.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 'filesystem-id': self.identity.filesystemId?.toString() ?? 'none',
            // ```
            "filesystem-id": match self.identity.filesystem_id {
                Some(number) => number.to_string(),
                None => String::from("none"),
            },
            "inode": self.identity.inode.to_string(),
            "birth": birth_text(self.identity.birth),
            "owner": self.identity.owner.to_string(),
            "mode": format!("{:04o}", self.identity.mode),
            "handle-type": self.handle_type.to_string(),
            "handle": hexadecimal_of_bytes(self.handle.as_slice()),
            "nonce": self.nonce,
            "namespace-device": self.namespace_device.to_string(),
            "namespace-inode": self.namespace_inode.to_string(),
            "boot": self.boot,
        });
        return format!("{object}\n");
    }
}

/// What:
///  Read one record text as the record of `wanted`.
/// Why:
///  Every field is checked,
///  and the component is compared with the one the GUID derives,
///  so a record renamed beside another folder describes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = stagedFolderRecordFromText(text, guid);
/// ```
///
/// # Errors
/// The text is not an object,
/// a field is absent or wrong,
/// the version or kind is not this shape,
/// or the record names another GUID.
pub fn record_from_text(
    text: &str,
    wanted: DatasetGuid,
) -> Result<StagedFolderRecord, StagedFolderRefusal> {
    let Some(map) = parse_object(text) else {
        return Err(StagedFolderRefusal::Malformed {
            said: String::from("the text is not one JSON object"),
        });
    };
    let version: String = field(&map, "version")?;
    if version != RECORD_VERSION {
        return Err(StagedFolderRefusal::Malformed {
            said: format!("its version is `{version}`, and this route reads `{RECORD_VERSION}`"),
        });
    }
    let kind: String = field(&map, "kind")?;
    if kind != RECORD_KIND {
        return Err(StagedFolderRefusal::Malformed {
            said: format!("its kind is `{kind}`, and this route reads `{RECORD_KIND}`"),
        });
    }
    let guid_text: String = field(&map, "guid")?;
    let guid: DatasetGuid = match DatasetGuid::parse(guid_text.as_str()) {
        Ok(guid) => guid,
        Err(refusal) => {
            return Err(StagedFolderRefusal::Field {
                field: "guid",
                said: refusal.message(),
            });
        }
    };
    if guid != wanted {
        return Err(StagedFolderRefusal::WrongGuid {
            wanted,
            recorded: guid_text,
        });
    }
    let component: String = field(&map, "component")?;
    let derived: String = staging_folder_name(wanted);
    if component != derived {
        return Err(StagedFolderRefusal::Field {
            field: "component",
            said: format!("it is `{component}`, and the GUID derives `{derived}`"),
        });
    }
    let Some(birth) = birth_of(field(&map, "birth")?.as_str()) else {
        return Err(StagedFolderRefusal::Field {
            field: "birth",
            said: String::from("it is neither `none` nor `seconds:nanoseconds`"),
        });
    };
    let mode_text: String = field(&map, "mode")?;
    let mode: u32 = match u32::from_str_radix(mode_text.as_str(), 8) {
        Ok(mode) => mode,
        Err(_error) => {
            return Err(StagedFolderRefusal::Field {
                field: "mode",
                said: String::from("it is not octal"),
            });
        }
    };
    let handle_text: String = field(&map, "handle")?;
    if handle_text.is_empty()
        || handle_text.len() > MAXIMUM_HANDLE_BYTES * 2
        || handle_text.len() % 2 != 0
    {
        return Err(StagedFolderRefusal::Handle {
            said: format!(
                "its text is {} bytes, and a handle is one to {MAXIMUM_HANDLE_BYTES} whole bytes",
                handle_text.len()
            ),
        });
    }
    let Some(handle) = decode_hex(handle_text.as_str()) else {
        return Err(StagedFolderRefusal::Handle {
            said: String::from("its text is not lowercase hexadecimal"),
        });
    };
    let handle_type: i32 = match i32::try_from(number(&map, "handle-type")?) {
        Ok(handle_type) => handle_type,
        Err(_error) => {
            return Err(StagedFolderRefusal::Field {
                field: "handle-type",
                said: String::from("it is larger than 32 bits"),
            });
        }
    };
    let nonce: String = field(&map, "nonce")?;
    if nonce.len() != 32 || !nonce.bytes().all(is_lowercase_hex_byte) {
        return Err(StagedFolderRefusal::Field {
            field: "nonce",
            said: String::from("it is not 32 lowercase hexadecimal digits"),
        });
    }
    return Ok(StagedFolderRecord {
        component,
        dataset: field(&map, "dataset")?,
        guid,
        identity: StagedFolderIdentity {
            device: number(&map, "device")?,
            filesystem_id: optional_number(&map, "filesystem-id")?,
            inode: number(&map, "inode")?,
            birth,
            owner: match u32::try_from(number(&map, "owner")?) {
                Ok(owner) => owner,
                Err(_error) => {
                    return Err(StagedFolderRefusal::Field {
                        field: "owner",
                        said: String::from("it is larger than 32 bits"),
                    });
                }
            },
            mode,
        },
        handle_type,
        handle,
        nonce,
        namespace_device: number(&map, "namespace-device")?,
        namespace_inode: number(&map, "namespace-inode")?,
        boot: field(&map, "boot")?,
    });
}

/// The bytes a hexadecimal text spells.
fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len() / 2);
    let mut digits = text.bytes();
    while let (Some(high), Some(low)) = (digits.next(), digits.next()) {
        if !high.is_ascii_hexdigit()
            || !low.is_ascii_hexdigit()
            || high.is_ascii_uppercase()
            || low.is_ascii_uppercase()
        {
            return None;
        }
        bytes.push(u8::from_str_radix(std::str::from_utf8(&[high, low]).ok()?, 16).ok()?);
    }
    return Some(bytes);
}
