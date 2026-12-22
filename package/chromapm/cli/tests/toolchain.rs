//! End-to-end tests of the toolchain verbs of the built `chromapm` binary,
//! run against a disposable worktree and a disposable home.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.

use std::fs;

use chromapm::cli::build_command;
use chromapm::constants::USAGE_EXIT_CODE;
use chromapm::toolchain::archive_staging::COMPLETE_MARKER;
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
use chromapm::toolchain::scope::ScopeKind;
use chromapm::toolchain::scope::{
    EXPOSURE_DIR_RELATIVE,
    EnvMap,
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    repo_scope,
};
/// Imports the builder of the command a remedy prints,
/// so a control derives the remedy it expects from the same builder the refusal calls.
use chromapm::toolchain::the_command_a_remedy_prints::the_command;
/// Imports the operating-system text types,
/// whose text-only cousins are `&str` and `String`,
/// so a fixture can give the binary a `PATH` whose bytes are not text.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the trait that reads a byte list as operating-system text.
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// What:
/// The variable that names the directory a run reads as this account's process table.
/// Why:
/// The prune keeps every copy a process that hides what it runs may hold,
/// and this machine's own table decides that answer,
/// so a control of the built binary hands the run a table it owns through this variable
/// (the crate's `test-seams` feature,
/// `src/toolchain/the_process_table_this_run_reads.rs`).
/// The name is spelled here as well as in that file because an integration test links the library without its
/// test-only items,
/// and a name that came adrift would fail the run this file holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_A_CONTROL_NAMES = 'CHROMAPM_TEST_PROCESS_TABLE';
/// ```
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// What:
/// The name of the folder inside a fixture that the built binary reads as this account's process table.
/// Why:
/// A named table that exists and holds nothing names no process and keeps nothing,
/// which is what a control of a prune means when it puts no process of its own in one;
/// the folder has to exist,
/// because a folder this run cannot list is the arm of the walk that keeps every copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_THAT_NAMES_NO_PROCESS = 'a-table-that-names-no-process';
/// ```
const A_TABLE_THAT_NAMES_NO_PROCESS: &str = "a-table-that-names-no-process";

/// The plan the tests write:
/// two tools,
/// one with a pinned version so no network is needed.
const PLAN: &str = r#"{
  // Two tools: a pinned archive and a binstall crate.
  "schemaVersion": 1,
  "tools": {
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "packageId": "fd-find", "bins": ["fd"] },
  },
}
"#;

/// A lock without a digest,
/// as the TypeScript tool wrote it.
const OLD_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "package/file-enforcer/core/src/toolchain/plan.ts",
  "tools": {
    "bin": {
      "request": "github:marcosnils/bin@0.29.4", "version": "0.29.4", "route": "archive", "bins": ["bin"], "env": {}, "options": {},
      "artifacts": { "linux-x64": { "url": "https://example.invalid/bin.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791" } }
    },
    "cargo:fd-find": {
      "request": "cargo:fd-find@latest", "version": "10.5.0", "route": "cargo-binstall", "packageId": "fd-find", "bins": ["fd"], "env": {}, "options": {}, "artifacts": {}
    }
  }
}
"#;

/// What:
/// The plan the disagreement control writes:
/// the two rows the fixture's lock holds and one the lock does not name.
/// Why:
/// A row the lock lacks is the disagreement L1 of the second-pass read of `0.2.7-alpha.37` met at the
/// machine-global scope,
/// and it is the arm whose remedy names the tools to resolve rather than the offline lock-only run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAN_WITH_A_ROW_THE_LOCK_LACKS = `{ "schemaVersion": 1, "tools": { ...PLAN.tools, "npm:left-pad": { ... } } }`;
/// ```
const PLAN_WITH_A_ROW_THE_LOCK_LACKS: &str = r#"{
  // Two tools the fixture's lock holds, and one it does not.
  "schemaVersion": 1,
  "tools": {
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "packageId": "fd-find", "bins": ["fd"] },
    "npm:left-pad": { "request": "npm:left-pad@latest", "route": "pnpm", "bins": ["left-pad"] },
  },
}
"#;

/// The row `PLAN_WITH_A_ROW_THE_LOCK_LACKS` names and the fixture's lock does not.
const THE_ROW_THE_LOCK_LACKS: &str = "npm:left-pad";

struct Fixture {
    directory: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        fs::create_dir_all(directory.path().join("home")).expect("make the home");
        fs::create_dir_all(directory.path().join("work").join("sub")).expect("make the worktree");
        fs::create_dir_all(directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS))
            .expect("make the process table the fixture owns");
        fs::write(directory.path().join("work").join(PLAN_FILE_NAME), PLAN)
            .expect("write the plan");
        fs::write(directory.path().join("work").join(LOCK_FILE_NAME), OLD_LOCK)
            .expect("write the lock");
        return Fixture {
            directory,
        };
    }

    /// Rewrites the lock in `directory` with its digest,
    /// the way `update` would have written it.
    fn sign_lock(
        &self,
        directory: &Path,
    ) {
        let path = directory.join(LOCK_FILE_NAME);
        let parsed = parse_lock(
            ScopeKind::Repo,
            &fs::read_to_string(&path).expect("read the lock"),
            "lock",
        )
        .expect("the fixture lock parses");
        fs::write(&path, render_lock(&parsed.lock)).expect("write the signed lock");
    }

    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// What:
    /// The process table every run of the built binary this fixture starts reads.
    /// Why:
    /// The prune keeps every copy a process that hides what it runs may have opened,
    /// so a run that read this machine's table would answer with whichever processes this account happens to be
    /// running;
    /// this folder holds no process,
    /// so the answer is the code's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theTableItReads(): string { return join(this.directory.path(), A_TABLE_THAT_NAMES_NO_PROCESS); }
    /// ```
    fn the_table_it_reads(&self) -> PathBuf {
        return self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS);
    }

    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.run_in(&self.work().join("sub"), arguments);
    }

    fn run_in(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(directory)
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads())
            .output()
            .expect("run chromapm");
    }

    /// What:
    /// Runs the binary as `run` does,
    /// with `table` named as this account's process table instead of the fixture's own empty one.
    /// Why:
    /// A control that proves what the prune does with a process of the table has to write that process itself,
    /// and every other run of this fixture takes the folder it owns
    /// (`CHROMAPM_TEST_PROCESS_TABLE`,
    /// which a build without the crate's `test-seams` feature never reads).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runReading(table: string, arguments: string[]): Output;
    /// ```
    fn run_reading_the_table(
        &self,
        table: &Path,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(self.work().join("sub"))
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .env(A_TABLE_A_CONTROL_NAMES, table)
            .output()
            .expect("run chromapm");
    }

    /// What:
    /// Runs the binary with `programs` first on `PATH` and `environment` beside the two variables every run carries.
    /// Why:
    /// A case whose subject is a program the toolchain starts (a `cargo` build,
    /// for one) needs a stand-in for it on `PATH`,
    /// and the stand-in needs somewhere to record what it was asked and a flag that changes its answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runWithPrograms(programs: string, environment: [string, string][], arguments: string[]): Output;
    /// ```
    fn run_with_programs(
        &self,
        programs: &Path,
        environment: &[(&str, &str)],
        arguments: &[&str],
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .args(arguments)
            .current_dir(self.work().join("sub"))
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", format!("{}:/usr/bin:/bin", programs.display()))
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads());
        for (name, value) in environment {
            command.env(name, value);
        }
        return command.output().expect("run chromapm");
    }

    /// What:
    /// Writes `plan` as this worktree's plan and removes the lock,
    /// so the next run locks it itself and no version is looked up on the network.
    /// Why:
    /// The fixture's own plan and lock are one sample;
    /// a case that needs one tool of its own writes the plan it means and lets `install --lockfile-only` sign it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// usePlan(plan: string): void { writeFileSync(join(work, PLAN_FILE_NAME), plan); rmSync(join(work, LOCK_FILE_NAME)); }
    /// ```
    fn use_plan(
        &self,
        plan: &str,
    ) {
        fs::write(self.work().join(PLAN_FILE_NAME), plan).expect("write the plan");
        fs::remove_file(self.work().join(LOCK_FILE_NAME))
            .expect("remove the lock the fixture wrote");
    }

    /// What:
    /// Runs the binary with `path_variable` as the whole `PATH`,
    /// byte for byte.
    /// Why:
    /// A `PATH` whose bytes are not valid UTF-8 cannot travel through `&str`,
    /// and the case is exactly such a value (issue 6803).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runWithPath(pathVariable: Buffer, arguments: string[]): Output;
    /// ```
    fn run_with_path(
        &self,
        path_variable: &OsStr,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(self.work().join("sub"))
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", path_variable)
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads())
            .output()
            .expect("run chromapm");
    }
}

/// What:
/// The plan and the lock of the Android case:
/// one row,
/// four packages,
/// and the programs the repository's own row declares,
/// shrunk to the five the tools themselves and `platform-tools` hold.
/// Why:
/// `platform-tools` is the last package the row names and holds `adb`,
/// so a package step that failed after it landed leaves every declared program in the copy.
/// The lock is written without its digest here,
/// and the fixture signs it the way the plan's own lock is signed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_PLAN = `{ "schemaVersion": 1, "tools": { "android-sdk": { "request": "android-sdk@23.0", "route": "android-sdk", "bins": [...], "options": { "androidPackages": [...] } } } }`;
/// ```
const ANDROID_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "android-sdk": {
      "request": "android-sdk@23.0",
      "route": "android-sdk",
      "bins": ["android", "sdkmanager", "avdmanager", "adb", "fastboot"],
      "options": { "androidPackages": ["platforms/android-37.0", "build-tools/37.0.0", "ndk/29.0.13846066", "platform-tools"] },
    },
  },
}
"#;

/// What:
/// The lock `ANDROID_PLAN` projects to,
/// without its digest.
/// Why:
/// `list` and `install` read the lock and not the plan,
/// and the fixture signs the lock it is given.
/// The archive's SHA-256 is the digest of the bytes the archive would hold.
/// No case below reaches the archive:
/// one case reads the copy,
/// and the other ends at the download's attempt,
/// with the archive on a host nothing may reach from a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_LOCK = `{ "schemaVersion": 1, "generatedFrom": "chromapm.plan.jsonc", "tools": { "android-sdk": { ... } } }`;
/// ```
const ANDROID_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {
    "android-sdk": {
      "request": "android-sdk@23.0", "version": "23.0", "route": "android-sdk",
      "bins": ["android", "sdkmanager", "avdmanager", "adb", "fastboot"],
      "env": {}, "options": { "androidPackages": ["platforms/android-37.0", "build-tools/37.0.0", "ndk/29.0.13846066", "platform-tools"] },
      "artifacts": { "linux-x64": { "url": "https://dl.google.example/commandlinetools-linux.zip", "sha256": "4f5d3982733ad4702136fa350f12589034acdb495f7634c3ed26799f48757acc" } }
    }
  }
}
"#;

fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

/// What:
/// The test build's `test-seams` feature,
/// which the controls of this file need to hand the built program a process table
/// of their own.
/// Why:
/// Every case here that drives `store prune` names a table through `CHROMAPM_TEST_PROCESS_TABLE`,
/// and a test build without the feature ignores that variable and reads `/proc` again,
/// so the line it says counts whichever processes this account happens to be running (issue 7030).
/// The package's `BUILD` test tasks pass `test-seams`,
/// and a bare `cargo test` or `cargo nextest` builds without it;
/// this control fails with the flag to pass,
/// before a machine with an unreadable process turns a control of the prune red.
#[test]
fn the_test_build_enables_the_process_table_seam() {
    let seam_enabled: bool = cfg!(feature = "test-seams");
    assert!(
        seam_enabled,
        "the test build has no `test-seams` feature, so the controls here hand the built program a table it ignores \
         and read /proc instead: build tests with `--features test-seams` (the package's `BUILD` test tasks pass it)"
    );
}

#[test]
fn lock_check_refuses_a_lock_without_a_digest_and_passes_once_it_is_signed() {
    let fixture = Fixture::new();
    let refused = fixture.run(&["install", "--lockfile-only", "--frozen-lockfile"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused.stderr));
    assert!(
        text(&refused.stderr).contains("no digest"),
        "{}",
        text(&refused.stderr)
    );

    fixture.sign_lock(&fixture.work());
    let checked = fixture.run(&["install", "--lockfile-only", "--frozen-lockfile"]);
    assert_eq!(checked.status.code(), Some(0), "{}", text(&checked.stderr));
    assert!(
        text(&checked.stdout).contains("digest verified"),
        "{}",
        text(&checked.stdout)
    );
}

#[test]
fn lock_after_a_plan_edit_keeps_the_resolved_versions_and_passes_the_gate() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let edited = PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"fd\", \"fdfind\"]");
    fs::write(fixture.work().join(PLAN_FILE_NAME), edited).expect("edit the plan");
    assert_eq!(
        fixture
            .run(&["install", "--lockfile-only", "--frozen-lockfile"])
            .status
            .code(),
        Some(1)
    );
    let rewritten = fixture.run(&["install", "--lockfile-only", "--offline"]);
    assert_eq!(
        rewritten.status.code(),
        Some(0),
        "{}",
        text(&rewritten.stderr)
    );
    let lock: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
    )
    .expect("JSON");
    assert_eq!(lock["tools"]["cargo:fd-find"]["version"], "10.5.0");
    assert_eq!(lock["tools"]["cargo:fd-find"]["bins"][1], "fdfind");
    assert_eq!(
        fixture
            .run(&["install", "--lockfile-only", "--frozen-lockfile"])
            .status
            .code(),
        Some(0)
    );
}

