//! What:
//! End-to-end checks that a repository install leaves the ordinary machine-global launcher
//! running the newer repository copy of a repository-published tool,
//! whether the older machine-global copy is executed by a process or unused.
//! Why:
//! The global launcher's record names the global root's `current` link.
//! When a process still holds the older global copy,
//! that copy stays,
//! and the global root's `current` must forward to the winning repository root's `current`
//! so a later ordinary command finds the newer copy without another global install.
//! The fixture uses disposable homes,
//! inert programs and a process table the test owns;
//! nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-launcher-uses-the-newer-repository-copy.test.ts
//! test('an active older global copy stays while the global launcher runs the newer repository copy', () => {});
//! test('an idle older global copy is removed while the global launcher runs the newer repository copy', () => {});
//! ```

use monochromatic_empty_home as _;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use chromapm::toolchain::archive_staging::write_completion_marker_without_a_digest;
use chromapm::toolchain::install_support::atomic_symlink;
use chromapm::toolchain::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};
use chromapm::toolchain::layout::install_dir_name;
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
use chromapm::toolchain::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
    repo_scope,
};

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

use through_a_child_process::{
    copy_program,
    write_program,
};

/// The tool id the real repository lock uses for the Git wrapper.
const TOOL_ID: &str = "cargo:monochromatic-git-policy-cli";

/// The program its release archive declares.
const TOOL_BIN: &str = "monochromatic-git-policy-cli";

/// The postinstall link name the machine-global plan gives it.
const LINK_NAME: &str = "git";

/// The older machine-global release.
const OLD_RELEASE: &str = "0.6.1-alpha.130";

/// The newer repository release.
const NEW_RELEASE: &str = "0.6.1-alpha.131";

/// The release tag prefix that marks the archive as this repository's own tool.
const TAG_PREFIX: &str = "monochromatic-git-policy-cli-v";

/// The request both plans write.
const REQUEST: &str = "github:Aquaticats/Monochromatic@latest";

/// The process-table variable a test build reads,
/// spelled here because an integration test links the library without its test-only items.
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The plan both scopes use for the Git wrapper.
fn plan_text() -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"{REQUEST}\",\n      \"route\": \"archive\",\n      \"bins\": [\"{TOOL_BIN}\"],\n      \"os\": [\"linux\"],\n      \"options\": {{ \"tagPrefix\": \"{TAG_PREFIX}\" }}\n    }}\n  }}\n}}\n"
    );
}

/// The lock text holding the one Git wrapper row at `version`,
/// signed with this crate's own `render_lock`.
fn lock_text(version: &str) -> String {
    let row: String = format!(
        "\"{TOOL_ID}\":{{\"request\":\"{REQUEST}\",\"version\":\"{version}\",\"route\":\"archive\",\"bins\":[\"{TOOL_BIN}\"],\"os\":[\"linux\"],\"env\":{{}},\"options\":{{\"tagPrefix\":\"{TAG_PREFIX}\"}},\"artifacts\":{{}}}}"
    );
    let unsigned: String = format!("{{\"schemaVersion\":1,\"tools\":{{{row}}}}}");
    let parsed = parse_lock(ScopeKind::Repo, &unsigned, "fixture lock").expect("the lock parses");
    return render_lock(&parsed.lock);
}

/// Standard output as text.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

/// A disposable home with both scopes and their toolchain roots.
struct Fixture {
    /// Keeps the disposable directory alive.
    directory: tempfile::TempDir,
    /// The user's disposable home.
    home: PathBuf,
    /// The repository checkout.
    work: PathBuf,
    /// A directory outside every checkout.
    away: PathBuf,
    /// The process table this fixture's runs read.
    table: PathBuf,
    /// The runtime directory that isolates Git and the launcher.
    runtime: PathBuf,
    /// The repository scope.
    repo: Scope,
    /// The machine-global scope.
    global: Scope,
}

