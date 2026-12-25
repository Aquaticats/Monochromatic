//! What:
//! Reading one named program out of a Debian package (`.deb`):
//! the outer `ar` archive and its one `data.tar` member,
//! compressed as gzip,
//! xz or not at all (a zstd member is refused by name).
//! Why:
//! A Debian package is an `ar` archive whose `data.tar` is a tar of the files to install.
//! The project decided nothing is installed into the system,
//! no `dpkg` is run and no package script is run,
//! so this module reads the `ar` headers itself and reads the tar stream through the catalog's `tar` crate,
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
/// Imports `Component`,
/// `Path` and `PathBuf` from `std::path`,
/// the borrowed and owned paths and the parts a link target is judged by.
use std::path::{
    Component,
    Path,
    PathBuf,
};
/// Imports the process types used to start `xz` for a compressed data archive.
use std::process::{
    Child,
    ChildStderr,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports `Archive` and `EntryType` from `tar`,
/// the catalog's tar reader and the eight kinds of member it names.
use tar::{
    Archive,
    EntryType,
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

/// The size of one `ar` member header in bytes.
const AR_HEADER: usize = 60;
/// The size of the `ar` archive magic (`!<arch>` and a newline).
const AR_MAGIC: usize = 8;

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

/// What:
/// The decompressed bytes of a package's `data.tar`,
/// either a decoder reading the package file directly or the standard output of `xz`.
/// Why:
/// The tar reader needs one stream of bytes;
/// the gzip decoder comes from `flate2`,
/// while xz is started as a process because no decoder crate for it is approved.
enum DataStream {
    /// A gzip stream decoded by `flate2`,
    /// bounded to the member's declared size.
    Gz(GzDecoder<io::Take<File>>),
    /// An uncompressed `data.tar`,
    /// bounded to the member's declared size.
    Plain(io::Take<File>),
    /// The standard output of `xz` reading a temporary copy of the member.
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
/// and xz runs as a system program whose standard output is the tar stream.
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
    let program: &'static str = "xz";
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
/// The member path spelled by `raw`,
/// after refusing an empty,
/// absolute or `..` path,
/// and dropping `.` and empty segments.
/// Why:
/// A member whose path leaves the archive root must be refused,
/// even when it is not the program the install extracts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberPath(raw: Uint8Array): string
/// ```
fn member_path(raw: &[u8]) -> Result<String, ToolchainError> {
    if raw.is_empty() {
        return Err(ToolchainError::failure(
            "data.tar holds a member with an empty path",
        ));
    }
    if raw[0] == b'/' {
        let shown_raw: String = String::from_utf8_lossy(raw).to_string();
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
            let shown_raw: String = String::from_utf8_lossy(raw).to_string();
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
/// function checkLinkTarget(linkPath: string, target: Path): void
/// ```
fn check_link_target(
    link_path: &str,
    target: &Path,
) -> Result<(), ToolchainError> {
    if target.as_os_str().is_empty() {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} is a link with no target",
            shown_in_a_sentence(Path::new(link_path))
        )));
    }
    if target.is_absolute() {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} links to the absolute path {}, which is refused",
            shown_in_a_sentence(Path::new(link_path)),
            shown_in_a_sentence(target)
        )));
    }
    for component in target.components() {
        if matches!(component, Component::ParentDir) {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} links to {}, which leaves the version directory",
                shown_in_a_sentence(Path::new(link_path)),
                shown_in_a_sentence(target)
            )));
        }
    }
    return Ok(());
}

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
fn parse_data_tar(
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
