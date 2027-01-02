//! Integration tests:
//! the built binary started as `pnpm` and as `pnpm-shadow`,
//! against a fake pnpm on PATH.
//! The loop guard's cap has its own controls here,
//! because the guard is the shim's own rule and its line is one a person reads:
//! a small shell forges the value with its own process id and then replaces itself with the shadow or stays as its
//! parent,
//! so each of the guard's two proofs is honoured by a real start,
//! and one control starts the same world one hop short of the cap to show which arm must differ.

use monochromatic_empty_home as _;

/// Includes the launcher arrangement from its own file in this test's folder.
#[path = "shim/launcher.rs"]
mod launcher;
/// Includes the world builder from its own file in this test's folder.
#[path = "shim/world.rs"]
mod world;

/// Includes the launcher-chain tests from their own file in this test's folder.
#[path = "shim/launcher_tests.rs"]
mod launcher_tests;
/// Imports the world builder and its constants.
use crate::world::{
    CLEAN,
    DISTINCT_EXIT_CODE,
    FAKE_MARKER,
    FIRST_TRIED_PATH,
    KILL_VARIABLE,
    LITERAL,
    SECOND_TRIED_PATH,
    SHADOW_BINARY,
    SIGTERM_NUMBER,
    World,
    a_path_whose_first_entry_is_not_text,
    a_pnpm_the_kernel_will_not_start,
    expected_version_line,
    make_world,
    path_of,
    run_shadow,
    run_shadow_limited,
    run_shadow_with_a_path_of_bytes,
    run_shadow_with_home,
    run_shadow_with_no_path,
    run_through_a_forged_guard,
    write_a_named_pipe,
    write_workspace,
};
/// Imports the exit code every start that was found and not started ends with,
/// so the expectation and the code cannot disagree.
use pnpm_shadow::constants::EXEC_FAILED_EXIT_CODE;
/// Imports the exit code the shadow uses when the search found no real pnpm.
use pnpm_shadow::constants::NOT_FOUND_EXIT_CODE;
/// Imports the two proofs a forged loop-guard value can carry.
use pnpm_shadow::guard::GuardKind;
/// Imports the loop guard's cap,
/// so a control says which hop count the cap is about without writing the number.
use pnpm_shadow::guard::MAX_HOPS;
/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports a trait that adds `as_bytes` to `OsStr`,
/// which lends the value's bytes without decoding them.
/// Why:
/// The bad `PATH` entry is built from the fixture's own folder bytes plus two bytes that are not text,
/// and that needs the folder's bytes themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node strings cannot hold bytes that are not valid text.
/// ```
use std::os::unix::ffi::OsStrExt;
/// Imports `.signal()` on an exit status.
use std::os::unix::process::ExitStatusExt;
/// Imports the owned path type,
/// which holds the program a control's parts name.
/// Why:
/// The refused start names the file the search chose,
/// and a control compares that name with the path it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has one string type for paths too.
/// ```
use std::path::PathBuf;
/// Imports the child-process builder.
use std::process::Command;

/// What:
/// `const GITIGNORE_FILE: &str = ".gitignore";` names the ignore file whose read state the advisory scan must survive.
/// Why:
/// The same name stands in the workspace fixture and in the failure's own message.
const GITIGNORE_FILE: &str = ".gitignore";

/// What:
/// `fn an_unreadable_gitignore_is_a_note_and_independent_commands_still_run_pnpm` is the control of issue 7178 at the
/// boundary a caller meets:
/// a workspace whose `.gitignore` is a named pipe,
/// a manifest with a literal version,
/// and a stand-in for the real pnpm behind the shadow's link.
/// Why:
/// The advisory walker opened `.gitignore` for reading without refusing a named pipe,
/// so the open waited for a writer and neither `pnpm pkg get name` nor `pnpm install` reached pnpm
/// (`README.md` promises a file that cannot be read becomes a note and never stops pnpm).
/// The run is bounded,
/// and every case must both show the advisory scan still found the literal version and let the stand-in run with its
/// arguments and status.
#[test]
fn an_unreadable_gitignore_is_a_note_and_independent_commands_still_run_pnpm() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    write_a_named_pipe(&world.workspace.join(GITIGNORE_FILE));
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);
    let cases: [(&[&str], &str); 2] = [
        (&["pkg", "get", "name"], "pkg get name"),
        (
            &["install", "--frozen-lockfile"],
            "install --frozen-lockfile",
        ),
    ];

    for (arguments, rendered) in cases {
        let output = run_shadow_limited(&world, &path, arguments, DISTINCT_EXIT_CODE);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_ne!(
            output.status.code(),
            Some(124),
            "{rendered} was still waiting on {GITIGNORE_FILE}: {stderr}"
        );
        assert_eq!(
            output.status.code(),
            Some(DISTINCT_EXIT_CODE),
            "{rendered} did not end with pnpm's status: {stderr}"
        );
        assert_eq!(
            stdout.trim_end(),
            format!("{FAKE_MARKER} {rendered}"),
            "{rendered}: the stand-in pnpm did not receive the caller's arguments"
        );
        assert!(
            stderr.contains("left-pad"),
            "{rendered}: the advisory scan no longer reports the literal version: {stderr}"
        );
        assert!(
            stderr.contains(GITIGNORE_FILE),
            "{rendered}: the unreadable ignore file is not named as a note: {stderr}"
        );
    }
}

