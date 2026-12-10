//! What:
//!  Decide whether one PATH candidate is real Git,
//!  a monochromatic-git-policy-cli wrapper,
//!  or unusable.
//! Why:
//!  The wrapper shadows `git` on PATH and must never select itself,
//!  a copy of
//!      itself,
//!  a toolchain launcher that replaces itself with the wrapper,
//!  or a script that starts the TypeScript wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // classifyCandidate('/usr/bin/git', ownExecutable) === 'real-git'
//! ```

/// What:
///  Import the trait that gives files `.read(..)`.
///       A trait is an interface;
///  its methods exist only while it is in scope.
/// Why:
///   Candidates are inspected through bounded reads,
///  never loaded whole by default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::io::Read;
/// `Path` is a borrowed filesystem path of raw OS bytes (owned sibling:
///  `PathBuf`).
use std::path::Path;

/// What:
///  Largest script inspected for wrapper markers,
///  64 kibibytes.
///       `usize` is the platform's index and length type (siblings `u32`,
///  `u64`).
/// Why:
///   Generated command shims are tiny launchers;
///  a fixed bound keeps an arbitrary
///       PATH file from controlling how much the resolver reads.
///  `usize` matches the
///       buffer lengths it is compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SCRIPT_INSPECTION_BYTES = 64 * 1024;
/// ```
pub const MAX_SCRIPT_INSPECTION_BYTES: usize = 64 * 1024;

/// What:
///  Leading bytes of ELF,
///  PE,
///  Mach-O and universal Mach-O executables.
///       `&[&[u8]]` is a borrowed list of borrowed byte strings compiled into the program.
/// Why:
///   A native executable that is not this wrapper is treated as Git after one
///       four-byte read;
///  only scripts are searched for wrapper markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NATIVE_EXECUTABLE_PREFIXES = ['7f454c46', '4d5a', 'feedface', ...];
/// ```
const NATIVE_EXECUTABLE_PREFIXES: &[&[u8]] = &[
    b"\x7fELF",
    b"MZ",
    b"\xfe\xed\xfa\xce",
    b"\xfe\xed\xfa\xcf",
    b"\xce\xfa\xed\xfe",
    b"\xcf\xfa\xed\xfe",
    b"\xca\xfe\xba\xbe",
    b"\xbe\xba\xfe\xca",
    b"\xca\xfe\xba\xbf",
    b"\xbf\xba\xfe\xca",
];

/// What:
///  Text that identifies a script delegating to the TypeScript monochromatic-git-policy-cli wrapper:
///       its package name and bundled entry path,
///  in POSIX and Windows spellings.
/// Why:
///   Such a script is the other wrapper;
///  selecting it as real Git would make the
///       two wrappers call each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SELF_SHIM_MARKERS = ['@monochromatic-dev/git-policy-cli', ...];
/// ```
const WRAPPER_SCRIPT_MARKERS: &[&[u8]] = &[
    b"@monochromatic-dev/git-policy-cli",
    b"package/git-policy/cli/dist/final/node/index.mjs",
    b"@monochromatic-dev\\git-policy-cli",
    b"package\\git-policy\\cli\\dist\\final\\node\\index.mjs",
];

/// What:
///  The three verdicts for one candidate path.
///       `#[derive(...)]` generates copying,
///  debug printing and `==`.
/// Why:
///   The resolver counts skipped wrappers separately from unusable entries so its
///       failure message can say why nothing was selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CandidateKind = 'real-git' | 'wrapper' | 'unusable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CandidateKind {
    /// An executable regular file that is not a monochromatic-git-policy-cli wrapper.
    RealGit,
    /// This executable,
    ///  a byte-identical copy of it,
    ///  a toolchain launcher with a record naming this wrapper,
    ///  or a script starting the TypeScript wrapper.
    Wrapper,
    /// Missing,
    ///  not a regular file,
    ///  not executable,
    ///  unreadable,
    ///  or an oversized script.
    Unusable,
}