#[test]
fn a_broken_plan_exits_with_code_two_naming_the_file() {
    let fixture = Fixture::new();
    fs::write(fixture.work().join(PLAN_FILE_NAME), "{ \"tools\": ").expect("break the plan");
    let output = fixture.run(&["install", "--lockfile-only", "--frozen-lockfile"]);
    assert_eq!(output.status.code(), Some(USAGE_EXIT_CODE));
    assert!(
        text(&output.stderr).contains(PLAN_FILE_NAME),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn outside_a_worktree_the_command_names_what_to_do() {
    let fixture = Fixture::new();
    let lonely = fixture.directory.path().join("lonely");
    fs::create_dir_all(&lonely).expect("make the directory");
    let output = fixture.run_in(
        &lonely,
        &["install", "--lockfile-only", "--frozen-lockfile"],
    );
    assert_eq!(output.status.code(), Some(USAGE_EXIT_CODE));
    assert!(
        text(&output.stderr).contains("MONOCHROMATIC_WORKTREE_ROOT"),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn global_reads_the_per_user_config_directory() {
    let fixture = Fixture::new();
    let output = fixture.run(&[
        "install",
        "--lockfile-only",
        "--frozen-lockfile",
        "--global",
    ]);
    assert_eq!(output.status.code(), Some(USAGE_EXIT_CODE));
    let expected_plan = format!(".config/monochromatic-dev/toolchain/{PLAN_FILE_NAME}");
    assert!(
        text(&output.stderr).contains(&expected_plan),
        "{}",
        text(&output.stderr)
    );
    let config = fixture
        .directory
        .path()
        .join("home")
        .join(".config")
        .join("monochromatic-dev")
        .join("toolchain");
    fs::create_dir_all(&config).expect("make the config directory");
    fs::write(config.join(PLAN_FILE_NAME), PLAN).expect("write the global plan");
    fs::write(config.join(LOCK_FILE_NAME), OLD_LOCK).expect("write the global lock");
    fixture.sign_lock(&config);
    assert_eq!(
        fixture
            .run(&[
                "install",
                "--lockfile-only",
                "--frozen-lockfile",
                "--global"
            ])
            .status
            .code(),
        Some(0)
    );
}

#[test]
fn bin_json_prints_the_pinned_shape_for_the_ide_launcher() {
    let fixture = Fixture::new();
    let exposure = fixture.work().join(EXPOSURE_DIR_RELATIVE);
    fs::create_dir_all(&exposure).expect("make the exposure directory");
    fs::write(exposure.join("fd"), "").expect("write a link stand-in");
    let output = fixture.run(&["bin", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let document: serde_json::Value =
        serde_json::from_str(&text(&output.stdout)).expect("JSON on standard output");
    assert_eq!(document["exposureDir"], EXPOSURE_DIR_RELATIVE);
    assert_eq!(
        document["bins"]["fd"],
        exposure.join("fd").to_str().expect("utf-8")
    );
    assert!(
        document["bins"].get("bin").is_none(),
        "a binary without a link is not listed"
    );
    assert_eq!(document["pathDirs"][0], exposure.to_str().expect("utf-8"));
}

#[test]
fn bin_needs_no_lock() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.work().join(LOCK_FILE_NAME)).expect("remove the lock");
    let output = fixture.run(&["bin", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
}

/// The rendered help line of the subcommand `name`:
/// the first line whose first word is the command name.
fn help_line<'help>(
    help: &'help str,
    name: &str,
) -> &'help str {
    return help
        .lines()
        .find(|line| return line.split_whitespace().next() == Some(name))
        .unwrap_or_else(|| {
            panic!("{name} is missing from --help:\n{help}");
        });
}

/// The declared verb surface must be exactly the surface the grammar registers:
/// a subcommand added without a declaration would escape the rendered-help assertion.
#[test]
fn the_help_shows_the_same_aliases_the_parser_accepts() {
    let fixture = Fixture::new();
    let output = fixture.run(&["--help"]);
    let help = text(&output.stdout);
    let grammar = build_command();
    grammar.clone().debug_assert();
    for (name, aliases) in [
        ("install", &["i"][..]),
        ("list", &["ls"]),
        ("update", &["up", "upgrade"]),
    ] {
        let line = help_line(&help, name);
        let label = if aliases.len() == 1 {
            "alias"
        } else {
            "aliases"
        };
        assert!(
            line.contains(&format!("[{label}: {}]", aliases.join(", "))),
            "{line}"
        );
        for alias in aliases {
            let parsed = grammar
                .clone()
                .try_get_matches_from(["chromapm", alias])
                .expect("known alias");
            assert_eq!(parsed.subcommand_name(), Some(name));
        }
    }
}

#[test]
fn setup_and_store_commands_have_one_spelling_and_add_requires_a_request() {
    for args in [
        &["add"][..],
        &["service-install"],
        &["verify-archive"],
        &["prune", "--toolchain"],
        &["prune", "--managers"],
        &["store"],
        &["cache"],
    ] {
        assert!(
            build_command()
                .try_get_matches_from(std::iter::once("chromapm").chain(args.iter().copied()))
                .is_err(),
            "{args:?}"
        );
    }
    for args in [
        &["add", "cargo:fd-find"][..],
        &["setup"],
        &["store", "status", "fd", "file"],
        &["store", "prune", "-g", "--dry-run"],
        &["prune", "--dry-run"],
        &["cache", "delete"],
    ] {
        build_command()
            .try_get_matches_from(std::iter::once("chromapm").chain(args.iter().copied()))
            .unwrap_or_else(|error| panic!("{args:?}: {error}"));
    }
}

#[test]
fn install_and_list_refuse_when_the_plan_and_lock_disagree_and_name_the_remedy() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let edited = PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"fd\", \"fdfind\"]");
    fs::write(fixture.work().join(PLAN_FILE_NAME), edited).expect("edit the plan");
    for arguments in [&["install", "--frozen-lockfile"][..], &["list"][..]] {
        let verb = arguments[0];
        let output = fixture.run(arguments);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{verb}: {}",
            text(&output.stderr)
        );
        assert!(
            text(&output.stderr).contains("chromapm install --lockfile-only --offline"),
            "{verb}: {}",
            text(&output.stderr)
        );
        assert!(
            text(&output.stdout).is_empty(),
            "{verb} printed nothing before refusing: {}",
            text(&output.stdout)
        );
    }
    assert!(
        !fixture
            .directory
            .path()
            .join("home")
            .join(".local")
            .exists(),
        "nothing was installed under the home"
    );
}

/// What:
/// The refusal of a plan and a lock that disagree reaches standard error as its parts,
/// one to a line,
/// at both scopes.
/// Why:
/// L1 of the second-pass read of `0.2.7-alpha.37` met this refusal as one line holding the two characters
/// `\` and `n` where its parts were meant to break,
/// and a control that only searches the text for a part cannot tell those two apart
/// (issue 6882 and L5 of the same read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderrOf(run(['list'])).split('\n')).toEqual([opening, disagreement, remedy]);
/// ```
#[test]
fn the_plan_and_lock_disagreement_refusal_prints_its_parts_as_lines() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    fs::write(
        fixture.work().join(PLAN_FILE_NAME),
        PLAN_WITH_A_ROW_THE_LOCK_LACKS,
    )
    .expect("write the plan whose extra row the lock lacks");
    // What: the machine-global scope's own plan and lock, under the config directory `global_scope` reads.
    // Why: L1 met the refusal there, and the scope is what the remedy's `-g` word comes from.
    let global: PathBuf = fixture
        .directory
        .path()
        .join("home")
        .join(".config")
        .join("monochromatic-dev")
        .join("toolchain");
    fs::create_dir_all(&global).expect("make the machine-global scope");
    for name in [PLAN_FILE_NAME, LOCK_FILE_NAME] {
        fs::copy(fixture.work().join(name), global.join(name)).expect("copy the scope's file");
    }
    for (arguments, scope) in [
        (&["list"][..], ScopeKind::Repo),
        (&["list", "--global"][..], ScopeKind::Global),
    ] {
        let verb: String = arguments.join(" ");
        let output: Output = fixture.run(arguments);
        let stderr: String = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{verb}: {stderr}");
        // What: the parts the refusal is built of: the opening, the one disagreement, and the remedy.
        // Why: the remedy is derived from the builder every remedy in this crate calls, so a moved scope word
        //  or a renamed verb breaks this control rather than passing it.
        let expected: Vec<String> = vec![
            String::from("chromapm: the toolchain plan and lock disagree:"),
            format!("  {THE_ROW_THE_LOCK_LACKS} is in the plan but not in the lock"),
            format!(
                "run `{}` to resolve just those tools (it needs the network; every other row keeps its version), or `{}` to resolve every tool",
                the_command(scope, "update", THE_ROW_THE_LOCK_LACKS),
                the_command(scope, "update", "")
            ),
        ];
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines, expected, "{verb}: the refusal's lines");
        assert!(
            !stderr.contains("\\n"),
            "{verb}: a part holds the two characters a line break is shown as: {stderr}"
        );
    }
}

#[test]
fn a_path_entry_that_is_not_text_does_not_end_a_toolchain_command() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let plain: Output = fixture.run(&["list"]);

    // What: the entry is one folder name under the fixture that ends in a byte no text encoding here produces,
    // and it stands first, where a text read of the whole variable would lose everything after it.
    // Why: the file systems of this workstation refuse such a name, so the folder need not exist and only the
    // bytes of the variable are the case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = Buffer.concat([Buffer.from(fixtureRoot + '/not-a-folder-'), Buffer.from([0xff])])
    // const pathVariable = Buffer.concat([entry, Buffer.from(':/usr/bin:/bin')])
    // ```
    let mut path_variable: OsString = fixture.directory.path().as_os_str().to_os_string();
    path_variable.push("/not-a-folder-");
    path_variable.push(OsStr::from_bytes(&[0xff]));
    path_variable.push(":/usr/bin:/bin");
    let with_the_entry: Output = fixture.run_with_path(&path_variable, &["list"]);

    // What: the two runs are compared as a person sees them: the words on standard error and the status.
    // Why:  a command that ended on a panic says so in its own words and ends 134, and neither is what a list of
    //       text alone gives (issue 6803).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(statusOf(withTheEntry)).toEqual(statusOf(plain))
    // expect(stderrOf(withTheEntry)).toEqual(stderrOf(plain))
    // ```
    assert_eq!(
        text(&with_the_entry.stderr),
        text(&plain.stderr),
        "a PATH whose first entry is not text said something a PATH of text alone did not"
    );
    assert_eq!(
        with_the_entry.status.code(),
        plain.status.code(),
        "a PATH whose first entry is not text ended the command another way"
    );
    assert!(
        !text(&with_the_entry.stderr).contains("panicked"),
        "a value that is not text is an entry like any other, not an ending: {}",
        text(&with_the_entry.stderr)
    );
}

#[test]
fn update_refuses_a_hand_edited_lock_before_any_network_use() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let path = fixture.work().join(LOCK_FILE_NAME);
    let text_before = fs::read_to_string(&path).expect("read");
    fs::write(
        &path,
        text_before.replace("\"version\": \"10.5.0\"", "\"version\": \"1.0.0\""),
    )
    .expect("hand edit");
    let output = fixture.run(&["outdated"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output.stderr));
    assert!(
        text(&output.stderr).contains("edited by hand"),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn verify_archive_accepts_the_recorded_hash_and_refuses_anything_else() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let download = fixture.directory.path().join("bin.tar.gz");
    fs::write(&download, "not the recorded bytes").expect("write the download");
    let refused = fixture.run(&[
        "store",
        "status",
        "bin",
        download.to_str().expect("utf-8"),
        "--platform",
        "linux-x64",
    ]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused.stderr));
    assert!(
        text(&refused.stderr).contains("SHA-256 mismatch"),
        "{}",
        text(&refused.stderr)
    );
    assert!(
        text(&refused.stderr)
            .contains("439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"),
        "{}",
        text(&refused.stderr)
    );
    let unknown = fixture.run(&[
        "store",
        "status",
        "bin",
        download.to_str().expect("utf-8"),
        "--platform",
        "plan9-mips",
    ]);
    assert_eq!(unknown.status.code(), Some(USAGE_EXIT_CODE));
}

#[test]
fn the_pre_pnpm_command_names_are_gone() {
    let fixture = Fixture::new();
    for verb in ["sync", "lock", "status", "bin-paths"] {
        let output = fixture.run(&[verb]);
        assert_eq!(
            output.status.code(),
            Some(USAGE_EXIT_CODE),
            "{verb} is no longer a command: {}",
            text(&output.stderr)
        );
    }
    let output = fixture.run(&["update", "--check"]);
    assert_eq!(
        output.status.code(),
        Some(USAGE_EXIT_CODE),
        "update has no --check; outdated is the report: {}",
        text(&output.stderr)
    );
}

#[test]
fn offline_needs_lockfile_only_and_the_aliases_are_pnpms() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let output = fixture.run(&["install", "--offline"]);
    assert_eq!(
        output.status.code(),
        Some(USAGE_EXIT_CODE),
        "{}",
        text(&output.stderr)
    );
    assert!(
        text(&output.stderr).contains("--lockfile-only"),
        "{}",
        text(&output.stderr)
    );
    let aliased = fixture.run(&["i", "--lockfile-only", "--offline"]);
    assert_eq!(
        aliased.status.code(),
        Some(0),
        "i is pnpm's alias of install: {}",
        text(&aliased.stderr)
    );
    let listed = fixture.run(&["ls"]);
    assert_ne!(
        listed.status.code(),
        Some(USAGE_EXIT_CODE),
        "ls is pnpm's alias of list: {}",
        text(&listed.stderr)
    );
}

#[test]
fn bin_prints_the_exposure_directory_like_pnpm_bin_and_json_prints_the_document() {
    let fixture = Fixture::new();
    let plain = fixture.run(&["bin"]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain.stderr));
    let expected = fixture.work().join(EXPOSURE_DIR_RELATIVE);
    assert_eq!(text(&plain.stdout), format!("{}\n", expected.display()));
    let json = fixture.run(&["bin", "--json"]);
    serde_json::from_str::<serde_json::Value>(&text(&json.stdout))
        .expect("JSON on standard output");
}

#[test]
fn a_frozen_lock_check_and_a_plain_offline_rewrite_are_the_two_lockfile_only_modes() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let edited = PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"fd\", \"fdfind\"]");
    fs::write(fixture.work().join(PLAN_FILE_NAME), edited).expect("edit the plan");
    let before = fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read");
    let checked = fixture.run(&["install", "--lockfile-only", "--frozen-lockfile"]);
    assert_eq!(checked.status.code(), Some(1), "{}", text(&checked.stderr));
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        before,
        "a check writes nothing"
    );
    let rewritten = fixture.run(&["install", "--lockfile-only", "--offline"]);
    assert_eq!(
        rewritten.status.code(),
        Some(0),
        "{}",
        text(&rewritten.stderr)
    );
    assert_ne!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        before
    );
    assert_eq!(
        fixture
            .run(&["install", "--lockfile-only", "--frozen-lockfile"])
            .status
            .code(),
        Some(0)
    );
}