#[test]
fn a_violation_warns_on_stderr_and_pnpm_runs_with_its_own_output_and_status() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(
        &world,
        &path,
        &["install", "--frozen-lockfile"],
        DISTINCT_EXIT_CODE,
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stdout.trim_end(),
        format!("{FAKE_MARKER} install --frozen-lockfile")
    );
    assert!(stderr.contains("warning:"), "{stderr}");
    // The wrapper names itself only after `--version` and `--help`, never in a warning.
    // A warning does name the file it is about, and the world can lie in a folder named after this package.
    let words: String = stderr
        .replace(&world.workspace.display().to_string(), "")
        .to_lowercase();
    assert!(!words.contains("shadow"), "{stderr}");
    assert!(stderr.contains("left-pad"));
    assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE));
}

#[test]
fn a_clean_workspace_is_silent_and_pnpm_runs() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(&world, &path, &["list"], 0);

    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} list")
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn version_prints_pnpms_own_stdout_and_the_notice_on_stderr() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for word in ["--version", "-v"] {
        // What: `Command::new` builds a start of the fake pnpm itself, without the shadow in front of it.
        // Why: The test compares the shadow's standard output against this same tool's output byte for byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const direct = spawnSync(join(world.fakeDirectory, 'pnpm'), [word], { cwd: world.workspace });
        // ```
        let direct = Command::new(world.fake_directory.join("pnpm"))
            .arg(word)
            .current_dir(&world.workspace)
            .env_clear()
            .output()
            .expect("run the fake pnpm directly");
        let shadowed = run_shadow(&world, &path, &[word], 0);
        // What: `assert_eq!` on the two byte vectors compares standard output exactly.
        // Why: The shadow must leave standard output byte for byte as the real tool wrote it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(shadowed.stdout.equals(direct.stdout)).toBe(true);
        // ```
        assert_eq!(shadowed.stdout, direct.stdout, "word {word}");
        // What: `String::from_utf8_lossy` borrows the standard error bytes as text.
        // Why: The notice is text and belongs on standard error, not on standard output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(shadowed.stderr.toString()).toBe(expectedVersionLine(world));
        // ```
        assert_eq!(
            String::from_utf8_lossy(&shadowed.stderr),
            expected_version_line(&world),
            "word {word}"
        );
    }
}

#[test]
fn help_prints_pnpms_own_stdout_and_a_section_naming_the_wrapper_on_stderr() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for word in ["--help", "-h", "help"] {
        // What: `Command::new` starts the fake pnpm with no shadow in front of it for the same word.
        // Why: Standard output must equal what the real tool prints for that help request.
        let direct = Command::new(world.fake_directory.join("pnpm"))
            .arg(word)
            .current_dir(&world.workspace)
            .env_clear()
            .output()
            .expect("run the fake pnpm directly");
        let output = run_shadow(&world, &path, &[word], 0);

        assert_eq!(
            output.stdout, direct.stdout,
            "word {word}: standard output must be the real tool's"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.starts_with(&format!("\n{}", expected_version_line(&world))),
            "word {word}: {stderr}"
        );
        assert!(stderr.contains("never blocks pnpm"), "word {word}");
    }
}

#[test]
fn a_commands_own_help_and_every_ordinary_run_print_exactly_pnpms_text() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let command_lines: [&[&str]; 3] = [&["install", "--help"], &["help", "install"], &["install"]];
    for command_line in command_lines {
        let output = run_shadow(&world, &path, command_line, 0);

        let expected = format!("{FAKE_MARKER} {}\n", command_line.join(" "));
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{command_line:?}"
        );
    }
}

#[test]
fn a_lone_version_or_help_word_does_no_scan_even_in_a_workspace_with_a_violation() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for word in ["--version", "-v", "--help", "-h", "help"] {
        let output = run_shadow(&world, &path, &[word], 0);

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.contains("left-pad") && !stderr.contains("warning:"),
            "word {word} must not scan: {stderr}"
        );
        assert!(
            stderr.contains("shadowing pnpm at"),
            "word {word} must print the notice on standard error: {stderr}"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("{FAKE_MARKER} {word}\n"),
            "word {word}"
        );
    }
}

#[test]
fn a_commands_own_help_does_no_scan_because_it_installs_nothing() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for command_line in [["install", "--help"], ["add", "-h"]] {
        let output = run_shadow(&world, &path, &command_line, 0);

        assert!(output.stderr.is_empty(), "{command_line:?} must not scan");
    }
}

