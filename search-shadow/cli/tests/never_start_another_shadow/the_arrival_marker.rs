//! What:
//! The arrival stop:
//! the marker a shadow leaves in the environment of the program it starts,
//! the line printed when a shadow finds it was left for this very process or its direct parent,
//! and the cases that pass.
//! Why:
//! No check of a file sees what a script or a launcher with no record does,
//! so a start that a shadow makes is shown by the start itself.
//! A marker left for anyone else (a script the real tool runs,
//! a process number the kernel reused) is ignored,
//! and a shadow that was started this way prints one line and does nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const marker = 'spawn ' + process.pid + ' ' + birthOf(process.pid)
//!   + ' monochromatic-search-shadow 0.0.0 hop=1 tool=grep';
//! assert(runBounded(grepOf(first, [first, real], { env: { MONOCHROMATIC_SHADOW_STARTED_BY: marker } })).status === 2);
//! ```

/// Imports the file-system module that writes the stand-in script and reads `/proc`.
use std::fs;

/// Imports the borrowed path type used to name the copied programs.
use std::path::Path;

/// Imports the owned path type one test keeps the shadow link in.
use std::path::PathBuf;

/// Imports the command type a test adds the marker to.
use std::process::Command;

/// Imports the number of shadow starts one chain of starts may make,
/// so the case at the limit is built from the constant the code checks against.
use search_shadow::shadow_identity::MAX_ARRIVAL_HOPS;

/// Imports the fixtures,
/// the marker's variable name and the deadline this part of the rule runs on
/// (the parent module defines each of them).
use super::{
    ARRIVAL_VARIABLE,
    OWN_VERSION,
    SHADOW_EXECUTABLE,
    command_for,
    copy_of_another_version,
    copy_program,
    finished,
    link_as,
    run_bounded,
    scratch,
    write_real_script,
};

#[test]
fn a_script_that_starts_the_other_shadow_stops_on_arrival_with_one_line_and_a_non_zero_status() {
    let root = scratch();
    let (first, second, scripts) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("scripts"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    copy_of_another_version(&second.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    link_as(&second, "grep");
    // No test of the script's bytes can tell that it leads to a shadow: only the start itself shows it.
    // A test starts this script as the real tool, so a child process writes it (issue 6527).
    crate::through_a_child_process::write_program(
        scripts.join("grep").as_path(),
        format!(
            "#!/bin/sh\nexec '{}' \"$@\"\n",
            second.join("grep").display()
        )
        .as_bytes(),
    );

    // The script comes after the first shadow on PATH and the second shadow's link is out of PATH: the script is the real tool the first one finds.
    let output = finished(run_bounded(command_for(
        &link,
        &[&first, &scripts],
        &["needle", "haystack"],
    )));

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(
        stderr.trim_end().lines().count(),
        1,
        "the stop is one line: {stderr}"
    );
    assert!(stderr.contains("started by"), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// The start time of a process,
/// as `/proc/<pid>/stat` field 22 says it (the test reads it the way the arrival marker does).
fn birth_of(pid: u32) -> String {
    let text: String = fs::read_to_string(format!("/proc/{pid}/stat")).expect("read the stat file");
    let after_name: &str = text
        .rsplit_once(')')
        .expect("the name ends with a bracket")
        .1;
    return after_name
        .split_whitespace()
        .nth(19)
        .expect("field 22")
        .to_string();
}

#[test]
fn an_arrival_marker_left_for_the_direct_parent_stops_the_shadow_and_one_left_for_anyone_else_does_not()
 {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    write_real_script(&real, "grep");
    let own_pid: u32 = std::process::id();

    // A start by this process: the shadow's parent is the process that wrote the marker, so it was started by a shadow.
    let mut for_parent: Command = command_for(&link, &[&first, &real], &["needle", "haystack"]);
    for_parent.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {own_pid} {} monochromatic-search-shadow 0.0.0 hop=1 tool=grep",
            birth_of(own_pid)
        ),
    );
    let stopped = finished(run_bounded(for_parent));
    assert_eq!(
        stopped.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&stopped.stderr)
    );

    // A marker that names another process, as one a real tool's own script inherits: ignored, the real tool runs.
    let mut for_someone_else: Command =
        command_for(&link, &[&first, &real], &["needle", "haystack"]);
    for_someone_else.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {} {} monochromatic-search-shadow 0.0.0 hop=1 tool=grep",
            own_pid + 1,
            birth_of(own_pid)
        ),
    );
    let passed = finished(run_bounded(for_someone_else));
    assert!(
        passed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&passed.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&passed.stdout),
        "REAL grep needle haystack\n"
    );

    // The right process number with another birth identity is a reused number: ignored.
    let mut reused: Command = command_for(&link, &[&first, &real], &["needle", "haystack"]);
    reused.env(
        ARRIVAL_VARIABLE,
        format!("spawn {own_pid} 1 monochromatic-search-shadow 0.0.0 hop=1 tool=grep"),
    );
    let passed_again = finished(run_bounded(reused));
    assert!(
        passed_again.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&passed_again.stderr)
    );
}

