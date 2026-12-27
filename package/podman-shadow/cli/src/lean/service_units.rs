//! `podman-shadow lean service-install`:
//! a service that runs one pass and a timer that starts it each hour,
//! installed without ever reloading the user manager.

/// What:
///     `use monochromatic_installing_a_user_unit::..` imports the steps that make a user manager let go of a unit,
///     the question which units it holds,
///     and the sentence about an older copy.
/// Why:
///     `cargo-shadow` installs its service with the same steps,
///     and a reload of the manager once ended the graphical session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { heldUnits, makeTheManagerLetGo, systemctl, theOlderWordsSentence } from 'installing-a-user-unit';
/// ```
use monochromatic_installing_a_user_unit::{
    manager_commands::{
        RunProgram,
        held_units,
        make_the_manager_let_go,
        systemctl,
    },
    older_words::{
        WhatRuns,
        the_lingering_answer_of,
        the_older_words_sentence,
    },
};

/// What:
///     `use std::{fs, path::{Path, PathBuf}};` imports the file calls,
///     the borrowed path type and the owned one.
/// Why:
///     The install writes two files and names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///     `use crate::lean::age_bars::PASS_DEADLINE_SECONDS;` imports the bound a pass ends on by itself.
/// Why:
///     The unit's own bound has to lie above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PASS_DEADLINE_SECONDS } from './age_bars.ts';
/// ```
use crate::lean::age_bars::PASS_DEADLINE_SECONDS;

/// What:
/// The service unit's file name.
/// Why:
/// It stays `podman-lean.service`,
/// the name of the old program's unit,
/// so this install replaces the unit an older installed program wrote instead of adding a second one.
pub const SERVICE_NAME: &str = "podman-lean.service";

/// What:
/// The timer unit's file name.
/// Why:
/// It stays `podman-lean.timer` for the same reason as the service name.
pub const TIMER_NAME: &str = "podman-lean.timer";

/// What:
///     `u64` is an unsigned 64 bit whole number (`u32` could not hold a size in bytes past 4 GiB).
///     The most memory a `--dry-run` pass held,
///     page cache included:
///     `memory.peak` of its own scope,
///     the largest of three runs on the workstation on 2026-12-24,
///     with 60 images,
///     4 containers and 10 volumes there and the machine busy with other work.
///     A pass that removes was not measured.
/// Why:
///     The limit beside it is set from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_PEAK_MEMORY_BYTES = 142_249_984;
/// ```
pub const MEASURED_PEAK_MEMORY_BYTES: u64 = 142_249_984;

/// The most processes and threads those runs held at once (`pids.peak`),
/// 2026-12-24.
pub const MEASURED_PEAK_TASKS: u64 = 18;

/// The `MemoryMax` of the service,
/// about fifteen times the measured peak,
/// for the removals the measurement did not make.
pub const MEMORY_MAXIMUM_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// The `TasksMax` of the service,
/// many times the measured peak,
/// because Podman starts threads by the number of processors.
pub const TASKS_MAXIMUM: u64 = 512;

/// The `CPUQuota` of the service in percent of one processor.
/// The measured runs used 12 to 14 s of processor time and 28 to 83 s of wall time (2026-12-24),
/// well under two processors.
pub const PROCESSOR_QUOTA_PERCENT: u64 = 200;

/// The time the unit grants a pass above the pass's own deadline,
/// for a removal that began just before it.
pub const START_SLACK_SECONDS: u64 = 1_800;

/// What:
///     `quoted` writes one word of an `ExecStart=` line so that systemd reads it back unchanged:
///     in double quotes,
///     with `\` and `"` escaped,
///     `%` doubled (else it starts a specifier).
///     A `$` stays as it is:
///     the line starts with `:`,
///     which turns variable substitution off.
///     `Result<String, String>` is the text or a reason.
/// Why:
///     A folder can have any of these in its name.
///     A line break would end the line,
///     so a path with a control character is refused,
///     as is one that is not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoted(path: string): string // throws
/// ```
pub fn quoted(path: &Path) -> Result<String, String> {
    // What: `to_str` gives the path as text, or `None` when its bytes are no UTF-8; `let .. else` leaves then.
    // Why: a unit file is text.
    let Some(text) = path.to_str() else {
        return Err(format!(
            "{} is not valid UTF-8, so it cannot be written into a unit file",
            path.display()
        ));
    };
    // What: `.chars().any(..)` asks whether one character passes the test; `|found|` is the arrow function's argument.
    // Why: see above.
    if text.chars().any(|found| return found.is_control()) {
        return Err(format!(
            "{text:?} holds a control character, so it cannot be written into a unit file"
        ));
    }
    // What: `.replace` answers a new text; the backslash is doubled first so later ones are not doubled again.
    // Why: see above.
    let escaped: String = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%");
    // What: `Ok(..)` is the success side of `Result`.
    // Why: the quoted word goes back.
    return Ok(format!("\"{escaped}\""));
}

