//! What:
//! Controls of the mark a scope start leaves:
//! a command that prints the launcher's own words runs once,
//! a real refusal still takes the weaker path and runs once,
//! and a start whose mark cannot be read runs once and says so.
//! Why:
//! Each of the three is a case in which the text of a start is not evidence about the command,
//! and each was wrong before the mark existed:
//! the first ran the command twice,
//! and a start that cannot be told was read as one that did not run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the mark a scope start leaves', () => { it('a command that prints the launcher's words runs once', ...) })
//! ```

/// What:
/// `use crate::bounded_run::{Bound, output_within, take_trace_for_test};` imports the bound of a call,
/// the one entry point every external process of this tool runs through,
/// and this thread's trace.
/// Why:
/// The controls are about what a whole run does,
/// which is `output_within`,
/// and the trace is where a build for tests reads the notice the run printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, outputWithin, takeTraceForTest } from 'crate/bounded_run'
/// ```
use crate::bounded_run::{
    Bound,
    output_within,
    take_trace_for_test,
};
/// What:
/// `use crate::bounded_run_deadline_refusal::{forget_the_deadline_refusal,
/// the_words_of_a_launcher_that_knows_no_assignment};` imports the memory of a refused deadline and the words a launcher that
/// knows no assignment prints.
/// Why:
/// The command of the first control prints exactly those words,
/// built by the same function the launcher's refusal is built by,
/// so the control stages the sentence the reading takes and not a copy of it
/// (TAE).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forgetTheRefusal, theWordsOfALauncherThatKnowsNoAssignment } from 'crate/bounded_run_deadline_refusal'
/// ```
use crate::bounded_run_deadline_refusal::{
    forget_the_deadline_refusal,
    the_words_of_a_launcher_that_knows_no_assignment,
};
/// What:
/// `run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given` starts the running test a second time,
/// in a child process whose numbers a mark may be given are all free.
/// Why:
/// The controls that take those numbers need them free,
/// whatever the program that started the tests left open there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven } from './cgroup_test_support'
/// ```
use crate::cgroup_test_support::run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given;
/// What:
/// `use crate::control_group::runtime_max_property;` imports the one place a launcher's deadline argument is built.
/// Why:
/// The command of the first control prints the launcher's sentence over the deadline this call really derived,
/// so the words it prints are the words this call's launcher would have said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeMaxProperty } from 'crate/control_group'
/// ```
use crate::control_group::runtime_max_property;
/// What:
/// `is_the_child` says whether this process is a test started a second time,
/// and `the_same_test_in_a_child_started_through` starts the running test so,
/// with another program before it.
/// Why:
/// The control of the command's descriptors needs a process whose descriptors a shell set up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isTheChild, theSameTestInAChildStartedThrough } from './test_scratch/probe_test_in_a_child'
/// ```
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child_started_through,
};
/// What:
/// `use crate::test_scratch::scratch;` imports a disposable directory beside this crate's build output.
/// Why:
/// The marks of the controls are thrown away when they end,
/// and nothing of them is left in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs'
/// ```
use crate::test_scratch::scratch;
/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// Each control names the file its command appends to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a string
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::Command;` imports the builder of a child process.
/// Why:
/// Every control runs a shell as the command a run contains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args) from node:child_process
/// ```
use std::process::Command;

/// What:
/// `fn a_bound() -> Bound` is the bound of the runs of this file:
/// twenty seconds,
/// and the words the errors would use.
/// Why:
/// A run needs a bound,
/// and nothing here is about how long the work takes,
/// so one bound serves every control;
/// it is also the span the first control's deadline is derived from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBound = (): Bound => ({ limit: 20_000, what: 'the contained command', rerun: 'contained-command' })
/// ```
fn a_bound() -> Bound {
    return Bound {
        limit: std::time::Duration::from_secs(20),
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// What:
/// `fn a_command_that_prints_the_launchers_words_runs_once()` is the control of the mark itself:
/// a command started in a scope that prints this call's own launcher refusal as a whole line,
/// appends a mark for every run of itself,
/// and exits 1 runs exactly once,
/// its own exit status and words are the run's answer,
/// and one line says the words came from the command.
/// Why:
/// This is the defect:
/// the launcher and the command share one standard error,
/// so a command that prints the launcher's words is,
/// in the text alone,
/// a launcher that was refused,
/// and the run then starts the command a second time in a process group.
/// The double would run a build,
/// a test or a release twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a command that prints the launcher's words runs once', () => { ... })
/// ```
#[test]
fn a_command_that_prints_the_launchers_words_runs_once() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let bound: Bound = a_bound();
    let directory = scratch();
    let marks: PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `sentence` is the launcher's own refusal over the assignment this call's launcher is given: the words the
    //           reading in `bounded_run_deadline_refusal` takes for this call's refusal, built by the function that builds them
    //           for the launcher.
    // Why:      A control stages what the producer writes, and this is that producer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = theWordsOfALauncherThatKnowsNoAssignment(runtimeMaxProperty(bound.scopeRuntimeMax()))
    // ```
    let sentence: String = the_words_of_a_launcher_that_knows_no_assignment(&runtime_max_property(
        bound.scope_runtime_max(),
    ));
    // What:     `script` prints that sentence on standard error, appends one line to the marks file, and exits 1, so every run
    //           of the command leaves one mark and the run's status is the command's own.
    // Why:      The marks are the only count of how often the command ran, and the failure is what makes the run's answer a
    //           failure today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\n' '${sentence}' >&2; printf 'ran\n' >> '${marks}'; exit 1`
    // ```
    let script: String = format!(
        "printf '%s\\n' '{sentence}' >&2\nprintf 'ran\\n' >> '{marks}'\nexit 1\n",
        marks = marks.display()
    );
    let _ = take_trace_for_test();
    let run = output_within(Command::new("sh").args(["-c", &script]), None, &bound);
    let trace: Vec<String> = take_trace_for_test();
    forget_the_deadline_refusal();
    let ran = run.unwrap_or_else(|error| {
        panic!("a command that printed the launcher's words failed the run: {error}");
    });
    let count: usize = std::fs::read_to_string(&marks)
        .map(|text| {
            return text.lines().count();
        })
        .unwrap_or(0);
    assert_eq!(
        count, 1,
        "the command ran {count} times where its own words were taken for the launcher's: {trace:?}"
    );
    assert_eq!(
        ran.status.code(),
        Some(1),
        "the run did not end with the command's own exit status: {ran:?}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(&sentence),
        "the run's answer is not the output the command wrote: {ran:?}"
    );
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("start not run again ");
        })
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the run gave {} lines about a start it did not repeat where it should give one: {said:?}",
        said.len()
    );
    assert!(
        said[0].contains(&sentence)
            && said[0].contains("the command itself printed")
            && !said[0].contains("this host refused it"),
        "the notice blames the host for the command's own words or omits them: {}",
        said[0]
    );
    assert!(
        said[0].contains("ran") && said[0].contains("once"),
        "the line does not say that the command ran once: {}",
        said[0]
    );
}

