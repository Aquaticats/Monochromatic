//! What:
//!  Run a read-only real-Git query and capture its output as raw bytes.
//! Why:
//!  Repository facts (top level,
//!  Git directory) come from Git itself,
//!  and the
//!      paths it prints need not be UTF-8.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { stdout } = await spawn(gitPath, ['rev-parse', '--git-dir'], { stdout: 'pipe' });
//! ```

/// Import the shared child-command builder.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::git_command;
/// Who a real-Git start runs for:
/// the wrapper's own work,
/// not the person's command.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
/// The read of a step's output through pipes,
/// which carries a step's ceiling when nothing else ends it.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::step_output_ceiling_carried_by_the_wait::{
    CarriedCeiling,
    CeilingWhy,
    carried_by,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::step_output_pipes_attached_before_the_child_starts::{
    StepPipes,
    attach_pipes,
    release_write_ends,
};
/// The ceiling every read carries,
///  and the watch that ends a read which reaches it.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::ChildClass;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within_for_a_stop;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
/// A start that rides out a short shortage of processes.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
use crate::running_the_real_git_program::answering_questions_without_starting_git::trying_in_process_answers_first::try_metadata;
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// The longest a read of a check runs.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String`
///       must be UTF-8).
/// Why:
///   Query arguments include the caller's unchanged global options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] argv, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};
/// `Stdio` selects where a child's stream is connected.
use std::process::Stdio;
/// The ceiling value and the sentence a failed read is reported with.
use std::time::Duration;

/// The longest one read-only Git query of the check path runs,
///  whatever it shows,
///  before the
///       wrapper ends it.
///  It is `PLUMBING_STEP_CEILING` (two minutes):
///  the longest read step of the service's
///       landings over 1,651 landings was 9,663 ms,
/// so two minutes is twelve times it,
///  and the longest
///       client preparation of the commit timing log was 250,280 ms,
///  which is the whole of every read
///       inside it;
///  the bound is below `ANSWER_CEILING`,
///  so the person is told what blocked the check
///       before the commit service's own bound would speak.
///  Measured figures:
///  `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`.
///  Owner,
///  2026-11-03:
///  "nothing should ever wait forever or indefinitely".
pub const READ_CEILING: Duration = PLUMBING_STEP_CEILING;

/// What:
///  The name a read is announced and reported under:
///  the Git program and the subcommand it runs,
///  when
///       the arguments name one the wrapper can say without a pathname.
/// Why:
///   The person must be able to tell which read blocked,
///  and a pathname can hold the text a scan
///       exists to keep out of output,
///  so only an alphabetic word before `--` is named.
///  A global option's value is stepped over and never named,
///  so a read the wrapper starts as
///       `git -C <directory> status` is announced as `git status`
///  and not as an unnamed query,
///  which is the read a removal of a linked
///       worktree waits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subject = `${git} ${word}`; // word: /^[a-z][a-z-]*$/, past the values of the global options
/// ```
fn read_subject(
    real_git: &Path,
    arguments: &[OsString],
) -> String {
    // `while let` visits each argument in order and lets an option's value be stepped over, so the first word
    //  that names a subcommand is the one that is named.
    let mut remaining: std::slice::Iter<'_, OsString> = arguments.iter();
    while let Some(argument) = remaining.next() {
        let bytes: &[u8] = argument.as_encoded_bytes();
        // `--` ends the command line the subcommand can be in; everything after it is a path.
        if bytes == b"--" {
            break;
        }
        // A global option that takes its value as the next argument hands that value over unnamed: it can be a
        //  pathname, and the subcommand follows it.
        if takes_the_next_word(argument) {
            remaining.next();
            continue;
        }
        if bytes.is_empty() || bytes[0] == b'-' {
            continue;
        }
        let mut named: bool = true;
        for byte in bytes {
            if byte.is_ascii_lowercase() || *byte == b'-' {
                continue;
            }
            named = false;
            break;
        }
        if named {
            return format!("{} {}", real_git.display(), argument.to_string_lossy());
        }
        break;
    }
    return format!("{} (a read-only Git query)", real_git.display());
}