#[test]
fn a_non_frozen_install_lockfile_only_writes_an_offline_fixable_edit_into_the_lock() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let edited = PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"fd\", \"fdfind\"]");
    fs::write(fixture.work().join(PLAN_FILE_NAME), edited).expect("edit the plan");
    let output = fixture.run(&["install", "--lockfile-only"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert!(
        text(&output.stdout).contains(
            "lock updated from the plan: cargo:fd-find now differs from the plan in: bins"
        ),
        "{}",
        text(&output.stdout)
    );
    assert_eq!(
        fixture
            .run(&["install", "--lockfile-only", "--frozen-lockfile"])
            .status
            .code(),
        Some(0),
        "the lock now agrees"
    );
}

#[test]
fn help_names_the_native_commands_and_no_forwarding_mode() {
    let fixture = Fixture::new();
    let output = fixture.run(&["--help"]);
    let help = text(&output.stdout);
    assert!(output.status.success(), "{help}");
    assert!(help.contains("Usage: chromapm"), "{help}");
    for verb in [
        "install", "add", "update", "outdated", "list", "bin", "setup", "store", "cache", "prune",
    ] {
        help_line(&help, verb);
    }
    for removed in [
        "service-install",
        "verify-archive",
        "--managers",
        "--toolchain",
    ] {
        assert!(!help.contains(removed), "{removed}: {help}");
    }
    let version = fixture.run(&["--version"]);
    assert_eq!(
        text(&version.stdout),
        format!("chromapm {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn the_toolchain_prune_says_it_covers_release_archives_and_words_an_empty_result_for_both() {
    let fixture = Fixture::new();
    let help = fixture.run(&["store", "prune", "--help"]);
    assert_eq!(help.status.code(), Some(0), "{}", text(&help.stderr));
    assert!(
        text(&help.stdout).contains("release-archive versions"),
        "{}",
        text(&help.stdout)
    );

    // A dry run in a disposable home with nothing installed: nothing to list, nothing deleted.
    a_global_lock_naming_nothing(&fixture);
    let empty = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(empty.status.code(), Some(0), "{}", text(&empty.stderr));
    let stdout = text(&empty.stdout);
    assert!(stdout.starts_with("nothing to delete under "), "{stdout}");
    assert!(
        stdout.contains("release archive"),
        "the empty result names the release archives as well: {stdout}"
    );
    assert!(!stdout.contains("no unnamed cargo version"), "{stdout}");
}

/// The version directories the `archive`,
/// `go-install` and `android-sdk` routes install into are named one per line by a dry run,
/// and taken by a real run,
/// once no known lock names them and the tool's count leaves them out:
/// the three markers a finished install of each route leaves are the whole difference between a copy this walk
/// judges and one it keeps.
#[test]
fn the_toolchain_prune_names_and_removes_the_archive_go_and_android_copies_of_the_other_routes() {
    let fixture = Fixture::new();
    fs::create_dir_all(global_config(&fixture)).expect("make the machine-global config");
    // What: a machine-global lock naming no row.
    // Why: the state each copy below is judged in is one no known lock names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), JSON.stringify({ tools: {} }));
    // ```
    fs::write(
        global_config(&fixture).join(LOCK_FILE_NAME),
        "{\"tools\":{}}",
    )
    .expect("write the machine-global lock");
    let root = global_toolchain_root(&fixture);
    // What: a copy an `archive` install of a third-party release leaves: the program and the completion marker.
    // Why: the marker is what that route writes last, and its text is the form
    //  `write_complete_marker` writes (`archive_staging/the_completion_marker.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const archive = join(root, 'uv', '0.13.10');
    // writeProgram(join(archive, 'bin', 'uv'));
    // writeFileSync(join(archive, COMPLETE_MARKER), 'uv 0.13.10 sha256:' + '0'.repeat(64) + '\n');
    // ```
    // What: two finished copies of the same third-party release, newer than `0.13.10`, which stay by count.
    // Why: a tool keeps its two newest finished versions, so the archive copy this run takes is the one outside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['0.14.0', '0.14.1']) { const dir = join(root, 'uv', newer); writeProgram(join(dir, 'bin', 'uv')); writeFileSync(join(dir, COMPLETE_MARKER), `uv ${newer} sha256:${'0'.repeat(64)}\n`); }
    // ```
    for newer in ["0.14.0", "0.14.1"] {
        let newer_copy: PathBuf = root.join("uv").join(newer);
        write_program(&newer_copy.join("bin").join("uv"));
        fs::write(
            newer_copy.join(COMPLETE_MARKER),
            format!("uv {newer} sha256:{}\n", "0".repeat(64)),
        )
        .expect("write the newer archive copy's completion marker");
    }
    let archive: PathBuf = root.join("uv").join("0.13.10");
    write_program(&archive.join("bin").join("uv"));
    fs::write(
        archive.join(COMPLETE_MARKER),
        "uv 0.13.10 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the archive's completion marker");
    // What: a copy a `go-install` install leaves: the executable `go install` wrote into its `GOBIN`, and nothing
    //  else, because that route writes no marker.
    // Why: those executables are the whole record of a finished Go install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const go = join(root, 'goserve', '1.0.0');
    // writeProgram(join(go, 'bin', 'goserve'));
    // ```
    // What: two finished Go copies newer than `1.0.0`, which stay by count.
    // Why: the executables `go install` wrote are one finished copy's whole record, and a tool keeps its two newest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) writeProgram(join(root, 'goserve', newer, 'bin', 'goserve'));
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        write_program(&root.join("goserve").join(newer).join("bin").join("goserve"));
    }
    let go: PathBuf = root.join("goserve").join("1.0.0");
    write_program(&go.join("bin").join("goserve"));
    // What: a copy a finished `android-sdk` install leaves: the command-line tools under `cmdline-tools/<version>`,
    //  the programs the package step wrote beside them,
    //  and the completion marker that step's end writes last.
    // Why: the marker is what says the step ended, and its text is the form
    //  `writeCompletionMarkerWithoutADigest` writes (`archive_staging/the_completion_marker.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const android = join(root, 'android-sdk', '23.0');
    // writeProgram(join(android, 'cmdline-tools', '23.0', 'bin', 'android'));
    // writeProgram(join(android, 'platform-tools', 'adb'));
    // writeFileSync(join(android, COMPLETE_MARKER), 'android-sdk 23.0\n');
    // ```
    // What: two finished Android copies newer than `23.0`, each with the marker the package step writes last.
    // Why: a tool keeps its two newest finished versions, so the Android copy this run takes is the one outside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['24.0', '25.0']) { const dir = join(root, 'android-sdk', newer); writeProgram(join(dir, 'cmdline-tools', newer, 'bin', 'android')); writeFileSync(join(dir, COMPLETE_MARKER), `android-sdk ${newer}\n`); }
    // ```
    for newer in ["24.0", "25.0"] {
        let newer_copy: PathBuf = root.join("android-sdk").join(newer);
        write_program(
            &newer_copy
                .join("cmdline-tools")
                .join(newer)
                .join("bin")
                .join("android"),
        );
        fs::write(
            newer_copy.join(COMPLETE_MARKER),
            format!("android-sdk {newer}\n"),
        )
        .expect("write the newer Android copy's completion marker");
    }
    let android: PathBuf = root.join("android-sdk").join("23.0");
    write_program(
        &android
            .join("cmdline-tools")
            .join("23.0")
            .join("bin")
            .join("android"),
    );
    write_program(&android.join("platform-tools").join("adb"));
    fs::write(android.join(COMPLETE_MARKER), "android-sdk 23.0\n")
        .expect("write the Android copy's completion marker");

    // The tool directories are listed in name order, and each version the same way, so the three lines have one order.
    let expected: Vec<String> = vec![
        format!("deleted {}", android.display()),
        format!("deleted {}", go.display()),
        format!("deleted {}", archive.display()),
    ];
    // What: this account's process table, as this control wrote it: one process of the account that shows nothing
    //  under this store.
    // Why: the prune keeps every copy a process that hides what it runs may hold, and that process comes and goes on a
    //  machine where many agents work, so a run against the machine's own table can keep every copy this case expects
    //  to be deleted (tests/toolchain.rs, the control of the unnamed tool folders, which met that on 2026-12-08).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatShowsNothing(table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_shows_nothing(&table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    let dry_run =
        fixture.run_reading_the_table(&table, &["store", "prune", "--global", "--dry-run"]);
    assert_eq!(dry_run.status.code(), Some(0), "{}", text(&dry_run.stderr));
    let mut would_delete: Vec<String> = Vec::new();
    for line in expected.iter() {
        would_delete.push(line.replace("deleted ", "would delete "));
    }
    assert_eq!(
        text(&dry_run.stdout),
        format!("{}\n", would_delete.join("\n")),
        "a dry run names each version directory it would delete"
    );
    assert!(archive.is_dir(), "a dry run deletes nothing");
    assert!(go.is_dir(), "a dry run deletes nothing");
    assert!(android.is_dir(), "a dry run deletes nothing");

    let real = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    assert_eq!(
        text(&real.stdout),
        format!("{}\n", expected.join("\n")),
        "a real run names each version directory it deleted"
    );
    assert!(!archive.exists(), "the archive copy no lock names went");
    assert!(!go.exists(), "the Go copy no lock names went");
    assert!(
        !android.exists(),
        "the marked Android copy no lock names went, as the other routes' finished copies do"
    );
    assert!(
        root.join("uv").is_dir()
            && root.join("goserve").is_dir()
            && root.join("android-sdk").is_dir(),
        "each tool's own directory stays, for the hidden names an install may have left in it"
    );
}

/// An empty result says what it is:
/// the run deleted nothing and may have left copies it cannot judge,
/// and it does not claim that every version there is named by a known lock.
/// A directory two tool ids share and a copy whose finish does not show both stand here,
/// so the second claim would be false.
#[test]
fn an_empty_prune_result_names_the_copies_it_may_not_judge() {
    let fixture = Fixture::new();
    fs::create_dir_all(global_config(&fixture)).expect("make the machine-global config");
    // What: the machine-global lock, naming one row whose id becomes the directory the copy stands in,
    //  at a version that is not installed.
    // Why: one lock row per directory is a directory this run judges, and this one is judged and kept because the
    //  version it names is the only version there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), JSON.stringify({ tools: { 'conda:bubblewrap': { request: 'conda:bubblewrap@latest', route: 'archive', version: '0.12.0', bins: ['bwrap'] } } }));
    // ```
    fs::write(
        global_config(&fixture).join(LOCK_FILE_NAME),
        "{\"tools\":{\"conda:bubblewrap\":{\"request\":\"conda:bubblewrap@latest\",\"route\":\"archive\",\"version\":\"0.12.0\",\"bins\":[\"bwrap\"]}}}",
    )
    .expect("write the machine-global lock");
    let root = global_toolchain_root(&fixture);
    // What: the copy the lock names, which this run keeps.
    // Why: a run with nothing to delete is the state the empty line is printed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = join(root, 'conda-bubblewrap', '0.12.0');
    // writeProgram(join(named, 'bin', 'bwrap'));
    // writeFileSync(join(named, COMPLETE_MARKER), 'conda:bubblewrap 0.12.0 sha256:' + '0'.repeat(64) + '\n');
    // ```
    let named: PathBuf = root.join("conda-bubblewrap").join("0.12.0");
    write_program(&named.join("bin").join("bwrap"));
    fs::write(
        named.join(COMPLETE_MARKER),
        "conda:bubblewrap 0.12.0 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the named copy's completion marker");
    // What: a copy no lock names, of a route whose finish no lock can show.
    // Why: the run keeps it, so the empty line must not claim that every version there is named by a lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const android = join(root, 'android-sdk', '23.0');
    // writeProgram(join(android, 'cmdline-tools', '23.0', 'bin', 'android'));
    // writeProgram(join(android, 'platform-tools', 'adb'));
    // ```
    let android: PathBuf = root.join("android-sdk").join("23.0");
    write_program(
        &android
            .join("cmdline-tools")
            .join("23.0")
            .join("bin")
            .join("android"),
    );
    write_program(&android.join("platform-tools").join("adb"));

    let empty = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(empty.status.code(), Some(0), "{}", text(&empty.stderr));
    let stdout = text(&empty.stdout);
    assert!(stdout.starts_with("nothing to delete under "), "{stdout}");
    assert!(
        !stdout.contains("every tool version there is named by a known lock"),
        "the line no longer claims that every version is named by a lock: {stdout}"
    );
    assert!(
        stdout.contains("a copy whose finish does not show")
            && stdout.contains("a directory this run does not judge"),
        "the line names the copies the run may not judge: {stdout}"
    );
    assert!(named.is_dir(), "a dry run deletes nothing");
    assert!(android.is_dir(), "a dry run deletes nothing");
}

/// The machine-global plan and lock under a fixture's disposable home.
fn global_config(fixture: &Fixture) -> PathBuf {
    return fixture
        .directory
        .path()
        .join("home")
        .join(".config")
        .join("monochromatic-dev")
        .join("toolchain");
}

/// What:
/// The machine-wide lock written into a fixture's own config folder,
/// naming no tool.
/// Why:
/// `store prune --global` refuses a scope whose own lock is not there,
/// because a scope with no lock says nothing about the versions it wants (F5 of the second-pass read of
/// `0.2.7-alpha.29`),
/// so a test of what that verb says needs a lock that is there and names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aGlobalLockNamingNothing = (fixture: Fixture): string => { const folder = globalConfig(fixture); mkdirSync(folder, { recursive: true }); writeFileSync(join(folder, LOCK_FILE_NAME), '{\"tools\":{}}'); return folder }
/// ```
fn a_global_lock_naming_nothing(fixture: &Fixture) -> PathBuf {
    let folder: PathBuf = global_config(fixture);
    fs::create_dir_all(&folder).expect("make the machine-wide config folder");
    fs::write(folder.join(LOCK_FILE_NAME), "{\"tools\":{}}").expect("write the machine-wide lock");
    return folder;
}

/// The machine-global toolchain root under a fixture's disposable home,
/// where the hidden names of a killed install sit inside each tool's directory.
fn global_toolchain_root(fixture: &Fixture) -> PathBuf {
    return fixture
        .directory
        .path()
        .join("home")
        .join(".local")
        .join("share")
        .join("monochromatic-dev")
        .join("toolchain-global");
}

#[test]
fn the_prune_says_which_hidden_directory_it_cannot_judge_holds_a_finished_copy() {
    let fixture = Fixture::new();
    let tool_directory = global_toolchain_root(&fixture).join("bin");
    fs::create_dir_all(&tool_directory).expect("make the tool directory");
    // The name the release before this one wrote: the purpose, the process id and its start time, and no boot or
    // namespace, so no run can judge its installer. Its marker records a digest, so the install behind it finished.
    let finished = tool_directory.join(".0.2.1.staging.42.100");
    fs::create_dir_all(&finished).expect("make the hidden directory");
    fs::write(
        finished.join(COMPLETE_MARKER),
        "bin 0.2.1 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the completion marker");
    // The same shape with nothing in it: an unpacking that a kill cut short.
    let unfinished = tool_directory.join(".0.2.2.staging.43.100");
    fs::create_dir_all(&unfinished).expect("make the hidden directory");

    a_global_lock_naming_nothing(&fixture);
    let output = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    // No known lock names this tool, so no program name is known either: the marker is all this run read.
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the installer that made it cannot be judged, so it is not removed; \
             it holds a completion marker, but no known lock names the program that would finish a copy of bin 0.2.1, \
             so deleting it by hand loses whatever that name holds, \
             which nothing publishes while its installer cannot be judged",
            finished.display()
        )),
        "the line says what the run read and what deleting it costs: {stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the installer that made it cannot be judged, so it is not removed; \
             it holds no completion marker, so deleting it by hand loses no finished copy, \
             once no install uses it",
            unfinished.display()
        )),
        "the line says there is no finished copy to lose: {stderr}"
    );
    assert!(finished.is_dir(), "a dry run removes nothing: {stderr}");
    assert!(unfinished.is_dir(), "a dry run removes nothing: {stderr}");
}