impl Fixture {
    /// Makes the disposable home,
    /// the empty checkout and the process table.
    fn new() -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let home: PathBuf = directory.path().join("home");
        let work: PathBuf = directory.path().join("work");
        let away: PathBuf = directory.path().join("away");
        let table: PathBuf = directory.path().join("a-table-the-control-owns");
        let runtime: PathBuf = directory.path().join("runtime");
        for path in [&home, &work, &away, &table, &runtime] {
            fs::create_dir_all(path).expect("make a fixture directory");
        }
        let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("a text path"))]);
        let repo: Scope = repo_scope(&work, &env).expect("a repository scope");
        let global: Scope = global_scope(&env).expect("a machine-global scope");
        let fixture = Fixture {
            directory,
            home,
            work,
            away,
            table,
            runtime,
            repo,
            global,
        };
        fixture.git_init();
        return fixture;
    }

    /// Makes the checkout a real Git worktree so the cleanup can list its checkouts.
    fn git_init(&self) {
        let output = Command::new("git")
            .args(["init", "--quiet", "--initial-branch=main"])
            .current_dir(&self.work)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .output()
            .expect("run git init");
        assert!(
            output.status.success(),
            "git init: {}",
            text(&output.stderr)
        );
    }

    /// Writes both scopes' plans and locks:
    /// the repository pins the newer release and the machine-global lock the older one.
    fn write_plans_and_locks(&self) {
        fs::write(&self.repo.plan_file, plan_text()).expect("write the repository plan");
        fs::write(&self.repo.lock_file, lock_text(NEW_RELEASE)).expect("write the repository lock");
        fs::create_dir_all(&self.global.root).expect("make the global config directory");
        fs::write(&self.global.plan_file, plan_text()).expect("write the global plan");
        fs::write(&self.global.lock_file, lock_text(OLD_RELEASE)).expect("write the global lock");
    }

    /// Writes a finished release-archive install of `version` under `root`,
    /// with the completion marker,
    /// the stable program link and the `current` link.
    fn install_finished(
        &self,
        root: &Path,
        version: &str,
    ) {
        let tool_dir: PathBuf = root.join(install_dir_name(TOOL_ID));
        let version_dir: PathBuf = tool_dir.join(version);
        let folder: String = format!("{TOOL_BIN}-{version}-x86_64-unknown-linux-gnu");
        let program: PathBuf = version_dir.join(&folder).join(TOOL_BIN);
        write_program(&program, format!("#!/bin/sh\necho {version}\n").as_bytes());
        write_completion_marker_without_a_digest(&version_dir, TOOL_ID, version)
            .expect("write the completion marker");
        symlink(format!("{folder}/{TOOL_BIN}"), version_dir.join(TOOL_BIN))
            .expect("link the stable program name");
        symlink(version, tool_dir.join("current")).expect("link current at the version");
    }

    /// The inert program file of `version` under `root`.
    fn program_file(
        &self,
        root: &Path,
        version: &str,
    ) -> PathBuf {
        return root
            .join(install_dir_name(TOOL_ID))
            .join(version)
            .join(format!("{TOOL_BIN}-{version}-x86_64-unknown-linux-gnu"))
            .join(TOOL_BIN);
    }

    /// The version directory of `version` under `root`.
    fn version_directory(
        &self,
        root: &Path,
        version: &str,
    ) -> PathBuf {
        return root.join(install_dir_name(TOOL_ID)).join(version);
    }

    /// The `current` link of the tool under `root`.
    fn current_link(
        &self,
        root: &Path,
    ) -> PathBuf {
        return root.join(install_dir_name(TOOL_ID)).join("current");
    }

    /// Places the machine-global launcher and the ordinary `~/.local/bin/git` link to it.
    fn place_global_launcher(&self) -> PathBuf {
        let launcher: PathBuf = self.global.launcher_dir.join(LINK_NAME);
        copy_program(Path::new(env!("CARGO_BIN_EXE_chromapm")), &launcher);
        let record = LaunchRecord {
            tool_id: TOOL_ID.to_string(),
            lock_file: self.global.lock_file.clone(),
            real: self
                .global
                .toolchain_root
                .join(install_dir_name(TOOL_ID))
                .join("current")
                .join(TOOL_BIN),
            scope: ScopeKind::Global,
            source: None,
            placed: None,
        };
        fs::write(record_path(&launcher), render_record(&record))
            .expect("write the launcher record");
        let link: PathBuf = self.global.link_dir.join(LINK_NAME);
        fs::create_dir_all(&self.global.link_dir).expect("make the global link directory");
        atomic_symlink(&link, &launcher).expect("link the ordinary command to the launcher");
        return link;
    }

    /// Records one running process that executes `program` in the fixture's own table.
    fn mark_active(
        &self,
        program: &Path,
    ) {
        let process: PathBuf = self.table.join("501");
        fs::create_dir_all(&process).expect("make the fake process");
        symlink(program, process.join("exe")).expect("point exe at the older copy");
        fs::write(process.join("maps"), "").expect("write an empty map table");
    }

    /// Removes the fake process once the active arm is done.
    fn clear_active(&self) {
        fs::remove_dir_all(self.table.join("501")).expect("remove the fake process");
    }

    /// Runs the built binary's repository install in the checkout.
    fn install_repository(&self) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(["install", "--frozen-lockfile"])
            .current_dir(&self.work)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .env(A_TABLE_A_CONTROL_NAMES, &self.table)
            .output()
            .expect("run chromapm");
    }

    /// Runs the ordinary command outside every checkout.
    fn run_ordinary_command(
        &self,
        command: &Path,
    ) -> Output {
        return Command::new(command)
            .current_dir(&self.away)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .output()
            .expect("run the ordinary command");
    }
}

