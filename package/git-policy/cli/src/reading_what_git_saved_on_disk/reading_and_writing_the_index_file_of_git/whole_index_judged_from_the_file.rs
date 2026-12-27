//! What:
//!  Judges whether the bytes of a Git index file are a whole index,
//!  a cut or foreign content that no Git finished writing,
//!  or a layout this reader cannot judge.
//! Why:
//!  A killed native Git leaves `index.lock` with part of an index in it,
//!  and a lock whose content is not a whole index holds no commit:
//!  Git closes the lock's descriptor only after the last byte and the trailing checksum.
//!  A `git commit --all`,
//!  `--only` or with paths keeps a whole index in `index.lock` through its editor,
//!  with no descriptor open,
//!  and that lock must stay.
//!  The file is read in one linear pass with a fixed buffer,
//!  and the trailing hash is computed over it while it is parsed:
//!  an unknown version,
//!  a read error or a split index is not judged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type IndexContent = 'empty' | 'whole' | 'not-whole' | { unjudged: string };
//! const content = judgeIndexFile(file, knownHashLength);
//! ```

use sha1::{
    Digest,
    Sha1,
};
use sha2::Sha256;
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
use std::path::Path;

/// The bytes of the header:
/// signature,
/// version and entry count.
const HEADER_LENGTH: usize = 12;

/// The bytes of the fixed stat fields of an entry,
/// before its object name.
const FIXED_FIELDS_LENGTH: u64 = 40;

/// The bytes the reader takes from the file at one read.
const READ_BUFFER_LENGTH: usize = 64 * 1024;

/// The bytes kept back so both possible trailing hashes can be checked.
const TRAILER_WINDOW: usize = 32;

/// What a judgement of one lock's content found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum IndexContent {
    /// The file is empty,
    /// which the removal already judges on its own proof.
    Empty,
    /// The file is a whole index Git wrote:
    /// a trailing hash that verifies,
    /// or an all-zero trailing hash whose header,
    /// entries and extensions parse to the end.
    WholeIndex,
    /// The content is not a whole index:
    /// a writer stopped before the last byte,
    /// or the file never held an index at all.
    NotWholeIndex,
    /// The content cannot be judged,
    /// with the reason a waiting notice tells the person.
    Unjudged(
        /// Why the file cannot be judged.
        String,
    ),
}

/// What one structural pass over the file found,
/// alongside the hashes computed over every byte read.
struct PassEvaluation {
    /// Whether the header,
    /// entries and extensions parsed exactly to the candidate trailer.
    structure_fit: bool,
    /// Whether a split-index extension was met at an extension boundary.
    has_link: bool,
    /// Whether the header named a version other than 2,
    /// 3 or 4.
    unsupported_version: bool,
    /// Whether the last twenty bytes verify SHA-1.
    sha1_matches: bool,
    /// Whether the last thirty-two bytes verify SHA-256.
    sha256_matches: bool,
    /// Whether the last twenty bytes are all zero.
    zero20: bool,
    /// Whether the last thirty-two bytes are all zero.
    zero32: bool,
    /// Whether the file changed length while it was read.
    changed_while_reading: bool,
}

/// What the structural walk itself came to.
enum Structure {
    /// Header,
    /// entries and extensions reached the candidate trailer.
    Fit {
        /// Whether an extension named `link` was seen.
        has_link: bool,
    },
    /// The layout did not add up.
    Cut,
}

