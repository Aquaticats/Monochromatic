//! What:
//! The part of the shim tests that watches a start that cannot happen:
//! a real `mpm` whose interpreter is missing gets the full explanation and the failure status,
//! a real `mpm` whose file another process is writing is tried again until its budget runs out,
//! then refused with what was tried and with what the refusal proves and what to do,
//! the program the shadow starts learns how deep the nesting is,
//! and at the bound the shadow starts nothing and says why.
//! Why:
//! A person reading the output must learn which program failed,
//! at which stage,
//! and what to do,
//! and a nesting that would run the shadow for ever has to stop before it starts anything:
//! the marker file is what proves nothing started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim/a_start_that_fails_and_the_nesting_bound.test.ts
//! test('a real mpm that cannot start is explained', () => { ... });
//! ```

/// Imports the borrowed path type the cleanup snapshot takes.
use std::path::Path;
/// Imports the output of a finished start.
use std::process::Output;
/// Imports `Instant`,
/// the point in time a timed start is measured from.
use std::time::{
    Duration,
    Instant,
};

use mpm_shadow::constants::EXEC_FAILED_EXIT_CODE;
/// Imports the depth at which the shadow refuses,
/// and the variable the count rides in,
/// which the refusal now names beside the count and the ways past it.
use mpm_shadow::nesting::{
    MAX_NESTING as NESTING_LIMIT,
    NESTING_ENV as NESTING_VARIABLE,
};
/// Imports the busy file's terms and budget,
/// which the retry of a start refused for it is held to.
use mpm_shadow::start_retry::{
    BUSY_FILE_RETRY_BUDGET,
    BUSY_FILE_TERMS,
};

use crate::{
    fixture_root,
    held_programs::{
        hold_open_for_writing,
        hold_open_until,
    },
    retry_lines,
    start_shadow,
    start_shadow_with,
    start_shadow_with_the_variable_unset,
    through_a_child_process::{
        assert_compiled,
        copy_program,
    },
    write_fake_mpm,
    write_stale_copies,
};

/// A compiled program that is neither a script nor a shadow.
/// The control below needs a compiled program:
/// a script's first line names an interpreter,
/// so the message names the interpreter instead of the program,
/// and a script is started by its path rather than through the open file.
const COMPILED_PROGRAM: &str = "/usr/bin/true";

/// How long the control's stand-in holds the program open for writing.
/// A start under load ends millions of times sooner than this;
/// a start that repeated the refused attempt until the retry budget ran out
/// would still be inside the hold when the stand-in let the file go,
/// so it would start the program instead of being refused again.
const HELD_FOR: Duration = Duration::from_secs(3);

/// A real mpm that cannot be started (its interpreter is missing) gets the full explanation,
/// the exit status 126,
/// and no cleanup.
#[test]
fn a_real_mpm_that_cannot_start_is_explained_with_command_program_stage_cause_and_status() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), "#!/nonexistent/interpreter\n");
    write_stale_copies(root.path());
    let program: String = root.path().join("real").join("mpm").display().to_string();

    let output: Output = start_shadow(root.path(), &["installed"]);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    for expected in [
        "mpm installed",
        &program,
        "starting the real `mpm`",
        "126",
        "could not be started",
        "post-run cleanup did not run",
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(!stderr.contains("deleted stale"), "{stderr}");
    assert!(
        root.path()
            .join("cargo/registry/cache/index.crates.io-fixture/monochromatic-lint-0.1.0.crate")
            .exists(),
        "no cleanup ran"
    );
}

/// The program the shadow starts learns how deep it is.
#[test]
fn the_program_it_starts_gets_a_nesting_depth_one_deeper_than_its_own() {
    let root = fixture_root();
    write_fake_mpm(
        &root.path().join("real"),
        "#!/bin/sh\nprintf '%s' \"$MPM_SHADOW_NESTING\"\n",
    );

    let top: Output = start_shadow(root.path(), &[]);
    assert_eq!(String::from_utf8_lossy(&top.stdout), "1");

    let deeper: Output = start_shadow_with(root.path(), &[], &[("MPM_SHADOW_NESTING", "2")]);
    assert_eq!(String::from_utf8_lossy(&deeper.stdout), "3");
}

