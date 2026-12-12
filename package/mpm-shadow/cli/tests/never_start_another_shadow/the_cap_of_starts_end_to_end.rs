//! What:
//! The end-to-end controls of the count that caps a chain of shadow starts:
//! a marker at the cap left for the direct parent,
//! the same marker handed on through another process,
//! a marker one start below the cap,
//! where the real program runs,
//! a ring a program on `PATH` makes when it drops `MPM_SHADOW_NESTING`,
//! and the way out the cap's own line prints.
//! Why:
//! The rule itself is unit-tested as a function in `src/shadow_identity_tests.rs`,
//! and that file is one of the four copies the four crates share,
//! so it cannot see how this crate's shim asks the rule.
//! A shim that stopped only on the marker meant for itself,
//! or a start that wrote the count it did not inherit,
//! would leave every copy byte-identical and every unit test green.
//! This crate had no run that drove the cap at all:
//! its one ring ends on the nesting count first,
//! because four `mpm` starts are fewer than the eight the cap allows.
//! So each state is run here against the built shadow,
//! in a folder of its own,
//! with a `PATH` that holds the shadow and a stand-in for the real `mpm` and nothing else,
//! which means no run here reaches a real `mpm`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [marker, expected] of cases) {
//!   const folder = scratchFolder();       // a folder of its own per case
//!   const output = runBounded(commandFor(linkIn(folder), [shadowFolder(folder), realFolder(folder)], marker));
//!   expect(output).toMatchCase(expected);
//! }
//! ```

use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// Imports the exit status a stop at the cap ends with,
/// the cap on a chain of starts,
/// and the variable the count rides in.
use mpm_shadow::shadow_identity::{
    ARRIVAL_EXIT_CODE,
    MAX_ARRIVAL_HOPS,
};
/// Imports the exit status a start that did not happen ends with,
/// and the depth this crate's own count refuses from.
use mpm_shadow::{
    constants::EXEC_FAILED_EXIT_CODE,
    nesting::{
        MAX_NESTING,
        NESTING_ENV,
    },
};

/// Imports the fixtures and the bounded run every test of this binary shares.
use super::fixtures_and_bounded_runs::{
    ARRIVAL_VARIABLE,
    PASS_THROUGH_ARGUMENTS,
    SHADOW_EXECUTABLE,
    SHADOW_FILE,
    TOOL,
    birth_of,
    command_for,
    copy_program,
    expected_first_line,
    finished,
    link_as_tool,
    run_bounded,
    scratch,
    write_real_script,
};

/// What:
/// `const STARTER_ANOTHER_TOOL: &str = "monochromatic-cargo-shadow 0.1.5-alpha.29";` is the identity text a
/// marker carries for the shadow that wrote it:
/// the crate name,
/// a space,
/// and the version,
/// as `own_identity()` writes it (`src/shadow_identity/identity_text.rs`).
/// Why:
/// A marker the cap decides has to name a tool other than `mpm`,
/// or the same-name rule stops the start first and the run never reaches the count,
/// and the identity beside it has to be the shape a real release writes.
/// The version is a stand-in:
/// it only has to be one a release could carry,
/// and no claim about `cargo-shadow` rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTER_ANOTHER_TOOL = 'monochromatic-cargo-shadow 0.1.5-alpha.29';
/// ```
const STARTER_ANOTHER_TOOL: &str = "monochromatic-cargo-shadow 0.1.5-alpha.29";

/// What:
/// `const TOOL_OF_ANOTHER_SHADOW: &str = "cargo";` is the name the marker says,
/// the name the start before this one looked up.
/// Why:
/// The cap is reached only by a marker whose name differs from the name this shadow runs as,
/// so every marker below that has to reach the cap names another tool,
/// and `cargo` is one of the four this family shadows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_OF_ANOTHER_SHADOW = 'cargo';
/// ```
const TOOL_OF_ANOTHER_SHADOW: &str = "cargo";

/// What:
/// `const ENV_PROGRAM: &str = "/usr/bin/env";` is the program the cap's line tells a person to run,
/// with the variable unset (`env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the command>`).
/// Why:
/// The fixture's `PATH` holds only the folders it builds,
/// so `env` is named by its own path,
/// and this is the path this machine answers for it,
/// which `command -v env` printed as `/usr/bin/env` on 2026-12-01.
/// The control runs the wrapper the line names rather than a stand-in for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENV_PROGRAM = '/usr/bin/env';
/// ```
const ENV_PROGRAM: &str = "/usr/bin/env";

