//! What:
//!  The record the root half writes beside the v1 readiness record:
//!  whether it could make and use every folder this release needs,
//!  the detail when it could not,
//!  its own file and its atomic publish.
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
    READINESS_DIRECTORY_MODE,
    READINESS_MODE,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_calls::{
    c_string_of,
    create_at,
    open_receipt_at,
    rename_at,
    sync_directory,
    unlink_at,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::make_and_prove;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_folders_record_text::{
    MAXIMUM_ROOT_FOLDERS_BYTES,
    ROOT_FOLDERS_NAME,
    RootFoldersRecord,
    parse_root_folders,
};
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

/// The staging name's fixed prefix.
const ROOT_FOLDERS_STAGING_NAME: &str = "root-folders.staging";

/// Distinguishes the staging names of two publishes one process makes.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

/// One staging name of one publish of this process.
fn staging_name() -> String {
    let attempt: u64 = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
    return format!(
        "{ROOT_FOLDERS_STAGING_NAME}.{}.{attempt}",
        std::process::id()
    );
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
