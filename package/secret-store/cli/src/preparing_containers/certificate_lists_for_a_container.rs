//! What:
//! The two lists of certificates that a container reads at `/dev/secret-store`.
//! Why:
//! A program in the container that replaces its whole list needs every authority that the image had,
//! and one that adds an authority needs only ours.
//! The image is a stranger,
//! so its list is read only when it is an ordinary file inside the image and only up to a limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function listsForAnImage(root: string, ours: string, computer: string): { ours: Uint8Array; allAndOurs: Uint8Array };
//! ```

/// What:
/// Files and folders.
/// Why:
/// The lists are read from files and written into a new folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
    Permissions,
};

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A read of a stranger's list stops after the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io::{
    self,
    Read,
};

/// What:
/// An open file that closes itself.
/// Why:
/// Linux hands it back from the call that opens a part of the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A file descriptor.
/// ```
use std::os::fd::OwnedFd;

/// What:
/// One number for each temporary file of this process.
/// Why:
/// Two containers that start at once must not write the same temporary file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextTemporaryNumber = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// What:
/// A number of a file and its permissions.
/// Why:
/// The folder is private while the lists are written,
/// and readable by the container afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    DirBuilderExt,
    PermissionsExt,
};

/// What:
/// The types for paths.
/// Why:
/// The image folder and the two list files have paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Opening a folder or file with chosen flags.
/// `rustix` calls Linux directly and takes flags that the standard library does not offer.
/// Why:
/// A link must never be followed out of the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, constants } from 'node:fs';
/// ```
use rustix::fs::{
    FileType,
    Mode,
    OFlags,
    ResolveFlags,
    fstat,
    open,
    openat2,
};

/// What:
/// Replacing a file at once.
/// Why:
/// A second container that starts at the same moment must read a whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeInOneStep } from '../keeping_secrets_in_files/writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    write_in_one_step,
};

/// What:
/// The removal of old folders nobody holds.
/// Why:
/// The next container removes folders that a container which never started left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeOldFoldersNobodyHolds } from '../certificate_folder_of_a_container/locks_and_stale_folders_of_certificates.ts';
/// ```
use crate::certificate_folder_of_a_container::locks_and_stale_folders_of_certificates::remove_old_folders_nobody_holds;

/// What:
/// The files in which an image keeps its list of certificate authorities,
/// written relative to the root of the image.
/// Why:
/// These are the places the usual distributions use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTS_IN_AN_IMAGE = ['etc/ssl/certs/ca-certificates.crt' /* ... */];
/// ```
const LISTS_IN_AN_IMAGE: [&str; 4] = [
    "etc/ssl/certs/ca-certificates.crt",
    "etc/pki/tls/certs/ca-bundle.crt",
    "etc/ssl/cert.pem",
    "etc/ca-certificates/extracted/tls-ca-bundle.pem",
];

/// What:
/// How large a list inside an image may be.
/// A list on this computer was 173580 bytes when measured on 2026-12-27.
/// Why:
/// This leaves room for a distribution's larger list,
/// and a stranger image cannot make the command read more than this into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_LIST_LIMIT = 1024 * 1024;
/// ```
pub(super) const IMAGE_LIST_LIMIT: u64 = 1024 * 1024;

/// What:
/// The folder inside the container where the two lists are.
/// Why:
/// The variables of a program and the mount name the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_IN_THE_CONTAINER = '/dev/secret-store';
/// ```
pub const FOLDER_IN_THE_CONTAINER: &str = "/dev/secret-store";

/// What:
/// The file inside the container with only the authority of the service.
/// Why:
/// A program that adds one authority to its own list reads this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OURS_IN_THE_CONTAINER = '/dev/secret-store/ours.pem';
/// ```
pub const OURS_IN_THE_CONTAINER: &str = "/dev/secret-store/ours.pem";

/// What:
/// The file inside the container with the image's list and ours.
/// Why:
/// A program that replaces its whole list reads this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_AND_OURS_IN_THE_CONTAINER = '/dev/secret-store/all-and-ours.pem';
/// ```
pub const ALL_AND_OURS_IN_THE_CONTAINER: &str = "/dev/secret-store/all-and-ours.pem";