/// What:
/// `const THE_FIXTURES_OWN_BOUND: u32 = MAX_ARRIVAL_HOPS + 4;` is how many starts a ring fixture on `PATH`
/// allows before it stops itself.
/// Why:
/// A test of a ring has to end even when the rule does not end it,
/// and it has to end with every process of the ring gone:
/// the fixture's own bound is what a run without the rule meets,
/// so that run fails on the assertions below instead of hanging the suite or leaving a ring behind.
/// Four past the cap is far enough that neither of this crate's two bounds can be mistaken for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURES_OWN_BOUND = MAX_ARRIVAL_HOPS + 4;
/// ```
const THE_FIXTURES_OWN_BOUND: u32 = MAX_ARRIVAL_HOPS + 4;

/// What:
/// `fn marker_for_a_child_of_this_process(starter: &str) -> String` is the text an arrival marker carries
/// when a shadow started this test's own child:
/// the word `spawn`,
/// the process number of this test process,
/// its birth identity,
/// and the starter's identity text.
/// Why:
/// A marker is believed only for the process it names (after `exec`),
/// or for that process's direct child (after a child start).
/// The test process is the parent of every shadow it starts,
/// so this is the one way a test can hand a shadow a marker that is meant for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerForAChildOfThisProcess(starter: string): string {
///   return `spawn ${process.pid} ${birthOf(process.pid)} ${starter}`;
/// }
/// ```
fn marker_for_a_child_of_this_process(starter: &str) -> String {
    let own_pid: u32 = std::process::id();
    // What:     `format!` builds the text, with `{own_pid}` and `{starter}` replaced by their values.
    // Why:      The count and the tool name are appended by the function below, which starts from this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `spawn ${ownPid} ${birthOf(ownPid)} ${starter}`;
    // ```
    return format!("spawn {own_pid} {} {starter}", birth_of(own_pid));
}

/// What:
/// `fn marker_naming_a_tool(starter: &str, hops: u32, tool: &str) -> String` is the marker this release writes,
/// with the two fields it appends:
/// how many shadow starts the chain has made,
/// and the name the start looked up.
/// Why:
/// The count is what the cap is read from,
/// so every case below states its count here instead of writing a whole marker by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerNamingATool(starter: string, hops: number, tool: string): string {
///   return `${markerForAChildOfThisProcess(starter)} hop=${hops} tool=${tool}`;
/// }
/// ```
fn marker_naming_a_tool(
    starter: &str,
    hops: u32,
    tool: &str,
) -> String {
    // What:     The four-field shape, and the two named fields after it.
    // Why:      That is the order `arrival_value` writes, so a marker here reads as one a release wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${markerForAChildOfThisProcess(starter)} hop=${hops} tool=${tool}`;
    // ```
    return format!(
        "{} hop={hops} tool={tool}",
        marker_for_a_child_of_this_process(starter)
    );
}

/// What:
/// `fn a_shadow_beside_a_real_program(root: &Path) -> (PathBuf, PathBuf)` puts the built shadow in a folder
/// of the test's own under the name `mpm`,
/// links it,
/// writes the stand-in for the real `mpm` in another folder,
/// and answers the link's path and the real folder's path.
/// Why:
/// Every case needs the same world and differs only in its marker,
/// so the world is built once here,
/// and each case gets a folder of its own when it asks for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aShadowBesideARealProgram(root: string): [string, string] {
///   copyProgram(SHADOW_EXECUTABLE, join(root, 'first', SHADOW_FILE));
///   const link = linkAsTool(join(root, 'first'));
///   writeRealScript(join(root, 'real'));
///   return [link, join(root, 'real')];
/// }
/// ```
fn a_shadow_beside_a_real_program(root: &Path) -> (PathBuf, PathBuf) {
    let shadow_folder: PathBuf = root.join("first");
    let real_folder: PathBuf = root.join("real");
    // What:     `copy_program` copies the built binary through a child `cp`, so no descriptor of this
    //           process holds the program open for writing (`tests/written_programs/through_a_child_process.rs`).
    // Why:      A descriptor here would make another test thread's start of the program fail with `ETXTBSY`.
    copy_program(
        Path::new(SHADOW_EXECUTABLE),
        &shadow_folder.join(SHADOW_FILE),
    );
    // What:     The link named after the tool is what a person's `PATH` holds, and it starts the shadow as `mpm`.
    // Why:      The shadow's rule reads the name it was started under, so the link is the only way to be `mpm`.
    let link: PathBuf = link_as_tool(&shadow_folder);
    // What:     The stand-in the shadow starts as the real `mpm`: it prints the arguments and the marker it inherited.
    // Why:      Its two lines are what say whether the real program ran and what count it was handed.
    write_real_script(&real_folder);
    // What:     The two paths the caller puts on `PATH`, in that order.
    // Why:      The shadow's folder comes first so the shadow finds the stand-in behind it.
    return (link, real_folder);
}