/// At the bound the shadow starts nothing and says why:
/// the variable the count rides in,
/// the count,
/// the limit,
/// and both ways past it.
#[test]
fn a_shadow_nested_to_the_limit_refuses_to_start_another_program() {
    let root = fixture_root();
    let marker: std::path::PathBuf = root.path().join("ran");
    write_fake_mpm(
        &root.path().join("real"),
        &format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
    );

    let output: Output = start_shadow_with(
        root.path(),
        &["installed"],
        &[("MPM_SHADOW_NESTING", &NESTING_LIMIT.to_string())],
    );

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(!marker.exists(), "the program must not have started");
    // What: the four things a person acts on: what happened, which variable counted it, where the bound is, and how to go on.
    // Why: a stop a person cannot get past is a wall, and this line is the only place the way past it is written down.
    for expected in [
        "mpm installed".to_string(),
        "started by another mpm-shadow".to_string(),
        format!("`{NESTING_VARIABLE}`"),
        format!("nesting level {NESTING_LIMIT}, limit {NESTING_LIMIT}"),
        format!("env --unset={NESTING_VARIABLE}"),
        "run the real `mpm` by its own path".to_string(),
        "126".to_string(),
    ] {
        assert!(stderr.contains(&expected), "{expected}: {stderr}");
    }
    // What:     Whether the cause names the route through programs in between, and whether it still says a shadow
    //           that starts itself would go on until the host refuses new processes.
    // Why:      A chain through programs in between reaches this count with no shadow mistaking another for the real
    //           `mpm`, so a cause that says only the loop sends a person looking for a fault that is not there.
    assert!(
        stderr.contains("programs in between"),
        "the cause names no route but a loop: {stderr}"
    );
    assert!(
        !stderr.contains("would go on until the host refuses new processes"),
        "the cause says the chain is a loop: {stderr}"
    );
    // What: the lines the refusal is built of, in the order a person reads them: the opening, the cause, the line
    //  that introduces the `mpm` commands the lookup read, one line for each of those commands, the two ways past
    //  the count, and the exit status.
    // Why: every part is meant to be read on a line of its own (issue 6882), and a builder that joined them into one
    //  text again would pass every `contains` above (L5 of the second-pass read of `0.2.7-alpha.37`).
    let program: std::path::PathBuf = root.path().join("real").join("mpm");
    let expected: Vec<String> = vec![
        // The opening names the program it would have started and the count it stopped at.
        format!(
            "mpm-shadow: refusing to start {} for `mpm installed`",
            program.display()
        ),
        String::from("  cause: "),
        String::from(
            "  the `mpm` commands this run found on PATH, in the order the lookup read them:",
        ),
        // What: the two entries this fixture's `PATH` holds, which the lookup prints one line each.
        // Why: those lines are what makes the count the parts plus the commands, rather than a number typed here.
        format!(
            "    {}: skipped: it is this shadow",
            root.path().join("links").join("mpm").display()
        ),
        format!(
            "    {}: chosen by the lookup",
            root.path().join("real").join("mpm").display()
        ),
        String::from("  what to do: "),
        String::from("  exit status: "),
    ];
    // What: the standard error split into lines, which is what a person reads.
    // Why: a count and a split is the only shape that fails when a builder joins its parts again.
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), expected.len(), "{stderr}");
    for (line, beginning) in lines.iter().zip(&expected) {
        assert!(
            line.starts_with(beginning.as_str()),
            "wanted a line beginning {beginning:?}, read {line:?}:\n{stderr}"
        );
    }
}

/// What:
/// A start that fails at nesting depth one prints the nesting note beside the stage it describes,
/// between the `stage:` line and the `cause:` line.
/// Why:
/// L2 of the second-pass read of `0.2.7-alpha.37` found the note after the cause,
/// where `0.2.7-alpha.36` printed it beside the stage and the comment beside the push says beside is where it belongs;
/// no control held the part,
/// and every other call of the builder passes depth 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = stderr.split('\n'); expect(lines[stage + 1]).toMatch(/^  nesting: /);
/// ```
#[test]
fn a_start_failure_at_nesting_depth_one_puts_the_nesting_note_beside_the_stage() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), "#!/nonexistent/interpreter\n");

    let output: Output =
        start_shadow_with(root.path(), &["installed"], &[("MPM_SHADOW_NESTING", "1")]);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    let lines: Vec<&str> = stderr.lines().collect();
    // What: where the `stage:` line stands and where the `cause:` line stands.
    // Why: the note's place is stated as a distance from the stage, which is the whole of what L2 is about.
    let stage: usize = lines
        .iter()
        // What: the position of the first line that begins with the stage's own words.
        // Why: a line of the cause may name the stage, and only the line that begins with it is the stage's.
        .position(|line| return line.starts_with("  stage: "))
        .expect("the refusal names the stage it stopped at");
    let cause: usize = lines
        .iter()
        // What: the position of the first line that begins with the cause's own words.
        // Why: it is what the note must not stand after.
        .position(|line| return line.starts_with("  cause: "))
        .expect("the refusal names the cause");
    assert_eq!(
        cause,
        stage + 2,
        "the nesting note belongs between the stage and the cause:\n{stderr}"
    );
    assert!(
        lines[stage + 1].starts_with("  nesting: "),
        "the line after the stage is the nesting note, not {:?}:\n{stderr}",
        lines[stage + 1]
    );
    assert!(
        lines[stage + 1].contains("nesting level 1"),
        "the note names the depth this run inherited:\n{stderr}"
    );
}

