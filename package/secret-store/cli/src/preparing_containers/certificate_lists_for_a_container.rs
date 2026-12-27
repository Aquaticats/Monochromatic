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
    Mode,
    OFlags,
    open,
    openat,
};

/// What:
/// Random bytes from the system.
/// Why:
/// Nobody else can guess the name of the folder of certificates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomBytes } from 'node:crypto';
/// ```
use rustix::rand::{
    GetRandomFlags,
    getrandom,
};

/// What:
/// A person and their home folder.
/// Why:
/// Without a session folder the certificate folder goes into their home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// ```
use crate::places_on_this_computer::a_person::Person;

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
const ALL_AND_OURS_FILE: &str = "all-and-ours.pem";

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
        None => fs::read(computer)
            .map_err(|problem| return format!("{} cannot be read: {problem}", computer.display()))?,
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
/// Reads the first list that an image holds.
/// `None` means that the image has none of the usual ones.
/// Why:
/// Anything strange at a list's name is an error,
/// and then the settings of the container stay as they were.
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
        if let Some(list) = read_inside(&root_folder, root, relative)? {
            return Ok(Some(list));
        }
    }
    return Ok(None);
}

/// What:
/// Reads one file inside the image without following a link.
/// `None` means that the file is not there.
/// Why:
/// Every part of the path is opened as an ordinary folder or file,
/// so a link cannot lead out of the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readInside(rootFd: number, root: string, relative: string): Uint8Array | undefined
/// ```
fn read_inside(
    root_fd: &OwnedFd,
    root: &Path,
    relative: &str,
) -> Result<Option<Vec<u8>>, String> {
    let parts: Vec<&str> = relative.split('/').filter(|one| return !one.is_empty()).collect();
    let Some((name, folders)) = parts.split_last() else {
        return Ok(None);
    };
    let mut current: Option<OwnedFd> = None;
    for part in folders {
        let opened: Result<OwnedFd, rustix::io::Errno> = match &current {
            Some(folder) => openat(
                folder,
                *part,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::empty(),
            ),
            None => openat(
                root_fd,
                *part,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::empty(),
            ),
        };
        match opened {
            Ok(folder) => current = Some(folder),
            Err(problem) if is_missing(problem) => return Ok(None),
            Err(problem) => {
                return Err(format!(
                    "the list {relative} in the image {} is not an ordinary file: {problem}",
                    root.display()
                ));
            }
        }
    }
    let parent: &OwnedFd = match &current {
        Some(folder) => folder,
        None => root_fd,
    };
    let opened: OwnedFd = match openat(
        parent,
        *name,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    ) {
        Ok(opened) => opened,
        Err(problem) if is_missing(problem) => return Ok(None),
        Err(problem) => {
            return Err(format!(
                "the list {relative} in the image {} is not an ordinary file: {problem}",
                root.display()
            ));
        }
    };
    let mut list_file: File = File::from(opened);
    let details = list_file.metadata().map_err(|problem| {
        return format!(
            "the list {relative} in the image {} cannot be looked at: {problem}",
            root.display()
        );
    })?;
    let size: u64 = details.len();
    if !details.is_file() {
        return Err(format!(
            "the list {relative} in the image {} is not an ordinary file",
            root.display()
        ));
    }
    if size > IMAGE_LIST_LIMIT {
        return Err(format!(
            "the list {relative} in the image {} is {size} bytes, more than the {IMAGE_LIST_LIMIT} bytes allowed",
            root.display()
        ));
    }
    let mut bytes: Vec<u8> = Vec::new();
    list_file
        .by_ref()
        .take(IMAGE_LIST_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|problem| {
            return format!(
                "the list {relative} in the image {} cannot be read: {problem}",
                root.display()
            );
        })?;
    if size > IMAGE_LIST_LIMIT || bytes.len() as u64 > IMAGE_LIST_LIMIT {
        return Err(format!(
            "the list {relative} in the image {} grew past the {IMAGE_LIST_LIMIT} bytes allowed",
            root.display()
        ));
    }
    return Ok(Some(bytes));
}