#[test]
fn only_commands_that_resolve_or_change_dependencies_warn() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let warns: [&[&str]; 7] = [
        &["add", "x"],
        &["i"],
        &["update"],
        &["remove", "x"],
        &["--filter", "app", "add", "y"],
        &["-r", "install"],
        &["recursive", "install"],
    ];
    for command_line in warns {
        let output = run_shadow(&world, &path, command_line, 0);

        assert!(
            String::from_utf8_lossy(&output.stderr).contains("left-pad"),
            "{command_line:?} must warn"
        );
    }

    let silent: [&[&str]; 6] = [
        &["run", "build"],
        &["list"],
        &["root"],
        &["exec", "ls"],
        &["test"],
        &["--filter", "install", "list"],
    ];
    for command_line in silent {
        let output = run_shadow(&world, &path, command_line, 0);

        assert!(output.stderr.is_empty(), "{command_line:?} must not scan");
    }
}

/// What:
/// Run the built shim in one workspace and point pnpm at another by a relative link.
/// Why:
/// A scan of the caller misses an actual problem in the selected project and reports an unrelated one in reverse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = run(caller, ['--dir', '../other project', 'pkg', 'get', 'name']);
/// assert(answer.stderr.includes(realpath('../other project')) && answer.stdout === expected);
/// ```
#[test]
fn the_directory_option_selects_the_workspace_for_the_warning_and_reaches_pnpm_intact() {
    let caller = make_world();
    let target = make_world();
    let path = path_of(&[&caller.shadow_directory, &caller.fake_directory]);
    let directory = "../other project";
    std::os::unix::fs::symlink(&target.workspace, caller.workspace.join(directory))
        .expect("link the other workspace beside the caller");
    let root = target.workspace.canonicalize().expect("the target root");
    let absolute = root.to_str().expect("a text path");
    let lines: &[&[&str]] = &[
        &["--dir", directory, "pkg", "get", "name"],
        &["--dir=../other project", "install"],
        &["pkg", "get", "name", "-C", absolute],
        &["-C../other project", "add", "x"],
        &["-C=../other project", "patch-commit", "a.patch"],
        &["-rC", directory, "install"],
        &["-rC../other project", "pkg", "get", "name"],
    ];
    for (here, there) in [(CLEAN, LITERAL), (LITERAL, CLEAN)] {
        write_workspace(&caller, here);
        write_workspace(&target, there);
        for line in lines {
            let output = run_shadow(&caller, &path, line, DISTINCT_EXIT_CODE);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE), "{line:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                format!("{FAKE_MARKER} {}\n", line.join(" ")),
                "{line:?}"
            );
            if there == LITERAL {
                assert!(stderr.contains(absolute), "{line:?} {stderr}");
                assert!(stderr.contains("left-pad"), "{line:?} {stderr}");
            } else {
                assert!(stderr.is_empty(), "{line:?} {stderr}");
            }
        }
    }
}

/// An invalid directory belongs to pnpm's own diagnostic.
/// A script argument or filter value that looks like a directory option must leave the scan alone.
#[test]
fn the_directory_option_respects_value_boundaries_and_never_falls_back_on_bad_input() {
    let caller = make_world();
    write_workspace(&caller, LITERAL);
    let path = path_of(&[&caller.shadow_directory, &caller.fake_directory]);
    let invalid: &[&[&str]] = &[
        &["install", "--dir"],
        &["--dir=", "install"],
        &["install", "-C", "missing"],
        &["install", "-C", "package.json"],
        &["--dir", ".", "pkg", "get", "name", "-C."],
        &["install", "--dir", "--"],
    ];
    for line in invalid {
        let output = run_shadow(&caller, &path, line, DISTINCT_EXIT_CODE);
        assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE), "{line:?}");
        assert!(output.stderr.is_empty(), "{line:?} {:?}", output.stderr);
    }
    let ordinary: &[&[&str]] = &[
        &["install", "--", "-C", "missing"],
        &["--filter=--dir=missing", "install"],
        &["-F-Cmissing", "install"],
    ];
    for line in ordinary {
        let output = run_shadow(&caller, &path, line, 0);
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("left-pad"),
            "{line:?}"
        );
    }
}

#[test]
fn commands_that_edit_a_manifest_warn_and_read_only_commands_stay_silent() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let warns: [&[&str]; 6] = [
        &["pkg", "set", "dependencies.zod", "catalog:"],
        &["set-script", "build", "tsdown"],
        &["patch-commit", "patches/left-pad.patch"],
        &["-r", "pkg", "delete", "scripts.build"],
        &["--filter", "app", "set-script", "test", "vitest"],
        &["-C", ".", "patch-commit", "patches/left-pad.patch"],
    ];
    for command_line in warns {
        let output = run_shadow(&world, &path, command_line, 0);

        assert!(
            String::from_utf8_lossy(&output.stderr).contains("left-pad"),
            "{command_line:?} must warn"
        );
    }

    let silent: [&[&str]; 4] = [
        &["list"],
        &["why", "left-pad"],
        &["view", "left-pad"],
        &["--filter", "app", "list"],
    ];
    for command_line in silent {
        let output = run_shadow(&world, &path, command_line, 0);

        assert!(output.stderr.is_empty(), "{command_line:?} must not scan");
    }
}