#[test]
fn an_active_older_global_copy_stays_while_the_global_launcher_runs_the_newer_repository_copy() {
    let fixture = Fixture::new();
    fixture.write_plans_and_locks();
    fixture.install_finished(&fixture.repo.toolchain_root, NEW_RELEASE);
    fixture.install_finished(&fixture.global.toolchain_root, OLD_RELEASE);
    let global_plan_before: Vec<u8> =
        fs::read(&fixture.global.plan_file).expect("read the global plan");
    let global_lock_before: Vec<u8> =
        fs::read(&fixture.global.lock_file).expect("read the global lock");
    let local_git = fixture.place_global_launcher();
    fixture.mark_active(&fixture.program_file(&fixture.global.toolchain_root, OLD_RELEASE));

    let before = fixture.run_ordinary_command(&local_git);
    assert_eq!(before.status.code(), Some(0), "{}", text(&before.stderr));
    assert_eq!(
        text(&before.stdout).trim(),
        OLD_RELEASE,
        "before the repository install the ordinary command runs the older copy: {}",
        text(&before.stderr)
    );

    let installed = fixture.install_repository();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "{}{}",
        text(&installed.stdout),
        text(&installed.stderr)
    );
    assert!(
        fixture
            .version_directory(&fixture.global.toolchain_root, OLD_RELEASE)
            .is_dir(),
        "the older copy a process executes stays: {}",
        text(&installed.stdout)
    );
    assert_eq!(
        fs::read_link(fixture.current_link(&fixture.global.toolchain_root))
            .expect("a current link"),
        fixture.current_link(&fixture.repo.toolchain_root),
        "the global root whose active copy stays forwards current to the winner"
    );
    assert_eq!(
        fs::read(&fixture.global.plan_file).expect("read the global plan"),
        global_plan_before,
        "the repository install leaves the machine-global plan untouched"
    );
    assert_eq!(
        fs::read(&fixture.global.lock_file).expect("read the global lock"),
        global_lock_before,
        "the repository install leaves the machine-global lock untouched"
    );

    let after_install = fixture.run_ordinary_command(&local_git);
    assert_eq!(
        after_install.status.code(),
        Some(0),
        "{}",
        text(&after_install.stderr)
    );
    assert_eq!(
        text(&after_install.stdout).trim(),
        NEW_RELEASE,
        "the ordinary command now runs the newer repository copy: {}",
        text(&after_install.stderr)
    );
    let warning: String = text(&after_install.stderr);
    assert!(
        warning.contains(TOOL_ID) && warning.contains(OLD_RELEASE) && warning.contains(NEW_RELEASE),
        "the global launcher warns that its lock pins the older release: {warning}"
    );

    fs::write(&fixture.global.lock_file, lock_text(NEW_RELEASE))
        .expect("move the global lock to the newer release");
    let after_lock = fixture.run_ordinary_command(&local_git);
    assert_eq!(
        after_lock.status.code(),
        Some(0),
        "{}",
        text(&after_lock.stderr)
    );
    assert_eq!(
        text(&after_lock.stdout).trim(),
        NEW_RELEASE,
        "the ordinary command stays on the newer copy after the global lock moves"
    );
    assert_eq!(
        text(&after_lock.stderr),
        "",
        "the warning is gone once the global lock names the version that runs"
    );

    fixture.clear_active();
    let later = fixture.install_repository();
    assert_eq!(
        later.status.code(),
        Some(0),
        "{}{}",
        text(&later.stdout),
        text(&later.stderr)
    );
    assert!(
        !fixture
            .version_directory(&fixture.global.toolchain_root, OLD_RELEASE)
            .exists(),
        "a later repository install removes the older copy once nothing runs from it"
    );
    let after_removal = fixture.run_ordinary_command(&local_git);
    assert_eq!(
        text(&after_removal.stdout).trim(),
        NEW_RELEASE,
        "the ordinary command still runs the newer copy after the older copy goes"
    );
}