/// What:
/// Whether Linux says that the name is not there.
/// Why:
/// A missing list is ordinary and lets the next name be tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMissing = (problem: Errno) => problem === ENOENT;
/// ```
fn is_missing(problem: rustix::io::Errno) -> bool {
    return io::Error::from(problem).kind() == io::ErrorKind::NotFound;
}

/// What:
/// The folder in which the folder of certificates is made.
/// Why:
/// A session's runtime folder is in memory,
/// and without a session the temporary folder of the system is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderBase = (uid: number) => existsSync(`/run/user/${uid}`) ? `/run/user/${uid}` : tmpdir();
/// ```
pub fn folder_base(uid: u32) -> Result<PathBuf, String> {
    let session: PathBuf = PathBuf::from(format!("/run/user/{uid}"));
    if session.is_dir() {
        return Ok(session);
    }
    let person: Person = Person::with_number(uid)?;
    return Ok(person.home.join(".cache"));
}

/// What:
/// Makes a new folder and puts the two lists in it.
/// Why:
/// The container mounts this folder at `/dev/secret-store`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFolderWithLists(base: string, lists: TheTwoLists): string
/// ```
pub fn make_folder_with_lists(
    base: &Path,
    lists: &TheTwoLists,
) -> Result<PathBuf, String> {
    if !base.is_dir() {
        fs::create_dir_all(base)
            .map_err(|problem| return format!("{} cannot be made: {problem}", base.display()))?;
    }
    let folder: PathBuf = new_folder(base)?;
    let written: Result<(), String> = write_lists(&folder, lists);
    let made_readable: Result<(), String> = match written {
        Ok(()) => fs::set_permissions(&folder, Permissions::from_mode(0o755))
            .map_err(|problem| return format!("{} cannot be made readable: {problem}", folder.display())),
        Err(problem) => Err(problem),
    };
    if let Err(problem) = made_readable {
        let _ignored = fs::remove_dir_all(&folder);
        return Err(problem);
    }
    return Ok(folder);
}

/// What:
/// Makes a new folder with a name nobody can guess.
/// Why:
/// Another program must not put a false list in the folder before the container uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newFolder(base: string): string
/// ```
fn new_folder(base: &Path) -> Result<PathBuf, String> {
    let mut random: [u8; 8] = [0; 8];
    let mut filled: usize = 0;
    while filled < random.len() {
        filled += getrandom(&mut random[filled..], GetRandomFlags::empty())
            .map_err(|problem| return format!("random bytes cannot be read: {problem}"))?;
    }
    let mut suffix: String = String::new();
    for byte in random {
        suffix.push_str(&format!("{byte:02x}"));
    }
    let folder: PathBuf = base.join(format!("secret-store-certificates-{suffix}"));
    let made: io::Result<()> = fs::DirBuilder::new().mode(0o700).create(&folder);
    return match made {
        Ok(()) => Ok(folder),
        Err(problem) => Err(format!("{} cannot be made: {problem}", folder.display())),
    };
}

/// What:
/// Writes both lists with permissions that every program in the container can read.
/// Why:
/// The container may run as somebody other than its administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLists(folder: string, lists: TheTwoLists): void
/// ```
fn write_lists(
    folder: &Path,
    lists: &TheTwoLists,
) -> Result<(), String> {
    for (name, contents) in [
        (OURS_FILE, lists.ours.as_slice()),
        (ALL_AND_OURS_FILE, lists.all_and_ours.as_slice()),
    ] {
        let path: PathBuf = folder.join(name);
        fs::write(&path, contents)
            .map_err(|problem| return format!("{} cannot be written: {problem}", path.display()))?;
        fs::set_permissions(&path, Permissions::from_mode(0o644))
            .map_err(|problem| return format!("{} cannot be made readable: {problem}", path.display()))?;
    }
    return Ok(());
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