#[test]
fn a_signal_that_kills_pnpm_reaches_the_caller_as_that_signal() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    // What: this start gets the world's own `HOME` and `XDG_RUNTIME_DIR` and nothing else of this test process's
    // environment, as every other run in this file does.
    // Why: a start makes its folder under one of those two, and either is the person's own when the test process's
    // values reach the child (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawn(join(world.shadowDirectory, 'pnpm'), ['install'], { cwd: world.workspace, clearEnv: true, env: { PATH: path, HOME: world.home, XDG_RUNTIME_DIR: world.runtime, KILL_VARIABLE: '1' } }).output();
    // ```
    let output = Command::new(world.shadow_directory.join("pnpm"))
        .arg("install")
        .current_dir(&world.workspace)
        .env_clear()
        .env("PATH", &path)
        .env("HOME", &world.home)
        .env("XDG_RUNTIME_DIR", &world.runtime)
        .env(KILL_VARIABLE, "1")
        .output()
        .expect("start the shadow");

    // The shadow replaced itself with pnpm, so the caller sees pnpm's own death by signal and no exit code.
    assert_eq!(output.status.signal(), Some(SIGTERM_NUMBER));
    assert_eq!(output.status.code(), None);
}

#[test]
fn a_failing_version_run_gets_no_notice() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(&world, &path, &["--version"], DISTINCT_EXIT_CODE);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{FAKE_MARKER} --version\n")
    );
    assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE));
}

#[test]
fn a_directory_outside_any_workspace_is_silent_and_pnpm_runs() {
    let world = make_world();
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(&world, &path, &["list"], 0);

    assert!(output.stderr.is_empty());
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn the_warning_repeats_on_every_run() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let first = run_shadow(&world, &path, &["install"], 0);
    let second = run_shadow(&world, &path, &["install"], 0);

    assert!(String::from_utf8_lossy(&first.stderr).contains("warning:"));
    assert_eq!(first.stderr, second.stderr);
}

#[test]
fn with_no_real_pnpm_on_path_it_exits_127_after_the_warning() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.shadow_directory]);

    let output = run_shadow(&world, &path, &["install"], 0);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("left-pad"));
    assert!(stderr.contains("no real pnpm found on PATH"));
    assert_eq!(output.status.code(), Some(127));
}

/// What:
/// `const EMPTY_ENTRY_FOLDER: &str = "entry-empty";` names the `PATH` folder a control below puts behind the shadow's
/// own link and leaves empty.
/// Why:
/// The reported run met a folder that exists and holds no `pnpm` at all,
/// which is a different fixture from a folder that is not there,
/// and the closing line of the warning has to be true in both.
const EMPTY_ENTRY_FOLDER: &str = "entry-empty";

/// What:
/// `fn an_empty_folder_behind_the_shadow(world: &World) -> PathBuf` makes a folder in the world's scratch root that
/// holds nothing,
/// and answers its path.
/// Why:
/// A lookup that passes the shadow's own link and then an empty folder finds no program,
/// so the warning a person sees there is followed by the shadow's own missing-tool line rather than by pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEmptyFolderBehindTheShadow = (world: World): string => { const folder = join(dirname(world.shadowDirectory), EMPTY_ENTRY_FOLDER); mkdirSync(folder, { recursive: true }); return folder; };
/// ```
fn an_empty_folder_behind_the_shadow(world: &World) -> PathBuf {
    // What: the folder sits beside the folder the shadow's own link is in, so the `PATH` a control builds is the
    //       world's whole list of entries and its scratch guard deletes this folder too.
    // Why: a folder made anywhere else would have to be removed by the test itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(dirname(world.shadowDirectory), EMPTY_ENTRY_FOLDER);
    // ```
    let folder: PathBuf = world
        .shadow_directory
        .parent()
        .expect("the shadow folder stands under the world folder")
        .join(EMPTY_ENTRY_FOLDER);
    std::fs::create_dir_all(&folder).expect("make an empty folder on PATH");
    // What: `folder` is handed back as the entry a `PATH` list names.
    // Why: the caller puts this one behind the shadow's own link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder;
    // ```
    return folder;
}