/// What:
/// `fn a_launcher_that_leaves_the_channel_open(directory, log, holder) -> PathBuf` writes the stand-in for `systemd-run` this file's
/// third control runs with:
/// it notes that it was started,
/// starts a process that inherits the mark's channel and outlives it,
/// with the launcher's own streams closed in it so the run's output still ends,
/// writes that process's number to `holder`,
/// answers the manager's own refusal of the deadline's property,
/// and exits 1 without becoming the program.
/// Why:
/// That is a start whose mark cannot be told:
/// the launcher ended,
/// the command never ran,
/// and the channel is still open,
/// so the reading waits its grace and answers that it cannot tell.
/// The background process is the only way to hold a descriptor this process does not hold itself,
/// and it is what a real launcher's own helper could do.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLauncherThatLeavesTheChannelOpen(dir: string, log: string, holder: string): string
/// ```
fn a_launcher_that_leaves_the_channel_open(
    directory: &std::path::Path,
    log: &std::path::Path,
    holder: &std::path::Path,
) -> PathBuf {
    let program: PathBuf = directory.join("systemd-run-that-keeps-the-channel");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\n( exec 0<&- 1>/dev/null 2>&-; sleep 30 ) &\nprintf '%s\\n' \"$!\" > '{holder}'\nprintf '%s\\n' 'Failed to start transient scope unit: {refusal}' >&2\nexit 1\n",
        log = log.display(),
        holder = holder.display(),
        refusal = crate::bounded_run_deadline_refusal::REFUSED_BY_THE_MANAGER
    );
    std::fs::write(&program, text).expect("write the stand-in launcher");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make the stand-in launcher executable");
    return program;
}

/// What:
/// `fn end_the_process_that_kept_the_channel(holder: &Path)` kills the background process whose number the stand-in wrote.
/// Why:
/// A control may not leave a process behind,
/// and the process it left is the one the answer of this control depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheProcessThatKeptTheChannel(holder: string): void
/// ```
fn end_the_process_that_kept_the_channel(holder: &std::path::Path) {
    let Ok(text) = std::fs::read_to_string(holder) else {
        return;
    };
    let Ok(number) = text.trim().parse::<i32>() else {
        return;
    };
    let Some(process) = rustix::process::Pid::from_raw(number) else {
        return;
    };
    let _ = rustix::process::kill_process(process, rustix::process::Signal::KILL);
}

/// What:
/// `fn a_start_whose_mark_cannot_be_read_runs_once_and_says_so()` is the control of the third answer:
/// a start that answers the manager's refusal while its channel stays open leaves the command unrun,
/// gives back the launcher's own failure,
/// and prints one line saying that whether the command ran cannot be told.
/// Why:
/// The command may have run in that start,
/// so a second run could run it twice;
/// the first start's status is what a person sees,
/// and the line is what tells them the words were not this tool's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start whose mark cannot be read runs once and says so', () => { ... })
/// ```
#[test]
fn a_start_whose_mark_cannot_be_read_runs_once_and_says_so() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let bound: Bound = a_bound();
    let directory = scratch();
    let log: PathBuf = directory.path().join("launcher-calls");
    let holder: PathBuf = directory.path().join("the-process-that-kept-the-channel");
    let program: PathBuf = a_launcher_that_leaves_the_channel_open(directory.path(), &log, &holder);
    let settings: crate::control_group::RouteSettings = crate::control_group::RouteSettings {
        systemd_run: program.display().to_string(),
        ..crate::control_group::RouteSettings::default()
    };
    crate::bounded_run::use_route_settings_for_test(Some(settings));
    let _ = take_trace_for_test();
    let run = output_within(
        Command::new("sh").args(["-c", "printf 'ran\\n'"]),
        None,
        &bound,
    );
    let trace: Vec<String> = take_trace_for_test();
    crate::bounded_run::use_route_settings_for_test(None);
    forget_the_deadline_refusal();
    end_the_process_that_kept_the_channel(&holder);
    let answered = run.unwrap_or_else(|error| {
        panic!("a start that cannot be told failed the run instead of ending it: {error}");
    });
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("start not run again ");
        })
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the run gave {} lines about a start it did not repeat where it should give one: {said:?}",
        said.len()
    );
    assert!(
        said[0].contains("cannot be told"),
        "the line does not say that the start cannot be told: {}",
        said[0]
    );
    assert!(
        said[0].contains(crate::bounded_run_deadline_refusal::REFUSED_BY_THE_MANAGER)
            && said[0].contains("cannot tell who printed")
            && !said[0].contains("this host refused it"),
        "the notice attributes a line whose source is unknown or omits it: {}",
        said[0]
    );
    assert!(
        said[0].contains("contained-command"),
        "the line does not name the command to run again: {}",
        said[0]
    );
    assert!(
        answered.stdout.is_empty(),
        "the command ran in a start that could not be told: {answered:?}"
    );
    assert_eq!(
        answered.status.code(),
        Some(1),
        "the run did not end with the first start's own status: {answered:?}"
    );
    assert!(
        String::from_utf8_lossy(&answered.stderr)
            .contains(crate::bounded_run_deadline_refusal::REFUSED_BY_THE_MANAGER),
        "the run's answer is not what the launcher said: {answered:?}"
    );
    let calls: String = std::fs::read_to_string(&log).expect("the launcher's log");
    assert_eq!(
        calls.lines().count(),
        1,
        "a start that cannot be told was started again: {calls:?}"
    );
}