/// What:
///  Judges one open file as a whole index,
///  a cut one or one this reader cannot judge.
/// Why:
///  The removal and the waiting notice ask the same question of the same bytes,
///  so a lock that is kept is explained in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeIndexFile(file: File, knownHashLength?: number): IndexContent;
/// ```
pub(crate) fn judge_index_file(
    file: &mut std::fs::File,
    known_hash_length: Option<usize>,
) -> IndexContent {
    let metadata: std::fs::Metadata = match file.metadata() {
        Ok(found) => found,
        Err(error) => {
            return IndexContent::Unjudged(format!("the file could not be checked: {error}"));
        }
    };
    let total_length: u64 = metadata.len();
    if total_length == 0 {
        return IndexContent::Empty;
    }
    let first_length: usize = known_hash_length.unwrap_or(20);
    let first: PassEvaluation = match run_pass(file, total_length, first_length) {
        Ok(found) => found,
        Err(error) => {
            return IndexContent::Unjudged(format!("the file could not be read: {error}"));
        }
    };
    if let Some(verdict) = verdict_of(first_length, &first) {
        return verdict;
    }
    // A file whose zero trailer might belong to the other hash length is judged once more under that length,
    // unless both lengths were tried already.
    let second_length: usize = if first_length == 20 { 32 } else { 20 };
    if first.sha1_matches
        || first.sha256_matches
        || first.zero20
        || first.zero32
        || known_hash_length.is_none()
    {
        let second: PassEvaluation = match run_pass(file, total_length, second_length) {
            Ok(found) => found,
            Err(error) => {
                return IndexContent::Unjudged(format!("the file could not be read: {error}"));
            }
        };
        if let Some(verdict) = verdict_of(second_length, &second) {
            return verdict;
        }
    }
    return IndexContent::NotWholeIndex;
}

/// Reads the index behind `index` and judges its content with the repository's hash length.
pub(crate) fn judge_index_at(
    file: &mut std::fs::File,
    index: &Path,
) -> IndexContent {
    let git_directory: &Path = index.parent().unwrap_or(Path::new("."));
    let hash_length: Option<usize> =
        crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length(git_directory);
    return judge_index_file(file, hash_length);
}

/// Whether one pass proves the file is a whole index,
/// a split index this reader declines to judge,
/// or nothing.
fn verdict_of(
    candidate_length: usize,
    pass: &PassEvaluation,
) -> Option<IndexContent> {
    if pass.unsupported_version {
        return Some(IndexContent::Unjudged(String::from(
            "the index version is not 2, 3 or 4",
        )));
    }
    if pass.changed_while_reading {
        return Some(IndexContent::Unjudged(String::from(
            "the file changed while it was read",
        )));
    }
    let matched_length: Option<usize> = if pass.sha1_matches && candidate_length == 20 {
        Some(20)
    } else if pass.sha256_matches && candidate_length == 32 {
        Some(32)
    } else if pass.sha1_matches {
        Some(20)
    } else if pass.sha256_matches {
        Some(32)
    } else {
        None
    };
    if let Some(matched) = matched_length {
        if matched != candidate_length {
            return None;
        }
        if !pass.structure_fit {
            return Some(IndexContent::Unjudged(String::from(
                "its checksum matches but its layout is not one this reader understands",
            )));
        }
        if pass.has_link {
            return Some(IndexContent::Unjudged(String::from(
                "it is a split index, whose entries live partly in another file",
            )));
        }
        return Some(IndexContent::WholeIndex);
    }
    let zero: bool = if candidate_length == 20 {
        pass.zero20
    } else {
        pass.zero32
    };
    if pass.structure_fit && pass.has_link {
        return Some(IndexContent::Unjudged(String::from(
            "it is a split index, whose entries live partly in another file",
        )));
    }
    if pass.structure_fit && zero {
        return Some(IndexContent::WholeIndex);
    }
    return None;
}