/// What:
///     `render_service` is the text of the service unit.
///     `&Path` borrows a path.
/// Why:
///     One pass,
///     with the program and the repository named whole,
///     because a unit starts with neither this shell's folder nor its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderService(program: string, repository: string): string // throws
/// ```
pub fn render_service(
    program: &Path,
    repository: &Path,
) -> Result<String, String> {
    // What: `?` returns the reason of a path that cannot be written at once.
    // Why: nothing is written from half a unit.
    let program_word: String = quoted(program)?;
    let repository_word: String = quoted(repository)?;
    return Ok(format!(
        "# One pass of podman-shadow lean: it removes what Podman leaves behind after its age.\n\
         # Written by `podman-shadow lean service-install`; {TIMER_NAME} starts it each hour.\n\
         [Unit]\n\
         Description=Remove what Podman leaves behind, one pass (podman-shadow lean)\n\n\
         [Service]\n\
         Type=oneshot\n\
         # The PATH has to hold git and podman.\n\
         Environment=PATH=%h/.local/bin:%h/.cargo/bin:/usr/local/bin:/usr/bin:/bin\n\
         # The `:` turns variable substitution off, so a `$` in a folder's name stays itself. Doubling it instead does\n\
         # not work in the program's own path (systemd 255, 2026-12-24).\n\
         ExecStart=:{program_word} lean --repository {repository_word}\n\
         # A oneshot service is starting until it ends, so this is its bound and RuntimeMaxSec would not be one.\n\
         # A pass starts no removal after {deadline} s; the rest is for the removal that began last.\n\
         TimeoutStartSec={timeout}\n\
         # Only the pass itself is signalled, and nothing left in the control group is ended with the service.\n\
         # The first podman command after a login or boot makes a pause process that holds the user namespace of\n\
         # every later podman command. Podman moves it into a scope of its own; where that move fails it stays in\n\
         # this service, and with the default KillMode=control-group it was ended with the pass (Podman 6.2.1,\n\
         # systemd 255, 2026-12-24).\n\
         KillMode=process\n\
         # A --dry-run pass on the workstation held at most {peak_memory} bytes, page cache included, and\n\
         # {peak_tasks} tasks, and used 12 to 14 s of processor time in 28 to 83 s (2026-12-24, 60 images,\n\
         # 4 containers, 10 volumes). A pass that removes was not measured.\n\
         MemoryMax={memory}\n\
         TasksMax={tasks}\n\
         CPUQuota={quota}%\n\
         IOWeight=5\n\
         Nice=15\n\
         IOSchedulingClass=idle\n",
        deadline = PASS_DEADLINE_SECONDS,
        timeout = PASS_DEADLINE_SECONDS + START_SLACK_SECONDS,
        peak_memory = MEASURED_PEAK_MEMORY_BYTES,
        peak_tasks = MEASURED_PEAK_TASKS,
        memory = MEMORY_MAXIMUM_BYTES,
        tasks = TASKS_MAXIMUM,
        quota = PROCESSOR_QUOTA_PERCENT,
    ));
}

