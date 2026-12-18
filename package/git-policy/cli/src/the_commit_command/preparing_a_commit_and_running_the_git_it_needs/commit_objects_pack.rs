//! What:
//!  The blobs of one commit's corrected files,
//!  written into a single pack file and its index in this process,
//!  deflated on as many threads as the machine reports.
//! Why:
//!  A commit that names the files a policy corrects writes their bytes into the private index before the policies run,
//!  so the correction is known before anything is staged and each corrected entry is staged once.
//!  An entry written that way names a blob nothing has written yet,
//!  and `git write-tree` refuses an index that names an object no store holds.
//!  Measured on the round's rented machine (issue 6358's page,
//!  section 11):
//!  10,000 such blobs written as loose objects cost 877 to 1,230 ms,
//!  and the same 10,000 written into one pack with its index cost 293 to 298 ms,
//!  because a loose object is a file and a rename each and a pack is one file and one rename.
//!  So the blobs go into one pack,
//!  and the store Git reads is the commit's own object directory.
//!  A commit that stages nothing from the worktree writes no pack,
//!  and a commit whose only staged paths are the ones a policy corrected writes none either,
//!  because the pass writes those blobs itself.
//!
//!  The deflates are 78 per cent of that 293 to 298 ms and each blob deflates on its own,
//!  so they run on `available_parallelism` threads and nothing is shared between them.
//!  A part the system refuses a thread for is deflated on the thread that asked,
//!  so the refusal costs only the overlap and the pack holds the same bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const blobs = await deflateOnThreads(contents); // one window per thread
//! writeAtomically(objects, `pack-${sum}.pack`, packOf(blobs)); writeAtomically(objects, `pack-${sum}.idx`, indexOf(blobs));
//! ```

/// The whole index file reader and writer this pack's entries are described by,
/// and the checksum of its bytes.
use crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::checksum_of;
/// The number of object-name bytes the format takes.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The repository's object format,
/// which decides the object-name length and the checksum.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The scoped start that runs the deflate on the calling thread when the system refuses a thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::{
    Started,
    start_or_run_with,
};
/// The one place a thread scope is made callable,
/// and the body it carries.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::{
    ScopeBody,
    in_thread_scope,
};
/// `Vec<u8>` is the owned byte list every part of the pack is built from.
use std::io::Write as _;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The pack format's signature,
///  which every pack file begins with.
/// Why:
///  Git refuses a file in the pack folder whose first four bytes are not this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACK_SIGNATURE = Buffer.from('PACK');
/// ```
const PACK_SIGNATURE: &[u8; 4] = b"PACK";

/// What:
///  The pack format version Git writes today,
///  which holds the whole size in the entry header.
/// Why:
///  Version 2 is what every Git since 1.6 reads,
///  and version 3 exists only for a size field no blob here needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACK_VERSION = 2;
/// ```
const PACK_VERSION: u32 = 2;

/// What:
///  The object type of a blob in a pack entry's header,
///  which is `OBJ_BLOB` in Git's own numbering.
/// Why:
///  A corrected file's bytes are always a blob;
///  a tree,
///  a commit and a tag are never written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOB_TYPE = 3;
/// ```
const BLOB_TYPE: u64 = 3;

/// What:
///  The version 2 pack index's signature,
///  which is `\377tOc`.
/// Why:
///  Git tells a version 2 index from a version 1 one by these four bytes,
///  and refuses a file that has neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_SIGNATURE = Buffer.from([0xff, 0x74, 0x4f, 0x63]);
/// ```
const INDEX_SIGNATURE: &[u8; 4] = &[0xff, b't', b'O', b'c'];

/// What:
///  The pack index format version Git writes today.
/// Why:
///  Version 2 holds the fanout,
///  the names and the CRC-32s;
///  version 1 holds no CRC-32 and no large offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_VERSION = 2;
/// ```
const INDEX_VERSION: u32 = 2;

/// What:
///  How many buckets the index's fanout holds:
///  one for each value of an object name's first byte.
/// Why:
///  Git reads the fanout to find the range of names worth searching,
///  so its own count is fixed by the format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FANOUT_BUCKETS = 256;
/// ```
const FANOUT_BUCKETS: usize = 256;

/// What:
///  How many packed bytes one pass over the blobs may hold at once before the next window starts.
/// Why:
///  The deflated bytes of 10,000 files of the measured shape are 858 KiB,
///  and a window of 64 MiB keeps a commit of a few hundred megabytes of corrected text inside one pass
///  without holding the whole change twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_BYTES = 64 << 20;
/// ```
const WINDOW_BYTES: usize = 64 << 20;