/// Runs one structural pass with `hash_length` as the object-name and trailer length,
/// and computes both hashes over all bytes read.
fn run_pass(
    file: &mut std::fs::File,
    total_length: u64,
    hash_length: usize,
) -> std::io::Result<PassEvaluation> {
    if file.seek(SeekFrom::Start(0)).is_err() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "the file could not be rewound",
        ));
    }
    let mut reader: DigestingReader<'_> = DigestingReader::new(file);
    let mut evaluation: PassEvaluation = PassEvaluation {
        structure_fit: false,
        has_link: false,
        unsupported_version: false,
        sha1_matches: false,
        sha256_matches: false,
        zero20: false,
        zero32: false,
        changed_while_reading: false,
    };
    if total_length < HEADER_LENGTH as u64 {
        // A file shorter than the header is a cut index, and nothing else can be read from it.
        reader.drain()?;
        evaluation.changed_while_reading = reader.position != total_length;
        return Ok(evaluation);
    }
    let mut header: [u8; HEADER_LENGTH] = [0u8; HEADER_LENGTH];
    if !reader.read_exact_bytes(&mut header)? {
        reader.drain()?;
        evaluation.changed_while_reading = reader.position != total_length;
        return Ok(evaluation);
    }
    if &header[0..4] != b"DIRC" {
        reader.drain()?;
        evaluation.changed_while_reading = reader.position != total_length;
        return Ok(evaluation);
    }
    let version: u32 = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
    if !(2..=4).contains(&version) {
        // An unknown version is kept as unjudged even if the rest is cut.
        reader.drain()?;
        evaluation.changed_while_reading = reader.position != total_length;
        evaluation.unsupported_version = true;
        return Ok(evaluation);
    }
    let count: u32 = u32::from_be_bytes([header[8], header[9], header[10], header[11]]);
    let structure: Structure =
        parse_after_header(&mut reader, total_length, version, count, hash_length)?;
    if let Structure::Fit { has_link } = structure {
        evaluation.structure_fit = true;
        evaluation.has_link = has_link;
    }
    // The parser may stop at the first break of a cut file; the rest is still read so the
    // checksum over the whole file can be tried.
    reader.drain()?;
    evaluation.changed_while_reading = reader.position != total_length;
    if reader.tail_len < TRAILER_WINDOW || total_length < TRAILER_WINDOW as u64 {
        return Ok(evaluation);
    }
    let tail: [u8; TRAILER_WINDOW] = reader.tail;
    let mut sha1_state: Sha1 = reader.sha1.clone();
    sha1_state.update(&tail[..12]);
    let sha1_digest: [u8; 20] = sha1_state.finalize().into();
    evaluation.sha1_matches = sha1_digest.as_slice() == &tail[12..32];
    let sha256_digest: [u8; 32] = reader.sha256.clone().finalize().into();
    evaluation.sha256_matches = sha256_digest.as_slice() == &tail[0..32];
    evaluation.zero20 = tail[12..32].iter().all(|byte| *byte == 0);
    evaluation.zero32 = tail[0..32].iter().all(|byte| *byte == 0);
    return Ok(evaluation);
}

/// Parses the entries and extensions after the header and consumes the candidate trailer.
fn parse_after_header(
    reader: &mut DigestingReader<'_>,
    total_length: u64,
    version: u32,
    count: u32,
    hash_length: usize,
) -> std::io::Result<Structure> {
    let Some(content_end) = total_length.checked_sub(hash_length as u64) else {
        return Ok(Structure::Cut);
    };
    let mut previous: Vec<u8> = Vec::new();
    for _ in 0..count {
        let entry_start: u64 = reader.position;
        let fixed: u64 = FIXED_FIELDS_LENGTH + hash_length as u64;
        if !reader.skip(fixed)? {
            return Ok(Structure::Cut);
        }
        let mut flags_bytes: [u8; 2] = [0u8; 2];
        if !reader.read_exact_bytes(&mut flags_bytes)? {
            return Ok(Structure::Cut);
        }
        let flags: u16 = u16::from_be_bytes(flags_bytes);
        let extended: bool = flags & 0x4000 != 0;
        if extended {
            if version < 3 {
                return Ok(Structure::Cut);
            }
            if !reader.skip(2)? {
                return Ok(Structure::Cut);
            }
        }
        let head_length: u64 = reader.position - entry_start;
        if version == 4 {
            let Some(strip) = read_varint(reader)? else {
                return Ok(Structure::Cut);
            };
            let Ok(strip_usize) = usize::try_from(strip) else {
                return Ok(Structure::Cut);
            };
            if strip_usize > previous.len() {
                return Ok(Structure::Cut);
            }
            let keep: usize = previous.len() - strip_usize;
            let mut suffix: Vec<u8> = Vec::new();
            let Some(_suffix_length) = reader.read_until_nul_collect(&mut suffix)? else {
                return Ok(Structure::Cut);
            };
            let mut path: Vec<u8> = previous[..keep].to_vec();
            path.extend_from_slice(&suffix);
            previous = path;
        } else {
            let Some(path_length) = reader.skip_until_nul()? else {
                return Ok(Structure::Cut);
            };
            let used: u64 = head_length
                .checked_add(path_length)
                .and_then(|value| value.checked_add(1))
                .ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::Other, "entry length overflow")
                })?;
            let target: u64 = used
                .checked_add(7)
                .ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::Other, "entry length overflow")
                })?
                & !7;
            let padding: u64 = target - used;
            if !reader.skip(padding)? {
                return Ok(Structure::Cut);
            }
        }
        if reader.position > content_end {
            return Ok(Structure::Cut);
        }
    }
    let mut at: u64 = reader.position;
    let mut has_link: bool = false;
    while at < content_end {
        if content_end - at < 8 {
            return Ok(Structure::Cut);
        }
        let mut header: [u8; 8] = [0u8; 8];
        if !reader.read_exact_bytes(&mut header)? {
            return Ok(Structure::Cut);
        }
        at += 8;
        let size: u64 = u64::from(u32::from_be_bytes([
            header[4],
            header[5],
            header[6],
            header[7],
        ]));
        if &header[0..4] == b"link" {
            has_link = true;
        }
        let Some(extension_end) = at.checked_add(size) else {
            return Ok(Structure::Cut);
        };
        if extension_end > content_end {
            return Ok(Structure::Cut);
        }
        if !reader.skip(size)? {
            return Ok(Structure::Cut);
        }
        at = extension_end;
    }
    if at != content_end {
        return Ok(Structure::Cut);
    }
    if !reader.skip(hash_length as u64)? {
        return Ok(Structure::Cut);
    }
    return Ok(Structure::Fit {
        has_link,
    });
}