/// The first way out the nesting refusal prints:
/// the same command behind `env --unset=MPM_SHADOW_NESTING` runs the real program,
/// with the count set on the wrapper so that only the unset can be what let it through.
#[test]
fn the_nesting_refusals_first_way_out_starts_the_real_program_with_the_variable_unset() {
    let root = fixture_root();
    write_fake_mpm(
        &root.path().join("real"),
        "#!/bin/sh\nprintf 'the real mpm ran\n'\n",
    );

    let output: Output = start_shadow_with_the_variable_unset(
        root.path(),
        &["installed"],
        NESTING_VARIABLE,
        &[("MPM_SHADOW_NESTING", &NESTING_LIMIT.to_string())],
    );

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert_eq!(stdout, "the real mpm ran\n", "stderr: {stderr}");
}

/// The second way out the nesting refusal prints:
/// the real program by its own path answers while both counts are still set,
/// because no shadow stands in front of that path,
/// and the path the refusal names is the program this run started.
#[test]
fn the_nesting_refusals_second_way_out_runs_the_real_program_by_its_own_path() {
    let root = fixture_root();
    write_fake_mpm(
        &root.path().join("real"),
        "#!/bin/sh\nprintf 'the real mpm ran\n'\n",
    );
    let program: std::path::PathBuf = root.path().join("real").join("mpm");

    // What:     The refusal first, which is where the path this test then runs is printed.
    // Why:      A way out read from the line and run is the only proof that the line points at the real program
    //           and not at the shadow in front of it.
    let refused: Output = start_shadow_with(
        root.path(),
        &["installed"],
        &[("MPM_SHADOW_NESTING", &NESTING_LIMIT.to_string())],
    );
    let refusal: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{refusal}"
    );
    assert!(
        refusal.contains(&format!(
            "refusing to start {} for `mpm installed`",
            program.display()
        )),
        "the refusal does not name the real program's own path: {refusal}"
    );

    // What:     That program started by its own path, with the nesting count set on it.
    // Why:      That is the state a person in a deep chain is in, so the run says the way out works there and not only
    //           in a fixture that left the counts off.
    let output: Output = std::process::Command::new(&program)
        .arg("installed")
        .env("MPM_SHADOW_NESTING", NESTING_LIMIT.to_string())
        .output()
        .expect("run the real mpm by its own path");

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(output.status.code(), Some(0), "stdout: {stdout}");
    assert_eq!(stdout, "the real mpm ran\n");
}

/// What:
/// Every file under `directory`,
/// as paths relative to it,
/// sorted.
/// Why:
/// The cleanup test compares the set of files before and after a run that never started,
/// so it reads the whole set rather than one path.
fn relative_paths(directory: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut pending: Vec<std::path::PathBuf> = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: std::path::PathBuf = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let relative: String = path
                .strip_prefix(directory)
                .expect("a path below the root")
                .display()
                .to_string();
            found.push(relative);
        }
    }
    found.sort();
    return found;
}

/// A start the system refuses because the real `mpm`'s file is being written says what the refusal proves,
/// names the command to run again,
/// prints no advice that cannot show the error again,
/// and leaves the cargo home exactly as it found it.
#[test]
fn a_start_refused_because_the_program_is_being_written_says_what_the_refusal_proves_and_what_to_do()
 {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), "#!/bin/sh\nexit 0\n");
    write_stale_copies(root.path());
    let program: std::path::PathBuf = root.path().join("real").join("mpm");
    let cargo_before: Vec<String> = relative_paths(&root.path().join("cargo"));

    let output: Output = {
        // What:      The holder lives for this block only, so the file is being written when the shadow starts
        //            and is no longer being written when the block ends.
        // Why:       Nothing else can release it early, and a panic still drops it.
        let _held = hold_open_for_writing(&program);
        start_shadow(root.path(), &["installed"])
    };

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(stderr.contains("Text file busy"), "{stderr}");
    for expected in [
        "mpm installed",
        "is open for writing by some other process",
        "the interpreter its first line names (`/bin/sh`)",
        "cannot tell which process holds that file",
        "run the same command again",
        "126",
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("usual cause"),
        "no measurement shows a usual cause, so the message names none: {stderr}"
    );
    assert!(
        !stderr.contains("by hand to see the same error"),
        "the advice names a step that shows nothing once the file is closed: {stderr}"
    );
    assert!(!stderr.contains("deleted stale"), "{stderr}");
    assert_eq!(
        relative_paths(&root.path().join("cargo")),
        cargo_before,
        "the skipped cleanup left nothing behind and deleted nothing"
    );
}

