//! The clock this program judges ages by:
//! the shared rule over a record of its own.

/// What:
/// `use std::io::Write;` imports the trait that gives a file its writing methods.
/// Why:
/// The staged record is written through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writeFileSync
/// ```
use std::io::Write;

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The record lives in the state directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
/// `use monochromatic_old_leftover_removal::clock::{self, ClockNames, Judgement};` imports the shared clock rule,
/// the names of a program's record and what a pass is told.
/// Why:
/// A wall clock set forward must not make anything old.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clock from 'old-leftover-removal/clock';
/// ```
use monochromatic_old_leftover_removal::clock::{
    self,
    ClockNames,
    Judgement,
};

/// What:
/// `use tempfile::NamedTempFile;` imports a new file that removes itself unless it is given its final name.
/// Why:
/// The record is staged in one and renamed into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writeFileSync to a temporary name, then renameSync
/// ```
use tempfile::NamedTempFile;

/// What this program calls its record and what its line about a step says is kept.
const NAMES: ClockNames = ClockNames {
    record_file_name: "clock",
    header: "podman-lean clock 1",
    kept_things: "an image, a container or a volume",
};

/// What:
///     `save` writes `text` under `file_name` in `directory`,
///     whole or not at all.
///     `Result<(), String>` is nothing or a sentence.
/// Why:
///     A record cut short is one no pass can read,
///     and a pass that cannot read it removes nothing until a person
///     removes the file:
///     so the bytes are forced to the disk before the rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function save(directory: string, fileName: string, text: string): void
/// ```
fn save(
    directory: &Path,
    file_name: &str,
    text: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(directory).map_err(|error| return error.to_string())?;
    let mut staged: NamedTempFile =
        NamedTempFile::new_in(directory).map_err(|error| return error.to_string())?;
    staged
        .write_all(text.as_bytes())
        .and_then(|()| return staged.as_file().sync_all())
        .map_err(|error| return error.to_string())?;
    staged
        .persist(directory.join(file_name))
        .map_err(|error| return error.to_string())?;
    return Ok(());
}

/// What:
///     `judge_the_clock` is the shared rule over this program's record,
///     at the wall second `wall`.
/// Why:
///     Every age of the pass is weighed against the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgeTheClock = (state, wall) => clock.judgeThisPass(state, wall, clock.uptimeSeconds(), NAMES, save);
/// ```
pub(crate) fn judge_the_clock(
    state: Option<&Path>,
    wall: i64,
) -> Judgement {
    return clock::judge_this_pass(state, wall, clock::uptime_seconds(), &NAMES, save);
}

/// What:
///     `uptime_of_the_last_pass` is the boot second the clock record holds,
///     or nothing when there is no record or it cannot be read.
/// Why:
///     The automatic service reads only that moment to decide whether an hourly pass is due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uptimeOfTheLastPass = (state: string): number | undefined => { const reading = readRecord(state, NAMES); return reading.kind === 'record' ? reading.record.uptime : undefined; };
/// ```
pub(crate) fn uptime_of_the_last_pass(state: Option<&Path>) -> Option<i64> {
    let directory: &Path = state?;
    let reading =
        monochromatic_old_leftover_removal::clock_record::read_record(directory, &NAMES);
    return match reading {
        monochromatic_old_leftover_removal::clock_record::ClockReading::Record(record) => {
            Some(record.uptime)
        }
        _ => None,
    };
}
