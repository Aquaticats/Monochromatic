//! What:
//!  The record the root half writes beside the v1 readiness record:
//!  whether it could make and use every folder this release needs,
//!  the detail when it could not,
//!  its own file,
//!  its parse and its atomic publish.
//! Why:
//!  The account's half and root's half are installed at different moments,
//!  so the v1 readiness record keeps its exact shape for every release,
//!  while this separate record lets `doctor` report the folders without
//!  changing what an attach reads or refusing a record an older half wrote.
//!  Only `doctor` reads this record;
//!  a missing one is "this root half does not say",
//!  no finding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const file = RootFoldersFile.live(); file.publish(record); file.read();
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    READINESS_DIRECTORY,
    READINESS_DIRECTORY_MODE,
    READINESS_MODE,
    ReadyState,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_calls::{
    c_string_of,
    create_at,
    open_receipt_at,
    rename_at,
    sync_directory,
    unlink_at,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::{
    RootDirectoryRefusal,
    make_and_prove,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::is_canonical_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use std::io::Read;
use std::io::Write;
use std::os::fd::{
    FromRawFd,
    OwnedFd,
};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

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

/// The staging name's fixed prefix.
const ROOT_FOLDERS_STAGING_NAME: &str = "root-folders.staging";

/// Distinguishes the staging names of two publishes one process makes.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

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

/// One staging name of one publish of this process.
fn staging_name() -> String {
    let attempt: u64 = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
    return format!(
        "{ROOT_FOLDERS_STAGING_NAME}.{}.{attempt}",
        std::process::id()
    );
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

/// The folders record beside one boot's v1 readiness record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RootFoldersFile {
    /// The readiness directory the record sits in.
    directory: PathBuf,
    /// The account the directory and record must belong to.
    owner: u32,
}

impl RootFoldersFile {
    /// The place beside the release readiness record.
    pub fn live() -> Self {
        return RootFoldersFile {
            directory: PathBuf::from(READINESS_DIRECTORY),
            owner: 0,
        };
    }

    /// A place at a fixture directory,
    /// owned by the account the control expects.
    pub fn at(
        directory: PathBuf,
        owner: u32,
    ) -> Self {
        return RootFoldersFile {
            directory,
            owner,
        };
    }

    /// The record's own path.
    pub fn record(&self) -> PathBuf {
        return self.directory.join(ROOT_FOLDERS_NAME);
    }

    /// Make the directory when it is absent,
    /// prove it is the designed folder,
    /// and publish this whole record atomically.
    ///
    /// # Errors
    /// The directory could not be made or proved,
    /// the record's own reader does not read it back,
    /// or the write,
    /// sync or rename answered an error.
    pub fn publish(
        &self,
        record: &RootFoldersRecord,
    ) -> Result<(), String> {
        let directory: std::fs::File = match make_and_prove(
            self.directory.as_path(),
            self.owner,
            READINESS_DIRECTORY_MODE,
        ) {
            Ok(proved) => proved,
            Err(refusal) => {
                return Err(format!(
                    "the readiness directory {} cannot hold the root folders record: {}",
                    self.directory.display(),
                    refusal.message()
                ));
            }
        };
        let text: String = record.text();
        match parse_root_folders(text.as_str()) {
            Ok(parsed) if parsed == *record => {}
            Ok(_) => {
                return Err(String::from(
                    "the root folders record this route built is not one its own reader reads back, so it was not written",
                ));
            }
            Err(refusal) => {
                return Err(format!(
                    "the root folders record this route built is not one its own reader reads back, so it was not written: {refusal}"
                ));
            }
        }
        let staging: String = staging_name();
        let staged: Result<(), String> =
            stage_the_record(&directory, staging.as_str(), text.as_str());
        if staged.is_err() {
            let _removed: std::io::Result<()> = unlink_at(&directory, staging.as_str());
        }
        return staged;
    }

    /// Read this boot's folders record,
    /// or nothing when no record stands beside the readiness record.
    ///
    /// # Errors
    /// The directory or record is not the designed root-owned path,
    /// or the text is not a folders record this route wrote.
    pub fn read(&self) -> Result<Option<RootFoldersRecord>, String> {
        let opened: std::fs::File = match open_the_directory(self.directory.as_path(), self.owner) {
            Ok(opened) => opened,
            Err(directory) if directory.is_absent => return Ok(None),
            Err(directory) => {
                return Err(format!(
                    "the readiness directory {} could not be used for the root folders record ({})",
                    directory.path.display(),
                    directory.reason
                ));
            }
        };
        let file = match open_receipt_at(&opened, ROOT_FOLDERS_NAME) {
            Ok(None) => return Ok(None),
            Ok(Some(file)) => file,
            Err(error) => {
                return Err(format!(
                    "the root folders record {} could not be opened ({error})",
                    self.record().display()
                ));
            }
        };
        let facts: std::fs::Metadata = match file.metadata() {
            Ok(facts) => facts,
            Err(error) => {
                return Err(format!(
                    "the root folders record {} could not be examined ({error})",
                    self.record().display()
                ));
            }
        };
        if !facts.is_file() {
            return Err(format!(
                "the root folders record {} is not a regular file",
                self.record().display()
            ));
        }
        if facts.uid() != self.owner {
            return Err(format!(
                "the root folders record {} is owned by user {}, and this route requires user {}",
                self.record().display(),
                facts.uid(),
                self.owner
            ));
        }
        let permission_bits: u32 = facts.mode() & 0o7777;
        if permission_bits != READINESS_MODE {
            return Err(format!(
                "the root folders record {} has mode {permission_bits:04o}, and this route requires {READINESS_MODE:04o}",
                self.record().display()
            ));
        }
        if facts.len() > MAXIMUM_ROOT_FOLDERS_BYTES as u64 {
            return Err(format!(
                "the root folders record {} is {} bytes and at most {MAXIMUM_ROOT_FOLDERS_BYTES} are read",
                self.record().display(),
                facts.len()
            ));
        }
        let mut bytes: Vec<u8> = Vec::with_capacity(facts.len() as usize);
        let mut bounded: std::fs::File = file;
        if let Err(error) = Read::by_ref(&mut bounded)
            .take(MAXIMUM_ROOT_FOLDERS_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
        {
            return Err(format!(
                "the root folders record {} could not be read ({error})",
                self.record().display()
            ));
        }
        if bytes.len() > MAXIMUM_ROOT_FOLDERS_BYTES {
            return Err(format!(
                "the root folders record {} is {} bytes and at most {MAXIMUM_ROOT_FOLDERS_BYTES} are read",
                self.record().display(),
                bytes.len()
            ));
        }
        let Ok(text) = String::from_utf8(bytes) else {
            return Err(format!(
                "the root folders record {} is not text",
                self.record().display()
            ));
        };
        return match parse_root_folders(text.as_str()) {
            Ok(record) => Ok(Some(record)),
            Err(refusal) => Err(format!(
                "the root folders record {} is not one this route wrote: {refusal}",
                self.record().display()
            )),
        };
    }
}

/// One staging step's write and rename.
fn stage_the_record(
    directory: &std::fs::File,
    staging: &str,
    text: &str,
) -> Result<(), String> {
    let mut file: std::fs::File = match create_at(directory, staging, READINESS_MODE) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "the root folders record staging file `{staging}` could not be made ({error})"
            ));
        }
    };
    if let Err(error) = file.set_permissions(std::fs::Permissions::from_mode(READINESS_MODE)) {
        return Err(format!(
            "the root folders record staging file `{staging}` could not take its mode ({error})"
        ));
    }
    if let Err(error) = file.write_all(text.as_bytes()) {
        return Err(format!(
            "the root folders record staging file `{staging}` could not be written ({error})"
        ));
    }
    if let Err(error) = file.sync_all() {
        return Err(format!(
            "the root folders record staging file `{staging}` could not be synced ({error})"
        ));
    }
    if let Err(error) = rename_at(directory, staging, ROOT_FOLDERS_NAME) {
        return Err(format!(
            "the root folders record could not be renamed into place ({error})"
        ));
    }
    return match sync_directory(directory) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the readiness directory could not be synced after the root folders record was written ({error})"
        )),
    };
}