/// What:
///  Report whether the bytes begin with a native executable signature.
/// Why:
///   Native candidates skip the script-marker search entirely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNativeHeader(header: Uint8Array): boolean;
/// ```
pub fn is_native_header(header: &[u8]) -> bool {
    // `for prefix in LIST` borrows each compiled-in signature in turn.
    for prefix in NATIVE_EXECUTABLE_PREFIXES {
        if header.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// What:
///  Report whether `needle` occurs anywhere inside `haystack`.
/// Why:
///   Byte slices have no built-in substring search,
///  and scripts are searched as
///       bytes so a non-UTF-8 script cannot hide a marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containsBytes(haystack: Buffer, needle: Buffer): boolean { return haystack.includes(needle); }
/// ```
fn contains_bytes(
    haystack: &[u8],
    needle: &[u8],
) -> bool {
    if needle.len() > haystack.len() {
        return false;
    }
    // `usize` start offsets; `mut` allows advancing.
    let mut start: usize = 0;
    while start + needle.len() <= haystack.len() {
        // `&haystack[a..b]` borrows the bytes from `a` up to, not including, `b`.
        if &haystack[start..start + needle.len()] == needle {
            return true;
        }
        start += 1;
    }
    return false;
}

/// What:
///  Report whether script bytes contain a TypeScript-wrapper marker.
/// Why:
///   This is the version-independent recognition of the other wrapper's launchers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasWrapperMarker(content: Buffer): boolean;
/// ```
pub fn has_wrapper_marker(content: &[u8]) -> bool {
    for marker in WRAPPER_SCRIPT_MARKERS {
        if contains_bytes(content, marker) {
            return true;
        }
    }
    return false;
}

/// What:
///  Report whether file metadata says the file can be run.
///       `#[cfg(unix)]` and `#[cfg(not(unix))]` each compile one of the two inner blocks.
/// Why:
///   PATH lookup only runs executable files;
///  a non-executable `git` is skipped.
///       On Unix this checks the mode bits,
///  not the calling user's access as `access(2)`
///       would.
///  Other systems have no execute bit:
///  every regular file named by PATHEXT
///       can run.
///  The Markdown policy's linter lookup applies the same test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutable(stats: Stats): boolean { return process.platform === 'win32' || (stats.mode & 0o111) !== 0; }
/// ```
pub fn is_executable(metadata: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        // The trait adds `.mode()`; `use` inside a block scopes it to this block.
        use std::os::unix::fs::PermissionsExt;
        // `&` here is bitwise AND; `0o111` is octal for the three execute bits.
        return metadata.permissions().mode() & 0o111 != 0;
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        // `let _ = ...` states that the metadata is deliberately not consulted here.
        let _ = metadata;
        return true;
    }
}

/// What:
///  Report whether two metadata records name the same file on the same device.
/// Why:
///   On Unix,
///  device and inode numbers identify a file through any symbolic link,
///       hard link or repeated PATH entry.
///  Other systems expose no stable inode here,
///       so the answer is "not proven the same" and canonical paths decide instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameInode(a: Stats, b: Stats): boolean { return process.platform !== 'win32' && a.dev === b.dev && a.ino === b.ino; }
/// ```
fn same_inode(
    first: &std::fs::Metadata,
    second: &std::fs::Metadata,
) -> bool {
    #[cfg(unix)]
    {
        // The trait adds `.dev()` and `.ino()` to metadata on Unix.
        use std::os::unix::fs::MetadataExt;
        return first.dev() == second.dev() && first.ino() == second.ino();
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        // Neither record is consulted where no inode is available.
        let _ = (first, second);
        return false;
    }
}

/// What:
///  Report whether two paths name the same existing file.
/// Why:
///   Self-exclusion must hold through symbolic links,
///  hard links,
///  relative
///       spellings and repeated PATH directories.
///  Either check alone suffices;
///  an
///       inspection failure means "not proven the same".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sameFile(first: string, second: string): Promise<boolean>;
/// ```
pub fn same_file(
    first: &Path,
    second: &Path,
) -> bool {
    // What: `if let (Ok(a), Ok(b)) = (x, y) && cond` runs only when both results
    //       succeeded and the extra condition holds.
    //       `std::fs::metadata` follows symbolic links to the final file.
    // Why:  A missing or unreadable path cannot be proven identical to anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [a, b] = await Promise.all([stat(first), stat(second)]);
    // ```
    if let (Ok(first_metadata), Ok(second_metadata)) =
        (std::fs::metadata(first), std::fs::metadata(second))
        && same_inode(&first_metadata, &second_metadata)
    {
        return true;
    }
    // `canonicalize` resolves every symbolic link and relative segment to one absolute path.
    if let (Ok(first_canonical), Ok(second_canonical)) =
        (std::fs::canonicalize(first), std::fs::canonicalize(second))
    {
        return first_canonical == second_canonical;
    }
    return false;
}

/// What:
///  How many bytes of each file the content comparison holds at one time,
///  64 kibibytes.
///       `usize` is the platform's index and length type (siblings `u32` and
///  `u64`),
///  chosen because it is the type a read's length and a buffer's length already have.
/// Why:
///   The comparison then needs the same small amount of memory however large the
///  two files are.
///  Reading both whole,
///  as this check did until 2026-11-27,
///  asked for twice the file's length:
///  for this crate's 161,674,320-byte debug build that is 315 MB of resident memory.
///  A loaded host pays that in page faults and reclaim,
///  and the whole machine pays it in swap
///  (measured 2026-11-27:
///  two whole reads of one such file used 314,500 to 315,012 kB of resident memory and 330 to
///  340 ms of processor time,
///  the same two files in 64-kibibyte chunks 2,656 to 2,768 kB and 220 to 290 ms).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPARED_CHUNK_BYTES = 64 * 1024;
/// ```
pub const COMPARED_CHUNK_BYTES: usize = 64 * 1024;

/// What:
///  Fill `buffer` from `file` and answer how many bytes of it the file filled,
///  which is less than the whole buffer only at the end of the file.
///       `&mut std::fs::File` lends the open file for reading (reading moves its position),
///  and `&mut [u8]` lends the bytes to fill.
///       `Option<usize>` is the count,
///  or `None` when a read failed.
/// Why:
///   One `read` call may return fewer bytes than asked for,
///  and two files compared a chunk at a time must be cut at the same offsets,
///  so each side is filled to the buffer's end before the two are compared.
///  A read a signal interrupted is made again rather than taken for a failed comparison,
///  which is what the whole-file read this replaces did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillAChunk(file: FileHandle, buffer: Uint8Array): number | undefined;
/// ```
fn fill_a_chunk(
    file: &mut std::fs::File,
    buffer: &mut [u8],
) -> Option<usize> {
    // `filled` counts the bytes of the buffer the file has filled so far.
    let mut filled: usize = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..]) {
            // `Ok(0)` is the end of the file: the bytes filled so far are the chunk it has left.
            Ok(0) => return Some(filled),
            // `read` is the count of bytes this call moved; the rest of the buffer is still to fill.
            Ok(read) => filled += read,
            // A signal ended the call before any byte moved, so the same read is made again.
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            // Any other failure is a comparison this function cannot make.
            Err(_) => return None,
        }
    }
    return Some(filled);
}