#[test]
fn a_marker_naming_another_tool_of_the_family_stops_only_when_its_names_keep_changing_too_long() {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    write_real_script(&real, "grep");
    let own_pid: u32 = std::process::id();

    // A script that runs `grep` handed this shadow the name `egrep`: the real grep must run.
    let mut other_name: Command = command_for(&link, &[&first, &real], &["needle", "haystack"]);
    other_name.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {own_pid} {} monochromatic-search-shadow 0.0.0 hop=1 tool=egrep",
            birth_of(own_pid)
        ),
    );
    let passed = finished(run_bounded(other_name));
    assert!(
        passed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&passed.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&passed.stdout),
        "REAL grep needle haystack\n"
    );

    // A chain whose names keep changing stops at its limit, in one line, with the reason named.
    let mut too_long: Command = command_for(&link, &[&first, &real], &["needle", "haystack"]);
    too_long.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {own_pid} {} monochromatic-search-shadow 0.0.0 hop={} tool=egrep",
            birth_of(own_pid),
            MAX_ARRIVAL_HOPS
        ),
    );
    let stopped = finished(run_bounded(too_long));
    let stderr: String = String::from_utf8_lossy(&stopped.stderr).to_string();
    assert_eq!(stopped.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("has made as many shadow starts as one chain of starts may"),
        "{stderr}"
    );
    // The marker holds `egrep`, and this shadow runs as `grep`: the line names the tool the start before this one
    // looked up, and the programs of that name (finding M3 of the second pass read of `0.2.3-alpha.4`).
    assert!(stderr.contains("the real `egrep`"), "{stderr}");
    assert!(stderr.contains("called `egrep`"), "{stderr}");
    // A chain a person meant to run is told the cap, the variable the count rides in, and the way past it (finding M2).
    assert!(
        stderr.contains(&format!("may make {MAX_ARRIVAL_HOPS}")),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!("env --unset={ARRIVAL_VARIABLE}")),
        "{stderr}"
    );
    assert!(stopped.stdout.is_empty(), "the real tool must not have run");
}

#[test]
fn a_marker_from_an_older_release_with_no_tool_name_stops_the_shadow() {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    write_real_script(&real, "grep");
    let own_pid: u32 = std::process::id();

    // What an older release writes: the mode, the process, its birth identity and the identity text, and nothing more.
    let mut older: Command = command_for(&link, &[&first, &real], &["needle", "haystack"]);
    older.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {own_pid} {} monochromatic-search-shadow 0.2.2",
            birth_of(own_pid)
        ),
    );
    let stopped = finished(run_bounded(older));
    let stderr: String = String::from_utf8_lossy(&stopped.stderr).to_string();
    assert_eq!(stopped.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
    assert!(stderr.contains("older release"), "{stderr}");
    assert!(stopped.stdout.is_empty(), "the real tool must not have run");
}