/// What:
///  The deflated bytes of one blob,
///  as it will stand in the pack.
/// Why:
///  The pack's entry header carries the object's size and its deflated bytes follow it,
///  and the CRC-32 the index records is over the two together,
///  so both are kept beside the object's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packed = { name: Vec<u8>; crc: u32; offset: u64 };
/// ```
struct Packed {
    /// The object's name.
    name: Vec<u8>,
    /// The CRC-32 of the entry as it stands in the pack.
    crc: u32,
    /// Where the entry starts in the pack.
    offset: u64,
}

/// What:
///  One blob's deflated entry bytes,
///  before the pack is assembled.
/// Why:
///  The header carries the size of the object and not of the deflated bytes,
///  so the size and the deflated body are kept apart until the pack places them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { name: Vec<u8>; size: u64; body: Vec<u8> };
/// ```
struct Entry {
    /// The object's name.
    name: Vec<u8>,
    /// The size of the object's own bytes,
    /// which the header names.
    size: u64,
    /// The deflated body.
    body: Vec<u8>,
}

/// What:
///  The CRC-32 of some bytes,
///  as a pack index records it.
/// Why:
///  A version 2 index holds one CRC-32 per object over that object's packed entry,
///  and `git verify-pack` checks it;
///  a bitwise loop gives the same 32 bits and needs no table and no crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crc32 = (bytes) => { let crc = 0xffffffff; for (const byte of bytes) { crc ^= byte; for (let b = 0; b < 8; b += 1) crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1)); } return (crc ^ 0xffffffff) >>> 0; };
/// ```
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _bit in 0..8 {
            let carry: bool = crc & 1 == 1;
            crc >>= 1;
            if carry {
                crc ^= 0xedb8_8320;
            }
        }
    }
    return crc ^ 0xffff_ffff;
}

/// What:
///  One object's entry header in a pack:
///  the type and the low four bits of the size in the first byte,
///  then seven bits a byte while the size lasts.
/// Why:
///  Git reads the size this way,
///  and the deflated bytes follow the header with nothing between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryHeader(type, size) { const out = []; let first = (type << 4) | (size & 0x0f); size >>>= 4; while (size > 0) { out.push(first | 0x80); first = size & 0x7f; size >>>= 7; } out.push(first); return Buffer.from(out); }
/// ```
fn entry_header(
    object_type: u64,
    size: u64,
) -> Vec<u8> {
    let mut first: u8 = ((object_type << 4) | (size & 0x0f)) as u8;
    let mut rest: u64 = size >> 4;
    let mut out: Vec<u8> = Vec::new();
    while rest > 0 {
        out.push(first | 0x80);
        first = (rest & 0x7f) as u8;
        rest >>= 7;
    }
    out.push(first);
    return out;
}

/// What:
///  How many threads the deflates may use:
///  what the machine reports it can run,
///  and never more than there are blobs.
/// Why:
///  The number comes from the machine and not from a constant,
///  so a commit on a two-core machine starts two threads and one on thirty-two starts thirty-two,
///  and a commit of three blobs starts three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workers = Math.max(1, Math.min(availableParallelism(), blobs.length));
/// ```
fn workers_for(blobs: usize) -> usize {
    let reported: usize = match std::thread::available_parallelism() {
        Ok(count) => count.get(),
        Err(_) => 1,
    };
    return reported.max(1).min(blobs.max(1));
}

/// What:
///  The blobs deflated,
///  one window at a time,
///  on `workers_for` threads,
///  each with the object name its bytes hash to.
/// Why:
///  A deflate shares nothing with another blob's,
///  so the work splits by index and each thread writes only its own slots of the answer.
///  The window keeps a commit of a great many large files from holding every object's bytes twice,
///  and it starts a new set of threads only after the last window's are joined.
///  A slot a thread did not fill is no answer at all,
///  which the caller reads as a pack it must not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = contents.map(() => undefined); for (const window of windows) await Promise.all(chunks.map(deflateInto(out))); return out.every(set) ? out : undefined;
/// ```
fn deflate_in_parallel(
    contents: &[Vec<u8>],
    format: ObjectFormat,
) -> Option<Vec<Entry>> {
    let mut names: Vec<Vec<u8>> = Vec::with_capacity(contents.len());
    for content in contents {
        names.push(crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_proofs::blob_name(
            content.as_slice(),
            format,
        ));
    }
    let mut entries: Vec<Option<Entry>> = Vec::with_capacity(contents.len());
    for _content in contents {
        entries.push(None);
    }
    let mut first: usize = 0;
    while first < contents.len() {
        let mut last: usize = first;
        let mut held: usize = 0;
        while last < contents.len() && (last == first || held < WINDOW_BYTES) {
            held += contents[last].len();
            last += 1;
        }
        deflate_a_window(contents, names.as_slice(), &mut entries, first, last);
        first = last;
    }
    let mut out: Vec<Entry> = Vec::with_capacity(contents.len());
    for entry in entries {
        out.push(entry?);
    }
    return Some(out);
}