/// What:
///  Whether a Git global option takes its value as the next argument.
/// Why:
///   Stepping over the value is what lets the subcommand after `-C <directory>` be named,
///  and the list is
///       the one the wrapper already locates command boundaries with,
///  so a new option is not missed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// VALUE_OPTIONS.includes(word)
/// ```
fn takes_the_next_word(argument: &OsString) -> bool {
    let bytes: &[u8] = argument.as_encoded_bytes();
    return crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_the_option_tables::VALUE_OPTIONS.contains(&bytes);
}

/// What:
///  The sentence a read that reached `READ_CEILING` is reported with,
///  and nothing for any other
///       failure.
/// Why:
///   A read the wrapper ended is not a broken installation:
///  a `core.fsmonitor` program,
///  a stalled
///       mount or a Git waiting on an index showed no end,
///  the wrapper ended it,
///  and the index,
///  the
///       worktree and the staged changes are as they were,
///  so the person runs the command again.
///  Every other
///       failure keeps the wording its caller already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = error.code === 'ETIMEDOUT' ? `stopped waiting for the Git read of ${fact}: ${error}` : undefined;
/// ```
pub fn read_stopped_text(
    fact: &str,
    error: &std::io::Error,
) -> Option<String> {
    if error.kind() != std::io::ErrorKind::TimedOut {
        return None;
    }
    return Some(format!(
        "monochromatic-git-policy-cli stopped waiting for the Git read of {fact}: {error}"
    ));
}

/// What:
///  Run real Git with captured output and no standard input,
///  under `READ_CEILING`.
///       `std::io::Result<T>` is `Result<T, std::io::Error>`.
/// Why:
///   A query must never consume the caller's stdin (which belongs to the
///       forwarded command) or write to the caller's streams,
///  and it must not outlast its
///       ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runMetadataGit(realGit, args, overlay): Promise<MetadataOutput>;
/// ```
/// The locale variable every read the wrapper parses is pinned with.
/// Why:
///  Git writes its own words in the locale it is given,
///  and the wrapper matches those words;
///  pinning the one variable overrides every other locale setting the person's command carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const QUERY_LOCALE_VARIABLE = 'LC_ALL';
/// ```
pub const QUERY_LOCALE_VARIABLE: &str = "LC_ALL";

/// The locale every read the wrapper parses runs in.
/// Why:
///  The C locale is the untranslated one,
///  so a printed message is the message the wrapper matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const QUERY_LOCALE = 'C';
/// ```
pub const QUERY_LOCALE: &str = "C";

pub fn run_metadata_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> std::io::Result<MetadataOutput> {
    return run_a_metadata_read(
        real_git,
        arguments,
        overlay,
        &[],
        READ_CEILING,
        ReadEnding::Watched,
    );
}

/// What:
///  `run_metadata_git` with variables of the inherited environment removed before the start.
/// Why:
///   Most callers keep every variable;
/// a listing built on a pathspec the wrapper wrote does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runMetadataGitWithout(realGit, args, overlay, remove): Promise<MetadataOutput>;
/// ```
pub fn run_metadata_git_without(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    remove: &[&str],
) -> std::io::Result<MetadataOutput> {
    return run_a_metadata_read(
        real_git,
        arguments,
        overlay,
        remove,
        READ_CEILING,
        ReadEnding::Watched,
    );
}

/// What:
///  `run_metadata_git` with the ceiling the caller chose,
///  which the controls shorten,
///  and which is the whole bound on the read.
/// Why:
///   A control cannot wait two minutes for a real ceiling,
///  and the seam is the ceiling itself,
///  never a race
///       between a write and a read.
///  A caller that sets a ceiling is holding a command of its own to it,
///  so the read answers or ends at that
///       ceiling and nothing after it waits out an ending;
///  `ReadEnding::Carried` is what keeps that promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runMetadataGitWithin(realGit, args, overlay, ceiling): Promise<MetadataOutput>;
/// ```
pub fn run_metadata_git_within(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    ceiling: Duration,
) -> std::io::Result<MetadataOutput> {
    return run_metadata_git_without_within(real_git, arguments, overlay, &[], ceiling);
}

