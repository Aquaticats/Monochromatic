//! What:
//!  Whether an index file holds a path with conflict stages,
//!  answered from a window of the file and never from the whole of it.
//! Why:
//!  The word-level pass asks this of the index `GIT_INDEX_FILE` names after a command failed,
//!  only to decide whether to tell a person the pass did not run,
//!  and the file may be as large as the bound the read takes.
//!  A read that held the file would hold a gibibyte of a person's index to answer one yes or no,
//!  inside a command that person is waiting for;
//!  this one holds the header,
//!  one entry and the path before it.
//!
//!  It answers `false` for every shape it cannot take,
//!  as the whole-file parser `repo_read_index::parse_index` declines them,
//!  because a file that does not read as Git writes it is one this pass never guesses about.
//! Gotcha:
//!  This is a second reading of Git's index format beside `repo_read_index::parse_index`,
//!  and the control `the_answer_is_the_one_the_whole_file_parse_gives` holds the two to one answer
//!  over indexes real Git wrote:
//!  a clean one,
//!  a conflicted one,
//!  a version 4 one,
//!  a split one,
//!  a truncated one and one that is no index at all.
//!  What this reading does not do is read an extension's body:
//!  none of `TREE`,
//!  `REUC`,
//!  `FSMN`,
//!  `UNTR`,
//!  `EOIE` or `IEOT` can hold a conflict stage,
//!  so their bytes are skipped,
//!  and Git itself answers three of those bodies it cannot read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holds: boolean = indexHoldsConflictStages('.git/index', ObjectFormat.Sha1, INDEX_LIMIT_BYTES);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::open_regular_file;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::INTENT_TO_ADD;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use std::fs::File;
use std::io::{
    BufRead,
    BufReader,
    Read,
};
use std::path::Path;

/// What:
///  The bytes of an index file's header:
///  the signature,
///  the version and the entry count.
///  Its siblings are the fields of one entry,
///  which are read one entry at a time.
/// Why:
///  The signature says the file is an index at all,
///  and the count says how many entries follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER_BYTES: u64 = 12;
/// ```
const HEADER_BYTES: usize = 12;

/// What:
///  The bytes of one entry before its object name:
///  the ten stat fields Git keeps for a path
///  (the two change times,
///  the two modification times,
///  the device,
///  the inode,
///  the mode,
///  the user,
///  the group and the size),
///  40 bytes of them.
///  Its sibling is the flags word,
///  which follows the object name.
/// Why:
///  The mode is the field at byte 24 that this reading judges,
///  so the fixed part of an entry has to be taken whole before it can be judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAT_BYTES: usize = 40;
/// ```
const STAT_BYTES: usize = 40;

/// What:
///  The longest fixed part of one entry this reading holds:
///  the stat fields,
///  the longest object name Git writes (32 bytes,
///  for a SHA-256 repository),
///  the flags word and the extended flags word.
///  Its siblings are the 20-byte name of a SHA-1 repository,
///  which needs less room,
///  and `HEADER_BYTES`,
///  which is not an entry.
/// Why:
///  The head is held in one array of this size,
///  so the buffer is a constant and never grows with the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_HEAD: usize = 76;
/// ```
const LONGEST_HEAD: usize = STAT_BYTES + 32 + 2 + 2;

/// What:
///  The longest path one entry may state,
///  as Git's own 12-bit name length allows it:
///  4,095 bytes,
///  the null terminator included.
///  Its siblings are the path length a version-4 entry states,
///  which is a prefix of an earlier path,
///  and `LONGEST_HEAD`,
///  which is the fixed part.
/// Why:
///  A file of zeros that never ends its name must not be read to its end,
///  so the name is read to this bound and the file is refused past it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_NAME: usize = 4095;
/// ```
const LONGEST_NAME: usize = 4095;

/// What:
///  The bytes of one extension's header:
///  its four-letter signature and its body's length.
///  Its sibling is `HEADER_BYTES`,
///  which is the file's own header.
/// Why:
///  An extension's body cannot hold a conflict stage,
///  so its length is what lets this reading step over it without holding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTENSION_HEADER_BYTES: usize = 8;
/// ```
const EXTENSION_HEADER_BYTES: usize = 8;