/// Writes a program a completed install holds,
/// with its execute bits set where the platform has them.
fn write_program(path: &Path) {
    fs::create_dir_all(path.parent().expect("a parent directory"))
        .expect("make the program's folder");
    fs::write(path, "#!/bin/sh\n").expect("write the program");
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`.
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .expect("the program's metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("set the program's execute bits");
    }
}

/// What:
/// Writes the `package.xml` the Android SDK writes into a package's own directory once it installed it,
/// holding one made-up element,
/// because no rule of this crate reads inside the file.
/// Why:
/// An Android copy an earlier release installed carries one per package,
/// and a copy whose install was killed after its last package carries every one of them too,
/// while an install cut short earlier than that carries fewer;
/// the shape this crate reads is the directories and the programs,
/// and the records are what make the copy the
/// one a person would still have on a machine whose SDK predates the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write_the_sdks_record_of_a_package(directory: string, name: string): void
/// ```
fn write_the_sdks_record_of_a_package(
    directory: &Path,
    name: &str,
) {
    // What: the package's own directory, which the SDK makes before it writes the record.
    // Why: the record sits beside the files the package placed, and a directory the case has not made yet is the
    //  normal state for a package that holds nothing but its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(directory, { recursive: true });
    // ```
    fs::create_dir_all(directory).expect("make the package's directory");
    fs::write(
        directory.join("package.xml"),
        format!("<package name=\"{name}\"/>\n"),
    )
    .expect("write the SDK's record of the package");
}

/// What:
/// Writes the copy an `android-sdk` install leaves before it writes the completion marker:
/// the command-line tools of the version,
/// one directory per package the plan names with the SDK's own record inside it,
/// the programs those packages hold,
/// and no marker.
/// Why:
/// That is the copy every Android install of an earlier release left,
/// and the copy an install killed between its last package and its marker leaves,
/// so it is the state the line about a kept copy is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function an_unmarked_android_copy(root: string, version: string): string
/// ```
fn an_unmarked_android_copy(
    root: &Path,
    version: &str,
) -> PathBuf {
    // What: the version directory's own path, which is what every package sits inside.
    // Why: `ANDROID_HOME` is that directory, and the packages are written below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = join(root, 'android-sdk', version);
    // ```
    let copy: PathBuf = root.join("android-sdk").join(version);
    write_program(
        &copy
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("android"),
    );
    write_program(
        &copy
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("sdkmanager"),
    );
    write_program(&copy.join("platform-tools").join("adb"));
    write_program(&copy.join("platform-tools").join("fastboot"));
    write_the_sdks_record_of_a_package(&copy.join("platform-tools"), "platform-tools");
    write_the_sdks_record_of_a_package(
        &copy.join("platforms").join("android-37.0"),
        "platforms;android-37.0",
    );
    write_the_sdks_record_of_a_package(
        &copy.join("build-tools").join("37.0.0"),
        "build-tools;37.0.0",
    );
    write_the_sdks_record_of_a_package(
        &copy.join("ndk").join("29.0.13846066"),
        "ndk;29.0.13846066",
    );
    return copy;
}

/// What:
/// The line this command says about one copy it keeps for want of the completion marker,
/// in the words the binary prints.
/// Why:
/// The control compares the whole sentence,
/// so a line that stopped saying the copy is kept,
/// why,
/// or whose hand removes it fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function the_line_about_a_kept_copy(copy: string): string
/// ```
fn the_line_about_a_kept_copy(copy: &Path) -> String {
    return format!(
        "chromapm: kept {}: it carries no completion marker, so nothing shows an install of it finished, and no \
         lock this run reads names it at that version; delete the directory by hand if no lock of yours wants it",
        copy.display()
    );
}

/// The silence this round ends:
/// an Android copy an earlier release installed carries every package record and no completion marker,
/// at a version no known lock names,
/// and `store prune` used to keep it without a word about it.
/// Now the dry run and the real run each say one line naming it,
/// say that the missing marker is why it is kept,
/// and say that removing the directory is a person's to do,
/// and neither deletes anything.
#[test]
fn the_prune_names_an_unmarked_android_copy_no_known_lock_names_and_deletes_nothing() {
    let fixture = Fixture::new();
    // What: the machine-wide lock, naming no tool at all.
    // Why: a copy is judged in the state no known lock names its version, and this is that state with no row beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), '{"tools":{}}');
    // ```
    a_global_lock_naming_nothing(&fixture);
    let root = global_toolchain_root(&fixture);
    let copy: PathBuf = an_unmarked_android_copy(&root, "23.0");

    let dry_run = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(dry_run.status.code(), Some(0), "{}", text(&dry_run.stderr));
    assert!(
        text(&dry_run.stderr).contains(&the_line_about_a_kept_copy(&copy)),
        "a dry run names the copy it keeps for want of a marker: {}",
        text(&dry_run.stderr)
    );
    assert!(copy.is_dir(), "a dry run deletes nothing");

    let real = fixture.run(&["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    assert!(
        text(&real.stderr).contains(&the_line_about_a_kept_copy(&copy)),
        "a real run says the same line about the same copy: {}",
        text(&real.stderr)
    );
    assert!(
        !text(&real.stdout).contains(&copy.display().to_string()),
        "the copy is kept, so no line of the run's report may say it went: {}",
        text(&real.stdout)
    );
    assert!(
        copy.join("platform-tools").join("adb").is_file(),
        "nothing of the copy this run names is taken"
    );
}

/// The other half of the same rule,
/// and the reason the line cannot be keyed to a folder or to a missing marker alone:
/// a copy a known lock names at its own version stays by the rule this command already had,
/// so no line may tell a person to consider removing it.
#[test]
fn the_prune_says_nothing_about_an_unmarked_android_copy_a_known_lock_names() {
    let fixture = Fixture::new();
    fs::create_dir_all(global_config(&fixture)).expect("make the machine-global config");
    // What: the machine-wide lock, naming the copy's own version.
    // Why: a version a known lock names is one another tree may run, so this command never judges it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), JSON.stringify({ tools: { 'android-sdk': { request: 'android-sdk@23.0', version: '23.0', route: 'android-sdk', bins: ['android', 'sdkmanager', 'avdmanager', 'adb', 'fastboot'], env: {}, options: { androidPackages: ['platform-tools'] } } } }));
    // ```
    fs::write(
        global_config(&fixture).join(LOCK_FILE_NAME),
        "{\"tools\":{\"android-sdk\":{\"request\":\"android-sdk@23.0\",\"version\":\"23.0\",\"route\":\"android-sdk\",\"bins\":[\"android\",\"sdkmanager\",\"avdmanager\",\"adb\",\"fastboot\"],\"env\":{},\"options\":{\"androidPackages\":[\"platform-tools\"]}}}}",
    )
    .expect("write the machine-wide lock");
    let root = global_toolchain_root(&fixture);
    let copy: PathBuf = an_unmarked_android_copy(&root, "23.0");

    let real = fixture.run(&["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    assert!(
        !text(&real.stderr).contains("chromapm: kept"),
        "a copy a known lock names is no copy to tell a person about: {}",
        text(&real.stderr)
    );
    assert!(copy.is_dir(), "a version a known lock names stays");
}

/// The line changes no decision:
/// a marked Android copy no known lock names is removed exactly as it was before the line existed,
/// the unmarked one beside it is kept and named,
/// and the run's report holds the one deletion and not the kept copy.
#[test]
fn the_marked_android_copy_still_goes_while_the_unmarked_one_is_named_and_kept() {
    let fixture = Fixture::new();
    a_global_lock_naming_nothing(&fixture);
    let root = global_toolchain_root(&fixture);
    let unmarked: PathBuf = an_unmarked_android_copy(&root, "23.0");
    // What: the copy a finished install of this release leaves, which differs from the one above by its marker.
    // Why: the marker is the whole difference between a copy this walk deletes and one it keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = join(root, 'android-sdk', '24.0');
    // writeProgram(join(marked, 'cmdline-tools', '24.0', 'bin', 'android'));
    // writeFileSync(join(marked, COMPLETE_MARKER), 'android-sdk 24.0\n');
    // ```
    // What: two marked copies newer than `24.0`, which stay by count.
    // Why: a tool keeps its two newest finished versions, so the marked copy this run deletes is the one outside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['25.0', '26.0']) { const dir = join(root, 'android-sdk', newer); writeProgram(join(dir, 'cmdline-tools', newer, 'bin', 'android')); writeFileSync(join(dir, COMPLETE_MARKER), `android-sdk ${newer}\n`); }
    // ```
    for newer in ["25.0", "26.0"] {
        let newer_copy: PathBuf = root.join("android-sdk").join(newer);
        write_program(
            &newer_copy
                .join("cmdline-tools")
                .join(newer)
                .join("bin")
                .join("android"),
        );
        fs::write(
            newer_copy.join(COMPLETE_MARKER),
            format!("android-sdk {newer}\n"),
        )
        .expect("write the newer marked copy's completion marker");
    }
    let marked: PathBuf = root.join("android-sdk").join("24.0");
    write_program(
        &marked
            .join("cmdline-tools")
            .join("24.0")
            .join("bin")
            .join("android"),
    );
    fs::write(marked.join(COMPLETE_MARKER), "android-sdk 24.0\n")
        .expect("write the marked copy's completion marker");

    // What: this account's process table, as this control wrote it: one process of the account that shows nothing
    //  under this store.
    // Why: a process that hides what it runs keeps every copy it may hold, so a run against the machine's own table
    //  can keep the marked copy this case is about (tests/toolchain.rs, the control of the unnamed tool folders).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatShowsNothing(table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_shows_nothing(&table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    let dry_run =
        fixture.run_reading_the_table(&table, &["store", "prune", "--global", "--dry-run"]);
    assert_eq!(dry_run.status.code(), Some(0), "{}", text(&dry_run.stderr));
    assert!(
        text(&dry_run.stderr).contains(&the_line_about_a_kept_copy(&unmarked)),
        "the copy no marker calls finished is named: {}",
        text(&dry_run.stderr)
    );
    assert!(
        !text(&dry_run.stderr).contains(&the_line_about_a_kept_copy(&marked)),
        "a marked copy is judged and removed, so no line may say it is kept: {}",
        text(&dry_run.stderr)
    );
    assert_eq!(
        text(&dry_run.stdout),
        format!("would delete {}\n", marked.display()),
        "the marked copy is the only one this run would take"
    );

    let real = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    assert_eq!(
        text(&real.stdout),
        format!("deleted {}\n", marked.display()),
        "a marked Android copy no known lock names goes, as it did before this line existed"
    );
    assert!(!marked.exists(), "the marked copy went");
    assert!(unmarked.is_dir(), "the copy the line names is kept");
    assert!(
        text(&real.stderr).contains(&the_line_about_a_kept_copy(&unmarked)),
        "the real run says the same line about the copy it keeps: {}",
        text(&real.stderr)
    );
}

/// Writes the lock that names `fixtool` and the program that finishes its install,
/// so a `store prune` run is told about the tool as a known lock tells it.
fn a_lock_that_names_fixtool(fixture: &Fixture) -> PathBuf {
    let lock = fixture.directory.path().join("fixtool.lock.json");
    fs::write(
        &lock,
        r#"{"schemaVersion":1,"tools":{"fixtool":{"request":"github:example/fixtool@latest","version":"1.0.0","route":"archive","bins":["fixtool"],"env":{},"options":{},"artifacts":{}}}}"#,
    )
    .expect("write the lock that names the tool");
    return lock;
}

#[test]
fn the_prune_says_whether_the_version_stands_finished_beside_a_name_it_cannot_judge() {
    let fixture = Fixture::new();
    // A lock this run is told about names the tool and the program that finishes its install.
    let lock = a_lock_that_names_fixtool(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("fixtool");
    // The version at its own name, and its program cut to twelve bytes under its marker: the read is a completion
    // marker and a program found, so this run reads the version as finished while a start of it fails.
    let version_directory = tool_directory.join("1.0.0");
    write_program(&version_directory.join("release-folder").join("fixtool"));
    fs::write(
        version_directory.join("release-folder").join("fixtool"),
        "#!/bin/sh\nec",
    )
    .expect("cut the program at the version's name short");
    fs::write(
        version_directory.join(COMPLETE_MARKER),
        "fixtool 1.0.0 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the version's completion marker");
    // A second finished copy of that same version under a name no run can judge.
    let second = tool_directory.join(".1.0.0.staging.42.100");
    write_program(&second.join("release-folder").join("fixtool"));
    fs::write(
        second.join(COMPLETE_MARKER),
        "fixtool 1.0.0 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the hidden copy's completion marker");

    // What: the machine-wide lock, which this scope's own lock has to be even when a `--lockfile` names another one.
    // Why: a scope with no lock of its own refuses the verb (F5 of the second-pass read of `0.2.7-alpha.29`), and the
    //  `--lockfile` file is read beside it.
    a_global_lock_naming_nothing(&fixture);
    let output = fixture.run(&[
        "store",
        "prune",
        "--global",
        "--dry-run",
        "--lockfile",
        lock.to_str().expect("utf-8"),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    // The version's own name reads as finished by the same test the hidden one is read by: a completion marker and a
    // program found, no size and no digest, so a program cut short under its marker still reads as finished.
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the installer that made it cannot be judged, so it is not removed; \
             it holds a second finished copy of fixtool 1.0.0, \
             because 1.0.0 holds its completion marker and its program at its name, \
             and deleting it by hand loses that second copy",
            second.display()
        )),
        "the line says what it read at the version's name and what deleting it costs: {stderr}"
    );
    assert!(
        !stderr.contains("loses only that second copy"),
        "the line draws no conclusion about the copy the version keeps: {stderr}"
    );
    assert!(
        !stderr.contains("is finished at its name"),
        "the line names the read, not a finished version: {stderr}"
    );
    assert!(second.is_dir(), "a dry run removes nothing: {stderr}");
}

#[test]
fn the_prune_says_a_finished_copy_at_a_name_it_cannot_judge_is_the_versions_only_one_here() {
    let fixture = Fixture::new();
    let lock = a_lock_that_names_fixtool(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("fixtool");
    // A finished copy of the version under a name no run can judge, and no version directory at all: what a kill after
    // the marker leaves when the unpacking had not yet given the version its name.
    let only: PathBuf = tool_directory.join(".1.0.0.staging.42.100");
    write_program(&only.join("release-folder").join("fixtool"));
    fs::write(
        only.join(COMPLETE_MARKER),
        "fixtool 1.0.0 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the hidden copy's completion marker");

    // What: the machine-wide lock, which this scope's own lock has to be even when a `--lockfile` names another one.
    // Why: a scope with no lock of its own refuses the verb (F5 of the second-pass read of `0.2.7-alpha.29`), and the
    //  `--lockfile` file is read beside it.
    a_global_lock_naming_nothing(&fixture);
    let output = fixture.run(&[
        "store",
        "prune",
        "--global",
        "--dry-run",
        "--lockfile",
        lock.to_str().expect("utf-8"),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the installer that made it cannot be judged, so it is not removed; \
             it holds a finished copy of fixtool 1.0.0, \
             and deleting it by hand loses that copy, \
             which nothing publishes while its installer cannot be judged",
            only.display()
        )),
        "the line says the copy is the version's only one here: {stderr}"
    );
    assert!(
        !stderr.contains("second finished copy"),
        "nothing is at the version's name, so nothing makes this a second copy: {stderr}"
    );
    assert!(only.is_dir(), "a dry run removes nothing: {stderr}");
}

/// What:
/// The identifier of the boot these tests run in,
/// which is the boot the binary they start reads too.
/// Why:
/// A name of this boot is judged by its start time and its process namespace,
/// so a control that writes one has to carry the boot the run compares against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisBoot(): string { return readFileSync('/proc/sys/kernel/random/boot_id', 'utf8').trim(); }
/// ```
fn this_boot() -> String {
    let text: String =
        fs::read_to_string("/proc/sys/kernel/random/boot_id").expect("this boot's identifier");
    return text.trim().to_string();
}

/// What:
/// The inode number of the process namespace these tests run in,
/// which is the namespace the binary they start is in too.
/// Why:
/// A name of another process namespace is one this run may not judge,
/// and a name of this one is judged,
/// so a control writing either has to know which it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisNamespace(): bigint {
///   return BigInt(readlinkSync('/proc/self/ns/pid').replace(/^pid:\[/, '').replace(/\]$/, ''));
/// }
/// ```
fn this_namespace() -> u64 {
    let target: PathBuf = fs::read_link("/proc/self/ns/pid").expect("this process namespace");
    let text: String = target.display().to_string();
    let inside: &str = text.trim_start_matches("pid:[").trim_end_matches(']');
    return inside.parse().expect("a namespace inode number");
}

/// A copy a `store prune` moved aside to delete whose name carries no boot and no process namespace is named in
/// one line that says no run removes it,
/// because no boot can differ from it and no run ever judges the process that wrote it.
/// The short name is the one `hidden_sibling` writes when the run cannot read its own boot or namespace,
/// and the purpose `removing` is this release's,
/// so the run that wrote it is a this-release prune in such a process and not an install of an earlier shape.
#[test]
fn the_prune_says_no_run_removes_a_copy_it_moved_aside_whose_name_carries_no_place() {
    let fixture = Fixture::new();
    a_global_lock_naming_nothing(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("uv");
    fs::create_dir_all(&tool_directory).expect("make the tool directory");
    // What: a copy under the name a prune writes for what it is removing, one file left in it.
    // Why: that is the state a kill inside a removal leaves once the run that made it cannot be judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takenAside = toolDirectory.join('.0.13.10.removing.42.100');
    // mkdirSync(join(takenAside, 'bin'), { recursive: true });
    // writeFileSync(join(takenAside, 'bin', 'uv'), 'part');
    // ```
    let taken_aside: PathBuf = tool_directory.join(".0.13.10.removing.42.100");
    fs::create_dir_all(taken_aside.join("bin")).expect("make the copy that was moved aside");
    fs::write(taken_aside.join("bin").join("uv"), "part").expect("leave one file of it");

    let output = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the run that moved it aside to remove it cannot be judged, so it is not removed; \
             no `store prune` removes it, not even after a reboot, \
             because its name carries no boot and no process namespace to judge the run that moved it aside by; \
             deleting it by hand loses nothing a prune would keep, \
             because the run that moved it aside chose to delete this copy whatever the known locks say",
            taken_aside.display()
        )),
        "the line says no run removes it and what deleting it by hand costs: {stderr}"
    );
    assert!(
        !stderr.contains("a prune after a reboot"),
        "no run after a reboot judges a name that carries no boot, and the line promises none: {stderr}"
    );
    assert!(taken_aside.is_dir(), "a dry run removes nothing: {stderr}");
}

/// A copy a prune moved aside whose name carries this boot and this process namespace but no start time is named in one
/// line that says only a run after a reboot removes it,
/// because a run of this boot reads the zero as a moment nobody reported.
#[test]
fn the_prune_says_only_a_run_after_a_reboot_removes_a_copy_whose_name_carries_no_start_time() {
    let fixture = Fixture::new();
    a_global_lock_naming_nothing(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("uv");
    fs::create_dir_all(&tool_directory).expect("make the tool directory");
    // What: the name a run writes when it could read its boot and its namespace but not its own start time.
    // Why: a run killed there leaves a copy this boot cannot place, and the zero in the name is the whole reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takenAside = toolDirectory.join(`.0.12.0.removing.42.0.${thisNamespace()}.${thisBoot()}`);
    // mkdirSync(join(takenAside, 'bin'), { recursive: true });
    // writeFileSync(join(takenAside, 'bin', 'uv'), 'part');
    // ```
    let taken_aside: PathBuf = tool_directory.join(format!(
        ".0.12.0.removing.42.0.{}.{}",
        this_namespace(),
        this_boot()
    ));
    fs::create_dir_all(taken_aside.join("bin")).expect("make the copy that was moved aside");
    fs::write(taken_aside.join("bin").join("uv"), "part").expect("leave one file of it");

    let output = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the run that moved it aside to remove it cannot be judged, so it is not removed; \
             no `store prune` in this boot removes it, \
             because the name carries no start time to judge the run that moved it aside by, \
             and a prune after a reboot that can read its own boot and process namespace removes it; \
             deleting it by hand loses nothing a prune would keep, \
             because the run that moved it aside chose to delete this copy whatever the known locks say",
            taken_aside.display()
        )),
        "the line names the run after a reboot and no run of this boot: {stderr}"
    );
    assert!(taken_aside.is_dir(), "a dry run removes nothing: {stderr}");
}

/// A copy a prune moved aside whose name another process namespace wrote is named in one line that says a run in that
/// namespace removes it and no run in this one judges it,
/// because a process number means one thing inside the namespace that gave it out.
#[test]
fn the_prune_says_a_run_in_that_namespace_removes_a_copy_another_namespace_wrote() {
    let fixture = Fixture::new();
    a_global_lock_naming_nothing(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("uv");
    fs::create_dir_all(&tool_directory).expect("make the tool directory");
    // What: the name of a copy a prune in another process namespace moved aside, one number beside this namespace.
    // Why: this run holds no process number of that namespace, so it may not judge the run that wrote the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takenAside = toolDirectory.join(`.0.11.0.removing.42.100.${thisNamespace() + 1n}.${thisBoot()}`);
    // mkdirSync(join(takenAside, 'bin'), { recursive: true });
    // writeFileSync(join(takenAside, 'bin', 'uv'), 'part');
    // ```
    let taken_aside: PathBuf = tool_directory.join(format!(
        ".0.11.0.removing.42.100.{}.{}",
        this_namespace() + 1,
        this_boot()
    ));
    fs::create_dir_all(taken_aside.join("bin")).expect("make the copy that was moved aside");
    fs::write(taken_aside.join("bin").join("uv"), "part").expect("leave one file of it");

    let output = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the run that moved it aside to remove it cannot be judged, so it is not removed; \
             no `store prune` of this process namespace judges it before a reboot, \
             a prune in the namespace that wrote it removes it once that run has ended \
             when its reads of that run and of its own boot and process namespace answer, \
             and a prune after a reboot that can read its own boot and process namespace removes it; \
             deleting it by hand loses nothing a prune would keep, \
             because the run that moved it aside chose to delete this copy whatever the known locks say",
            taken_aside.display()
        )),
        "the line names the namespace that removes it and this one that does not: {stderr}"
    );
    assert!(
        !stderr.contains("`store prune` of this process namespace removes it"),
        "no run of this namespace judges a name another namespace wrote before a reboot: {stderr}"
    );
    assert!(taken_aside.is_dir(), "a dry run removes nothing: {stderr}");
}

