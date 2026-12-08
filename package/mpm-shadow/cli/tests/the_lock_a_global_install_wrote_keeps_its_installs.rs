//! What:
//! End-to-end controls of the state the owner answered for on 2026-11-30:
//! the config folder stands in for a mount point whose file system is away,
//! something wrote into the bare mount point so the folder holds entries,
//! the machine-wide lock a `install --global` wrote there earlier is out of reach,
//! and a checkout whose own lock names none of the copies that lock named removes them.
//! Why:
//! That removal was silent:
//! the rule answered "the lock names nothing",
//! and `install`,
//! `prune --managers` and `prune --toolchain` took what only the machine-wide lock asked for,
//! with nothing in the output saying so
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "How `mpm-shadow` closes the state of a mounted config folder that is away").
//! The run that closes it is `install --global`,
//! which records the lock it writes,
//! so this control runs the built binary twice:
//! once to write the lock the way a person does,
//! and once in a checkout that meets the state the lock's folder leaves.
//! Nothing here mounts anything and nothing of this account is read:
//! every run gets `env_clear` and each of its variables pinned inside the fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = Fixture.new();
//! fixture.run(fixture.anywhere(), ['install', '--global', '--lockfile-only']);
//! fixture.the_file_system_goes_away();
//! fixture.run(fixture.work(), ['prune', '--toolchain']);
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
use mpm_shadow::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    ScopeKind,
};

/// What:
/// The variable that names the directory a run reads as this account's process table,
/// and the name of the folder inside the fixture that such a run reads.
/// Why:
/// The prune keeps every copy a process that hides what it runs may have opened,
/// so the prune this fixture runs hands the pass a table the fixture owns;
/// a named table that exists and holds nothing names no process and keeps nothing,
/// and the folder has to exist,
/// because one this run cannot list keeps every copy.
/// The variable's name is spelled here as well as in the crate because an integration test links the library
/// without its test-only items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_A_CONTROL_NAMES = 'MPM_SHADOW_TEST_PROCESS_TABLE';
/// const A_TABLE_THAT_NAMES_NO_PROCESS = 'a-table-that-names-no-process';
/// ```
const A_TABLE_A_CONTROL_NAMES: &str = "MPM_SHADOW_TEST_PROCESS_TABLE";

/// The name of the folder inside the fixture that stands for this account's process table.
const A_TABLE_THAT_NAMES_NO_PROCESS: &str = "a-table-that-names-no-process";

/// What:
/// The row the machine-wide lock names,
/// whose version directory is the copy a checkout removes today.
/// Why:
/// The rule's answer is about a lock that may name any install,
/// so one row of a route that installs one copy per version is the whole of what the state needs;
/// `mpm-pnpm` writes no version directory,
/// and `go-install` writes `<toolchain root>/<tool>/<version>/bin/<program>` with nothing else,
/// which is the shape this fixture plants.
const THE_ROW_THE_MACHINE_WIDE_LOCK_NAMES: &str = "npm:kept";

/// The version that row is pinned at,
/// which is the name of the copy's version directory.
const THE_VERSION: &str = "1.0.0";

/// What:
/// The directory a tool id becomes under the toolchain root:
/// `npm:kept` becomes `npm-kept`,
/// because `:`,
/// `/` and `@` are separators a directory name may not hold.
/// Why:
/// The fixture plants the copy the removal takes,
/// and its path is what the plan's own naming rule makes it
/// (read from `install_dir_name`,
/// which the fixture asserts against the copy it wrote).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DIRECTORY_THE_ROW_MAKES = 'npm-kept';
/// ```
const THE_DIRECTORY_THE_ROW_MAKES: &str = "npm-kept";

/// What:
/// The program name inside that directory,
/// which is the bin the row declares.
/// Why:
/// A go-shaped copy is finished only when its `bin` directory holds an executable for a name the copy declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM = 'kept';
/// ```
const THE_PROGRAM: &str = "kept";

