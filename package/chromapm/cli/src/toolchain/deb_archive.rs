//! What:
//! Reading one named program out of a Debian package (`.deb`):
//! the outer `ar` archive and its `data.tar` member,
//! compressed as gzip,
//! xz,
//! zstd or not at all.
//! Why:
//! A Debian package is an `ar` archive whose `data.tar` is a tar of the files to install.
//! The project decided nothing is installed into the system,
//! no `dpkg` is run and no package script is run,
//! so this module reads the `ar` headers itself and reads the tar stream itself,
//! refusing every member that could leave the version directory or carry a setuid bit or device.
//! No ar crate is in `rust-catalog.toml`,
//! and xz and zstd have no approved decoder crate
//! (`install_support/the_archive_an_installer_unpacks.rs` says the same for archives),
//! so gzip uses `flate2` and xz and zstd use the system programs of those names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deb_archive.ts
//! export function unpackDeb(deb: string, into: string, program: string, binName: string): void; // throws
//! ```

/// Imports `GzDecoder` from `flate2::read`.
use flate2::read::GzDecoder;
/// Imports `fs` from `std`,
/// the module that writes the extracted program and removes a temporary member.
use std::fs;
/// Imports `File` from `std::fs` for opening the package and the temporary member.
use std::fs::File;
/// Imports the standard I/O traits and types:
/// `Read` for the tar stream,
/// `Seek` and `SeekFrom` for walking the `ar` members,
/// and `Take` for bounding a member to its declared size.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed and owned paths this module reads and builds.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process types used to start `xz` or `zstd` for a compressed data archive.
use std::process::{
    Child,
    ChildStderr,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the download size bound from `super::http`,
/// so a member the tar header claims is larger than any download this command accepts is refused.
use super::http::DEFAULT_MAX_DOWNLOAD_BYTES;
/// Imports `make_executable` from `super::install_support`,
/// the one place a file gets its execute bit.
use super::install_support::make_executable;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The size of one tar block in bytes.
const TAR_BLOCK: usize = 512;
/// The size of one `ar` member header in bytes.
const AR_HEADER: usize = 60;
/// The size of the `ar` archive magic (`!<arch>` and a newline).
const AR_MAGIC: usize = 8;
/// The size of the chunk `skip_exact` reads to discard a member's bytes.
const SKIP_CHUNK: usize = 8192;

/// One member named by an `ar` header:
/// its name without the trailing slash,
/// where its bytes start in the package file and how many bytes they are.
struct ArMember {
    /// The member name (`data.tar.gz`).
    name: String,
    /// The byte offset of the member's first data byte.
    offset: u64,
    /// The member's declared size in bytes.
    size: u64,
}

/// What:
/// Reads `buffer` fully,
/// stopping early only at end of file,
/// and returns how many bytes were read.
/// Why:
/// The `ar` and tar readers both need to tell a complete block from a stream cut short,
/// which one `read` call cannot tell because a pipe or file may return fewer bytes than asked.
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

/// What:
/// Reads exactly `count` bytes from `reader`.
/// Why:
/// A tar member's content and its block padding have declared lengths,
/// and a stream that ends in the middle is a truncated member that must be refused rather than installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read_exact(reader: ReadStream, count: number, what: string): Uint8Array
/// ```
fn read_exact_bytes(
    reader: &mut dyn Read,
    count: usize,
    what: &str,
) -> Result<Vec<u8>, ToolchainError> {
    let mut bytes: Vec<u8> = vec![0; count];
    let filled: usize = read_up_to(reader, &mut bytes)?;
    if filled < count {
        return Err(ToolchainError::failure(format!(
            "the data.tar member {what} is truncated"
        )));
    }
    return Ok(bytes);
}

/// What:
/// Discards exactly `count` bytes from `reader`.
/// Why:
/// Every member this route does not extract still has to be read through,
/// so a truncated member of any name is noticed and a later header is read at its block boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skip_exact(reader: ReadStream, count: number, what: string): void
/// ```
fn skip_exact(
    reader: &mut dyn Read,
    count: u64,
    what: &str,
) -> Result<(), ToolchainError> {
    let mut remaining: u64 = count;
    let mut buffer: [u8; SKIP_CHUNK] = [0; SKIP_CHUNK];
    while remaining > 0 {
        let wanted: usize = if remaining < SKIP_CHUNK as u64 {
            remaining as usize
        } else {
            SKIP_CHUNK
        };
        let filled: usize = read_up_to(reader, &mut buffer[..wanted])?;
        if filled < wanted {
            return Err(ToolchainError::failure(format!(
                "the data.tar member {what} is truncated"
            )));
        }
        remaining -= filled as u64;
    }
    return Ok(());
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
fn the_data_member(deb: &Path) -> Result<ArMember, ToolchainError> {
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
    let supported: bool = matches!(
        member.name.as_str(),
        "data.tar" | "data.tar.gz" | "data.tar.xz" | "data.tar.zst"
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

/// What:
/// The decompressed bytes of a package's `data.tar`,
/// either a decoder reading the package file directly or the standard output of `xz` or `zstd`.
/// Why:
/// The tar reader needs one stream of bytes;
/// the gzip decoder comes from `flate2`,
/// while xz and zstd are started as processes because no decoder crate for them is approved.
enum DataStream {
    /// A gzip stream decoded by `flate2`,
    /// bounded to the member's declared size.
    Gz(GzDecoder<io::Take<File>>),
    /// An uncompressed `data.tar`,
    /// bounded to the member's declared size.
    Plain(io::Take<File>),
    /// The standard output of `xz` or `zstd` reading a temporary copy of the member.
    Command {
        /// The started decompressor process.
        child: Child,
        /// Its standard output,
        /// read as the tar stream.
        stdout: ChildStdout,
        /// Its standard error,
        /// read once the stream ends to name a failure.
        stderr: Option<ChildStderr>,
        /// The temporary file the decompressor reads,
        /// removed when the stream ends.
        temporary: PathBuf,
        /// The program's name (`xz` or `zstd`),
        /// for the failure sentence.
        program: &'static str,
    },
}

/// The methods of `DataStream`.
impl DataStream {
    /// What:
    /// Waits for the decompressor to end and refuses a non-zero status,
    /// or does nothing for the readers over the package file.
    /// Why:
    /// `tar` may stop reading before the decompressor noticed a corrupted tail,
    /// and a process left running would keep the temporary file busy;
    /// waiting also collects the decompressor's own message for a failure sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void  // throws when xz or zstd failed
    /// ```
    fn finish(self) -> Result<(), ToolchainError> {
        match self {
            DataStream::Gz(_decoder) => return Ok(()),
            DataStream::Plain(_reader) => return Ok(()),
            DataStream::Command {
                mut child,
                stdout,
                stderr,
                temporary,
                program,
            } => {
                drop(stdout);
                let mut errors: Vec<u8> = Vec::new();
                if let Some(mut stream) = stderr {
                    let _ = stream.read_to_end(&mut errors);
                }
                let status = child.wait();
                let _ = fs::remove_file(&temporary);
                return match status {
                    Ok(exit) if exit.success() => Ok(()),
                    Ok(exit) => Err(ToolchainError::failure(format!(
                        "{program} failed while decompressing data.tar: {exit}: {}",
                        String::from_utf8_lossy(&errors)
                    ))),
                    Err(error) => Err(ToolchainError::failure(format!(
                        "cannot wait for {program} while decompressing data.tar: {error}"
                    ))),
                };
            }
        }
    }
}

/// `Read` for `DataStream`,
/// so the tar reader needs no knowledge of how the bytes were compressed.
impl Read for DataStream {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        match self {
            DataStream::Gz(decoder) => return decoder.read(buffer),
            DataStream::Plain(reader) => return reader.read(buffer),
            DataStream::Command {
                stdout,
                ..
            } => return stdout.read(buffer),
        }
    }
}

/// What:
/// Copies the bytes of an `ar` member to `temporary`.
/// Why:
/// `xz` and `zstd` read a named file,
/// so their input is written to a hidden file inside the staging directory and removed once the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyMember(deb: string, member: ArMember, temporary: string): void
/// ```
fn copy_member(
    deb: &Path,
    member: &ArMember,
    temporary: &Path,
) -> Result<(), ToolchainError> {
    let mut file: File = match File::open(deb) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(deb)
            )));
        }
    };
    if let Err(error) = file.seek(SeekFrom::Start(member.offset)) {
        return Err(ToolchainError::failure(format!(
            "cannot seek in {}: {error}",
            shown_in_a_sentence(deb)
        )));
    }
    let mut bounded: io::Take<File> = file.take(member.size);
    let mut output: File = match File::create(temporary) {
        Ok(created) => created,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot create {}: {error}",
                shown_in_a_sentence(temporary)
            )));
        }
    };
    if let Err(error) = io::copy(&mut bounded, &mut output) {
        let _ = fs::remove_file(temporary);
        return Err(ToolchainError::failure(format!(
            "cannot copy {} for decompression: {error}",
            shown_in_a_sentence(temporary)
        )));
    }
    return Ok(());
}

