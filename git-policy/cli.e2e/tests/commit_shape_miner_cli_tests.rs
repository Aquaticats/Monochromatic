//! What:
//!  Controls for the real `mine-commit-shapes` executable against a disposable local repository.
//! Why:
//!  The captured toy trace is compared byte for byte through the real Git calls,
//!  and bad limits and an empty repository must be rejected without writing output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node e2e/commit-shape-trace-generator.ts --repository toy --limit 4000
//! ```

use monochromatic_empty_home as _;

use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use serde_json::Value;

/// What:
///  Real Git on the host,
///  the same path the reference generator hard-codes.
/// Why:
///  The disposable repository must be built by real Git rather than the PATH-shadowing wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT = '/usr/bin/git';
/// ```
const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  Isolate a child Git or miner process from real user state.
/// Why:
///  A disposable probe uses its own home and runtime folder and never reads the session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(REAL_GIT, args, { env: { HOME, XDG_RUNTIME_DIR, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG } });
/// ```
fn isolate_environment(
    command: &mut Command,
    home: &Path,
    runtime: &Path,
) {
    let _ = command
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_CONFIG_SYSTEM", "/dev/null");
}

/// What:
///  Run real Git in the disposable repository and require success.
/// Why:
///  A failed setup step must stop the control instead of testing the wrong repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync(REAL_GIT, ['-C', repo, ...args], { env });
/// ```
fn run_git(
    repository: &Path,
    arguments: &[&str],
    home: &Path,
    runtime: &Path,
) {
    let mut command: Command = Command::new(REAL_GIT);
    let _ = command.arg("-C").arg(repository).args(arguments);
    isolate_environment(&mut command, home, runtime);
    let output: Output = command.output().expect("real git starts");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
///  Create the four-commit toy repository with the modes and change shapes of the captured fixture.
/// Why:
///  The miner fixtures were captured from this exact linear history without a remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git init toy-repository;
/// // build additions, binary, symlink, rename, delete, type change and mode change
/// ```
fn create_toy_repository(
    repro: &Path,
    home: &Path,
    runtime: &Path,
) -> PathBuf {
    let toy: PathBuf = repro.join("toy-repository");
    fs::create_dir_all(toy.join("src")).expect("create src");
    fs::create_dir_all(toy.join("bin")).expect("create bin");
    fs::create_dir_all(toy.join("docs")).expect("create docs");
    fs::create_dir_all(toy.join("nested/deep")).expect("create nested folder");
    run_git(
        &toy,
        &["-c", "init.defaultBranch=main", "init", "--quiet"],
        home,
        runtime,
    );
    fs::write(
        toy.join("src/one.ts"),
        "export const one = 1;\nexport const two = 2;\nexport const three = 3;\n",
    )
    .expect("write src/one.ts");
    let tool: PathBuf = toy.join("bin/tool");
    fs::write(&tool, b"#!/bin/sh\0binary payload\n").expect("write bin/tool");
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755))
        .expect("make bin/tool executable");
    symlink("src/one.ts", toy.join("link")).expect("create symlink");
    fs::write(toy.join("docs/guide.md"), "# Guide\nalpha\nbeta\n").expect("write guide");
    fs::write(toy.join("old.txt"), "remove me\n").expect("write old.txt");
    run_git(
        &toy,
        &[
            "add",
            "--",
            "src/one.ts",
            "bin/tool",
            "link",
            "docs/guide.md",
            "old.txt",
        ],
        home,
        runtime,
    );
    let commit_prefix: [&str; 5] = [
        "-c",
        "user.name=toy",
        "-c",
        "user.email=toy@example.invalid",
        "commit",
    ];
    let mut first_commit: Vec<&str> = commit_prefix.to_vec();
    first_commit.extend([
        "--quiet",
        "-m",
        "add text, binary, executable, symlink",
        "--",
        "src/one.ts",
        "bin/tool",
        "link",
        "docs/guide.md",
        "old.txt",
    ]);
    run_git(&toy, &first_commit, home, runtime);
    fs::write(
        toy.join("src/one.ts"),
        concat!(
            "export const one = 1;\nexport const two = 2;\nexport const three = 3;\n",
            "export const four = 4;\nexport const five = 5;\n"
        ),
    )
    .expect("update src/one.ts");
    fs::write(&tool, b"#!/bin/sh\0binary payload changed\n").expect("update bin/tool");
    fs::rename(toy.join("docs/guide.md"), toy.join("docs/handbook.md")).expect("rename guide");
    fs::remove_file(toy.join("old.txt")).expect("remove old.txt");
    run_git(
        &toy,
        &[
            "add",
            "--",
            "src/one.ts",
            "bin/tool",
            "docs/guide.md",
            "docs/handbook.md",
            "old.txt",
        ],
        home,
        runtime,
    );
    let mut second_commit: Vec<&str> = commit_prefix.to_vec();
    second_commit.extend([
        "--quiet",
        "-m",
        "modify, rename, delete, binary",
        "--",
        "src/one.ts",
        "bin/tool",
        "docs/guide.md",
        "docs/handbook.md",
        "old.txt",
    ]);
    run_git(&toy, &second_commit, home, runtime);
    fs::remove_file(toy.join("link")).expect("remove symlink");
    fs::write(toy.join("link"), "now a regular file\n").expect("write regular link");
    fs::write(toy.join("nested/deep/file.txt"), "deep file\nsecond line\n")
        .expect("write nested file");
    run_git(
        &toy,
        &["add", "--", "link", "nested/deep/file.txt"],
        home,
        runtime,
    );
    let mut third_commit: Vec<&str> = commit_prefix.to_vec();
    third_commit.extend([
        "--quiet",
        "-m",
        "type change and new path",
        "--",
        "link",
        "nested/deep/file.txt",
    ]);
    run_git(&toy, &third_commit, home, runtime);
    fs::set_permissions(toy.join("src/one.ts"), fs::Permissions::from_mode(0o755))
        .expect("make src/one.ts executable");
    run_git(&toy, &["add", "--", "src/one.ts"], home, runtime);
    let mut fourth_commit: Vec<&str> = commit_prefix.to_vec();
    fourth_commit.extend(["--quiet", "-m", "mode change", "--", "src/one.ts"]);
    run_git(&toy, &fourth_commit, home, runtime);
    return toy;
}