/// What:
/// The row the checkout's own lock names.
/// Why:
/// The checkout has to be a scope with a lock of its own,
/// and a lock naming the copy above would keep it for a reason that is not the state under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ROW_THE_CHECKOUT_NAMES = 'npm:mine';
/// ```
const THE_ROW_THE_CHECKOUT_NAMES: &str = "npm:mine";

/// The plan a scope is written with:
/// one row pinned at a version,
/// which resolves with no lookup because the pin is exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPlanNaming = (id: string, version: string): string => JSON.stringify({ schemaVersion: 1, tools: { [id]: { request: `${id}@${version}`, route: 'mpm-pnpm', manager: 'pnpm', packageId: id.split(':')[1], bins: [THE_PROGRAM] } } }, null, 2) + '\n';
/// ```
fn a_plan_naming(
    id: &str,
    version: &str,
) -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{id}\": {{ \"request\": \"{id}@{version}\", \"route\": \
         \"mpm-pnpm\", \"manager\": \"pnpm\", \"packageId\": \"{package}\", \"bins\": [\"{THE_PROGRAM}\"] }}\n  }}\n}}\n",
        package = id.split(':').next_back().unwrap_or(id)
    );
}

/// What:
/// The lock text for the plan `a_plan_naming` written,
/// with the digest this tool puts on a lock.
/// Why:
/// A checkout's own lock is read as this tool's own file,
/// and a lock without a digest is one it refuses before it reads any name out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLockNaming = (id: string, version: string): string => renderLock(parseLock('repo', JSON.stringify({ schemaVersion: 1, generatedFrom: 'toolchain.plan.jsonc', tools: { [id]: { request: `${id}@${version}`, version, route: 'mpm-pnpm', manager: 'pnpm', packageId: id.split(':')[1], bins: [THE_PROGRAM], env: {}, options: {}, artifacts: {} } } }), 'the fixture lock').lock);
/// ```
fn a_lock_naming(
    id: &str,
    version: &str,
) -> String {
    let unsigned: String = format!(
        "{{\n  \"schemaVersion\": 1,\n  \"generatedFrom\": \"toolchain.plan.jsonc\",\n  \"tools\": {{\n    \"{id}\": \
         {{ \"request\": \"{id}@{version}\", \"version\": \"{version}\", \"route\": \"mpm-pnpm\", \"manager\": \
         \"pnpm\", \"packageId\": \"{package}\", \"bins\": [\"{THE_PROGRAM}\"], \"env\": {{}}, \"options\": {{}}, \
         \"artifacts\": {{}} }}\n  }}\n}}\n",
        package = id.split(':').next_back().unwrap_or(id)
    );
    let parsed = parse_lock(ScopeKind::Repo, &unsigned, "the fixture's lock")
        .expect("the fixture's lock parses");
    return render_lock(&parsed.lock);
}

/// What:
/// A throwaway account with the two scopes this state needs:
/// a home,
/// a data home holding the toolchain root,
/// a config home holding the machine-wide scope,
/// and a checkout that is a Git repository.
/// Why:
/// The machine-wide lock lives under the config home and the copies live under the data home,
/// so both have to be inside the fixture;
/// `prune --toolchain` asks git for the repository's worktrees,
/// so the checkout has to be a real repository.
struct Fixture {
    /// Removes everything when the fixture drops.
    directory: tempfile::TempDir,
}