/// What:
///  Report whether two files have the same length and the same bytes.
/// Why:
///   A copy of this executable under another name or directory is still this
///       wrapper,
///  although its inode differs.
///  Lengths are compared first,
///  so real Git
///       is never read in full for this check,
///  and the bytes are then compared a chunk at a time
///  (`COMPARED_CHUNK_BYTES`),
///  so a wrapper says no to the first byte that differs and never holds two whole files at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function identicalContent(first: string, second: string): Promise<boolean>;
/// ```
pub fn identical_content(
    first: &Path,
    second: &Path,
) -> bool {
    let (Ok(first_metadata), Ok(second_metadata)) =
        (std::fs::metadata(first), std::fs::metadata(second))
    else {
        return false;
    };
    if first_metadata.len() != second_metadata.len() {
        return false;
    }
    // What: one open file for each side, `mut` because reading moves the file's position.
    //       `std::fs::File` is an owned open file (siblings are `std::fs::ReadDir` for a directory and
    //       the borrowed `&Path` this was opened from).
    // Why:  reading a chunk at a time needs the files open, and a file that cannot be opened cannot be
    //       proven identical to anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [a, b] = [await open(first), await open(second)];
    // ```
    let (Ok(mut first_file), Ok(mut second_file)) =
        (std::fs::File::open(first), std::fs::File::open(second))
    else {
        return false;
    };
    // What: two buffers, one chunk each; `vec![0; n]` is an owned list of `n` zero bytes.
    // Why:  the same two buffers are filled again for every chunk, so no chunk's bytes outlive it and
    //       the memory is not lost to a large allocation that fails on a loaded host.
    let mut first_chunk: Vec<u8> = vec![0; COMPARED_CHUNK_BYTES];
    let mut second_chunk: Vec<u8> = vec![0; COMPARED_CHUNK_BYTES];
    loop {
        // What: one chunk of each file, `&mut first_file` lending the open file to be read from.
        // Why:  a chunk that cannot be read is a comparison this check cannot make.
        let (Some(first_read), Some(second_read)) = (
            fill_a_chunk(&mut first_file, first_chunk.as_mut_slice()),
            fill_a_chunk(&mut second_file, second_chunk.as_mut_slice()),
        ) else {
            return false;
        };
        // A chunk filled short on one side and not the other means the same length ended at two
        //  different places, so the bytes after it differ.
        if first_read != second_read || first_chunk[..first_read] != second_chunk[..second_read] {
            return false;
        }
        // Two chunks of no bytes are the two ends of the file, so every byte of both was compared.
        if first_read == 0 {
            return true;
        }
    }
}