/// What:
/// The names of the two files in the folder on this computer.
/// Why:
/// The mount shows them under these names inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OURS_FILE = 'ours.pem', ALL_AND_OURS_FILE = 'all-and-ours.pem';
/// ```
const OURS_FILE: &str = "ours.pem";
/// What:
/// The name of the file with the image's authorities and ours.
/// Why:
/// The mount shows it under this name inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_AND_OURS_FILE = 'all-and-ours.pem';
/// ```
const ALL_AND_OURS_FILE: &str = "all-and-ours.pem";

/// What:
/// The counter that gives each temporary file of this process its own name.
/// Why:
/// A name already used by another write would fail while that write is in progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextTemporaryNumber = 0n;
/// ```
static NEXT_TEMPORARY_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// The counter that gives each container its own certificate folder.
/// Why:
/// Two containers that start at once must not share a folder,
/// because each door removes its own folder when its container ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// The two lists as bytes.
/// Why:
/// Both files are written from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTwoLists = { ours: Uint8Array; allAndOurs: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheTwoLists {
    /// Only the authority of the service.
    pub ours: Vec<u8>,
    /// The image's authorities and ours.
    pub all_and_ours: Vec<u8>,
}

/// What:
/// Reads the list of an image and adds ours,
/// or uses the list of this computer when the image has none.
/// `ours` is the file with only our authority,
/// and `computer` is the file with the authorities of this computer and ours.
/// Why:
/// A build step may install its own list and use it in the same line,
/// so the list of the image counts when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsForAnImage(root: string, ours: string, computer: string): TheTwoLists
/// ```
pub fn lists_for_an_image(
    root: &Path,
    ours: &Path,
    computer: &Path,
) -> Result<TheTwoLists, String> {
    let ours_bytes: Vec<u8> = fs::read(ours)
        .map_err(|problem| return format!("{} cannot be read: {problem}", ours.display()))?;
    let all_and_ours: Vec<u8> = match list_of_the_image(root)? {
        Some(from_image) => joined_with_ours(&from_image, &ours_bytes),
        None => fs::read(computer).map_err(|problem| {
            return format!("{} cannot be read: {problem}", computer.display());
        })?,
    };
    return Ok(TheTwoLists {
        ours: ours_bytes,
        all_and_ours,
    });
}

/// What:
/// Puts an image's list in front of ours.
/// Why:
/// Both are blocks of PEM text,
/// and a newline between them keeps the last block of the image whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const joinedWithOurs = (image: Uint8Array, ours: Uint8Array) => concat([image, image.endsWith('\n') ? '' : '\n', ours]);
/// ```
fn joined_with_ours(
    image: &[u8],
    ours: &[u8],
) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::with_capacity(image.len() + ours.len() + 1);
    all.extend_from_slice(image);
    if !image.is_empty() && !image.ends_with(b"\n") {
        all.push(b'\n');
    }
    all.extend_from_slice(ours);
    return all;
}

/// What:
/// Reads the first usable list that an image holds.
/// `None` means that the image has none of the usual ones that can be read.
/// Why:
/// A strange place at one name is passed over,
/// and without any the list of this computer counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listOfTheImage(root: string): Uint8Array | undefined
/// ```
fn list_of_the_image(root: &Path) -> Result<Option<Vec<u8>>, String> {
    let root_folder: OwnedFd = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(|problem| {
        return format!(
            "the image folder {} cannot be opened: {problem}",
            root.display()
        );
    })?;
    for relative in LISTS_IN_AN_IMAGE {
        if let Some(list) = read_inside(&root_folder, relative) {
            return Ok(Some(list));
        }
    }
    return Ok(None);
}