/// What:
/// `fn the_command_does_not_hold_the_mark_channel()` is the control of what makes the mark unimitable:
/// the command of a scope start lists the descriptors it holds,
/// and the only pipes among them are the two streams a run gives every command.
/// Why:
/// A mark is evidence only while the command cannot write it,
/// so the marker closes the descriptor before it becomes the command;
/// a descriptor left open would hand the command the channel the tool reads its evidence from,
/// and a command that read the byte off it first would leave the run reading a channel that ended with no byte,
/// which is a start shown not to have run a command that did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command does not hold the mark channel', () => { ... })
/// ```
#[test]
fn the_command_does_not_hold_the_mark_channel() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    // What:     `inherited_pipes` is every pipe target (`pipe:[inode]`) already open on descriptors above standard error
    //           in this test process before `output_within` creates the mark channel.
    // Why:      A parent harness (such as an IDE or Electron runner) may leave non-CLOEXEC pipes open across its children;
    //           the mark channel is a fresh pipe created inside `output_within` with a distinct kernel inode, so excluding
    //           pre-existing caller pipes keeps a leaked mark channel a failure without false failures on the caller's own pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inheritedPipes = new Set(readdirSync('/proc/self/fd').filter((n) => Number(n) > 2).map(readlink).filter((t) => t.startsWith('pipe:[')))
    // ```
    let inherited_pipes: std::collections::BTreeSet<String> = std::fs::read_dir("/proc/self/fd")
        .expect("procfs lists this test process's own descriptors")
        .filter_map(|raw_entry| {
            let entry: std::fs::DirEntry = raw_entry.ok()?;
            let number: i32 = entry.file_name().to_str()?.parse().ok()?;
            if number <= 2 {
                return None;
            }
            let target: String = std::fs::read_link(entry.path())
                .ok()?
                .to_string_lossy()
                .into_owned();
            if target.starts_with("pipe:[") {
                return Some(target);
            }
            return None;
        })
        .collect();
    // What:     `script` lists the descriptors of the program that runs it, on the run's own standard output.
    // Why:      The listing is read back from the run's output, so the command's standard output stays the pipe a run gives it and
    //           the count below is about the run's descriptors and not about a file the script opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = 'ls -l /proc/self/fd'
    // ```
    let script: &str = "ls -l /proc/self/fd";
    let ran = output_within(Command::new("sh").args(["-c", script]), None, &a_bound())
        .expect("the command of a scope start runs");
    assert!(
        ran.status.success(),
        "the command of a scope start failed: {ran:?}"
    );
    // What:     `text` is that listing, as the run's standard output.
    // Why:      It is the command's own report of the descriptors it held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = ran.stdout.toString()
    // ```
    let text: String = String::from_utf8_lossy(&ran.stdout).into_owned();
    // What:     `pipes` holds the command's descriptors that are newly introduced pipes: its standard output and its standard
    //           error, since its standard input is the null device and caller-inherited pipes are excluded by inode.
    // Why:      The mark's channel is a fresh pipe too, so one more pipe is one more channel the command could read the mark off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pipes = text.split('\n').filter((line) => { const target = line.split(' -> ')[1]; return target?.startsWith('pipe:[') && !inheritedPipes.has(target); })
    // ```
    let pipes: Vec<&str> = text
        .lines()
        .filter(|line| {
            let Some(target) = line.split(" -> ").nth(1) else {
                return false;
            };
            return target.starts_with("pipe:[") && !inherited_pipes.contains(target);
        })
        .collect();
    assert_eq!(
        pipes.len(),
        // The two stream pipes the run gives every command.
        2,
        "the command holds a pipe that is not one of its streams or an inherited caller pipe: {text}"
    );
}

/// What:
/// `fn the_number_the_mark_takes_is_one_this_process_does_not_hold()` is the control of how the mark's number is chosen:
/// with the two ends of the range already held by this process,
/// the channel it makes is given a number of the range that is neither of them,
/// and the marker's line names that number.
/// Why:
/// The number was 9 alone,
/// and a caller that holds 9 left the start with no mark at all (issue 6879).
/// What must hold instead is that the number comes from the numbers this process does not hold,
/// and that the line names the number the run itself took,
/// since a line naming any other number writes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the number the mark takes is one this process does not hold', () => {
///   const held = [3, 9].map((n) => holdDescriptor(holder, n))
///   const [mark, writing] = aChannel(cancel)
///   expect(writing.fd).toBeGreaterThan(3)
///   expect(writing.fd).toBeLessThan(9)
///   expect(theMarkerScript(writing.fd)).toContain(`1>&${writing.fd}`)
/// })
/// ```
#[test]
fn the_number_the_mark_takes_is_one_this_process_does_not_hold() {
    // What:     `is_the_child()` asks whether this run is the second one, which began with nothing at the numbers a mark may be
    //           given; `a_bound().limit * 3` is three times the bound of one run of this file.
    // Why:      The control takes the two ends of the range below and leaves the rest free, so the first run only starts the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTheChild()) { runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven(aBound().limit * 3); return }
    // ```
    if !is_the_child() {
        run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(
            a_bound().limit * 3,
        );
        return;
    }
    // What:     `lowest` and `highest` are the two ends of the range a mark may be given, taken from the crate's own constants.
    // Why:      The control holds those two numbers, so it must name them the way the run names them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowest = THE_MARKERS_LOWEST_DESCRIPTOR_NUMBER
    // const highest = THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER
    // ```
    let lowest: i32 = super::THE_MARKERS_LOWEST_DESCRIPTOR_NUMBER;
    let highest: i32 = super::THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER;
    // What:     `holder` is the descriptor every held number is taken from, above the range a mark may be given.
    // Why:      The source of the held numbers must not itself sit in the range, or holding the lowest would take the number the
    //           control is trying to leave free.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = aHolderAboveTheNumbersAShellMayName()
    // ```
    let holder: std::os::fd::OwnedFd =
        crate::cgroup_test_support::a_holder_above_the_numbers_a_shell_may_name();
    // What:     `held_lowest` and `held_highest` are the two ends of the range, held for as long as this control lives.
    // Why:      A run that still answered a number of the range has to answer one neither of these, which is what this control
    //           reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldLowest = holdDescriptor(holder, lowest)
    // const heldHighest = holdDescriptor(holder, highest)
    // ```
    let _held_lowest: std::os::fd::OwnedFd =
        crate::cgroup_test_support::hold_descriptor(&holder, lowest);
    let _held_highest: std::os::fd::OwnedFd =
        crate::cgroup_test_support::hold_descriptor(&holder, highest);
    // What:     `(mark, made)` is the pair the run makes: the reading end with its worker, and the write end at the number the line
    //           names.
    // Why:      The control asks the code that chooses the number, never a number typed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, made] = aChannel(cancel)
    // ```
    let (mark, made) = super::a_channel(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(
        false,
    )));
    // What:     `writing` is the write end, or a failure of the control where no channel was made.
    // Why:      Two numbers of seven held leaves five free, so this host always has one for the mark, and a control that got none
    //           would be asserting about a state it never made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writing = made ?? (() => { throw new Error('no channel') })()
    // ```
    let writing: std::os::fd::OwnedFd = made.unwrap_or_else(|| {
        panic!("the run made no channel where five numbers of the range are free");
    });
    // What:     `number` is the number the kernel gave the write end.
    // Why:      It is compared with the two held ends and read by the line the control builds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = writing.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&writing);
    assert!(
        number > lowest && number < highest,
        "the mark was given descriptor {number}, which is one this process holds ({lowest} and {highest} are held), so the number is not one taken from the free ones"
    );
    // What:     `line` is the marker's own line for that number.
    // Why:      The line is what the shell reads, so it has to name the number the run chose in both halves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(number)
    // ```
    let line: String = super::the_marker_script(number);
    assert!(
        line.contains(&format!("1>&{number}")) && line.contains(&format!("{number}>&-")),
        "the marker's line does not name the number the mark was given ({number}): {line}"
    );
    // What:     the statement ends the channel's write end, and the one after it ends the reading end with its worker.
    // Why:      Nothing wrote a byte on this channel, and a control may not leave a worker reading a pipe it opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writing.close()
    // mark.channel?.close()
    // ```
    drop(writing);
    drop(mark);
}

