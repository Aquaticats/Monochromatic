//! Content IDs derived from small header and tail reads (behind `service`).
//!
//! - FLAC:
//!   STREAMINFO sample rate,
//!   channels,
//!   bit depth,
//!   total samples,
//!   and audio MD5 (1 read of 4 KiB).
//!   An all-zero MD5 falls back to the raw check.
//! - Ogg Opus:
//!   OpusHead pre-skip and output gain,
//!   plus the last Ogg page's serial,
//!   granule,
//!   and payload.
//!   Verifies `OpusHead` on the 4 KiB head read before issuing any tail read,
//!   so Ogg Vorbis `.ogg`/`.oga` files skip the wasted 24 KiB and 65 KiB tail reads.
//! - Everything else (or files that do not parse):
//!   file size plus first and last 64 KiB.

/// Import the content domain tag from `cache_derive`.
use crate::cache_derive::DOMAIN_CONTENT;

/// Import standard I/O result type for the `ReadAt` trait.
use std::io;

/// Import `XxHash3_128` for fast,
/// platform-independent 128-bit content IDs.
use twox_hash::XxHash3_128;

/// Bytes read from the head of a FLAC or Ogg file.
pub const HEAD_READ: usize = 4096;
/// Initial tail read size for an Ogg Opus file.
pub const OPUS_TAIL_READ: usize = 24 * 1024;
/// Maximum legal byte length of a single Ogg page (27 header + 255 lacing + 255 * 255 body).
pub const OGG_MAX_PAGE: usize = 27 + 255 + 255 * 255;
/// Head and tail read size for raw fallback hashing.
pub const RAW_READ: usize = 64 * 1024;

/// Audio container family chosen from the file extension (parsing always has the final word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// `.flac`
    Flac,
    /// `.opus`,
    /// `.ogg`,
    /// `.oga`
    Opus,
    /// Any other extension.
    Other,
}

/// Extension-based container classification applied before parsing the bytes.
impl Format {
    /// Classify a file name case-insensitively by extension.
    pub fn from_name(name: &str) -> Format {
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "flac" => return Format::Flac,
            "opus" | "ogg" | "oga" => return Format::Opus,
            _ => return Format::Other,
        }
    }
}

/// Hash the content domain tag,
/// format byte,
/// and parts with `XXH3-128`.
fn hash_content(
    tag: u8,
    parts: &[&[u8]],
) -> u128 {
    let mut total_len = DOMAIN_CONTENT.len() + 1;
    for part in parts {
        total_len += part.len();
    }
    let mut material: Vec<u8> = Vec::with_capacity(total_len);
    material.extend_from_slice(DOMAIN_CONTENT);
    material.push(tag);
    for part in parts {
        material.extend_from_slice(part);
    }
    return XxHash3_128::oneshot(&material);
}

/// Parse a FLAC content ID from the head bytes,
/// returning `None` if unparseable or MD5 is all zero.
pub fn flac_id(head: &[u8]) -> Option<u128> {
    if head.len() < 42 || &head[..4] != b"fLaC" || (head[4] & 0x7f) != 0 {
        return None;
    }
    let block_len = u32::from_be_bytes([0, head[5], head[6], head[7]]);
    if block_len != 34 {
        return None;
    }
    let info = &head[8..42];
    let md5 = &info[18..34];
    if md5.iter().all(|byte| return *byte == 0) {
        return None;
    }
    return Some(hash_content(1, &[&info[10..34]]));
}

/// Build the 256-entry lookup table for Ogg's unreflected CRC-32 (polynomial `0x04c11db7`).
const fn build_ogg_crc_table() -> [u32; 256] {
    let mut table: [u32; 256] = [0_u32; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut crc: u32 = (i as u32) << 24;
        let mut bit: usize = 0;
        while bit < 8 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ 0x04c1_1db7;
            } else {
                crc <<= 1;
            }
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    return table;
}

/// Precomputed lookup table for fast allocation-free Ogg CRC-32 checks.
const OGG_CRC_TABLE: [u32; 256] = build_ogg_crc_table();

/// Compute Ogg CRC-32 over a complete page slice,
/// treating bytes `22..26` as zeros without copying.
fn ogg_page_crc(page: &[u8]) -> u32 {
    let mut crc: u32 = 0;
    for (index, byte) in page.iter().enumerate() {
        let effective = if (22..26).contains(&index) {
            0_u8
        } else {
            *byte
        };
        let table_index = ((crc >> 24) as u8 ^ effective) as usize;
        crc = (crc << 8) ^ OGG_CRC_TABLE[table_index];
    }
    return crc;
}

/// Parsed fields of a verified Ogg page.
struct OggPage<'a> {
    /// Codec-sample position of the last packet that ends on this page.
    granule: i64,
    /// Stream serial number identifying the logical bitstream.
    serial: u32,
    /// Body bytes after the 27-byte header and the lacing table.
    payload: &'a [u8],
}

/// Verify and parse the Ogg page beginning at `offset`.
fn page_at(
    bytes: &[u8],
    offset: usize,
) -> Option<(OggPage<'_>, usize)> {
    if offset + 27 > bytes.len() || &bytes[offset..offset + 4] != b"OggS" || bytes[offset + 4] != 0
    {
        return None;
    }
    let seg_count = usize::from(bytes[offset + 26]);
    if offset + 27 + seg_count > bytes.len() {
        return None;
    }
    let mut body_len: usize = 0;
    for seg_len in &bytes[offset + 27..offset + 27 + seg_count] {
        body_len += usize::from(*seg_len);
    }
    let end = offset + 27 + seg_count + body_len;
    if end > bytes.len() {
        return None;
    }
    let page_slice = &bytes[offset..end];
    let expected_crc = u32::from_le_bytes([
        page_slice[22],
        page_slice[23],
        page_slice[24],
        page_slice[25],
    ]);
    if ogg_page_crc(page_slice) != expected_crc {
        return None;
    }
    let granule = i64::from_le_bytes([
        page_slice[6],
        page_slice[7],
        page_slice[8],
        page_slice[9],
        page_slice[10],
        page_slice[11],
        page_slice[12],
        page_slice[13],
    ]);
    let serial = u32::from_le_bytes([
        page_slice[14],
        page_slice[15],
        page_slice[16],
        page_slice[17],
    ]);
    return Some((
        OggPage {
            granule,
            serial,
            payload: &page_slice[27 + seg_count..],
        },
        end,
    ));
}

