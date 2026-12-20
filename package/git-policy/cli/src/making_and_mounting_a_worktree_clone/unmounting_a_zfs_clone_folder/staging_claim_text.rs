//! What:
//!  One staging claim's text read field by field:
//!  the one JSON object it must be,
//!  the version and kind it carries,
//!  and the identity's five recorded fields.
//! Why:
//!  A claim is read back only from text the wrapper itself wrote,
//!  and every field is refused with its own name,
//!  so a claim of another shape is kept and reported rather than acted on
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging claim").
//!  The reader stands apart from the claim's own facts and from the file that holds it,
//!  so a change to the text's shape is read in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = claimFromText(text, wanted); // { guid; nonce; owner; identity }
//! ```

use super::staged_folder_identity::StagedFolderIdentity;
use super::staging_claim::{
    CLAIM_KIND,
    CLAIM_VERSION,
    ClaimRefusal,
    StagingClaim,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    parse_object,
    string_field,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use serde_json::Map;

/// One text field,
/// refused with its own name.
fn field(
    map: &Map<String, serde_json::Value>,
    key: &'static str,
) -> Result<String, ClaimRefusal> {
    return match string_field(map, key) {
        Some(text) => Ok(String::from(text)),
        None => Err(ClaimRefusal::Malformed {
            said: format!("`{key}` is absent or is not text"),
        }),
    };
}

/// One decimal field.
fn number(
    map: &Map<String, serde_json::Value>,
    key: &'static str,
) -> Result<u64, ClaimRefusal> {
    let text: String = field(map, key)?;
    return match text.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(_error) => Err(ClaimRefusal::Malformed {
            said: format!("`{key}` is not a decimal number"),
        }),
    };
}

/// What:
///  One optional decimal field,
///  absent from a claim an earlier release wrote.
/// Why:
///  `None` means the field was not recorded,
///  which is different from a malformed value;
///  a malformed value is still refused with the field's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalNumber(map: object, key: string): bigint | undefined
/// ```
fn optional_number(
    map: &Map<String, serde_json::Value>,
    key: &'static str,
) -> Result<Option<u64>, ClaimRefusal> {
    return match string_field(map, key) {
        None | Some("none") => Ok(None),
        Some(text) => match text.parse::<u64>() {
            Ok(number) => Ok(Some(number)),
            Err(_error) => Err(ClaimRefusal::Malformed {
                said: format!("`{key}` is not a decimal number"),
            }),
        },
    };
}

/// Read one claim text as the claim of `wanted`.
pub fn claim_from_text(
    text: &str,
    wanted: DatasetGuid,
) -> Result<StagingClaim, ClaimRefusal> {
    let Some(map) = parse_object(text) else {
        return Err(ClaimRefusal::Malformed {
            said: String::from("the text is not one JSON object"),
        });
    };
    let version: String = field(&map, "version")?;
    let kind: String = field(&map, "kind")?;
    if version != CLAIM_VERSION || kind != CLAIM_KIND {
        return Err(ClaimRefusal::Malformed {
            said: format!("its version is `{version}` and its kind `{kind}`"),
        });
    }
    let guid_text: String = field(&map, "guid")?;
    let guid: DatasetGuid = match DatasetGuid::parse(guid_text.as_str()) {
        Ok(guid) => guid,
        Err(refusal) => {
            return Err(ClaimRefusal::Malformed {
                said: refusal.message(),
            });
        }
    };
    if guid != wanted {
        return Err(ClaimRefusal::WrongGuid {
            wanted,
            recorded: guid_text,
        });
    }
    let birth: Option<(i64, u32)> = match field(&map, "birth")?.as_str() {
        "none" => None,
        birth_text => match birth_text.split_once(':') {
            Some((seconds, nanos)) => Some((
                match seconds.parse() {
                    Ok(parsed_seconds) => parsed_seconds,
                    Err(_error) => {
                        return Err(ClaimRefusal::Malformed {
                            said: String::from("`birth` seconds are not a number"),
                        });
                    }
                },
                match nanos.parse() {
                    Ok(parsed_nanos) => parsed_nanos,
                    Err(_error) => {
                        return Err(ClaimRefusal::Malformed {
                            said: String::from("`birth` nanoseconds are not a number"),
                        });
                    }
                },
            )),
            None => {
                return Err(ClaimRefusal::Malformed {
                    said: String::from("`birth` is neither `none` nor `seconds:nanoseconds`"),
                });
            }
        },
    };
    let mode: u32 = match u32::from_str_radix(field(&map, "mode")?.as_str(), 8) {
        Ok(mode) => mode,
        Err(_error) => {
            return Err(ClaimRefusal::Malformed {
                said: String::from("`mode` is not octal"),
            });
        }
    };
    // What: `string_field` reads the optional attempt token and state an earlier release's claim lacks.
    // Why:  a claim written before attempts carried tokens still reads, with no attempt and an active owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = map.attempt === undefined || map.attempt === 'none' ? undefined : map.attempt;
    // const attemptEnded = map['attempt-ended'] === 'true';
    // ```
    let attempt: Option<String> = match crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::string_field(&map, "attempt") {
        None | Some("none") => None,
        Some(spelling) if spelling.is_empty() => {
            return Err(ClaimRefusal::Malformed {
                said: String::from("`attempt` is empty"),
            });
        }
        Some(spelling) => Some(String::from(spelling)),
    };
    // What: `attempt-ended` must be the text `true` or `false` when present.
    // Why:  an unreadable state cannot decide whether an attempt is at work, and a claim of an earlier release has no field and is active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptEnded = map['attempt-ended'] === undefined ? false : map['attempt-ended'] === 'true' ? true : throwMalformed();
    // ```
    let attempt_ended: bool = match crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::string_field(&map, "attempt-ended") {
        None | Some("false") => false,
        Some("true") => true,
        Some(other) => {
            return Err(ClaimRefusal::Malformed {
                said: format!("`attempt-ended` is `{other}`, not `true` or `false`"),
            });
        }
    };
    if attempt_ended && attempt.is_none() {
        return Err(ClaimRefusal::Malformed {
            said: String::from("`attempt-ended` is true with no `attempt`"),
        });
    }
    return Ok(StagingClaim {
        guid,
        nonce: field(&map, "nonce")?,
        owner: field(&map, "owner")?,
        attempt,
        attempt_ended,
        identity: StagedFolderIdentity {
            device: number(&map, "device")?,
            filesystem_id: optional_number(&map, "filesystem-id")?,
            inode: number(&map, "inode")?,
            birth,
            owner: match u32::try_from(number(&map, "owner-uid")?) {
                Ok(owner) => owner,
                Err(_error) => {
                    return Err(ClaimRefusal::Malformed {
                        said: String::from("`owner-uid` is larger than 32 bits"),
                    });
                }
            },
            mode,
        },
    });
}