/// What:
/// `fn the_warning_makes_no_promise_of_a_start_when_the_search_finds_no_pnpm()` is the control of the reported run:
/// a pnpm workspace holding one literal version,
/// a `PATH` of this shadow's own link and then a folder that holds nothing,
/// and the words the shadow prints before it says no real pnpm was found.
/// Why:
/// The warning promised `pnpm runs anyway` and `pnpm runs next with its own arguments and its own exit status`,
/// and both lines preceded the missing-tool line and status `127`
/// (measured 2026-12-11T21:14:00-05:00 against the release binary of commit `c86c932603`).
/// A reader who acts on that advice is told a command ran that never started,
/// so this control fails unless the warning states the conditional instead.
#[test]
fn the_warning_makes_no_promise_of_a_start_when_the_search_finds_no_pnpm() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let empty: PathBuf = an_empty_folder_behind_the_shadow(&world);
    let path: String = path_of(&[&world.shadow_directory, &empty]);

    let output = run_shadow(&world, &path, &["install"], 0);
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert!(
        stderr.contains("left-pad"),
        "the warning stopped naming the finding: {stderr}"
    );
    // What: the two sentences the warning used to promise with, which a command that never started contradicts.
    // Why: the whole point of this control is that neither promise survives this state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).not.toContain('runs anyway');
    // expect(stderr).not.toContain('pnpm runs next with its own arguments and its own exit status');
    // ```
    assert!(
        !stderr.contains("runs anyway"),
        "the warning still promises that pnpm runs: {stderr}"
    );
    assert!(
        !stderr.contains("pnpm runs next with its own arguments and its own exit status"),
        "the warning still promises a start with pnpm's own arguments and status: {stderr}"
    );
    assert!(
        stderr.contains("If pnpm starts,"),
        "the warning needs to leave room for a failed start: {stderr}"
    );
    assert!(
        stderr.contains("no real pnpm found on PATH"),
        "the missing-tool line is gone: {stderr}"
    );
    assert_eq!(
        output.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "the command did not end with the status of a search that found nothing: {stderr}"
    );
    assert!(
        output.stdout.is_empty(),
        "something of pnpm ran and printed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// `fn the_warning_says_what_a_started_pnpm_gets_and_pnpm_keeps_its_own_status()` is the other arm of the same
/// control:
/// the same workspace and warning with a stand-in real pnpm behind the shadow's link on `PATH`.
/// Why:
/// The corrected closing line may only narrow the promise to the case where a real pnpm is found and started,
/// so this arm shows that a found pnpm still receives the caller's arguments untouched and keeps its own status.
/// Without it a warning that promised nothing at all would pass the arm above.
#[test]
fn the_warning_says_what_a_started_pnpm_gets_and_pnpm_keeps_its_own_status() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path: String = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(
        &world,
        &path,
        &["install", "--frozen-lockfile"],
        DISTINCT_EXIT_CODE,
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert!(
        stderr.contains("left-pad"),
        "the warning stopped naming the finding: {stderr}"
    );
    assert!(
        stderr.contains("advice only"),
        "the closing line no longer says the warning is advice: {stderr}"
    );
    assert!(
        stderr.contains("your original arguments and returns its own exit status"),
        "the closing line does not say what a start of pnpm gets: {stderr}"
    );
    assert!(
        !stderr.contains("runs anyway"),
        "the warning still promises that pnpm runs without naming when: {stderr}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} install --frozen-lockfile"),
        "the real pnpm did not receive the caller's arguments untouched"
    );
    assert_eq!(
        output.status.code(),
        Some(DISTINCT_EXIT_CODE),
        "the caller did not see pnpm's own exit status: {stderr}"
    );
}