/// What:
/// Opens the compressed bytes of a package's data archive as a readable stream.
/// Why:
/// gzip decodes in process through `flate2`,
/// and xz and zstd run as system programs whose standard output is the tar stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openDataStream(deb: string, member: ArMember, into: string): DataStream
/// ```
fn open_data_stream(
    deb: &Path,
    member: &ArMember,
    into: &Path,
) -> Result<DataStream, ToolchainError> {
    let mut file: File = match File::open(deb) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(deb)
            )));
        }
    };
    if let Err(error) = file.seek(SeekFrom::Start(member.offset)) {
        return Err(ToolchainError::failure(format!(
            "cannot seek in {}: {error}",
            shown_in_a_sentence(deb)
        )));
    }
    if member.name == "data.tar" {
        return Ok(DataStream::Plain(file.take(member.size)));
    }
    if member.name == "data.tar.gz" {
        let bounded: io::Take<File> = file.take(member.size);
        return Ok(DataStream::Gz(GzDecoder::new(bounded)));
    }
    let program: &'static str = if member.name == "data.tar.xz" {
        "xz"
    } else {
        "zstd"
    };
    let temporary: PathBuf = into.join(".deb-data-member");
    copy_member(deb, member, &temporary)?;
    let started = Command::new(program)
        .arg("--decompress")
        .arg("--stdout")
        .arg("--")
        .arg(&temporary)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child: Child = match started {
        Ok(spawned) => spawned,
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(ToolchainError::failure(format!(
                "cannot start {program} to decompress data.tar: {error}"
            )));
        }
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "{program} gave no standard output to read data.tar from"
        )));
    };
    let stderr: Option<ChildStderr> = child.stderr.take();
    return Ok(DataStream::Command {
        child,
        stdout,
        stderr,
        temporary,
        program,
    });
}