/// What:
///     `render_timer` is the text of the timer unit.
///     `String` owns its text.
/// Why:
///     It states when a pass runs and why in that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderTimer(): string
/// ```
pub fn render_timer() -> String {
    return format!(
        "# Starts {SERVICE_NAME} each hour. Written by `podman-shadow lean service-install`.\n\
         [Unit]\n\
         Description=Start a podman-shadow lean pass each hour\n\n\
         [Timer]\n\
         # On the clock hour. An hour that comes while a pass still runs starts no second pass beside it; one more\n\
         # starts when that pass ends, however many hours came meanwhile (systemd 255, 2026-12-24).\n\
         OnCalendar=hourly\n\
         # Hours missed while the machine was off, asleep or nobody was logged in are made up by one pass when\n\
         # the timer starts again, not by one for each. Without this a machine used for less than an hour at a\n\
         # time could miss every pass. systemd keeps the time of the last run in a file for it.\n\
         Persistent=true\n\n\
         [Install]\n\
         WantedBy=timers.target\n"
    );
}

/// What:
///     `Install` names what an install writes and where.
///     `<'a>` says the borrowed paths live at least as long as this value.
/// Why:
///     Four values of the same kind are easy to swap when passed in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Install = { program: string; repository: string; unitDirectory: string; enable: boolean };
/// ```
pub struct Install<'a> {
    /// The installed `podman-shadow` the service runs with `lean`.
    pub program: &'a Path,
    /// The main checkout a pass reads the names to keep from.
    pub repository: &'a Path,
    /// The folder of the user's units.
    pub unit_directory: &'a Path,
    /// False writes the files and asks the manager nothing.
    pub enable: bool,
}

/// What:
///     `Outcome` is what an install reports and whether it completed.
///     `Vec<String>` is a growable list of owned lines.
/// Why:
///     A manager that keeps an older copy ends the command with a failure,
///     after every line is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { lines: string[]; complete: boolean };
/// ```
pub struct Outcome {
    /// The lines in the order a person reads them.
    pub lines: Vec<String>,
    /// False when the manager kept an older copy.
    pub complete: bool,
}

/// What:
///     `written` writes one unit file and answers the line that says so.
///     `.map_err(..)` turns an error into a sentence.
/// Why:
///     Both files are written the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function written(path: string, text: string): string // throws
/// ```
fn written(
    path: &Path,
    text: &str,
) -> Result<String, String> {
    fs::write(path, text).map_err(|error| return format!("{}: {error}", path.display()))?;
    return Ok(format!("wrote {}", path.display()));
}

/// What:
///     `timer_was_running` says whether one of the manager's held lines is the timer and is active.
///     `&[String]` borrows the list.
///     The columns of a line are the unit,
///     its load state and its active state.
/// Why:
///     A timer this install stopped is started again only when it was running before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timerWasRunning = (held: string[]) => held.some((line) => ...);
/// ```
fn timer_was_running(held_lines: &[String]) -> bool {
    return held_lines.iter().any(|line| {
        // What: `split_whitespace` walks the words and `nth(n)` takes one; each answers `Option`, `Some` or `None`.
        // Why: a shorter line is no running timer.
        let mut words = line.split_whitespace();
        return words.next() == Some(TIMER_NAME) && words.nth(1) == Some("active");
    });
}

/// What:
///     `older_copy` handles a manager that still holds a unit after the steps that make it let go:
///     it starts the timer again when it ran before,
///     and answers the sentence a person reads.
/// Why:
///     The machine is then no worse than the install found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderCopy(run: RunProgram, still: string[], ran: boolean): string // throws
/// ```
fn older_copy(
    run: RunProgram,
    still_held: &[String],
    ran_before: bool,
) -> Result<String, String> {
    let lingering = the_lingering_answer_of(run);
    // What: `.iter().any(..)` asks whether one held line passes the test; `starts_with` compares a line's beginning.
    // Why: the manager can let go of the timer and keep only the service, and the sentence has to say which it is.
    let timer_held: bool = still_held
        .iter()
        .any(|line| return line.starts_with(TIMER_NAME));
    let runs: WhatRuns<'_> = if ran_before {
        if let Err(reason) = systemctl(run, &["start", TIMER_NAME]) {
            // What: `Err(..)` is the failure side of `Result`.
            // Why: the person has to know that no pass runs now.
            return Err(format!(
                "could not start {TIMER_NAME} again with the words the manager holds, so no pass runs by timer until you start it; both files are written: {reason}"
            ));
        }
        if timer_held {
            WhatRuns {
                now: "the timer runs again, with the OLDER words the manager holds as it read them",
                consequence: "a pass still runs each hour under those words",
                written: "the files this install wrote are read",
            }
        } else {
            WhatRuns {
                now: "the timer runs again from the file just written, and the pass it starts is the OLDER service the manager holds as it read it",
                consequence: "a pass still runs each hour under those words",
                written: "the service file this install wrote is read",
            }
        }
    } else {
        WhatRuns {
            now: "no timer was enabled or started, because the manager holds OLDER words as it read them",
            consequence: "no pass runs by timer until you run this command again",
            written: "the files this install wrote are read",
        }
    };
    return Ok(format!(
        "{} A pass that is running keeps its unit held, so this command can succeed when run again after the pass has ended; a manager that started with the timer enabled never lets go of it.",
        the_older_words_sentence(&runs, still_held, lingering)
    ));
}

