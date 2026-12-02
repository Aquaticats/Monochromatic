//! What:
//! Whether the file system a build folder sits on records the read of a file,
//! and since when this tool has seen it do so.
//! Why:
//! The age rule rests on a read being recorded,
//! and two things can make an old access time prove nothing:
//! a mount that records no access time at all (`noatime`),
//! and a file system whose access times were off until a moment ago,
//! because every access time written before that moment is a leftover.
//! Nothing asks the pool:
//! the mount's own options are read from `/proc/self/mountinfo`,
//! and the moment is kept in this tool's state directory,
//! so the answer outlives a run and a reboot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ReadRecording = 'recorded' | 'not-recorded'
//! export function mountRecording(mountinfo: string, path: string): { mount: string; recording: ReadRecording } | undefined
//! export function nextRecord(previous: AccessRecord | undefined, mount: string, recording: ReadRecording, now: number): { record: AccessRecord; changed: boolean }
//! ```

/// Paths and reading.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// The age rule's bar and the days it is written in.
use crate::lean_age_plan::days;
/// The bar that has to pass before an access time proves anything,
/// and the named read of a small text file.
/// The second this record counts from is handed in,
/// because it is the pass's own clock and not this file's to read.
use crate::{
    lean_policy::UNIT_AGE_BAR_SECONDS,
    lean_text::read_unlinked_small_text,
};

/// The name of the record under this tool's state directory.
pub const ACCESS_RECORD_FILE_NAME: &str = "lean-access-times";

/// The line a record of this version starts with.
pub const ACCESS_RECORD_HEADER: &str = "cargo-shadow lean access times 1";

/// The tag of the line that names the mount the record is about.
const MOUNT_TAG: &str = "mount";

/// The tag of the line that says reads are recorded,
/// and since when this tool has seen it.
const RECORDED_TAG: &str = "recorded";

/// The tag of the line that says the mount records no read.
const NOT_RECORDED_TAG: &str = "noatime";

/// How many bytes of the record are read:
/// a mount point,
/// a tag and a number fit far inside this,
/// and a file of another kind at the name is not read past it.
const ACCESS_RECORD_BYTES: usize = 8 * 1024;

/// What:
/// `pub enum ReadRecording` says whether a mount records that a file was read.
/// Why:
/// It is the one fact the age rule needs of the file system,
/// and it is read from the mount rather than asked of the pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadRecording = 'recorded' | 'not-recorded';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadRecording {
    /// A read of a file updates its access time,
    /// at most once in the manual's window.
    Recorded,
    /// No read updates any access time on this mount.
    NotRecorded,
}

/// What:
/// `pub struct AccessRecord` is what this tool remembers about one mount:
/// which mount it watched,
/// and when it first saw that mount record reads.
/// Why:
/// The wait after access times are turned on is counted from a moment something has to keep,
/// and a record of the mount as well as the moment is what tells a moved build folder from a watched one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AccessRecord = { mount: string; since: number | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessRecord {
    /// The mount point the record is about.
    pub mount: PathBuf,
    /// When this tool first saw that mount record an access time,
    /// or nothing when the mount records none.
    pub since: Option<i64>,
}

/// What:
/// `fn unescape(text: &str) -> String` is one mount point back from its line.
/// Why:
/// `/proc/self/mountinfo` writes a space in a path as `\040`,
/// and a record line cannot hold a space inside its second field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescape = (text: string): string => text.replaceAll(/\\040/g, ' ');
/// ```
fn unescape(text: &str) -> String {
    return text.replace("\\040", " ");
}

/// What:
/// `pub fn mount_recording(mountinfo: &str, path: &Path) -> Option<(PathBuf, ReadRecording)>` is the mount a path sits on and whether
/// that mount records reads.
/// Why:
/// The mount whose mount point is the longest prefix of the path is the one that decides,
/// and a mount with `noatime` among its options records no access time whatever the pool's properties say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountRecording = (mountinfo: string, path: string) => mountinfo.split('\n').map((line) => line.split(' ')).filter((f) => f.length > 5 && path.startsWith(unescape(f[4]))).sort((a, b) => unescape(b[4]).length - unescape(a[4]).length).map((f) => [unescape(f[4]), f[5].split(',').includes('noatime') ? 'not-recorded' : 'recorded'])[0];
/// ```
pub fn mount_recording(
    mountinfo: &str,
    path: &Path,
) -> Option<(PathBuf, ReadRecording)> {
    let mut best: Option<(PathBuf, ReadRecording)> = None;
    for line in mountinfo.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }
        let mount: PathBuf = PathBuf::from(unescape(fields[4]));
        if !path.starts_with(&mount) {
            continue;
        }
        // What: `mount.as_os_str().len()` measures the mount point, so the longest one wins.
        // Why: a build folder inside another mount (a bind mount, a separate dataset) is decided by its own mount.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (best !== undefined && mount.length <= best[0].length) continue;
        // ```
        if let Some((found, _recording)) = &best
            && mount.as_os_str().len() <= found.as_os_str().len()
        {
            continue;
        }
        let recording: ReadRecording = if fields[5]
            .split(',')
            .any(|option| return option == "noatime")
        {
            ReadRecording::NotRecorded
        } else {
            ReadRecording::Recorded
        };
        best = Some((mount, recording));
    }
    return best;
}

