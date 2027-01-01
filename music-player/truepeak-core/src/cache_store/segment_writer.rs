//! Streaming writer for one array level of a new segment (behind `service`).

/// Import segment naming and chunk helpers.
use super::segment_format::{
    chunk_nonce,
    rec_id,
    records_per_chunk,
    seg_file,
};
/// Import the chunk width and index entry width constants.
use super::{
    CHUNK,
    ENTRY_LEN,
    IoStats,
};

/// Import AES-256-GCM for sealing buffered chunks.
use aes_gcm::{
    Aes256Gcm,
    Nonce,
    aead::{
        AeadInOut,
        inout::InOutBuf,
    },
};

/// Import filesystem and I/O helpers.
use std::fs;
/// Import standard I/O types and the write trait.
use std::io::{
    self,
    Write,
};
/// Import path types for temporary and final segment files.
use std::path::{
    Path,
    PathBuf,
};

/// Streaming writer for one level of one array inside a new segment.
pub(super) struct LevelWriter {
    /// Open temporary file receiving this level's ciphertext.
    file: fs::File,
    /// Temporary file path renamed into place on `finish`.
    tmp_path: PathBuf,
    /// Final segment file path.
    final_path: PathBuf,
    /// Directory holding the segment files.
    dir: PathBuf,
    /// Store family byte included in every chunk nonce.
    family: u8,
    /// Array index this writer fills.
    array: usize,
    /// Level index this writer fills.
    level: usize,
    /// Record width in bytes for this level.
    rec_len: usize,
    /// Pending plaintext bytes of the current chunk.
    buf: Vec<u8>,
    /// Number of chunks flushed so far.
    chunk_index: u64,
    /// Number of records written at this level.
    count: u64,
    /// First record id written in the current chunk.
    first_id: u64,
    /// Last record id written so far.
    last_id: u64,
    /// Higher-level index writer created when the second chunk starts.
    parent: Option<Box<LevelWriter>>,
}

/// Write and seal one array level and its index levels.
impl LevelWriter {
    /// Create a temp file for `(seg_id, array, level)`.
    pub(super) fn new(
        dir: &Path,
        seg_id: u128,
        family: u8,
        array: usize,
        level: usize,
        rec_len: usize,
    ) -> io::Result<LevelWriter> {
        let final_path = seg_file(dir, seg_id, array, level);
        let tmp_path = final_path.with_extension("tmp");
        let file = fs::File::create(&tmp_path)?;
        return Ok(LevelWriter {
            file,
            tmp_path,
            final_path,
            dir: dir.to_path_buf(),
            family,
            array,
            level,
            rec_len,
            buf: Vec::with_capacity(CHUNK),
            chunk_index: 0,
            count: 0,
            first_id: 0,
            last_id: u64::MAX,
            parent: None,
        });
    }

    /// Append one sorted record,
    /// emitting an index entry when a new chunk begins.
    pub(super) fn push(
        &mut self,
        record: &[u8],
        seg_id: u128,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
    ) -> io::Result<()> {
        if self.buf.is_empty() {
            let current_id = rec_id(record);
            if self.chunk_index == 0 {
                self.first_id = current_id;
            } else {
                if self.parent.is_none() {
                    let mut up = Box::new(LevelWriter::new(
                        &self.dir,
                        seg_id,
                        self.family,
                        self.array,
                        self.level + 1,
                        ENTRY_LEN,
                    )?);
                    let mut first_entry: [u8; ENTRY_LEN] = [0_u8; ENTRY_LEN];
                    first_entry[..8].copy_from_slice(&self.first_id.to_be_bytes());
                    first_entry[8] = 0;
                    up.push(&first_entry, seg_id, cipher, stats)?;
                    self.parent = Some(up);
                }
                let mut next_entry: [u8; ENTRY_LEN] = [0_u8; ENTRY_LEN];
                next_entry[..8].copy_from_slice(&current_id.to_be_bytes());
                next_entry[8] = u8::from(current_id == self.last_id);
                if let Some(up) = self.parent.as_mut() {
                    up.push(&next_entry, seg_id, cipher, stats)?;
                }
            }
        }
        self.last_id = rec_id(record);
        self.buf.extend_from_slice(record);
        self.count += 1;
        if self.buf.len() == records_per_chunk(self.rec_len) * self.rec_len {
            self.flush(cipher, stats)?;
        }
        return Ok(());
    }

    /// Seal and write the buffered chunk.
    fn flush(
        &mut self,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
    ) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let nonce_bytes = chunk_nonce(self.family, self.array, self.level, self.chunk_index);
        let nonce = Nonce::from(nonce_bytes);
        let tag = cipher
            .encrypt_inout_detached(&nonce, b"", InOutBuf::from(self.buf.as_mut_slice()))
            .map_err(|_| {
                return io::Error::other("AES-256-GCM encryption failed");
            })?;
        self.file.write_all(&self.buf)?;
        self.file.write_all(tag.as_slice())?;
        stats.written_bytes += self.buf.len() as u64 + 16;
        self.chunk_index += 1;
        self.buf.clear();
        return Ok(());
    }

    /// Flush,
    /// optionally fsync,
    /// and return per-level record counts and `(tmp, final)` rename pairs.
    pub(super) fn finish(
        mut self,
        cipher: &Aes256Gcm,
        stats: &mut IoStats,
        sync: bool,
    ) -> io::Result<(Vec<u64>, Vec<(PathBuf, PathBuf)>)> {
        self.flush(cipher, stats)?;
        if sync {
            self.file.sync_all()?;
            stats.fsyncs += 1;
        }
        let mut counts: Vec<u64> = vec![self.count];
        let mut names: Vec<(PathBuf, PathBuf)> = vec![(self.tmp_path, self.final_path)];
        if let Some(parent_writer) = self.parent.take() {
            let (parent_counts, parent_names) = parent_writer.finish(cipher, stats, sync)?;
            counts.extend(parent_counts);
            names.extend(parent_names);
        }
        return Ok((counts, names));
    }
}