/// What:
///  One run of slots of a window,
///  deflated on a thread or on the thread that asked when the system refused one.
/// Why:
///  Each job owns its slice of slots and writes no other,
///  so the same function serves a worker thread and the fallback run in turn,
///  and the bytes it deflates are the same either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deflatePart([partContents, partNames, chunk]) { partContents.forEach((content, at) => { chunk[at] = makeEntry(content, partNames[at]); }); }
/// ```
fn deflate_part(
    (part_contents, part_names, chunk): (&[Vec<u8>], &[Vec<u8>], &mut [Option<Entry>])
) {
    for (at, content) in part_contents.iter().enumerate() {
        chunk[at] = Some(Entry {
            name: part_names[at].clone(),
            size: content.len() as u64,
            // What: the object's own bytes, with no `blob <size>` framing.
            // Why:  a loose object carries the framing, and a pack entry does not: its type and size stand
            //  in the entry header, and Git inflates the body straight into the object.
            //  A body that carries the framing inflates to bytes the entry's size denies, and
            //  `git index-pack` answers `pack has bad object ... inflate returned -5`.
            //  Level 1 is Git's own default for the objects a commit writes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // body: zlib.deflateSync(content, { level: 1 })
            // ```
            body: miniz_oxide::deflate::compress_to_vec_zlib(content.as_slice(), 1),
        });
    }
}

/// What:
///  One window of blobs,
///  deflated across the threads the machine reports.
/// Why:
///  `std::thread::scope` lets a thread borrow the caller's slices,
///  so no blob's bytes are copied to reach a worker and none outlive the call.
///  A job the system refuses a thread for runs on the thread that asked instead
///  (`start_or_run_with`);
///  a refused thread costs only the overlap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// threadScope((scope) => { for (const part of parts) started.push(startOrRunWith(scope, part, deflatePart)); });
/// ```
fn deflate_a_window(
    contents: &[Vec<u8>],
    names: &[Vec<u8>],
    entries: &mut [Option<Entry>],
    first: usize,
    last: usize,
) {
    let workers: usize = workers_for(last - first);
    let each: usize = (last - first).div_ceil(workers);
    let window_contents: &[Vec<u8>] = &contents[first..last];
    let window_names: &[Vec<u8>] = &names[first..last];
    let slots: &mut [Option<Entry>] = &mut entries[first..last];
    in_thread_scope(DeflateWindow {
        slots,
        contents: window_contents,
        names: window_names,
        each,
    });
}

/// What:
///  One window of slots and the blob bytes its chunks deflate.
/// Why:
///  `std::thread::scope` accepts only a callable,
///  so the scoped body carries its slices in a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface DeflateWindow { slots: Entry[]; contents: Vec<Vec<u8>>; names: Vec<Vec<u8>>; each: number }
/// ```
struct DeflateWindow<'env> {
    slots: &'env mut [Option<Entry>],
    contents: &'env [Vec<u8>],
    names: &'env [Vec<u8>],
    each: usize,
}

impl<'env> ScopeBody<'env> for DeflateWindow<'env> {
    type Output = ();

    fn run<'scope>(
        self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
    ) -> Self::Output {
        let mut offset: usize = 0;
        // What: one job for each run of slots, taken from the slice itself.
        // Why:  `chunks_mut` hands out disjoint mutable slices, so no two jobs can reach one slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let started = []; for (const chunk of chunks(slots, each)) started.push(startOrRunWith(scope, [contents.slice(offset), names.slice(offset), chunk], deflatePart));
        // ```
        let mut started: Vec<Started<'scope, ()>> = Vec::new();
        for chunk in self.slots.chunks_mut(self.each) {
            let taken: usize = chunk.len();
            let part_contents: &[Vec<u8>] = &self.contents[offset..offset + taken];
            let part_names: &[Vec<u8>] = &self.names[offset..offset + taken];
            offset += taken;
            // What: the start of one run of slots, on a thread or on this one when the system refuses the thread.
            // Why:  the part is deflated the same way either way, and a refused thread is no end to the commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // started.push(startOrRunWith(scope, [partContents, partNames, chunk], deflatePart));
            // ```
            started.push(start_or_run_with(
                scope,
                (part_contents, part_names, chunk),
                deflate_part,
            ));
        }
        for work in started {
            // What: the value or panic a job gave, raised here as the scope would have raised it.
            // Why:  a job that ran inline is no scoped thread for `std::thread::scope` to join, so its panic is carried here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (work.join() instanceof Panic) throw payload;
            // ```
            if let Err(payload) = work.join() {
                std::panic::resume_unwind(payload);
            }
        }
    }
}

