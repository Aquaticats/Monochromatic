//! Cache the result of Cargo's offline check that the workspace lock satisfies its manifests.
//! This saves a Cargo process and index reads on repeated invocations.
//! The age and trust verdict uses a separate cache keyed by the lock contents and policy.
//!
//! Rapid edits on ZFS can preserve every observed timestamp and the file size.
//! Store a digest of each input alongside its identity.
//! A missing or unreadable input,
//! an old entry without the digest,
//! or different bytes forces a fresh Cargo check.

/// A nonblocking open lets us reject a pipe without waiting for its writer.
use rustix::fs::{
    Mode,
    OFlags,
    open,
};
/// JSON represents both the saved stamp and the metadata Cargo reports.
use serde_json::Value;
/// Stream large lockfiles through the same SHA-256 implementation as the policy cache.
use sha2::{
    Digest,
    Sha256,
};
/// The on-disk inputs and the advisory cache.
use std::fs;
/// Limit the stream to the size of the file we opened.
use std::io::Read;
/// Even an identical replacement may be part of a different install.
use std::os::unix::fs::MetadataExt;
/// Borrow input paths and return owned output paths.
use std::path::{
    Path,
    PathBuf,
};

/// Where stamps live,
/// relative to the repository root (gitignored with the rest of `.cache`).
pub const STAMP_DIR: &str = ".cache/cargo-shadow/stamps";

/// What:
///     `fn stamp_name(crate_dir: &str) -> String` turns a crate directory into the file name of its stamp.
///     `String` is an owned growable text,
///     unlike the borrowed `&str` argument;
///     the name must outlive this call because `format!` adds the extension to it.
/// Why:
///     One crate directory must map to one file name that no other crate directory shares.
///     Replacing `/` with `__` was not reversible:
///     `package/a/b` and `package/a__b` both became `package__a__b`.
///     Escaping `%` first and then `/` keeps every crate directory distinct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampName(crateDir: string): string {
///   return crateDir.replaceAll('%', '%25').replaceAll('/', '%2F');
/// }
/// ```
fn stamp_name(crate_dir: &str) -> String {
    // What:     `.replace('%', "%25")` copies `crate_dir` into a new owned `String`, replacing every `%`
    //           with `%25`. The `%` is escaped first so the `%2F` written next cannot be confused with a
    //           literal `%2F` in the input.
    // Why:      A crate folder name may contain `%`; leaving it plain would let `a%2Fb` collide with `a/b`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escapedPercent = crateDir.replaceAll('%', '%25');
    // ```
    let escaped_percent: String = crate_dir.replace('%', "%25");
    // What:     `.replace('/', "%2F")` replaces the folder separator with an escape a file name can hold,
    //           because a file name cannot contain `/`.
    // Why:      This is the last step that changes the text, so the returned name is unique for every crate
    //           directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return escapedPercent.replaceAll('/', '%2F');
    // ```
    return escaped_percent.replace('/', "%2F");
}

/// The stamp file of a crate root;
/// its name is unique for every crate directory.
pub fn stamp_file(
    catalog_root: &Path,
    crate_dir: &str,
) -> PathBuf {
    // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
    // Why:      Text building and printing are written as one call instead of string concatenation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `..${x}..`   // template literal
    // console.error(text);   // eprintln!
    // [a, b]            // vec![a, b]
    // ```
    return catalog_root
        .join(STAMP_DIR)
        .join(format!("{}.json", stamp_name(crate_dir)));
}

/// Describe a regular file using one open handle for both metadata and bytes.
/// A concurrent truncation leaves the bounded reader short and invalidates this entry.
///
/// ```ts
/// const entry = { path, ...identity(file), sha256: hashContents(file) }
/// ```
fn stamp_entry(path: &Path) -> Option<Value> {
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = fs::File::from(open(path, flags, Mode::empty()).ok()?);
    let meta = file.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut input = file.take(meta.len());
    let mut digest = Sha256::new();
    let mut chunk = [0_u8; 16 * 1024];
    while input.limit() > 0 {
        let n = input.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        digest.update(&chunk[..n]);
    }
    return Some(Value::from_iter([
        ("path", Value::from(path.to_str()?)),
        ("device", Value::from(meta.dev())),
        ("inode", Value::from(meta.ino())),
        ("length", Value::from(meta.len())),
        ("mtime", Value::from([meta.mtime(), meta.mtime_nsec()])),
        ("ctime", Value::from([meta.ctime(), meta.ctime_nsec()])),
        (
            "sha256",
            Value::from(crate::verify::hex(digest.finalize().as_slice())),
        ),
    ]));
}