/// What:
/// `fn the_marker_the_real_program_was_started_with(stdout: &str) -> String` is the marker `MARKER` line of the
/// stand-in's output,
/// which is the marker this shadow wrote into its child's environment.
/// Why:
/// What a shadow writes is only visible from the program it started,
/// and that is what says whether a chain's count continued or restarted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMarkerTheRealProgramWasStartedWith(stdout: string): string {
///   const line = stdout.split('\n').find((one) => one.startsWith('MARKER '));
///   if (line === undefined) throw new Error('the real program was not started');
///   return line.slice('MARKER '.length);
/// }
/// ```
fn the_marker_the_real_program_was_started_with(stdout: &str) -> String {
    // What:     `.lines()` walks the text line by line, and `strip_prefix` answers what follows `MARKER `.
    // Why:      A run that stopped starts no real program, so the loop can end without a match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of stdout.split('\n')) if (line.startsWith('MARKER ')) return line.slice(7);
    // ```
    for line in stdout.lines() {
        if let Some(marker) = line.strip_prefix("MARKER ") {
            // What:     `to_string()` copies the borrowed piece into an owned `String`, the sibling of `&str`.
            // Why:      The returned text outlives this loop's borrow of `stdout`.
            return marker.to_string();
        }
    }
    // What:     `panic!` ends the test with the words that say what is missing.
    // Why:      A missing line means the real program never ran, which is a failure and not an empty answer.
    panic!("the real program was not started: {stdout}");
}

/// What:
///  A start by absolute path can reach a shadow whose own name is absent from PATH.
/// Why:
///  The command running the shadow and the one in its marker can each be missing.
///  The diagnostic has to report both empty searches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runAtTheCap(absoluteShadowLink, { PATH: '', markerTool: otherName });
/// for (const name of [otherName, tool]) expect(output.stderr).toContain(noProgram(name));
/// ```
#[test]
fn a_shadow_outside_path_at_the_cap_reports_both_missing_programs() {
    let root = scratch();
    let (link, _) = a_shadow_beside_a_real_program(root.path());
    let mut command = command_for(&link, &[]);
    command.env(
        ARRIVAL_VARIABLE,
        marker_naming_a_tool(
            STARTER_ANOTHER_TOOL,
            MAX_ARRIVAL_HOPS,
            TOOL_OF_ANOTHER_SHADOW,
        ),
    );
    let output = finished(run_bounded(command));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(ARRIVAL_EXIT_CODE), "{stderr}");
    for name in [TOOL_OF_ANOTHER_SHADOW, TOOL] {
        let absent = format!("No program called `{name}` is on the PATH it was given.");
        assert!(stderr.contains(&absent), "{stderr}");
    }
    assert!(output.stdout.is_empty(), "{stderr}");
}

