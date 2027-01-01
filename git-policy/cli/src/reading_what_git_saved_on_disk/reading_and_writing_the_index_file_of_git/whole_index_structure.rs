//! What:
//!  Walks an index file's entries and extensions as its bytes are read.
//! Why:
//!  A whole-index judgement needs the file's structure checked to its candidate trailer without holding it in memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! parseAfterHeader(reader, totalLength, version, count, hashLength);
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_reader::DigestingReader;

/// The bytes of the fixed stat fields of an entry,
/// before its object name.
const FIXED_FIELDS_LENGTH: u64 = 40;

/// What the structural walk itself came to.
pub(crate) enum Structure {
    /// Header,
    /// entries and extensions reached the candidate trailer.
    Fit {
        /// Whether an extension named `link` was seen.
        has_link: bool,
    },
    /// The layout did not add up.
    Cut,
}

/// Parses the entries and extensions after the header and consumes the candidate trailer.
pub(crate) fn parse_after_header(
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
                .and_then(|value| return value.checked_add(1))
                .ok_or_else(|| return std::io::Error::other("entry length overflow"))?;
            let target: u64 = used
                .checked_add(7)
                .ok_or_else(|| return std::io::Error::other("entry length overflow"))?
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
            header[4], header[5], header[6], header[7],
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
pub(crate) fn read_varint(reader: &mut DigestingReader<'_>) -> std::io::Result<Option<u64>> {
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