/// What:
/// `fn run_this_test_again_holding_the_callers_descriptors(the_marks_number)` starts this test a second time,
/// in a child process that holds a file of its own content at every number of the range below `the_marks_number`
/// and nothing at `the_marks_number`.
/// Why:
/// The control must hand the command these numbers,
/// and the program that started the tests may already have left a descriptor open at any of them,
/// inherited by this process.
/// A request for "this number or the next free one" then answers another number,
/// and a descriptor left at the mark's own number leaves the run without a mark and reaches the command.
/// So a shell sets the whole range up before the child test program begins:
/// its redirection replaces whatever was open at a number,
/// and `>&-` closes one.
/// Nothing of this process's own table changes,
/// so this does not depend on nextest giving each test a process of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runThisTestAgainHoldingTheCallersDescriptors(theMarksNumber: number): void {
///   const handed = theNumbersAMarkMayBeGiven().filter((n) => n !== theMarksNumber)
///   const files = handed.map((n) => writeFile(join(dir, `number-${n}`), `number-${n}\n`))
///   theSameTestInAChildStartedThrough(['sh', '-c', redirectThenExec, 'sh', ...files])
/// }
/// ```
fn run_this_test_again_holding_the_callers_descriptors(the_marks_number: i32) {
    // What:     `directory` is a folder removed when this function returns.
    // Why:      The files the child's descriptors read live in it, and the child has ended by then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = scratch()
    // ```
    let directory: tempfile::TempDir = scratch();
    // What:     `redirections` is the text of the shell's `exec` line, built one number at a time.  `String` is owned, growable
    //           text, where its sibling `&str` is a borrowed view that cannot grow.
    // Why:      The line is made from the range, so it names no number of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let redirections = ''
    // ```
    let mut redirections: String = String::new();
    // What:     `files` is the path of each file, in the order the shell line refers to them.  `Vec<T>` is a growable list, where
    //           its siblings are the fixed array `[T; N]` and the borrowed view `&[T]`.
    // Why:      A path goes to the shell as an argument and is never quoted into the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = []
    // ```
    let mut files: Vec<std::ffi::OsString> = Vec::new();
    for number in crate::cgroup_test_support::the_numbers_a_mark_may_be_given() {
        if number == the_marks_number {
            continue;
        }
        // What:     `path` is the file descriptor `number` reads.  `PathBuf` owns its path, where `&Path` borrows one.
        // Why:      Each number answers a content of its own, so one handed descriptor put in place of another is seen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(directory, `number-${number}`)
        // ```
        let path: PathBuf = directory.path().join(format!("number-{number}"));
        std::fs::write(&path, format!("number-{number}\n"))
            .expect("the file a handed descriptor reads");
        files.push(path.into_os_string());
        // What:     `position` is which argument of the shell holds this path, counted from 1.
        // Why:      The redirection below names the file by that position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const position = files.length
        // ```
        let position: usize = files.len();
        // What:     this appends ` 3<"${1}"` and the like: open the file of argument 1 for reading at descriptor 3.  `{{` and
        //           `}}` write a literal brace, and `r#"..."#` is text in which a quote needs no escaping.
        // Why:      A redirection of `exec` stays for every program the shell becomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // redirections += ` ${number}<"$\{${position}}"`
        // ```
        redirections.push_str(&format!(r#" {number}<"${{{position}}}""#));
    }
    // What:     `script` opens every handed number, closes the mark's number, drops the file arguments and becomes the program
    //           the remaining arguments name.
    // Why:      The child test program then starts with exactly this state from 3 to 9.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `exec${redirections} ${theMarksNumber}>&-; shift ${files.length}; exec "$@"`
    // ```
    let script: String = format!(
        r#"exec{redirections} {the_marks_number}>&-; shift {count}; exec "$@""#,
        count = files.len()
    );
    // What:     `through` is the program and arguments that go before the test program's own: the shell, its script, the name
    //           it calls itself, then the files.  `OsString` is a path or argument as the system holds it, where `String` must
    //           be valid UTF-8; `.into()` converts to it.
    // Why:      A scratch path is handed on byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const through = ['sh', '-c', script, 'sh', ...files]
    // ```
    let mut through: Vec<std::ffi::OsString> =
        vec!["sh".into(), "-c".into(), script.into(), "sh".into()];
    through.append(&mut files);
    // What:     `a_bound().limit * 3` is three times the bound of one run of this file.
    // Why:      The child makes one such run and starts a test program around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theSameTestInAChildStartedThrough(through, aBound().limit * 3, {})
    // ```
    the_same_test_in_a_child_started_through(&through, a_bound().limit * 3, &[]);
}

/// What:
/// `fn a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks()` is the control of what a scope start changes
/// about the command's own descriptors:
/// the caller hands the command every number but one of the range the mark may be given,
/// and inside the command every one of them is open and reads its own content,
/// while the one left — the number the mark takes — is closed.
/// The caller is a second run of this test,
/// whose numbers a shell set up
/// (`run_this_test_again_holding_the_callers_descriptors`).
/// Why:
/// The mark is written on a descriptor this tool made,
/// and the one thing a mend of that descriptor may not do is disturb the descriptors the caller handed down:
/// closing one,
/// replacing it,
/// or leaving the mark's channel open into the command would each make a program behave differently
/// under this tool than without it.
/// The mark's own number is read here as closed,
/// which is the other half:
/// a command holding the channel could write the byte that is the evidence of its own start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a command holds every descriptor the caller handed it and not the marks', () => {
///   if (!isTheChild()) return runThisTestAgainHoldingTheCallersDescriptors(theMarksNumber)
///   const run = outputWithin(sh(['-c', reportScript]))
///   expect(readReport()).toEqual({ 3: 'number-3', ..., 8: 'number-8', 9: 'closed' })
/// })
/// ```
#[test]
fn a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    // What:     `the_marks_number` is the highest number of the range, which is the one the run takes when every other is held.
    // Why:      The control hands every number below it, so the free number is the top one and the assertion about the mark's own
    //           number has a number to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theMarksNumber = THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER
    // ```
    let the_marks_number: i32 = super::THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER;
    // What:     `is_the_child()` asks whether this run is the second one, started with the caller's descriptors in place.
    // Why:      The first run only sets that state up; everything below is the control itself, run in the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTheChild()) { runThisTestAgainHoldingTheCallersDescriptors(theMarksNumber); return }
    // ```
    if !is_the_child() {
        run_this_test_again_holding_the_callers_descriptors(the_marks_number);
        return;
    }
    let directory: tempfile::TempDir = scratch();
    // What:     `report` is the file the command writes what it read to, which the control reads after the run.
    // Why:      The command's own words are read from a file, so a stream the run also reads cannot mix with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = join(dir, 'what-the-command-read')
    // ```
    let report: PathBuf = directory.path().join("what-the-command-read");
    // What:     `body` is one block of shell per number of the range: it says whether the number is open, and what it reads when it
    //           is.
    // Why:      `true <&<number>` performs the redirection and nothing else, so it says whether the number is open at all, and the
    //           `read` after it says which file answers there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = theNumbersAMarkMayBeGiven().map((n) => `if true <&${n}; then if read -r line <&${n}; then printf '${n}=%s\\n' "$line"; else printf '${n}=open-without-a-line\\n'; fi; else printf '${n}=closed\\n'; fi`).join('\n')
    // ```
    let mut body: String = String::new();
    for number in crate::cgroup_test_support::the_numbers_a_mark_may_be_given() {
        body.push_str(&format!(
            "if true <&{number} 2>/dev/null\nthen\n  if read -r line <&{number} 2>/dev/null\n  then\n    printf '{number}=%s\\n' \"$line\"\n  else\n    printf '{number}=open-without-a-line\\n'\n  fi\nelse\n  printf '{number}=closed\\n'\nfi\n"
        ));
    }
    // What:     `script` is that body run as one block whose output goes to the report file.
    // Why:      One redirection around the whole block keeps every line together and leaves the shell's own work outside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `{\n${body}\n} > '${report}'`
    // ```
    let script: String = format!("{{\n{body}}} > '{report}'\n", report = report.display());
    let ran = output_within(Command::new("sh").args(["-c", &script]), None, &a_bound())
        .expect("the command of a scope start runs");
    assert!(
        ran.status.success(),
        "the command of a scope start failed: {ran:?}"
    );
    // What:     `text` is what the command read at each number of the range, one line per number.
    // Why:      It is compared below with what the caller handed down, number by number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(report, 'utf8')
    // ```
    let text: String =
        std::fs::read_to_string(&report).expect("the file the command wrote what it read to");
    // What:     `read_at` is that text as number and value, in the order the command wrote it.
    // Why:      The comparison below is about a number and a value, so the two are split once and not searched for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readAt = new Map(text.trim().split('\n').map((one) => { const [n, v] = one.split('='); return [Number(n), v] }))
    // ```
    let read_at: Vec<(i32, String)> = text
        .lines()
        .filter_map(|one| {
            return one.split_once('=').and_then(|(number, value)| {
                return number.parse::<i32>().ok().map(|parsed| {
                    return (parsed, value.to_string());
                });
            });
        })
        .collect();
    assert_eq!(
        read_at.len(),
        crate::cgroup_test_support::the_numbers_a_mark_may_be_given().count(),
        "the command did not report one line for every number of the range: {text}"
    );
    for (number, value) in &read_at {
        // What:     `expected` is what the command must read at that number: its own content where the caller handed it, and closed
        //           where the mark took it.
        // Why:      The two halves of the claim are one comparison per number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = number === theMarksNumber ? 'closed' : `number-${number}`
        // ```
        let expected: String = if *number == the_marks_number {
            "closed".to_string()
        } else {
            format!("number-{number}")
        };
        assert_eq!(
            value, &expected,
            "the command read {value:?} at descriptor {number}, where it must read {expected:?}: the caller handed every number of the range but {the_marks_number}, and the mark's own number must be closed before the command starts: {text}"
        );
    }
}

/// What:
/// `fn a_real_dash() -> Option<PathBuf>` is the `dash` on this host,
/// or `None` where it has none.
/// Why:
/// The mark's line is written for `/bin/sh`,
/// and on Debian and Ubuntu that shell is dash;
/// a control that ran it under bash alone would have passed while every bounded call on those hosts failed
/// (issue 6849).
/// This is a stand-in for nothing:
/// it is the shell's own file,
/// chosen only so a host that has dash runs the control and a host without it says why it did not.
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRealDash(): string | undefined   // the first of the paths below that exists
/// ```
fn a_real_dash() -> Option<PathBuf> {
    // What:     `candidates` holds the two places a Debian or Ubuntu install keeps dash, and the name the `PATH` search uses.
    // Why:      Reading the file's own place is exact, and the name keeps a control working on a host that moved it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = ['/bin/dash', '/usr/bin/dash']
    // ```
    let candidates: [&str; 2] = ["/bin/dash", "/usr/bin/dash"];
    for candidate in candidates {
        let path: PathBuf = PathBuf::from(candidate);
        if path.is_file() {
            // What:     `Some(path)` is the present variant of `Option`, so the caller gets the file it found.
            // Why:      The first hit is the shell this host's installs use, and there is nothing to search further for.
            // In TS you'd write (pseudocode):
            // ```ts
            // return path
            // ```
            return Some(path);
        }
    }
    return None;
}

/// What:
/// `fn the_line_runs_under_dash_and_writes_the_byte()` is the control that needs the shell dash itself:
/// the marker's own line is taken from `the_marker_script` as the run builds it,
/// handed to a real `dash` with a pipe on the number the mark is given,
/// and the control fails unless the byte arrives,
/// the command runs,
/// and the command holds no descriptor for that pipe.
/// Why:
/// The defect of issue 6849 is dash's grammar and nothing else:
/// `printf x 1>&200` is a redirection to a descriptor above 9,
/// dash answers `Bad fd number` and exits 2 before the byte is written,
/// and every bounded call of this tool therefore failed before its program started on Debian and Ubuntu.
/// A control that ran the line under bash would not have met it,
/// so this one runs the shell that refuses it.
/// Where this host has no dash the control ends with the package's own `not run` line,
/// which names it and says why,
/// and the `test` task leaves it out of its totals by name.
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the marker line runs under a real dash', () => {
///   const [mark, writing] = aChannel(cancel)
///   const target = readlinkSync(`/proc/self/fd/${writing.fd}`)
///   assert(listAfter('exec "$@"').stdout.includes(target))
///   const child = listAfter(theMarkerScript(writing.fd))
///   assert(!child.stdout.includes(target))
///   assert(child.status === 0); assert(mark.theVerdict() === 'ran')
/// })
/// ```
#[test]
fn the_line_runs_under_dash_and_writes_the_byte() {
    let Some(dash) = a_real_dash() else {
        // What:     `test` is the name the runner gave this thread, which is the name a reader of a failing run sees.
        // Why:      The note below names the control, and a line that named no test would be read as a note about the suite.
        // In TS you'd write (pseudocode):
        // ```ts
        // const test = expect.getState().currentTestName
        // ```
        let test: String = std::thread::current()
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| {
                return "<a test the runner did not name>".to_string();
            });
        // What:     `eprintln!` writes one line to standard error and the test ends without an assertion.
        // Why:      This control is not a pass where it did not run: it says so, and this host's own `/bin/sh` is not dash, so no
        // shell here refuses the line whatever it names.
        // It fails here rather than passing quietly,
        // which is what a reader of a green run must not be told.
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`the line was not run under dash [${test}]: ...`)
        // ```
        eprintln!(
            "{}{test}]: this host has no dash (`/bin/dash` and `/usr/bin/dash` are both absent), so the shell whose grammar the mark's line has to satisfy was not run here; `/bin/sh` on this host is `{}`, and the control that needs no dash still holds the line to a number a POSIX shell may name",
            crate::cgroup_test_support::NOT_RUN_PREFIX,
            std::fs::read_link("/bin/sh")
                .map(|target| return target.display().to_string())
                .unwrap_or_else(|_| return "<a shell whose link could not be read>".to_string())
        );
        return;
    };
    // What:     `is_the_child()` asks whether this run is the second one, which began with nothing at the numbers a mark may be
    //           given; `a_bound().limit * 3` is three times the bound of one run of this file.
    // Why:      `a_channel` below takes one of those numbers in this process, and finds none where the program that started the
    //           tests left every one of them open, so the first run only starts the second.  It stands below the skip for a host
    //           without dash, whose line the outer run has to print itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTheChild()) { runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven(aBound().limit * 3); return }
    // ```
    if !is_the_child() {
        run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(
            a_bound().limit * 3,
        );
        return;
    }
    // What:     `cancel` is the flag the channel's worker looks at, and this test never asks it to stop early.
    // Why:      `a_channel` is the run's own maker of the mark, so the control takes the descriptor number the run takes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = { aborted: false }
    // ```
    let cancel: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // What:     `(mark, writing)` is the run's own pair: the reading end with its worker, and the write end at the number the
    // marker's line names.
    // Why:      A control of the line must take the number from the code that chooses it, never from a number typed here.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, writing] = aChannel(cancel)
    // ```
    let (mark, made) = super::a_channel(std::sync::Arc::clone(&cancel));
    let Some(writing) = made else {
        panic!(
            "the run could not make the mark's channel on this host, so the line cannot be handed the descriptor it names"
        );
    };
    // What:     `number` is the descriptor's number, which the marker's line names as text.
    // Why:      The control asserts two things about it: that the line names it, and that the command holds none at it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = writing.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&writing);
    // What:     `line` is the marker's own line as the run builds it for that number.
    // Why:      The control must run the text the tool runs, not a copy of it (TAE).
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(number)
    // ```
    let line: String = super::the_marker_script(number);
    // What:     `calls` opens the descriptor for the shell: the run clears close-on-exec in the child between fork and exec, and
    // this control has no fork of its own to clear it in.
    // Why:      Without the flag cleared the shell would start with the descriptor gone, the write would fail, and the control
    // would fail for a reason that is the control's and not the line's.
    // In TS you'd write (pseudocode):
    // ```ts
    // clearCloseOnExec(writing)
    // ```
    let cleared: Result<(), rustix::io::Errno> =
        rustix::io::fcntl_setfd(&writing, rustix::io::FdFlags::empty());
    cleared.expect("the mark's descriptor can be handed to the shell");
    // What:     The symlink target names this pipe wherever a command holds it.
    // Why:      When the mark closes descriptor 3, ls can reuse 3 for /proc/self/fd itself on Ubuntu.
    //           Check that the same listing detects the deliberately inherited pipe before checking its absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = readlinkSync(`/proc/self/fd/${number}`)
    // const listAfter = (script) => spawnSync(dash, ['-c', script, 'sh', 'ls', '-l', '/proc/self/fd'])
    // assert(listAfter('exec "$@"').stdout.includes(target))
    // const ended = listAfter(line)
    // ```
    let pipe = std::fs::read_link(format!("/proc/self/fd/{number}"))
        .expect("read the mark pipe's identity before handing it to dash");
    let target: String = format!(" -> {}", pipe.display());
    let list_after = |script: &str| -> std::process::Output {
        return Command::new(&dash)
            .args(["-c", script, "sh", "ls", "-l", "/proc/self/fd"])
            .env("QUOTING_STYLE", "literal")
            .output()
            .expect("run the descriptor listing through dash");
    };
    let inherited = list_after(r#"exec "$@""#);
    assert!(
        inherited.status.success() && String::from_utf8_lossy(&inherited.stdout).contains(&target),
        "the listing missed the deliberately inherited mark pipe {target}: {inherited:?}"
    );
    let ended = list_after(&line);
    // What:     `drop(writing)` closes this process's own copy of the write end.
    // Why:      The channel ends only when every process that could write it is gone, and this process is one of them.
    // In TS you'd write (pseudocode):
    // ```ts
    // writing.close()
    // ```
    drop(writing);
    // What:     `verdict` is the run's own reading of the channel.
    // Why:      A control may not count bytes by hand where the run has a reading of them: the verdict is what decides whether a
    // command is started a second time.
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = mark.theVerdict()
    // ```
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        ended.status.code(),
        Some(0),
        "the marker's line `{line}` did not end with status 0 under {}: {}",
        dash.display(),
        String::from_utf8_lossy(&ended.stderr)
    );
    assert_eq!(
        verdict,
        super::StartVerdict::Ran,
        "the mark's line `{line}` wrote no byte under {}: {}",
        dash.display(),
        String::from_utf8_lossy(&ended.stderr)
    );
    let text = String::from_utf8_lossy(&ended.stdout);
    assert!(
        text.contains(" -> "),
        "the marker's command did not list any descriptors: {ended:?}"
    );
    assert!(
        !text.contains(&target),
        "the command still holds the mark pipe {target} after closing descriptor {number}: {text}"
    );
}