/// What:
///  The signatures of the extensions this reading steps over.
///  Its sibling is `link` and `sdir`,
///  which name an index held in two files,
///  and which are refused.
/// Why:
///  `parse_index` refuses an extension it does not know,
///  and a file it refuses is one this pass does not answer,
///  so the same six signatures are the ones this reading takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTENSIONS_TAKEN: readonly string[] = ['TREE', 'REUC', 'FSMN', 'UNTR', 'EOIE', 'IEOT'];
/// ```
const EXTENSIONS_TAKEN: &[&[u8]] = &[b"TREE", b"REUC", b"FSMN", b"UNTR", b"EOIE", b"IEOT"];

/// What:
///  The two signatures that name an index held in pieces:
///  `link`,
///  a split index's pointer at its shared file,
///  and `sdir`,
///  a sparse index's directory entries.
/// Why:
///  Neither file alone lists the paths of the index,
///  so a conflict stage may stand in the part this reading does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTENSIONS_REFUSED: readonly string[] = ['link', 'sdir'];
/// ```
const EXTENSIONS_REFUSED: &[&[u8]] = &[b"link", b"sdir"];

/// What:
///  The largest index file this reads,
///  a gibibyte.
/// Why:
///  A file that is not an index at all is read no further than this bound,
///  so a person's other file named by `GIT_INDEX_FILE` is refused instead of walked,
///  and an index larger than this is left to Git rather than read.
///  The value is the crate's own and is recorded where it was set:
///  `SPEC.md` gives it with the measurement behind it,
///  "An index is read up to a gigabyte,
///  the largest index this repository held at 3,097,973 bytes (measured 2026-11-09) and the bound the merge pass uses",
///  and its sibling in `converting_the_main_checkout/subvolume_index_files.rs` carries the same measurement and reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_LIMIT_BYTES: bigint = 1n << 30n;
/// ```
pub(crate) const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What:
///  The bytes of one index file,
///  read forward as far as the answer needs them and held only in a window.
///  Its siblings are `parse_index`,
///  which takes the whole file in one slice,
///  and `read_regular_file`,
///  which holds the whole file in one buffer.
/// Why:
///  The window is what keeps the memory of one answer a constant,
///  however large the file is.
/// Gotcha:
///  Every read is counted,
///  and every count is checked against the offset the entries and extensions end at,
///  because the file's trailing hash is not part of what is read here
///  and a read past that offset would take a byte of it for an entry's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Window { constructor(private reader: BufReader<File>, private taken = 0, private end: number) {} }
/// ```
struct Window {
    /// The file's bytes,
    /// read forward and buffered by a page or so and never held whole.
    reader: BufReader<File>,
    /// How many bytes of the file this has taken so far.
    taken: u64,
    /// The offset this reading must end at:
    /// the file's length less the trailing hash.
    end: u64,
}

impl Window {
    /// What:
    ///  How many bytes are left before the offset the reading must end at.
    /// Why:
    ///  A name is searched for its terminator only inside what is left,
    ///  so a file that never ends a name is refused instead of read to its own end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// left(): number { return Math.max(0, this.end - this.taken); }
    /// ```
    fn left(&self) -> u64 {
        return self.end.saturating_sub(self.taken);
    }

    /// What:
    ///  Take exactly `into.len()` bytes into `into`,
    ///  and answer whether they were there.
    /// Why:
    ///  The fixed part of an entry is a known number of bytes,
    ///  and a file that ends inside one does not read as Git writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fill(into: Uint8Array): boolean
    /// ```
    fn fill(
        &mut self,
        into: &mut [u8],
    ) -> Option<()> {
        // How many bytes this read would take; a read past the reading's own end is a refusal.
        let wanted: u64 = u64::try_from(into.len()).ok()?;
        if wanted > self.left() {
            return None;
        }
        // What: the bytes themselves, which `read_exact` answers only when it took every one of them.
        // Why:  a short read is the file ending inside the entry, which is a shape this reading does not answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!readExactly(this.reader, into)) return undefined;
        // ```
        self.reader.read_exact(into).ok()?;
        self.taken = self.taken.checked_add(wanted)?;
        // The read is the whole of this call, so the caller goes on with the bytes in `into`.
        return Some(());
    }

