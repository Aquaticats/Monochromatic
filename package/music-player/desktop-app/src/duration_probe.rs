//! Determine the playback length from the shared header reader.
//! The same paced handle policy applies to duration and peak scans.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function probeDurationSecs(path: string): number | undefined;
//! ```

/// What:
///     `std::fs::File` is an owned operating-system file handle opened from a path;
///     `std::path::Path` is a borrowed filesystem path.
///     Their siblings are a bare descriptor integer,
///     which carries no ownership,
///     and a `PathBuf`,
///     which owns an allocated path this function does not need to keep.
/// Why:
///     `probe_duration_secs` receives the caller's path,
///     opens a counted `File`,
///     and wraps that handle in the paced source for the header reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from "node:fs";
/// ```
use std::{
    fs::File,
    path::Path,
};

/// What:
///     `DURATION_PROBES` is the test-only atomic counter of duration header probes.
///     `std::sync::atomic::AtomicUsize` is an unsigned integer safe to share across threads;
///     its siblings `usize` and `AtomicU64` are a plain non-shared integer and a wider atomic width.
/// Why:
///     Tests prove that a cached folder row or restored state ran no new header probe,
///     and the count must be visible across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let durationProbes = 0; // tests only
/// ```
#[cfg(test)]
static DURATION_PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///     `reset_duration_probes` stores zero into the test-only probe counter.
///     `Ordering::Relaxed` allows only atomicity,
///     with no ordering against other memory;
///     its siblings `Acquire` and `Release` are for when an atomic also publishes other data.
/// Why:
///     Each test counts probes since its own reset,
///     and the counter guards no other state that would need stronger ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// durationProbes = 0;
/// ```
#[cfg(test)]
pub(crate) fn reset_duration_probes() {
    DURATION_PROBES.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///     `duration_probes` reads the test-only probe counter with relaxed atomic order.
/// Why:
///     Tests compare this count with zero to prove a cache hit or restored folder row performed no probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationProbes(): number { return durationProbesCount; }
/// ```
#[cfg(test)]
pub(crate) fn duration_probes() -> usize {
    // Read the shared probe counter for a test assertion.
    return DURATION_PROBES.load(std::sync::atomic::Ordering::Relaxed);
}

/// What:
///     `probe_duration_secs` reads only the container header of the file at `path` and returns its audio length in seconds,
///     or `None` when the file cannot be opened,
///     recognised or length-measured.
///     It increments a test-only counter,
///     opens the path through the drive's counted handle,
///     logs a debug line on failure,
///     wraps the handle with the pacing source used for measuring reads,
///     passes the path extension as an `Option<&str>` hint to the header reader,
///     and extracts `audio_duration_secs`.
///     The `?` operators on `Option` return `None` early from the function when no length is known.
/// Why:
///     The library rows and the page peek need a song's length without decoding its samples,
///     and the probe must obey the same drive-eject and measuring-turn policy as full decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeDurationSecs(path: string): number | undefined {
///   const file = Counted.open(path);
///   if (!file) { log.debug({ path, error }, "duration probe could not open the file"); return undefined; }
///   const media = pacedSource(file);
///   const extension = pathExtension(path);
///   return readFacts(media, extension)?.audioDurationSecs();
/// }
/// ```
pub fn probe_duration_secs(path: &Path) -> Option<f64> {
    // What:
    //     `DURATION_PROBES.fetch_add(1, Ordering::Relaxed)` adds one to the test-only counter
    //     as an atomic read-modify-write under `#[cfg(test)]`.
    // Why:
    //     Tests count every header probe to check that cached rows skip probing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durationProbes += 1; // tests only
    // ```
    #[cfg(test)]
    DURATION_PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // What:
    //     `let file = match crate::files_on_the_drive::Counted::<File>::open(path) { ... }`
    //     calls the drive's counted open, which refuses while a drive is being ejected.
    //     `Ok(file)` binds the counted handle,
    //     while `Err(error)` logs `path` and `error` at debug level and returns `None` from the probe.
    //     `path.display()` formats the path for the log line.
    // Why:
    //     Nothing is opened from a drive that is being ejected,
    //     and a missing or unreadable file is reported as an unknown length rather than an error to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file;
    // try { file = Counted.open(path); }
    // catch (error) { log.debug({ path, error }, "duration probe could not open the file"); return undefined; }
    // ```
    let file = match crate::files_on_the_drive::Counted::<File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "duration probe could not open the file");
            return None;
        }
    };
    // What:
    //     `crate::measure::paced_reads::source(file)` wraps the counted file so a measuring thread's reads
    //     wait their turn behind playback; a non-measuring caller gets the plain file.
    // Why:
    //     Duration probes run inside measuring jobs, and their reads must not delay the playing track on the drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const media = pacedSource(file);
    // ```
    let media = crate::measure::paced_reads::source(file);
    // What:
    //     `path.extension()` returns the path's suffix as an `Option<&OsStr>` after the last dot;
    //     `and_then(std::ffi::OsStr::to_str)` converts it to `Option<&str>` only when it is valid UTF-8.
    // Why:
    //     The header reader takes an optional extension hint to disambiguate raw elementary streams,
    //     and a path without an extension or with non-UTF-8 bytes yields `None` rather than failing the probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extension = extensionOf(path)?.toString();
    // ```
    let extension = path.extension().and_then(std::ffi::OsStr::to_str);
    // What:
    //     `monochromatic_audio_file_facts::read_facts(media, extension)?` asks the shared header reader for a facts value,
    //     returning `None` early through `?` when the format is unrecognised;
    //     `.audio_duration_secs()` then returns the optional length in seconds,
    //     which is also `None` when the header carries no finite non-negative duration at a known non-zero sample rate.
    // Why:
    //     The returned `Option<f64>` is exactly what the library row shows or omits,
    //     with no length produced for a file the header reader cannot identify.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readFacts(media, extension)?.audioDurationSecs();
    // ```
    return monochromatic_audio_file_facts::read_facts(media, extension)?.audio_duration_secs();
}

/// What:
///     `#[cfg(test)] #[path = "duration_probe_tests.rs"] mod tests;` declares this file's test sidecar.
///     It compiles only under `#[cfg(test)]` and is found beside this file through `#[path]`.
/// Why:
///     The package rule keeps unit tests out of shipped modules,
///     while the tests still call the public probe entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./duration_probe_tests"; // tests only
/// ```
#[cfg(test)]
#[path = "duration_probe_tests.rs"]
mod tests;