/// What:
///  The pack's bytes:
///  its header,
///  one entry a blob in the order given,
///  and its own checksum.
/// Why:
///  One file and one rename is what this route buys over a loose file and a rename for every object,
///  and the checksum is the pack's own name,
///  which Git reads as the file's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pack = [signature, version, count, ...entries, sum];
/// ```
fn pack_of(
    entries: &[Entry],
    hash: fn(&[u8]) -> Vec<u8>,
) -> (Vec<u8>, Vec<Packed>) {
    let mut pack: Vec<u8> = Vec::new();
    pack.extend_from_slice(PACK_SIGNATURE);
    pack.extend_from_slice(&PACK_VERSION.to_be_bytes());
    pack.extend_from_slice(&(entries.len() as u32).to_be_bytes());
    let mut packed: Vec<Packed> = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut bytes: Vec<u8> = entry_header(BLOB_TYPE, entry.size);
        bytes.extend_from_slice(entry.body.as_slice());
        let offset: u64 = pack.len() as u64;
        let crc: u32 = crc32(bytes.as_slice());
        pack.extend_from_slice(bytes.as_slice());
        packed.push(Packed {
            name: entry.name.clone(),
            crc,
            offset,
        });
    }
    let sum: Vec<u8> = hash(pack.as_slice());
    pack.extend_from_slice(sum.as_slice());
    return (pack, packed);
}

/// What:
///  The pack's index,
///  in version 2:
///  the fanout,
///  the names,
///  the CRC-32s,
///  the offsets and two checksums.
/// Why:
///  Git resolves an object's name to its offset in the pack through this file,
///  and reads a pack with no index beside it as unindexed,
///  so the pack is not usable until both files are there.
///  A pack this writes holds at most a commit's corrected files,
///  so every offset fits the 31 bits Git reads here and no large-offset table is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexOf(packed, sum, hash) { const sorted = packed.sortBy(name); const out = [signature, version, fanout, names, crcs, offsets, sum]; out.push(hash(out)); return out; }
/// ```
fn index_of(
    mut packed: Vec<Packed>,
    pack_sum: &[u8],
    hash: fn(&[u8]) -> Vec<u8>,
) -> Vec<u8> {
    packed.sort_by(by_name);
    let mut index: Vec<u8> = Vec::with_capacity(
        packed.len() * 28 + FANOUT_BUCKETS * 4 + name_length(ObjectFormat::Sha1) * 2,
    );
    index.extend_from_slice(INDEX_SIGNATURE);
    index.extend_from_slice(&INDEX_VERSION.to_be_bytes());
    let mut counts: [u32; FANOUT_BUCKETS] = [0; FANOUT_BUCKETS];
    for one in &packed {
        // An object name is at least one byte long, so its first byte is always there.
        let bucket: usize = match one.name.first() {
            Some(byte) => usize::from(*byte),
            None => 0,
        };
        counts[bucket] += 1;
    }
    let mut running: u32 = 0;
    for count in counts {
        running += count;
        index.extend_from_slice(&running.to_be_bytes());
    }
    for one in &packed {
        index.extend_from_slice(one.name.as_slice());
    }
    for one in &packed {
        index.extend_from_slice(&one.crc.to_be_bytes());
    }
    for one in &packed {
        index.extend_from_slice(&(one.offset as u32).to_be_bytes());
    }
    index.extend_from_slice(pack_sum);
    let own: Vec<u8> = hash(index.as_slice());
    index.extend_from_slice(own.as_slice());
    return index;
}

/// What:
///  Writes `bytes` under `name` inside `folder`,
///  beside the name and renamed onto it.
/// Why:
///  Git reads a half-written pack as an unindexed one and refuses the objects in it,
///  so neither file's name may ever hold anything but the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(tmp, bytes); renameSync(tmp, join(folder, name));
/// ```
fn write_atomically(
    folder: &Path,
    name: &str,
    bytes: &[u8],
) -> std::io::Result<()> {
    let temporary: PathBuf = folder.join(format!("tmp-{name}"));
    let target: PathBuf = folder.join(name);
    let mut handle: std::fs::File = std::fs::File::create(temporary.as_path())?;
    handle.write_all(bytes)?;
    drop(handle);
    return std::fs::rename(temporary.as_path(), target.as_path());
}