/// What:
///  Run the Rust miner executable with isolated environment and the given arguments.
/// Why:
///  Each control observes the real process exit code,
///  stderr and output file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(node, [generator, ...args], { stdio: 'pipe' });
/// ```
fn run_miner(
    arguments: &[String],
    home: &Path,
    runtime: &Path,
) -> Output {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_mine_commit_shapes"));
    let _ = command.args(arguments);
    isolate_environment(&mut command, home, runtime);
    return command.output().expect("the miner executable starts");
}

/// What:
///  Compare the miner's written trace with one captured fixture byte for byte.
/// Why:
///  The fixtures are the durable oracle for the miner output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await readFile(output)).toEqual(await readFile(fixture));
/// ```
fn assert_miner_output(
    toy: &Path,
    limit_arguments: &[&str],
    fixture_name: &str,
    home: &Path,
    runtime: &Path,
) {
    let output_path: PathBuf = toy.join("trace-output.json");
    if output_path.exists() {
        fs::remove_file(&output_path).expect("remove the previous trace output");
    }
    let mut arguments: Vec<String> = vec![
        "--repository".to_string(),
        toy.display().to_string(),
        "--output".to_string(),
        output_path.display().to_string(),
    ];
    for argument in limit_arguments {
        arguments.push((*argument).to_string());
    }
    let output: Output = run_miner(&arguments, home, runtime);
    assert!(
        output.status.success(),
        "miner failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let actual: Vec<u8> = fs::read(&output_path).expect("the miner wrote the trace");
    let fixture_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/commit-shape-trace")
        .join(fixture_name);
    let expected: Vec<u8> = fs::read(&fixture_path).expect("the captured fixture is readable");
    assert_eq!(actual, expected);
}

/// What:
///  Check every captured limit outcome through the real executable.
/// Why:
///  Default and explicit limits must write the captured bytes in oldest-first order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const limit of ['4000', '5', '1', '2']) runMiner(['--limit', limit]);
/// ```
#[test]
fn writes_the_captured_toy_traces_for_each_limit() {
    let root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&root).expect("create the test target folder");
    let repro = tempfile::tempdir_in(&root).expect("create disposable repro folder");
    let home: PathBuf = repro.path().join("home");
    let runtime: PathBuf = repro.path().join("runtime");
    fs::create_dir_all(&home).expect("create isolated home");
    fs::create_dir_all(&runtime).expect("create isolated runtime");
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700))
        .expect("protect runtime folder");
    let toy: PathBuf = create_toy_repository(repro.path(), &home, &runtime);
    assert_miner_output(
        &toy,
        &["--limit", "4000"],
        "toy-repository.trace.json",
        &home,
        &runtime,
    );
    assert_miner_output(
        &toy,
        &["--limit", "5"],
        "toy-repository.trace.json",
        &home,
        &runtime,
    );
    assert_miner_output(
        &toy,
        &["--limit", "1"],
        "toy-repository.trace.limit-1.json",
        &home,
        &runtime,
    );
    assert_miner_output(
        &toy,
        &["--limit", "2"],
        "toy-repository.trace.limit-2.json",
        &home,
        &runtime,
    );
    assert_miner_output(&toy, &[], "toy-repository.trace.json", &home, &runtime);
    // The workspace first supplies checkout-relative defaults. The caller's last value wins.
    let destination = toy.join("trace-output.json");
    let destination_text = destination.to_str().expect("a text fixture path");
    let repository = toy.to_str().expect("the disposable repository");
    assert_miner_output(
        &toy,
        &[
            "--repository",
            repository,
            "--output",
            destination_text,
            "--limit",
            "2",
            "--limit",
            "1",
        ],
        "toy-repository.trace.limit-1.json",
        &home,
        &runtime,
    );
}

