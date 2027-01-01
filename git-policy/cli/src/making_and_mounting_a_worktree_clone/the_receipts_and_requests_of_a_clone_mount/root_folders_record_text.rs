//! What:
//!  The root half's folders record:
//!  its format version,
//!  keys and bounds,
//!  its text,
//!  and its parse.
//! Why:
//!  The account's half and root's half are installed at different moments,
//!  so the record's text and parser live together where both the writer and the reader use them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record: RootFoldersRecord = parseRootFolders(text);
//! const text = record.text();
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::ReadyState;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::is_canonical_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;

/// The folders record's format version.
pub const ROOT_FOLDERS_VERSION: &str = "v1";

/// The folders record's kind.
pub const ROOT_FOLDERS_KIND: &str = "root-folders-readiness";

/// The folders record's file name beside `result` in the readiness directory.
pub const ROOT_FOLDERS_NAME: &str = "root-folders";

/// The folders record's keys in the order the file holds them.
pub const ROOT_FOLDERS_KEYS: &[&str] = &["v1", "kind", "boot", "folders", "time"];

/// The bound the boot identifier may use.
pub const MAXIMUM_ROOT_FOLDERS_BOOT_BYTES: usize = 36;

/// The bound the folders detail text may use.
pub const MAXIMUM_ROOT_FOLDERS_DETAIL_BYTES: usize = 1024;

/// The bound one state word may use.
pub const MAXIMUM_ROOT_FOLDERS_STATE_BYTES: usize = 9;

/// The bound one time may use.
pub const MAXIMUM_ROOT_FOLDERS_TIME_BYTES: usize = 35;

/// The largest folders record a reader accepts.
pub const MAXIMUM_ROOT_FOLDERS_BYTES: usize = ROOT_FOLDERS_KEYS[0].len()
    + ROOT_FOLDERS_KEYS[1].len()
    + 1
    + ROOT_FOLDERS_KIND.len()
    + ROOT_FOLDERS_KEYS[2].len()
    + 1
    + MAXIMUM_ROOT_FOLDERS_BOOT_BYTES
    + ROOT_FOLDERS_KEYS[3].len()
    + 1
    + MAXIMUM_ROOT_FOLDERS_STATE_BYTES
    + 1
    + MAXIMUM_ROOT_FOLDERS_DETAIL_BYTES
    + ROOT_FOLDERS_KEYS[4].len()
    + 1
    + MAXIMUM_ROOT_FOLDERS_TIME_BYTES
    + ROOT_FOLDERS_KEYS.len();

/// One boot's folders record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RootFoldersRecord {
    /// The boot this record belongs to.
    pub boot: String,
    /// Whether the installed root half could make and use every folder this release needs.
    pub state: ReadyState,
    /// Why it could not,
    /// empty when ready.
    pub detail: String,
    /// When the record was published,
    /// as ISO 8601 with offset.
    pub time: String,
}

impl RootFoldersRecord {
    /// The file's whole text,
    /// its final newline included.
    pub fn text(&self) -> String {
        let detail: String = if self.detail.is_empty() {
            String::from("none")
        } else {
            self.detail.clone()
        };
        let lines: [String; 5] = [
            String::from(ROOT_FOLDERS_VERSION),
            format!("kind {ROOT_FOLDERS_KIND}"),
            format!("boot {}", self.boot),
            format!("folders {} {detail}", self.state.word()),
            format!("time {}", self.time),
        ];
        return format!("{}\n", lines.join("\n"));
    }
}

/// Parse one folders record's text.
///
/// # Errors
/// The text is over the bound,
/// a line's key or value does not fit,
/// or a state word is outside its vocabulary.
pub fn parse_root_folders(text: &str) -> Result<RootFoldersRecord, String> {
    if text.len() > MAXIMUM_ROOT_FOLDERS_BYTES {
        return Err(format!(
            "the root folders record is {} bytes and at most {MAXIMUM_ROOT_FOLDERS_BYTES} are read",
            text.len()
        ));
    }
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != ROOT_FOLDERS_KEYS.len() {
        return Err(format!(
            "the root folders record holds {} lines and exactly {} are expected",
            lines.len(),
            ROOT_FOLDERS_KEYS.len()
        ));
    }
    if lines[0] != ROOT_FOLDERS_VERSION {
        return Err(format!(
            "the root folders record begins with `{}`, not `{ROOT_FOLDERS_VERSION}`",
            lines[0]
        ));
    }
    let kind: &str = value_of(&lines, 1, ROOT_FOLDERS_KEYS[1])?;
    if kind != ROOT_FOLDERS_KIND {
        return Err(format!(
            "the root folders record has kind `{kind}`, not `{ROOT_FOLDERS_KIND}`"
        ));
    }
    let boot: &str = value_of(&lines, 2, ROOT_FOLDERS_KEYS[2])?;
    if !is_canonical_uuid(boot) {
        return Err(format!("`{boot}` is not the kernel's own boot identifier"));
    }
    let folders: &str = value_of(&lines, 3, ROOT_FOLDERS_KEYS[3])?;
    let Some((word, detail_word)) = folders.split_once(' ') else {
        return Err(format!(
            "the folders line `{folders}` has no state and detail"
        ));
    };
    let Some(state) = ReadyState::from_word(word) else {
        return Err(format!(
            "the folders state `{word}` is none of `ready`, `not-ready` and `unknown`"
        ));
    };
    if detail_word.len() > MAXIMUM_ROOT_FOLDERS_DETAIL_BYTES {
        return Err(format!(
            "the folders detail is {} bytes and at most {MAXIMUM_ROOT_FOLDERS_DETAIL_BYTES} are read",
            detail_word.len()
        ));
    }
    let detail: String = if detail_word == "none" {
        String::new()
    } else {
        String::from(detail_word)
    };
    let time: &str = value_of(&lines, 4, ROOT_FOLDERS_KEYS[4])?;
    if instant_of_iso(time).is_none() {
        return Err(format!(
            "`time {time}` is not an ISO 8601 time with an offset"
        ));
    }
    return Ok(RootFoldersRecord {
        boot: String::from(boot),
        state,
        detail,
        time: String::from(time),
    });
}

/// The value after the key at one place.
fn value_of<'a>(
    lines: &[&'a str],
    index: usize,
    key: &'static str,
) -> Result<&'a str, String> {
    let line: &'a str = lines[index];
    let Some((found, value)) = line.split_once(' ') else {
        return Err(format!(
            "line {} is `{line}` and should begin with `{key}`",
            index + 1
        ));
    };
    if found != key {
        return Err(format!(
            "line {} begins with `{found}` and should begin with `{key}`",
            index + 1
        ));
    }
    if value.is_empty() {
        return Err(format!("`{key}` is empty"));
    }
    return Ok(value);
}