/// What:
/// Reads one file inside the image with `openat2` and `RESOLVE_IN_ROOT`.
/// `None` means that the place is missing,
/// is not an ordinary file,
/// is too large or cannot be read.
/// Why:
/// Linux resolves the whole path and every link inside the image folder,
/// so no link can lead out of the image or to a magic file such as `/proc/self/mem`,
/// and a strange place lets the next name be tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readInside(rootFd: number, relative: string): Uint8Array | undefined
/// ```
fn read_inside(
    root_fd: &OwnedFd,
    relative: &str,
) -> Option<Vec<u8>> {
    // What:
    // `openat2` takes the folder and the relative name,
    // and `ResolveFlags` makes Linux follow links only inside that folder.
    // Why:
    // The usual lists are links in images of Arch, CachyOS and Fedora.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openat2(rootFd, relative, { resolve: RESOLVE_IN_ROOT | RESOLVE_NO_MAGICLINKS });
    // ```
    let opened: OwnedFd = match openat2(
        root_fd,
        relative,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::IN_ROOT | ResolveFlags::NO_MAGICLINKS,
    ) {
        Ok(opened) => opened,
        Err(_) => return None,
    };
    // What:
    // `fstat` reads the type and size of the already opened file.
    // Why:
    // Checking the opened file avoids a second look at a name that changed in between.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const details = fstatSync(opened);
    // ```
    let details = match fstat(&opened) {
        Ok(details) => details,
        Err(_) => return None,
    };
    if FileType::from_raw_mode(details.st_mode) != FileType::RegularFile {
        return None;
    }
    let size: u64 = u64::try_from(details.st_size).unwrap_or(u64::MAX);
    if size > IMAGE_LIST_LIMIT {
        return None;
    }
    let mut list_file: File = File::from(opened);
    let mut bytes: Vec<u8> = Vec::new();
    if list_file
        .by_ref()
        .take(IMAGE_LIST_LIMIT + 1)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return None;
    }
    if bytes.len() as u64 > IMAGE_LIST_LIMIT {
        return None;
    }
    // What:
    // `Some(bytes)` wraps the read list as present; no trailing semicolon returns it.
    // Why:
    // The caller takes the first list that is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return Some(bytes);
}

/// What:
/// The folder in which the folder of certificates is made.
/// Why:
/// The runtime folder of the person is in memory,
/// and never in their home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderBase = (uid: number) => `/run/user/${uid}`;
/// ```
pub fn folder_base(uid: u32) -> PathBuf {
    return PathBuf::from(format!("/run/user/{uid}"));
}

/// What:
/// Makes a new folder for one container and puts the two lists in it.
/// Why:
/// The container mounts this folder at `/dev/secret-store`,
/// and the door removes it when that container ends,
/// so each container gets a folder of its own.
/// Old folders that nobody holds are removed first,
/// which clears the folder of a container that never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFolderWithLists(base: string, lists: TheTwoLists): string
/// ```
pub fn make_folder_for_one_container(
    base: &Path,
    lists: &TheTwoLists,
) -> Result<PathBuf, String> {
    if !base.is_dir() {
        return Err(format!("{} is not there", base.display()));
    }
    remove_old_folders_nobody_holds(base)?;
    let folder: PathBuf = folder_for_one_container(base);
    match fs::symlink_metadata(&folder) {
        Ok(details) if details.file_type().is_dir() => {
            if lists_are_there(&folder, lists)? {
                return Ok(folder);
            }
        }
        Ok(_) => {
            return Err(format!("{} is not a folder", folder.display()));
        }
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            match fs::DirBuilder::new().mode(0o700).create(&folder) {
                Ok(()) => {}
                Err(create_problem) if create_problem.kind() == io::ErrorKind::AlreadyExists => {}
                Err(create_problem) => {
                    return Err(format!(
                        "{} cannot be made: {create_problem}",
                        folder.display()
                    ));
                }
            }
        }
        Err(problem) => {
            return Err(format!(
                "{} cannot be looked at: {problem}",
                folder.display()
            ));
        }
    }
    let written: Result<(), String> = write_lists(&folder, lists);
    let made_readable: Result<(), String> = match written {
        Ok(()) => fs::set_permissions(&folder, Permissions::from_mode(0o755)).map_err(|problem| {
            return format!("{} cannot be made readable: {problem}", folder.display());
        }),
        Err(problem) => Err(problem),
    };
    made_readable?;
    return Ok(folder);
}