/// A hit must cover this lock and every manifest recorded for it.
/// Comparing complete entries makes stamps from older versions stale automatically.
///
/// ```ts
/// return files.some(entry => entry.path === lock) && files.every(entry => same(entry, stampEntry(entry.path)))
/// ```
pub fn is_fresh(
    stamp: &Path,
    lock: &Path,
) -> bool {
    let Ok(text) = fs::read(stamp) else {
        return false;
    };
    let Ok(parsed) = serde_json::from_slice::<Value>(&text) else {
        return false;
    };
    let Some(files) = parsed.get("files").and_then(Value::as_array) else {
        return false;
    };
    let mut lists_lock = false;
    for entry in files {
        let Some(name) = entry.get("path").and_then(Value::as_str) else {
            return false;
        };
        let path = Path::new(name);
        lists_lock |= path == lock;
        if stamp_entry(path).as_ref() != Some(entry) {
            return false;
        }
    }
    return lists_lock;
}

/// Save a complete workspace fingerprint only after the authoritative check.
/// A cache write is optional.
/// A missing or partial stamp simply causes another check.
///
/// ```ts
/// const entries = [lock, ...manifests].map(stampEntry)
/// if (entries.every(readable)) save({ files: entries })
/// ```
pub fn record(
    stamp: &Path,
    lock: &Path,
    manifests: &[PathBuf],
) {
    let paths = std::iter::once(lock).chain(manifests.iter().map(PathBuf::as_path));
    let Some(entries) = paths.map(stamp_entry).collect::<Option<Vec<_>>>() else {
        return;
    };
    if let Some(parent) = stamp.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let body = Value::from_iter([("files", entries)]);
    let _ = fs::write(stamp, format!("{body}\n"));
}

/// The manifests a `cargo metadata` document says the lockfile was resolved from:
/// every package without a registry or git
/// source (workspace members and path dependencies) plus the workspace root manifest.
pub fn manifests_from_metadata(metadata_json: &str) -> Vec<PathBuf> {
    // `match`: picks the arm whose pattern fits the value.
    // Typed binding: `parsed: Value`.
    let parsed: Value = match serde_json::from_str(metadata_json) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(found) => found,
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `Vec::new()`: an empty owned collection or a boxed value.
        Err(_) => return Vec::new(),
    };
    // `let mut`: a binding that may change.
    // Typed binding: `manifests: Vec<PathBuf>`.
    // Constructor `Vec::new()`: an empty owned collection or a boxed value.
    let mut manifests: Vec<PathBuf> = Vec::new();
    // `Some`: the present or the absent value of an `Option`.
    // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
    // Closure `|value|`: an anonymous function, like a TS arrow function.
    // Adapter `.and_then(`: transforms or selects items with a closure.
    if let Some(root) = parsed.get("workspace_root").and_then(Value::as_str) {
        manifests.push(Path::new(root).join("Cargo.toml"));
    }
    // Typed binding: `empty: Vec<Value>`.
    // Constructor `Vec::new()`: an empty owned collection or a boxed value.
    let empty: Vec<Value> = Vec::new();
    // Closure `|value|`: an anonymous function, like a TS arrow function.
    // Borrow `&empty`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // Adapter `.and_then(`: transforms or selects items with a closure.
    for package in parsed
        .get("packages")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
    {
        // Closure `|value|`: an anonymous function, like a TS arrow function.
        // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
        // Adapter `.map(`: transforms or selects items with a closure.
        // Typed binding: `has_source: bool`.
        let has_source: bool = !package.get("source").map(Value::is_null).unwrap_or(true);
        if has_source {
            continue;
        }
        // `Some`: the present or the absent value of an `Option`.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        // Closure `|value|`: an anonymous function, like a TS arrow function.
        // Adapter `.and_then(`: transforms or selects items with a closure.
        if let Some(path) = package.get("manifest_path").and_then(Value::as_str) {
            manifests.push(PathBuf::from(path));
        }
    }
    manifests.sort();
    manifests.dedup();
    return manifests;
}

/// What:
///     `#[cfg(test)] #[path = "stamp_tests.rs"] mod stamp_tests;` declares this module's controls,
///     which live in a sidecar file beside it (`rust/tests-in-sidecars`):
///     an untouched workspace is fresh,
///     and a rewrite or a replacement that keeps the size and the modification time is not.
/// Why:
///     The stamp is the one place where a wrong `true` loses work,
///     so each answer it can give is shown by a control of its own next to the code that gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stamp.unit.test.ts, next to stamp.ts
/// ```
#[cfg(test)]
#[path = "stamp_tests.rs"]
mod stamp_tests;