/// What:
/// A marker at the cap written for the direct parent stops the shadow before it looks anything up:
/// one line,
/// status 2,
/// and nothing on standard output,
/// because the real program never ran.
/// Why:
/// This is the first of the shim's two arrival checks,
/// and the count is the only thing in the marker that can decide it:
/// the name it holds is another tool's,
/// so below the cap the same marker would let the start through.
#[test]
fn a_marker_at_the_cap_left_for_the_direct_parent_stops_the_shadow_with_the_cap_line() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    let mut command: Command = command_for(&link, &[&first, &real]);
    // What:     `.env` adds the marker to this one child's environment, and this process keeps none.
    // Why:      The marker names this process and this process's birth identity, so the shadow reads it as one a
    //           shadow left for it.
    command.env(
        ARRIVAL_VARIABLE,
        marker_naming_a_tool(
            STARTER_ANOTHER_TOOL,
            MAX_ARRIVAL_HOPS,
            TOOL_OF_ANOTHER_SHADOW,
        ),
    );

    let output: Output = finished(run_bounded(command));

    // What:     The whole of standard error, borrowed as text that a byte string need not be.
    // Why:      The one line is the only thing a person sees, so the assertions read it.
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    // What:     The status the arrival stop ends with (`ARRIVAL_EXIT_CODE` is 2).
    // Why:      A stop at the cap is a refusal and not a fault of the system, and scripts tell the two apart.
    assert_eq!(
        output.status.code(),
        Some(ARRIVAL_EXIT_CODE),
        "stderr: {stderr}"
    );
    // What:     The number of lines the stop printed, which is one.
    // Why:      A person reads one line, and a shadow that said more would be telling them about a start it refused.
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    // What:     The words that say the count and the cap, name the tool the chain began for, and print the way out.
    // Why:      Each of them is what the round of 2026-12-01 added to this line, and each is what a person acts on.
    for expected in [
        format!("already made {MAX_ARRIVAL_HOPS} shadow starts"),
        format!("may make {MAX_ARRIVAL_HOPS}"),
        format!("the real `{TOOL_OF_ANOTHER_SHADOW}`"),
        format!("`{ARRIVAL_VARIABLE}`"),
        format!("env --unset={ARRIVAL_VARIABLE}"),
    ] {
        assert!(stderr.contains(&expected), "{expected}: {stderr}");
    }
    // What:     An empty standard output.
    // Why:      The stand-in prints on standard output, so a byte there would mean the real program ran.
    assert!(
        output.stdout.is_empty(),
        "the real program must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// The same marker at the cap naming another process stops the shadow where a program in between handed it on,
/// with the line that says so.
/// Why:
/// This is the second of the shim's two arrival checks,
/// and it is the one a ring needs:
/// the shadow a program on `PATH` starts is not the process the marker names,
/// so the name decides nothing and only the count ends the ring.
#[test]
fn a_marker_at_the_cap_naming_another_process_stops_the_shadow_where_the_program_handed_it_on() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    // What:     A process number that is not this process and not its parent, with the birth identity of this
    //           process beside it.
    // Why:      The rule compares both, and a number that is nobody's makes the marker one this process inherited
    //           rather than one left for it.
    let someone_else: u32 = std::process::id() + 1;
    let mut command: Command = command_for(&link, &[&first, &real]);
    command.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {someone_else} {} {STARTER_ANOTHER_TOOL} hop={MAX_ARRIVAL_HOPS} tool={TOOL_OF_ANOTHER_SHADOW}",
            birth_of(std::process::id())
        ),
    );

    let output: Output = finished(run_bounded(command));

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(ARRIVAL_EXIT_CODE),
        "stderr: {stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    // What:     The sentence that tells this stop from the one for a marker meant for this very process.
    // Why:      The two repairs differ: one names the program on PATH, and this one names a chain of programs.
    assert!(
        stderr.contains("a program in between handed it the marker written by"),
        "stderr: {stderr}"
    );
    for expected in [
        format!("already made {MAX_ARRIVAL_HOPS} shadow starts"),
        format!("may make {MAX_ARRIVAL_HOPS}"),
        format!("env --unset={ARRIVAL_VARIABLE}"),
    ] {
        assert!(stderr.contains(&expected), "{expected}: {stderr}");
    }
    assert!(
        output.stdout.is_empty(),
        "the real program must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// One start below the cap the same kind of marker lets the start through:
/// the real program runs,
/// and the count it is handed is the cap itself,
/// because every start writes the next number of the chain it inherited.
/// Why:
/// Without this run the two stops above would also pass for a shadow that stopped on any marker it saw,
/// and the count could restart at one at every start without any test noticing.
#[test]
fn a_marker_one_start_below_the_cap_runs_the_real_program_and_the_count_goes_on_to_the_cap() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    let mut command: Command = command_for(&link, &[&first, &real]);
    command.env(
        ARRIVAL_VARIABLE,
        marker_naming_a_tool(
            STARTER_ANOTHER_TOOL,
            MAX_ARRIVAL_HOPS - 1,
            TOOL_OF_ANOTHER_SHADOW,
        ),
    );

    let output: Output = finished(run_bounded(command));

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    // What:     The first line the stand-in printed, which is the one the fixture's helper states.
    // Why:      It is what proves the real program ran with the arguments the shadow was given.
    assert_eq!(
        stdout.lines().next(),
        Some(expected_first_line().as_str()),
        "stdout: {stdout}"
    );
    // What:     The marker the stand-in inherited, whose last two fields are the count and the tool this start
    //           looked up.
    // Why:      The count reaching the cap from one below it is what shows the count continued rather than restarted.
    let marker: String = the_marker_the_real_program_was_started_with(&stdout);
    assert!(
        marker.ends_with(&format!(" hop={MAX_ARRIVAL_HOPS} tool={TOOL}")),
        "the count did not go on to the cap: {marker}"
    );
}

