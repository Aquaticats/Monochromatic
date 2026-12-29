//! What:
//!  The files of the commit the add checks out,
//!  and whether one path on disk equals the file the commit records there.
//! Why:
//!  A resumed fill compares the clone with the capture taken before the first restore,
//!  so every tracked file the first restore wrote differs from the capture in its facts;
//!  a path that equals the commit being checked out was written by the restore and is nobody's work.
//!  The commit's tree is read in process,
//!  without starting Git,
//!  and a file's bytes are hashed as a blob in one linear pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const files = commitFilesOf(input, format);
//! const restored = sameAsCommit(parent, name, meta, path, files, format);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    read_link_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_file_at;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::parse_commit;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::flatten_tree;
use sha1::Digest as _;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// One entry of the commit the add checks out.
/// Why:
///  A path that equals this entry was written by the restore and is nobody's work.
struct CommitFile {
    /// The mode the tree records.
    mode: u32,
    /// The blob the tree records.
    id: Vec<u8>,
}

/// The streaming hash of one file's bytes as a Git blob.
/// Why:
///  A restored file may be large,
///  and its bytes are hashed in pieces without holding them all.
enum BlobHasher {
    /// SHA-1 for a sha1 repository.
    Sha1(sha1::Sha1),
    /// SHA-256 for a sha256 repository.
    Sha256(sha2::Sha256),
}

impl BlobHasher {
    /// Hash the file's bytes with the repository's format.
    fn for_format(format: ObjectFormat) -> BlobHasher {
        return match format {
            ObjectFormat::Sha1 => BlobHasher::Sha1(sha1::Sha1::new()),
            ObjectFormat::Sha256 => BlobHasher::Sha256(sha2::Sha256::new()),
        };
    }

    /// Add bytes to the hash.
    fn update(
        &mut self,
        bytes: &[u8],
    ) {
        match self {
            BlobHasher::Sha1(hasher) => hasher.update(bytes),
            BlobHasher::Sha256(hasher) => hasher.update(bytes),
        }
    }

    /// Finish the hash as the object name's bytes.
    fn finish(self) -> Vec<u8> {
        return match self {
            BlobHasher::Sha1(hasher) => hasher.finalize().to_vec(),
            BlobHasher::Sha256(hasher) => hasher.finalize().to_vec(),
        };
    }
}

/// The object name of one open file's bytes as a blob.
/// Why:
///  The blob header carries the file's length and the bytes are read in one linear pass.
fn blob_name_of_file(
    file: std::fs::File,
    len: u64,
    format: ObjectFormat,
) -> std::io::Result<Vec<u8>> {
    let mut hasher: BlobHasher = BlobHasher::for_format(format);
    hasher.update(format!("blob {len}\0").as_bytes());
    let mut reader: std::io::BufReader<std::fs::File> = std::io::BufReader::new(file);
    let mut buffer: [u8; 64 * 1024] = [0; 64 * 1024];
    let mut seen: u64 = 0;
    loop {
        let read: usize = std::io::Read::read(&mut reader, &mut buffer)?;
        if read == 0 {
            break;
        }
        seen += read as u64;
        hasher.update(&buffer[..read]);
    }
    if seen != len {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the file changed length while it was read",
        ));
    }
    return Ok(hasher.finish());
}

/// What:
///  The commit the add checks out,
///  whose files are read at the first question and never when nobody asks.
/// Why:
///  An ordinary add finds no path that differs,
///  and a commit names every tracked file of the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheCommitCheckedOut { #files; files() { return this.#files ??= read(commonDir, head, format); } }
/// ```
pub(super) struct TheCommitCheckedOut<'a> {
    /// The repository's common Git directory.
    common_dir: &'a Path,
    /// The commit the new worktree's `HEAD` names.
    head: &'a str,
    /// The hash the repository names its objects by.
    format: ObjectFormat,
    /// The files of the commit by repository path,
    /// once somebody asked.
    files: std::cell::OnceCell<HashMap<Vec<u8>, CommitFile>>,
}