/// What:
/// `fn every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name()` is the control that needs no dash:
/// it reads the marker's line as text,
/// takes every descriptor number the line writes to or closes,
/// and fails when one of them is above 9,
/// and then builds the line for every number the run may give the mark and holds each to the same grammar.
/// Why:
/// dash refuses a redirection to a descriptor above 9,
/// and its refusal is a syntax error at parse time:
/// the line never runs,
/// the byte is never written,
/// and every bounded call on a host whose `/bin/sh` is dash fails before its program starts (issue 6849).
/// This control holds the line to that grammar on every host,
/// so the refusal cannot come back unseen on a host where only bash was run.
/// The numbers are read from the line itself,
/// which is the text the launcher is given,
/// and not from the constant:
/// a line that named a number of its own would still be caught.
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every descriptor the marker line names is one a POSIX shell may name', () => {
///   const line = theMarkerScript(THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER)
///   const named = [...line.matchAll(/(?:1>&|<n>&-)/g)]
///   assert(named.every((n) => n <= 9))
/// })
/// ```
#[test]
fn every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name() {
    // What:     `line` is the marker's own line for the number the run gives the mark.
    // Why:      The control is about the text a `/bin/sh` is handed, so it reads the text and nothing else.
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER)
    // ```
    let line: String = super::the_marker_script(super::THE_MARKERS_HIGHEST_DESCRIPTOR_NUMBER);
    // What:     `written_to` is the number in the line's write redirection `1>&<number>`, and `closed` the two numbers of
    // `<number>&-`.
    // Why:      Those are the two places the line names a descriptor, and dash refuses both above 9.
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = [...line.matchAll(/1>&(\d+)/g), ...line.matchAll(/(\d+)>&-/g)]
    // ```
    let mut named: Vec<i32> = Vec::new();
    let mut rest: &str = line.as_str();
    // What:     `while let Some(at)` walks the line once for the write's number and then once for each close's number.
    // Why:      The line is short and fixed, and a walk of it keeps the numbers the control reads exactly the numbers the shell
    // reads.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const found of line.matchAll(/([0-9]+)>&-?/g)) named.push(Number(found[1]))
    // ```
    while let Some(at) = rest.find(">&") {
        let before: &str = &rest[..at];
        // What:     `digits` is the run of digits before `>&`, which is the descriptor the shell reads a number in.
        // Why:      `1>&200` names 200 by its digits before `>&`, and `exec 200>&-` names 200 the same way.
        // In TS you'd write (pseudocode):
        // ```ts
        // const digits = before.match(/([0-9]+)$/)?.[1]
        // ```
        let digits: String = before
            .chars()
            .rev()
            .take_while(|one| return one.is_ascii_digit())
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if !digits.is_empty() {
            let number: i32 = digits
                .parse::<i32>()
                .expect("a run of ASCII digits is a number");
            named.push(number);
        }
        rest = &rest[at + 2..];
    }
    assert!(
        !named.is_empty(),
        "the marker's line names no descriptor at all: {line}"
    );
    for number in &named {
        assert!(
            (0..=9).contains(number),
            "the marker's line names descriptor {number}, and a POSIX shell accepts a redirection only up to 9: dash answers `Syntax error: Bad fd number` and runs nothing (issue 6849): {line}"
        );
    }
    for number in crate::cgroup_test_support::the_numbers_a_mark_may_be_given() {
        // What:     the first assertion is that the number itself is one a shell's redirection may name.
        // Why:      The range the run chooses from is the claim: every number of it must be a single digit a shell reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(number >= 0 && number <= 9)
        // ```
        assert!(
            (0..=9).contains(&number),
            "the number the mark may be given is {number}, above the 9 a POSIX shell's redirection may name, so the line would be one dash refuses (issue 6849)"
        );
        // What:     `one` is the marker's line built for that number, which names it in the write and in the close.
        // Why:      A line that named another number would write the byte somewhere the run does not read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = theMarkerScript(number)
        // ```
        let one: String = super::the_marker_script(number);
        assert!(
            one.contains(&format!("1>&{number}")) && one.contains(&format!("exec {number}>&-")),
            "the marker's line does not name the number the mark may be given ({number}) in both halves: {one}"
        );
    }
}

