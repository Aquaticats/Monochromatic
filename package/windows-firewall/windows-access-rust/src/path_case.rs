//! What:
//!     Correcting the letter case of a Windows path to the case stored on disk,
//!     component by component,
//!     without following links,
//!     and remembering what Windows answered so one program is queried once.
//! Why:
//!     Windows event 5157 reports program paths in lowercase,
//!     while a person should see every path as Windows writes it on disk,
//!     and a file that is gone keeps the path already known for it.

/// What:
///     `std::collections::HashMap` is the cache of resolved paths keyed by lowercase input text.
/// Why:
///     Two spellings of one program map to one remembered disk spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, string>()`.
/// ```
use std::collections::HashMap;
/// What:
///     `std::sync::{ Mutex, OnceLock }` hold one cache for the whole process.
/// Why:
///     The service and command paths ask many times for the same program,
///     and one global cache answers every caller after the first disk read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A module-level `const cache = new Map<string, string>()` protected by a mutex.
/// ```
use std::sync::{
    Mutex,
    OnceLock,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ FindClose, FindFirstFileW, WIN32_FIND_DATAW }`
///     read the stored name of one path component from Windows.
/// Why:
///     `FindFirstFileW` reports the actual name stored on disk for the queried path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to FindFirstFileW and WIN32_FIND_DATAW.
/// ```
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::{
    FindClose,
    FindFirstFileW,
    WIN32_FIND_DATAW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the UTF-16 path FindFirstFileW reads.
/// Why:
///     Windows path calls take wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
#[cfg(windows)]
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `CaseCache` is the map from lowercase input path to resolved path,
///     behind the lock that lets several threads use it.
/// Why:
///     The lock is held for one look into the map or one entry,
///     never while the disk is asked,
///     so a slow disk holds up only whoever asked for that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CaseCache = Map<string, string>;
/// ```
type CaseCache = Mutex<HashMap<String, String>>;

/// What:
///     `MOST_REMEMBERED_PATHS` is how many paths are remembered before the map starts again empty.
/// Why:
///     The service runs for weeks,
///     and a program that starts under ever new names would otherwise fill its memory.
///     The largest older wfwc known had about 2000 rules,
///     one program each,
///     so this many hold all of them several times over in a few megabytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_REMEMBERED_PATHS = 10_000;
/// ```
const MOST_REMEMBERED_PATHS: usize = 10_000;

/// What:
///     `case_cache` returns the one process-wide map from lowercase input path to resolved path.
/// Why:
///     Repeated lookups of one program reuse the first answer instead of querying disk again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseCache(): CaseCache
/// ```
fn case_cache() -> &'static CaseCache {
    /// The one map of this process,
    /// made when the first path is asked for.
    static CACHE: OnceLock<CaseCache> = OnceLock::new();
    // `get_or_init` builds the mutex once; the closure runs only on the first call.
    return CACHE.get_or_init(|| return Mutex::new(HashMap::new()));
}

/// What:
///     `resolve_disk_case` walks the parts of a drive-letter path and asks lookup for each part's stored name.
/// Why:
///     Correcting one component at a time keeps the path the program was started by
///     and never replaces it with a link target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveDiskCase(path: string, lookup: (candidate: string) => string | undefined): string | undefined
/// ```
fn resolve_disk_case(
    path: &str,
    lookup: &mut dyn FnMut(&str) -> Option<String>,
) -> Option<String> {
    let bytes: &[u8] = path.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' {
        return None;
    }
    if bytes[2] != b'\\' || path.starts_with(r"\\?\") {
        return None;
    }
    // `to_ascii_uppercase` writes the drive letter as Windows writes it.
    let drive: char = (bytes[0] as char).to_ascii_uppercase();
    let rest: &str = &path[3..];
    // `String::new()` starts the rebuilt path empty before the drive root.
    let mut rebuilt: String = format!("{drive}:\\");
    if rest.is_empty() {
        return Some(rebuilt);
    }
    let mut first_part: bool = true;
    for part in rest.split('\\') {
        if part.is_empty() {
            // `\\` or a trailing separator is kept unchanged by refusing to guess its casing.
            return None;
        }
        if part == "." || part == ".." || part.contains('*') || part.contains('?') {
            return None;
        }
        // The drive root already ends with its separator; later parts need one before them.
        if !first_part {
            rebuilt.push('\\');
        }
        first_part = false;
        let candidate: String = format!("{rebuilt}{part}");
        let stored: String = lookup(candidate.as_str())?;
        if stored.is_empty()
            || stored == "."
            || stored == ".."
            || stored.contains('\\')
            || stored.contains('/')
            || stored.contains('*')
            || stored.contains('?')
        {
            return None;
        }
        rebuilt.push_str(stored.as_str());
    }
    return Some(rebuilt);
}

