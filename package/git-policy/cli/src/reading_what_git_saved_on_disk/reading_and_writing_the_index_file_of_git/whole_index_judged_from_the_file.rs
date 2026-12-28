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

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_reader::{
    DigestingReader,
    TRAILER_WINDOW,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_structure::{
    Structure,
    parse_after_header,
};
use sha1::{
    Digest as _,
    Sha1,
};
use std::io::{
    Seek,
    SeekFrom,
};
use std::path::Path;

/// The bytes of the header:
/// signature,
/// version and entry count.
const HEADER_LENGTH: usize = 12;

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
    // Some file systems (Btrfs) give an empty folder the length 0,
    // so only a file with no bytes is called empty.
    if total_length == 0 && metadata.is_file() {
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
        return Err(std::io::Error::other("the file could not be rewound"));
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
    if let Structure::Fit {
        has_link,
    } = structure
    {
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
    evaluation.zero20 = tail[12..32].iter().all(|byte| return *byte == 0);
    evaluation.zero32 = tail[0..32].iter().all(|byte| return *byte == 0);
    return Ok(evaluation);
}

#[cfg(test)]
#[path = "whole_index_judged_from_the_file_tests.rs"]
mod tests;