impl<'a> TheCommitCheckedOut<'a> {
    /// The commit `head` of the repository at `common_dir`,
    /// not read yet.
    pub(super) fn of(
        common_dir: &'a Path,
        head: &'a str,
        format: ObjectFormat,
    ) -> TheCommitCheckedOut<'a> {
        return TheCommitCheckedOut {
            common_dir,
            head,
            format,
            files: std::cell::OnceCell::new(),
        };
    }

    /// The commit's files by repository path,
    /// read once.
    fn files(&self) -> &HashMap<Vec<u8>, CommitFile> {
        return self
            .files
            .get_or_init(|| return commit_files_of(self.common_dir, self.head, self.format));
    }
}

/// Every file of the commit `head`,
/// by repository path.
/// Why:
///  A path whose bytes equal this file is the restore's own write and not a person's work.
fn commit_files_of(
    common_dir: &Path,
    head: &str,
    format: ObjectFormat,
) -> HashMap<Vec<u8>, CommitFile> {
    let mut files: HashMap<Vec<u8>, CommitFile> = HashMap::new();
    let Some(database) = ObjectDatabase::open_of_the_repository_alone(common_dir, None, format)
    else {
        return files;
    };
    let Some(commit_id) = from_hex(head.trim().as_bytes(), format) else {
        return files;
    };
    let Some(commit) = database.read(commit_id.as_slice()) else {
        return files;
    };
    let Some(fields) = parse_commit(commit.bytes.as_slice(), format) else {
        return files;
    };
    let Some(entries) = flatten_tree(&database, fields.tree.as_slice(), format) else {
        return files;
    };
    for entry in entries {
        files.insert(
            entry.path,
            CommitFile {
                mode: entry.mode,
                id: entry.id,
            },
        );
    }
    return files;
}

/// Whether one entry below `parent` holds what the commit records at `path`.
/// Why:
///  The kind,
///  the executable bit and the bytes must all match the commit for nobody to have written it.
pub(super) fn same_as_commit(
    parent: &std::fs::File,
    name: &OsStr,
    meta: &std::fs::Metadata,
    path: &[u8],
    commit: &TheCommitCheckedOut<'_>,
) -> bool {
    let Some(committed) = commit.files().get(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        if committed.mode & 0o170_000 != 0o120_000 {
            return false;
        }
        let Ok(target) = read_link_at(parent, name) else {
            return false;
        };
        return blob_name(target.as_os_str().as_bytes(), commit.format) == committed.id;
    }
    if !meta.file_type().is_file() || committed.mode & 0o170_000 != 0o100_000 {
        return false;
    }
    if ((meta.mode() & 0o100) != 0) != ((committed.mode & 0o100) != 0) {
        return false;
    }
    let Ok(file) = open_file_at(parent, name) else {
        return false;
    };
    let Ok(id) = blob_name_of_file(file, meta.len(), commit.format) else {
        return false;
    };
    return id == committed.id;
}

/// Whether the entry at `path` below `root` equals the commit being checked out.
/// Why:
///  A listed path is reached from the snapshot's root without following a link.
pub(super) fn same_as_commit_at(
    root: &std::fs::File,
    path: &[u8],
    commit: &TheCommitCheckedOut<'_>,
) -> bool {
    if !commit.files().contains_key(path) {
        return false;
    }
    let Ok(names) = plain_components(Path::new(OsStr::from_bytes(path))) else {
        return false;
    };
    let Some((name, parents)) = names.split_last() else {
        return false;
    };
    let Ok(mut chain) = DirectoryChain::new(root) else {
        return false;
    };
    let Ok(parent) = chain.directory(parents) else {
        return false;
    };
    let Ok(meta) = entry_metadata_at(parent, name.as_os_str()) else {
        return false;
    };
    return same_as_commit(parent, name.as_os_str(), &meta, path, commit);
}