/// Extract the verified `OpusHead` `(pre_skip, gain)` bytes from the first page of an Ogg stream.
fn opus_head_fields(head: &[u8]) -> Option<(&[u8], &[u8])> {
    let (first_page, _) = page_at(head, 0)?;
    let payload = first_page.payload;
    if payload.len() < 19 || &payload[..8] != b"OpusHead" {
        return None;
    }
    return Some((&payload[10..12], &payload[16..18]));
}

/// Find the last verified Ogg page in `tail` that ends exactly at the end of the file.
fn last_page(tail: &[u8]) -> Option<OggPage<'_>> {
    let mut pos = tail.len().saturating_sub(27);
    loop {
        if let Some((page, end)) = page_at(tail, pos)
            && end == tail.len()
        {
            return Some(page);
        }
        if pos == 0 {
            return None;
        }
        pos -= 1;
    }
}

/// Compute an Ogg Opus content ID from head and tail buffers.
pub fn opus_id(
    head: &[u8],
    tail: &[u8],
) -> Option<u128> {
    let (pre_skip, gain) = opus_head_fields(head)?;
    let last = last_page(tail)?;
    return Some(hash_content(
        2,
        &[
            gain,
            pre_skip,
            &last.serial.to_le_bytes(),
            &last.granule.to_le_bytes(),
            last.payload,
        ],
    ));
}

/// Compute the raw fallback content ID from file size plus head and tail slices.
pub fn raw_id(
    size: u64,
    head: &[u8],
    tail: &[u8],
) -> u128 {
    return hash_content(3, &[&size.to_le_bytes(), head, tail]);
}

/// Random-access file source implemented by platform code (desktop `File`,
/// Android `ParcelFileDescriptor`).
pub trait ReadAt {
    /// Total file size in bytes.
    fn size(&self) -> u64;
    /// Read exactly `buf.len()` bytes starting at `offset`.
    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()>;
}

/// Read helper that tracks the number of physical read calls made.
fn read_chunk(
    file: &dyn ReadAt,
    offset: u64,
    len: usize,
    reads: &mut u32,
) -> io::Result<Vec<u8>> {
    let mut buf: Vec<u8> = vec![0_u8; len];
    file.read_at(offset, &mut buf)?;
    *reads += 1;
    return Ok(buf);
}

/// Compute the 128-bit content ID and count how many read calls were issued.
pub fn content_id(
    file: &dyn ReadAt,
    format: Format,
) -> io::Result<(u128, u32)> {
    let size = file.size();
    let mut reads: u32 = 0;
    match format {
        Format::Flac => {
            let head = read_chunk(file, 0, HEAD_READ.min(size as usize), &mut reads)?;
            if let Some(id) = flac_id(&head) {
                return Ok((id, reads));
            }
        }
        Format::Opus => {
            let head = read_chunk(file, 0, HEAD_READ.min(size as usize), &mut reads)?;
            // Check OpusHead before reading any tail bytes so Ogg Vorbis skips wasted tail reads.
            if opus_head_fields(&head).is_some() {
                let tail_len = OPUS_TAIL_READ.min(size as usize);
                let tail = read_chunk(file, size - tail_len as u64, tail_len, &mut reads)?;
                if let Some(id) = opus_id(&head, &tail) {
                    return Ok((id, reads));
                }
                if (tail_len as u64) < size {
                    let max_len = OGG_MAX_PAGE.min(size as usize);
                    let wide_tail = read_chunk(file, size - max_len as u64, max_len, &mut reads)?;
                    if let Some(id) = opus_id(&head, &wide_tail) {
                        return Ok((id, reads));
                    }
                }
            }
        }
        Format::Other => {}
    }
    let raw_len = RAW_READ.min(size as usize);
    let head = read_chunk(file, 0, raw_len, &mut reads)?;
    let tail = if (size as usize) <= RAW_READ {
        Vec::new()
    } else {
        read_chunk(file, size - raw_len as u64, raw_len, &mut reads)?
    };
    return Ok((raw_id(size, &head, &tail), reads));
}

/// Read-at wrapper for a standard `std::fs::File`.
pub struct FileReadAt {
    /// Open file handle used for positioned reads.
    file: std::fs::File,
    /// Total byte length captured when the file was opened.
    size: u64,
}

/// Constructor for the file-backed reader.
impl FileReadAt {
    /// Open `path` read-only and capture its size.
    pub fn open(path: &std::path::Path) -> io::Result<FileReadAt> {
        let file = std::fs::File::open(path)?;
        let size = file.metadata()?.len();
        return Ok(FileReadAt {
            file,
            size,
        });
    }
}

/// Expose a standard file through the `ReadAt` trait.
impl ReadAt for FileReadAt {
    /// Report the file length captured at open.
    fn size(&self) -> u64 {
        return self.size;
    }

    /// Fill `buf` from `offset` with a positioned read.
    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()> {
        return crate::cache_store::read_exact_at(&self.file, buf, offset);
    }
}
