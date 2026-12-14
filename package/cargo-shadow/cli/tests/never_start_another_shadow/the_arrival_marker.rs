//! What:
//! The arrival stop end to end:
//! the tests that start this crate's own built shadow with a marker meant for it,
//! one case per state the rule names:
//! the same tool name,
//! another tool's name below the limit,
//! the limit itself,
//! a marker an older release wrote with no tool name at all,
//! and a marker left for a process that is not this one.
//! Both routes a start takes are covered too:
//! the one that replaces the shadow with cargo,
//! and the one that waits for it.
//! Why:
//! The rule itself is unit-tested as a function in `src/shadow_identity_tests.rs`,
//! but that file is one of the four copies,
//! so it cannot see how this crate calls the rule.
//! A shim that stopped on any marker,
//! or a start that always wrote the first count,
//! would leave every copy byte-identical and every unit test green.
//! So each state is also run here:
//! against the built shadow,
//! in a folder of its own,
//! with a `PATH` that holds the shadow and a stand-in for the real cargo and nothing else,
//! which means no run here reaches a real cargo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [marker, route] of cases) {
//!   const folder = scratchFolder();          // a folder of its own per case
//!   const output = runBounded(commandFor(linkIn(folder), [shadowFolder(folder), realFolder(folder)], marker, route));
//!   assert(stopLineOf(output) === expectedLineFor(marker));
//! }
//! ```

/// Imports the deadline helpers,
/// so a run that starts shadows without end fails instead of hanging the suite.
use crate::shadow_path_fixtures::{
    ARRIVAL_VARIABLE,
    OWN_VERSION,
    PASS_THROUGH_ARGUMENTS,
    SHADOW_FILE,
    TOOL,
    birth_of,
    command_with_arguments,
    copy_program,
    finished,
    link_as_tool,
    run_bounded,
    scratch,
    shadow_executable,
    write_real_script,
};
/// What:
///     `use cargo_shadow::shadow_identity::MAX_ARRIVAL_HOPS;` imports the number of shadow starts one chain may make,
///     the `u32` the rule checks a marker's count against.
/// Why:
///     The case at the limit and the case one start below it are built from the constant the code uses,
///     so a change to the limit changes the tests with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_ARRIVAL_HOPS } from 'cargo_shadow/shadow_identity';
/// ```
use cargo_shadow::shadow_identity::MAX_ARRIVAL_HOPS;
/// Imports the file-system module for the folder of the exec-arrival case.
use std::fs;
/// Imports the permission bits,
/// so a script the test writes can be run.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed path type for the folders a case builds.
use std::path::Path;
/// Imports the owned path type of the folders a case builds.
/// Its borrowed sibling is `&Path`.
use std::path::PathBuf;
/// Imports the child-process builder,
/// which the exec-arrival case builds itself.
use std::process::Command;
/// Imports the captured output type of a finished run.
use std::process::Output;

/// What:
///     `const STARTER_ANOTHER_TOOL: &str = "monochromatic-mpm-shadow 0.2.7-alpha.30";` is the identity another
///     tool's shadow writes into its markers,
///     as `own_identity()` writes it:
///     the crate name,
///     a space,
///     the version.
/// Why:
///     A marker that names another tool is the state this round found the README wrong about,
///     so the tests need one a real release would leave.
///     `monochromatic-mpm-shadow` is the crate name the toolchain tool is published under,
///     which the executable's rename to `chromapm` keeps,
///     and `0.2.7-alpha.30` is one of that crate's released versions,
///     as section 3 of that release's own second-pass read names it,
///     `package/mpm-shadow/cli/doc/second-pass-read-of-0.2.7-alpha.30-of-2026-11-30.md`.
///     The version text is a stand-in,
///     which only has to be a version a release could carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTER_ANOTHER_TOOL = 'monochromatic-mpm-shadow 0.2.7-alpha.30';
/// ```
const STARTER_ANOTHER_TOOL: &str = "monochromatic-mpm-shadow 0.2.7-alpha.30";