/// What:
///     `install` writes the service and the timer and,
///     when asked,
///     has the manager run the timer from the files just written.
///     `run` is how a program is started and waited for.
/// Why:
///     The manager reads a unit file when it first loads the unit,
///     so one it already holds is let go of first,
///     with no reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function install(wanted: Install, run: RunProgram): Outcome // throws
/// ```
pub fn install(
    wanted: &Install<'_>,
    run: RunProgram,
) -> Result<Outcome, String> {
    if !wanted.program.is_file() {
        return Err(format!(
            "{} does not exist, so no unit was written: the service runs the installed podman-shadow with `lean`, which `pants --no-pantsd run //:chromapm.install` links there once a release of it is named in the toolchain's lock",
            wanted.program.display()
        ));
    }
    // Both texts are made before anything is written.
    let service_text: String = render_service(wanted.program, wanted.repository)?;
    let timer_text: String = render_timer();
    fs::create_dir_all(wanted.unit_directory)
        .map_err(|error| return format!("{}: {error}", wanted.unit_directory.display()))?;
    // What: `.join` appends a file name to a folder and answers an owned `PathBuf`.
    // Why: the two files' places.
    let service: PathBuf = wanted.unit_directory.join(SERVICE_NAME);
    let timer: PathBuf = wanted.unit_directory.join(TIMER_NAME);
    // What: `vec![..]` makes a list with its first items.
    // Why: the report grows line by line.
    let mut lines: Vec<String> = vec![
        written(&service, &service_text)?,
        written(&timer, &timer_text)?,
    ];
    if !wanted.enable {
        // What: `String::from` makes owned text from the literal.
        // Why: the list owns its lines.
        lines.push(String::from("nothing was enabled or started (--no-enable); a timer the manager already runs keeps the words it holds"));
        return Ok(Outcome {
            lines,
            complete: true,
        });
    }
    // What: `&[..]` lends the two names; `match` takes the answer apart.
    // Why: the question loads nothing, so it tells what the manager already holds.
    let held: Vec<String> = match held_units(run, &[SERVICE_NAME, TIMER_NAME]) {
        Ok(found) => found,
        Err(reason) => {
            return Err(format!(
                "could not ask the user manager which units it holds, so both files are written in {} and nothing was enabled, started or stopped: {reason}",
                wanted.unit_directory.display()
            ));
        }
    };
    if !held.is_empty() {
        let ran_before: bool = timer_was_running(&held);
        // The timer is stopped and never the service, so a pass that is running is not cut.
        let still_held: Vec<String> =
            make_the_manager_let_go(run, SERVICE_NAME, TIMER_NAME, &[SERVICE_NAME, TIMER_NAME])?;
        if !still_held.is_empty() {
            lines.push(older_copy(run, &still_held, ran_before)?);
            return Ok(Outcome {
                lines,
                complete: false,
            });
        }
    }
    if let Err(reason) = systemctl(run, &["enable", "--no-reload", "--now", TIMER_NAME]) {
        return Err(format!(
            "could not enable {TIMER_NAME}, so both files are written in {} and no pass runs by timer: {reason}",
            wanted.unit_directory.display()
        ));
    }
    lines.push(format!("enabled {TIMER_NAME}: one pass runs each hour; see the last one with `journalctl --user --unit={SERVICE_NAME}`"));
    return Ok(Outcome {
        lines,
        complete: true,
    });
}

/// The tests of the unit texts.
#[cfg(test)]
#[path = "service_units_tests.rs"]
mod service_units_tests;