/// What:
///  Check the captured bad-limit and empty-repository rejections through the real executable.
/// Why:
///  A rejection must exit with code 1,
///  print the captured name and message and write no trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(child.exitCode).toBe(1);
/// ```
#[test]
fn rejects_bad_limits_and_an_empty_repository() {
    let root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&root).expect("create the test target folder");
    let repro = tempfile::tempdir_in(&root).expect("create disposable repro folder");
    let home: PathBuf = repro.path().join("home");
    let runtime: PathBuf = repro.path().join("runtime");
    fs::create_dir_all(&home).expect("create isolated home");
    fs::create_dir_all(&runtime).expect("create isolated runtime");
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700))
        .expect("protect runtime folder");
    let toy: PathBuf = create_toy_repository(repro.path(), &home, &runtime);
    let empty: PathBuf = repro.path().join("empty-repository");
    fs::create_dir_all(&empty).expect("create empty repository folder");
    run_git(
        &empty,
        &["-c", "init.defaultBranch=main", "init", "--quiet"],
        &home,
        &runtime,
    );
    let output_path: PathBuf = repro.path().join("rejected-trace.json");
    let limit_cases: [(&[&str], &str); 5] = [
        (&["--limit=0"], "limit-0.error.json"),
        (&["--limit=abc"], "limit-abc.error.json"),
        (&["--limit=-1"], "limit-negative.error.json"),
        (&["--limit=1.5"], "limit-fraction.error.json"),
        (
            &["--limit=9007199254740992"],
            "limit-unsafe-integer.error.json",
        ),
    ];
    for (limit_args, fixture_name) in limit_cases {
        let mut arguments: Vec<String> = vec![
            "--repository".to_string(),
            toy.display().to_string(),
            "--output".to_string(),
            output_path.display().to_string(),
        ];
        for argument in limit_args {
            arguments.push((*argument).to_string());
        }
        let output: Output = run_miner(&arguments, &home, &runtime);
        assert_eq!(output.status.code(), Some(1));
        assert!(!output_path.exists());
        assert_error_matches(&output, fixture_name);
    }
    let empty_arguments: Vec<String> = vec![
        "--repository".to_string(),
        empty.display().to_string(),
        "--limit".to_string(),
        "4000".to_string(),
        "--output".to_string(),
        output_path.display().to_string(),
    ];
    let empty_output: Output = run_miner(&empty_arguments, &home, &runtime);
    assert_eq!(empty_output.status.code(), Some(1));
    assert!(!output_path.exists());
    assert_error_matches(&empty_output, "empty-repository.error.json");
}

/// What:
///  Compare a miner rejection's stderr with a captured error fixture.
/// Why:
///  The reference fixture stores the error name and message without stack frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderr).toContain(`TraceGitError: ${expected.message}`);
/// ```
fn assert_error_matches(
    output: &Output,
    fixture_name: &str,
) {
    let fixture_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/commit-shape-trace")
        .join(fixture_name);
    let text: String = fs::read_to_string(&fixture_path).expect("the error fixture is readable");
    let expected: Value = serde_json::from_str(&text).expect("the error fixture is JSON");
    let name: &str = expected["name"].as_str().expect("a name string");
    let message: &str = expected["message"].as_str().expect("a message string");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(stderr, format!("{name}: {message}\n"));
    assert_eq!(expected["exitCode"], Value::from(1));
}