/// What:
/// Reads a NUL-terminated field of a tar header as bytes,
/// with trailing spaces kept because a file name may hold them.
/// Why:
/// A tar header stores names and link targets in fixed-width fields padded with NUL bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headerBytes(field: Uint8Array): Uint8Array
/// ```
fn header_bytes(field: &[u8]) -> Vec<u8> {
    let mut end: usize = 0;
    while end < field.len() && field[end] != 0 {
        end += 1;
    }
    return field[..end].to_vec();
}

/// What:
/// An octal number from a tar header field,
/// trimmed of spaces and NUL bytes.
/// Why:
/// Tar stores size,
/// mode and checksum as octal digits in fixed-width ASCII fields;
/// a field starting with the high bit is GNU base-256,
/// which is refused rather than misread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headerOctal(field: Uint8Array, what: string): number
/// ```
fn header_octal(
    field: &[u8],
    what: &str,
) -> Result<u64, ToolchainError> {
    let mut start: usize = 0;
    let mut end: usize = field.len();
    while start < end && (field[start] == b' ' || field[start] == 0) {
        start += 1;
    }
    while end > start && (field[end - 1] == b' ' || field[end - 1] == 0) {
        end -= 1;
    }
    if start == end {
        return Ok(0);
    }
    if field[start] & 0x80 != 0 {
        return Err(ToolchainError::failure(format!(
            "the data.tar member header uses a base-256 {what}, which this reader does not read"
        )));
    }
    let text: String = String::from_utf8_lossy(&field[start..end]).to_string();
    return match u64::from_str_radix(&text, 8) {
        Ok(value) => Ok(value),
        Err(_) => Err(ToolchainError::failure(format!(
            "the data.tar member header holds a wrong {what}: {text:?}"
        ))),
    };
}

