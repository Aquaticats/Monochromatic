//! What:
//! The read of a `data.tar` stream through `tar::Archive`:
//! validating every member,
//! refusing an absolute path,
//! a `..` path,
//! a link outside,
//! a device,
//! a setuid or setgid bit,
//! a member larger than any download,
//! and a second member naming the program,
//! and returning the bytes of the one named program.
//! Why:
//! The catalog's `tar` crate reads the headers and skips the block padding;
//! the refusals stay here,
//! and the program is returned rather than written so a later refusal leaves no file behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseDataTar(reader: ReadStream, program: string): Uint8Array
//! ```

/// Imports the standard I/O types and `io::copy` used to read a member's bytes,
/// and `Read` for the tar stream the function is given.
use std::io::{
    self,
    Read,
};
/// Imports `Path` from `std::path`,
/// the borrowed path shown in every refusal sentence.
use std::path::Path;

/// Imports `Archive` and `EntryType` from `tar`,
/// the catalog's tar reader and the eight kinds of member it names.
use tar::{
    Archive,
    EntryType,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the download size bound from `super::super::http`,
/// so a member the tar header claims is larger than any download this command accepts is refused.
use super::super::http::DEFAULT_MAX_DOWNLOAD_BYTES;
/// Imports the member path and link target rules from `super::the_members_of_a_data_tar`.
use super::the_members_of_a_data_tar::{
    check_link_target,
    member_path,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Reads the whole tar stream in `reader` through `tar::Archive`,
/// validating every member and returning the bytes of the one named by `program`.
/// Why:
/// The catalog's `tar` crate reads the headers and skips the block padding;
/// this function keeps the refusals on top of it
/// (absolute path,
/// `..`,
/// links outside,
/// devices,
/// setuid,
/// twice the same target),
/// and returns the target rather than writing it so a later refusal leaves no file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDataTar(reader: ReadStream, program: string): Uint8Array
/// ```
pub(super) fn parse_data_tar(
    reader: &mut dyn Read,
    program: &str,
) -> Result<Vec<u8>, ToolchainError> {
    let mut archive: Archive<&mut dyn Read> = Archive::new(reader);
    let entries = match archive.entries() {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "data.tar cannot be read as a tar archive: {error}"
            )));
        }
    };
    let mut found: Option<Vec<u8>> = None;
    for next in entries {
        let mut entry = match next {
            Ok(entry) => entry,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "data.tar holds a member that cannot be read: {error}"
                )));
            }
        };
        let path: String = member_path(&entry.path_bytes())?;
        let mode: u32 = match entry.header().mode() {
            Ok(value) => value,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "data.tar member {} has no readable mode: {error}",
                    shown_in_a_sentence(Path::new(&path))
                )));
            }
        };
        if mode & 0o6000 != 0 {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} carries a setuid or setgid bit, which is refused",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        let entry_type: EntryType = entry.header().entry_type();
        let regular: bool = entry_type == EntryType::Regular;
        let directory: bool = entry_type == EntryType::Directory;
        let link: bool = entry_type == EntryType::Symlink || entry_type == EntryType::Link;
        if matches!(
            entry_type,
            EntryType::Char | EntryType::Block | EntryType::Fifo
        ) {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} is a device or special file, which is refused",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        if !regular && !directory && !link {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} has an unsupported tar type {:?}",
                shown_in_a_sentence(Path::new(&path)),
                entry_type
            )));
        }
        if link {
            let target = match entry.link_name() {
                Ok(Some(name)) => name,
                Ok(None) => {
                    return Err(ToolchainError::failure(format!(
                        "data.tar member {} is a link with no target",
                        shown_in_a_sentence(Path::new(&path))
                    )));
                }
                Err(error) => {
                    return Err(ToolchainError::failure(format!(
                        "data.tar member {} has an unreadable link target: {error}",
                        shown_in_a_sentence(Path::new(&path))
                    )));
                }
            };
            check_link_target(&path, &target)?;
        }
        let size: u64 = entry.size();
        if size > DEFAULT_MAX_DOWNLOAD_BYTES {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} declares {size} bytes, more than any download this command accepts",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        if regular && path == program {
            if found.is_some() {
                return Err(ToolchainError::failure(format!(
                    "data.tar holds the program {program:?} more than once"
                )));
            }
            let mut bytes: Vec<u8> = Vec::new();
            let read: u64 = match io::copy(&mut entry, &mut bytes) {
                Ok(count) => count,
                Err(error) => {
                    return Err(ToolchainError::failure(format!(
                        "the data.tar member {} is truncated or unreadable: {error}",
                        shown_in_a_sentence(Path::new(&path))
                    )));
                }
            };
            if read != size {
                return Err(ToolchainError::failure(format!(
                    "the data.tar member {} is truncated: it declares {size} bytes and holds {read}",
                    shown_in_a_sentence(Path::new(&path))
                )));
            }
            found = Some(bytes);
            continue;
        }
        let read: u64 = match io::copy(&mut entry, &mut io::sink()) {
            Ok(count) => count,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "the data.tar member {} is truncated or unreadable: {error}",
                    shown_in_a_sentence(Path::new(&path))
                )));
            }
        };
        if read != size {
            return Err(ToolchainError::failure(format!(
                "the data.tar member {} is truncated: it declares {size} bytes and holds {read}",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
    }
    let Some(bytes) = found else {
        return Err(ToolchainError::failure(format!(
            "data.tar holds no member named {program:?}"
        )));
    };
    return Ok(bytes);
}