/// What:
///     `const STARTER_THE_RELEASED_CARGO_SHADOW: &str = "monochromatic-cargo-shadow 0.1.5-alpha.27";` is the
///     identity of the newest cargo-shadow that writes a marker with no tool name and no count.
/// Why:
///     That shape is the third reason a shadow stops,
///     and a test has to build it the way that release did:
///     the mode,
///     the process,
///     its birth identity,
///     and this identity text,
///     with nothing after it.
///     `0.1.5-alpha.28` is the first release that writes the two keyed fields,
///     `git tag --list 'monochromatic-cargo-shadow-*'` and
///     `git merge-base --is-ancestor 606fba9741 monochromatic-cargo-shadow-v0.1.5-alpha.28` on 2026-11-30.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTER_THE_RELEASED_CARGO_SHADOW = 'monochromatic-cargo-shadow 0.1.5-alpha.27';
/// ```
const STARTER_THE_RELEASED_CARGO_SHADOW: &str = "monochromatic-cargo-shadow 0.1.5-alpha.27";

/// What:
///     `fn marker_for_a_child_of_this_process(starter: &str) -> String` is the text an arrival marker carries when a
///     shadow started this test's own child:
///     the word `spawn`,
///     the process number of this test process,
///     its birth identity,
///     and the starter's identity text.
/// Why:
///     A marker is believed only for the process it names (after `exec`),
///     or for that process's direct child (after a child start).
///     The test process is the parent of every shadow it starts,
///     so this is the one way a test can hand a shadow a marker that is meant for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerForAChildOfThisProcess(starter: string): string {
///   return `spawn ${process.pid} ${birthOf(process.pid)} ${starter}`;
/// }
/// ```
fn marker_for_a_child_of_this_process(starter: &str) -> String {
    let own_pid: u32 = std::process::id();
    return format!("spawn {own_pid} {} {starter}", birth_of(own_pid));
}

/// What:
///     `fn marker_naming_a_tool(starter: &str, hops: u32, tool: &str) -> String` is the marker this release writes,
///     with the two fields it appends:
///     how many shadow starts the chain has made,
///     and the name the start looked up.
/// Why:
///     Those two fields are what two of the states turn on,
///     so a test builds them from their names instead of writing a whole marker by hand.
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
    return format!(
        "{} hop={hops} tool={tool}",
        marker_for_a_child_of_this_process(starter)
    );
}

/// What:
///     `fn run_in_its_own_folder(marker: &str, arguments: &[&str]) -> Output` builds a folder of its own,
///     puts the built shadow there under the name `cargo`,
///     puts a stand-in for the real cargo beside it,
///     and runs one shadow with the given marker and arguments.
/// Why:
///     Every case needs the same world and differs only in its marker and its arguments,
///     and a folder of its own keeps one case's marker out of another's run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInItsOwnFolder(marker: string, args: string[]): Output {
///   const root = scratchFolder();
///   const shadowDir = join(root, 'shadow');
///   const realDir = join(root, 'real');
///   copyProgram(shadowExecutable(), join(shadowDir, SHADOW_FILE));
///   const link = linkAsTool(shadowDir);
///   writeRealScript(realDir);
///   const command = commandWithArguments(link, [shadowDir, realDir], args);
///   command.env(ARRIVAL_VARIABLE, marker);
///   return finished(runBounded(command));
/// }
/// ```
fn run_in_its_own_folder(
    marker: &str,
    arguments: &[&str],
) -> Output {
    let root: tempfile::TempDir = scratch();
    let shadow_folder: PathBuf = root.path().join("shadow");
    let real_folder: PathBuf = root.path().join("real");
    copy_program(&shadow_executable(), &shadow_folder.join(SHADOW_FILE));
    // The link named after the tool is what a person's `PATH` holds,
    // and it starts the shadow under the name `cargo`.
    let link: PathBuf = link_as_tool(&shadow_folder);
    write_real_script(&real_folder);
    let mut command: Command =
        command_with_arguments(&link, &[&shadow_folder, &real_folder], arguments);
    // `.env` adds the marker to this one child's environment,
    // and the test process keeps none.
    command.env(ARRIVAL_VARIABLE, marker);
    return finished(run_bounded(command));
}