/// What:
/// `fn a_pnpm_the_kernel_will_not_start_is_refused_on_every_word()` is issue 6759's control,
/// run through the built binary:
/// the only `pnpm` behind the shadow on `PATH` is an empty file of mode `0755`,
/// whose bytes are neither a program header nor an interpreter line.
/// Why:
/// The shadow reached the kernel through a call that answers `ENOEXEC` by running the file with `/bin/sh`,
/// so the same file behaved differently by the word it was given:
/// an ordinary verb was run by the shell and ended `0`,
/// while `--version` was refused with `Exec format error` and status `126`
/// (measured 2026-12-11T11:43:33-05:00 on this branch's release binary).
/// Both words must be refused the same way,
/// and the refusal has to name the file and the kernel's own answer,
/// so this control reads one ordinary verb and one flag whose request keeps the shadow alive.
#[test]
fn a_pnpm_the_kernel_will_not_start_is_refused_on_every_word() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let no_format: PathBuf = a_pnpm_the_kernel_will_not_start(&world);
    let path: String = path_of(&[&world.shadow_directory, &no_format]);
    let program: PathBuf = no_format.join("pnpm");

    // What: the two words are the two start sites: `list` replaces the shadow with pnpm, and `--version` runs it as a
    //       child because the notice follows pnpm's own text.
    // Why: a control over one site alone would pass with the other one still running the file through `/bin/sh`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const words of [['list'], ['--version']]) { const output = runShadow(world, path, words, DISTINCT_EXIT_CODE); /* ... */ }
    // ```
    for words in [&["list"][..], &["--version"][..]] {
        let output = run_shadow(&world, &path, words, DISTINCT_EXIT_CODE);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        assert_eq!(
            output.status.code(),
            Some(EXEC_FAILED_EXIT_CODE),
            "{words:?} was not refused with the status of a program that could not be started: {stderr}"
        );
        assert!(
            stderr.contains(&format!(
                "pnpm-shadow: could not start {}: ",
                program.display()
            )),
            "{words:?} printed no part naming the file the search chose: {stderr}"
        );
        // What: `Exec format error (os error 8)` is the kernel's own answer for a file it does not recognise, and
        //       `8` is `ENOEXEC`.
        // Why: the status alone would also fit a refusal that said something else happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toContain('Exec format error (os error 8)');
        // ```
        assert!(
            stderr.contains("Exec format error (os error 8)"),
            "{words:?} does not carry the kernel's own answer: {stderr}"
        );
        assert!(
            output.stdout.is_empty(),
            "{words:?} let something run and print: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

#[test]
fn started_under_its_own_name_it_answers_version_and_help_and_runs_no_pnpm() {
    let world = make_world();
    write_workspace(&world, LITERAL);
    let path = path_of(&[&world.fake_directory]);

    // What: both starts get the world's own `HOME` and `XDG_RUNTIME_DIR`, and `env_clear` drops the rest.
    // Why: a version or help request is the one route that waits for pnpm and leaves a notice marker in the runtime
    // folder, so a runtime folder of the person's would be written by this test (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { PATH: path, HOME: world.home, XDG_RUNTIME_DIR: world.runtime };
    // const version = spawn(SHADOW_BINARY, ['--version'], { cwd: world.workspace, clearEnv: true, env }).output();
    // const help = spawn(SHADOW_BINARY, ['--help'], { cwd: world.workspace, clearEnv: true, env }).output();
    // ```
    let version = Command::new(SHADOW_BINARY)
        .arg("--version")
        .current_dir(&world.workspace)
        .env_clear()
        .env("PATH", &path)
        .env("HOME", &world.home)
        .env("XDG_RUNTIME_DIR", &world.runtime)
        .output()
        .expect("start the shadow");
    let help = Command::new(SHADOW_BINARY)
        .arg("--help")
        .current_dir(&world.workspace)
        .env_clear()
        .env("PATH", &path)
        .env("HOME", &world.home)
        .env("XDG_RUNTIME_DIR", &world.runtime)
        .output()
        .expect("start the shadow");

    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
    assert!(String::from_utf8_lossy(&help.stdout).contains("Shadows pnpm"));
    assert!(version.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&help.stdout).contains(FAKE_MARKER));
}

/// What:
/// `fn runs_the_real_tool_behind_a_path_entry_that_is_not_valid_text()` is issue 6751's first control,
/// run through the built binary:
/// `PATH`'s first entry ends in the bytes `\xff\xfe`,
/// the shadow's link stands behind it,
/// and the fake real pnpm behind that.
/// Why:
/// A `PATH` is bytes,
/// and a shell skips an entry it cannot use and runs the tool from the rest of the list
/// (measured on this host 2026-12-01T07:45-05:00:
/// `/bin/sh -c 'pnpm list'` on such a list ran the stand-in and ended 0).
/// The shadow used to read the whole value as text,
/// fail,
/// and answer that no real pnpm was on `PATH` with status 127.
/// The tool behind the entry must therefore run with its own standard output,
/// standard error and status,
/// compared byte for byte with a direct run of it.
#[test]
fn runs_the_real_tool_behind_a_path_entry_that_is_not_valid_text() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let rest: String = path_of(&[&world.shadow_directory, &world.fake_directory]);

    // What:     `world.workspace.as_os_str().as_bytes().to_vec()` lends the workspace folder's own bytes and copies
    // them into a growable buffer, and `extend_from_slice(b"/nowhere-\xff\xfe")` appends one folder name whose last two
    // bytes are not valid UTF-8.
    // Why:      The bad entry shares the fixture's absolute prefix, so it is one entry of this world and no other,
    // and this workstation's file system refuses such a name, so no folder of that name exists: the bytes are the case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const badEntry: Buffer = Buffer.concat([Buffer.from(workspaceFolder), Buffer.from('/nowhere-\xff\xfe')]);
    // ```
    let mut bad_entry: Vec<u8> = world.workspace.as_os_str().as_bytes().to_vec();
    bad_entry.extend_from_slice(b"/nowhere-\xff\xfe");
    let path = a_path_whose_first_entry_is_not_text(&bad_entry, &rest);

    let through_shadow = run_shadow_with_a_path_of_bytes(&world, &path, &["list"], 0);
    // What:     `Command::new(...)` builds a start of the fake pnpm by its whole path, `.arg("list")` hands it the
    // same one word, and `env_clear()` empties its environment; `.output()` runs it and captures the three answers.
    // Why:      The shadow's answer must be the tool's own answer, so the test compares against the tool itself and
    // not against words written here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = spawnSync(fakePnpmPath, ['list'], { env: {} });
    // ```
    let direct = Command::new(world.fake_directory.join("pnpm"))
        .arg("list")
        .env_clear()
        .output()
        .expect("run the fake pnpm directly");

    let stderr = String::from_utf8_lossy(&through_shadow.stderr).to_string();
    assert_eq!(
        through_shadow.status.code(),
        direct.status.code(),
        "the shadow's status differs from the tool's: {stderr}"
    );
    assert_eq!(
        String::from_utf8_lossy(&through_shadow.stdout),
        String::from_utf8_lossy(&direct.stdout),
        "the shadow's output differs from the tool's: {stderr}"
    );
    assert_eq!(
        String::from_utf8_lossy(&through_shadow.stderr),
        String::from_utf8_lossy(&direct.stderr),
        "the shadow printed something of its own: {stderr}"
    );
}