/// What:
///  `run_metadata_git_within` with variables of the inherited environment removed before the start.
/// Why:
///   A listing built on a pathspec the wrapper wrote must not read the caller's pathspec mode,
///  and removals reach every mode a value could set,
///  which no option does for case-insensitive matching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runMetadataGitWithout(realGit, args, overlay, remove, ceiling): Promise<MetadataOutput>;
/// ```
pub fn run_metadata_git_without_within(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    remove: &[&str],
    ceiling: Duration,
) -> std::io::Result<MetadataOutput> {
    return run_a_metadata_read(
        real_git,
        arguments,
        overlay,
        remove,
        ceiling,
        ReadEnding::Carried,
    );
}

/// What:
///  Who ends a metadata read that outlasts its ceiling,
///  and so what a caller's ceiling is a bound on.
/// Why:
///   A read that may run for `READ_CEILING` (two minutes) is announced by a watch,
///  ended by it for showing no sign of work,
///  and ended by it at its ceiling:
///  the watch then needs the bound of its own ending
///  (`child_watch_running_task.rs` and `THE_WATCH_HAS_ITS_ENDING`)
///  to put the tree away,
///       and a wait that gave up before that would take the ending from a watch still at it.
///  A caller that sets its own ceiling is holding a command of its own to it,
///  so the read it starts is ended at
///       that ceiling by the wait for the read's answer and nothing waits after it:
///  this is the shape the wrapper already gives a read-only query
///       with a ceiling of its own (`pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs`,
///  `CeilingWhy::TheQueryIsBounded`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadEnding = 'watched' | 'carried';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReadEnding {
    /// A watch announces the wait and ends the read,
    ///  and a read it ended is reported in the watch's words.
    Watched,
    /// The wait for the read's answer carries the ceiling and ends the read's whole tree at it,
    ///  so the ceiling is the whole bound.
    Carried,
}