/// What:
///     `disk_case_path_with_cache` resolves one path through a caller's lookup and cache.
///     Only what Windows answered is remembered.
///     A path that is not there is asked for again next time,
///     since the program may be installed by then.
/// Why:
///     Tests can count lookup calls and simulate a file that later disappears,
///     while the real caller uses the process-wide cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskCasePathWithCache(path: string, lookup: (candidate: string) => string | undefined, cache: CaseCache): string
/// ```
fn disk_case_path_with_cache(
    path: &str,
    lookup: &mut dyn FnMut(&str) -> Option<String>,
    cache: &CaseCache,
) -> String {
    let key: String = path.to_lowercase();
    // `.cloned()` copies the answer out, so the lock ends with this statement.
    let known: Option<String> = remembered(cache).get(key.as_str()).cloned();
    if let Some(answer) = known {
        return answer;
    }
    let Some(resolved) = resolve_disk_case(path, lookup) else {
        return path.to_string();
    };
    let mut answers = remembered(cache);
    if answers.len() >= MOST_REMEMBERED_PATHS {
        answers.clear();
    }
    answers.insert(key, resolved.clone());
    return resolved;
}

/// What:
///     `remembered` takes the lock of the cache.
///     A lock is "poisoned" when a thread stopped by an error while it held it;
///     the map inside is still whole,
///     so it is used all the same.
/// Why:
///     How a path is written must not stop the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remembered(cache: CaseCache): Map<string, string> { return cache; }
/// ```
fn remembered(cache: &CaseCache) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
    return cache
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
}

/// What:
///     `lookup_disk_name` reads the stored name of one path component from Windows.
/// Why:
///     One FindFirstFileW call reports the real casing of the last component of the queried path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookupDiskName(candidate: string): string | undefined
/// ```
#[cfg(windows)]
fn lookup_disk_name(candidate: &str) -> Option<String> {
    // `verbatim_path_text` lets long paths pass the ordinary Win32 length limit.
    let verbatim: String = crate::path_text::verbatim_path_text(candidate);
    let wide: HSTRING = HSTRING::from(verbatim.as_str());
    // `WIN32_FIND_DATAW::default()` starts the find record zeroed before Windows fills it.
    let mut data: WIN32_FIND_DATAW = WIN32_FIND_DATAW::default();
    // SAFETY: FindFirstFileW fills one record and returns a handle that is closed below.
    let found = unsafe { FindFirstFileW(PCWSTR(wide.as_ptr()), &mut data) };
    // `match` closes a handle on success and returns no name when the path does not exist.
    let handle = match found {
        Ok(handle) => handle,
        Err(_) => return None,
    };
    // SAFETY: the handle came from FindFirstFileW and is closed exactly once.
    let _ = unsafe { FindClose(handle) };
    let end: usize = data
        .cFileName
        .iter()
        .position(|unit| return *unit == 0)
        .unwrap_or(data.cFileName.len());
    let name: String = String::from_utf16_lossy(&data.cFileName[..end]);
    if name.is_empty() {
        return None;
    }
    return Some(name);
}

/// What:
///     `lookup_disk_name` returns no name on a platform without the Win32 filesystem calls.
/// Why:
///     Linux tests keep the input spelling so decisions and screens stay pure and predictable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookupDiskName(candidate: string): string | undefined { return undefined; }
/// ```
#[cfg(not(windows))]
fn lookup_disk_name(_candidate: &str) -> Option<String> {
    return None;
}

/// What:
///     `disk_case_path` returns a path with the letter case Windows stores on disk,
///     or the known path unchanged when a file or folder is gone.
/// Why:
///     Every list,
///     question,
///     pop-up and stored rule shows paths the same way Windows writes them,
///     comparing them without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskCasePath(path: string): string
/// ```
pub fn disk_case_path(path: &str) -> String {
    return disk_case_path_with_cache(path, &mut lookup_disk_name, case_cache());
}

/// What:
///     `mod tests` declares the sidecar controls for the disk-case resolver and cache.
/// Why:
///     The resolver and cache are pure and tested on Linux with a scripted lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `path_case_tests.rs` beside `path_case.rs`.
/// ```
#[cfg(test)]
#[path = "path_case_tests.rs"]
mod tests;