/// What:
///     `fn the_marker_the_real_tool_was_started_with(stdout: &str) -> &str` is the line the stand-in real cargo
///     printed for the marker it inherited,
///     which is the marker this shadow wrote.
/// Why:
///     What a shadow writes is only visible from the program it started,
///     and that is what says whether a chain's count continued or restarted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMarkerTheRealToolWasStartedWith(stdout: string): string {
///   const line = stdout.split('\n').find((one) => one.startsWith('MARKER '));
///   if (line === undefined) throw new Error('the real tool was not started');
///   return line.slice('MARKER '.length);
/// }
/// ```
fn the_marker_the_real_tool_was_started_with(stdout: &str) -> &str {
    for line in stdout.lines() {
        // `.strip_prefix` answers the rest of the line when it begins with those words, and `None` otherwise,
        // which is the absence a `if let` leaves alone (the sibling is `starts_with`, which answers only yes or no).
        if let Some(marker) = line.strip_prefix("MARKER ") {
            return marker;
        }
    }
    // `panic!` ends the test with the message;
    // a run that stopped starts no real tool, so this says so in one sentence instead of a confusing failure later.
    panic!("the real tool was started and printed the marker it was given");
}

#[test]
fn a_marker_naming_the_tool_this_shadow_runs_as_stops_with_the_same_name_line() {
    let marker: String = marker_naming_a_tool(STARTER_ANOTHER_TOOL, 1, TOOL);

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    // The stop is one line,
    // and it names its own reason:
    // the name,
    // not the count and not an older release.
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    assert!(stderr.contains("under the same name"), "stderr: {stderr}");
    assert!(
        !stderr.contains("has made as many shadow starts"),
        "stderr: {stderr}"
    );
    assert!(!stderr.contains(ARRIVAL_VARIABLE), "stderr: {stderr}");
    assert!(!stderr.contains("older release"), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

#[test]
fn a_marker_meant_for_this_process_after_a_script_execs_it_stops_it() {
    let root: tempfile::TempDir = scratch();
    let shadow_folder: PathBuf = root.path().join("shadow");
    let real_folder: PathBuf = root.path().join("real");
    let scripts: PathBuf = root.path().join("scripts");
    copy_program(&shadow_executable(), &shadow_folder.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&shadow_folder);
    write_real_script(&real_folder);
    fs::create_dir_all(&scripts).expect("make the folder");
    // A script that names itself in a marker and then `exec`s the shadow: `exec` keeps the process number and the
    // birth identity, so the shadow IS the process the marker names, which is the `exec` arm of the rule.
    // `awk` reads the birth identity from `/proc`, as `src/shadow_identity/arrival_marker.rs` does, so `/usr/bin`
    // is on this one case's `PATH`, after the fixture folders, which still hold the `cargo` it finds first.
    let script: String = format!(
        "#!/bin/sh\nbirth=$(awk '{{ print $22 }}' /proc/$$/stat)\nexport {ARRIVAL_VARIABLE}=\"exec $$ $birth {STARTER_ANOTHER_TOOL} hop=1 tool={TOOL}\"\nexec '{}' \"$@\"\n",
        link.display()
    );
    let written: PathBuf = scripts.join(TOOL);
    fs::write(&written, script).expect("write the script");
    fs::set_permissions(&written, fs::Permissions::from_mode(0o755)).expect("make it executable");

    // `run_bounded` sets the three standard streams itself, and every other field of this command is ready.
    let command: Command = command_with_arguments(
        &written,
        &[&shadow_folder, &real_folder, Path::new("/usr/bin")],
        PASS_THROUGH_ARGUMENTS,
    );
    let output: Output = finished(run_bounded(command));

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    assert!(stderr.contains("under the same name"), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

#[test]
fn a_marker_naming_another_tool_lets_the_shadow_run_and_the_count_continues_on_the_route_that_replaces_it()
 {
    let marker: String = marker_naming_a_tool(STARTER_ANOTHER_TOOL, 1, "chromapm");

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        stdout.starts_with(&format!("REAL {TOOL}")),
        "the real cargo must have run: {stdout}"
    );
    // The count this shadow wrote is the one it found plus this start,
    // and the name is its own.
    // The released cargo-shadow stops on this marker,
    // and this release runs the real cargo and continues the chain instead.
    assert!(
        the_marker_the_real_tool_was_started_with(&stdout)
            .ends_with(&format!(" {OWN_VERSION} hop=2 tool={TOOL}")),
        "the count did not continue: {stdout}"
    );
}

#[test]
fn a_marker_naming_another_tool_lets_the_shadow_run_and_the_count_continues_on_the_route_that_waits_for_cargo()
 {
    let marker: String = marker_naming_a_tool(STARTER_ANOTHER_TOOL, 1, "chromapm");

    // A lone version word is the route that waits for cargo,
    // and it prints the notice after cargo.
    let output: Output = run_in_its_own_folder(&marker, &["--version"]);

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    let written: &str = the_marker_the_real_tool_was_started_with(&stdout);
    assert!(
        written.starts_with("spawn "),
        "the route that waits for cargo starts it as a child: {written}"
    );
    assert!(
        written.ends_with(&format!(" {OWN_VERSION} hop=2 tool={TOOL}")),
        "the count did not continue: {written}"
    );
}

#[test]
fn a_chain_one_start_below_the_limit_runs_and_writes_the_last_count() {
    let marker: String =
        marker_naming_a_tool(STARTER_ANOTHER_TOOL, MAX_ARRIVAL_HOPS - 1, "chromapm");

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        the_marker_the_real_tool_was_started_with(&stdout).ends_with(&format!(
            " {OWN_VERSION} hop={MAX_ARRIVAL_HOPS} tool={TOOL}"
        )),
        "the last start below the limit was not counted: {stdout}"
    );
}

#[test]
fn a_chain_that_keeps_changing_names_stops_at_the_limit_with_the_cap_line() {
    let marker: String = marker_naming_a_tool(STARTER_ANOTHER_TOOL, MAX_ARRIVAL_HOPS, "chromapm");

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    // The stop is one line,
    // and it names its own reason:
    // the count,
    // not the name.
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    assert!(
        stderr.contains("has made as many shadow starts as one chain of starts may"),
        "stderr: {stderr}"
    );
    // The start the marker describes looked `chromapm` up, not this shadow's own name,
    // and the line says which one it was (finding M3 of the second pass read of the four releases of 2026-12-01).
    assert!(
        stderr.contains("the real `chromapm`"),
        "the tool the marker was written for is not named: {stderr}"
    );
    assert!(
        stderr.contains("called `chromapm`"),
        "the programs of the marker's tool are not listed: {stderr}"
    );
    // A chain a person meant to run is told the cap, the variable the count rides in, and the way past it (finding M2).
    assert!(
        stderr.contains(&format!("may make {MAX_ARRIVAL_HOPS}")),
        "the cap is not named: {stderr}"
    );
    assert!(
        stderr.contains(&format!("env --unset={ARRIVAL_VARIABLE}")),
        "the way past the cap is not named: {stderr}"
    );
    assert!(!stderr.contains("under the same name"), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

#[test]
fn a_marker_from_an_older_release_stops_and_names_the_shadow_a_person_has_to_update() {
    // The older release's whole shape:
    // the four fields,
    // and no tool name and no count.
    let marker: String = marker_for_a_child_of_this_process(STARTER_THE_RELEASED_CARGO_SHADOW);

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    assert!(stderr.contains("older release"), "stderr: {stderr}");
    // The line names the shadow that started this one,
    // which is the program to update.
    // This release cannot tell an older shadow of another tool from a loop of its own name,
    // and only the starter's identity says which it is.
    assert!(
        stderr.contains(STARTER_THE_RELEASED_CARGO_SHADOW),
        "the line does not name the shadow that started it: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

#[test]
fn a_marker_left_for_another_process_passes_and_its_count_goes_on() {
    // The marker names a process that is not this shadow and not its parent, as one a program the shadow's chain
    // started would hand it on: a `cargo` script that runs this shadow as a child of its own inherits the marker and
    // passes it on unchanged, so the process it names is one further up than the parent.
    let elsewhere: u32 = std::process::id() + 1;
    let marker: String = format!(
        "spawn {elsewhere} {} {STARTER_ANOTHER_TOOL} hop=5 tool=chromapm",
        birth_of(std::process::id())
    );

    let output: Output = run_in_its_own_folder(&marker, PASS_THROUGH_ARGUMENTS);

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    // The name the marker holds is not this process's to stop on, and the count is:
    // this start is the sixth of the chain the marker counts, so a ring that hands the marker on reaches the limit.
    assert!(
        the_marker_the_real_tool_was_started_with(&stdout)
            .ends_with(&format!(" {OWN_VERSION} hop=6 tool={TOOL}")),
        "the count of the chain this shadow sits in did not go on: {stdout}"
    );
}

/// What:
///     `const THE_FIXTURES_OWN_BOUND: u32 = MAX_ARRIVAL_HOPS + 4;` is how many starts the ring fixture allows before
///     it stops itself.
/// Why:
///     A test of a ring has to end even when the rule does not end it,
///     and it has to end with every process of the ring gone:
///     the fixture's own bound is what a run without the cap meets,
///     so that run fails on the assertions below instead of hanging the suite or leaving a ring behind.
///     Four past the limit is far enough that no other bound can be mistaken for the rule's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURES_OWN_BOUND = MAX_ARRIVAL_HOPS + 4;
/// ```
const THE_FIXTURES_OWN_BOUND: u32 = MAX_ARRIVAL_HOPS + 4;

#[test]
fn a_program_on_path_that_runs_this_shadow_as_a_child_ends_at_the_cap_with_the_line_the_rule_prints()
 {
    let root: tempfile::TempDir = scratch();
    let shadow_folder: PathBuf = root.path().join("shadow");
    let scripts: PathBuf = root.path().join("scripts");
    let real_folder: PathBuf = root.path().join("real");
    copy_program(&shadow_executable(), &shadow_folder.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&shadow_folder);
    write_real_script(&real_folder);
    fs::create_dir_all(&scripts).expect("make the folder");
    // One line per start of the program on PATH, with the marker it inherited, so the count comes from the runs themselves,
    // and the number of starts beside it, which the script reads and writes with the shell's own builtins: the shadow's
    // `PATH` here holds no `wc` to count with.
    let log: PathBuf = root.path().join("starts.txt");
    let counter: PathBuf = root.path().join("starts.number");
    // A `cargo` that runs this shadow as a child of its own, which is the hand-off no check of a file sees; its own bound
    // stands past the rule's, so a run the rule does not end stops here.
    let script: String = format!(
        "#!/bin/sh\nn=0\nif [ -f '{counter}' ]; then read -r n < '{counter}'; fi\nn=$((n + 1))\nprintf '%s\\n' \"$n\" > '{counter}'\nprintf 'start %s\\n' \"${{MONOCHROMATIC_SHADOW_STARTED_BY:-none}}\" >> '{log}'\nif [ \"$n\" -gt {bound} ]; then\n  printf 'the fixture ended a ring that did not end\\n' >&2\n  exit 1\nfi\n'{shadow}' \"$@\"\n",
        counter = counter.display(),
        log = log.display(),
        bound = THE_FIXTURES_OWN_BOUND,
        shadow = link.display(),
    );
    let written: PathBuf = scripts.join(TOOL);
    fs::write(&written, script).expect("write the script");
    fs::set_permissions(&written, fs::Permissions::from_mode(0o755)).expect("make it executable");

    let command: Command = command_with_arguments(
        &link,
        &[&shadow_folder, &scripts, &real_folder],
        PASS_THROUGH_ARGUMENTS,
    );
    let output: Output = finished(run_bounded(command));

    let starts: u32 = fs::read_to_string(&counter)
        .expect("read the number of starts")
        .trim()
        .parse()
        .expect("the number of starts is a number");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    // The fixture's own bound was not what ended the ring.
    assert!(
        !stderr.contains("the fixture ended a ring that did not end"),
        "the rule did not end the ring: {stderr}"
    );
    // The chain ended at its limit: the last start of the program on PATH is the one that reached the cap, and the shadow
    // it started is the one that stopped.
    assert_eq!(
        starts, MAX_ARRIVAL_HOPS,
        "the ring's starts on PATH: {starts}, stderr: {stderr}"
    );
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    // The process the marker names is one further up than this shadow's parent, and the line says so.
    assert!(
        stderr.contains("a program in between handed it the marker written by"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("has made as many shadow starts as one chain of starts may"),
        "stderr: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}
