//! What:
//!  Runs the rented machine shell lines through a real shell with stand-in programs.
//! Why:
//!  fixture equality locks the text,
//!  while these controls measure that `sh`,
//!  `bash`,
//!  `tar`,
//!  `touch` and the scripts still read the words and files as intended.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync('sh', ['-c', guestCommandLine(...)], { env });
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::guest_options_command_line::guest_command_line;
use git_policy_cli_container_tests::remote_machine_action_words::{
    CHANGED_SOURCES_LINE_START,
    RentedAction,
    action_words_line_of,
    cargo_words_of,
};
use git_policy_cli_container_tests::remote_machine_log_pages::{
    PAGE_END_MARKER,
    samples_read_line_of,
    tail_line_of,
};
use git_policy_cli_container_tests::remote_machine_script::{
    TreeManifestFiles,
    tree_manifest_adoption_line_of,
    tree_manifest_files_of,
    tree_steps_lines_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    ACCOUNT_WORDS,
    CHECK_PROGRAM_WORDS,
    RENTED_GATE_CHECK_TASKS,
    RENTED_GATE_CHECKS_LOG,
    check_path_assignment,
    check_source_name_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_scripts::checks_script_of;
use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
use git_policy_cli_container_tests::remote_verdict_verdict::checks_answer_lines_of;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
use tempfile::TempDir;

/// What:
///  Makes one disposable scratch folder under the package target folder.
/// Why:
///  the host's temp folder is not used for fixture input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempDisposable(join(packageRoot, 'target', 'rented-shell-script-tests', prefix));
/// ```
fn scratch_dir(prefix: &str) -> TempDir {
    // `base` is the shared scratch parent under the crate target folder.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("rented-shell-script-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// What:
///  Writes one stand-in program with owner-only executable mode.
/// Why:
///  the shell test starts the stand-in by name from its private search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(programs, name), text, { mode: 0o700 });
/// ```
fn write_program(
    directory: &Path,
    name: &str,
    text: &str,
) -> PathBuf {
    // `path` is the stand-in's file path inside the fixture programs folder.
    let path: PathBuf = directory.join(name);
    fs::write(path.as_path(), text).expect("stand-in writes");
    // `mode` sets the executable owner-only permission bits.
    let mut mode = fs::metadata(path.as_path())
        .expect("stand-in metadata reads")
        .permissions();
    mode.set_mode(0o700);
    fs::set_permissions(path.as_path(), mode).expect("stand-in is executable");
    return path;
}

/// What:
///  Runs one shell command line and returns its status and both streams.
/// Why:
///  every shell control asserts the shell status and exactly what it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = spawnSync('sh', ['-c', line], { encoding: 'utf8', env });
/// return { status: run.status, stdout: run.stdout, stderr: run.stderr };
/// ```
fn run_shell(
    program: &str,
    line: &str,
    path_env: Option<&str>,
) -> (i32, String, String) {
    // `command` is the shell process with the shell program selected.
    let mut command = Command::new(program);
    command.arg("-c").arg(line);
    if let Some(path_value) = path_env {
        command.env("PATH", path_value);
    }
    // `output` is the shell's captured status and streams.
    let output = command.output().expect("shell starts");
    return (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    );
}

/// What:
///  Builds the environment where the fixture `hostname` and `cargo` programs are first.
/// Why:
///  the real guest command line checks hostname and then starts cargo by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${programs}:${process.env.PATH ?? ''}`;
/// ```
fn fixture_path(programs: &Path) -> String {
    // `inherited` is this process's current search path.
    let inherited: String = std::env::var("PATH").unwrap_or_default();
    return format!("{}:{inherited}", programs.to_string_lossy());
}

/// What:
///  Runs one action's cargo words through the guest command line and returns cargo's arguments.
/// Why:
///  the real shell must hand cargo each quoted word whole and only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandLine = guestCommandLine({ name, timeoutMilliseconds, script: actionWordsLineOf({ words }), backend });
/// const received = spawnSync('sh', ['-c', commandLine], { env }).stdout.split('\0').slice(0, -1);
/// ```
fn cargo_arguments_of(
    words: &[String],
    programs: &Path,
    machine_name: &str,
) -> Vec<String> {
    // `backend` is the libvirt backend whose hostname is the machine's own name.
    let backend = guest_backend_of(GuestBackendKind::Libvirt);
    // `line` is the whole guest command line the machine's shell reads.
    let line: String = guest_command_line(
        machine_name,
        70_000,
        action_words_line_of(words).as_str(),
        &backend,
    );
    // `path_value` puts the fixture stand-ins before every system program.
    let path_value: String = fixture_path(programs);
    let (status, stdout, stderr) = run_shell("sh", line.as_str(), Some(path_value.as_str()));
    assert_eq!(status, 0, "shell said {stderr}");
    assert_eq!(stderr, "");
    // `parts` splits the NUL-separated printed arguments.
    let mut parts: Vec<String> = stdout.split('\0').map(str::to_owned).collect();
    let _trailing_empty = parts.pop();
    return parts;
}

/// What:
///  Creates the stand-in `hostname` and `cargo` programs for cargo-argument controls.
/// Why:
///  the guest line checks hostname and prints cargo's arguments NUL-terminated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeProgram('hostname', `#!/bin/sh\nprintf '%s\\n' rented-machine-fixture\n`);
/// await writeProgram('cargo', `#!/bin/sh\nprintf '%s\\000' "$@"\n`);
/// ```
fn cargo_stand_ins(scratch: &TempDir) -> (PathBuf, String) {
    // `programs` is the folder holding both executable stand-ins.
    let programs: PathBuf = scratch.path().join("programs");
    fs::create_dir_all(programs.as_path()).expect("programs folder is made");
    // `machine_name` is the fixture hostname the stand-in answers.
    let machine_name: &str = "rented-machine-fixture";
    let _hostname = write_program(
        programs.as_path(),
        "hostname",
        format!("#!/bin/sh\nprintf '%s\\n' {machine_name}\n").as_str(),
    );
    let _cargo = write_program(
        programs.as_path(),
        "cargo",
        "#!/bin/sh\nprintf '%s\\000' \"$@\"\n",
    );
    return (programs, machine_name.to_owned());
}

/// What:
///  Checks every action's default fail mode and each hostile filter reaches cargo whole.
/// Why:
///  the machine's shell must not split,
///  drop or execute a filter word before cargo sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(received).toEqual(['nextest', ..., '--no-fail-fast']);
/// expect(received.at(-1)).toBe("a'b");
/// ```
#[test]
fn cargo_arguments_keep_fail_modes_and_hostile_filters_as_whole_words() {
    // `scratch` holds the fixture stand-ins.
    let scratch = scratch_dir("cargo-arguments-");
    let (programs, machine_name) = cargo_stand_ins(&scratch);
    for action in [RentedAction::Test, RentedAction::TestBinary] {
        // `words` is the action line cargo receives without caller filters.
        let words: Vec<String> = cargo_words_of(action, &[]);
        // `received` is what cargo got after the shell quoted the line.
        let received: Vec<String> =
            cargo_arguments_of(words.as_slice(), programs.as_path(), machine_name.as_str());
        assert_eq!(received.len(), words.len() - 1, "{action:?}");
        assert_eq!(received, words[1..], "{action:?}");
        let fail_mode_at: usize = received
            .iter()
            .position(|word| return word == "--no-fail-fast")
            .expect("default fail mode arrives");
        assert!(fail_mode_at < action.words().len() - 1, "{action:?}");
        // `fail_words` asks the caller's --fail-fast to replace the default.
        let fail_words: Vec<String> = cargo_words_of(action, &[String::from("--fail-fast")]);
        // `fail_received` is cargo's arguments for that request.
        let fail_received: Vec<String> = cargo_arguments_of(
            fail_words.as_slice(),
            programs.as_path(),
            machine_name.as_str(),
        );
        let modes: Vec<&String> = fail_received
            .iter()
            .filter(|word| {
                return word.as_str() == "--fail-fast" || word.as_str() == "--no-fail-fast";
            })
            .collect();
        assert_eq!(modes, vec![&String::from("--fail-fast")], "{action:?}");
        assert!(
            fail_received
                .iter()
                .position(|word| return word == "--fail-fast")
                .expect("fail fast")
                < action.words().len() - 1,
            "{action:?}"
        );
    }
    // A caller-supplied --no-fail-fast stands once and a trailing filter stays a filter.
    let repeated_words: Vec<String> = cargo_words_of(
        RentedAction::Test,
        &[
            String::from("--no-fail-fast"),
            String::from("worktree_clone"),
        ],
    );
    let repeated_received: Vec<String> = cargo_arguments_of(
        repeated_words.as_slice(),
        programs.as_path(),
        machine_name.as_str(),
    );
    let repeated_modes: Vec<&String> = repeated_received
        .iter()
        .filter(|word| return word.as_str() == "--fail-fast" || word.as_str() == "--no-fail-fast")
        .collect();
    assert_eq!(repeated_modes, vec![&String::from("--no-fail-fast")]);
    assert_eq!(
        repeated_received.last().map(String::as_str),
        Some("worktree_clone")
    );
    // Check and clippy lines carry no fail mode at all.
    for action in [RentedAction::Check, RentedAction::Clippy] {
        let words: Vec<String> = cargo_words_of(action, &[]);
        let received: Vec<String> =
            cargo_arguments_of(words.as_slice(), programs.as_path(), machine_name.as_str());
        assert!(
            !received
                .iter()
                .any(|word| return word == "--fail-fast" || word == "--no-fail-fast"),
            "{action:?}"
        );
    }
    // `planted_path` is the scratch file a semicolon or substitution filter must not create.
    let planted_path: PathBuf = scratch.path().join("planted-by-a-filter");
    let planted_text: String = planted_path.to_string_lossy().into_owned();
    let semicolon_word: String = format!("a; touch {planted_text}");
    let substitution_word: String = format!("$(touch {planted_text})");
    let hostile_words: Vec<String> = vec![
        String::from("a'b"),
        String::from("worktree::clone a b"),
        semicolon_word,
        String::from("first\nsecond"),
        String::from("worktree_*"),
        substitution_word,
        String::from("${HOME}"),
        String::from("a\\b"),
        String::from("\"a\""),
    ];
    for planted in hostile_words {
        let words: Vec<String> = cargo_words_of(RentedAction::Test, std::slice::from_ref(&planted));
        let received: Vec<String> =
            cargo_arguments_of(words.as_slice(), programs.as_path(), machine_name.as_str());
        assert_eq!(received.len(), words.len() - 1, "word {planted:?}");
        assert_eq!(
            received.last().map(String::as_str),
            Some(planted.as_str()),
            "word {planted:?}"
        );
        assert_eq!(
            received[..received.len() - 1],
            words[1..words.len() - 1],
            "word {planted:?}"
        );
    }
    // Two filters each holding a space remain two separate arguments.
    let two_filters: [String; 2] = [String::from("one two"), String::from("three four")];
    let two_words: Vec<String> = cargo_words_of(RentedAction::Test, &two_filters);
    let two_received: Vec<String> = cargo_arguments_of(
        two_words.as_slice(),
        programs.as_path(),
        machine_name.as_str(),
    );
    assert_eq!(
        two_received.get(two_received.len().saturating_sub(2)..),
        Some(&two_filters[..])
    );
    assert!(
        !planted_path.exists(),
        "a quoted filter executed its command"
    );
}

/// What:
///  Checks the samples read line's shell reads a fixture samples file whole.
/// Why:
///  `mvm exec` hands the line to a shell,
///  which must return the file and no error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = lineInTheMachineFolder({ line: samplesReadLineOf(), guestPath: samplesFile, machineFolder });
/// expect(ran.status).toBe(0);
/// expect(ran.stdout).toBe(samples);
/// ```
#[test]
fn samples_read_line_reads_the_machine_samples_file_through_sh() {
    // `scratch` holds the fixture samples file.
    let scratch = scratch_dir("samples-line-");
    // `samples_path` is the fixture file standing in for the machine's samples file.
    let samples_path: PathBuf = scratch.path().join("meminfo-used-mib");
    // `samples` is the exact samples content.
    let samples: &str = "1024\n2048\n";
    fs::write(samples_path.as_path(), samples).expect("samples file writes");
    // `line` is the real read line with the machine path pointed at the fixture file.
    let line: String = samples_read_line_of().replace(
        git_policy_cli_container_tests::remote_machine_layout::RENTED_MEMORY_SAMPLES_FILE,
        samples_path.to_string_lossy().as_ref(),
    );
    let (status, stdout, stderr) = run_shell("sh", line.as_str(), None);
    assert_eq!(status, 0);
    assert_eq!(stderr, "");
    assert_eq!(stdout, samples);
}

/// What:
///  Checks the log tail line's shell reads unprinted fixture lines and appends the marker.
/// Why:
///  the follower parses the page marker from the shell's exact output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = lineInTheMachineFolder({ line: tailLineOf({ logPath, fromLine: 2 }), guestPath: logPath, machineFolder });
/// expect(ran.stdout).toBe(`${LOG_LINES.slice(1).join('')}${PAGE_END_MARKER}`);
/// ```
#[test]
fn tail_line_reads_unprinted_lines_and_its_marker_through_sh() {
    // `scratch` holds the fixture log file.
    let scratch = scratch_dir("tail-line-");
    // `log_guest_path` is the machine path the tail line names.
    let log_guest_path: &str = "/mnt/shared/rented-action-clippy-fixture.log";
    // `log_host_path` is the fixture file standing in for that machine path.
    let log_host_path: PathBuf = scratch.path().join("rented-action-clippy-fixture.log");
    // `lines` are the log's three fixture lines.
    let lines: [&str; 3] = ["compiling one\n", "compiling two\n", "finished\n"];
    fs::write(log_host_path.as_path(), lines.concat()).expect("log file writes");
    // `line` is the real tail line with the machine path pointed at the fixture file.
    let line: String = tail_line_of(log_guest_path, 2)
        .replace(log_guest_path, log_host_path.to_string_lossy().as_ref());
    let (status, stdout, stderr) = run_shell("sh", line.as_str(), None);
    assert_eq!(status, 0);
    assert_eq!(stderr, "");
    assert_eq!(stdout, format!("{}{PAGE_END_MARKER}", lines[1..].concat()));
}

/// What:
///  Creates one fixture machine root,
///  worktree and archive path for tree-step controls.
/// Why:
///  the script's deletion and unpack lines run against disposable paths instead of a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using tree = await mkdtempDisposable(...);
/// const machineRoot = join(tree.path, 'machine');
/// const worktree = join(tree.path, 'worktree');
/// ```
fn tree_fixture(prefix: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    // `scratch` holds every folder of one tree-step scenario.
    let scratch = scratch_dir(prefix);
    // `machine_root` is the folder standing in for the machine's home.
    let machine_root: PathBuf = scratch.path().join("machine");
    // `worktree` is the source tree the archive is made from.
    let worktree: PathBuf = scratch.path().join("worktree");
    fs::create_dir_all(machine_root.as_path()).expect("machine root is made");
    fs::create_dir_all(worktree.join("src").as_path()).expect("worktree src is made");
    fs::write(worktree.join("src").join("a.rs"), "one\n").expect("a.rs writes");
    fs::write(worktree.join("src").join("b.rs"), "two\n").expect("b.rs writes");
    // `archive_path` is where the archive the steps unpack is written.
    let archive_path: PathBuf = scratch.path().join("subject.tar.gz");
    return (scratch, machine_root, worktree, archive_path);
}

/// What:
///  Builds a new gzipped archive of the fixture worktree.
/// Why:
///  each scenario changes the worktree and re-archives before the tree steps run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync('tar', ['--create', '--gzip', '--file', archivePath, '--directory', worktree, 'src']);
/// ```
fn archive_worktree(
    worktree: &Path,
    archive_path: &Path,
) {
    // `output` is the tar command's captured status and streams.
    let output = Command::new("tar")
        .args([
            "--create",
            "--gzip",
            "--file",
            archive_path.to_string_lossy().as_ref(),
            "--directory",
            worktree.to_string_lossy().as_ref(),
            "src",
        ])
        .output()
        .expect("tar starts");
    assert_eq!(
        output.status.code(),
        Some(0),
        "tar said {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///  Runs the real tree-steps shell lines and optional adoption line with `set -eu`.
/// Why:
///  the scenario measures the status and lines the machine's shell writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = ['set -eu', ...treeStepsLinesOf(...), ...(adopt ? [adoptionLine] : [])].join('\n');
/// const run = spawnSync('sh', ['-c', program], { encoding: 'utf8' });
/// ```
fn run_tree_steps(
    machine_root: &Path,
    archive_path: &Path,
    action: RentedAction,
    adopt: bool,
) -> (i32, String) {
    // `lines` are the tree steps followed by the adoption line when requested.
    let mut lines: Vec<String> = vec![String::from("set -eu")];
    lines.extend(tree_steps_lines_of(
        machine_root.to_string_lossy().as_ref(),
        archive_path.to_string_lossy().as_ref(),
        action,
        None,
    ));
    if adopt {
        lines.push(tree_manifest_adoption_line_of(
            machine_root.to_string_lossy().as_ref(),
            action,
        ));
    }
    // `program` is the whole shell program.
    let program: String = lines.join("\n");
    let (status, stdout, stderr) = run_shell("sh", program.as_str(), None);
    return (status, format!("{stdout}{stderr}"));
}

/// What:
///  Returns the changed-sources line the tree steps printed.
/// Why:
///  every tree scenario asserts what the call says about changed sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.split('\n').find((line) => line.startsWith(CHANGED_SOURCES_LINE_START));
/// ```
fn changed_sources_line(output: &str) -> String {
    // `found` is the first line carrying the changed-sources marker.
    let found: Option<&str> = output
        .split('\n')
        .find(|line| return line.starts_with(CHANGED_SOURCES_LINE_START));
    return found.expect("changed sources line exists").to_owned();
}

/// What:
///  Sets one file's modification time to whole seconds since the Unix epoch.
/// Why:
///  archive entries keep whole seconds,
///  and the scenarios need a controlled older time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await utimes(path, new Date(seconds * 1000), new Date(seconds * 1000));
/// ```
fn set_mtime_seconds(
    path: &Path,
    seconds: u64,
) {
    // `output` is GNU touch's captured result.
    let output = Command::new("touch")
        .args([
            "--date",
            format!("@{seconds}").as_str(),
            path.to_string_lossy().as_ref(),
        ])
        .output()
        .expect("touch starts");
    assert_eq!(
        output.status.code(),
        Some(0),
        "touch said {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///  Returns one file's modification time in whole seconds since the Unix epoch.
/// Why:
///  the time assertions compare archive seconds rather than nanosecond precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.floor((await stat(path)).mtimeMs / 1000);
/// ```
fn mtime_seconds(path: &Path) -> u64 {
    // `time` is the file's modification instant.
    let time = fs::metadata(path)
        .expect("fixture file metadata reads")
        .modified()
        .expect("mtime reads");
    return time
        .duration_since(UNIX_EPOCH)
        .expect("mtime after epoch")
        .as_secs();
}

/// What:
///  Returns one file's modification time in nanoseconds since the Unix epoch.
/// Why:
///  comparing a freshly touched file with a build output written moments before needs sub-second order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await stat(path)).mtimeMs * 1e6;
/// ```
fn mtime_nanos(path: &Path) -> u128 {
    // `time` is the file's modification instant.
    let time = fs::metadata(path)
        .expect("fixture file metadata reads")
        .modified()
        .expect("mtime reads");
    return time
        .duration_since(UNIX_EPOCH)
        .expect("mtime after epoch")
        .as_nanos();
}

/// What:
///  Runs each tree-steps scenario through the real shell and checks the times and lines.
/// Why:
///  the harness proves changed files get a usable time,
///  unchanged files keep theirs,
///  and a refused escaped name ends nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const call = runTheTreeSteps({ fixture });
/// expect(call.status).toBe(0);
/// ```
#[test]
fn tree_steps_shell_lines_preserve_times_and_report_changed_sources() {
    // Scenario one: the first unpack names every file new and gives them this unpack's time.
    let (_first_scratch, first_machine, first_worktree, first_archive) =
        tree_fixture("tree-first-");
    archive_worktree(first_worktree.as_path(), first_archive.as_path());
    // `first_started` is the epoch second before the first tree steps run.
    let first_started: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_secs();
    let (first_status, first_output) = run_tree_steps(
        first_machine.as_path(),
        first_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(first_status, 0, "{first_output}");
    assert!(changed_sources_line(first_output.as_str()).contains("every file"));
    assert!(mtime_seconds(first_machine.join("repository/src/a.rs").as_path()) >= first_started);
    // Scenario two: changed source while an earlier build ran gets a time newer than the build output.
    let (second_scratch, second_machine, second_worktree, second_archive) =
        tree_fixture("tree-changed-build-");
    archive_worktree(second_worktree.as_path(), second_archive.as_path());
    assert_eq!(
        run_tree_steps(
            second_machine.as_path(),
            second_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let second_build_output: PathBuf = second_scratch.path().join("dep-info-of-the-build");
    fs::write(second_build_output.as_path(), "").expect("build output writes");
    fs::write(
        second_worktree.join("src/a.rs"),
        "one changed while the build ran\n",
    )
    .expect("changed source writes");
    let second_old: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_secs()
        .saturating_sub(3_600);
    set_mtime_seconds(second_worktree.join("src/a.rs").as_path(), second_old);
    archive_worktree(second_worktree.as_path(), second_archive.as_path());
    let (second_status, second_output) = run_tree_steps(
        second_machine.as_path(),
        second_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(second_status, 0, "{second_output}");
    assert!(
        mtime_nanos(second_machine.join("repository/src/a.rs").as_path())
            > mtime_nanos(second_build_output.as_path())
    );
    // Scenario three: changed source is named, then unchanged tree says none changed.
    let (_named_scratch, named_machine, named_worktree, named_archive) =
        tree_fixture("tree-named-");
    archive_worktree(named_worktree.as_path(), named_archive.as_path());
    assert_eq!(
        run_tree_steps(
            named_machine.as_path(),
            named_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    fs::write(named_worktree.join("src/a.rs"), "one changed\n").expect("changed source writes");
    archive_worktree(named_worktree.as_path(), named_archive.as_path());
    let (named_status, named_output) = run_tree_steps(
        named_machine.as_path(),
        named_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(named_status, 0, "{named_output}");
    let named_line: String = changed_sources_line(named_output.as_str());
    assert!(named_line.contains("src/a.rs"));
    assert!(!named_line.contains("src/b.rs"));
    let (unchanged_status, unchanged_output) = run_tree_steps(
        named_machine.as_path(),
        named_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(unchanged_status, 0, "{unchanged_output}");
    assert!(changed_sources_line(unchanged_output.as_str()).contains("none"));
    // Scenario four: untouched file keeps the last unpack time and stays older than the build output.
    let (untouched_scratch, untouched_machine, untouched_worktree, untouched_archive) =
        tree_fixture("tree-untouched-");
    archive_worktree(untouched_worktree.as_path(), untouched_archive.as_path());
    assert_eq!(
        run_tree_steps(
            untouched_machine.as_path(),
            untouched_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let untouched_build_output: PathBuf = untouched_scratch.path().join("dep-info-of-the-build");
    fs::write(untouched_build_output.as_path(), "").expect("build output writes");
    assert_eq!(
        run_tree_steps(
            untouched_machine.as_path(),
            untouched_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let untouched_arrived: u64 =
        mtime_seconds(untouched_machine.join("repository/src/b.rs").as_path());
    let untouched_written: u64 = mtime_seconds(untouched_worktree.join("src/b.rs").as_path());
    assert!(
        mtime_nanos(untouched_machine.join("repository/src/b.rs").as_path())
            < mtime_nanos(untouched_build_output.as_path())
    );
    assert_eq!(untouched_arrived, untouched_written);
    // Scenario five: added file is named and gets this unpack's time.
    let (added_scratch, added_machine, added_worktree, added_archive) = tree_fixture("tree-added-");
    archive_worktree(added_worktree.as_path(), added_archive.as_path());
    assert_eq!(
        run_tree_steps(
            added_machine.as_path(),
            added_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let added_build_output: PathBuf = added_scratch.path().join("dep-info-of-the-build");
    fs::write(added_build_output.as_path(), "").expect("build output writes");
    fs::write(added_worktree.join("src/added.rs"), "three\n").expect("added source writes");
    set_mtime_seconds(
        added_worktree.join("src/added.rs").as_path(),
        added_old_seconds(),
    );
    archive_worktree(added_worktree.as_path(), added_archive.as_path());
    let (added_status, added_output) = run_tree_steps(
        added_machine.as_path(),
        added_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(added_status, 0, "{added_output}");
    assert!(changed_sources_line(added_output.as_str()).contains("src/added.rs"));
    assert!(
        mtime_nanos(added_machine.join("repository/src/added.rs").as_path())
            > mtime_nanos(added_build_output.as_path())
    );
    // Scenario six: deleted file ends zero and names no source changed.
    let (_deleted_scratch, deleted_machine, deleted_worktree, deleted_archive) =
        tree_fixture("tree-deleted-");
    archive_worktree(deleted_worktree.as_path(), deleted_archive.as_path());
    assert_eq!(
        run_tree_steps(
            deleted_machine.as_path(),
            deleted_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    fs::remove_file(deleted_worktree.join("src/a.rs").as_path()).expect("source removes");
    archive_worktree(deleted_worktree.as_path(), deleted_archive.as_path());
    let (deleted_status, deleted_output) = run_tree_steps(
        deleted_machine.as_path(),
        deleted_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(deleted_status, 0, "{deleted_output}");
    assert!(changed_sources_line(deleted_output.as_str()).contains("none"));
    // Scenario seven: action that never built this tree gives source time again on another action.
    let (action_scratch, action_machine, action_worktree, action_archive) =
        tree_fixture("tree-other-action-");
    archive_worktree(action_worktree.as_path(), action_archive.as_path());
    assert_eq!(
        run_tree_steps(
            action_machine.as_path(),
            action_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let action_build_output: PathBuf = action_scratch.path().join("dep-info-of-the-build");
    fs::write(action_build_output.as_path(), "").expect("build output writes");
    fs::write(
        action_worktree.join("src/a.rs"),
        "one changed before test\n",
    )
    .expect("changed source writes");
    set_mtime_seconds(
        action_worktree.join("src/a.rs").as_path(),
        added_old_seconds(),
    );
    archive_worktree(action_worktree.as_path(), action_archive.as_path());
    assert_eq!(
        run_tree_steps(
            action_machine.as_path(),
            action_archive.as_path(),
            RentedAction::Test,
            true
        )
        .0,
        0
    );
    let (other_action_status, other_action_output) = run_tree_steps(
        action_machine.as_path(),
        action_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(other_action_status, 0, "{other_action_output}");
    assert!(changed_sources_line(other_action_output.as_str()).contains("src/a.rs"));
    assert!(
        mtime_nanos(action_machine.join("repository/src/a.rs").as_path())
            > mtime_nanos(action_build_output.as_path())
    );
    // Scenario eight: action ending before adopting the comparison leaves the change for the next call.
    let (adopt_scratch, adopt_machine, adopt_worktree, adopt_archive) =
        tree_fixture("tree-no-adopt-");
    archive_worktree(adopt_worktree.as_path(), adopt_archive.as_path());
    assert_eq!(
        run_tree_steps(
            adopt_machine.as_path(),
            adopt_archive.as_path(),
            RentedAction::Check,
            true
        )
        .0,
        0
    );
    let _adopt_scratch_keep = adopt_scratch.path();
    fs::write(
        adopt_worktree.join("src/a.rs"),
        "one changed while failed\n",
    )
    .expect("changed source writes");
    archive_worktree(adopt_worktree.as_path(), adopt_archive.as_path());
    let (no_adopt_status, no_adopt_output) = run_tree_steps(
        adopt_machine.as_path(),
        adopt_archive.as_path(),
        RentedAction::Check,
        false,
    );
    assert_eq!(no_adopt_status, 0, "{no_adopt_output}");
    let (next_status, next_output) = run_tree_steps(
        adopt_machine.as_path(),
        adopt_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(next_status, 0, "{next_output}");
    assert!(changed_sources_line(next_output.as_str()).contains("src/a.rs"));
    // Scenario nine: escaped sha256sum name refuses nonzero and names the reason.
    let (_escaped_scratch, escaped_machine, escaped_worktree, escaped_archive) =
        tree_fixture("tree-escaped-");
    fs::write(escaped_worktree.join("src/a\\b.rs"), "one\n").expect("escaped name writes");
    archive_worktree(escaped_worktree.as_path(), escaped_archive.as_path());
    let (escaped_status, escaped_output) = run_tree_steps(
        escaped_machine.as_path(),
        escaped_archive.as_path(),
        RentedAction::Check,
        true,
    );
    assert_eq!(escaped_status, 1, "{escaped_output}");
    assert!(
        escaped_output.contains("sha256sum writes escaped"),
        "{escaped_output}"
    );
}

/// What:
///  Returns an old whole-second timestamp for a changed fixture source.
/// Why:
///  one hour before now is far older than the build output each scenario plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.floor(Date.now() / 1000) - 3600;
/// ```
fn added_old_seconds() -> u64 {
    return SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_secs()
        .saturating_sub(3_600);
}

/// What:
///  Builds a runnable shell script that replaces the checks with stand-in commands.
/// Why:
///  the script's real subshell lines must write every check's own mark even when one check fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = fixtureScriptOf({ folder }); // checks lines with stand-ins
/// ```
fn check_marks_fixture_script(
    checks_script: &str,
    folder: &Path,
    log_path: &Path,
) -> String {
    // `stand_in_by_task` maps each check task to a stand-in command and its exit status.
    let stand_ins: Vec<(&str, &str)> = RENTED_GATE_CHECK_TASKS
        .iter()
        .map(|&task| {
            if task.ends_with("cli.container-tests:test") {
                return (
                    task,
                    "sh -c 'printf \"%s\\n\" \"a stand-in test that fails\"; exit 7'",
                );
            }
            return (
                task,
                "sh -c 'printf \"%s\\n\" \"a stand-in check that passes\"'",
            );
        })
        .collect();
    // `check_lines` are the script's own check-start lines.
    let check_lines: Vec<&str> = checks_script
        .split('\n')
        .filter(|line| return line.starts_with("( set -o pipefail"))
        .collect();
    assert_eq!(check_lines.len(), stand_ins.len());
    // `before` holds the log truncation and process list initialisation lines.
    let before: Vec<&str> = checks_script
        .split('\n')
        .filter(|line| {
            return line.starts_with(&format!(": > {RENTED_GATE_CHECKS_LOG}"))
                || line.starts_with("checks_process=''");
        })
        .collect();
    // `after` holds the wait, failed flag and read-back lines plus final exit.
    let after: Vec<&str> = checks_script
        .split('\n')
        .filter(|line| {
            return line.starts_with("for checks_pid in $checks_process")
                || line.starts_with("checks_failed=")
                || line.starts_with("if ! grep --quiet")
                || line.starts_with("exit \"$checks_failed\"");
        })
        .collect();
    // `rewritten_checks` replaces each machine command with its stand-in.
    let mut rewritten_checks: Vec<String> = Vec::new();
    for line in check_lines {
        // `matching` is the stand-in whose task name appears in this line.
        let (task, command) = stand_ins
            .iter()
            .find(|(task, _)| return line.contains(&format!("'{task}'")))
            .expect("check line names a stand-in task");
        // `machine_words` is the exact runuser, path assignment, timeout and task prefix the line carries.
        let machine_words: String = format!(
            "{} env {} timeout 900 {}",
            ACCOUNT_WORDS.join(" "),
            check_path_assignment(),
            CHECK_PROGRAM_WORDS
                .iter()
                .chain(std::iter::once(task))
                .map(|word| return format!("'{word}'"))
                .collect::<Vec<String>>()
                .join(" ")
        );
        // `rewritten` points the tree folder and check command at the fixture.
        let rewritten: String = line
            .replace(
                &format!("cd '{RENTED_REPOSITORY_DIR}'"),
                &format!("cd '{}'", folder.to_string_lossy()),
            )
            .replace(machine_words.as_str(), command);
        assert!(
            rewritten.contains(command),
            "stand-in was inserted in {line}"
        );
        rewritten_checks.push(rewritten);
    }
    // `all_lines` is the whole fixture script with the temporary log path.
    let mut all_lines: Vec<String> =
        vec![String::from("#!/usr/bin/env bash"), String::from("set -eu")];
    all_lines.extend(before.iter().map(|line| return (*line).to_owned()));
    all_lines.extend(rewritten_checks);
    all_lines.extend(after.iter().map(|line| return (*line).to_owned()));
    let text: String = all_lines.join("\n") + "\n";
    return text.replace(RENTED_GATE_CHECKS_LOG, log_path.to_string_lossy().as_ref());
}

/// What:
///  Runs the checks script's own subshell lines with stand-in checks.
/// Why:
///  a failing check must still write its own status mark and leave the call red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = checksAnswerLinesOf({ checksText: readFile(log), checksDeadlineSeconds: 900 });
/// expect(answered.everyCheckPassed).toBe(false);
/// expect(run.status).toBe(1);
/// ```
#[test]
fn checks_script_subshelves_write_every_check_mark_including_a_failing_status() {
    // `scratch` holds the checks log and the generated fixture script file.
    let scratch = scratch_dir("checks-marks-");
    // `checks_log` is the fixture checks log path.
    let checks_log: PathBuf = scratch.path().join("checks.log");
    // `checks_script` is the real checks script whose check lines are extracted.
    let checks_script: String = checks_script_of("/mnt/shared/gate-subject.tar.gz", 900, None);
    // `script_text` is the fixture script with stand-in checks.
    let script_text: String =
        check_marks_fixture_script(checks_script.as_str(), scratch.path(), checks_log.as_path());
    // `script_path` is where the fixture script is written.
    let script_path: PathBuf = scratch.path().join("check-lines.sh");
    fs::write(script_path.as_path(), script_text.as_str()).expect("fixture script writes");
    let (status, _stdout, stderr) = run_shell("bash", script_text.as_str(), None);
    assert_eq!(status, 1, "bash stderr: {stderr}");
    // `log_text` is the checks log the subshells wrote.
    let log_text: String = fs::read_to_string(checks_log.as_path()).expect("checks log reads");
    // `answered` is the verdict reader's answer over that log.
    let answered = checks_answer_lines_of(log_text.as_str(), 900.0);
    assert!(!answered.every_check_passed);
    // `answers_by_name` maps each check source name to its line.
    let mut answers_by_name: Vec<(String, String)> = Vec::new();
    for task in RENTED_GATE_CHECK_TASKS {
        let source_name: String = check_source_name_of(task);
        let line: String = answered
            .lines
            .iter()
            .find(|line| return line.contains(&format!("check {source_name}:")))
            .expect("answer names every check")
            .clone();
        answers_by_name.push((source_name, line));
    }
    assert!(
        answered
            .lines
            .iter()
            .any(|line| return line.starts_with("check test.unit: exit 7"))
    );
    for (source_name, exit_status) in [("cli.container-tests.test", 7), ("lint.types", 0)] {
        let line: &String = &answers_by_name
            .iter()
            .find(|(name, _)| return name == source_name)
            .expect("check answer exists")
            .1;
        assert!(
            line.starts_with(&format!("check {source_name}: exit {exit_status}")),
            "{line}"
        );
    }
}

/// What:
///  Confirms the tree manifest paths are the three action-specific names.
/// Why:
///  the shell scenarios read the manifest files by these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(treeManifestFilesOf(machineRoot, action).lastUnpack).toContain('tree-manifest-of-the-last-unpack-check.txt');
/// ```
#[test]
fn tree_manifest_paths_are_action_specific() {
    // `files` are the manifest paths for one machine root and action.
    let files: TreeManifestFiles = tree_manifest_files_of("/m", RentedAction::Check);
    assert_eq!(
        files.last_unpack,
        "/m/tree-manifest-of-the-last-unpack-check.txt"
    );
    assert_eq!(
        files.this_unpack,
        "/m/tree-manifest-of-this-unpack-check.txt"
    );
    assert_eq!(
        files.changed_sources,
        "/m/changed-sources-check-gave-a-time.txt"
    );
}