/// The fixture's methods.
impl Fixture {
    /// Makes the tree and lays down the copy only the machine-wide lock names.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in [
            "home",
            "config",
            "data",
            "work",
            A_TABLE_THAT_NAMES_NO_PROCESS,
        ] {
            fs::create_dir_all(directory.path().join(under)).expect("make the fixture's folders");
        }
        let fixture: Fixture = Fixture {
            directory,
        };
        // What: the copy the machine-wide lock asks for and the checkout does not, in the shape a Go install leaves.
        // Why: that shape is the one route whose finish is readable without a completion marker, so the copy is
        //  judged removable and a run that removes it is the one this control must catch.
        let the_program: PathBuf = fixture
            .toolchain()
            .join(THE_DIRECTORY_THE_ROW_MAKES)
            .join(THE_VERSION)
            .join("bin")
            .join(THE_PROGRAM);
        fs::create_dir_all(the_program.parent().expect("the program's folder"))
            .expect("make the copy's bin folder");
        fs::write(&the_program, "#!/bin/sh\nexit 0\n").expect("write the program");
        make_executable(&the_program);
        let global: PathBuf = fixture.global_plan();
        fs::create_dir_all(global.parent().expect("the machine-wide folder"))
            .expect("make the machine-wide folder");
        fs::write(
            &global,
            a_plan_naming(THE_ROW_THE_MACHINE_WIDE_LOCK_NAMES, THE_VERSION),
        )
        .expect("write the machine-wide plan");
        fs::write(
            fixture.work().join(PLAN_FILE_NAME),
            a_plan_naming(THE_ROW_THE_CHECKOUT_NAMES, THE_VERSION),
        )
        .expect("write the checkout's plan");
        fs::write(
            fixture.work().join(LOCK_FILE_NAME),
            a_lock_naming(THE_ROW_THE_CHECKOUT_NAMES, THE_VERSION),
        )
        .expect("write the checkout's lock");
        fixture.git_init();
        return fixture;
    }

    /// The checkout the second run starts in.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// The folder the machine-wide scope's plan and lock live in.
    fn the_machine_wide_folder(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("config")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// The machine-wide plan a run reads.
    fn global_plan(&self) -> PathBuf {
        return self.the_machine_wide_folder().join(PLAN_FILE_NAME);
    }

    /// The machine-wide lock `install --global` writes.
    fn the_machine_wide_lock(&self) -> PathBuf {
        return self.the_machine_wide_folder().join(LOCK_FILE_NAME);
    }

    /// The repository scope's toolchain root,
    /// which is `$XDG_DATA_HOME/monochromatic-dev/toolchain`.
    fn toolchain(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("data")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// The copy the machine-wide lock names.
    fn the_copy(&self) -> PathBuf {
        return self
            .toolchain()
            .join(THE_DIRECTORY_THE_ROW_MAKES)
            .join(THE_VERSION);
    }

    /// What:
    /// The record of the locks this tool has read or written,
    /// which lives under the data home.
    /// Why:
    /// The record is what a later run reads the lock's absence against,
    /// so a control of the state reads the file the shipped binary writes rather than a copy of the rule.
    fn the_record(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("data")
            .join("monochromatic-dev")
            .join("mpm-shadow")
            .join("read-locks");
    }

    /// Makes the checkout a Git repository,
    /// which `prune --toolchain` asks for its worktrees.
    fn git_init(&self) {
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .status()
            .expect("start git init in the fixture's checkout");
        assert!(
            status.success(),
            "the fixture's checkout became a Git repository"
        );
    }

    /// A command of the built binary with nothing inherited from the caller.
    fn command(
        &self,
        working: &Path,
        arguments: &[&str],
    ) -> Output {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_mpm-shadow"));
        command
            .args(arguments)
            .current_dir(working)
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("XDG_DATA_HOME", self.directory.path().join("data"))
            .env(
                "CARGO_HOME",
                self.directory
                    .path()
                    .join("cargo")
                    .to_string_lossy()
                    .to_string(),
            )
            .env("PATH", "/usr/bin:/bin")
            .env(
                A_TABLE_A_CONTROL_NAMES,
                self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS),
            );
        return command.output().expect("run mpm-shadow");
    }

    /// What:
    /// The state the README describes as one the rule could not recognise:
    /// the machine-wide lock's folder is there and holds an entry something else wrote,
    /// and the lock itself is out of reach.
    /// Why:
    /// A file system that is away leaves the bare mount point behind,
    /// so the folder is not empty;
    /// nothing here unmounts anything,
    /// and the file the lock was is removed instead of the file system going away,
    /// which is the same four answers this tool reads (no lock at the path,
    /// a folder that is there,
    /// an entry in it,
    /// and a record that names the lock).
    fn the_file_system_goes_away(&self) {
        fs::remove_file(self.the_machine_wide_lock())
            .expect("the machine-wide lock is out of reach");
        fs::write(
            self.the_machine_wide_folder().join("mimeapps.list"),
            "a file another program keeps here\n",
        )
        .expect("something wrote into the bare mount point");
    }
}