/// What:
///  Read from a file until `limit` bytes are collected or the file ends.
///       `&mut std::fs::File` lends the open file for reading (reading moves its position).
///       `Option<Vec<u8>>` is the owned bytes,
///  or `None` when the read failed.
/// Why:
///   One `read` call may return fewer bytes than requested.
///  The standard library's
///       bounded reader repeats the read until the limit or the end of the file,
///  so the
///       bound is exact and there is no loop here to keep in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readUpTo(file: FileHandle, limit: number): Promise<Buffer | undefined>;
/// ```
fn read_up_to(
    file: &mut std::fs::File,
    limit: usize,
) -> Option<Vec<u8>> {
    // `Vec::<u8>::new()` is an empty owned byte list that grows as bytes arrive.
    let mut buffer: Vec<u8> = Vec::<u8>::new();
    // What: `.take(n)` wraps the lent file in a reader that ends after `n` bytes;
    //       `limit as u64` widens the count to the 64-bit type that reader takes, which
    //       cannot lose a value. `.read_to_end(&mut buffer)` appends everything the
    //       reader yields to the list. `match` unpacks the `Result`: `Ok(_)` ignores
    //       the byte count.
    // Why:  A read error makes the candidate unusable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return (await file.read({ length: limit })).buffer; } catch { return undefined; }
    // ```
    match file.take(limit as u64).read_to_end(&mut buffer) {
        // `Some(buffer)` is the "present" variant carrying the bytes read.
        Ok(_) => return Some(buffer),
        Err(_) => return None,
    }
}

/// What:
///  The suffix of the record a toolchain launcher keeps beside it,
/// `<launcher>.launch`.
///       `&str` is a borrowed text baked into the program.
/// Why:
///   The repository's `mpm-shadow` writes the record when it installs a launcher
///  (`package/mpm-shadow/cli/src/toolchain/launcher.rs`,
/// `RECORD_SUFFIX`);
/// the wrapper reads the same file to learn what
///  a launcher on PATH leads to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCH_RECORD_SUFFIX = '.launch';
/// ```
pub const LAUNCH_RECORD_SUFFIX: &str = ".launch";

/// What:
///  Report whether a launch record's text names this wrapper:
/// its tool is this crate,
/// or the file it replaces itself
///  with is this executable.
///       `Option<&Path>` is "this executable's path,
/// or nothing when the caller has none".
///       `serde_json::Value` is a parsed JSON document (siblings:
/// a typed struct,
/// which would need a derive macro).
/// Why:
///   The launcher of another release of the wrapper has a record naming a different file,
/// so the file the record names
///  cannot decide alone;
/// the tool id is the same for every release.
/// Both are read from the record;
/// neither starts
///  anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordNamesThisWrapper(record: string, own?: string): boolean {
///   const { toolId, real } = JSON.parse(record);
///   return toolId.split(':').at(-1) === 'monochromatic-git-policy-cli' || (own !== undefined && sameFile(real, own));
/// }
/// ```
pub fn record_names_this_wrapper(
    record: &[u8],
    own_executable: Option<&Path>,
) -> bool {
    // `let Ok(x) = ... else { return ...; };` unwraps a success or leaves the function; a record that is not JSON is no record.
    let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(record) else {
        return false;
    };
    // `.get("toolId")` looks a key up; `.and_then(serde_json::Value::as_str)` turns a JSON string into a borrowed `&str`.
    if let Some(tool_id) = parsed.get("toolId").and_then(serde_json::Value::as_str)
        && tool_id.rsplit(':').next() == Some(env!("CARGO_PKG_NAME"))
    {
        return true;
    }
    if let Some(own) = own_executable
        && let Some(real) = parsed.get("real").and_then(serde_json::Value::as_str)
    {
        return same_file(Path::new(real), own);
    }
    return false;
}

/// What:
///  Read the launch record at `record` if there is one,
/// bounded.
///       `Option<Vec<u8>>` is the owned bytes,
/// or nothing when there is no readable record.
/// Why:
///   Most candidates (the real Git among them) have no record,
/// and the open of a file that is not there is the whole
///  cost.
/// A record is a few hundred bytes;
/// the same bound as a script's keeps an odd file from controlling the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readRecord(path: string): Promise<Buffer | undefined>;
/// ```
fn read_launch_record(record: &Path) -> Option<Vec<u8>> {
    // `std::fs::File::open(..).ok()?` opens the file, turning a failure (usually "not there") into `None`.
    let mut file: std::fs::File = std::fs::File::open(record).ok()?;
    return read_up_to(&mut file, MAX_SCRIPT_INSPECTION_BYTES);
}