/// What:
/// The ring an `mpm` script on `PATH` makes when it drops `MPM_SHADOW_NESTING`,
/// before it starts this shadow again:
/// the cap of starts is what ends it,
/// after as many starts as the cap allows.
/// Why:
/// This is the control this crate was missing.
/// Its one ring ends on the nesting count first,
/// because four `mpm` starts are fewer than the eight the cap allows,
/// so without the variable dropped here the cap is never what ends a ring and no run reaches it.
/// The fixture's own bound stands past both bounds,
/// so a ring neither of them ended fails here instead of hanging the suite or leaving a ring behind.
#[test]
fn a_ring_that_drops_the_nesting_count_ends_at_the_cap_of_starts() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    let scripts: PathBuf = root.path().join("scripts");
    std::fs::create_dir_all(&scripts).expect("make the folder of the script");
    // What:     One line per start of the script, with the marker it inherited, and a file holding the number of
    //           starts beside it.
    // Why:      The count comes from the runs themselves rather than from what the test expects, and the shadow's
    //           `PATH` here holds no `wc` to count with.
    let log: PathBuf = root.path().join("starts.txt");
    let counter: PathBuf = root.path().join("starts.number");
    // What:     The script the shadow finds as the real `mpm`: it counts its own starts, logs the marker, stops
    //           itself past the fixture's bound, unsets the nesting count, and starts this shadow again.
    // Why:      Dropping that variable is the one thing that lets the ring reach the family's cap, and the bound
    //           is what ends a run that neither of this crate's bounds ends.
    let script: String = format!(
        "#!/bin/sh\nn=0\nif [ -f '{counter}' ]; then read -r n < '{counter}'; fi\nn=$((n + 1))\nprintf '%s\\n' \"$n\" > '{counter}'\nprintf 'start %s\\n' \"${{{ARRIVAL_VARIABLE}:-none}}\" >> '{log}'\nif [ \"$n\" -gt {bound} ]; then\n  printf 'the fixture ended a ring that did not end\\n' >&2\n  exit 1\nfi\nunset {NESTING_ENV}\n'{shadow}' \"$@\"\n",
        counter = counter.display(),
        log = log.display(),
        bound = THE_FIXTURES_OWN_BOUND,
        shadow = link.display(),
        ARRIVAL_VARIABLE = ARRIVAL_VARIABLE,
        NESTING_ENV = NESTING_ENV,
    );
    // What:     The script as a program in its own folder, written by a child process.
    // Why:      A descriptor this process held on it would make another thread's start of it fail with `ETXTBSY`.
    crate::through_a_child_process::write_program(&scripts.join(TOOL), script.as_bytes());

    // What:     The script comes after this shadow on `PATH` and before the real program, so it is the `mpm` the
    //           shadow finds.
    // Why:      That is the hand-off no check of a file sees: the script starts the shadow as its own child, and
    //           the marker names a process further up.
    let output: Output = finished(run_bounded(command_for(&link, &[&first, &scripts, &real])));

    let starts: u32 = std::fs::read_to_string(&counter)
        .expect("read the number of starts")
        .trim()
        .parse()
        .expect("the number of starts is a number");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    // What:     Whether the fixture's own bound printed its line, which says the ring did not end by itself.
    // Why:      A bound that ends a ring this crate's rules should have ended is a failure and not a pass.
    assert!(
        !stderr.contains("the fixture ended a ring that did not end"),
        "neither of this crate's own bounds ended the ring: {stderr}"
    );
    // What:     The number of times the script ran, which is the number of shadow starts the cap allowed.
    // Why:      The count is measured by the script itself, and the cap is the number read from the code.
    assert_eq!(
        starts, MAX_ARRIVAL_HOPS,
        "the ring's starts on PATH: {starts}, stderr: {stderr}"
    );
    assert_eq!(
        output.status.code(),
        Some(ARRIVAL_EXIT_CODE),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("a program in between handed it the marker written by"),
        "stderr: {stderr}"
    );
    // What:     The marker log the script wrote, one line per start.
    // Why:      It shows the count climbing from one to the cap, so a count that restarted would fail here too.
    let markers: String = std::fs::read_to_string(&log).expect("read the marker log");
    assert_eq!(
        markers.lines().count() as u32,
        MAX_ARRIVAL_HOPS,
        "the marker log: {markers}"
    );
    // What:     The last line of that log, or the empty text when the log holds none.
    // Why:      The count the eighth start was handed is the one the cap is read from.
    let last_marker: &str = markers.lines().next_back().unwrap_or("");
    assert!(
        last_marker.ends_with(&format!(" hop={MAX_ARRIVAL_HOPS} tool={TOOL}")),
        "the last start was not handed the cap's count: {markers}"
    );
    assert!(
        output.stdout.is_empty(),
        "the real program must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// The way out the cap's line prints,
/// run exactly as it is printed:
/// the marker at the cap stops the start,
/// and the same command behind `env --unset=MONOCHROMATIC_SHADOW_STARTED_BY` runs the real program.
/// Why:
/// A stop at the cap a person cannot get past is a wall,
/// and the line is the only place the way past it is written down.
/// The run of the printed command is what says the sentence is true,
/// and the two arms are the same world,
/// so the difference is the variable and nothing else.
#[test]
fn the_way_out_the_cap_line_prints_lets_the_chain_go_on() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    let at_the_cap: String = marker_naming_a_tool(
        STARTER_ANOTHER_TOOL,
        MAX_ARRIVAL_HOPS,
        TOOL_OF_ANOTHER_SHADOW,
    );

    // What:     The marker as it stands, which is the arm that must be refused.
    // Why:      Without it the second arm proves nothing: any command runs a program that has no shadow in front of it.
    let mut stopped_command: Command = command_for(&link, &[&first, &real]);
    stopped_command.env(ARRIVAL_VARIABLE, &at_the_cap);
    let stopped: Output = finished(run_bounded(stopped_command));
    let stopped_error: String = String::from_utf8_lossy(&stopped.stderr).to_string();
    assert_eq!(
        stopped.status.code(),
        Some(ARRIVAL_EXIT_CODE),
        "stderr: {stopped_error}"
    );
    // What:     The command the line printed, which is the one the second arm runs.
    // Why:      The control runs the line's own words, so a line that named another variable would fail below.
    assert!(
        stopped_error.contains(&format!("env --unset={ARRIVAL_VARIABLE} <the command>")),
        "stderr: {stopped_error}"
    );

    // What:     The printed way out: `env --unset=<the variable> <the command>`, with the marker still in this
    //           command's own environment.
    // Why:      That is what a person does when the inner command is the one they meant to run.
    let mut through_env: Command = Command::new(ENV_PROGRAM);
    through_env.arg(format!("--unset={ARRIVAL_VARIABLE}"));
    through_env.arg(&link);
    through_env.args(PASS_THROUGH_ARGUMENTS);
    through_env.env_clear();
    through_env.env("PATH", path_text(&[&first, &real]));
    through_env.env(ARRIVAL_VARIABLE, &at_the_cap);
    let passed: Output = finished(run_bounded(through_env));

    let passed_output: String = String::from_utf8_lossy(&passed.stdout).to_string();
    let passed_error: String = String::from_utf8_lossy(&passed.stderr).to_string();
    assert_eq!(passed.status.code(), Some(0), "stderr: {passed_error}");
    assert_eq!(
        passed_output.lines().next(),
        Some(expected_first_line().as_str()),
        "stdout: {passed_output}"
    );
}