#[test]
fn a_marker_left_for_another_process_passes_and_its_count_goes_on() {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    // The stand-in real tool prints the marker it was started with, so the count of this chain is read from the start
    // itself and not from the code that writes it.
    crate::through_a_child_process::write_program(
        real.join("grep").as_path(),
        b"#!/bin/sh\nprintf 'MARKER %s\\n' \"$MONOCHROMATIC_SHADOW_STARTED_BY\"\n",
    );

    // A marker for process 1 with birth identity 1 names no process this start can be: process 1 is the init process,
    // whose birth identity is not 1, and it is neither this process nor its parent. Its count sits one below the limit,
    // as the marker a program the chain started would hand on does.
    let mut for_someone_else: Command =
        command_for(&link, &[&first, &real], &["needle", "haystack"]);
    for_someone_else.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn 1 1 monochromatic-search-shadow 0.0.0 hop={} tool=egrep",
            MAX_ARRIVAL_HOPS - 1
        ),
    );
    let passed = finished(run_bounded(for_someone_else));
    let stderr: String = String::from_utf8_lossy(&passed.stderr).to_string();
    assert_eq!(passed.status.code(), Some(0), "stderr: {stderr}");

    // The name the marker holds is not this start's to stop on, and the count is: this start is the one the chain's count
    // reaches the limit with, so a ring that hands the marker on ends here rather than never.
    let stdout: String = String::from_utf8_lossy(&passed.stdout).to_string();
    assert!(
        stdout.contains(&format!("hop={MAX_ARRIVAL_HOPS} tool=grep")),
        "the count of the chain this start sits in did not go on: {stdout}"
    );
    assert!(
        !stdout.contains(&format!("hop=1 tool=grep")),
        "the chain's count started again at one: {stdout}"
    );
}