/// What:
/// `fn a_start_without_a_channel_runs_the_command_once()` is the control of the first way a mark cannot be written:
/// a channel that cannot be given a number the marker's line names at all.
/// The test takes every number of the range the mark may be given in its own process,
/// so the run's own `a_channel` has no number of that range to put the mark on,
/// and then asks what the run does with a command whose start it can tell nothing about.
/// Why:
/// The range is low on purpose,
/// and a process that already holds all of it is the state the low numbers cost (issue 6879).
/// What must hold is that the command still runs,
/// once:
/// a start that cannot be marked loses the evidence and not the command,
/// and `Unknown` is the answer that never runs a command twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start without a channel runs the command once', () => {
///   const held = [3, 4, 5, 6, 7, 8, 9].map((n) => holdDescriptor(holder, n))
///   assert(aChannel(cancel)[1] === undefined)
///   assert(aChannel(cancel)[0].theVerdict() === 'unknown')
/// })
/// ```
#[test]
fn a_start_without_a_channel_runs_the_command_once() {
    // What:     `is_the_child()` asks whether this run is the second one, which began with nothing at the numbers a mark may be
    //           given; `a_bound().limit * 3` is three times the bound of one run of this file.
    // Why:      The control takes every one of those numbers below, so the first run only starts the second; the child makes one bounded
    //           run, and a test program starts around it.
    // Gotcha:   the delegated scope is asked about here and not in the child.  Asking starts a program, and the thread that reads
    //           what it wrote can still hold its pipe at a low number when the answer is in, so a number taken right after it
    //           may be held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTheChild()) { thisTestNeedsADelegatedScope(); runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven(aBound().limit * 3); return }
    // ```
    if !is_the_child() {
        crate::cgroup_test_support::this_test_needs_a_delegated_scope();
        run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(
            a_bound().limit * 3,
        );
        return;
    }
    let directory: tempfile::TempDir = scratch();
    // What:     `holder` is the descriptor every held number is taken from, above the range a mark may be given.
    // Why:      The state is this process's own table, and the source of the held numbers must not sit in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = aHolderAboveTheNumbersAShellMayName()
    // ```
    let holder: std::os::fd::OwnedFd =
        crate::cgroup_test_support::a_holder_above_the_numbers_a_shell_may_name();
    // What:     `held` is every number the mark may be given, held for as long as this control lives.
    // Why:      Keeping all of them open is the whole state under test: while this process holds them, the run's own request for a
    //           number of the range answers one above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = [3, 4, 5, 6, 7, 8, 9].map((n) => holdDescriptor(holder, n))
    // ```
    let _held: Vec<std::os::fd::OwnedFd> =
        crate::cgroup_test_support::the_numbers_a_mark_may_be_given()
            .map(|wanted| {
                return crate::cgroup_test_support::hold_descriptor(&holder, wanted);
            })
            .collect();
    // What:     `cancel` is the flag the channel's worker reads, and this control never asks it to stop early.
    // Why:      `a_channel` is the run's own maker of the mark, so the control asks the code the run asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = { aborted: false }
    // ```
    let cancel: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // What:     `(mark, writing)` is the pair the run makes: with descriptor 9 taken, the write end is not at the number the line
    //           names, so the run must answer no channel at all.
    // Why:      A mark at a number the line cannot name is a start whose launcher would fail under dash, which is the defect this
    //           round mends; no channel is the safe answer, and this is the control of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, writing] = aChannel(cancel)
    // ```
    let (mark, writing) = super::a_channel(std::sync::Arc::clone(&cancel));
    assert!(
        writing.is_none(),
        "the run gave the mark a descriptor where this process already holds every number of the range the line names, so the start is not one with no mark"
    );
    // What:     `verdict` is what the run can tell about a start that had no channel.
    // Why:      The answer must be the open question and not `DidNotRun`, because a verdict of `DidNotRun` is the one that lets a
    //           command be started a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = mark.theVerdict()
    // ```
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        verdict,
        super::StartVerdict::Unknown,
        "a start with no channel answered something other than the open question"
    );
    // What:     `marks` is the file the command appends one line to for every run of itself.
    // Why:      The count of lines is the only evidence of how often the command ran, and this control is about that count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marks = join(dir, 'every-run-of-the-command')
    // ```
    let marks: PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `script` is the command: it appends its line and exits 0.
    // Why:      Nothing about the command's own words is under test here, so it does one observable thing and succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf 'ran\\n' >> '${marks}'`
    // ```
    let script: String = format!("printf 'ran\\n' >> '{marks}'\n", marks = marks.display());
    let _ = take_trace_for_test();
    let run = output_within(Command::new("sh").args(["-c", &script]), None, &a_bound());
    let trace: Vec<String> = take_trace_for_test();
    let ran = run.unwrap_or_else(|error| {
        panic!("a start with no channel failed the run instead of ending it: {error}");
    });
    let count: usize = std::fs::read_to_string(&marks)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
    assert_eq!(
        count, 1,
        "the command ran {count} times where the start had no mark: the command must run once, and only a start shown not to have run it may run it again"
    );
    assert!(
        ran.status.success(),
        "the run did not end with the command's own status: {ran:?}"
    );
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| return event.starts_with("start not run again "))
        .collect();
    assert!(
        said.is_empty(),
        "the run gave {} lines about a start it did not repeat where nothing was refused: {said:?}",
        said.len()
    );
}