/// Reads Git's offset varint for a version 4 entry's strip count.
fn read_varint(reader: &mut DigestingReader<'_>) -> std::io::Result<Option<u64>> {
    let Some(first) = reader.next_byte()? else {
        return Ok(None);
    };
    let mut value: u64 = u64::from(first & 0x7f);
    let mut byte: u8 = first;
    let mut steps: usize = 0;
    while byte & 0x80 != 0 {
        steps += 1;
        if steps > 9 {
            return Ok(None);
        }
        let Some(next) = reader.next_byte()? else {
            return Ok(None);
        };
        let Some(incremented) = value.checked_add(1) else {
            return Ok(None);
        };
        if incremented > (u64::MAX >> 7) {
            return Ok(None);
        }
        value = (incremented << 7) | u64::from(next & 0x7f);
        byte = next;
    }
    return Ok(Some(value));
}

/// What:
///  A file reader that hashes every consumed byte and keeps only its last thirty-two bytes.
/// Why:
///  Both the SHA-1 and SHA-256 checksums can then be checked from one pass over a file of any size,
///  without holding the index in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DigestingReader { readByte(); readExact(n); skip(n); drain(); position; tail; }
/// ```
struct DigestingReader<'a> {
    /// The open file being read.
    file: &'a mut std::fs::File,
    /// The fixed read buffer.
    buffer: Vec<u8>,
    /// Where the unread part of `buffer` starts.
    start: usize,
    /// Where the unread part of `buffer` ends.
    end: usize,
    /// How many bytes the consumer has read.
    position: u64,
    /// Hash over every byte older than the rolling tail.
    sha1: Sha1,
    /// SHA-256 over every byte older than the rolling tail.
    sha256: Sha256,
    /// The last bytes read,
    /// in order.
    tail: [u8; TRAILER_WINDOW],
    /// How many bytes of `tail` hold read bytes.
    tail_len: usize,
}