/// What:
/// A start of a compiled program whose file another process holds open for writing says the refusal once,
/// inside the time the holder states,
/// with the words the unit test of the message also pins.
/// Why:
/// The refused start of a compiled program runs through the open file (`/proc/self/fd`),
/// which no other test or unit test reaches,
/// and the refusal is reported once however many tries it took,
/// because a person reads one cause and not one line per attempt.
#[test]
fn a_refused_start_of_a_compiled_program_says_the_refusal_once_inside_the_hold_with_the_words() {
    let root = fixture_root();
    let program: std::path::PathBuf = root.path().join("real").join("mpm");
    // What:     The program is copied by a child process, so this process holds no write descriptor on it.
    // Why:      A descriptor here would be inherited by a child another test thread forks, and that
    //           child's own start would then be refused (issue 6527).
    copy_program(Path::new(COMPILED_PROGRAM), &program);
    assert_compiled(&program);

    let mut holder = hold_open_until(&program, HELD_FOR);
    let started: Instant = Instant::now();
    let output: Output = start_shadow(root.path(), &["installed"]);
    let elapsed: Duration = started.elapsed();

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    for expected in [
        "mpm installed",
        "Text file busy",
        "is open for writing by some other process",
        "its dynamic linker (`",
        "cannot tell which process holds that file",
        "run the same command again",
        "the start succeeds as soon as the file is free and whole",
        "writes a whole new copy into place",
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("usual cause"),
        "no measurement shows a usual cause, so the message names none: {stderr}"
    );
    assert!(
        !stderr.contains("by hand"),
        "the advice names a step that shows nothing once the file is closed: {stderr}"
    );
    assert_eq!(
        stderr.matches("Text file busy").count(),
        1,
        "the refusal is reported once, not once per attempt: {stderr}"
    );
    assert!(
        elapsed < HELD_FOR,
        "the start ended {elapsed:?} after it began, and the holder states it keeps the file open for {HELD_FOR:?}: a start that waited for the write to end would end after the hold"
    );
    assert!(
        holder.still_holding(),
        "the start waited for the holder to release the file instead of giving up at once"
    );
}

/// What:
/// A start that stays busy ends after the busy file's budget,
/// says how many tries it made and how long it waited,
/// and only then prints the words the released tool printed,
/// which say the same thing a person acts on.
/// Why:
/// The wait is new,
/// and a message that waited without saying so would look like a stall;
/// the same command has to keep working once the write is over,
/// which is what those words tell a person to do.
#[test]
fn a_start_that_stays_busy_says_what_was_tried_before_the_words_and_starts_once_the_file_is_free() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), "#!/bin/sh\nexit 0\n");
    let program: std::path::PathBuf = root.path().join("real").join("mpm");

    let started: Instant = Instant::now();
    let refused: Output = {
        // What:      The holder lives for this block only, so the file is being written for every try the
        //            shadow makes and is free when the block ends.
        // Why:       The run below is the cure the message names, so it has to run after this one.
        let _held = hold_open_for_writing(&program);
        start_shadow(root.path(), &["installed"])
    };
    let elapsed: Duration = started.elapsed();

    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    // What:     the three figures the message states, in the order its reader answers them.
    // Why:      The message gives the whole wait, then the pauses inside it, and the reader returns each at the place it reads it.
    let (tries, waited, asked): (u32, Duration, Duration) =
        retry_lines::tries_and_wait_the_message_says(&stderr);
    assert!(
        tries > 1,
        "a start refused as busy is tried again, and the message says {tries} try(ies): {stderr}"
    );
    assert!(
        asked >= BUSY_FILE_TERMS.first_pause,
        "the message says its pauses asked for {asked:?}, which is less than one of the busy file's pauses: {stderr}"
    );
    assert!(
        asked <= BUSY_FILE_RETRY_BUDGET,
        "the message says its pauses asked for {asked:?}, which is more than the budget {BUSY_FILE_RETRY_BUDGET:?}: {stderr}"
    );
    assert!(
        waited >= asked,
        "the message says {waited:?} passed from the first refusal and {asked:?} of it was the pauses: the wait cannot be shorter than what it holds: {stderr}"
    );
    assert!(
        elapsed >= waited,
        "the run took {elapsed:?} and the message says it waited {waited:?}: the words must follow the wait"
    );
    for expected in [
        "mpm installed",
        "Text file busy",
        "is open for writing by some other process",
        "the interpreter its first line names (`/bin/sh`)",
        "cannot tell which process holds that file",
        "run the same command again",
        "126",
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert_eq!(
        stderr.matches("Text file busy").count(),
        1,
        "the refusal is reported once, not once per try: {stderr}"
    );

    let after: Output = start_shadow(root.path(), &["installed"]);
    assert_eq!(
        after.status.code(),
        Some(0),
        "the same command works once the write is over: {}",
        String::from_utf8_lossy(&after.stderr)
    );
}