/// What:
/// Gives a file the execute bits a program needs.
/// Why:
/// A go-shaped copy is finished when the name it declares is an executable in its `bin` directory,
/// so a copy without them is kept as one whose install has not finished.
fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`,
        /// which is what carries the mode bits.
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .expect("the program's metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("set the program's execute bits");
    }
}

/// What:
/// The text an `Output` sent to one of its streams.
/// Why:
/// Every assertion below reads what a person reads,
/// and which stream a line went to is what tells a report from a sentence about a failure.
fn the_stream(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

#[test]
fn a_lock_a_global_install_wrote_keeps_the_copy_only_it_names_when_its_folder_is_away() {
    // What: a config folder that stands in for an unreachable mount point, a machine-wide lock `install --global`
    //  wrote there before, and a checkout whose own lock names none of the copies that lock named.
    // Why: the rule answered "the lock names nothing" here and the checkout took the copy in silence; the run that
    //  closes it is the one that wrote the lock, which records it, so the checkout finds a recorded lock below the
    //  folder and keeps every copy that lock may name.
    let fixture: Fixture = Fixture::new();
    let written: Output =
        fixture.command(&fixture.work(), &["install", "--global", "--lockfile-only"]);
    assert!(
        written.status.success(),
        "the machine-wide lock is written: {} / {}",
        the_stream(&written.stdout),
        the_stream(&written.stderr)
    );
    assert!(
        the_stream(&written.stdout)
            .contains(&fixture.the_machine_wide_lock().display().to_string()),
        "the run says which lock it wrote: {}",
        the_stream(&written.stdout)
    );
    assert!(
        fixture.the_machine_wide_lock().is_file(),
        "the machine-wide lock is on disk: {}",
        fixture.the_machine_wide_lock().display()
    );
    fixture.the_file_system_goes_away();
    let pruned: Output = fixture.command(&fixture.work(), &["prune", "--toolchain"]);
    // What: the copy the machine-wide lock names and this checkout does not, which a run that read the lock's absence
    //  as "it names nothing" deletes.
    // Why: this is the install the state removes in silence, so it is what the control holds.
    assert!(
        fs::symlink_metadata(fixture.the_copy()).is_ok(),
        "the copy only the machine-wide lock names is kept: {} / {}",
        the_stream(&pruned.stdout),
        the_stream(&pruned.stderr)
    );
    // What: the sentence the run says about the lock it could not read, which names the lock, the record and the ways
    //  out.
    // Why: a keep with no line is the silence this state was reported for.
    let said: String = format!(
        "{}{}",
        the_stream(&pruned.stdout),
        the_stream(&pruned.stderr)
    );
    assert!(
        said.contains("this tool has recorded a lock below"),
        "the run says why it kept everything: {said}"
    );
    assert!(
        said.contains(&fixture.the_machine_wide_lock().display().to_string()),
        "the sentence names the lock: {said}"
    );
    assert!(
        said.contains("nothing was deleted"),
        "the sentence says nothing was deleted: {said}"
    );
    // What: the record the shipped binary wrote, which is the evidence the keep rests on.
    // Why: the rule reads the record and nothing else for a lock behind a folder it cannot reach, so a keep this test
    //  saw without that line would be a keep for another reason.
    let recorded: String = fs::read_to_string(fixture.the_record())
        .expect("the record of locks read or written is written");
    assert!(
        recorded.contains(&format!(
            "lock {}\n",
            fixture.the_machine_wide_lock().display()
        )),
        "the record names the machine-wide lock the run wrote: {recorded}"
    );
}