#[test]
fn the_prune_names_the_tool_id_a_lock_spells_when_it_leaves_a_hidden_name() {
    let fixture = Fixture::new();
    // What: a lock row whose id holds a colon, which the directory name cannot, and a tool directory spelled the way
    //  the install spells it.
    // Why: a line that printed the directory name as the tool id sends a person looking for a plan row that no plan
    //  can hold; this repository's own lock spells eight `archive` ids that way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = join(fixture.directory.path(), 'cargo-lint.lock.json');
    // writeFileSync(lock, JSON.stringify({ tools: { 'cargo:monochromatic-lint': { request: 'github:Aquaticats/Monochromatic@latest', version: '0.5.2-alpha.31', route: 'archive', bins: ['monochromatic-lint'], options: { tagPrefix: 'monochromatic-lint-v' } } } }));
    // ```
    let lock: PathBuf = fixture.directory.path().join("cargo-lint.lock.json");
    fs::write(
        &lock,
        r#"{"schemaVersion":1,"tools":{"cargo:monochromatic-lint":{"request":"github:Aquaticats/Monochromatic@latest","version":"0.5.2-alpha.31","route":"archive","bins":["monochromatic-lint"],"env":{},"options":{"tagPrefix":"monochromatic-lint-v"},"artifacts":{}}}}"#,
    )
    .expect("write the lock that names the tool");
    let tool_directory = global_toolchain_root(&fixture).join("cargo-monochromatic-lint");
    // What: a name an earlier release wrote, which carries no boot and no namespace, under a version the lock names.
    // Why: such a name is never judged, so this run prints what it read there and leaves the directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hidden = toolDirectory.join('.0.5.2-alpha.31.staging.42.100');
    // writeProgram(join(hidden, 'bin', 'monochromatic-lint'));
    // writeFileSync(join(hidden, COMPLETE_MARKER), 'cargo:monochromatic-lint 0.5.2-alpha.31 sha256:' + '0'.repeat(64) + '\n');
    // ```
    let hidden: PathBuf = tool_directory.join(".0.5.2-alpha.31.staging.42.100");
    write_program(&hidden.join("bin").join("monochromatic-lint"));
    fs::write(
        hidden.join(COMPLETE_MARKER),
        "cargo:monochromatic-lint 0.5.2-alpha.31 sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    )
    .expect("write the hidden copy's completion marker");
    a_global_lock_naming_nothing(&fixture);
    let output = fixture.run(&[
        "store",
        "prune",
        "--global",
        "--dry-run",
        "--lockfile",
        lock.to_str().expect("utf-8"),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains("of cargo:monochromatic-lint 0.5.2-alpha.31"),
        "the line names the tool id a lock spells, not the directory's own name: {stderr}"
    );
    assert!(
        !stderr.contains("of cargo-monochromatic-lint 0.5.2-alpha.31"),
        "the directory's own name is no tool id: {stderr}"
    );
    assert!(hidden.is_dir(), "a dry run removes nothing: {stderr}");
}

#[test]
fn the_prune_says_a_name_it_cannot_judge_that_holds_no_finished_copy_loses_nothing() {
    let fixture = Fixture::new();
    let lock = a_lock_that_names_fixtool(&fixture);
    let tool_directory = global_toolchain_root(&fixture).join("fixtool");
    // The program and no completion marker: an unpacking a kill cut short, under a name no run can judge.
    let unfinished: PathBuf = tool_directory.join(".1.0.0.staging.42.100");
    write_program(&unfinished.join("release-folder").join("fixtool"));

    // What: the machine-wide lock, which this scope's own lock has to be even when a `--lockfile` names another one.
    // Why: a scope with no lock of its own refuses the verb (F5 of the second-pass read of `0.2.7-alpha.29`), and the
    //  `--lockfile` file is read beside it.
    a_global_lock_naming_nothing(&fixture);
    let output = fixture.run(&[
        "store",
        "prune",
        "--global",
        "--dry-run",
        "--lockfile",
        lock.to_str().expect("utf-8"),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(&format!(
            "chromapm: left {}: the installer that made it cannot be judged, so it is not removed; \
             it holds no finished copy, so deleting it by hand loses no finished copy, \
             once no install uses it",
            unfinished.display()
        )),
        "the line says no finished copy is there to lose: {stderr}"
    );
    assert!(
        !stderr.contains("loses that copy"),
        "the line names no copy the directory does not hold: {stderr}"
    );
    assert!(
        !stderr.contains("completion marker,"),
        "a known lock names the program, so the marker alone is not the whole read: {stderr}"
    );
    assert!(unfinished.is_dir(), "a dry run removes nothing: {stderr}");
}

#[test]
fn install_help_shows_the_tool_argument_and_the_prefixes_it_can_add() {
    let fixture = Fixture::new();
    let output = fixture.run(&["install", "--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let help = text(&output.stdout);
    assert!(
        help.contains("[TOOL]..."),
        "the usage line shows the argument:\n{help}"
    );
    for prefix in ["cargo:<crate>", "npm:<package>", "go:<module>"] {
        assert!(
            help.contains(prefix),
            "{prefix} is missing from the argument's help:\n{help}"
        );
    }
    assert!(help.contains("the newest when none is given"), "{help}");
}

#[test]
fn update_help_names_the_status_of_a_lock_written_with_tools_held() {
    let fixture = Fixture::new();
    let output = fixture.run(&["update", "--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let help = text(&output.stdout);
    assert!(
        help.contains("ends 3"),
        "a caller reads the status of a run that held a tool here:\n{help}"
    );
    assert!(help.contains("held"), "{help}");
}

#[test]
fn install_adds_nothing_for_a_bare_name_that_is_neither_an_id_nor_a_request() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let plan_before =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan");
    let lock_before =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read the lock");
    let output = fixture.run(&["install", "fastmod"]);
    assert_eq!(
        output.status.code(),
        Some(USAGE_EXIT_CODE),
        "{}",
        text(&output.stderr)
    );
    let stderr = text(&output.stderr);
    assert!(stderr.contains("\"fastmod\""), "{stderr}");
    assert!(
        stderr.contains(PLAN_FILE_NAME),
        "the plan is named: {stderr}"
    );
    assert!(
        stderr.contains("README.md"),
        "the entry shapes are named: {stderr}"
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan"),
        plan_before
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read the lock"),
        lock_before
    );
    assert!(
        !fixture
            .directory
            .path()
            .join("home")
            .join(".local")
            .exists(),
        "nothing was installed under the home"
    );
}

#[test]
fn install_refuses_a_route_it_cannot_add_and_names_the_readme() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let plan_before =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan");
    let output = fixture.run(&["install", "github:FiloSottile/age"]);
    assert_eq!(
        output.status.code(),
        Some(USAGE_EXIT_CODE),
        "{}",
        text(&output.stderr)
    );
    let stderr = text(&output.stderr);
    assert!(stderr.contains("github:"), "{stderr}");
    assert!(stderr.contains("README.md"), "{stderr}");
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan"),
        plan_before
    );
}

#[test]
fn a_frozen_lockfile_check_accepts_an_existing_id_as_an_argument_and_writes_nothing() {
    let fixture = Fixture::new();
    fixture.sign_lock(&fixture.work());
    let plan_before =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan");
    let lock_before =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read the lock");
    let output = fixture.run(&["i", "--lockfile-only", "--frozen-lockfile", "cargo:fd-find"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read the plan"),
        plan_before
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read the lock"),
        lock_before
    );
}

#[test]
fn a_global_install_refuses_to_add_a_tool_offline_and_leaves_the_machine_files_as_they_were() {
    let fixture = Fixture::new();
    let config = global_config(&fixture);
    fs::create_dir_all(&config).expect("make the config directory");
    fs::write(config.join(PLAN_FILE_NAME), PLAN).expect("write the global plan");
    fs::write(config.join(LOCK_FILE_NAME), OLD_LOCK).expect("write the global lock");
    fixture.sign_lock(&config);
    let plan_before =
        fs::read_to_string(config.join(PLAN_FILE_NAME)).expect("read the global plan");
    let lock_before =
        fs::read_to_string(config.join(LOCK_FILE_NAME)).expect("read the global lock");
    let output = fixture.run(&["i", "-g", "--lockfile-only", "--offline", "cargo:fastmod"]);
    assert_eq!(
        output.status.code(),
        Some(USAGE_EXIT_CODE),
        "{}",
        text(&output.stderr)
    );
    let stderr = text(&output.stderr);
    assert!(stderr.contains("cargo:fastmod"), "{stderr}");
    assert!(
        stderr.contains("--offline"),
        "the switch that refused is named: {stderr}"
    );
    assert_eq!(
        fs::read_to_string(config.join(PLAN_FILE_NAME)).expect("read the global plan"),
        plan_before
    );
    assert_eq!(
        fs::read_to_string(config.join(LOCK_FILE_NAME)).expect("read the global lock"),
        lock_before
    );
}

//region The tool folders no known lock names, said before the prune deletes

/// The words every line about an unnamed tool folder starts with and ends with.
/// Why:
/// A control reads the lines this round added out of a standard error stream that carries other notices as well,
/// and it holds both ends of each line:
/// the folder in the middle and the flag that answers it at the end.
const THE_UNNAMED_FOLDER_LINE: &str = "chromapm: no lock this run reads names the tool folder ";

/// What:
/// The machine-wide lock one case of this region writes:
/// `uv` at the version installed,
/// whose folder is named,
/// and `conda:bubblewrap` at a version that is not installed,
/// whose folder is named at another version.
/// Why:
/// The two are the two states a folder can be in while this run deletes a copy from it,
/// and the case holds that only one of them earns a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LOCK_OF_THE_REGION = JSON.stringify({ schemaVersion: 1, tools: { uv: {...}, 'conda:bubblewrap': {...} } });
/// ```
const THE_LOCK_OF_THE_REGION: &str = r#"{"schemaVersion":1,"tools":{"uv":{"request":"github:astral-sh/uv@0.13.10","version":"0.13.10","route":"archive","bins":["uv"],"env":{},"options":{},"artifacts":{}},"conda:bubblewrap":{"request":"conda:bubblewrap@0.12.0","version":"0.12.0","route":"archive","bins":["bwrap"],"env":{},"options":{},"artifacts":{}}}}"#;

/// What:
/// The lines of `stderr` this region is about,
/// in the order they were written.
/// Why:
/// The command says other things on standard error in other states,
/// and a control about these lines must not depend on whether another notice appears beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnnamedFolderLines(stderr: string): string[] { return stderr.split('\n').filter((line) => line.startsWith(THE_UNNAMED_FOLDER_LINE)); }
/// ```
fn the_unnamed_folder_lines(stderr: &str) -> Vec<String> {
    return stderr
        .lines()
        .filter(|line| return line.starts_with(THE_UNNAMED_FOLDER_LINE))
        .map(|line| return line.to_string())
        .collect();
}

/// What:
/// A finished `archive` copy at `version` of the tool whose folder is `name`,
/// holding `program` and the completion marker an install writes last.
/// Why:
/// A copy whose finish shows is the copy the walk judges,
/// so a folder holding one is a folder this run deletes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_finished_archive_copy(root: string, name: string, version: string, program: string): string
/// ```
fn a_finished_archive_copy(
    root: &Path,
    name: &str,
    version: &str,
    program: &str,
) -> PathBuf {
    let directory: PathBuf = root.join(name).join(version);
    write_program(&directory.join("bin").join(program));
    fs::write(
        directory.join(COMPLETE_MARKER),
        format!("{name} {version} sha256:{}\n", "0".repeat(64)),
    )
    .expect("write the copy's completion marker");
    return directory;
}

/// What:
/// The process number the table of these controls names for a process of this account that shows nothing under the
/// store,
/// and for one that hides what it runs.
/// Why:
/// A table's entries are named by the numbers the kernel gives processes,
/// so a fixture writes numbers of its own and a reader can tell which entry a line is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING = '4242';
/// const THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS = '4243';
/// ```
const THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING: &str = "4242";
const THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS: &str = "4243";

/// What:
/// The process number of a second process that hides what it runs,
/// for the case whose table holds both reasons at once.
/// Why:
/// A table's entries are told apart by the numbers the kernel gives processes,
/// and the two reasons need one process each in one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PID_OF_A_SECOND_PROCESS_THAT_HIDES_WHAT_IT_RUNS = '4244';
/// ```
const THE_PID_OF_A_SECOND_PROCESS_THAT_HIDES_WHAT_IT_RUNS: &str = "4244";

/// What:
/// A process table a control owns,
/// in the fixture's own folder,
/// holding no process yet.
/// Why:
/// The prune walks this account's process table before it deletes,
/// so a control of what it does with such a process needs a table whose entries it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProcessTableTheControlOwns(fixture: Fixture): string { const table = join(fixture.directory.path(), 'process-table'); mkdirSync(table, { recursive: true }); return table; }
/// ```
fn a_process_table_the_control_owns(fixture: &Fixture) -> PathBuf {
    let table: PathBuf = fixture.directory.path().join("process-table");
    fs::create_dir_all(&table).expect("make the process table the control owns");
    return table;
}

/// What:
/// One process of that table that shows nothing under the store:
/// it runs `/bin/true`,
/// stands in the table's own folder,
/// holds no file open and has mapped nothing.
/// Why:
/// Such a process stands for every process of a quiet machine:
/// the walk reads its four records and finds none of them under the store,
/// so it keeps no copy for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProcessThatShowsNothing(table: string, pid: string): void { const process = join(table, pid); mkdirSync(join(process, 'fd'), { recursive: true }); symlinkSync('/bin/true', join(process, 'exe')); symlinkSync(table, join(process, 'cwd')); writeFileSync(join(process, 'maps'), ''); }
/// ```
fn a_process_that_shows_nothing(
    table: &Path,
    pid: &str,
) {
    let process: PathBuf = table.join(pid);
    fs::create_dir_all(process.join("fd")).expect("make the process's descriptor table");
    std::os::unix::fs::symlink("/bin/true", process.join("exe"))
        .expect("name the program the process runs");
    std::os::unix::fs::symlink(table, process.join("cwd"))
        .expect("name the folder the process stands in");
    fs::write(process.join("maps"), "").expect("write the process's map table");
}

/// What:
/// One process of that table that hides what it runs and whose start cannot be read.
/// Why:
/// These are the two states the prune's rule is written for and this machine cannot be made to hold:
/// the machine's own table refuses the four records of a process that made itself non-dumpable,
/// and it keeps answering `stat` for that process,
/// while the arm that keeps every copy is the one a start nobody can read reaches.
/// A plain file where the machine's table holds a link is a record this walk cannot read (`EINVAL`),
/// and bytes that are no `stat` record are a start it cannot place,
/// so the entry is the state of a table mounted to hide the records of the processes it lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProcessThatHidesWhatItRunsAndWhoseStartCannotBeRead(table: string, pid: string): void { const process = join(table, pid); mkdirSync(process, { recursive: true }); writeFileSync(join(process, 'exe'), ''); writeFileSync(join(process, 'stat'), 'not a record of a process\n'); }
/// ```
fn a_process_that_hides_what_it_runs_and_whose_start_cannot_be_read(
    table: &Path,
    pid: &str,
) {
    let process: PathBuf = table.join(pid);
    fs::create_dir_all(&process).expect("make the process's folder");
    // What: a plain file where the machine's table holds a link to the program the process runs.
    // Why: a read of it is refused with `EINVAL`, which is the arm the walk answers as "this process hides what it
    //  runs" for a refusal that is not the process's own absence.
    fs::write(process.join("exe"), "").expect("make a record the walk cannot read");
    // What: bytes that are no `/proc/<pid>/stat` record, where the machine's table holds the twenty-second field the
    //  start is counted in.
    // Why: a record that cannot be understood is the start this run cannot read, which keeps every copy.
    fs::write(process.join("stat"), "not a record of a process\n")
        .expect("write a start record the walk cannot place");
}

/// What:
/// One process of that table that hides what it runs and whose start record this run can read,
/// started later than any copy a fixture makes.
/// Why:
/// This is the state a person meets on an ordinary machine:
/// a program hides its own records with `prctl(PR_SET_DUMPABLE, 0)`,
/// and the kernel keeps answering its `/proc/<pid>/stat`,
/// so the pass judges the copies such a process may hold by two times instead of keeping every copy of the store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProcessThatHidesWhatItRunsAndWhoseStartThisRunCanRead(table: string, pid: string): void { const process = join(table, pid); mkdirSync(process, { recursive: true }); writeFileSync(join(process, 'exe'), ''); writeFileSync(join(process, 'stat'), aStartRecordLaterThanAnyCopy()); }
/// ```
fn a_process_that_hides_what_it_runs_and_whose_start_this_run_can_read(
    table: &Path,
    pid: &str,
) {
    let process: PathBuf = table.join(pid);
    fs::create_dir_all(&process).expect("make the process's folder");
    // What: a plain file where the machine's table holds a link to the program the process runs.
    // Why: a read of it is refused with `EINVAL`, which is the arm the walk answers as "this process hides what it
    //  runs" for a refusal that is not the process's own absence.
    fs::write(process.join("exe"), "").expect("make a record the walk cannot read");
    // What: a `stat` record whose twenty-second field is a start later than every copy, which is the record the walk
    //  reads for a process it cannot describe.
    // Why: the arm this control is about is the one where that record can be read, and the comparison then keeps a
    //  copy unless the process certainly started a whole second before the copy was born.
    fs::write(process.join("stat"), a_start_record_later_than_any_copy())
        .expect("write the start record the walk reads");
}

/// What:
/// The field of a process's `stat` record that holds the moment it started,
/// counted from the field after the program's name in brackets.
/// Why:
/// The crate reads that record by counting from the last closing bracket
/// (`src/toolchain/archive_staging/the_owner_of_a_hidden_sibling.rs`):
/// `moment_in` reads the third field as the state
/// and the twenty-second as the nineteenth after the name,
/// and this control replaces that one field of a record the kernel wrote.
const THE_START_FIELD_AFTER_THE_NAME: usize = 19;

/// What:
/// The start this control writes into that field:
/// a number of clock ticks no machine reaches,
/// so no copy a fixture makes is born before the second it places.
/// Why:
/// A real hidden process keeps every copy made before it started,
/// and that is the arm this control reaches.
/// The figure is made up because it stands for no reading any machine gives a process;
/// it is later than the fixtures above whenever they are made,
/// which is the one thing no disposable fixture can stage for itself.
const A_START_LATER_THAN_ANY_COPY: u64 = u64::MAX / 4;

/// What:
/// A `/proc/<pid>/stat` record whose twenty-second field is `A_START_LATER_THAN_ANY_COPY`.
/// Why:
/// The record is a real one,
/// this process's own,
/// read from the kernel with one field replaced,
/// so the shape this crate's reader walks is the kernel's own and not a stand-in's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aStartRecordLaterThanAnyCopy(): string { const own = readFileSync('/proc/self/stat', 'utf8'); const closing = own.lastIndexOf(')'); const fields = own.slice(closing + 1).trim().split(/\s+/); fields[THE_START_FIELD_AFTER_THE_NAME] = String(A_START_LATER_THAN_ANY_COPY); return `${own.slice(0, closing + 1)} ${fields.join(' ')}\n`; }
/// ```
fn a_start_record_later_than_any_copy() -> String {
    let own: String =
        fs::read_to_string("/proc/self/stat").expect("read this process's own stat record");
    let closing: usize = own.rfind(')').expect("the program's name in brackets");
    let named: &str = &own[..closing + 1];
    let mut fields: Vec<String> = own[closing + 1..]
        .split_ascii_whitespace()
        .map(|field| return field.to_string())
        .collect();
    fields[THE_START_FIELD_AFTER_THE_NAME] = A_START_LATER_THAN_ANY_COPY.to_string();
    return format!("{named} {}\n", fields.join(" "));
}

/// What:
/// The words every line about a process this run could not read starts with.
/// Why:
/// A control reads that line out of a standard error stream that carries other notices as well,
/// one line per tool folder no lock names among them.
const THE_LINE_ABOUT_A_PROCESS_THIS_RUN_COULD_NOT_READ: &str = "chromapm: this run could not read ";

/// What:
/// The lines of `stderr` that are about a process this run could not read,
/// in the order they were written.
/// Why:
/// The command says other things on standard error in other states,
/// and a control about this line must not depend on whether another notice appears beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesAboutTheProcesses(stderr: string): string[] { return stderr.split('\n').filter((line) => line.startsWith(THE_LINE_ABOUT_A_PROCESS_THIS_RUN_COULD_NOT_READ)); }
/// ```
fn the_lines_about_the_processes_this_run_could_not_read(stderr: &str) -> Vec<String> {
    return stderr
        .lines()
        .filter(|line| return line.starts_with(THE_LINE_ABOUT_A_PROCESS_THIS_RUN_COULD_NOT_READ))
        .map(|line| return line.to_string())
        .collect();
}

#[test]
fn the_prune_names_the_tool_folders_no_known_lock_names_before_it_deletes() {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    // What: the machine-wide lock, which is the only lock a `--global` run reads, naming `uv` at the version
    //  installed and `conda:bubblewrap` at a version that is not installed.
    // Why: the two folders are named by a lock at the versions they hold or at another one,
    //  and the four below are named by no lock at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), THE_LOCK_OF_THE_REGION);
    // ```
    fs::create_dir_all(global_config(&fixture)).expect("make the machine-wide config folder");
    fs::write(
        global_config(&fixture).join(LOCK_FILE_NAME),
        THE_LOCK_OF_THE_REGION,
    )
    .expect("write the machine-wide lock");
    // The copy the lock names, in the folder it names: kept, and no line about the folder.
    let named: PathBuf = a_finished_archive_copy(&root, "uv", "0.13.10", "uv");
    // What: two finished names newer than `0.11.0`, in the folder the lock names at another version.
    // Why: a tool keeps its two newest finished versions, so the copy this run deletes is the one outside them,
    //  and the folder keeps holding a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['0.13.0', '0.14.0']) aFinishedArchiveCopy(root, 'conda-bubblewrap', newer, 'bwrap');
    // ```
    for newer in ["0.13.0", "0.14.0"] {
        a_finished_archive_copy(&root, "conda-bubblewrap", newer, "bwrap");
    }
    // A finished copy of a folder the lock names at another version: this version goes, and the folder earns no line.
    let older_of_a_named_folder: PathBuf =
        a_finished_archive_copy(&root, "conda-bubblewrap", "0.11.0", "bwrap");
    // What: two finished Go copies newer than `1.0.0`.
    // Why: the executables `go install` wrote are one finished copy's whole record, and a tool keeps its two newest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) writeProgram(join(root, 'goserve', newer, 'bin', 'goserve'));
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        write_program(&root.join("goserve").join(newer).join("bin").join("goserve"));
    }
    // A Go copy: the executables `go install` wrote and nothing else.
    let go: PathBuf = root.join("goserve").join("1.0.0");
    write_program(&go.join("bin").join("goserve"));
    // What: two finished builds from a Git source newer than `0.5.0`, each with the marker that records no digest.
    // Why: a tool keeps its two newest finished versions, and the Git route's finish is that marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['0.6.0', '0.7.0']) aFinishedArchiveCopy(root, 'github-example-b-tool', newer, 'github-example-b-tool');
    // ```
    for newer in ["0.6.0", "0.7.0"] {
        a_finished_archive_copy(
            &root,
            "github-example-b-tool",
            newer,
            "github-example-b-tool",
        );
    }
    // A build from a Git source: the program, then a marker that records no digest.
    let git: PathBuf = root.join("github-example-b-tool").join("0.5.0");
    write_program(&git.join("bin").join("github-example-b-tool"));
    fs::write(git.join(COMPLETE_MARKER), "github:example/b-tool 0.5.0\n")
        .expect("write the Git copy's completion marker");
    // A `cargo-binstall` copy: the program, and cargo's own record of the crate inside the version's folder.
    // What: two finished names newer than `10.5.0`, of the same crate.
    // Why: a third-party crate keeps its two newest finished versions, so the copy this run deletes is the one
    //  outside them, and the folder keeps holding a version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['1000.0.1', '1000.0.2']) {
    //   const dir = join(root, 'cargo', 'fd-find', newer);
    //   writeProgram(join(dir, 'bin', 'fd'));
    //   writeFileSync(join(dir, '.crates.toml'), `"fd-find ${newer} (registry+https://github.com/rust-lang/crates.io-index)" = ["fd"]\n`);
    // }
    // ```
    for newer in ["1000.0.1", "1000.0.2"] {
        let directory: PathBuf = root.join("cargo").join("fd-find").join(newer);
        write_program(&directory.join("bin").join("fd"));
        fs::write(
            directory.join(".crates.toml"),
            format!(
                "\"fd-find {newer} (registry+https://github.com/rust-lang/crates.io-index)\" = [\"fd\"]\n"
            ),
        )
        .expect("write cargo's record of a newer finished version");
    }
    let binstall: PathBuf = root.join("cargo").join("fd-find").join("10.5.0");
    write_program(&binstall.join("bin").join("fd"));
    fs::write(
        binstall.join(".crates.toml"),
        "\"fd-find 10.5.0 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"fd\"]\n",
    )
    .expect("write cargo's record");
    // What: two finished Android copies newer than `24.0`, in the same folder.
    // Why: a tool keeps its two newest finished versions, so the copy this run deletes from that folder is the one
    //  outside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['25.0', '26.0']) aFinishedArchiveCopy(root, 'android-sdk', newer, 'android');
    // ```
    for newer in ["25.0", "26.0"] {
        a_finished_archive_copy(&root, "android-sdk", newer, "android");
    }
    // An Android copy this run may not judge, beside finished ones in the same folder:
    // the unfinished one stays and the copy outside the two newest goes, and the folder is named once.
    let android_unfinished: PathBuf = root.join("android-sdk").join("23.0");
    write_program(
        &android_unfinished
            .join("cmdline-tools")
            .join("23.0")
            .join("bin")
            .join("android"),
    );
    let android_finished: PathBuf =
        a_finished_archive_copy(&root, "android-sdk", "24.0", "android");

    // What: the folders this run has to name, in the order the rule answers with them:
    //  the crate folders first, then the tool folders, each half in name order.
    // Why: the crate versions are deleted before the version directories are, so the lines follow the order the work
    //  happens in, and the order is part of what a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named_folders = [join(root, 'cargo', 'fd-find'), join(root, 'android-sdk'), join(root, 'github-example-b-tool'), join(root, 'goserve')];
    // ```
    let named_folders: Vec<PathBuf> = vec![
        root.join("cargo").join("fd-find"),
        root.join("android-sdk"),
        root.join("github-example-b-tool"),
        root.join("goserve"),
    ];
    // What: the deletions this run has to make, in the order the command prints them:
    //  the cargo versions first, then the version directories in name order.
    // Why: the copies are the ones no known lock names, and the set is the same one the run made before the line
    //  existed (the fixture of L-7 in the round's report).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deleted = [binstall, android_finished, older_of_a_named_folder, git, go];
    // ```
    let deleted: Vec<&PathBuf> = vec![
        &binstall,
        &android_finished,
        &older_of_a_named_folder,
        &git,
        &go,
    ];

    // What: this account's process table, as this control wrote it: one process of the account that shows nothing
    //  under this store, and no process that hides what it runs.
    // Why: the prune keeps every copy a process that hides what it runs may hold, and such a process comes and goes
    //  on a machine where many agents work, so a run against the machine's own table answers the machine's state and
    //  not this code's: on 2026-12-08 one whole run of this suite read five copies from a dry run and `nothing to
    //  delete` from the real run a moment later (tests/toolchain.rs:2421).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatShowsNothing(table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_shows_nothing(&table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);

    let dry_run = fixture.run_reading_the_table(
        &table,
        &[
            "store",
            "prune",
            "--global",
            "--dry-run",
            "--lockfile",
            lock_of_the_region(&fixture).to_str().expect("utf-8"),
        ],
    );
    assert_eq!(dry_run.status.code(), Some(0), "{}", text(&dry_run.stderr));
    let stdout = text(&dry_run.stdout);
    let mut would_delete: Vec<String> = Vec::new();
    for path in &deleted {
        would_delete.push(format!("would delete {}", path.display()));
    }
    assert_eq!(
        stdout,
        format!("{}\n", would_delete.join("\n")),
        "a dry run deletes the same copies it deleted before the line existed"
    );
    let lines = the_unnamed_folder_lines(&text(&dry_run.stderr));
    assert_eq!(
        lines.len(),
        named_folders.len(),
        "one line per folder: {lines:?}"
    );
    for (line, folder) in lines.iter().zip(named_folders.iter()) {
        assert!(
            line.starts_with(&format!("{THE_UNNAMED_FOLDER_LINE}{},", folder.display())),
            "the line names the folder: {line}"
        );
        assert!(
            line.ends_with("`--lockfile <the lock of that repository>` keeps it"),
            "the line names the flag that keeps a copy: {line}"
        );
    }
    assert!(
        !text(&dry_run.stderr).contains(&format!("{THE_UNNAMED_FOLDER_LINE}{},", named.display())),
        "the folder the lock names at the version it holds earns no line"
    );
    assert!(
        !text(&dry_run.stderr).contains(&format!(
            "{THE_UNNAMED_FOLDER_LINE}{},",
            older_of_a_named_folder
                .parent()
                .expect("a folder")
                .display()
        )),
        "a folder the lock names at another version earns no line, and a copy it does not name still goes"
    );
    assert!(named.is_dir(), "a dry run deletes nothing");
    assert!(android_unfinished.is_dir(), "a dry run deletes nothing");

    let real = fixture.run_reading_the_table(
        &table,
        &[
            "store",
            "prune",
            "--global",
            "--lockfile",
            lock_of_the_region(&fixture).to_str().expect("utf-8"),
        ],
    );
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    let real_stdout = text(&real.stdout);
    let mut deleted_lines: Vec<String> = Vec::new();
    for path in &deleted {
        deleted_lines.push(format!("deleted {}", path.display()));
    }
    assert_eq!(
        real_stdout,
        format!("{}\n", deleted_lines.join("\n")),
        "the real run deleted the same set of paths, and says so"
    );
    for path in &deleted {
        assert!(!path.exists(), "{} went", path.display());
    }
    assert!(named.is_dir(), "the copy the lock names stays");
    assert!(
        android_unfinished.is_dir(),
        "a copy whose finish does not show stays"
    );
    assert_eq!(
        the_unnamed_folder_lines(&text(&real.stderr)).len(),
        named_folders.len(),
        "a real run says the same lines, and says them before it deletes"
    );
}

/// The other state of the same rule,
/// which the table a control owns is the only place this machine can hold:
/// a process of the account hides what it runs and its start record cannot be read,
/// so the run keeps every copy it might hold and deletes nothing.
/// The line the run says about it names that second reason,
/// and the sentence on standard output stays the one a run that found nothing to delete prints,
/// which names four reasons and none of them is this one.
#[test]
fn the_prune_keeps_every_copy_when_a_process_that_hides_what_it_runs_has_no_start_this_run_can_read()
 {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    a_global_lock_naming_nothing(&fixture);
    // What: three finished copies in a folder no lock names, of which the oldest is the one this pass judges.
    // Why: a tool keeps its two newest finished versions, so the copy at `1.0.0` is the one a quiet table deletes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) aFinishedArchiveCopy(root, 'goserve', newer, 'goserve');
    // const go = aFinishedArchiveCopy(root, 'goserve', '1.0.0', 'goserve');
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        a_finished_archive_copy(&root, "goserve", newer, "goserve");
    }
    let go: PathBuf = a_finished_archive_copy(&root, "goserve", "1.0.0", "goserve");
    // What: a table holding one process that hides what it runs and whose start cannot be read.
    // Why: it is the state the arm that keeps every copy is written for, and no fixture of this machine's own table
    //  can pose it: the kernel keeps answering `stat` for a process that made itself non-dumpable, and a `hidepid`
    //  mount is this machine's to decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatHidesWhatItRunsAndWhoseStartCannotBeRead(table, THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_hides_what_it_runs_and_whose_start_cannot_be_read(
        &table,
        THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS,
    );

    let real = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    // What: the one line a run that deleted nothing prints, as this case holds it: the words up to the toolchain
    //  root, and nothing about a process of the account that may hold a copy.
    // Why: the reason the copies stay is the one thing a person reading that run needs, and this line does not say it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stdout).toStartWith(`nothing to delete under ${root}: `);
    // ```
    assert!(
        text(&real.stdout).starts_with(&format!("nothing to delete under {}: ", root.display())),
        "the run deletes nothing: {}",
        text(&real.stdout)
    );
    // What: the line this run says about the process it could not read, which names the second reason.
    // Why: the sentence on standard output names four reasons and none of them is this one,
    //  so this line is the only place a person learns why every copy of the store stayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLinesAboutTheProcesses(stderr)).toEqual([said]);
    // ```
    let said: String = format!(
        "chromapm: this run could not read 1 of this account's processes, so it cannot tell which copies under \
         {} they are using: for 1 of them this run could not tell when it started, so every copy such a process \
         might hold stays. A copy left unjudged is judged again by the next pass, which deletes it once no process \
         holds it and no other rule keeps it. A process that hides what it runs holds the copies it may be using \
         until it ends, or until it stops hiding what it runs; a start record this run cannot read comes from how \
         the process table is mounted, which this machine's owner decides.",
        root.display()
    );
    assert_eq!(
        the_lines_about_the_processes_this_run_could_not_read(&text(&real.stderr)),
        vec![said],
        "the run names the process whose start it could not read: {}",
        text(&real.stderr)
    );
    assert!(
        go.is_dir(),
        "every copy the hidden process may hold stays: {}",
        text(&real.stdout)
    );
    assert!(
        root.join("goserve").join("2.0.0").is_dir() && root.join("goserve").join("3.0.0").is_dir(),
        "the two newest copies stay as they did before this state"
    );
}

/// What:
/// A run that keeps a copy because a process of this account hides what it runs says,
/// on standard error,
/// how many such processes it could not read,
/// which reason each of them is,
/// and what a person can do about it,
/// while the report on standard output keeps the sentence a run that found nothing to delete prints.
/// Why:
/// A real run met this state on 2026-12-08 and named no process:
/// the copies stayed because a process of this account could not be read,
/// and the sentence on standard output lists four reasons and none of them is that one,
/// so a person was told something false about why nothing was deleted.
/// This is the arm a person meets on an ordinary machine,
/// where a program hides its own records with `prctl(PR_SET_DUMPABLE, 0)`
/// and the kernel keeps answering its start record;
/// the arm whose start record cannot be read is beside it.
#[test]
fn the_prune_says_how_many_processes_it_could_not_read_and_what_a_person_can_do() {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    // What: three finished copies in a folder no lock names, of which the oldest is the one this pass judges.
    // Why: a tool keeps its two newest finished versions, so the copy at `1.0.0` is the one a quiet table deletes,
    //  and a copy this run would otherwise delete is a copy the line's reason is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) aFinishedArchiveCopy(root, 'goserve', newer, 'goserve');
    // const go = aFinishedArchiveCopy(root, 'goserve', '1.0.0', 'goserve');
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        a_finished_archive_copy(&root, "goserve", newer, "goserve");
    }
    let go: PathBuf = a_finished_archive_copy(&root, "goserve", "1.0.0", "goserve");
    a_global_lock_naming_nothing(&fixture);
    // What: this account's process table, as this control wrote it: one process of the account that hides what it
    //  runs, whose start record this run can read and which is later than every copy above.
    // Why: it is the state the run of 2026-12-08 met, and the arm a person meets on an ordinary machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatHidesWhatItRunsAndWhoseStartThisRunCanRead(table, THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_hides_what_it_runs_and_whose_start_this_run_can_read(
        &table,
        THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS,
    );

    let real = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    // What: the one line this run says about the process it could not read, as this case holds it.
    // Why: the count, the reason and what a person can do are the three things the run of 2026-12-08 owed a reader,
    //  and the line is the whole of what a person gets to act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLinesAboutTheProcesses(stderr)).toEqual([said]);
    // ```
    let said: String = format!(
        "chromapm: this run could not read 1 of this account's processes, so it cannot tell which copies under \
         {} they are using: for 1 of them this run could tell when it started, and every copy born before or in the \
         whole second such a process started in stays. A copy left unjudged is judged again by the next pass, which \
         deletes it once no process holds it and no other rule keeps it. A process that hides what it runs holds the \
         copies it may be using until it ends, or until it stops hiding what it runs; a start record this run cannot \
         read comes from how the process table is mounted, which this machine's owner decides.",
        root.display()
    );
    assert_eq!(
        the_lines_about_the_processes_this_run_could_not_read(&text(&real.stderr)),
        vec![said],
        "the run says how many processes it could not read, why, and what a person can do: {}",
        text(&real.stderr)
    );
    // What: the report on standard output, which this round leaves exactly as it was.
    // Why: a person parses those lines, and the reason the copies stayed is a notice about this run and not a result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stdout).toStartWith(`nothing to delete under ${root}: `);
    // ```
    assert!(
        text(&real.stdout).starts_with(&format!("nothing to delete under {}: ", root.display())),
        "the report keeps the sentence a run that found nothing to delete prints: {}",
        text(&real.stdout)
    );
    assert!(
        go.is_dir(),
        "every copy the hidden process may hold stays: {}",
        text(&real.stdout)
    );
}

