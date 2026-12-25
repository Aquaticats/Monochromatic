//! What:
//! The `ar` container of a Debian package:
//! its magic,
//! each member header and the member's extent in the file,
//! and the one `data.tar` member a package must hold.
//! Why:
//! A Debian package is an `ar` archive,
//! and its member headers say where each `data.tar` member starts and how long it is;
//! a header that declares a member past the end of the file,
//! a BSD long name,
//! a second `data.tar` or a compression this reader does not know
//! is refused here before any of its bytes are read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readArMembers(deb: string): ArMember[]
//! function theDataMember(deb: string): ArMember
//! ```

/// Imports `File` from `std::fs` for opening the package.
use std::fs::File;
/// Imports the standard I/O traits and types:
/// `Read` for `read_up_to`,
/// and `Seek` and `SeekFrom` for walking the `ar` members.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Imports `Path` from `std::path`,
/// the borrowed path of the package file.
use std::path::Path;

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The size of one `ar` member header in bytes.
const AR_HEADER: usize = 60;
/// The size of the `ar` archive magic (`!<arch>` and a newline).
const AR_MAGIC: usize = 8;

/// One member named by an `ar` header:
/// its name without the trailing slash,
/// where its bytes start in the package file and how many bytes they are.
pub(super) struct ArMember {
    /// The member name (`data.tar.gz`).
    pub(super) name: String,
    /// The byte offset of the member's first data byte.
    pub(super) offset: u64,
    /// The member's declared size in bytes.
    pub(super) size: u64,
}

/// What:
/// Reads `buffer` fully,
/// stopping early only at end of file,
/// and returns how many bytes were read.
/// Why:
/// The `ar` reader must tell a complete header from a stream cut short,
/// which one `read` call cannot tell because a file may return fewer bytes than asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUpTo(reader: ReadStream, buffer: Uint8Array): number
/// ```
fn read_up_to(
    reader: &mut dyn Read,
    buffer: &mut [u8],
) -> Result<usize, ToolchainError> {
    let mut filled: usize = 0;
    while filled < buffer.len() {
        match reader.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read the downloaded package: {error}"
                )));
            }
        }
    }
    return Ok(filled);
}

/// The name an `ar` header holds,
/// with trailing spaces and one trailing `/` removed.
fn ar_member_name(field: &[u8]) -> String {
    let mut end: usize = field.len();
    while end > 0 && field[end - 1] == b' ' {
        end -= 1;
    }
    if end > 0 && field[end - 1] == b'/' {
        end -= 1;
    }
    return String::from_utf8_lossy(&field[..end]).to_string();
}

/// A decimal field of an `ar` header,
/// trimmed of spaces and NUL bytes.
fn ar_decimal_field(
    field: &[u8],
    member: &str,
) -> Result<u64, ToolchainError> {
    let mut start: usize = 0;
    let mut end: usize = field.len();
    while start < end && (field[start] == b' ' || field[start] == 0) {
        start += 1;
    }
    while end > start && (field[end - 1] == b' ' || field[end - 1] == 0) {
        end -= 1;
    }
    let text: String = String::from_utf8_lossy(&field[start..end]).to_string();
    return match text.parse::<u64>() {
        Ok(value) => Ok(value),
        Err(_) => Err(ToolchainError::failure(format!(
            "the package's ar header for {member:?} holds no size"
        ))),
    };
}