/// What:
///  Run real Git with captured output and no standard input,
///  ended `ending` says how,
///       under `ceiling`.
/// Why:
///   Every read shares the start,
///  the subject it is announced under and the step the timing record keeps,
///  and only the ending
///       differs between a watched read and one whose caller's ceiling is the whole bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runAMetadataRead(realGit, args, overlay, remove, ceiling, ending): Promise<MetadataOutput>;
/// ```
fn run_a_metadata_read(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    remove: &[&str],
    ceiling: Duration,
    ending: ReadEnding,
) -> std::io::Result<MetadataOutput> {
    // An exact read-only command line the in-process readers know costs no Git process, and the readers keep that answer
    //  whatever this start removes: they read the pathspec magic of the names the wrapper wrote and no pathspec mode at
    //  all, so a mode that reaches the start is the one case where their answer would differ from Git's.
    if !crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::conflict_side_modes::a_mode_reaches_the_start(overlay, remove)
        && let Some(answered) = try_metadata(
            arguments,
            crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(overlay, real_git).as_slice(),
        )
    {
        return Ok(answered);
    }
    let subject: String = read_subject(real_git, arguments);
    // What: The read's output streams are pipes, so the read is ended at its ceiling whatever it shows;
    //       `.stdin(Stdio::null())` connects the child's input to nothing.
    // Why:  `Command::output()` waits for the child with nothing watching it, so a Git that never returns holds the
    //       check for good and the person's only way out is a kill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await watchedOrCarried(command, { waitingFor: subject, ceiling, ending });
    // ```
    let mut command: std::process::Command =
        git_command(real_git, arguments, overlay, StartOwner::Wrapper);
    for name in remove {
        command.env_remove(name);
    }
    // What: Every read the wrapper parses runs in the C locale, whatever locale the person's command carries.
    // Why:  The words the wrapper matches are Git's own (`Would remove <path>` in `builtin/clean.c`), and Git translates
    //       them: under `fr_FR` the same answer reads `Supprimerait nested/`, which matched no prefix, so a nested
    //       repository below that name was deleted unsaved. Messages are the only thing a locale changes in these
    //       answers (paths stay bytes), and a message the wrapper reports is English already.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env('LC_ALL', 'C');
    // ```
    command.env(QUERY_LOCALE_VARIABLE, QUERY_LOCALE);
    // The wrapper reads the repository itself here, with the output captured and the input closed, so nothing of the
    //  person's runs under this start and a wrapper that arrives as its Git came from the file that Git is
    //  (`started_as_git.rs`).
    crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git::mark_real_git_start(
        &mut command,
        crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::StartMode::Query,
    );
    command.stdin(Stdio::null());
    // What: The clock of the child this read starts, kept as the step the commit's timing record lists.
    // Why:  A read the in-process readers decline is a Git process, and a commit that waits seconds on one showed that
    //       wait in its phase and in no step, so the record could not name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now(); const output = await watched(...); noteStep(label, began, Date.now() - began);
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    let read: std::io::Result<std::process::Output> = match ending {
        ReadEnding::Watched => {
            let terms: WatchTerms =
                crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::watch_terms_of(ChildClass::Plumbing, false);
            // What:     The ledger of this read, taken before its child exists, and the watch's own sweep once a stop ends it.
            // Why:      This read was the one caller that passed no ledger; a stopped read leaves the same lock files a step does.
            let after: Option<
                std::sync::Arc<dyn monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop>,
            > = Some(std::sync::Arc::new(
                crate::running_the_real_git_program::clearing_leftover_reference_locks::sweeping_the_locks_a_stopped_step_left::SweepTheLocks::before_start(
                    &command,
                ),
            ));
            // What:     the note of the child this read starts, written into this process's record of the children it
            //           started, which explains a lock a killed Git leaves behind.
            // Why:      this read starts a Git of its own, and the record answers at once and writes nothing when no
            //           repository is remembered, so the same rule is handed in here as at the two step callers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const note = new TheNoteOfAStartedChild();
            // ```
            let note: Option<
                std::sync::Arc<
                    dyn monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted,
                >,
            > = Some(std::sync::Arc::new(
                crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::TheNoteOfAStartedChild,
            ));
            output_watched_within_for_a_stop(
                &mut command,
                subject.as_str(),
                subject.as_str(),
                terms,
                true,
                StepBound::EndAt(ceiling),
                false,
                after,
                note,
                None,
            )
        }
        ReadEnding::Carried => output_of_a_read_within(&mut command, subject.as_str(), ceiling),
    };
    // What: A read the wrapper ended is reported as a read of a check, not as a step of a commit: nothing this command
    //       did can be finished or undone by the next Git command, and the words of a watched step say that it can.
    // Why:  The person must be told what stayed as it was and what to run again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code === 'ETIMEDOUT') throw new Error(`${subject} showed no sign of work for ${quiet}s, or ran ${ceiling}s, and was ended; nothing changed; run the command again`);
    // ```
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::transaction_step_durations::note_step(
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::git_step_label(arguments).as_str(),
        began,
        began.elapsed(),
    );
    let output: std::process::Output = match read {
        Ok(captured) => captured,
        // A read the wait ended at the caller's ceiling already says so in its own sentence, which names the read and the
        //  ceiling it passed; only a read a watch ended is worded here.
        Err(error)
            if ending == ReadEnding::Watched && error.kind() == std::io::ErrorKind::TimedOut =>
        {
            let quiet: Duration = ChildClass::Plumbing.limit();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "{subject} showed no sign of work for {} seconds, or ran for the {} seconds a check allows one read, and was ended. The read changed nothing, so the index and the worktree are as they were; run the command again",
                    quiet.as_secs(),
                    ceiling.as_secs()
                ),
            ));
        }
        Err(error) => return Err(error),
    };
    // `Ok(...)` is the success variant carrying the captured result.
    return Ok(MetadataOutput {
        success: output.status.success(),
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    });
}