/// What:
/// A run whose table holds both reasons at once,
/// one process whose start it could tell and one whose start it could not,
/// says both numbers and both reasons in one line.
/// Why:
/// The two reasons reach the pass in the same answer and keep different copies,
/// so a line that named one of them would tell a person half of why the store stayed as it is,
/// and a line per process would fill the stream on a machine where many processes hide what they run.
#[test]
fn the_prune_names_both_reasons_when_its_table_holds_each_of_them() {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    // What: three finished copies in a folder no lock names, of which the oldest is the one this pass judges.
    // Why: the copies stay for the two processes below, which is the state whose line is this case's subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) aFinishedArchiveCopy(root, 'goserve', newer, 'goserve');
    // const go = aFinishedArchiveCopy(root, 'goserve', '1.0.0', 'goserve');
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        a_finished_archive_copy(&root, "goserve", newer, "goserve");
    }
    let go: PathBuf = a_finished_archive_copy(&root, "goserve", "1.0.0", "goserve");
    a_global_lock_naming_nothing(&fixture);
    // What: one process of the account that hides what it runs with a start this run can read, and one that hides
    //  what it runs with no start this run can read.
    // Why: the two arms of the answer are what the line splits the count by, and one table holding each is the only
    //  state in which both of them are counted at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatHidesWhatItRunsAndWhoseStartThisRunCanRead(table, THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS);
    // aProcessThatHidesWhatItRunsAndWhoseStartCannotBeRead(table, THE_PID_OF_A_SECOND_PROCESS_THAT_HIDES_WHAT_IT_RUNS);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_hides_what_it_runs_and_whose_start_this_run_can_read(
        &table,
        THE_PID_OF_A_PROCESS_THAT_HIDES_WHAT_IT_RUNS,
    );
    a_process_that_hides_what_it_runs_and_whose_start_cannot_be_read(
        &table,
        THE_PID_OF_A_SECOND_PROCESS_THAT_HIDES_WHAT_IT_RUNS,
    );

    let real = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    assert_eq!(real.status.code(), Some(0), "{}", text(&real.stderr));
    // What: the one line this run says, which names the two processes and both of the reasons it could not read them.
    // Why: the count and each reason are the whole of what a person can act on, and one line is what a machine with
    //  many such processes can carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLinesAboutTheProcesses(stderr)).toEqual([said]);
    // ```
    let said: String = format!(
        "chromapm: this run could not read 2 of this account's processes, so it cannot tell which copies under \
         {} they are using: for 1 of them this run could tell when it started, and every copy born before or in the \
         whole second such a process started in stays; for 1 of them this run could not tell when it started, so every \
         copy such a process might hold stays. A copy left unjudged is judged again by the next pass, which deletes it \
         once no process holds it and no other rule keeps it. A process that hides what it runs holds the copies it \
         may be using until it ends, or until it stops hiding what it runs; a start record this run cannot read comes \
         from how the process table is mounted, which this machine's owner decides.",
        root.display()
    );
    assert_eq!(
        the_lines_about_the_processes_this_run_could_not_read(&text(&real.stderr)),
        vec![said],
        "one line names both processes and both reasons: {}",
        text(&real.stderr)
    );
    assert!(
        text(&real.stdout).starts_with(&format!("nothing to delete under {}: ", root.display())),
        "the report keeps the sentence a run that found nothing to delete prints: {}",
        text(&real.stdout)
    );
    assert!(
        go.is_dir(),
        "every copy either process may hold stays: {}",
        text(&real.stdout)
    );
}