/// What:
/// The tar member path spelled by one header,
/// after refusing an empty,
/// absolute or `..` path,
/// and dropping `.` and empty segments.
/// Why:
/// A member whose path leaves the archive root must be refused,
/// even when it is not the program the install extracts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberPath(header: Uint8Array): string
/// ```
fn member_path(header: &[u8]) -> Result<String, ToolchainError> {
    let name: Vec<u8> = header_bytes(&header[0..100]);
    let magic: &[u8] = &header[257..263];
    let prefix: Vec<u8> = if magic.starts_with(b"ustar") {
        header_bytes(&header[345..500])
    } else {
        Vec::new()
    };
    let mut raw: Vec<u8> = Vec::new();
    if !prefix.is_empty() {
        raw.extend_from_slice(&prefix);
        raw.push(b'/');
    }
    raw.extend_from_slice(&name);
    if raw.is_empty() {
        return Err(ToolchainError::failure(
            "data.tar holds a member with an empty path",
        ));
    }
    if raw[0] == b'/' {
        let shown_raw: String = String::from_utf8_lossy(&raw).to_string();
        return Err(ToolchainError::failure(format!(
            "data.tar holds the absolute path {}, which is refused",
            shown_in_a_sentence(Path::new(&shown_raw))
        )));
    }
    let mut parts: Vec<String> = Vec::new();
    for segment in raw.split(|byte| return *byte == b'/') {
        if segment.is_empty() || segment == b"." {
            continue;
        }
        if segment == b".." {
            let shown_raw: String = String::from_utf8_lossy(&raw).to_string();
            return Err(ToolchainError::failure(format!(
                "data.tar holds the path {}, which leaves the version directory",
                shown_in_a_sentence(Path::new(&shown_raw))
            )));
        }
        let Ok(text) = std::str::from_utf8(segment) else {
            return Err(ToolchainError::failure(
                "data.tar holds a member name that is not UTF-8",
            ));
        };
        parts.push(text.to_string());
    }
    return Ok(parts.join("/"));
}

/// What:
/// Checks that a link target stays inside the archive root.
/// Why:
/// A symbolic or hard link pointing at an absolute path or a `..` segment could reach a file outside the version
/// directory when another program follows it;
/// the route writes only the named program,
/// but every member is still judged and refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkLinkTarget(linkPath: string, target: Uint8Array): void
/// ```
fn check_link_target(
    link_path: &str,
    target: &[u8],
) -> Result<(), ToolchainError> {
    if target.is_empty() {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} is a link with no target",
            shown_in_a_sentence(Path::new(link_path))
        )));
    }
    let shown_target: String = String::from_utf8_lossy(target).to_string();
    if target[0] == b'/' {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} links to the absolute path {}, which is refused",
            shown_in_a_sentence(Path::new(link_path)),
            shown_in_a_sentence(Path::new(&shown_target))
        )));
    }
    for segment in target.split(|byte| return *byte == b'/') {
        if segment == b".." {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} links to {}, which leaves the version directory",
                shown_in_a_sentence(Path::new(link_path)),
                shown_in_a_sentence(Path::new(&shown_target))
            )));
        }
    }
    return Ok(());
}