/// What:
/// `pub fn recording_of(path: &Path) -> Option<(PathBuf, ReadRecording)>` is `mount_recording` over this machine's own mounts.
/// Why:
/// The tool reads the kernel's table and asks no program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordingOf = (path: string) => mountRecording(readFileSync('/proc/self/mountinfo', 'utf8'), path);
/// ```
pub fn recording_of(path: &Path) -> Option<(PathBuf, ReadRecording)> {
    let mountinfo: String = fs::read_to_string("/proc/self/mountinfo").ok()?;
    return mount_recording(&mountinfo, path);
}

/// What:
/// `pub fn parse_record(text: &str) -> Option<AccessRecord>` is the record a line block holds,
/// and nothing when it is not one this version wrote.
/// Why:
/// A record that cannot be read is treated as absent,
/// so the wait starts again rather than counting from a moment nothing recorded.
/// The text is not this record when it does not end with a line feed either,
/// which is what a write a power loss stopped inside the last line leaves:
/// the moment the record keeps is its last line,
/// and cut to the digits the disk had it is a moment no pass ever wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseRecord = (text: string): AccessRecord | undefined => { if (!text.endsWith('\n')) return undefined; const lines = text.split('\n'); if (lines[0] !== HEADER) return undefined; ... };
/// ```
pub fn parse_record(text: &str) -> Option<AccessRecord> {
    let mut lines = text.lines();
    if !text.ends_with('\n') || lines.next() != Some(ACCESS_RECORD_HEADER) {
        return None;
    }
    let mut mount: Option<PathBuf> = None;
    let mut since: Option<Option<i64>> = None;
    for line in lines {
        // What: `split_once(' ')` answers the tag and what follows it, and a tag alone has nothing after it.
        // Why: the line that says no read is recorded carries no number, so it has no space to split on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [tag, rest = ''] = line.split(' ', 2);
        // ```
        let (tag, rest): (&str, &str) = match line.split_once(' ') {
            Some((found, after)) => (found, after),
            None => (line, ""),
        };
        if tag == MOUNT_TAG {
            mount = Some(PathBuf::from(rest));
            continue;
        }
        if tag == NOT_RECORDED_TAG {
            since = Some(None);
            continue;
        }
        if tag == RECORDED_TAG {
            since = Some(rest.parse::<i64>().ok());
        }
    }
    // What: `since.flatten()` turns "the record said nothing about reads" and "the record said no read is recorded" into the same
    // answer, which is the one that removes nothing.
    // Why: a record missing its read line must not be read as a mount that records reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const since = record.since ?? undefined;
    // ```
    let read_since: Option<i64> = since.flatten();
    return Some(AccessRecord {
        mount: mount?,
        since: read_since,
    });
}

/// What:
/// `pub fn next_record(previous: Option<&AccessRecord>, mount: &Path, recording: ReadRecording, now: i64) -> (AccessRecord, bool)` is the
/// record this pass leaves behind and whether it differs from the one it found.
/// Why:
/// The wait starts at the first pass that sees reads recorded,
/// a mount that stops recording resets it,
/// and a build folder that moved to another mount starts over,
/// because access times from before either moment prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextRecord = (previous, mount, recording, now) => { const since = recording === 'recorded' ? (previous !== undefined && previous.mount === mount && previous.since !== undefined ? previous.since : now) : undefined; const record = { mount, since }; return [record, previous === undefined || previous.mount !== mount || previous.since !== since]; };
/// ```
pub fn next_record(
    previous: Option<&AccessRecord>,
    mount: &Path,
    recording: ReadRecording,
    now: i64,
) -> (AccessRecord, bool) {
    let since: Option<i64> = match recording {
        ReadRecording::NotRecorded => None,
        ReadRecording::Recorded => match previous {
            Some(found) if found.mount == mount => match found.since {
                Some(seen) => Some(seen),
                None => Some(now),
            },
            _ => Some(now),
        },
    };
    let record: AccessRecord = AccessRecord {
        mount: mount.to_path_buf(),
        since,
    };
    let changed: bool = match previous {
        Some(found) => found != &record,
        None => true,
    };
    return (record, changed);
}

/// What:
/// `fn record_text(record: &AccessRecord) -> String` is the record as its lines.
/// Why:
/// The file is one small text block a person can read,
/// as the progress record beside it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (r: AccessRecord): string => [HEADER, `mount ${r.mount}`, r.since === undefined ? NOT_RECORDED_TAG : `${RECORDED_TAG} ${r.since}`].join('\n') + '\n';
/// ```
fn record_text(record: &AccessRecord) -> String {
    let mut lines: Vec<String> = vec![String::from(ACCESS_RECORD_HEADER)];
    lines.push(format!("{MOUNT_TAG} {}", record.mount.display()));
    match record.since {
        Some(since) => lines.push(format!("{RECORDED_TAG} {since}")),
        None => lines.push(String::from(NOT_RECORDED_TAG)),
    }
    return lines.join("\n") + "\n";
}