/// What:
/// The folder for one container in which the two lists are made.
/// Why:
/// The name carries the process number and the counter of the hook,
/// so two containers with the same lists never share a folder.
/// No hash of the lists is needed for the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderForOneContainer = (base: string) => join(base, `secret-store-certificates-${process.pid}-${counter++}`);
/// ```
fn folder_for_one_container(base: &Path) -> PathBuf {
    // What:
    // `fetch_add` takes one number for this folder and leaves the next for another container.
    // Why:
    // Two containers prepared by one hook process must not share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = nextFolderNumber++;
    // ```
    let number: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
    return base.join(format!(
        "secret-store-certificates-{}-{number}",
        std::process::id()
    ));
}

/// What:
/// Whether the folder already has both lists with these bytes.
/// Why:
/// A second start with the same image has nothing to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsAreThere(folder: string, lists: TheTwoLists): boolean
/// ```
fn lists_are_there(
    folder: &Path,
    lists: &TheTwoLists,
) -> Result<bool, String> {
    for (name, expected) in [
        (OURS_FILE, lists.ours.as_slice()),
        (ALL_AND_OURS_FILE, lists.all_and_ours.as_slice()),
    ] {
        let path: PathBuf = folder.join(name);
        match fs::read(&path) {
            Ok(bytes) if bytes == expected => {}
            Ok(_) => return Ok(false),
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(problem) => {
                return Err(format!("{} cannot be read: {problem}", path.display()));
            }
        }
    }
    return Ok(true);
}

/// What:
/// Writes both lists with permissions that every program in the container can read.
/// Why:
/// A second container that starts at the same moment must read a whole list,
/// so each file is written under a temporary name and moved into place at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLists(folder: string, lists: TheTwoLists): void
/// ```
fn write_lists(
    folder: &Path,
    lists: &TheTwoLists,
) -> Result<(), String> {
    let _ours: PathBuf = write_a_file_in_the_folder(folder, OURS_FILE, &lists.ours)?;
    let _all_and_ours: PathBuf =
        write_a_file_in_the_folder(folder, ALL_AND_OURS_FILE, &lists.all_and_ours)?;
    return Ok(());
}

/// What:
/// Makes an empty file in the folder with the certificates.
/// Why:
/// A container without names or hosts still gets its door,
/// with an empty file in place of the missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeEmptyFileInTheFolder(folder: string, name: string): string
/// ```
pub fn make_empty_file_in_the_folder(
    folder: &Path,
    name: &str,
) -> Result<PathBuf, String> {
    return write_a_file_in_the_folder(folder, name, &[]);
}

/// What:
/// Writes one file in the folder under a temporary name and moves it into place at once.
/// Why:
/// Another container can read the folder at any moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAFileInTheFolder(folder: string, name: string, contents: Uint8Array): string
/// ```
fn write_a_file_in_the_folder(
    folder: &Path,
    name: &str,
    contents: &[u8],
) -> Result<PathBuf, String> {
    let path: PathBuf = folder.join(name);
    // What:
    // `fetch_add` takes one number for this file and leaves the next for another write.
    // Why:
    // The temporary file must not collide with one that another container is writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = nextTemporaryNumber++;
    // ```
    let number: u64 = NEXT_TEMPORARY_NUMBER.fetch_add(1, Ordering::Relaxed);
    let temporary_name: String = format!(".{name}.new-{}-{number}", std::process::id());
    let temporary: PathBuf = folder.join(temporary_name);
    write_in_one_step(
        &path,
        &temporary,
        contents,
        Access {
            mode: 0o644,
            group: None,
        },
    )
    .map_err(|problem| return format!("{} cannot be written: {problem}", path.display()))?;
    return Ok(path);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // certificate_lists_for_a_container.unit.test.ts
/// ```
#[cfg(test)]
#[path = "certificate_lists_for_a_container_tests.rs"]
mod tests;