/// What:
///  One commit's own pack:
///  the objects its entries name,
///  added as it learns them and written whole.
/// Why:
///  The staging writes the worktree's bytes into it before the policies read the candidates,
///  and a pass that corrects a path adds the corrected bytes to the same pack,
///  so a correcting commit starts no `git hash-object` at all and every entry names an object that exists.
///  A pack is written whole under a name its own checksum gives,
///  and a later revision is a new name,
///  because Git reads a pack whose file changed under it as a store it must re-read.
///  Each revision is one assembly and one write,
///  which is 40 ms for 10,000 objects on the round's rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pack = new Pack(objects, format); pack.add(worktreeBytes); pack.write(); // then pack.add(corrected); pack.write();
/// ```
pub struct Pack {
    /// The folder the pack and its index stand in.
    folder: PathBuf,
    /// The repository's object format,
    /// which every blob's name and the pack's checksum take.
    format: ObjectFormat,
    /// The entries,
    /// in the order they were added.
    entries: Vec<Entry>,
}

impl Pack {
    /// What:
    ///  A pack that writes into `objects` in `format`,
    ///  holding nothing yet.
    /// Why:
    ///   The folder is made on the first write,
    ///  so a commit that stages nothing creates no directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pack = new Pack(join(objects, 'pack'), format);
    /// ```
    pub(crate) fn new(
        objects: &Path,
        format: ObjectFormat,
    ) -> Pack {
        return Pack {
            folder: objects.join("pack"),
            format,
            entries: Vec::new(),
        };
    }

    /// The repository's object format,
    /// which the caller names its corrected blobs with.
    pub(crate) fn format(&self) -> ObjectFormat {
        return self.format;
    }

    /// What:
    ///  Deflates these objects,
    ///  on the machine's own threads,
    ///  and keeps them for the next write.
    /// Why:
    ///  A pass's corrected bytes and the worktree's bytes are added at different moments
    ///  and written together,
    ///  so adding and writing are two steps.
    ///  A slot a worker did not fill is no answer at all,
    ///  and the caller then declines this route.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(contents): boolean { const entries = deflateInParallel(contents, this.format); if (!entries) return false; this.entries.push(...entries); return true; }
    /// ```
    pub(crate) fn add(
        &mut self,
        contents: &[Vec<u8>],
    ) -> bool {
        if contents.is_empty() {
            return true;
        }
        let Some(entries) = deflate_in_parallel(contents, self.format) else {
            return false;
        };
        self.entries.extend(entries);
        return true;
    }

    /// What:
    ///  Writes every object this pack holds into one pack file and its index,
    ///  and answers whether both landed.
    /// Why:
    ///  Git finds an object through the index,
    ///  so a pack without one is a store it cannot search,
    ///  and both files are renamed into place so neither name ever holds half a file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(): boolean { if (!entries.length) return true; const (pack, packed) = packOf(entries, hash); writeAtomically(pack); writeAtomically(indexOf(packed)); }
    /// ```
    pub(crate) fn write(&self) -> bool {
        if self.entries.is_empty() {
            return true;
        }
        let hash: fn(&[u8]) -> Vec<u8> = checksum_of(self.format);
        let (pack, packed): (Vec<u8>, Vec<Packed>) = pack_of(self.entries.as_slice(), hash);
        // The pack's own checksum is its last bytes, and its name in the folder.
        let sum_at: usize = pack.len() - name_length(self.format);
        let pack_sum: String =
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes(&pack[sum_at..]);
        let index: Vec<u8> = index_of(packed, &pack[sum_at..], hash);
        if std::fs::create_dir_all(self.folder.as_path()).is_err() {
            return false;
        }
        if write_atomically(
            self.folder.as_path(),
            format!("pack-{pack_sum}.pack").as_str(),
            pack.as_slice(),
        )
        .is_err()
        {
            return false;
        }
        return write_atomically(
            self.folder.as_path(),
            format!("pack-{pack_sum}.idx").as_str(),
            index.as_slice(),
        )
        .is_ok();
    }
}

/// What:
///  The order two packed entries sort in,
///  by object name.
/// Why:
///  `slice::sort_by` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byName(left: Packed, right: Packed): number {
///   return compare(left.name, right.name);
/// }
/// ```
fn by_name(left: &Packed, right: &Packed) -> std::cmp::Ordering {
    return left.name.cmp(&right.name);
}

/// Controls for the pack writer's threads stay out of the release executable.
#[cfg(test)]
#[path = "commit_objects_pack_tests.rs"]
mod tests;
