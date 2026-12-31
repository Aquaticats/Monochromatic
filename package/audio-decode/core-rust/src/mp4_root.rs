//! Scan root boxes by their declared extents.
//! A held reader knows which byte
//! it wants next without a speculative seek to EOF or a buffered read.

use super::{
    boxes::{
        field,
        word,
    },
    invalid,
    unsupported,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
use std::ops::Range;

#[path = "mp4_metadata.rs"]
mod metadata;

const HEADER: usize = size_of::<[u32; 2]>();

/// Absolute byte range excluding a box's header.
pub(super) struct Header {
    pub(super) kind: [u8; 4],
    pub(super) body: Range<u64>,
}

/// What:
/// Read the next ISO box and validate its extent before advancing.
/// Why:
/// A short header is malformed.
/// A held source can instead finish cleanly
/// at a box boundary,
/// or return WouldBlock during the header.
/// In TypeScript,
/// `const body = {start: at + header, end: at + size}`.
pub(super) fn header<R: Read + Seek>(
    input: &mut R,
    at: u64,
    limit: u64,
) -> io::Result<Option<Header>> {
    if at >= limit {
        return Ok(None);
    }
    if limit - at < HEADER as u64 {
        return Err(invalid("short MP4 box header"));
    }
    input.seek(SeekFrom::Start(at))?;
    let mut bytes = [0; HEADER];
    let read = loop {
        match input.read(&mut bytes) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Ok(0) if limit == u64::MAX => return Ok(None),
            result => break result?,
        }
    };
    input.read_exact(&mut bytes[read..])?;
    let kind = field::<4>(&bytes, size_of::<u32>())?;
    let (length, size) = match word(&bytes, 0)? {
        0 => (HEADER, limit - at),
        1 => {
            let mut extended = [0; size_of::<u64>()];
            if limit - at < (HEADER + extended.len()) as u64 {
                return Err(invalid("short extended MP4 box header"));
            }
            input.read_exact(&mut extended)?;
            (HEADER + extended.len(), u64::from_be_bytes(extended))
        }
        n => (HEADER, u64::from(n)),
    };
    if size < length as u64 || size > limit - at {
        return Err(invalid("MP4 box outside the enclosing range"));
    }
    return Ok(Some(Header {
        kind,
        body: at + length as u64..at + size,
    }));
}

/// Read a metadata payload only after bounding its physical and retained size.
/// This also works with an incompletely downloaded source.
pub(super) fn append<R: Read>(
    input: &mut R,
    bytes: &mut Vec<u8>,
    size: u64,
    allowance: usize,
) -> io::Result<()> {
    if size > allowance.saturating_sub(bytes.len()) as u64 {
        return Err(unsupported("MP4 tables exceed the metadata allowance"));
    }
    let count = size as usize;
    let start = bytes.len();
    bytes.try_reserve(count).map_err(io::Error::other)?;
    bytes.resize(start + count, 0);
    input.read_exact(&mut bytes[start..])?;
    return Ok(());
}

/// Movie tables with the file coordinates needed for later fragment reads.
pub(super) struct Movie {
    pub(super) metadata: Vec<u8>,
    pub(super) data: Option<Range<u64>>,
    pub(super) origin: u64,
    pub(super) at: u64,
    pub(super) limit: u64,
    pub(super) indices: Vec<(u64, Vec<u8>)>,
}

/// What:
/// Inspect only the top-level headers and the movie metadata.
/// Why:
/// A large mdat can precede moov.
/// Seeking across it keeps open cost
/// independent of the song's compressed length.
/// In TypeScript,
/// `for (const box of root) if (box.type === "moov") read(box)`.
pub(super) fn locate<R: Read + Seek>(
    input: &mut R,
    start: u64,
    allowance: usize,
    tail_available: bool,
) -> io::Result<Movie> {
    let limit = if tail_available {
        input.seek(SeekFrom::End(0))?
    } else {
        u64::MAX
    };
    let mut at = start;
    let mut movie = None;
    let mut media = None;
    let mut indices = Vec::new();
    let mut available = allowance;
    while let Some(item) = header(input, at, limit)? {
        if at == start && &item.kind != b"ftyp" {
            return Err(unsupported("MP4 file type must come first"));
        }
        if &item.kind == b"moof" {
            // Stream the first fragment on demand, starting at the header.
            break;
        }
        at = item.body.end;
        match &item.kind {
            b"moov" => {
                if movie.is_some() {
                    return Err(unsupported("multiple MP4 movie headers"));
                }
                movie = Some(metadata::read(input, item.body, allowance)?);
            }
            b"mdat" => {
                if media.is_some() {
                    return Err(unsupported("multiple MP4 media boxes"));
                }
                media = Some(item.body);
            }
            b"sidx" if tail_available => {
                let mut index = Vec::new();
                append(input, &mut index, at - item.body.start, available)?;
                available -= index.len();
                if index.is_empty() {
                    return Err(invalid("empty MP4 segment index"));
                }
                indices.try_reserve(1).map_err(io::Error::other)?;
                indices.push((at, index));
            }
            _ => {}
        }
        if !tail_available && movie.is_some() && media.is_some() {
            break;
        }
    }
    let metadata = movie.ok_or_else(|| return invalid("missing MP4 movie"))?;
    return Ok(Movie {
        metadata,
        data: media,
        origin: start,
        at,
        limit,
        indices,
    });
}