/// What:
/// `fn an_unset_path_says_the_variable_is_missing()` is issue 6751's second control,
/// run through the built binary:
/// the shadow starts with no `PATH` variable at all,
/// and the same command runs once `PATH` is set again.
/// Why:
/// The absent variable used to be read as the empty text,
/// so the shadow answered with the line for a missing tool,
/// which sent a person to fix a variable that is not there.
/// The line has to name the state instead,
/// and the status stays the one a shell gives a command it cannot find
/// (127).
/// The second half is the positive control:
/// the same fixture and the same word,
/// with `PATH` put back,
/// runs the tool.
#[test]
fn an_unset_path_says_the_variable_is_missing() {
    let world = make_world();
    write_workspace(&world, CLEAN);

    let without_path = run_shadow_with_no_path(&world, &["list"], 0);
    let stderr = String::from_utf8_lossy(&without_path.stderr).to_string();

    assert_eq!(without_path.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(
        stderr.contains("PATH is not set"),
        "the line does not name the missing variable: {stderr}"
    );
    assert!(
        stderr.contains("pnpm"),
        "the line does not name the tool that was looked for: {stderr}"
    );
    assert!(
        !stderr.contains("no real pnpm found on PATH"),
        "the line sends the reader to fix a PATH that is not there: {stderr}"
    );

    let path: String = path_of(&[&world.shadow_directory, &world.fake_directory]);
    let with_path = run_shadow(&world, &path, &["list"], 0);

    assert_eq!(with_path.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&with_path.stdout),
        format!("{FAKE_MARKER} list\n")
    );
    assert!(with_path.stderr.is_empty());
}

/// What:
/// `fn the_hop_limit_stop() -> String` is the whole text the loop guard's cap prints:
/// the line naming the hop count and the paths the chain already tried,
/// then the part that says what the status means.
/// Why:
/// Both lines are what a person reads,
/// so both are written out here rather than built by a function of the crate:
/// a control that called the crate's own builder would pass with the words changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theHopLimitStop = (): string =>
///   `pnpm-shadow: stopped after ${MAX_HOPS} hops: the pnpm found on PATH keeps leading back to this shadow (tried ${FIRST_TRIED_PATH}, ${SECOND_TRIED_PATH})\n` +
///   `pnpm-shadow: exit status: pnpm-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of pnpm's own, and nothing of pnpm ran\n`;
/// ```
fn the_hop_limit_stop() -> String {
    // What:     The tried paths are joined with a comma and a space, which is the join the shadow writes.
    // Why:      Two paths pin the join as well as the words around it, and no path here is opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tried = [FIRST_TRIED_PATH, SECOND_TRIED_PATH].join(', ');
    // ```
    let tried: String = format!("{FIRST_TRIED_PATH}, {SECOND_TRIED_PATH}");
    let stop: String = format!(
        "pnpm-shadow: stopped after {MAX_HOPS} hops: the pnpm found on PATH keeps leading back to this shadow (tried {tried})\n"
    );
    // What:     The second line is the third part of a refused start, word for word.
    // Why:      The cap ends a run with the same status a refused start does (`EXEC_FAILED_EXIT_CODE`), and the number
    //           has to be explained where a person meets it (finding L-3 of the read of 0.1.3-alpha.7).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = `pnpm-shadow: exit status: ...\n`;
    // ```
    let status: String = format!(
        "pnpm-shadow: exit status: pnpm-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a \
         program that was found but could not be started; the command you ran therefore reports \
         {EXEC_FAILED_EXIT_CODE}, not an exit status of pnpm's own, and nothing of pnpm ran\n"
    );
    return format!("{stop}{status}");
}

