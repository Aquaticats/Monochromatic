//! Integration tests:
//! the built binary started as `pnpm` and as `pnpm-shadow`,
//! against a fake pnpm on PATH.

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
    KILL_VARIABLE,
    LITERAL,
    SHADOW_BINARY,
    SIGTERM_NUMBER,
    a_path_whose_first_entry_is_not_text,
    expected_version_line,
    make_world,
    path_of,
    run_shadow,
    run_shadow_with_a_path_of_bytes,
    run_shadow_with_no_path,
    write_workspace,
};
/// Imports the exit code the shadow uses when the search found no real pnpm.
use pnpm_shadow::constants::NOT_FOUND_EXIT_CODE;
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
/// Imports the child-process builder.
use std::process::Command;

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
    assert!(stderr.contains("warning:"));
    // The wrapper names itself only after `--version` and `--help`, never in a warning.
    assert!(!stderr.contains("pnpm-shadow"));
    assert!(!stderr.to_lowercase().contains("shadow"));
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
fn version_prints_pnpms_text_then_one_line_naming_the_wrapper_and_the_real_pnpm() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    let long = run_shadow(&world, &path, &["--version"], 0);
    let short = run_shadow(&world, &path, &["-v"], 0);

    let expected_long = format!("{FAKE_MARKER} --version\n{}", expected_version_line(&world));
    let expected_short = format!("{FAKE_MARKER} -v\n{}", expected_version_line(&world));
    assert_eq!(String::from_utf8_lossy(&long.stdout), expected_long);
    assert_eq!(String::from_utf8_lossy(&short.stdout), expected_short);
    assert!(long.stderr.is_empty());
}

#[test]
fn help_prints_pnpms_text_then_a_section_naming_the_wrapper() {
    let world = make_world();
    write_workspace(&world, CLEAN);
    let path = path_of(&[&world.shadow_directory, &world.fake_directory]);

    for word in ["--help", "-h", "help"] {
        let output = run_shadow(&world, &path, &[word], 0);

        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with(&format!("{FAKE_MARKER} {word}\n\n")),
            "word {word}"
        );
        assert!(
            stdout.contains(&expected_version_line(&world)),
            "word {word}"
        );
        assert!(stdout.contains("never blocks pnpm"), "word {word}");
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

        assert!(output.stderr.is_empty(), "word {word} must not scan");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("shadowing pnpm at"),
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

    let output = run_shadow(&world, &path, &["help"], 0);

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