/// What:
/// `fn a_mark_whose_write_fails_ends_the_start_before_the_command_runs()` is the control of the second way a mark cannot be
/// written:
/// the marker's line runs,
/// and the write of its byte fails.
/// The test gives the line a number no descriptor of the child is at,
/// so `printf x 1>&<number>` fails,
/// and `|| exit 1` must end the start before the command's own first instruction.
/// Why:
/// This is the one case in which the answer is `DidNotRun` and not `Unknown`:
/// the marker program ran and refused,
/// so no process reached the command,
/// and the reading of a channel that ended without a byte is exactly that.
/// A line that ran the command after a failed write would leave a start whose mark is missing and whose command ran anyway,
/// which no reading could tell from a command that never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mark whose write fails ends the start before the command runs', () => {
///   const line = 'printf x 1>&200 || exit 1; exec 200>&-; exec "$@"'
///   spawn('/bin/sh', ['-c', line, 'sh', 'sh', '-c', 'printf ran > listing'])
///   assert(status === 1); assert(verdict === 'did-not-run'); assert(!exists(listing))
/// })
/// ```
#[test]
fn a_mark_whose_write_fails_ends_the_start_before_the_command_runs() {
    // What:     `is_the_child()` asks whether this run is the second one, which began with nothing at the numbers a mark may be
    //           given; `a_bound().limit * 3` is three times the bound of one run of this file.
    // Why:      `a_channel` below takes one of those numbers in this process, and finds none where the program that started the
    //           tests left every one of them open, so the first run only starts the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTheChild()) { runThisTestAgainWithNoDescriptorAtTheNumbersAMarkMayBeGiven(aBound().limit * 3); return }
    // ```
    if !is_the_child() {
        run_this_test_again_with_no_descriptor_at_the_numbers_a_mark_may_be_given(
            a_bound().limit * 3,
        );
        return;
    }
    let directory: tempfile::TempDir = scratch();
    // What:     `listing` is the file the command would write when it runs, and the absence of it is this control's other half.
    // Why:      A status alone does not show that the command did not run; the missing file does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = join(dir, 'the-command-ran')
    // ```
    let listing: PathBuf = directory.path().join("the-command-ran");
    let (mark, made) = super::a_channel(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(
        false,
    )));
    let Some(writing) = made else {
        panic!("the run could not make the mark's channel on this host");
    };
    // What:     `number` is the descriptor the line will name, taken from the run's own choice.
    // Why:      The control must fail the write on the number the tool really uses, or it would prove nothing about the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = writing.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&writing);
    // What:     `line` is the marker's own line for that number.
    // Why:      The text under test is the text the tool runs (TAE).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(number)
    // ```
    let line: String = super::the_marker_script(number);
    // What:     `drop(writing)` closes this process's only copy, and it is dropped before the shell starts, so no descriptor of the
    //           child is at that number.
    // Why:      That is the failed write: `printf x 1>&<number>` has nothing to write on, and `|| exit 1` is what must follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writing.close()
    // ```
    drop(writing);
    // What:     `what_the_command_does` writes the file this control looks for.
    // Why:      The command must not run, and a file it did write is the proof that it did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whatTheCommandDoes = `printf ran > '${listing}'`
    // ```
    let what_the_command_does: String =
        format!("printf ran > '{listing}'", listing = listing.display());
    let ended: std::process::Output = Command::new("/bin/sh")
        .args(["-c", &line, "sh", "sh", "-c", &what_the_command_does])
        .output()
        .expect("the marker's line can be started");
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        verdict,
        super::StartVerdict::DidNotRun,
        "a line that could not write its byte was not read as a start that did not run the command: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    assert!(
        !listing.exists(),
        "the command ran although the marker could not write its byte: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    assert_eq!(
        ended.status.code(),
        Some(1),
        "the line's own `|| exit 1` did not end the start with status 1: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
}