/// What:
/// `fn the_hop_limit_stops_a_pass_through_run_that_reached_the_cap_with_a_guard_of_its_own()` reaches the loop guard's
/// cap through the built binary at the start site that replaces the shadow with pnpm:
/// a small shell writes a guard naming its own process id and `exec`s the shadow,
/// so the shadow is the very process the guard was left for.
/// Why:
/// `src/shim.rs` ended that start with one bare sentence and no word about the status it returns,
/// so a person who saw `126` had to look the number up (finding L-3 of the second read of 0.1.3-alpha.7).
/// The words are read as text off standard error,
/// and the status is read from the constants the code exits with.
#[test]
fn the_hop_limit_stops_a_pass_through_run_that_reached_the_cap_with_a_guard_of_its_own() {
    let world = make_world();
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_through_a_forged_guard(
        &world,
        &path,
        GuardKind::Exec,
        MAX_HOPS,
        &["run", "task"],
        DISTINCT_EXIT_CODE,
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert_eq!(stderr, the_hop_limit_stop(), "{stderr}");
    // What:     An empty standard output is the proof that nothing of pnpm ran.
    // Why:      The stop is a refusal, and a refusal that printed the fake's line would be no refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.stdout).toBe('');
    // ```
    assert!(
        output.stdout.is_empty(),
        "the real pnpm ran: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// `fn the_hop_limit_stops_a_version_run_that_reached_the_cap_through_its_parents_guard()` reaches the same cap at the
/// start site that runs pnpm as a child:
/// the shell keeps itself in place as the shadow's parent,
/// writes the guard with its own process id,
/// and hands the child's status on.
/// Why:
/// The guard's spawn proof is a different branch of the same line,
/// and a control over the exec proof alone would pass with that branch left unbound.
#[test]
fn the_hop_limit_stops_a_version_run_that_reached_the_cap_through_its_parents_guard() {
    let world = make_world();
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_through_a_forged_guard(
        &world,
        &path,
        GuardKind::Spawn,
        MAX_HOPS,
        &["--version"],
        DISTINCT_EXIT_CODE,
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert_eq!(stderr, the_hop_limit_stop(), "{stderr}");
    assert!(
        output.stdout.is_empty(),
        "the real pnpm ran: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
/// `fn one_hop_below_the_cap_still_starts_the_real_pnpm()` starts the same world with a guard one hop short of the cap
/// and reads the fake pnpm's own output and status.
/// Why:
/// The two controls above prove what the cap prints,
/// not that the line is about the cap:
/// a guard that was never honoured,
/// or a shadow that refused every guarded start,
/// would satisfy them.
/// This is the arm that must differ,
/// and `MAX_HOPS - 1` is the hop count on the other side of the comparison.
#[test]
fn one_hop_below_the_cap_still_starts_the_real_pnpm() {
    let world = make_world();
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_through_a_forged_guard(
        &world,
        &path,
        GuardKind::Exec,
        MAX_HOPS - 1,
        &["run", "task"],
        DISTINCT_EXIT_CODE,
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE), "{stderr}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{FAKE_MARKER} run task\n")
    );
    assert!(
        stderr.is_empty(),
        "a guarded start that is under the cap met a line: {stderr}"
    );
}

/// What:
///  Both start paths hand pnpm the canonical spelling of the workspace's `storeDir` when the home
///  directory is reached through a symbolic link.
/// Why:
///  pnpm computes relative workspace links from the spelled store path,
///  so a logical home spelling leaves broken links;
///  no root environment variable supplies the canonical path any more.
#[test]
fn both_start_paths_supply_the_canonical_store_directory_from_the_workspace_yaml() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    std::fs::write(
        world.workspace.join("pnpm-workspace.yaml"),
        "catalog:\n  x: '>=1.0.0'\npackages: []\nstoreDir: ${HOME}/.local/share/pnpm/store\n",
    )
    .expect("write workspace with a store directory");
    let logical_home: PathBuf = world
        .workspace
        .parent()
        .expect("the workspace stands under the world folder")
        .join("home-through-a-link");
    std::os::unix::fs::symlink(&world.home, &logical_home).expect("link the logical home");
    let physical_home: PathBuf =
        std::fs::canonicalize(&world.home).expect("resolve the fixture home");
    let expected_store: String = physical_home
        .join(".local/share/pnpm/store")
        .display()
        .to_string();
    let expected_line: String = format!("store={expected_store}\n");
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for arguments in [&["install"][..], &["--version"][..]] {
        let output =
            run_shadow_with_home(&world, &logical_home, &path, arguments, DISTINCT_EXIT_CODE);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE), "{stdout}");
        assert!(
            stdout.contains(&expected_line),
            "{arguments:?} must receive the canonical store path {expected_store}; got {stdout}"
        );
    }
}

/// A catalog reference with no entry in the workspace catalog warns on standard error,
/// names the manifest,
/// the package and the catalog,
/// and pnpm still runs.
#[test]
fn a_missing_catalog_entry_warns_and_pnpm_runs() {
    let world = make_world();
    std::fs::write(
        world.workspace.join("pnpm-workspace.yaml"),
        "packages: []\n",
    )
    .expect("write workspace without a catalog entry");
    std::fs::write(
        world.workspace.join("package.json"),
        r#"{ "dependencies": { "fast-xml-parser": "catalog:" } }"#,
    )
    .expect("write manifest");
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let output = run_shadow(&world, &path, &["install"], 0);

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("warning:"), "{stderr}");
    assert!(stderr.contains("package.json"), "{stderr}");
    assert!(stderr.contains("fast-xml-parser"), "{stderr}");
    assert!(stderr.contains("catalog 'default'"), "{stderr}");
    assert_eq!(
        stdout.trim_end(),
        format!("{FAKE_MARKER} install"),
        "the shadow still ran pnpm"
    );
    assert_eq!(output.status.code(), Some(0));
}