#[test]
fn the_prune_says_nothing_about_tool_folders_when_every_one_is_named() {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    // What: a folder the machine-wide lock names at the only version installed in it.
    // Why: every folder under this root is named, which is the state no line is owed for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aFinishedArchiveCopy(root, 'uv', '0.13.10', 'uv');
    // ```
    let named: PathBuf = a_finished_archive_copy(&root, "uv", "0.13.10", "uv");
    a_global_lock_naming_the_uv_copy(&fixture);
    let dry_run = fixture.run(&["store", "prune", "--global", "--dry-run"]);
    assert_eq!(dry_run.status.code(), Some(0), "{}", text(&dry_run.stderr));
    assert!(
        the_unnamed_folder_lines(&text(&dry_run.stderr)).is_empty(),
        "no folder is unnamed, so no line: {}",
        text(&dry_run.stderr)
    );
    assert!(
        text(&dry_run.stdout).starts_with("nothing to delete under "),
        "{}",
        text(&dry_run.stdout)
    );
    assert!(named.is_dir(), "a dry run deletes nothing");
}

#[test]
fn the_prune_says_the_lines_before_it_deletes_so_a_run_that_cannot_delete_still_says_them() {
    let fixture = Fixture::new();
    let root = global_toolchain_root(&fixture);
    // What: three finished copies in a folder no lock names, of which the oldest is the one this pass judges,
    //  and the folder made one this account may not write in.
    // Why: the first deletion is the rename that takes the copy aside, and in a folder without the write bit it fails,
    //  so this run refuses before it deletes anything; a line said only after the deletions never reaches a reader of
    //  that run, and the line is the one thing a person needs before deciding to let the copy go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['2.0.0', '3.0.0']) aFinishedArchiveCopy(root, 'goserve', newer, 'goserve');
    // const go = aFinishedArchiveCopy(root, 'goserve', '1.0.0', 'goserve');
    // chmodSync(join(root, 'goserve'), 0o555);
    // ```
    for newer in ["2.0.0", "3.0.0"] {
        a_finished_archive_copy(&root, "goserve", newer, "goserve");
    }
    let go: PathBuf = a_finished_archive_copy(&root, "goserve", "1.0.0", "goserve");
    let folder: PathBuf = root.join("goserve");
    let writable = fs::metadata(&folder)
        .expect("the folder's metadata")
        .permissions();
    let mut read_only = writable.clone();
    std::os::unix::fs::PermissionsExt::set_mode(&mut read_only, 0o555);
    fs::set_permissions(&folder, read_only)
        .expect("make the folder one this account may not write in");
    a_global_lock_naming_nothing(&fixture);
    // What: this account's process table, as this control wrote it: one process of the account that shows nothing
    //  under this store.
    // Why: this case is about a removal that cannot be finished, and a run that keeps every copy instead never reaches
    //  the removal at all, so a process of the machine that hides what it runs would answer this control's question
    //  for it (tests/toolchain.rs, the control of the unnamed tool folders).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aProcessTableTheControlOwns(fixture);
    // aProcessThatShowsNothing(table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    // ```
    let table: PathBuf = a_process_table_the_control_owns(&fixture);
    a_process_that_shows_nothing(&table, THE_PID_OF_A_PROCESS_THAT_SHOWS_NOTHING);
    let output = fixture.run_reading_the_table(&table, &["store", "prune", "--global"]);
    // What: the mode put back, so the fixture's own removal can clean up after the test.
    // Why: a folder without the write bit cannot be emptied when the fixture drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(folder, 0o755);
    // ```
    fs::set_permissions(&folder, writable).expect("let the fixture clean up");

    assert_eq!(
        output.status.code(),
        Some(1),
        "a removal that cannot be finished refuses the run: {}",
        text(&output.stderr)
    );
    let stderr = text(&output.stderr);
    let lines = the_unnamed_folder_lines(&stderr);
    assert_eq!(
        lines.len(),
        1,
        "the folder is named before the deletion: {stderr}"
    );
    assert!(
        lines[0].starts_with(&format!("{THE_UNNAMED_FOLDER_LINE}{},", folder.display())),
        "the line names the folder it could not empty: {stderr}"
    );
    assert!(
        stderr.contains("nothing was deleted"),
        "the refusal says the copy is still there: {stderr}"
    );
    assert!(
        go.is_dir(),
        "the copy a run could not delete is still there"
    );
}

/// The machine-wide lock of the region's first case,
/// written where a `--global` run reads it,
/// and handed back as the file the run names with `--lockfile` beside its own.
/// Why:
/// The scope's own lock has to be there for the verb to run at all,
/// and naming the same file with `--lockfile` keeps the case from depending on which of the two reads answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockOfTheRegion(fixture: Fixture): string { const path = join(globalConfig(fixture), LOCK_FILE_NAME); writeFileSync(path, THE_LOCK_OF_THE_REGION); return path; }
/// ```
fn lock_of_the_region(fixture: &Fixture) -> PathBuf {
    let path: PathBuf = global_config(fixture).join(LOCK_FILE_NAME);
    fs::write(&path, THE_LOCK_OF_THE_REGION).expect("write the machine-wide lock");
    return path;
}

/// The machine-wide lock naming the one copy a case installed at `uv` 0.13.10.
/// Why:
/// A run whose every folder is named is the state no line is owed for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aGlobalLockNamingTheUvCopy(fixture: Fixture): void { writeFileSync(join(globalConfig(fixture), LOCK_FILE_NAME), JSON.stringify({ tools: { uv: {...} } })); }
/// ```
fn a_global_lock_naming_the_uv_copy(fixture: &Fixture) {
    let folder: PathBuf = global_config(fixture);
    fs::create_dir_all(&folder).expect("make the machine-wide config folder");
    fs::write(
        folder.join(LOCK_FILE_NAME),
        r#"{"schemaVersion":1,"tools":{"uv":{"request":"github:astral-sh/uv@0.13.10","version":"0.13.10","route":"archive","bins":["uv"],"env":{},"options":{},"artifacts":{}}}}"#,
    )
    .expect("write the machine-wide lock");
}

//endregion

//region A build from a Git source (issue 6682)

/// The plan of the case:
/// one tool,
/// built from a Git source at a pinned revision.
const GIT_PLAN: &str = r#"{
  // One tool, built from a Git source: the case of issue 6682.
  "schemaVersion": 1,
  "tools": {
    "cargo:below": {
      "request": "git:https://example.invalid/below@4f2a9c1d2b", "route": "cargo-git", "packageId": "below", "bins": ["below"],
    },
  },
}
"#;

/// What:
/// A stand-in for `cargo`:
/// it records every call,
/// refuses the build until `CASE_BUILD_WORKS` exists,
/// and then writes what a finished `cargo install --root` writes.
/// Why:
/// The case has to show the issue's sequence without a real repository or a real build,
/// and the refusal is the one a `git fetch` that a policy blocks prints.
/// The stand-in says so where it is defined:
/// the failure text is the shape issue 6682 quotes for its own run,
/// not a capture of a program this test starts.
const STANDIN_CARGO: &str = "#!/bin/sh
set -u
root=
previous=
for argument in \"$@\"; do
  if [ \"$previous\" = \"--root\" ]; then
    root=$argument
  fi
  previous=$argument
done
printf '%s\\n' \"$*\" >> \"$CASE_LOG\"
if [ ! -e \"$CASE_BUILD_WORKS\" ]; then
  printf 'error: failed to fetch into: %s\\n' \"$CASE_GIT_DIR\" >&2
  exit 101
fi
mkdir --parents \"$root/bin\"
printf '#!/bin/sh\\n' > \"$root/bin/below\"
chmod +x \"$root/bin/below\"
exit 0
";

/// What:
/// Writes `content` as a program at `path`,
/// with its execute bits set.
/// Why:
/// A script is started through its interpreter,
/// so writing it with `fs::write` and then starting it has no window in
/// which the kernel refuses it as busy,
/// which is the rule `fixture_programs` keeps for compiled programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(path: string, content: string): void;
/// ```
fn write_script(
    path: &Path,
    content: &str,
) {
    fs::create_dir_all(path.parent().expect("a parent directory"))
        .expect("make the program's folder");
    fs::write(path, content).expect("write the program");
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`.
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .expect("the program's metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("set the program's execute bits");
    }
}

/// What:
/// Every line the stand-in `cargo` recorded,
/// in order.
/// Why:
/// The case's point is which builds were started:
/// the second install has to start the one the first one did not finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoCalls(log: string): string[];
/// ```
fn cargo_calls(log: &Path) -> Vec<String> {
    return match fs::read_to_string(log) {
        Ok(text) => text.lines().map(str::to_string).collect(),
        Err(_) => Vec::new(),
    };
}

/// The toolchain root of the worktree the fixture runs in.
fn worktree_toolchain_root(fixture: &Fixture) -> PathBuf {
    let home: PathBuf = fixture.directory.path().join("home");
    let env =
        chromapm::toolchain::scope::EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = chromapm::toolchain::scope::repo_scope(&fixture.work(), &env)
        .expect("the worktree is a scope");
    return scope.toolchain_root;
}

#[test]
fn a_failed_build_from_a_git_source_is_not_installed_and_the_next_install_builds_it() {
    let fixture = Fixture::new();
    fixture.use_plan(GIT_PLAN);
    let programs: PathBuf = fixture.directory.path().join("standins");
    write_script(&programs.join("cargo"), STANDIN_CARGO);
    let log: PathBuf = fixture.directory.path().join("cargo-calls.log");
    let works: PathBuf = fixture.directory.path().join("the-build-works");
    let environment: [(&str, &str); 3] = [
        ("CASE_LOG", log.to_str().expect("utf-8")),
        ("CASE_BUILD_WORKS", works.to_str().expect("utf-8")),
        (
            "CASE_GIT_DIR",
            "/nonexistent/.cargo/git/db/below-0123456789abcdef",
        ),
    ];
    let version_dir: PathBuf = chromapm::toolchain::layout::tool_install_dir(
        &worktree_toolchain_root(&fixture),
        "cargo:below",
        "4f2a9c1d2b",
    )
    .expect("a plain directory name");

    let locked = fixture.run(&["install", "--lockfile-only"]);
    assert_eq!(locked.status.code(), Some(0), "{}", text(&locked.stderr));

    let failed = fixture.run_with_programs(&programs, &environment, &["install"]);
    let stdout = text(&failed.stdout);
    assert_eq!(failed.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("0 installed, 0 unchanged, 1 failed"),
        "the failed build is counted as not installed: {stdout}"
    );
    assert!(
        stdout.contains("cargo:below counts as not installed"),
        "the report says the tool is not installed and names the program the plan asks for: {stdout}"
    );
    assert!(
        !version_dir.exists(),
        "a failed build leaves nothing at the version's name: {stdout}"
    );

    let drifted = fixture.run(&["list"]);
    assert_eq!(drifted.status.code(), Some(1), "{}", text(&drifted.stdout));
    assert!(
        text(&drifted.stdout).contains("drift   cargo:below"),
        "{}",
        text(&drifted.stdout)
    );

    fs::write(&works, "the fetch works now").expect("let the stand-in build");
    let installed = fixture.run_with_programs(&programs, &environment, &["install"]);
    let second = text(&installed.stdout);
    assert_eq!(installed.status.code(), Some(0), "{second}");
    assert!(
        second.contains("1 installed"),
        "the second install starts the build the first one did not finish: {second}"
    );
    assert!(
        version_dir.join("bin").join("below").is_file(),
        "the finished build is given the version's name"
    );
    assert!(
        version_dir.join(COMPLETE_MARKER).is_file(),
        "a finished build carries the completion marker"
    );

    let in_sync = fixture.run(&["list"]);
    assert_eq!(in_sync.status.code(), Some(0), "{}", text(&in_sync.stdout));
    assert!(
        text(&in_sync.stdout).contains("ok      cargo:below"),
        "{}",
        text(&in_sync.stdout)
    );
    let calls = cargo_calls(&log);
    assert_eq!(
        calls.len(),
        2,
        "one build for each install that ran it: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .all(|line| return line.starts_with("install --git")),
        "{calls:?}"
    );
}

/// What:
/// The copy a package step that failed after `adb` landed leaves,
/// planted in the worktree scope's toolchain root:
/// the command-line tools,
/// every program the row declares,
/// and no marker.
/// Why:
/// `sdkmanager` is a program of the tools themselves and `adb` comes from `platform-tools`,
/// which is the last package `ANDROID_PLAN` names,
/// so a step that failed after it landed leaves both;
/// the packages that landed carry no record of themselves,
/// which is what the SDK writes at the end of each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCopyAFailedPackageStepLeft(fixture: Fixture): string {
///   const dir = join(worktreeToolchainRoot(fixture), 'android-sdk', '23.0');
///   for (const name of ['android', 'sdkmanager', 'avdmanager']) writeProgram(join(dir, 'cmdline-tools', '23.0', 'bin', name));
///   for (const name of ['adb', 'fastboot']) writeProgram(join(dir, 'platform-tools', name));
///   return dir;
/// }
/// ```
fn a_copy_a_failed_package_step_left(fixture: &Fixture) -> PathBuf {
    let version_dir: PathBuf = worktree_toolchain_root(fixture)
        .join("android-sdk")
        .join("23.0");
    for name in ["android", "sdkmanager", "avdmanager"] {
        write_program(
            &version_dir
                .join("cmdline-tools")
                .join("23.0")
                .join("bin")
                .join(name),
        );
    }
    for name in ["adb", "fastboot"] {
        write_program(&version_dir.join("platform-tools").join(name));
    }
    return version_dir;
}

/// What:
/// The plan and lock of the Android case,
/// written into the fixture's worktree.
/// Why:
/// Both cases below read the same lock,
/// and the lock is written without its digest and signed by the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAndroidCase(fixture: Fixture): void { fixture.usePlan(ANDROID_PLAN); writeFileSync(join(work, LOCK_FILE_NAME), ANDROID_LOCK); fixture.signLock(work); }
/// ```
fn the_android_case(fixture: &Fixture) {
    fixture.use_plan(ANDROID_PLAN);
    fs::write(fixture.work().join(LOCK_FILE_NAME), ANDROID_LOCK)
        .expect("write the lock the plan projects to");
    fixture.sign_lock(&fixture.work());
}

/// What:
/// The copy a package step that failed after `adb` landed leaves reads as drift to `list`,
/// with the real binary.
/// Why:
/// The unit controls prove the observer;
/// this one proves the line a person reads,
/// and it is the state the earlier round said `list` printed `ok` for.
#[test]
fn the_copy_a_failed_package_step_left_reads_as_drift_to_list() {
    let fixture = Fixture::new();
    the_android_case(&fixture);
    let version_dir: PathBuf = a_copy_a_failed_package_step_left(&fixture);

    let drift = fixture.run(&["list"]);

    assert_eq!(drift.status.code(), Some(1), "{}", text(&drift.stdout));
    let reported = text(&drift.stdout);
    assert!(
        reported.contains("drift   android-sdk  locked=23.0  observed=(absent)"),
        "every declared program is there and no package the plan names carries the SDK's record, so the copy is not \
         an install: {reported}"
    );
    assert!(
        !version_dir.join(COMPLETE_MARKER).exists(),
        "the copy a failed step leaves carries no marker"
    );
}

/// What:
/// The install that follows that copy does not count it as unchanged,
/// with the real binary.
/// Why:
/// The unit control proves the sync starts the package step again;
/// this one proves the summary a person reads,
/// which said `0 installed, 1 unchanged, 0 failed` and exited 0 before this change.
/// The install cannot finish here:
/// the archive the lock names is on a host nothing may reach from a test,
/// so the run ends at the download and says so.
/// That failure is the fixture's and not the step's,
/// and the unit control is what shows the step itself re-running.
#[test]
fn the_install_over_that_copy_does_not_count_it_unchanged() {
    let fixture = Fixture::new();
    the_android_case(&fixture);
    a_copy_a_failed_package_step_left(&fixture);

    let attempted = fixture.run(&["install"]);

    let summary = text(&attempted.stdout);
    assert!(
        summary.contains("0 unchanged"),
        "the copy no package record vouches for is not an unchanged install: {summary}"
    );
    assert_eq!(
        attempted.status.code(),
        Some(1),
        "the run ends with a failure rather than reporting a broken SDK as healthy: {summary}{}",
        text(&attempted.stderr)
    );
}

//endregion

//region `update <tool id>@<version>`: the request, the lock's row, and the refusals

/// What:
/// The plan these controls rewrite:
/// a comment above the file,
/// a comment beside the row whose request moves,
/// an order that no alphabetical sort would give,
/// and trailing commas.
/// Why:
/// The command writes one entry's request and keeps every other byte,
/// so the plan under it has to hold every byte a person would miss:
/// a plan written as one dense line would pass a write that reformatted the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REWRITE_PLAN = `// The plan of this fixture ...`;
/// ```
const REWRITE_PLAN: &str = r#"// The plan of this fixture: people write these comments.
{
  "schemaVersion": 1,
  "tools": {
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
    // fd finds files; the version below is the one this tree runs.
    "cargo:fd-find": {
      "request": "cargo:fd-find@latest",
      "route": "cargo-binstall",
      "packageId": "fd-find",
      "bins": ["fd"],
    },
    // Nothing follows this note; it is here to be kept.
  },
}
"#;

/// What:
/// A fixture whose plan is `REWRITE_PLAN` and whose lock is `OLD_LOCK` signed by this crate.
/// Why:
/// `OLD_LOCK` names exactly the two requests `REWRITE_PLAN` holds,
/// so the plan and the lock agree and a named update has nothing to refuse;
/// the lock is signed with this crate's own `render_lock` because `update` refuses a lock it did not write.
/// No version is looked up:
/// an exact version resolves to itself,
/// and the row nothing selects is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteFixture(): Fixture {
///   const fixture = Fixture.new();
///   fixture.usePlan(REWRITE_PLAN);
///   writeFileSync(join(fixture.work(), LOCK_FILE_NAME), OLD_LOCK);
///   fixture.signLock(fixture.work());
///   return fixture;
/// }
/// ```
fn rewrite_fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.use_plan(REWRITE_PLAN);
    fs::write(fixture.work().join(LOCK_FILE_NAME), OLD_LOCK).expect("write the plan's own lock");
    fixture.sign_lock(&fixture.work());
    return fixture;
}

#[test]
fn update_with_a_version_rewrites_one_request_and_keeps_every_other_byte() {
    let fixture = rewrite_fixture();
    let before: String = fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");
    let lock_before: String =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read");

    let updated = fixture.run(&["update", "cargo:fd-find@12.0.0"]);

    assert_eq!(
        updated.status.code(),
        Some(0),
        "{}{}",
        text(&updated.stdout),
        text(&updated.stderr)
    );
    let after: String = fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");
    assert_eq!(
        after,
        before.replace("cargo:fd-find@latest", "cargo:fd-find@12.0.0"),
        "the plan is the person's file but for the one request"
    );
    let lock: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
    )
    .expect("the lock is JSON");
    assert_eq!(lock["tools"]["cargo:fd-find"]["version"], "12.0.0");
    assert_eq!(
        lock["tools"]["cargo:fd-find"]["request"],
        "cargo:fd-find@12.0.0"
    );
    assert_eq!(
        lock["tools"]["bin"]["version"], "0.29.4",
        "the row nothing named keeps its version"
    );
    assert_ne!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        lock_before,
        "the lock's row moved with the request"
    );
    assert!(
        text(&updated.stdout).contains("wrote chromapm.plan.jsonc and chromapm.lock.json"),
        "the report says which two files moved: {}",
        text(&updated.stdout)
    );
}