    /// What:
    ///  Step over `count` bytes without holding them.
    /// Why:
    ///  An extension's body cannot hold a conflict stage,
    ///  and an entry's padding holds nothing at all,
    ///  so both are read and dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skip(count: number): boolean
    /// ```
    fn skip(
        &mut self,
        count: u64,
    ) -> Option<()> {
        if count > self.left() {
            return None;
        }
        // What: the bytes of the skip, read through this reader's own page and dropped into the sink.
        // Why:  the sink holds nothing, so a body of any length costs the one page the reader already holds;
        //       the take stops the copy at the count, since the file goes on past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stepped = copy(this.reader.take(count), sink());
        // ```
        let stepped: u64 =
            std::io::copy(&mut self.reader.by_ref().take(count), &mut std::io::sink()).ok()?;
        if stepped != count {
            return None;
        }
        self.taken = self.taken.checked_add(stepped)?;
        return Some(());
    }

    /// What:
    ///  The name of one entry:
    ///  every byte up to the null that ends it,
    ///  read into `into`.
    /// Why:
    ///  Git writes one entry's path as a run of bytes ended by a null,
    ///  so the entry's length is known only once that null is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nullTerminated(into: number[]): boolean
    /// ```
    fn null_terminated(
        &mut self,
        into: &mut Vec<u8>,
    ) -> Option<()> {
        into.clear();
        loop {
            // How many bytes of the file may still be read: the null has to stand inside them.
            let room: u64 = self.left();
            if room == 0 {
                return None;
            }
            // What: the bytes this reader already holds, which the buffer below reads without asking the file again.
            // Why:  a name is searched in the page the reader took, so the file is read once per page and not once per byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buffer = this.reader.peek();
            // ```
            let buffer: &[u8] = self.reader.fill_buf().ok()?;
            if buffer.is_empty() {
                return None;
            }
            // How much of that page is inside what may be read.
            let inside: usize =
                usize::try_from(room.min(u64::try_from(buffer.len()).ok()?)).ok()?;
            // Where the null stands among those bytes, when it stands there at all.
            let mut terminator: Option<usize> = None;
            for (index, byte) in buffer[..inside].iter().enumerate() {
                if *byte == 0 {
                    terminator = Some(index);
                    break;
                }
            }
            match terminator {
                Some(at) => {
                    // What: the name itself, which ends before the null.
                    // Why:  the null is the name's end and is not part of it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // into.push(...buffer.subarray(0, at));
                    // ```
                    into.extend_from_slice(&buffer[..at]);
                    // The page goes on from the null; the null itself is taken with it.
                    self.reader.consume(at + 1);
                    self.taken = self
                        .taken
                        .checked_add(u64::try_from(at).ok()?.checked_add(1)?)?;
                    if into.len() > LONGEST_NAME {
                        return None;
                    }
                    return Some(());
                }
                None => {
                    // What: the page holds no null, so every one of its bytes inside the reading belongs to the name.
                    // Why:  a name longer than the longest one Git writes is a file this reading does not answer.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // into.push(...buffer.subarray(0, inside));
                    // ```
                    into.extend_from_slice(&buffer[..inside]);
                    self.reader.consume(inside);
                    self.taken = self.taken.checked_add(u64::try_from(inside).ok()?)?;
                    if into.len() > LONGEST_NAME {
                        return None;
                    }
                }
            }
        }
    }

    /// What:
    ///  One number Git writes as a run of seven-bit groups,
    ///  each byte saying whether another follows.
    ///  Its siblings are the big-endian words of the header,
    ///  `be32` and `be16`,
    ///  which are a fixed width and need no such rule.
    /// Why:
    ///  A version-4 entry states how much of the path before it this one strips,
    ///  in that form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// offsetInBase128(head: Uint8Array): number
    /// ```
    fn base_128(&mut self) -> Option<u64> {
        // What: the number as it is built up, one group at a time.
        // Why:  each byte carries seven bits of it, and the high bit says whether another byte follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let value = 0;
        // ```
        let mut value: u64 = 0;
        // What: the one byte this step takes.
        // Why:  the form is read a byte at a time, so the run's length costs nothing to find.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = Buffer.alloc(1);
        // ```
        let mut byte: [u8; 1] = [0; 1];
        loop {
            self.fill(&mut byte)?;
            // The seven bits this byte carries.
            let group: u64 = u64::from(byte[0] & 0x7f);
            value = value.checked_shl(7)?.checked_add(group)?;
            if byte[0] & 0x80 == 0 {
                return Some(value);
            }
        }
    }
}