impl<'a> DigestingReader<'a> {
    /// A reader over `file` with an empty window.
    fn new(file: &'a mut std::fs::File) -> DigestingReader<'a> {
        return DigestingReader {
            file,
            buffer: vec![0u8; READ_BUFFER_LENGTH],
            start: 0,
            end: 0,
            position: 0,
            sha1: Sha1::new(),
            sha256: Sha256::new(),
            tail: [0u8; TRAILER_WINDOW],
            tail_len: 0,
        };
    }

    /// Refills the buffer,
    /// answering whether any byte was read.
    fn fill_buffer(&mut self) -> std::io::Result<bool> {
        loop {
            match self.file.read(&mut self.buffer) {
                Ok(0) => return Ok(false),
                Ok(read) => {
                    self.start = 0;
                    self.end = read;
                    return Ok(true);
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    }

    /// Consumes `count` bytes from the buffer and updates the hashes and window.
    fn consume(
        &mut self,
        count: usize,
    ) {
        let Self {
            buffer,
            start,
            position,
            sha1,
            sha256,
            tail,
            tail_len,
            ..
        } = self;
        let bytes: &[u8] = &buffer[*start..*start + count];
        feed_tail(sha1, sha256, tail, tail_len, bytes);
        *start += count;
        *position += count as u64;
    }

    /// Reads one byte,
    /// or nothing at the end of the file.
    fn next_byte(&mut self) -> std::io::Result<Option<u8>> {
        if self.start == self.end && !self.fill_buffer()? {
            return Ok(None);
        }
        let byte: u8 = self.buffer[self.start];
        self.consume(1);
        return Ok(Some(byte));
    }

    /// Fills `out`,
    /// answering false when the file ended first.
    fn read_exact_bytes(
        &mut self,
        out: &mut [u8],
    ) -> std::io::Result<bool> {
        let mut written: usize = 0;
        while written < out.len() {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(false);
            }
            let take: usize = (self.end - self.start).min(out.len() - written);
            out[written..written + take]
                .copy_from_slice(&self.buffer[self.start..self.start + take]);
            self.consume(take);
            written += take;
        }
        return Ok(true);
    }

    /// Skips `mut count` bytes,
    /// answering false when the file ended first.
    fn skip(
        &mut self,
        mut count: u64,
    ) -> std::io::Result<bool> {
        while count > 0 {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(false);
            }
            let available: u64 = (self.end - self.start) as u64;
            let take: usize = usize::try_from(count.min(available)).unwrap_or(available as usize);
            self.consume(take);
            count -= take as u64;
        }
        return Ok(true);
    }

    /// Consumes through the next NUL byte and answers how many bytes stood before it.
    fn skip_until_nul(&mut self) -> std::io::Result<Option<u64>> {
        let mut before: u64 = 0;
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(None);
            }
            let slice: &[u8] = &self.buffer[self.start..self.end];
            if let Some(found) = slice.iter().position(|byte| *byte == 0) {
                self.consume(found + 1);
                return Ok(Some(before + found as u64));
            }
            let take: usize = self.end - self.start;
            self.consume(take);
            before += take as u64;
        }
    }

    /// Consumes through the next NUL byte and appends every byte before it to `out`.
    fn read_until_nul_collect(
        &mut self,
        out: &mut Vec<u8>,
    ) -> std::io::Result<Option<u64>> {
        let mut before: u64 = 0;
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(None);
            }
            let slice: &[u8] = &self.buffer[self.start..self.end];
            if let Some(found) = slice.iter().position(|byte| *byte == 0) {
                out.extend_from_slice(&slice[..found]);
                self.consume(found + 1);
                return Ok(Some(before + found as u64));
            }
            let take: usize = slice.len();
            out.extend_from_slice(slice);
            self.consume(take);
            before += take as u64;
        }
    }

    /// Reads the rest of the file into the hashes and window.
    fn drain(&mut self) -> std::io::Result<()> {
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(());
            }
            let take: usize = self.end - self.start;
            self.consume(take);
        }
    }
}

/// Feeds `bytes` into both hashes and keeps the last thirty-two bytes in `tail`.
fn feed_tail(
    sha1: &mut Sha1,
    sha256: &mut Sha256,
    tail: &mut [u8; TRAILER_WINDOW],
    tail_len: &mut usize,
    bytes: &[u8],
) {
    if bytes.is_empty() {
        return;
    }
    let mut rest: &[u8] = bytes;
    if *tail_len < TRAILER_WINDOW {
        let take: usize = (TRAILER_WINDOW - *tail_len).min(rest.len());
        tail[*tail_len..*tail_len + take].copy_from_slice(&rest[..take]);
        *tail_len += take;
        rest = &rest[take..];
        if rest.is_empty() {
            return;
        }
    }
    let count: usize = rest.len();
    if count < TRAILER_WINDOW {
        sha1.update(&tail[..count]);
        sha256.update(&tail[..count]);
        tail.copy_within(count.., 0);
        tail[TRAILER_WINDOW - count..].copy_from_slice(rest);
    } else {
        sha1.update(&tail[..]);
        sha256.update(&tail[..]);
        let middle: usize = count - TRAILER_WINDOW;
        if middle > 0 {
            sha1.update(&rest[..middle]);
            sha256.update(&rest[..middle]);
        }
        tail.copy_from_slice(&rest[middle..]);
    }
}

#[cfg(test)]
#[path = "whole_index_judged_from_the_file_tests.rs"]
mod tests;