/// What:
/// Lists every member of the `ar` archive at `deb`,
/// checking its header magic and that every declared member lies inside the file.
/// Why:
/// An `ar` header may declare a member larger than the file holds,
/// which is a truncated download or a crafted package and must be refused before its bytes are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readArMembers(deb: string): ArMember[]
/// ```
fn read_ar_members(deb: &Path) -> Result<Vec<ArMember>, ToolchainError> {
    let mut file: File = match File::open(deb) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(deb)
            )));
        }
    };
    let file_length: u64 = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the size of {}: {error}",
                shown_in_a_sentence(deb)
            )));
        }
    };
    let mut magic: [u8; AR_MAGIC] = [0; AR_MAGIC];
    if read_up_to(&mut file, &mut magic)? < AR_MAGIC || &magic != b"!<arch>\n" {
        return Err(ToolchainError::failure(format!(
            "{} is not an ar archive, so it is not a Debian package",
            shown_in_a_sentence(deb)
        )));
    }
    let mut members: Vec<ArMember> = Vec::new();
    loop {
        let header_offset: u64 = match file.stream_position() {
            Ok(position) => position,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read {}: {error}",
                    shown_in_a_sentence(deb)
                )));
            }
        };
        let mut header: [u8; AR_HEADER] = [0; AR_HEADER];
        let read: usize = read_up_to(&mut file, &mut header)?;
        if read == 0 {
            break;
        }
        if read < AR_HEADER {
            return Err(ToolchainError::failure(format!(
                "{} holds a truncated ar header at byte {header_offset}",
                shown_in_a_sentence(deb)
            )));
        }
        if header[AR_HEADER - 2] != b'`' || header[AR_HEADER - 1] != b'\n' {
            return Err(ToolchainError::failure(format!(
                "{} holds an ar header with a wrong ending at byte {header_offset}",
                shown_in_a_sentence(deb)
            )));
        }
        let name: String = ar_member_name(&header[0..16]);
        if name.starts_with("#1/") {
            return Err(ToolchainError::failure(format!(
                "{} uses a BSD ar long name, which this reader does not read",
                shown_in_a_sentence(deb)
            )));
        }
        let size: u64 = ar_decimal_field(&header[48..58], &name)?;
        let data_offset: u64 = header_offset + AR_HEADER as u64;
        let data_end: u64 = data_offset + size;
        let padding: u64 = size % 2;
        if data_end > file_length || data_end + padding > file_length {
            return Err(ToolchainError::failure(format!(
                "the ar member {name:?} of {} is truncated: it declares {size} bytes past byte {data_offset}",
                shown_in_a_sentence(deb)
            )));
        }
        members.push(ArMember {
            name,
            offset: data_offset,
            size,
        });
        if let Err(error) = file.seek(SeekFrom::Start(data_end + padding)) {
            return Err(ToolchainError::failure(format!(
                "cannot seek in {}: {error}",
                shown_in_a_sentence(deb)
            )));
        }
    }
    return Ok(members);
}

/// What:
/// Whether an `ar` member name is a candidate data archive (`data.tar`,
/// `data.tar.gz` and siblings).
/// Why:
/// A package must have exactly one data archive;
/// a second one could carry a second program the first would hide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDataMemberName(name: string): boolean { return name === 'data.tar' || name.startsWith('data.tar.'); }
/// ```
fn is_data_member_name(name: &str) -> bool {
    return name == "data.tar" || name.starts_with("data.tar.");
}

/// What:
/// The one data member of a package,
/// refusing a package with none or with more than one,
/// and refusing a compression this reader does not know.
/// Why:
/// The caller reads the single program from the data archive,
/// and a second `data.tar` makes which one is meant ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDataMember(deb: string): ArMember
/// ```
pub(super) fn the_data_member(deb: &Path) -> Result<ArMember, ToolchainError> {
    let members: Vec<ArMember> = read_ar_members(deb)?;
    let mut data_names: Vec<String> = Vec::new();
    let mut chosen: Option<ArMember> = None;
    for member in members {
        if !is_data_member_name(&member.name) {
            continue;
        }
        data_names.push(member.name.clone());
        if chosen.is_none() {
            chosen = Some(member);
        }
    }
    if data_names.is_empty() {
        return Err(ToolchainError::failure(format!(
            "{} holds no data.tar member",
            shown_in_a_sentence(deb)
        )));
    }
    if data_names.len() > 1 {
        return Err(ToolchainError::failure(format!(
            "{} holds more than one data.tar member ({})",
            shown_in_a_sentence(deb),
            data_names.join(", ")
        )));
    }
    let Some(member) = chosen else {
        return Err(ToolchainError::failure(format!(
            "{} holds no data.tar member",
            shown_in_a_sentence(deb)
        )));
    };
    if member.name == "data.tar.zst" {
        return Err(ToolchainError::failure(format!(
            "{} holds data.tar.zst, which this tool refuses by name: zstd is not unpacked",
            shown_in_a_sentence(deb)
        )));
    }
    let supported: bool = matches!(
        member.name.as_str(),
        "data.tar" | "data.tar.gz" | "data.tar.xz"
    );
    if !supported {
        return Err(ToolchainError::failure(format!(
            "{} holds {}, whose compression this tool does not unpack",
            shown_in_a_sentence(deb),
            member.name
        )));
    }
    return Ok(member);
}