/// What:
///  Run a read whose ceiling is the whole bound on it:
///  the wait for its answer ends its whole tree at `ceiling` and returns there,
///  so nothing after that
///       ceiling waits out an ending.
/// Why:
///   The grace an ending gives a tree to go of its own accord is time the caller of a best-effort read never agreed to;
///  a fact read
///       before a removal must not hold that removal past the bound its caller set
///  (`worktree_audit.rs`,
///  `CHANGED_PATHS_CEILING`).
///  A read-only Git is the one child the wrapper may end
///       with a kill and no request,
///  because it writes nothing the person has to be told about,
///  and that is the shape
///       `pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs` gives a query of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pipes = await attachPipes(command);
/// const child = await spawnRetrying(command);
/// releaseWriteEnds(command);
/// return readUntilTheChildEnds(child, subject, carriedBy(ceiling, TheQueryIsBounded));
/// ```
fn output_of_a_read_within(
    command: &mut std::process::Command,
    subject: &str,
    ceiling: Duration,
) -> std::io::Result<std::process::Output> {
    // The pipes are made before the child starts, so a refusal starts nothing to end.
    let pipes: StepPipes = attach_pipes(command)?;
    let started: std::process::Child = command.spawn_retrying()?;
    release_write_ends(command);
    let carried: CarriedCeiling = carried_by(ceiling, CeilingWhy::TheQueryIsBounded);
    return pipes.read_until_the_child_ends(started, subject, Some(carried));
}

/// What:
///  Remove exactly one final line break (`\n` or `\r\n`) from Git output.
///       `&[u8]` borrows bytes;
///  the result borrows a shorter view of the same bytes.
/// Why:
///   Git terminates each printed value with one line break;
///  anything before it,
///       including other line breaks,
///  is part of the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripGitLine(output: Buffer): Buffer;
/// ```
pub fn strip_git_line(output: &[u8]) -> &[u8] {
    // What: `.strip_suffix(..)` is `Some(shorter)` when the bytes end with the suffix.
    // Why:  The two-byte ending is tried first so its `\r` is not left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.endsWith('\r\n')) return output.slice(0, -2);
    // ```
    if let Some(stripped) = output.strip_suffix(b"\r\n") {
        return stripped;
    }
    if let Some(stripped) = output.strip_suffix(b"\n") {
        return stripped;
    }
    return output;
}

/// What:
///  Turn path bytes printed by Git into a path,
///  without decoding on Unix.
///       `Option<PathBuf>` is "an owned path or nothing".
///  `#[cfg(unix)]` and
///       `#[cfg(not(unix))]` each compile one of the two inner blocks.
/// Why:
///   Unix paths are arbitrary bytes and must round-trip exactly;
///  other systems can
///       only build a path from valid UTF-8.
///  An empty value is never a path anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFromGitBytes(bytes: Buffer): string | undefined;
/// ```
pub fn path_from_git_bytes(bytes: &[u8]) -> Option<PathBuf> {
    if bytes.is_empty() {
        // `None` is the "absent" variant.
        return None;
    }
    #[cfg(unix)]
    {
        // The trait adds `from_vec`, which wraps raw bytes as OS text unchanged.
        use std::os::unix::ffi::OsStringExt;
        // `.to_vec()` copies the borrowed bytes into an owned list.
        return Some(PathBuf::from(OsString::from_vec(bytes.to_vec())));
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        // `match` unpacks the decoding: text becomes a path, other bytes are not one.
        match std::str::from_utf8(bytes) {
            Ok(text) => return Some(PathBuf::from(text)),
            Err(_) => return None,
        }
    }
}

/// Byte-level controls stay out of the release executable.
#[cfg(test)]
#[path = "git_metadata_tests.rs"]
mod tests;