#[test]
fn update_with_a_version_refuses_a_tool_the_plan_does_not_hold() {
    let fixture = rewrite_fixture();
    let before: String = fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");
    let lock_before: String =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read");

    let refused = fixture.run(&["update", "cargo:nope@1.0.0"]);

    assert_eq!(
        refused.status.code(),
        Some(USAGE_EXIT_CODE),
        "a name the plan does not hold is a command-line mistake: {}",
        text(&refused.stderr)
    );
    let said = text(&refused.stderr);
    assert!(
        said.contains("update names no tool of the plan: cargo:nope"),
        "the refusal names the tool: {said}"
    );
    assert!(
        said.contains("cargo:fd-find"),
        "the refusal lists the plan's ids: {said}"
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read"),
        before,
        "nothing was written"
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        lock_before,
        "nothing was written"
    );
}

#[test]
fn update_with_a_version_refuses_a_range_holding_a_space() {
    let fixture = rewrite_fixture();
    let before: String = fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");

    let refused = fixture.run(&["update", "cargo:fd-find@12.0.0 beta"]);

    assert_eq!(refused.status.code(), Some(USAGE_EXIT_CODE));
    assert!(
        text(&refused.stderr).contains("holds a space in its version"),
        "{}",
        text(&refused.stderr)
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read"),
        before,
        "nothing was written"
    );
}

#[test]
fn a_second_update_with_the_same_version_writes_nothing() {
    let fixture = rewrite_fixture();
    let first = fixture.run(&["update", "cargo:fd-find@12.0.0"]);
    assert_eq!(first.status.code(), Some(0), "{}", text(&first.stderr));
    let plan_after_first: String =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");
    let lock_after_first: String =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read");

    let again = fixture.run(&["update", "cargo:fd-find@12.0.0"]);

    assert_eq!(again.status.code(), Some(0), "{}", text(&again.stderr));
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read"),
        plan_after_first,
        "the second run at the same version writes no byte of the plan"
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        lock_after_first,
        "nor of the lock"
    );
    assert!(
        text(&again.stdout).contains("is already current"),
        "{}",
        text(&again.stdout)
    );
}

#[test]
fn update_with_a_version_in_the_machine_wide_scope_rewrites_the_machines_plan() {
    let fixture = rewrite_fixture();
    let machine: PathBuf = global_config(&fixture);
    fs::create_dir_all(&machine).expect("make the machine's config directory");
    fs::write(machine.join(PLAN_FILE_NAME), REWRITE_PLAN).expect("write the machine's plan");
    fs::write(machine.join(LOCK_FILE_NAME), OLD_LOCK).expect("write the machine's lock");
    fixture.sign_lock(&machine);
    let tree_before: String =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");

    let updated = fixture.run(&["update", "--global", "cargo:fd-find@12.0.0"]);

    assert_eq!(
        updated.status.code(),
        Some(0),
        "{}{}",
        text(&updated.stdout),
        text(&updated.stderr)
    );
    assert_eq!(
        fs::read_to_string(machine.join(PLAN_FILE_NAME)).expect("read"),
        REWRITE_PLAN.replace("cargo:fd-find@latest", "cargo:fd-find@12.0.0"),
        "the machine's plan carries the new request"
    );
    let machine_lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(machine.join(LOCK_FILE_NAME)).expect("read"))
            .expect("the machine's lock is JSON");
    assert_eq!(machine_lock["tools"]["cargo:fd-find"]["version"], "12.0.0");
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read"),
        tree_before,
        "the checkout's plan is not the machine's"
    );
}

#[test]
fn outdated_with_a_version_reports_and_writes_nothing() {
    let fixture = rewrite_fixture();
    let plan_before: String =
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read");
    let lock_before: String =
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read");

    let reported = fixture.run(&["outdated", "cargo:fd-find@12.0.0"]);

    assert_eq!(
        reported.status.code(),
        Some(1),
        "outdated exits 1 when the row would move: {}",
        text(&reported.stdout)
    );
    assert!(
        text(&reported.stdout).contains("would move"),
        "{}",
        text(&reported.stdout)
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(PLAN_FILE_NAME)).expect("read"),
        plan_before,
        "outdated writes nothing"
    );
    assert_eq!(
        fs::read_to_string(fixture.work().join(LOCK_FILE_NAME)).expect("read"),
        lock_before,
        "outdated writes nothing"
    );
}

//endregion

/// What:
/// The plan of the exposure collision controls:
/// two archive rows with one inert executable each,
/// already installed at the version the lock pins.
/// Why:
/// Issue 7181:
/// a rebuild with two valid executable exposures must link the next row after a directory at the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EXPOSURE_COLLISION_PLAN = `{ "schemaVersion": 1, "tools": { "first": {...}, "second": {...} } }`;
/// ```
const THE_EXPOSURE_COLLISION_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "first": { "request": "github:example/first@1.0.0", "route": "archive", "bins": ["first"] },
    "second": { "request": "github:example/second@1.0.0", "route": "archive", "bins": ["second"] },
  },
}
"#;

/// What:
/// The lock the exposure collision plan projects to,
/// before the fixture signs it.
/// Why:
/// Both rows are at their locked versions,
/// so the install starts no installer and reaches the exposure rebuild with its inert executables on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EXPOSURE_COLLISION_LOCK = `{ "schemaVersion": 1, "generatedFrom": "chromapm.plan.jsonc", "tools": { ... } }`;
/// ```
const THE_EXPOSURE_COLLISION_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {
    "first": {
      "request": "github:example/first@1.0.0", "version": "1.0.0", "route": "archive", "bins": ["first"],
      "env": {}, "options": {}, "artifacts": {}
    },
    "second": {
      "request": "github:example/second@1.0.0", "version": "1.0.0", "route": "archive", "bins": ["second"],
      "env": {}, "options": {}, "artifacts": {}
    }
  }
}
"#;

/// What:
/// A disposable checkout with the two exposure collision rows installed as inert programs.
/// Why:
/// The real binary reads the plan and lock,
/// finds both programs at their locked versions,
/// and rebuilds the exposure farm without downloading or starting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anInstalledExposureCollisionFixture(): [Fixture, Scope]
/// ```
fn an_installed_exposure_collision_fixture() -> (Fixture, chromapm::toolchain::scope::Scope) {
    let fixture: Fixture = Fixture::new();
    fixture.use_plan(THE_EXPOSURE_COLLISION_PLAN);
    fs::write(
        fixture.work().join(LOCK_FILE_NAME),
        THE_EXPOSURE_COLLISION_LOCK,
    )
    .expect("write the exposure collision lock");
    fixture.sign_lock(&fixture.work());
    let home: PathBuf = fixture.directory.path().join("home");
    let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = repo_scope(&fixture.work(), &env).expect("the fixture's repository scope");
    for (id, name) in [("first", "first"), ("second", "second")] {
        let version_dir: PathBuf = scope.toolchain_root.join(id).join("1.0.0");
        write_program(&version_dir.join("bin").join(name));
        fs::write(
            version_dir.join(COMPLETE_MARKER),
            format!("{id} 1.0.0 sha256:{}\n", "0".repeat(64)),
        )
        .expect("write the completion marker of the inert install");
    }
    return (fixture, scope);
}

/// What:
/// A real binary install with a directory at the first row's exposure name still links the second row.
/// Why:
/// Issue 7181:
/// a directory at the first destination stopped the whole rebuild,
/// so the second valid executable exposure was never linked;
/// the collision must stay a directory and the run must still fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a directory at the first exposure link keeps the next row linked', () => { ... });
/// ```
#[test]
fn a_directory_at_the_first_exposure_link_keeps_the_next_row_linked() {
    let (fixture, scope) = an_installed_exposure_collision_fixture();
    let first_link: PathBuf = scope.exposure_dir.join("first");
    fs::create_dir_all(&first_link).expect("plant a directory at the first destination");
    let foreign_file: PathBuf = first_link.join("a-persons-file");
    fs::write(&foreign_file, "keep this\n").expect("put a foreign file in the collision directory");

    let output = fixture.run(&["install", "--frozen-lockfile"]);
    let stdout: String = text(&output.stdout);
    let stderr: String = text(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "the run still fails for the collision: {stdout}{stderr}"
    );
    assert!(
        first_link.is_dir() && !first_link.is_symlink(),
        "the collision directory stays and no link replaces it: {stdout}{stderr}"
    );
    assert_eq!(
        fs::read_to_string(&foreign_file).expect("the foreign file stays"),
        "keep this\n",
        "nothing inside the collision directory is touched"
    );
    let second_link: PathBuf = scope.exposure_dir.join("second");
    assert_eq!(
        fs::read_link(&second_link).expect("the next row's link is made"),
        scope
            .toolchain_root
            .join("second")
            .join("1.0.0")
            .join("bin")
            .join("second"),
        "the second row's valid executable is linked: {stdout}{stderr}"
    );
    let first_program: PathBuf = scope
        .toolchain_root
        .join("first")
        .join("1.0.0")
        .join("bin")
        .join("first");
    assert!(
        stdout.contains(&format!(
            "the exposure link `first` for tool `first` was not made at {} pointing at {}: ",
            first_link.display(),
            first_program.display()
        )),
        "the report names the bin, tool, destination and target: {stdout}{stderr}"
    );
    assert!(
        stdout.contains("Is a directory"),
        "the report carries the kernel's reason: {stdout}{stderr}"
    );
}

/// What:
/// A real binary install with a directory at its only exposure name still fails and keeps the directory.
/// Why:
/// The control of the collision mend:
/// continuing the other links must neither remove the foreign directory nor report the run as successful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a directory at the only exposure name still fails and stays a directory', () => { ... });
/// ```
#[test]
fn a_directory_at_the_only_exposure_name_still_fails_and_stays_a_directory() {
    let (fixture, scope) = an_installed_exposure_collision_fixture();
    fixture.use_plan(
        r#"{
  "schemaVersion": 1,
  "tools": {
    "first": { "request": "github:example/first@1.0.0", "route": "archive", "bins": ["first"] },
  },
}
"#,
    );
    fs::write(
        fixture.work().join(LOCK_FILE_NAME),
        r#"{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {
    "first": {
      "request": "github:example/first@1.0.0", "version": "1.0.0", "route": "archive", "bins": ["first"],
      "env": {}, "options": {}, "artifacts": {}
    }
  }
}
"#,
    )
    .expect("write the single-row lock");
    fixture.sign_lock(&fixture.work());
    let first_link: PathBuf = scope.exposure_dir.join("first");
    fs::create_dir_all(&first_link).expect("plant a directory at the only destination");
    let foreign_file: PathBuf = first_link.join("a-persons-file");
    fs::write(&foreign_file, "keep this\n").expect("put a foreign file in the collision directory");

    let output = fixture.run(&["install", "--frozen-lockfile"]);
    let stdout: String = text(&output.stdout);
    let stderr: String = text(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "the run still fails for the collision: {stdout}{stderr}"
    );
    assert!(
        first_link.is_dir() && !first_link.is_symlink(),
        "the collision directory stays: {stdout}{stderr}"
    );
    assert_eq!(
        fs::read_to_string(&foreign_file).expect("the foreign file stays"),
        "keep this\n",
        "nothing inside the collision directory is touched"
    );
    assert!(
        stdout.lines().any(|line| {
            return line.contains("exposure directory failed")
                && line.contains(&first_link.display().to_string());
        }),
        "the report names the destination and the failed phase: {stdout}{stderr}"
    );
    assert!(
        stdout.contains("Is a directory"),
        "the report carries the kernel's reason: {stdout}{stderr}"
    );
}