/// What:
///  A big-endian 32-bit word at `at` of `bytes`.
///  Its sibling is `be16`,
///  which is the flags word's width.
/// Why:
///  Git writes the version and the entry count as such words,
///  and so does each extension's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function be32(bytes: Uint8Array, at: number): number | undefined
/// ```
fn be32(
    bytes: &[u8],
    at: usize,
) -> Option<u32> {
    let quad: &[u8] = bytes.get(at..at.checked_add(4)?)?;
    return Some(u32::from_be_bytes([quad[0], quad[1], quad[2], quad[3]]));
}

/// What:
///  A big-endian 16-bit word at `at` of `bytes`.
///  Its sibling is `be32`,
///  which is the version's width.
/// Why:
///  The flags word of an entry,
///  and the extended flags after it,
///  are such words,
///  and the stage is two of the flags word's bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function be16(bytes: Uint8Array, at: number): number | undefined
/// ```
fn be16(
    bytes: &[u8],
    at: usize,
) -> Option<u16> {
    let pair: &[u8] = bytes.get(at..at.checked_add(2)?)?;
    return Some(u16::from_be_bytes([pair[0], pair[1]]));
}

/// What:
///  Whether the index at `path` holds a path with conflict stages,
///  read from a window of the file.
///  Its siblings are `parse_index`,
///  which answers the same of the whole file,
///  and `read_regular_file`,
///  which takes the whole file first.
/// Why:
///  The pass asks this one question of a file a person named,
///  so it must answer without holding that file,
///  and every shape it cannot take answers "no" so the pass never guesses.
/// Gotcha:
///  The path is opened by the one reader that never waits and never follows a link,
///  because a named pipe at that name would hold a wrapped command for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexHoldsConflictStages(path: string, format: ObjectFormat, limit: bigint): boolean
/// ```
pub(super) fn index_holds_conflict_stages(
    path: &Path,
    format: ObjectFormat,
    limit: u64,
) -> bool {
    // What: the file, opened as the plain file it must be.
    // Why:  a link or a named pipe at the name is refused here instead of followed or waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openRegularFile(path); if (!file) return false;
    // ```
    let Ok(file) = open_regular_file(path) else {
        return false;
    };
    // The file's own answer about its length, taken from the open handle so a swap is impossible.
    let Ok(metadata) = file.metadata() else {
        return false;
    };
    // How many bytes the file holds.
    let length: u64 = metadata.len();
    // A file larger than the bound is not read: the pass leaves it to Git, as it always has.
    if length > limit {
        return false;
    }
    // How many bytes one object name takes in this repository's format.
    let hash_length: u64 =
        u64::try_from(name_length(format)).expect("an object name's length fits a u64");
    // What: the offset the entries and the extensions must end at, which is the file's length less its trailing hash.
    // Why:  the hash is the file's checksum and holds no entry, so a reading that ran into it would see bytes that are not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = length - hashLength; if (end < 0) return false;
    // ```
    let Some(end) = length.checked_sub(hash_length) else {
        return false;
    };
    // What: the window the whole reading goes through.
    // Why:  every byte it takes is counted against `end`, so nothing past the file's own entries is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = new Window(new BufReader(file), 0, end);
    // ```
    let mut window: Window = Window {
        reader: BufReader::new(file),
        taken: 0,
        end,
    };
    // What: the answer, or nothing when the file does not read as Git writes an index.
    // Why:  everything this reading cannot take is "no", which is the answer that leaves the pass off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readTheIndex(window, format, hashLength) ?? false;
    // ```
    return read_the_index(&mut window, hash_length).unwrap_or(false);
}