#[test]
fn an_idle_older_global_copy_is_removed_while_the_global_launcher_runs_the_newer_repository_copy() {
    let fixture = Fixture::new();
    fixture.write_plans_and_locks();
    fixture.install_finished(&fixture.repo.toolchain_root, NEW_RELEASE);
    fixture.install_finished(&fixture.global.toolchain_root, OLD_RELEASE);
    let global_plan_before: Vec<u8> =
        fs::read(&fixture.global.plan_file).expect("read the global plan");
    let global_lock_before: Vec<u8> =
        fs::read(&fixture.global.lock_file).expect("read the global lock");
    let local_git = fixture.place_global_launcher();

    let before = fixture.run_ordinary_command(&local_git);
    assert_eq!(before.status.code(), Some(0), "{}", text(&before.stderr));
    assert_eq!(text(&before.stdout).trim(), OLD_RELEASE);

    let installed = fixture.install_repository();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "{}{}",
        text(&installed.stdout),
        text(&installed.stderr)
    );
    assert!(
        !fixture
            .version_directory(&fixture.global.toolchain_root, OLD_RELEASE)
            .exists(),
        "the unused older copy is removed: {}",
        text(&installed.stdout)
    );
    assert_eq!(
        fs::read_link(fixture.current_link(&fixture.global.toolchain_root))
            .expect("a current link"),
        fixture.current_link(&fixture.repo.toolchain_root),
        "the emptied global root forwards current to the winner"
    );
    assert_eq!(
        fs::read(&fixture.global.plan_file).expect("read the global plan"),
        global_plan_before,
        "the repository install leaves the machine-global plan untouched"
    );
    assert_eq!(
        fs::read(&fixture.global.lock_file).expect("read the global lock"),
        global_lock_before,
        "the repository install leaves the machine-global lock untouched"
    );

    let after_install = fixture.run_ordinary_command(&local_git);
    assert_eq!(
        after_install.status.code(),
        Some(0),
        "{}",
        text(&after_install.stderr)
    );
    assert_eq!(
        text(&after_install.stdout).trim(),
        NEW_RELEASE,
        "the ordinary command runs the newer repository copy: {}",
        text(&after_install.stderr)
    );
}