/// What:
/// `pub fn read_record(directory: &Path) -> Option<AccessRecord>` is the record this tool left in its state directory.
/// Why:
/// The moment the wait counts from has to be there at the start of a pass,
/// and a record missing or unreadable means the wait starts again now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (directory: string): AccessRecord | undefined => { try { return parseRecord(readFileSync(join(directory, NAME), 'utf8')); } catch { return undefined; } };
/// ```
pub fn read_record(directory: &Path) -> Option<AccessRecord> {
    let text: String = read_unlinked_small_text(
        &directory.join(ACCESS_RECORD_FILE_NAME),
        ACCESS_RECORD_BYTES,
    )
    .ok()?;
    return parse_record(&text);
}

/// What:
/// `pub fn save_record(directory: &Path, record: &AccessRecord) -> Result<(), String>` writes the record,
/// replacing what was there in one rename,
/// in a staging name this pass made for itself and created.
/// Why:
/// A pass killed while writing leaves either the old record or the new one,
/// and never a half of either,
/// so the wait cannot start again from a truncated line;
/// and a fixed staging name could be a link to a file of a person's,
/// which an open that follows it would write the record through,
/// and two passes writing at once would take each other's.
/// The write is this tool's one careful write of a record (`crate::lean_progress::save_staged`),
/// so the three records cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saveRecord = (directory: string, record: AccessRecord): void => saveStaged(directory, ACCESS_RECORD_FILE_NAME, recordText(record));
/// ```
pub fn save_record(
    directory: &Path,
    record: &AccessRecord,
) -> Result<(), String> {
    return crate::lean_progress::save_staged(
        directory,
        ACCESS_RECORD_FILE_NAME,
        &record_text(record),
    );
}

/// What:
/// `pub fn record_for(base: &Path, directory: Option<&Path>, now: i64) -> (Option<AccessRecord>, Vec<String>)` reads the mounts and
/// this tool's record,
/// writes the record when it changed,
/// and answers the record now in force with the lines a person needs when it is not in force yet.
/// Why:
/// One pass asks this once,
/// and the lines name the mount,
/// the moment the wait counts from,
/// and what an old access time proves there,
/// so a pass that removes nothing by age says why.
/// The directory is the caller's,
/// so a control writes its record where nothing else reads one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordFor = (base: string, directory: string | undefined, now: number): [AccessRecord | undefined, string[]] => ...
/// ```
pub fn record_for(
    base: &Path,
    directory: Option<&Path>,
    now: i64,
) -> (Option<AccessRecord>, Vec<String>) {
    let Some((mount, recording)) = recording_of(base) else {
        return (
            None,
            vec![format!(
                "age by access time: nothing is judged, because no mount in /proc/self/mountinfo holds {}, so whether a read is recorded there cannot be read",
                base.display()
            )],
        );
    };
    let previous: Option<AccessRecord> = match directory {
        Some(found) => read_record(found),
        None => None,
    };
    let (record, changed) = next_record(previous.as_ref(), &mount, recording, now);
    let mut lines: Vec<String> = Vec::new();
    if let Some(found) = directory {
        if changed && let Err(error) = save_record(found, &record) {
            lines.push(format!(
                "age by access time: the moment reads were first seen recorded could not be kept in {}: {error}, so the wait starts again next pass",
                found.display()
            ));
        }
    } else {
        lines.push(String::from(
            "age by access time: this pass has no state directory ($XDG_STATE_HOME or $HOME/.local/state), so the moment reads were first seen recorded cannot be kept and the wait starts again each pass",
        ));
    }
    match recording {
        ReadRecording::NotRecorded => lines.push(format!(
            "age by access time: nothing is removed by age, because the mount {} of {} records no access time (`noatime`), so an old access time cannot tell a file read a minute ago from one never read",
            mount.display(),
            base.display()
        )),
        ReadRecording::Recorded => {
            // What: `if let Some(since) = record.since` reads the moment reads were first seen recorded here,
            // and does nothing when there is none.
            // Why: a record with no moment is the mount that records nothing, which the other arm already said.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (record.since !== undefined) { const waited = now - record.since; if (waited < BAR) lines.push(`...`); }
            // ```
            if let Some(since) = record.since {
                let waited: i64 = now.saturating_sub(since);
                if waited < UNIT_AGE_BAR_SECONDS {
                    lines.push(format!(
                        "age by access time: nothing is removed by age yet, because this tool has seen {} record reads only since {} seconds from the epoch, {} ago, and an access time older than the bar proves nothing until the bar has passed since then ({} still to go)",
                        mount.display(),
                        since,
                        days(waited),
                        days(UNIT_AGE_BAR_SECONDS - waited)
                    ));
                }
            }
        }
    }
    return (Some(record), lines);
}

/// The tests of the mount reading and the record.
/// `#[path]` keeps its file beside this one and named for what it holds.
#[cfg(test)]
#[path = "lean_age_record_tests.rs"]
mod lean_age_record_tests;
