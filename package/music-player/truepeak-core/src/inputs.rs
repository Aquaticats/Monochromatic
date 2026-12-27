//! Probe inputs from the file itself:
//!  provenance and bones without platform tag readers.
//!
//! The bucket policy needs two zero-cost inputs per track:
//!  its provenance (which bucket) and,
//!  for lossless files,
//!  the frame-size bones seeds.
//!  Sniffing a FLAC container and walking its framing is file-format knowledge,
//!  not platform knowledge,
//!  so it lives here;
//!  platforms hand over a path or the raw bytes and get the resolver's inputs back.
//! Degradation contract:
//!  any read or parse failure yields the uninformed provenance
//! (the bare bucket,
//!  the deepest coverage) with no bones,
//!  so a failure can only make the probe more thorough,
//!  never less safe.
//!  Store and youtube provenance need real tag readers,
//!  which stay platform-side;
//!  platforms that have them set the flags themselves.

/// Imports the bones profile walk and the hot-slot selection.
use crate::bones::{
    bones_hot_bins,
    flac_bones_profile,
};
/// Imports the provenance signals the resolver consumes.
use crate::bucketpolicy::TrackProvenance;
/// Imports the policy for the bones seed count.
use crate::policy::Policy;
/// Imports the file reader for the path convenience form.
use std::fs::File;
/// Imports the reader,
/// seek and error interfaces.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Imports the borrowed path type.
use std::path::Path;

/// The random-access reader trait.
#[path = "inputs_read_at.rs"]
mod read_at;
/// The trait the platform sources implement.
pub use read_at::ReadAt;

/// Whether `bytes` start a FLAC container (directly or behind a nonstandard ID3v2 tag).
///
/// What:
///  checks the fLaC magic,
///  skipping a leading ID3v2 tag's syncsafe length.
///  Why:
/// lossless detection must not depend on file names or platform tag readers.
fn sniff_flac(bytes: &[u8]) -> bool {
    if bytes.len() >= 4 && &bytes[0..4] == b"fLaC" {
        return true;
    }
    if bytes.len() >= 14 && &bytes[0..3] == b"ID3" {
        let tag_size = (usize::from(bytes[6] & 0x7f) << 21)
            | (usize::from(bytes[7] & 0x7f) << 14)
            | (usize::from(bytes[8] & 0x7f) << 7)
            | usize::from(bytes[9] & 0x7f);
        let footer = if bytes[5] & 0x10 != 0 { 10 } else { 0 };
        let offset = 10 + tag_size + footer;
        return bytes.len() >= offset + 4 && &bytes[offset..offset + 4] == b"fLaC";
    }
    return false;
}

/// The resolver's inputs from a file's raw bytes.
///
/// What:
///  FLAC bytes yield lossless provenance plus bones hot bins (bones drop to None
/// when the walk fails,
///  keeping the lossless bucket);
///  anything else yields the uninformed provenance.
///  Why:
///  one call turns bytes into everything `resolve_decision_for` needs beyond the decoded source.
pub fn probe_inputs_from_bytes(
    bytes: &[u8],
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    if !sniff_flac(bytes) {
        // Not FLAC: the uninformed provenance. Debug, not warn, since lossy files are normal.
        tracing::debug!(
            bytes = bytes.len(),
            "not a flac container; using the bare bucket"
        );
        return (TrackProvenance::unknown(), None);
    }
    let provenance = TrackProvenance {
        lossless: true,
        ..TrackProvenance::unknown()
    };
    // A failed walk keeps the lossless bucket without bones (its plain, deeper dial); the
    // cause is logged here rather than swallowed by the old `.ok()`.
    let bones = match flac_bones_profile(bytes) {
        Ok(profile) => Some(bones_hot_bins(&profile, policy.bones_top_slots)),
        Err(error) => {
            // A FLAC file we could not walk is worth a warning: a corrupt file or a walker gap.
            tracing::warn!(cause = %error.message, "flac bones walk failed; using the plain lossless dial");
            None
        }
    };
    return (provenance, bones);
}

/// The bytes of an ID3v2 header.
const ID3_HEADER_BYTES: usize = 10;
/// The bytes of a FLAC stream marker.
const FLAC_MARKER_BYTES: usize = 4;
/// The largest read asked of a random-access reader at once.
const READ_AT_CHUNK_BYTES: usize = 64 * 1024;

/// The byte offset after an ID3v2 header's tag and footer,
/// or nothing when the header is shorter than ten bytes.
fn after_id3(header: &[u8]) -> Option<u64> {
    if header.len() < ID3_HEADER_BYTES {
        return None;
    }
    let tag_size: u64 = (u64::from(header[6] & 0x7f) << 21)
        | (u64::from(header[7] & 0x7f) << 14)
        | (u64::from(header[8] & 0x7f) << 7)
        | u64::from(header[9] & 0x7f);
    let footer: u64 = if header[5] & 0x10 != 0 { 10 } else { 0 };
    return Some(ID3_HEADER_BYTES as u64 + tag_size + footer);
}

/// A prefix reader:
/// bytes at an offset.
trait Prefix {
    /// Reads bytes at an offset into a buffer.
    fn read_prefix(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> io::Result<()>;
}

/// A random-access reader through the prefix interface.
/// A random-access reader with a named inner field.
struct At<'a> {
    /// The reader calls go to.
    reader: &'a dyn ReadAt,
}

/// Prefix operations over a random-access reader.
impl Prefix for At<'_> {
    /// Reads bytes at an offset through the reader.
    fn read_prefix(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> io::Result<()> {
        return read_exact_at(self.reader, offset, into);
    }
}