/// What:
/// Reads the whole tar stream in `reader`,
/// validating every member and returning the bytes of the one named by `program`.
/// Why:
/// Validating every member,
/// not only the extracted one,
/// refuses a hostile package whatever member carries the harm,
/// and the target is returned rather than written so a later refusal leaves no file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDataTar(reader: ReadStream, program: string): Uint8Array
/// ```
fn parse_data_tar(
    reader: &mut dyn Read,
    program: &str,
) -> Result<Vec<u8>, ToolchainError> {
    let mut found: Option<Vec<u8>> = None;
    loop {
        let mut header: [u8; TAR_BLOCK] = [0; TAR_BLOCK];
        let read: usize = read_up_to(reader, &mut header)?;
        if read == 0 {
            break;
        }
        if read < TAR_BLOCK {
            return Err(ToolchainError::failure(
                "data.tar ends in a truncated member header",
            ));
        }
        if header.iter().all(|byte| return *byte == 0) {
            break;
        }
        let stored: u64 = header_octal(&header[148..156], "checksum")?;
        let mut sum: u64 = 0;
        for (index, byte) in header.iter().enumerate() {
            if (148..156).contains(&index) {
                sum += b' ' as u64;
            } else {
                sum += *byte as u64;
            }
        }
        if sum != stored {
            return Err(ToolchainError::failure(format!(
                "data.tar holds a header whose checksum is {stored} but whose bytes sum to {sum}; it is truncated or not a tar archive"
            )));
        }
        let path: String = member_path(&header)?;
        let mode: u64 = header_octal(&header[100..108], "mode")?;
        if mode & 0o6000 != 0 {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} carries a setuid or setgid bit, which is refused",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        let size: u64 = header_octal(&header[124..136], "size")?;
        let flag: u8 = header[156];
        let regular: bool = flag == b'0' || flag == 0;
        let directory: bool = flag == b'5';
        let link: bool = flag == b'1' || flag == b'2';
        if flag == b'3' || flag == b'4' || flag == b'6' {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} is a device or special file, which is refused",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        if !regular && !directory && !link {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} has the unsupported type {:?}",
                shown_in_a_sentence(Path::new(&path)),
                flag as char
            )));
        }
        if link {
            let target: Vec<u8> = header_bytes(&header[157..257]);
            check_link_target(&path, &target)?;
        }
        let padding: u64 = (TAR_BLOCK as u64 - size % TAR_BLOCK as u64) % TAR_BLOCK as u64;
        if regular && path == program {
            if found.is_some() {
                return Err(ToolchainError::failure(format!(
                    "data.tar holds the program {program:?} more than once"
                )));
            }
            if size > DEFAULT_MAX_DOWNLOAD_BYTES {
                return Err(ToolchainError::failure(format!(
                    "data.tar member {} declares {size} bytes, more than any download this command accepts",
                    shown_in_a_sentence(Path::new(program))
                )));
            }
            let bytes: Vec<u8> = read_exact_bytes(reader, size as usize, &path)?;
            skip_exact(reader, padding, &path)?;
            found = Some(bytes);
            continue;
        }
        if size > DEFAULT_MAX_DOWNLOAD_BYTES {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} declares {size} bytes, more than any download this command accepts",
                shown_in_a_sentence(Path::new(&path))
            )));
        }
        skip_exact(reader, size, &path)?;
        skip_exact(reader, padding, &path)?;
    }
    let Some(bytes) = found else {
        return Err(ToolchainError::failure(format!(
            "data.tar holds no member named {program:?}"
        )));
    };
    return Ok(bytes);
}

/// What:
/// Reads the one program `program` out of the Debian package at `deb`,
/// writes it into `into` under `bin_name` and marks it executable.
/// Why:
/// Only the named program is written;
/// every other member is validated and discarded,
/// no `dpkg` and no package script runs,
/// and a refusal writes nothing because the program is written only after the whole archive was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function unpackDeb(deb: string, into: string, program: string, binName: string): void
/// ```
pub(crate) fn unpack_deb(
    deb: &Path,
    into: &Path,
    program: &str,
    bin_name: &str,
) -> Result<(), ToolchainError> {
    let member: ArMember = the_data_member(deb)?;
    let mut stream: DataStream = open_data_stream(deb, &member, into)?;
    let parsed = parse_data_tar(&mut stream, program);
    let finished = stream.finish();
    let bytes: Vec<u8> = parsed?;
    finished?;
    let target: PathBuf = into.join(bin_name);
    if let Err(error) = fs::write(&target, &bytes) {
        return Err(ToolchainError::failure(format!(
            "cannot write {}: {error}",
            shown_in_a_sentence(&target)
        )));
    }
    make_executable(&target)?;
    return Ok(());
}