/// What:
///  Report whether the candidate is a toolchain launcher of this wrapper:
/// a file with a launch record beside it that
///  names this wrapper.
///       The record is looked for beside the candidate's own name and beside the file its links finally lead to.
/// Why:
///   A launcher replaces itself with the wrapper's executable,
/// which is another file with other bytes,
/// so the file
///  checks of the identity test miss it;
/// the record beside it says what it leads to.
/// A symlink named `git` that points
///  at a launcher has no record of its own,
/// so the file it leads to is checked as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWrapperLauncher(candidate: string, own?: string): boolean {
///   return [candidate, realpathOrUndefined(candidate)].some((p) => p && recordNamesThisWrapper(readOrUndefined(p + '.launch'), own));
/// }
/// ```
pub fn is_wrapper_launcher(
    candidate: &Path,
    own_executable: Option<&Path>,
) -> bool {
    let mut spellings: Vec<std::path::PathBuf> = vec![candidate.to_path_buf()];
    // `if let Ok(x) = ...` runs only when the links could be resolved; a dangling link has no record to read.
    if let Ok(canonical) = std::fs::canonicalize(candidate)
        && canonical != candidate
    {
        spellings.push(canonical);
    }
    for spelling in &spellings {
        let mut record_name: std::ffi::OsString = spelling.as_os_str().to_os_string();
        record_name.push(LAUNCH_RECORD_SUFFIX);
        if let Some(record) = read_launch_record(Path::new(&record_name))
            && record_names_this_wrapper(record.as_slice(), own_executable)
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Classify one candidate against this wrapper's own executable.
/// Why:
///   This is the whole self-exclusion decision:
///  the same file (any link or
///       spelling),
///  a toolchain launcher of this wrapper,
///  an identical copy,
///  or a TypeScript-wrapper launcher is a wrapper;
///       any other executable regular file is Git.
///  Another release of the wrapper behind no record and no marker string cannot be told here;
/// the marker every
///  real-Git start carries (`started_as_git.rs`) stops it when it arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function classifyCandidate(candidate: string, ownExecutable: string): Promise<CandidateKind>;
/// ```
pub fn classify_candidate(
    candidate: &Path,
    own_executable: &Path,
) -> CandidateKind {
    // What: `let Ok(x) = ... else { return ... };` unwraps success or exits.
    //       `std::fs::metadata` inspects the file a symbolic link finally points at.
    // Why:  The file type is checked before opening, because opening a named pipe
    //       would wait forever for a writer. A missing candidate is simply skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stats; try { stats = await stat(candidate); } catch { return "unusable"; }
    // ```
    let Ok(metadata) = std::fs::metadata(candidate) else {
        return CandidateKind::Unusable;
    };
    if !metadata.is_file() || !is_executable(&metadata) {
        return CandidateKind::Unusable;
    }
    if same_file(candidate, own_executable)
        || is_wrapper_launcher(candidate, Some(own_executable))
        || identical_content(candidate, own_executable)
    {
        return CandidateKind::Wrapper;
    }
    // `mut file`: reading advances the open file, which counts as modifying it.
    let Ok(mut file) = std::fs::File::open(candidate) else {
        return CandidateKind::Unusable;
    };
    // Four bytes cover every native signature in the table.
    let Some(header) = read_up_to(&mut file, 4) else {
        return CandidateKind::Unusable;
    };
    if is_native_header(header.as_slice()) {
        return CandidateKind::RealGit;
    }
    // The header is at least one byte of a file that has any, so reading the whole bound
    // after it reaches past the bound exactly when the script is too large to inspect.
    let Some(rest) = read_up_to(&mut file, MAX_SCRIPT_INSPECTION_BYTES) else {
        return CandidateKind::Unusable;
    };
    // Join header and rest so a marker spanning the first four bytes is still found.
    let mut content: Vec<u8> = header;
    content.extend_from_slice(rest.as_slice());
    if content.len() > MAX_SCRIPT_INSPECTION_BYTES {
        return CandidateKind::Unusable;
    }
    if has_wrapper_marker(content.as_slice()) {
        return CandidateKind::Wrapper;
    }
    return CandidateKind::RealGit;
}

/// Controls for the header,
///  marker,
///  identity and content primitives.
#[cfg(test)]
#[path = "real_git_candidate_primitive_tests.rs"]
mod primitive_tests;

/// Disposable-directory classification controls stay out of the release executable.
#[cfg(test)]
#[path = "deciding_if_a_path_is_real_git_tests.rs"]
mod tests;