#[test]
fn gnu_egrep_and_fgrep_run_their_search_through_the_shadowed_grep() {
    let root = scratch();
    let (shadow, real) = (root.path().join("shadow"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &shadow.join("search-shadow"));
    link_as(&shadow, "grep");
    write_real_script(&real, "grep");
    // GNU's `/usr/bin/egrep` and `/usr/bin/fgrep`, both four lines: they say the name is obsolescent on standard error
    // and hand the search to `grep`, which PATH resolves to the shadow's own link (a stand-in for the installed script,
    // written from the installed `/usr/bin/egrep` and `/usr/bin/fgrep`).
    for (name, flavour) in [("egrep", "E"), ("fgrep", "F")] {
        crate::through_a_child_process::write_program(
            real.join(name).as_path(),
            format!(
                "#!/bin/sh\ncmd=${{0##*/}}\necho \"$cmd: warning: $cmd is obsolescent; using grep -{flavour}\" >&2\nexec grep -{flavour} \"$@\"\n"
            )
            .as_bytes(),
        );
    }

    for (name, flavour) in [("egrep", "E"), ("fgrep", "F")] {
        let link: PathBuf = link_as(&shadow, name);
        let output = finished(run_bounded(command_for(
            &link,
            &[&shadow, &real],
            &["needle", "haystack"],
        )));
        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(output.status.code(), Some(0), "{name} stderr: {stderr}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("REAL grep -{flavour} needle haystack\n"),
            "{name} stderr: {stderr}"
        );
        assert!(
            stderr.starts_with(&format!("{name}: warning: {name} is obsolescent")),
            "the real tool's own warning passes through untouched: {stderr}"
        );
        assert!(
            !stderr.contains("stopped at once"),
            "{name} was stopped as if it were a loop: {stderr}"
        );
    }
}

#[test]
fn a_ring_of_scripts_that_hands_the_search_to_another_name_ends_at_the_hop_limit() {
    let root = scratch();
    let (shadow, real) = (root.path().join("shadow"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &shadow.join("search-shadow"));
    let first: PathBuf = link_as(&shadow, "egrep");
    link_as(&shadow, "fgrep");
    // Two stand-in real tools that hand the search to the other name, so no start repeats the name before it: only
    // the count of shadow starts ends this ring.
    for (name, other) in [("egrep", "fgrep"), ("fgrep", "egrep")] {
        crate::through_a_child_process::write_program(
            real.join(name).as_path(),
            format!(
                "#!/bin/sh\nexec '{}' \"$@\"\n",
                shadow.join(other).display()
            )
            .as_bytes(),
        );
    }

    let output = finished(run_bounded(command_for(
        &first,
        &[&shadow, &real],
        &["needle", "haystack"],
    )));
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("has made as many shadow starts as one chain of starts may"),
        "{stderr}"
    );
    // The way past the cap is on this line too, which is the stop a ring through a program in between meets.
    assert!(
        stderr.contains(&format!("env --unset={ARRIVAL_VARIABLE}")),
        "the way past the cap is not named: {stderr}"
    );
    assert!(
        output.stdout.is_empty(),
        "the real tool must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn an_egrep_version_request_adds_one_line_beside_the_real_tools_output() {
    let root = scratch();
    let (shadow, real) = (root.path().join("shadow"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &shadow.join("search-shadow"));
    let first: PathBuf = link_as(&shadow, "egrep");
    link_as(&shadow, "grep");
    write_real_script(&real, "grep");
    crate::through_a_child_process::write_program(
        real.join("egrep").as_path(),
        b"#!/bin/sh\ncmd=${0##*/}\necho \"$cmd: warning: $cmd is obsolescent; using grep -E\" >&2\nexec grep -E \"$@\"\n",
    );

    let output = finished(run_bounded(command_for(
        &first,
        &[&shadow, &real],
        &["--version"],
    )));
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    // The real tool's own output on standard output, and on standard error its warning followed by the one line of the
    // shadow the user started: the shadow the script reached adds none.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "REAL grep -E --version\n",
        "stderr: {stderr}"
    );
    assert_eq!(
        stderr,
        format!(
            "egrep: warning: egrep is obsolescent; using grep -E\nsearch-shadow {}, shadowing egrep at {}\n",
            OWN_VERSION,
            real.join("egrep").display()
        )
    );
}

/// What:
/// The ring a `grep` script on `PATH` makes when it runs this shadow as a child of its own,
/// which is the hand-off no check of a file sees.
/// Why:
/// The marker names the process the shadow started,
/// and the shadow the script starts is a process past it:
/// measured 2026-11-30T21:12:58-05:00 against the built shadow without this round's change,
/// such a script made the shadow start itself 31 times before the scope it ran in refused another process,
/// and the ring's own bound is what a run without the cap meets here.
#[test]
fn a_program_on_path_that_runs_this_shadow_as_a_child_ends_at_the_cap_with_the_line_the_rule_prints()
 {
    let root = scratch();
    let (first, scripts, real) = (
        root.path().join("first"),
        root.path().join("scripts"),
        root.path().join("real"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join("search-shadow"));
    let link: PathBuf = link_as(&first, "grep");
    write_real_script(&real, "grep");
    fs::create_dir_all(&scripts).expect("make the folder");
    // One line per start of the program on PATH, with the marker it inherited, so the count comes from the runs themselves,
    // and the number of starts beside it, which the script reads and writes with the shell's own builtins.
    let log: PathBuf = root.path().join("starts.txt");
    let counter: PathBuf = root.path().join("starts.number");
    // The fixture's own bound stands past the rule's cap, so a run the rule does not end stops here.
    let fixture_bound: u32 = MAX_ARRIVAL_HOPS + 4;
    // A `grep` that runs this shadow as a child of its own, written by a child process because a test starts it.
    let script: String = format!(
        "#!/bin/sh\nn=0\nif [ -f '{counter}' ]; then read -r n < '{counter}'; fi\nn=$((n + 1))\nprintf '%s\\n' \"$n\" > '{counter}'\nprintf 'start %s\\n' \"${{MONOCHROMATIC_SHADOW_STARTED_BY:-none}}\" >> '{log}'\nif [ \"$n\" -gt {bound} ]; then\n  printf 'the fixture ended a ring that did not end\\n' >&2\n  exit 1\nfi\n'{shadow}' \"$@\"\n",
        counter = counter.display(),
        log = log.display(),
        bound = fixture_bound,
        shadow = link.display(),
    );
    crate::through_a_child_process::write_program(
        scripts.join("grep").as_path(),
        script.as_bytes(),
    );

    let command: Command = command_for(&link, &[&first, &scripts, &real], &["needle", "haystack"]);
    let output = finished(run_bounded(command));

    let starts: u32 = fs::read_to_string(&counter)
        .expect("read the number of starts")
        .trim()
        .parse()
        .expect("the number of starts is a number");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !stderr.contains("the fixture ended a ring that did not end"),
        "the rule did not end the ring: {stderr}"
    );
    assert_eq!(
        starts, MAX_ARRIVAL_HOPS,
        "the ring's starts on PATH: {starts}, stderr: {stderr}"
    );
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("a program in between handed it the marker written by"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("has made as many shadow starts as one chain of starts may"),
        "stderr: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}