/// One directory open refusal,
/// with whether the directory was simply absent.
struct DirectoryRefusal {
    path: PathBuf,
    reason: String,
    is_absent: bool,
}

/// Open the readiness directory and prove its owner and mode.
fn open_the_directory(
    directory: &Path,
    owner: u32,
) -> Result<std::fs::File, DirectoryRefusal> {
    let text = match c_string_of(directory) {
        Ok(text) => text,
        Err(reason) => {
            return Err(DirectoryRefusal {
                path: directory.to_path_buf(),
                reason,
                is_absent: false,
            });
        }
    };
    // SAFETY: `text` is NUL-terminated and outlives the call.
    let descriptor: libc::c_int = unsafe {
        libc::open(
            text.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if descriptor < 0 {
        let error: std::io::Error = std::io::Error::last_os_error();
        return Err(DirectoryRefusal {
            path: directory.to_path_buf(),
            reason: error.to_string(),
            is_absent: error.kind() == std::io::ErrorKind::NotFound,
        });
    }
    // SAFETY: `open` returned a new descriptor that nothing else owns.
    let opened: std::fs::File = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(descriptor) });
    let facts: std::fs::Metadata = match opened.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(DirectoryRefusal {
                path: directory.to_path_buf(),
                reason: error.to_string(),
                is_absent: false,
            });
        }
    };
    if facts.uid() != owner {
        return Err(DirectoryRefusal {
            path: directory.to_path_buf(),
            reason: format!(
                "is owned by user {}, and this route requires user {owner}",
                facts.uid()
            ),
            is_absent: false,
        });
    }
    let permission_bits: u32 = facts.mode() & 0o7777;
    if permission_bits != READINESS_DIRECTORY_MODE {
        return Err(DirectoryRefusal {
            path: directory.to_path_buf(),
            reason: format!(
                "has mode {permission_bits:04o}, and this route requires {READINESS_DIRECTORY_MODE:04o}"
            ),
            is_absent: false,
        });
    }
    return Ok(opened);
}