/// What:
///  The walk of one index file's header,
///  entries and extensions,
///  answering whether any entry carries a stage other than zero.
///  Its sibling is `parse_index_with_tree`,
///  which walks the same bytes out of one slice and keeps every entry.
/// Why:
///  The answer is one bit,
///  so the entries are judged as they are read and nothing of them is kept but the path before the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheIndex(window: Window, hashLength: number): boolean | undefined
/// ```
fn read_the_index(
    window: &mut Window,
    hash_length: u64,
) -> Option<bool> {
    // What: the header's bytes: the signature, the version and the entry count.
    // Why:  a file that does not open with Git's signature is not an index, and this reading refuses it here, at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = Buffer.alloc(HEADER_BYTES); if (!window.fill(header)) return undefined;
    // ```
    let mut header: [u8; HEADER_BYTES] = [0; HEADER_BYTES];
    window.fill(&mut header)?;
    if header.get(..4)? != b"DIRC" {
        return None;
    }
    // The index format's version, which is 2, 3 or 4 in every file Git writes.
    let version: u32 = be32(&header, 4)?;
    if !(2..=4).contains(&version) {
        return None;
    }
    // How many entries follow the header.
    let count: u64 = u64::from(be32(&header, 8)?);
    // What: the fixed part of one entry, held in one array for every entry of the file.
    // Why:  the array is a constant, so the memory of this reading does not grow with the entries' count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = Buffer.alloc(LONGEST_HEAD);
    // ```
    let mut head: [u8; LONGEST_HEAD] = [0; LONGEST_HEAD];
    // What: the path the entry before this one stated, which a version-4 entry shortens by a prefix of.
    // Why:  a version-4 entry names only the bytes its path does not share with the one before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let previous: number[] = [];
    // ```
    let mut previous: Vec<u8> = Vec::new();
    // What: the path this entry states.
    // Why:  the entries are ordered by it, so the order is what says the file reads as Git writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let path: number[] = [];
    // ```
    let mut path: Vec<u8> = Vec::new();
    // What: a version-4 entry's whole path, built from the earlier path's prefix and this entry's own bytes.
    // Why:  one buffer for the whole walk means no entry makes an allocation of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shortened: number[] = [];
    // ```
    let mut shortened: Vec<u8> = Vec::new();
    // The stage of the entry before this one, which the order compares too.
    let mut previous_stage: u8 = 0;
    // Whether a path was read yet, since the first entry has nothing to be ordered after.
    let mut ordered_after_one: bool = false;
    // Whether any entry so far carries a stage other than zero.
    let mut holds: bool = false;
    for _ in 0..count {
        // What: how many bytes the fixed part takes: the stat fields, the object name and the flags.
        // Why:  the mode and the flags are read out of it, and the name starts right after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fixed = STAT_BYTES + hashLength + 2;
        // ```
        let fixed: usize = STAT_BYTES
            .checked_add(usize::try_from(hash_length).ok()?)?
            .checked_add(2)?;
        window.fill(&mut head[..fixed])?;
        // The file's mode for the path, which Git writes as one of four canonical values.
        let mode: u32 = be32(&head, 24)?;
        // The flags word: the name's length in its low twelve bits, the stage in the next two, and the extended bit.
        let flags: u16 = be16(
            &head,
            STAT_BYTES.checked_add(usize::try_from(hash_length).ok()?)?,
        )?;
        // What: the extended flags word, read when the flags say one follows.
        // Why:  a version 3 or 4 entry may carry it, and a version 2 entry may not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let extended = 0; if ((flags & 0x4000) !== 0) { if (version < 3) return undefined; extended = be16(head, fixed); window.fill(head.subarray(fixed, fixed + 2)); }
        // ```
        let mut extended: u16 = 0;
        // How many bytes come before the name.
        let mut before_the_name: usize = fixed;
        if flags & 0x4000 != 0 {
            if version < 3 {
                return None;
            }
            window.fill(&mut head[fixed..fixed.checked_add(2)?])?;
            extended = be16(&head, fixed)?;
            before_the_name = fixed.checked_add(2)?;
        }
        // Whether the mode is one of the four Git canonicalizes an index entry to.
        let canonical: bool = matches!(mode, 0o100_644 | 0o100_755 | 0o120_000 | 0o160_000);
        // Whether the extended flags hold only the two bits Git defines.
        let defined: bool = extended & !(INTENT_TO_ADD | 0x4000) == 0;
        if !canonical || !defined {
            return None;
        }
        if version == 4 {
            // What: how many bytes of the path before this one this entry strips.
            // Why:  a version-4 file shares the part two paths have in common and states only the rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const strip = window.base128();
            // ```
            let strip: u64 = window.base_128()?;
            // How much of the earlier path this entry keeps.
            let kept_bytes: u64 = u64::try_from(previous.len()).ok()?.checked_sub(strip)?;
            // What: this entry's path: the kept prefix and then the bytes up to the null.
            // Why:  the order of the entries is over these whole paths, and a shortened one is only half of it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const suffix = window.nullTerminated(); path = [...previous.slice(0, keptBytes), ...suffix];
            // ```
            let kept: usize = usize::try_from(kept_bytes).ok()?;
            shortened.clear();
            shortened.extend_from_slice(&previous[..kept]);
            window.null_terminated(&mut path)?;
            shortened.extend_from_slice(path.as_slice());
            path.clone_from(&shortened);
        } else {
            window.null_terminated(&mut path)?;
            // What: how many bytes of the entry stand before its padding: the fixed part, the name and its null.
            // Why:  the padding is what takes that many bytes to the next multiple of eight.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const used = beforeTheName + path.length + 1;
            // ```
            let used: u64 =
                u64::try_from(before_the_name.checked_add(path.len().checked_add(1)?)?).ok()?;
            // What: that count rounded up to the next multiple of eight, and the difference.
            // Why:  Git aligns every version 2 and 3 entry on eight bytes counted from the entry's own start,
            //       and those bytes are read past rather than parsed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const padding = (8 - (used % 8)) % 8;
            // ```
            let rounded: u64 = used.checked_add(7)?.checked_div(8)?.checked_mul(8)?;
            let padding: u64 = rounded.checked_sub(used)?;
            window.skip(padding)?;
        }
        if path.is_empty() {
            return None;
        }
        // The stage of this entry: 0 for a resolved path, 1, 2 or 3 for a side of a conflict.
        let stage: u8 = ((flags >> 12) & 3) as u8;
        // What: whether this entry stands after the one before it, by path and then by stage.
        // Why:  `parse_index` refuses a file whose entries are not ordered, and a file this reading must not answer alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (orderedAfterOne && !((path, stage) > (previousPath, previousStage))) return undefined;
        // ```
        if ordered_after_one && (previous.as_slice(), previous_stage) >= (path.as_slice(), stage) {
            return None;
        }
        previous.clear();
        previous.extend_from_slice(path.as_slice());
        previous_stage = stage;
        ordered_after_one = true;
        // A path with a stage is one side of a conflict, and the answer is what the caller asked for.
        holds = holds || stage != 0;
    }
    // What: the extensions after the entries, stepped over one at a time.
    // Why:  none of them can hold a conflict stage, and every one of them has to read as Git writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (window.taken < window.end) { ... }
    // ```
    while window.taken < window.end {
        // What: the extension's signature and its body's length.
        // Why:  the length is what lets this reading step over the body without holding it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = Buffer.alloc(EXTENSION_HEADER_BYTES); window.fill(header);
        // ```
        let mut extension: [u8; EXTENSION_HEADER_BYTES] = [0; EXTENSION_HEADER_BYTES];
        window.fill(&mut extension)?;
        // The extension's four-letter name.
        let signature: &[u8] = extension.get(..4)?;
        // Whether it is one of the six this reading steps over, which are the six `parse_index` takes.
        let mut taken: bool = false;
        for name in EXTENSIONS_TAKEN {
            if *name == signature {
                taken = true;
                break;
            }
        }
        let mut refused: bool = false;
        for name in EXTENSIONS_REFUSED {
            if *name == signature {
                refused = true;
                break;
            }
        }
        if !taken || refused {
            return None;
        } // How many bytes its body takes.
        let body: u64 = u64::from(be32(&extension, 4)?);
        window.skip(body)?;
    }
    // What: the reading ended where the entries and the extensions must end.
    // Why:  a file with bytes between its last extension and its hash is one `parse_index` refuses too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (window.taken !== window.end) return undefined;
    // ```
    if window.taken != window.end {
        return None;
    }
    return Some(holds);
}
