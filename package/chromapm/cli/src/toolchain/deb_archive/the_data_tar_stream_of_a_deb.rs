//! What:
//! The decompressed bytes of a package's `data.tar` as one readable stream,
//! whether a gzip decoder,
//! the plain member or the standard output of `xz` reading a temporary copy.
//! Why:
//! The tar reader needs one stream of bytes;
//! the gzip decoder comes from `flate2`,
//! while xz is started as a process because no decoder crate for it is approved,
//! and that process's temporary input and exit status are kept together with its output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openDataStream(deb: string, member: ArMember, into: string): DataStream
//! ```

/// Imports `GzDecoder` from `flate2::read`,
/// the gzip decoder used for a `data.tar.gz` member.
use flate2::read::GzDecoder;
/// Imports `fs` from `std`,
/// the module that removes the temporary member.
use std::fs;
/// Imports `File` from `std::fs` for opening the package and the temporary member.
use std::fs::File;
/// Imports the standard I/O traits and types:
/// `Read` for the tar stream,
/// `Seek` and `SeekFrom` for seeking to the member,
/// and `Take` for bounding the member to its declared size.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Imports what this module uses from `std::path`.
use std::path::{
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

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `ArMember` from `super::the_ar_members_of_a_deb`,
/// the extent of the `data.tar` member in the package file.
use super::the_ar_members_of_a_deb::ArMember;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The decompressed bytes of a package's `data.tar`,
/// either a decoder reading the package file directly or the standard output of `xz`.
/// Why:
/// The tar reader needs one stream of bytes;
/// the gzip decoder comes from `flate2`,
/// while xz is started as a process because no decoder crate for it is approved.
pub(super) enum DataStream {
    /// A gzip stream decoded by `flate2`,
    /// bounded to the member's declared size.
    Gz(
        /// What:
        /// The gzip decoder reading the bounded bytes of the package file.
        /// Why:
        /// The tar reader reads decompressed bytes and must not read past the member.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // GzDecoder<Take<File>>
        /// ```
        GzDecoder<io::Take<File>>,
    ),
    /// An uncompressed `data.tar`,
    /// bounded to the member's declared size.
    Plain(
        /// What:
        /// The raw bytes of the uncompressed member.
        /// Why:
        /// An uncompressed `data.tar` goes to the tar reader without a decoder.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Take<File>
        /// ```
        io::Take<File>,
    ),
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
    pub(super) fn finish(self) -> Result<(), ToolchainError> {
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
    /// What:
    /// Reads up to `buffer.len()` decompressed bytes into `buffer`,
    /// from the gzip decoder,
    /// the plain member or the decompressor's standard output.
    /// Why:
    /// `tar::Archive` reads any stream through `Read`,
    /// so the compression choice stays inside this type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(buffer: Uint8Array): number  // throws an IO error
    /// ```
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
pub(super) fn open_data_stream(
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