/// A seekable stream through the prefix interface.
/// A seekable stream with a named field.
struct InStream<'a, R: Read + Seek> {
    /// The stream to read from.
    stream: &'a mut R,
}

/// Prefix operations over a seekable stream.
impl<R: Read + Seek> Prefix for InStream<'_, R> {
    /// Reads bytes at an offset through the stream.
    fn read_prefix(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> io::Result<()> {
        self.stream.seek(SeekFrom::Start(offset))?;
        self.stream.read_exact(into)?;
        return Ok(());
    }
}

/// Whether a file of `length` bytes is FLAC,
/// reading only its first bytes and the marker behind an ID3 tag.
fn sniff_flac_prefix<P: Prefix>(
    length: u64,
    source: &mut P,
) -> io::Result<bool> {
    if length < FLAC_MARKER_BYTES as u64 {
        return Ok(false);
    }
    let header_len = length.min(ID3_HEADER_BYTES as u64) as usize;
    let mut header = [0_u8; ID3_HEADER_BYTES];
    // `&mut header[..header_len]` lends only the bytes the file has.
    source.read_prefix(0, &mut header[..header_len])?;
    if &header[..FLAC_MARKER_BYTES] == b"fLaC" {
        return Ok(true);
    }
    if header_len < ID3_HEADER_BYTES || &header[..3] != b"ID3" {
        return Ok(false);
    }
    let Some(offset) = after_id3(&header) else {
        return Ok(false);
    };
    if length < offset.saturating_add(FLAC_MARKER_BYTES as u64) {
        return Ok(false);
    }
    let mut marker = [0_u8; FLAC_MARKER_BYTES];
    source.read_prefix(offset, &mut marker)?;
    return Ok(&marker == b"fLaC");
}

/// Fills `into` from `offset` through a random-access reader.
fn read_exact_at(
    reader: &dyn ReadAt,
    mut offset: u64,
    mut into: &mut [u8],
) -> io::Result<()> {
    while !into.is_empty() {
        let chunk = into.len().min(READ_AT_CHUNK_BYTES);
        reader.read_at(offset, &mut into[..chunk])?;
        offset += chunk as u64;
        into = &mut into[chunk..];
    }
    return Ok(());
}

/// The resolver's inputs from a random-access reader.
///
/// What:
///  reads only a short prefix for a file that is not FLAC,
///  and the whole file only for FLAC;
///  a read failure yields the uninformed provenance.
///  Why:
///  a phone descriptor or content reader must not pull a long film into memory
///  to learn that it is not lossless.
pub fn probe_inputs_from_read_at(
    reader: &dyn ReadAt,
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    let length = reader.size();
    let mut source = At {
        reader,
    };
    let sniffed = sniff_flac_prefix(length, &mut source);
    let is_flac = match sniffed {
        Ok(answer) => answer,
        Err(error) => {
            tracing::warn!(cause = %error, "could not read fd for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
    };
    if !is_flac {
        return (TrackProvenance::unknown(), None);
    }
    let bytes_len = match usize::try_from(length) {
        Ok(bytes_len) => bytes_len,
        Err(_) => {
            tracing::warn!("file too large for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
    };
    let mut bytes: Vec<u8> = vec![0_u8; bytes_len];
    if let Err(error) = read_exact_at(reader, 0, &mut bytes) {
        tracing::warn!(cause = %error, "could not read fd for probe inputs; using bare bucket");
        return (TrackProvenance::unknown(), None);
    }
    return probe_inputs_from_bytes(&bytes, policy);
}

/// The resolver's inputs from a seekable stream of `length` bytes.
///
/// What:
///  reads only a short prefix for a file that is not FLAC,
///  and the whole file only for FLAC.
///  Why:
///  reading a long film whole here would hold it in memory for no purpose.
pub fn probe_inputs_from_stream<R: Read + Seek>(
    reader: &mut R,
    length: u64,
    policy: &Policy,
) -> io::Result<(TrackProvenance, Option<Vec<usize>>)> {
    let mut source = InStream {
        stream: reader,
    };
    let sniffed = sniff_flac_prefix(length, &mut source)?;
    if !sniffed {
        return Ok((TrackProvenance::unknown(), None));
    }
    reader.seek(SeekFrom::Start(0))?;
    let mut bytes: Vec<u8> = Vec::new();
    reader.read_to_end(&mut bytes)?;
    return Ok(probe_inputs_from_bytes(&bytes, policy));
}

/// The resolver's inputs from a file path.
///
/// What:
///  opens the file and delegates to `probe_inputs_from_stream`;
///  an unreadable file yields the uninformed provenance.
///  Why:
///  the one-line form platforms with paths call.
///
/// @example desktop:
///  `let (provenance, bones) = probe_inputs_from_file(path, &policy);`
pub fn probe_inputs_from_file(
    path: &Path,
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    let opened = match File::open(path) {
        Ok(mut file) => match file.metadata() {
            Ok(metadata) => {
                let length = metadata.len();
                probe_inputs_from_stream(&mut file, length, policy)
            }
            Err(error) => Err(error),
        },
        Err(error) => Err(error),
    };
    match opened {
        Ok(inputs) => return inputs,
        Err(error) => {
            // Unreadable file: record why before degrading to the uninformed provenance.
            tracing::warn!(
                path = %path.display(),
                cause = %error,
                "could not read file for probe inputs; using the bare bucket"
            );
            return (TrackProvenance::unknown(), None);
        }
    }
}

/// What:
///      `#[cfg(test)] #[path = "inputs_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///       Keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "inputs_tests.rs"]
mod tests;