/// What:
/// The same way out does not lift this crate's own count:
/// a ring whose script unsets the marker before every start goes on past the family's cap
/// and still ends at `MAX_NESTING` starts with the nesting refusal and status 126.
/// Why:
/// The two counts are kept on purpose (`doc/decision/owner-answers-of-2026-11-29-...`,
/// "Four items the shadow tools' merge owner left"),
/// and a way past one that silently lifted the other would end a bound nobody decided to end.
#[test]
fn the_way_out_the_cap_line_prints_does_not_lift_this_crates_own_count() {
    let root: tempfile::TempDir = scratch();
    let (link, real): (PathBuf, PathBuf) = a_shadow_beside_a_real_program(root.path());
    let first: PathBuf = root.path().join("first");
    let scripts: PathBuf = root.path().join("scripts");
    std::fs::create_dir_all(&scripts).expect("make the folder of the script");
    let log: PathBuf = root.path().join("starts.txt");
    let counter: PathBuf = root.path().join("starts.number");
    // What:     The same ring, with the cap's way out taken at every start instead of the nesting count dropped.
    // Why:      The marker never reaches its cap, so only this crate's own count can end this ring, which is what the
    //           assertion says.
    let script: String = format!(
        "#!/bin/sh\nn=0\nif [ -f '{counter}' ]; then read -r n < '{counter}'; fi\nn=$((n + 1))\nprintf '%s\\n' \"$n\" > '{counter}'\nprintf 'start %s\\n' \"${{{ARRIVAL_VARIABLE}:-none}}\" >> '{log}'\nif [ \"$n\" -gt {bound} ]; then\n  printf 'the fixture ended a ring that did not end\\n' >&2\n  exit 1\nfi\nunset {ARRIVAL_VARIABLE}\n'{shadow}' \"$@\"\n",
        counter = counter.display(),
        log = log.display(),
        bound = THE_FIXTURES_OWN_BOUND,
        shadow = link.display(),
        ARRIVAL_VARIABLE = ARRIVAL_VARIABLE,
    );
    crate::through_a_child_process::write_program(&scripts.join(TOOL), script.as_bytes());

    let output: Output = finished(run_bounded(command_for(&link, &[&first, &scripts, &real])));

    let starts: u32 = std::fs::read_to_string(&counter)
        .expect("read the number of starts")
        .trim()
        .parse()
        .expect("the number of starts is a number");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !stderr.contains("the fixture ended a ring that did not end"),
        "neither of this crate's own bounds ended the ring: {stderr}"
    );
    // What:     The number of starts the nesting count lets through, which is the count itself.
    // Why:      A way out that lifted this count would run to the fixture's bound and print its line above.
    assert_eq!(
        starts, MAX_NESTING,
        "the ring's starts on PATH: {starts}, stderr: {stderr}"
    );
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "stderr: {stderr}"
    );
    for expected in [
        "started by another mpm-shadow".to_string(),
        format!("nesting level {MAX_NESTING}, limit {MAX_NESTING}"),
        format!("`{NESTING_ENV}`"),
        format!("env --unset={NESTING_ENV}"),
    ] {
        assert!(stderr.contains(&expected), "{expected}: {stderr}");
    }
    // What:     Whether the family's cap line appeared at all.
    // Why:      The marker was unset at every start, so a cap line here would mean a count that survived it.
    assert!(
        !stderr.contains("has made as many shadow starts as one chain of starts may"),
        "the family's cap ended this ring, which the way out was meant to be past: {stderr}"
    );
    assert!(
        output.stdout.is_empty(),
        "the real program must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// `fn path_text(folders: &[&Path]) -> String` is the `PATH` text those folders make,
/// in that order.
/// Why:
/// The fixture's `command_for` builds this text for a command whose program is the shadow,
/// and the way out's command is `env`,
/// so its `PATH` is built here from the same folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(folders: string[]): string {
///   return folders.join(':');
/// }
/// ```
fn path_text(folders: &[&Path]) -> String {
    // What:     `iter()` walks the borrowed paths, `map` turns each into its text, and `collect` gathers them into
    //           a `Vec<String>` whose borrowed sibling is `&[String]`.
    // Why:      `.join(":")` needs one list of pieces, and the folder order is the order `PATH` is read in.
    let pieces: Vec<String> = folders
        .iter()
        .map(|folder| {
            return folder.display().to_string();
        })
        .collect();
    // What:     One text with a colon between the pieces, which is the shape `PATH` has.
    // Why:      The child reads no other variable, and the fixture's environment is cleared.
    return pieces.join(":");
}
