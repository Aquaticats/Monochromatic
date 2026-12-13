//! What:
//! End-to-end controls of the marker an install leaves in the store,
//! of the pass that removes it before it deletes anything,
//! and of the command that writes and enables the two user units that start that pass.
//! Why:
//! The owner's answer of 2026-12-04 makes a path unit watch for a marker file
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass",
//! lines 8308 to 8329),
//! and every control here runs the built binary in a disposable home and store of its own,
//! so nothing reads or writes this account's `~/.config`,
//! `~/.local` or store.
//! The command that enables a unit is the one thing in this crate that asks a manager for something,
//! so its controls put a logging stand-in `systemctl` first on `PATH`
//! and no control asks a real manager anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-marker-an-install-leaves-and-the-units-that-start-the-pass.test.ts
//! for (const control of controls) expect(control.run(fixture).status).toBe(control.expected)
//! ```

/// Imports `fs` from `std`,
/// the file-system module a fixture plants files with and a control reads them back through.
use std::fs;
/// Imports the two path types:
/// `Path` is a borrowed path and `PathBuf` an owned one.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Output` from `std::process`,
/// the exit status and the two streams a finished command left.
use std::process::{
    Command,
    Output,
};

/// Imports the plan and lock readers and writers,
/// so a fixture signs its lock the way the program signs one,
/// which `prune --managers` insists on.
use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// Imports the scope kind a lock is parsed for.
use mpm_shadow::toolchain::scope::ScopeKind;
/// Imports the two file names the toolchain commands look for at the worktree root,
/// and the two scopes a control builds from the fixture's own environment.
use mpm_shadow::toolchain::scope::{
    EnvMap,
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    Scope,
    global_scope,
    repo_scope,
};

/// What:
/// The variable that names the directory a run reads as this account's process table,
/// and the name of the folder inside the fixture that such a run reads.
/// Why:
/// The prune keeps every copy a process that hides what it runs may have opened,
/// so every run of the built binary this fixture starts hands the prune a table the fixture owns;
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
/// Imports the writers that make the two unit texts,
/// so a control plants exactly what an earlier release wrote rather than a copy of it that could drift,
/// and the exposure link the service's `ExecStart=` names.
use mpm_shadow::toolchain::the_units_that_start_the_pass::{
    exposure_link,
    path_unit_text,
    service_unit_text,
};

/// What:
/// The names an earlier release wrote its pair at,
/// which every control about the retirement plants or looks for.
/// Why:
/// The two names are what the retirement judges,
/// and a control that spelled them by hand would keep its own copy of a name the program builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EARLIER_PATH_UNIT = 'mpm-shadow-prune.path'; const THE_EARLIER_SERVICE_UNIT = 'mpm-shadow-prune.service'
/// ```
const THE_EARLIER_PATH_UNIT: &str = "mpm-shadow-prune.path";
const THE_EARLIER_SERVICE_UNIT: &str = "mpm-shadow-prune.service";

/// What:
/// The text an earlier release wrote at the earlier path unit's name,
/// for the store whose marker is `marker`.
/// Why:
/// The control plants what that release wrote and not a copy of it,
/// so the retirement's comparison and the control's expectation are the same writer's text;
/// the module's history shows this text unchanged since the pair was first written
/// (`7cf8087d80`),
/// with only the escaping of the value it holds revised (`6f6c87310b`),
/// and the value here is written by that same writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEarlierPathUnitText = (marker: string): string => pathUnitText(marker)
/// ```
fn the_earlier_path_unit_text(marker: &Path) -> String {
    return path_unit_text(marker).expect("the fixture's marker is a path a unit file carries");
}

/// What:
/// The action for this store after a successful pass.
/// Why:
/// A burst of successful installs must leave room for another pass.
/// Repeated failures with a marker must still stop the watcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const afterSuccess = 'ExecStartPost=systemctl --user reset-failed %n\n'
/// ```
const AFTER_SUCCESS: &str = "ExecStartPost=systemctl --user reset-failed %n\n";

/// What:
/// The text an earlier release wrote at the earlier service unit's name,
/// for `scope`'s store.
/// Why:
/// Earlier units ended at the cleanup command.
/// Keep the deployed text without the action a successful pass now takes,
/// so copying a current file cannot teach the retirement code to delete somebody else's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = serviceUnitText(scope, exposureLink(scope))
/// return service.endsWith(afterSuccess) ? service.slice(0, -afterSuccess.length) : service
/// ```
fn the_earlier_service_unit_text(scope: &Scope) -> String {
    let service = service_unit_text(scope, &exposure_link(scope))
        .expect("the fixture's farm link is a path a unit file carries");
    return service
        .strip_suffix(AFTER_SUCCESS)
        .unwrap_or(&service)
        .to_owned();
}

/// What:
/// The plan the prune arms read:
/// one archive tool whose bin is `bin`.
/// Why:
/// `prune --toolchain` needs a plan and a lock it can read,
/// and a row no version under the store belongs to is exactly the lock whose copies the pass may delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAN = `{ "schemaVersion": 1, "tools": { "bin": { ... } } }`;
/// ```
const PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
  },
}
"#;

/// What:
/// The lock the prune arms start from,
/// without the digest the current program puts on it,
/// the way the TypeScript tool wrote one.
/// Why:
/// The fixture signs it with the program's own writer,
/// which is the state `prune --managers` reads and refuses without.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_LOCK = `{ "schemaVersion": 1, "generatedFrom": "...", "tools": { "bin": { ... } } }`;
/// ```
const OLD_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "package/file-enforcer/core/src/toolchain/plan.ts",
  "tools": {
    "bin": {
      "request": "github:marcosnils/bin@0.29.4", "version": "0.29.4", "route": "archive", "bins": ["bin"], "env": {}, "options": {},
      "artifacts": { "linux-x64": { "url": "https://example.invalid/bin.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791" } }
    }
  }
}
"#;

/// What:
/// The plan the install arms read:
/// no tool at all.
/// Why:
/// An install that converges nothing reaches the end of its install step without a network,
/// which is the instant the marker is written,
/// and a plan with a row in it would send the run after an archive this machine cannot reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_PLAN = `{ "schemaVersion": 1, "tools": {} }`;
/// ```
const EMPTY_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {},
}
"#;

/// What:
/// A throwaway tree one control runs the binary in:
/// a home,
/// a data home that holds the store,
/// a config home that holds the units,
/// a work tree with a `sub` directory the verb starts in,
/// and a folder of stand-in programs.
/// Why:
/// Every verb reads its scope from the directory it starts in and its home from the environment,
/// so a disposable tree of all of them is what keeps these controls off this account's own folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { readonly directory: TempDir; work(): string; store(): string; marker(): string; run(args: string[]): Output }
/// ```
struct Fixture {
    /// The one directory the whole tree lives under,
    /// kept alive by the value so nothing deletes itself while a control runs.
    directory: tempfile::TempDir,
    /// What:
    /// The name of the data home inside that directory.
    /// Why:
    /// A store's own path reaches the two unit files,
    /// and a control about how a path is written into a unit file /// has to choose that path's characters,
    /// which is the data home's name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private dataHomeName: string
    /// ```
    data_home_name: String,
    /// What:
    /// The name of the worktree root inside that directory.
    /// Why:
    /// The checkout's own path reaches `WorkingDirectory=`,
    /// and the program's path under it reaches `ExecStart=`,
    /// so a control about either setting chooses the characters of this name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private workRootName: string
    /// ```
    work_root_name: String,
}

/// The methods of the fixture.
impl Fixture {
    /// What:
    /// Makes the tree with the prune arms' plan and lock written.
    /// Why:
    /// Every control starts from the same tree,
    /// and an install arm calls `use_the_empty_plan` to swap the plan it converges.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Fixture { mkdirs(...); writeFileSync(plan, PLAN); writeFileSync(lock, OLD_LOCK); return ... }
    /// ```
    fn new() -> Fixture {
        // What: `tempfile::tempdir_in(...)` makes a directory under the integration tests' scratch root and removes it
        //  when the value it answers with goes out of scope.
        // Why: the tree has to be disposable, and `env!("CARGO_TARGET_TMPDIR")` is the folder cargo gives this
        //  test binary, so the removal never reaches the account's own files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = mkdtempSync(join(process.env.CARGO_TARGET_TMPDIR!, 'fixture-'));
        // ```
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in [
            "home",
            "data",
            "config",
            "work/sub",
            "programs",
            A_TABLE_THAT_NAMES_NO_PROCESS,
        ] {
            fs::create_dir_all(directory.path().join(under))
                .expect("make one folder of the fixture");
        }
        let fixture = Fixture {
            directory,
            data_home_name: String::from("data"),
            work_root_name: String::from("work"),
        };
        fs::write(fixture.work().join(PLAN_FILE_NAME), PLAN).expect("write the plan");
        fs::write(fixture.work().join(LOCK_FILE_NAME), OLD_LOCK).expect("write the lock");
        return fixture;
    }

    /// The home directory every run of the binary is given.
    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// What:
    /// The worktree root,
    /// which is also the working directory of the entry a checkout's unit runs.
    /// Why:
    /// The plan and the lock live at this root,
    /// and the root search starts from the `sub` directory inside it.
    fn work(&self) -> PathBuf {
        return self.directory.path().join(&self.work_root_name);
    }

    /// What:
    /// The data home,
    /// which holds the store the pass cleans.
    /// Why:
    /// The store is `<data home>/monochromatic-dev/toolchain`,
    /// so this one folder's name is what decides every character the two unit files carry of a store's path.
    fn data(&self) -> PathBuf {
        return self.directory.path().join(&self.data_home_name);
    }

    /// What:
    /// Makes a fixture whose data home carries `suffix` in its name.
    /// Why:
    /// A control about a unit file's grammar puts a space,
    /// a percent sign,
    /// a quote,
    /// a backslash,
    /// a dollar sign or a /// line break into the store's path through this,
    /// and every other folder of the tree stays where it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withNames(dataHome: string, workRoot: string): Fixture { const fixture = Fixture.new(); fixture.dataHomeName = dataHome; fixture.workRootName = workRoot; mkdirSync(fixture.data()); mkdirSync(join(fixture.work(), 'sub')); return fixture }
    /// ```
    fn with_names(
        data_home_name: &str,
        work_root_name: &str,
    ) -> Fixture {
        let mut fixture = Fixture::new();
        fixture.data_home_name = String::from(data_home_name);
        fixture.work_root_name = String::from(work_root_name);
        fs::create_dir_all(fixture.data()).expect("make the data home the control named");
        fs::create_dir_all(fixture.work().join("sub"))
            .expect("make the worktree the control named");
        // The plan and the lock stand at the worktree's root, which this constructor has just renamed.
        fs::write(fixture.work().join(PLAN_FILE_NAME), PLAN).expect("write the plan");
        fs::write(fixture.work().join(LOCK_FILE_NAME), OLD_LOCK).expect("write the lock");
        return fixture;
    }

    /// The config home,
    /// from which the command's default unit directory is computed.
    fn config(&self) -> PathBuf {
        return self.directory.path().join("config");
    }

    /// What:
    /// The checkout's store:
    /// `<data home>/monochromatic-dev/toolchain`.
    /// Why:
    /// The store is where an install writes the marker and where the pass looks for it,
    /// so a control that plants a marker plants it here.
    fn store(&self) -> PathBuf {
        return self.data().join("monochromatic-dev").join("toolchain");
    }

    /// The machine-wide store,
    /// `.../toolchain-global`.
    fn global_store(&self) -> PathBuf {
        return self
            .data()
            .join("monochromatic-dev")
            .join("toolchain-global");
    }

    /// What:
    /// The marker file a finished install leaves in the checkout's store.
    /// Why:
    /// Every control about the marker reads the same path,
    /// which is the path the unit's `PathExists=` names.
    fn marker(&self) -> PathBuf {
        return self.store().join("an-install-finished");
    }

    /// What:
    /// The farm link a checkout exposes the program under,
    /// which the service unit's `ExecStart=` names.
    /// Why:
    /// The command refuses to write a unit whose command is not a file,
    /// so a control about the units writes this link first.
    fn exposure_link(&self) -> PathBuf {
        return self
            .work()
            .join(".cache")
            .join("toolchain-bin")
            .join("mpm-shadow");
    }

    /// What:
    /// Writes the machine-wide farm link,
    /// which that scope's service names instead of a checkout's.
    /// Why:
    /// A `--global` unit runs `<machine-wide store>/exposure/mpm-shadow`,
    /// so the machine-wide arm needs that path to be a file before the units are written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plantTheMachineWideFarm(): void { mkdirSync(dirname(link), { recursive: true }); writeFileSync(link, '<a stand-in>') }
    /// ```
    fn plant_the_machine_wide_farm(&self) {
        let link = self.global_store().join("exposure").join("mpm-shadow");
        fs::create_dir_all(link.parent().expect("the link's folder"))
            .expect("make the machine-wide farm's folder");
        fs::write(&link, b"a stand-in for the installed program\n")
            .expect("write the machine-wide farm");
    }

    /// Writes the farm link the service unit's `ExecStart=` names.
    fn plant_the_exposure_link(&self) {
        let link = self.exposure_link();
        fs::create_dir_all(link.parent().expect("the link's folder"))
            .expect("make the link's folder");
        fs::write(&link, b"a stand-in for the installed program\n").expect("write the farm link");
    }

    /// What:
    /// Replaces the plan and the lock with the empty plan and a lock matching it,
    /// signed the way `update` signs one.
    /// Why:
    /// Every verb refuses a lock that carries no digest,
    /// and the arm is about the marker rather than about that refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// useTheEmptyPlan(): void { writeFileSync(plan, EMPTY_PLAN); writeFileSync(lock, `${OLD_LOCK_PREFIX}{}`); this.signLock() }
    /// ```
    fn use_the_empty_plan(&self) {
        fs::write(self.work().join(PLAN_FILE_NAME), EMPTY_PLAN).expect("write the empty plan");
        let empty_lock = format!("{OLD_LOCK_PREFIX}{EMPTY_TOOLS}");
        fs::write(self.work().join(LOCK_FILE_NAME), empty_lock).expect("write the empty lock");
        self.sign_lock();
    }

    /// What:
    /// Rewrites the lock with its digest,
    /// the way `update` would have written it.
    /// Why:
    /// `prune --managers` refuses a lock that carries no digest,
    /// and this control is about the marker rather than about that refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signLock(): void { const parsed = parseLock(kind, readFileSync(path)); writeFileSync(path, renderLock(parsed.lock)) }
    /// ```
    fn sign_lock(&self) {
        let path = self.work().join(LOCK_FILE_NAME);
        let parsed = parse_lock(
            ScopeKind::Repo,
            &fs::read_to_string(&path).expect("read the lock"),
            "lock",
        )
        .expect("the fixture lock parses");
        fs::write(&path, render_lock(&parsed.lock)).expect("write the signed lock");
    }

    /// What:
    /// What:
    /// Plants the marker an install would have left,
    /// in a store the fixture makes first.
    /// Why:
    /// A store with no version in it does not exist yet,
    /// and the marker is a file inside it,
    /// so the folder is made and then the file written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plantTheMarker(): void { mkdirSync(dirname(marker), { recursive: true }); writeFileSync(marker, '') }
    /// ```
    fn plant_the_marker(&self) {
        let marker = self.marker();
        fs::create_dir_all(marker.parent().expect("the marker's folder"))
            .expect("make the store the marker sits in");
        fs::write(&marker, b"").expect("write the marker an install would leave");
    }

    /// Plants a cargo version directory under the store that no lock names,
    /// which is a copy `prune --toolchain` deletes.
    /// Why:
    /// The pass has to have something to delete after it removes the marker,
    /// so the order of its report is observable.
    fn plant_a_version_no_lock_names(&self) {
        fs::create_dir_all(
            self.store()
                .join("cargo")
                .join("monochromatic-old")
                .join("0.1.0"),
        )
        .expect("plant a version directory no lock names");
    }

    /// What:
    /// Makes the worktree a git repository.
    /// Why:
    /// `prune --toolchain` asks git for the repository's worktrees before it deletes anything,
    /// because another checkout's lock may name a version this one does not.
    fn git_init(&self) {
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", "/usr/bin:/bin")
            .status()
            .expect("start git init in the fixture's work tree");
        assert!(
            status.success(),
            "the fixture's work tree became a git repository"
        );
    }

    /// What:
    /// Writes a stand-in `systemctl` into the fixture's program folder and answers the file it logs to.
    /// Why:
    /// The command that enables the unit must never reach a real manager,
    /// and the log is what a control reads to see the exact calls it made.
    /// The stand-in's own words say it is a stand-in,
    /// so no claim about a real manager rests on what it prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeStandInSystemctl(answer: { exit: number; words: string }): string
    /// ```
    fn write_stand_in_systemctl(
        &self,
        exit: i32,
        words: &str,
    ) -> PathBuf {
        let log = self.directory.path().join("systemctl.log");
        let program = self.directory.path().join("programs").join("systemctl");
        let body = format!(
            "#!/bin/sh\n# A stand-in for systemctl, written by the test that puts it first on PATH.\n\
             printf '%s\\n' \"$*\" >> {log}\necho {words} >&2\nexit {exit}\n",
            log = log.display(),
        );
        fs::write(&program, body).expect("write the stand-in systemctl");
        // What: `Permissions::from_mode(0o755)` sets the three execute bits a program needs, and the sibling mode
        //  `0o644` would leave the file readable and refuse to start it.
        // Why: the fixture's stand-in is started as a program, so the kernel needs the execute bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(program, 0o755);
        // ```
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("make the stand-in executable");
        return log;
    }

    /// What:
    /// A command of the built binary in this tree,
    /// with nothing inherited from the caller but the three folders and a `PATH` of the system's own.
    /// Why:
    /// `PATH` is written here rather than inherited,
    /// so a run cannot reach a manager or a tool this account happens to have.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(args: string[]): Command { return spawn(BINARY, args, { cwd: work/sub, env: { HOME, XDG_DATA_HOME, XDG_CONFIG_HOME, PATH } }) }
    /// ```
    fn command(
        &self,
        arguments: &[&str],
    ) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mpm-shadow"));
        command
            .args(arguments)
            .current_dir(self.work().join("sub"))
            .env_clear()
            .env("HOME", self.home())
            .env("XDG_DATA_HOME", self.data())
            .env("XDG_CONFIG_HOME", self.config())
            .env("PATH", "/usr/bin:/bin")
            .env(
                A_TABLE_A_CONTROL_NAMES,
                self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS),
            );
        return command;
    }

    /// Runs the binary with the arguments and answers what it printed and its status.
    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.command(arguments).output().expect("run mpm-shadow");
    }
    /// What:
    /// Runs the binary with the fixture's program folder first on `PATH`,
    /// which is where a stand-in `systemctl` sits.
    /// Why:
    /// The command that enables a unit looks its manager up on `PATH`,
    /// so putting the stand-in first is the whole of what keeps a control off a real manager.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runWithPrograms(args: string[]): Output { return spawn(BINARY, args, { cwd, env: { ..., PATH: `${programs}:/usr/bin:/bin` } }) }
    /// ```
    fn run_with_programs(
        &self,
        arguments: &[&str],
    ) -> Output {
        let mut command = self.command(arguments);
        command.env(
            "PATH",
            format!(
                "{}:/usr/bin:/bin",
                self.directory.path().join("programs").display()
            ),
        );
        return command.output().expect("run mpm-shadow");
    }

    /// What:
    /// The environment every run of the binary is given,
    /// as the map a scope is built from.
    /// Why:
    /// A control that plants the text an earlier release wrote needs the same scope the command computes,
    /// and a scope is built from these three folders rather than from the process's own environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// env(): EnvMap { return EnvMap.fromPairs({ HOME: home, XDG_DATA_HOME: data, XDG_CONFIG_HOME: config }) }
    /// ```
    fn env(&self) -> EnvMap {
        let home: String = self.home().display().to_string();
        let data: String = self.data().display().to_string();
        let config: String = self.config().display().to_string();
        return EnvMap::from_pairs(&[
            ("HOME", &home),
            ("XDG_DATA_HOME", &data),
            ("XDG_CONFIG_HOME", &config),
        ]);
    }

    /// What:
    /// The scope of the fixture's checkout.
    /// Why:
    /// A checkout's earlier service unit names that checkout's root in `WorkingDirectory=`,
    /// so the text an earlier release wrote at that name is built from this scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// repoScope(): Scope { return repoScope(this.work(), this.env()) }
    /// ```
    fn repo_scope(&self) -> Scope {
        return repo_scope(&self.work(), &self.env()).expect("the fixture's checkout scope");
    }

    /// What:
    /// The machine-wide scope of the fixture's environment.
    /// Why:
    /// A machine-wide earlier service unit carries no `WorkingDirectory=` line,
    /// so the text an earlier release wrote at that name is built from this scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// globalScope(): Scope { return globalScope(this.env()) }
    /// ```
    fn global_scope(&self) -> Scope {
        return global_scope(&self.env()).expect("the fixture's machine-wide scope");
    }
}

/// What:
/// The opening of the lock file the empty plan's lock needs,
/// up to the tools object.
/// Why:
/// An install arm's lock names no tool,
/// and the fixture builds it from the same text the prune arms' lock uses,
/// so the two cannot drift in their other fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_LOCK_PREFIX = `{\n  "schemaVersion": 1,\n  "generatedFrom": "...",\n  "tools": `;
/// ```
const OLD_LOCK_PREFIX: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "package/file-enforcer/core/src/toolchain/plan.ts",
  "tools": "#;

/// The closing of that lock,
/// holding no tool at all.
const EMPTY_TOOLS: &str = "{}\n}\n";

/// One stream of a finished command as text.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

/// What:
/// `text_` with every path the fixture computed replaced by a token of its own.
/// Why:
/// The unit texts interpolate the account's own paths,
/// and a temporary directory's name holds digits,
/// so the mark "this text types no number" can only be read once the paths are taken out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheFixturesPaths(text: string, pairs: [string, string][]): string { return pairs.reduce((whole, [from, to]) => whole.split(from).join(to), text) }
/// ```
fn without_the_fixtures_paths(
    text: &str,
    pairs: &[(String, String)],
) -> String {
    let mut whole: String = text.to_string();
    for (from, to) in pairs {
        whole = whole.replace(from, to);
    }
    return whole;
}

/// What:
/// The pairs that take every path a unit text holds out of it:
/// the store,
/// the exposure folder,
/// the worktree root,
/// the machine-wide store and the unit folder,
/// each replaced by a token that names it.
/// Why:
/// A control about a typed number has to read the text's own words,
/// and a path is not a number the unit types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePairs(fixture: Fixture, unitDirectory: string): [string, string][]
/// ```
fn the_pairs_a_unit_text_interpolates(
    fixture: &Fixture,
    unit_directory: &Path,
) -> Vec<(String, String)> {
    // What: the six pairs, the longest path first.
    // Why: the exposure folder is inside the worktree and the machine-wide store is named inside the machine-wide
    //  farm, so replacing a shorter path first would leave a token with a longer path's tail on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [[farm, '<the farm\'s mpm-shadow>'], [globalFarm, '<the machine-wide farm>'], ...]
    // ```
    return vec![
        (
            fixture
                .work()
                .join(".cache")
                .join("toolchain-bin")
                .join("mpm-shadow")
                .display()
                .to_string(),
            "<the farm's mpm-shadow>".to_string(),
        ),
        (
            fixture
                .global_store()
                .join("exposure")
                .display()
                .to_string(),
            "<the machine-wide farm>".to_string(),
        ),
        (
            fixture.global_store().display().to_string(),
            "<the machine-wide store>".to_string(),
        ),
        (
            fixture.store().display().to_string(),
            "<the store>".to_string(),
        ),
        (
            fixture.work().display().to_string(),
            "<the worktree>".to_string(),
        ),
        (
            unit_directory.display().to_string(),
            "<the unit folder>".to_string(),
        ),
    ];
}

/// What:
/// The five characters a unit file's own grammar gives a meaning to,
/// and the sentence a person reads for each.
/// Why:
/// A path is written into three settings,
/// and each setting parses its value by its own rules:
/// `PathExists=` and `WorkingDirectory=` take the rest of the line as one path and resolve `%` specifiers,
/// while `ExecStart=` splits its line into words,
/// unquotes each,
/// and expands `%` specifiers and `$` variables.
/// A store or checkout whose name holds one of these characters is therefore written differently in each setting,
/// which is what the arms below hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIVE: [string, string][] = [['a space', ' '], ['a percent sign', '%'], ['a double quote', '"'], ['a backslash', '\\'], ['a dollar sign', '$']]
/// ```
const THE_FIVE_CHARACTERS_A_UNIT_GRAMMAR_READS: [(&str, &str); 5] = [
    ("a space", " "),
    ("a percent sign", "%"),
    ("a double quote", "\""),
    ("a backslash", "\\"),
    ("a dollar sign", "$"),
];

/// What:
/// `text` as one single-value setting carries it:
/// every `%` doubled,
/// because the setting resolves `%` specifiers and `%%` is its literal percent sign.
/// Why:
/// `PathExists=` and `WorkingDirectory=` take the whole rest of the line,
/// so a space,
/// a quote,
/// a backslash and a dollar sign stand as they are,
/// and only the percent sign has a meaning of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asASingleValue = (text: string): string => text.split('%').join('%%')
/// ```
fn as_a_single_value_carries_it(text: &str) -> String {
    return text.replace('%', "%%");
}

/// What:
/// `text` as one word of `ExecStart=` carries it:
/// wrapped in double quotes,
/// with the backslash doubled,
/// the double quote escaped,
/// the percent sign doubled and the /// dollar sign doubled.
/// Why:
/// `ExecStart=` unquotes its line by the quoting rules and then expands specifiers and variables,
/// so a path with those characters is written this way and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asACommandWord = (text: string): string => `"${text.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/%/g, '%%').replace(/\$/g, '$$$$')}"`
/// ```
fn as_a_command_word_carries_it(text: &str) -> String {
    let escaped: String = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    return format!("\"{escaped}\"");
}

/// What:
/// The names of the entries in a folder,
/// sorted,
/// which is how a control says how many files a run left there.
/// Why:
/// A pair of units is two files and nothing else,
/// so a second run that added a third or removed one would be seen by this list and by nothing else in the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entriesOf = (folder: string): string[] => readdirSync(folder).sort()
/// ```
fn entries_of(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("read the unit folder")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    return names;
}

/// What:
/// The control that a run which asks for no enabling asks no manager at all.
/// Why:
/// The two calls are the only thing this tool does that a manager sees,
/// and `--no-enable` promises the files without them:
/// a run that asked anyway would enable a unit on an account whose person asked it not to.
/// The stand-in stands first on `PATH`,
/// so a call would be recorded even if the real client would have refused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).toBe(0); expect(existsSync(log)).toBe(false)
/// ```
#[test]
fn a_run_that_asks_for_no_enable_asks_no_manager() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let log = fixture.write_stand_in_systemctl(0, "the stand-in agreed");
    let units = fixture.directory.path().join("units-no-enable");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the run wrote the two files and asked for nothing: {}",
        text(&output.stderr)
    );
    assert_eq!(
        entries_of(&units),
        vec![
            String::from("mpm-shadow-prune-repo.path"),
            String::from("mpm-shadow-prune-repo.service")
        ],
        "both files of the checkout's pair are there"
    );
    assert!(
        !log.exists(),
        "`--no-enable` asked the manager nothing, and the stand-in recorded every call it was given"
    );
}

/// What:
/// The control that an `install` asks no manager anything.
/// Why:
/// The owner's answer is that `install` "starts nothing";
/// the marker it leaves is the whole of what it owes the unit,
/// and the path unit is what starts the pass.
/// A manager call from an install would start a pass on a machine whose unit the person never enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).toBe(0); expect(existsSync(marker)).toBe(true); expect(existsSync(log)).toBe(false)
/// ```
#[test]
fn an_install_asks_no_manager() {
    let fixture = Fixture::new();
    fixture.use_the_empty_plan();
    let log = fixture.write_stand_in_systemctl(0, "the stand-in agreed");
    let output = fixture.run_with_programs(&["install"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install ends 0: {}",
        text(&output.stderr)
    );
    assert!(
        fixture.marker().is_file(),
        "the install left the marker, so this is the run the answer is about"
    );
    assert!(
        !log.exists(),
        "`install` starts nothing and asks no manager, and the stand-in recorded every call it was given"
    );
}

/// What:
/// The control that each store gets a pair of its own,
/// named for that store,
/// and that a second install of one store replaces that store's pair alone.
/// Why:
/// The owner's answer of 2026-12-07 takes one pair of units per store
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// the section "`mpm-shadow`'s cleanup unit is one pair per store"),
/// so a machine that installs both stores' pairs has four files,
/// and each store's install starts only that store's pass.
/// A pair whose name carries no store word is one file per account,
/// and the second install replaces the first,
/// which is the state this holds against.
/// The four names are spelled here as literals rather than built from the crate's own builders,
/// because they are what a person types at `systemctl --user` and what the README names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// install('repo'); install('--global');
/// expect(entriesOf(units)).toEqual(['mpm-shadow-prune-global.path', 'mpm-shadow-prune-global.service', 'mpm-shadow-prune-repo.path', 'mpm-shadow-prune-repo.service'])
/// const globalPair = readPair('global'); install('repo'); expect(readPair('global')).toEqual(globalPair)
/// ```
#[test]
fn each_store_gets_a_pair_and_a_second_install_replaces_only_its_own() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    fixture.plant_the_machine_wide_farm();
    let units = fixture.directory.path().join("units-per-store");
    let checkout_path_unit = String::from("mpm-shadow-prune-repo.path");
    let checkout_service_unit = String::from("mpm-shadow-prune-repo.service");
    let machine_wide_path_unit = String::from("mpm-shadow-prune-global.path");
    let machine_wide_service_unit = String::from("mpm-shadow-prune-global.service");
    let four = vec![
        machine_wide_path_unit.clone(),
        machine_wide_service_unit.clone(),
        checkout_path_unit.clone(),
        checkout_service_unit.clone(),
    ];
    let checkout = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        checkout.status.code(),
        Some(0),
        "the checkout's install ends 0: {}",
        text(&checkout.stderr)
    );
    let machine_wide = fixture.run_with_programs(&[
        "service-install",
        "--global",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        machine_wide.status.code(),
        Some(0),
        "the machine-wide install ends 0: {}",
        text(&machine_wide.stderr)
    );
    assert_eq!(
        entries_of(&units),
        four,
        "both stores' pairs are there, and the machine-wide install added its pair to the checkout's"
    );
    let checkout_path =
        fs::read_to_string(units.join(&checkout_path_unit)).expect("read the checkout's path unit");
    let checkout_service = fs::read_to_string(units.join(&checkout_service_unit))
        .expect("read the checkout's service unit");
    let machine_wide_path = fs::read_to_string(units.join(&machine_wide_path_unit))
        .expect("read the machine-wide path unit");
    let machine_wide_service = fs::read_to_string(units.join(&machine_wide_service_unit))
        .expect("read the machine-wide service unit");
    assert!(
        checkout_path.contains(&format!("PathExists={}", fixture.marker().display())),
        "the checkout's path unit watches the checkout's store: {checkout_path}"
    );
    assert!(
        checkout_service.contains(&format!("WorkingDirectory={}", fixture.work().display()))
            && checkout_service.contains("prune --toolchain\n")
            && !checkout_service.contains("--global"),
        "the checkout's service runs the checkout's pass: {checkout_service}"
    );
    assert!(
        machine_wide_path.contains(&format!(
            "PathExists={}",
            fixture.global_store().join("an-install-finished").display()
        )),
        "the machine-wide path unit watches the machine-wide store: {machine_wide_path}"
    );
    assert!(
        machine_wide_service.contains("prune --global --toolchain\n")
            && !machine_wide_service.contains("WorkingDirectory="),
        "the machine-wide service runs the machine-wide pass: {machine_wide_service}"
    );
    let again = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        again.status.code(),
        Some(0),
        "the checkout's second install ends 0: {}",
        text(&again.stderr)
    );
    assert_eq!(
        entries_of(&units),
        vec![
            machine_wide_path_unit.clone(),
            machine_wide_service_unit.clone(),
            checkout_path_unit.clone(),
            checkout_service_unit.clone(),
        ],
        "the checkout's second install replaced its own pair and added no file beside the machine-wide pair"
    );
    assert_eq!(
        fs::read_to_string(units.join(&machine_wide_path_unit))
            .expect("read the machine-wide path unit again"),
        machine_wide_path,
        "the checkout's second install left the machine-wide path unit as it was"
    );
    assert_eq!(
        fs::read_to_string(units.join(&machine_wide_service_unit))
            .expect("read the machine-wide service unit again"),
        machine_wide_service,
        "the checkout's second install left the machine-wide service unit as it was"
    );
    assert!(
        fs::read_to_string(units.join(&checkout_path_unit))
            .expect("read the checkout's path unit again")
            .contains(&format!("PathExists={}", fixture.marker().display())),
        "the checkout's own pair still names the checkout's store"
    );
}

/// What:
/// The control that a second run of one store's install leaves that store's pair again and adds no third file.
/// Why:
/// The command writes the two files a user manager reads for the store the run named,
/// so a person who runs it twice for the same store has one pair and not two.
/// A run that appended a third file,
/// or left a pair whose text names another store,
/// would be the state this holds against.
/// The other store's pair is the subject of a control of its own,
/// `each_store_gets_a_pair_and_a_second_install_replaces_only_its_own`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runOnce('units'); const first = read(...); runOnce('units'); expect(read(...)).toEqual(first); expect(entriesOf('units')).toEqual(['mpm-shadow-prune-repo.path', 'mpm-shadow-prune-repo.service'])
/// ```
#[test]
fn a_second_run_of_one_store_leaves_that_store_s_pair_again() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-again");
    let two = vec![
        String::from("mpm-shadow-prune-repo.path"),
        String::from("mpm-shadow-prune-repo.service"),
    ];
    for run in ["the first", "the second"] {
        let output = fixture.run_with_programs(&[
            "service-install",
            "--no-enable",
            "--unit-directory",
            &units.display().to_string(),
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{run} run of the same store ends 0: {}",
            text(&output.stderr)
        );
        assert_eq!(
            entries_of(&units),
            two,
            "{run} run of the same store leaves the two files and no third"
        );
    }
    let path_unit =
        fs::read_to_string(units.join("mpm-shadow-prune-repo.path")).expect("read the path unit");
    let service_unit = fs::read_to_string(units.join("mpm-shadow-prune-repo.service"))
        .expect("read the service unit");
    assert!(
        path_unit.contains(&format!("PathExists={}", fixture.marker().display())),
        "the pair still names the checkout's store: {path_unit}"
    );
    assert!(
        service_unit.contains("prune --toolchain\n") && !service_unit.contains("--global"),
        "the pair still runs the checkout's pass: {service_unit}"
    );
}

/// What:
/// The control that the install which writes a store's own pair removes what an earlier release wrote at names
/// carrying no store word:
/// its path unit,
/// its service,
/// and the enable link a manager made for that path unit.
/// Why:
/// Releases before this build wrote one pair per account at those two names,
/// and an install that wrote the store's own pair beside them would leave two path units watching two stores'
/// markers with only one of them named from now on.
/// Each removed path is a line of its own in the report,
/// so a person reading the install's output learns what it took away,
/// and the line for the path unit names the store that unit watched,
/// which is this install's own store here.
/// The three files planted here are the text this build's own writer makes for this store's marker,
/// which is the text every release since the pair was first written has made of it;
/// the enable link carries the relative target `systemctl --user enable` writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEarlierPair(units); symlink('../mpm-shadow-prune.path', wants); install('repo')
/// expect(existsSync(join(units, 'mpm-shadow-prune.path'))).toBe(false); expect(stdout).toContain(earlierPathUnit)
/// expect(stdout).toContain(`that pair watched ${store}, which this install's own pair watches from now on`)
/// ```
#[test]
fn a_pair_an_earlier_release_wrote_is_retired_by_the_store_s_own_install() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-retired");
    fs::create_dir_all(&units).expect("make the unit folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    fs::write(
        &earlier_path_unit,
        the_earlier_path_unit_text(&fixture.marker()),
    )
    .expect("plant the path unit an earlier release wrote");
    fs::write(
        &earlier_service_unit,
        the_earlier_service_unit_text(&fixture.repo_scope()),
    )
    .expect("plant the service an earlier release wrote");
    let wants = units.join("default.target.wants");
    fs::create_dir_all(&wants).expect("make the folder `enable` links a unit into");
    let earlier_enable_link = wants.join(THE_EARLIER_PATH_UNIT);
    symlink(
        Path::new("..").join(THE_EARLIER_PATH_UNIT),
        &earlier_enable_link,
    )
    .expect("plant the enable link a manager made for the earlier path unit");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install that retires the earlier pair ends 0: {}",
        text(&output.stderr)
    );
    for (what, path) in [
        ("the earlier path unit", &earlier_path_unit),
        ("the earlier service", &earlier_service_unit),
        (
            "the enable link a manager made for it",
            &earlier_enable_link,
        ),
    ] {
        assert!(
            !path.exists(),
            "{what} is gone from {}: {}",
            units.display(),
            text(&stdout_and_stderr(&output))
        );
        assert!(
            text(&output.stdout).contains(&path.display().to_string()),
            "the report names {what} it removed: {}",
            text(&output.stdout)
        );
    }
    assert!(
        text(&output.stdout).contains(&format!(
            "it watched {}, which this install's own pair watches from now on",
            fixture.store().display()
        )),
        "the line for the retired path unit names the store it watched: {}",
        text(&output.stdout)
    );
    assert!(
        units.join("mpm-shadow-prune-repo.path").is_file()
            && units.join("mpm-shadow-prune-repo.service").is_file(),
        "the store's own pair is written beside the removals: {}",
        text(&stdout_and_stderr(&output))
    );
}

/// What:
/// The control that the line a retirement prints for a pair the other store watched names that store and the command
/// that starts that store's pass again.
/// Why:
/// The pair an earlier release wrote served the one store whose `service-install` ran last,
/// so a checkout's install can retire the machine-wide store's unit,
/// and after that nothing watches the machine-wide store's marker until a person installs its pair.
/// The command the line names has to be the machine-wide one,
/// because `mpm-shadow service-install` without `--global` writes the checkout's pair and leaves that store bare
/// (the second-pass read of `0.2.7-alpha.39`,
/// L1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEarlierPair(units, globalStore); install('repo')
/// expect(stdout).toContain(`that pair watched ${globalStore}, the machine-wide store, and nothing starts its pass again until a person runs \`mpm-shadow service-install -g\``)
/// ```
#[test]
fn the_line_for_a_retired_pair_names_the_store_it_watched_and_that_stores_command() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture
        .directory
        .path()
        .join("units-retired-for-the-machine");
    fs::create_dir_all(&units).expect("make the unit folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    let machine_wide_marker: PathBuf = fixture.global_store().join("an-install-finished");
    fs::write(
        &earlier_path_unit,
        the_earlier_path_unit_text(&machine_wide_marker),
    )
    .expect("plant the machine-wide path unit an earlier release wrote");
    fs::write(
        &earlier_service_unit,
        the_earlier_service_unit_text(&fixture.global_scope()),
    )
    .expect("plant the machine-wide service an earlier release wrote");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install of the checkout's pair ends 0: {}",
        text(&output.stderr)
    );
    for path in [&earlier_path_unit, &earlier_service_unit] {
        assert!(
            !path.exists(),
            "the machine-wide pair is retired by the checkout's install: {}",
            text(&stdout_and_stderr(&output))
        );
    }
    let said: String = text(&output.stdout);
    assert!(
        said.contains(&format!(
            "it watched {}, the machine-wide store, and nothing starts its pass again until a person runs \
             `mpm-shadow service-install -g`",
            fixture.global_store().display()
        )),
        "the line names the store that unit watched and the machine-wide command: {said}"
    );
}

/// What:
/// The control that a file a person changed at one of the earlier names keeps its whole pair where it is,
/// and that the install says so.
/// Why:
/// The retirement judged these names by unlinking them whatever they held,
/// so a service file with a hand-added line was gone with no copy
/// (the second-pass read of `0.2.7-alpha.39`,
/// L2).
/// A path unit and its service are one unit,
/// so this tool's own file of the pair stays with the person's,
/// and the link stays with the pair.
/// No real run has met an edited file here;
/// the fixture is the first to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEarlierPair(units); append('Nice=19\n', service); install('repo')
/// expect(readFileSync(service, 'utf8')).toBe(handEdited); expect(existsSync(pathUnit)).toBe(true)
/// expect(stdout).toContain(`left ${service} where it is`)
/// ```
#[test]
fn a_unit_file_a_person_changed_keeps_its_pair_and_is_named() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-hand-edited");
    fs::create_dir_all(&units).expect("make the unit folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    fs::write(
        &earlier_path_unit,
        the_earlier_path_unit_text(&fixture.marker()),
    )
    .expect("plant the path unit an earlier release wrote");
    let hand_edited: String = format!(
        "{}Nice=19\n",
        the_earlier_service_unit_text(&fixture.repo_scope())
    );
    fs::write(&earlier_service_unit, &hand_edited)
        .expect("plant the service a person added a line to");
    let wants = units.join("default.target.wants");
    fs::create_dir_all(&wants).expect("make the folder `enable` links a unit into");
    let earlier_enable_link = wants.join(THE_EARLIER_PATH_UNIT);
    symlink(
        Path::new("..").join(THE_EARLIER_PATH_UNIT),
        &earlier_enable_link,
    )
    .expect("plant the enable link a manager made for the earlier path unit");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install ends 0 with a person's file at the earlier name: {}",
        text(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&earlier_service_unit).expect("the edited file is still there"),
        hand_edited,
        "the line the person added is still there, byte for byte"
    );
    assert!(
        earlier_path_unit.is_file(),
        "the path unit of the pair stays with the file the person edited"
    );
    assert!(
        fs::symlink_metadata(&earlier_enable_link).is_ok(),
        "the link stays with the unit it enables"
    );
    let said: String = text(&output.stdout);
    assert!(
        said.contains(&format!(
            "left {} where it is",
            earlier_service_unit.display()
        )),
        "the report names the file it left: {said}"
    );
    assert!(
        said.contains(&format!("left {} where it is", earlier_path_unit.display())),
        "the report names this tool's own file of the pair as left too: {said}"
    );
}

/// What:
/// The control that a path unit which is a link into a person's dotfiles folder stays there,
/// with the file it points at and the service of its pair.
/// Why:
/// The retirement followed the name and unlinked whatever stood at it,
/// and the second-pass read staged exactly this state:
/// a path unit that was a link into a dotfiles folder,
/// reported as retired
/// (L2).
/// `fs::write` makes a plain file,
/// so a link at that name was never an earlier release's writing,
/// and the person's own arrangement is theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(dotfiles, 'cleanup.path'), earlierPathText); symlinkSync(that, pathUnit); install('repo')
/// expect(lstatSync(pathUnit).isSymbolicLink()).toBe(true); expect(existsSync(join(dotfiles, 'cleanup.path'))).toBe(true)
/// ```
#[test]
fn a_path_unit_that_is_a_link_into_a_dotfiles_folder_is_kept_and_named() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-dotfiles-link");
    fs::create_dir_all(&units).expect("make the unit folder");
    let dotfiles = fixture.directory.path().join("dotfiles");
    fs::create_dir_all(&dotfiles).expect("make the person's dotfiles folder");
    let in_dotfiles = dotfiles.join("cleanup.path");
    fs::write(&in_dotfiles, the_earlier_path_unit_text(&fixture.marker()))
        .expect("plant the unit the person keeps in their dotfiles folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    symlink(&in_dotfiles, &earlier_path_unit)
        .expect("plant the link a person made from the unit folder into their dotfiles folder");
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    fs::write(
        &earlier_service_unit,
        the_earlier_service_unit_text(&fixture.repo_scope()),
    )
    .expect("plant the service an earlier release wrote");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install ends 0 with a link at the earlier name: {}",
        text(&output.stderr)
    );
    assert!(
        fs::symlink_metadata(&earlier_path_unit).is_ok(),
        "the link itself stays where the person put it"
    );
    assert!(
        in_dotfiles.is_file(),
        "the file it points at stays in the dotfiles folder"
    );
    assert!(
        earlier_service_unit.is_file(),
        "the service of its pair stays with it"
    );
    let said: String = text(&output.stdout);
    assert!(
        said.contains(&format!("left {} where it is", earlier_path_unit.display())),
        "the report names the link it left: {said}"
    );
}

/// What:
/// The control that a link a person made at the earlier path unit's name stays while the pair it sits beside goes.
/// Why:
/// The link this tool may remove is the one `enable` made for the earlier path unit in its own folder,
/// and a link pointing anywhere else is a person's arrangement.
/// The pair itself is this tool's writing,
/// so it goes,
/// and only the link stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEarlierPair(units); symlinkSync(elsewhere, wants); install('repo')
/// expect(existsSync(pathUnit)).toBe(false); expect(lstatSync(wantsLink).isSymbolicLink()).toBe(true); expect(stdout).toContain('points somewhere other than')
/// ```
#[test]
fn a_link_a_person_made_at_the_earlier_path_units_name_stays() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-a-persons-link");
    fs::create_dir_all(&units).expect("make the unit folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    fs::write(
        &earlier_path_unit,
        the_earlier_path_unit_text(&fixture.marker()),
    )
    .expect("plant the path unit an earlier release wrote");
    fs::write(
        &earlier_service_unit,
        the_earlier_service_unit_text(&fixture.repo_scope()),
    )
    .expect("plant the service an earlier release wrote");
    let someone_elses = fixture.directory.path().join("someone-elses.path");
    fs::write(&someone_elses, b"[Path]\n").expect("plant the unit the person's link points at");
    let wants = units.join("default.target.wants");
    fs::create_dir_all(&wants).expect("make the folder `enable` links a unit into");
    let earlier_enable_link = wants.join(THE_EARLIER_PATH_UNIT);
    symlink(&someone_elses, &earlier_enable_link)
        .expect("plant the link the person made for another unit");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install ends 0 with a person's link at the earlier name: {}",
        text(&output.stderr)
    );
    assert!(
        !earlier_path_unit.exists() && !earlier_service_unit.exists(),
        "the pair this tool wrote goes: {}",
        text(&stdout_and_stderr(&output))
    );
    assert!(
        fs::symlink_metadata(&earlier_enable_link).is_ok(),
        "the link the person made stays where it is"
    );
    let said: String = text(&output.stdout);
    assert!(
        said.contains(&format!(
            "left {} where it is",
            earlier_enable_link.display()
        )),
        "the report names the link it left: {said}"
    );
}

/// What:
/// The control that a removal which fails makes the install refuse in words,
/// with the store's own pair already written and nothing enabled.
/// Why:
/// The pair is written before the earlier one goes,
/// so a removal that fails leaves this store's own pair on disk,
/// names the path that stayed with the kernel's own words for it,
/// and ends 1 before anything is enabled.
/// The enable link goes first,
/// so the one state that refuses a removal and nothing before it is a link the run may not unlink:
/// the unit folder is there and writable,
/// the earlier pair is written inside it,
/// and the `default.target.wants` folder that holds the link is one this account may read and not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEarlierPair(units); symlink('../mpm-shadow-prune.path', wants); chmodSync(wants, 0o500); const output = install('repo'); chmodSync(wants, 0o755)
/// expect(output.status.code).not.toBe(0); expect(output.stderr).toContain('Permission denied'); expect(existsSync(join(units, 'mpm-shadow-prune-repo.path'))).toBe(true)
/// ```
#[test]
fn an_earlier_pair_that_cannot_be_removed_makes_the_install_refuse() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-stuck-earlier-pair");
    fs::create_dir_all(&units).expect("make the unit folder");
    let earlier_path_unit = units.join(THE_EARLIER_PATH_UNIT);
    let earlier_service_unit = units.join(THE_EARLIER_SERVICE_UNIT);
    fs::write(
        &earlier_path_unit,
        the_earlier_path_unit_text(&fixture.marker()),
    )
    .expect("plant the path unit an earlier release wrote");
    fs::write(
        &earlier_service_unit,
        the_earlier_service_unit_text(&fixture.repo_scope()),
    )
    .expect("plant the service an earlier release wrote");
    let wants = units.join("default.target.wants");
    fs::create_dir_all(&wants).expect("make the folder `enable` links a unit into");
    let stuck = wants.join(THE_EARLIER_PATH_UNIT);
    symlink(Path::new("..").join(THE_EARLIER_PATH_UNIT), &stuck)
        .expect("plant the enable link a manager made for the earlier path unit");
    // What: the wants folder with no write bit, which is the one state where the first removal of the three fails.
    // Why: unlinking a name needs write permission on the folder that holds it, so the pair inside the unit folder is
    //  written and the link beside it cannot go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(wants, 0o500)
    // ```
    fs::set_permissions(&wants, fs::Permissions::from_mode(0o500))
        .expect("make the wants folder one this account may read and not write");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    // What: the folder's write bit back, so the fixture's own removal can empty it.
    // Why: a folder nobody may write to cannot be emptied by the disposable tree's teardown either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(wants, 0o755)
    // ```
    fs::set_permissions(&wants, fs::Permissions::from_mode(0o755))
        .expect("make the wants folder writable again");
    assert_ne!(
        output.status.code(),
        Some(0),
        "an earlier pair that cannot be removed refuses the install: {}",
        text(&output.stdout)
    );
    let said = text(&output.stderr);
    assert!(
        said.contains(&stuck.display().to_string()),
        "the sentence names the path that stayed: {said}"
    );
    assert!(
        said.contains("Permission denied"),
        "the sentence carries the kernel's own words: {said}"
    );
    assert!(
        units.join("mpm-shadow-prune-repo.path").is_file()
            && units.join("mpm-shadow-prune-repo.service").is_file(),
        "the store's own pair was written before the removal was tried: {}",
        text(&stdout_and_stderr(&output))
    );
}

/// What:
/// The control that each of the three settings carries a store's and a checkout's path through the characters the
/// unit grammar reads.
/// Why:
/// A path with a space,
/// a percent sign,
/// a double quote,
/// a backslash or a dollar sign is a path an account may have,
/// and a unit file that carried it raw would split a command into two words or expand a specifier that is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [name, character] of THE_FIVE) { fixture = withNames(`data${character}`, `work${character}`); ... expect(pathUnit).toContain(`PathExists=${asASingleValue(marker)}`) ... }
/// ```
#[test]
fn each_setting_carries_a_path_through_the_characters_the_unit_grammar_reads() {
    for (name, character) in THE_FIVE_CHARACTERS_A_UNIT_GRAMMAR_READS {
        let fixture = Fixture::with_names(
            &format!("data{character}here"),
            &format!("work{character}here"),
        );
        fixture.plant_the_exposure_link();
        let units = fixture.directory.path().join(format!("units{character}"));
        let output = fixture.run(&[
            "service-install",
            "--no-enable",
            "--unit-directory",
            &units.display().to_string(),
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "a {name} in the store's and the checkout's path is written and not refused: {}",
            text(&output.stderr)
        );
        let path_unit = fs::read_to_string(units.join("mpm-shadow-prune-repo.path"))
            .expect("read the path unit");
        let service_unit = fs::read_to_string(units.join("mpm-shadow-prune-repo.service"))
            .expect("read the service unit");
        let marker = as_a_single_value_carries_it(&fixture.marker().display().to_string());
        let checkout = as_a_single_value_carries_it(&fixture.work().display().to_string());
        let program = as_a_command_word_carries_it(
            &fixture
                .work()
                .join(".cache")
                .join("toolchain-bin")
                .join("mpm-shadow")
                .display()
                .to_string(),
        );
        assert!(
            path_unit.contains(&format!("PathExists={marker}\n")),
            "{name}: `PathExists=` carries the store's path as its own grammar reads it: {path_unit}"
        );
        assert!(
            service_unit.contains(&format!("WorkingDirectory={checkout}\n")),
            "{name}: `WorkingDirectory=` carries the checkout's path as its own grammar reads it: {service_unit}"
        );
        assert!(
            service_unit.contains(&format!("ExecStart={program} prune --toolchain\n")),
            "{name}: `ExecStart=` carries the program's path as one quoted word: {service_unit}"
        );
    }
}

/// What:
/// The control that a path a unit file cannot carry is refused before any file is written,
/// in one sentence naming the path and the character.
/// Why:
/// A line break ends a setting's value and no quoting carries it into a single-value setting,
/// so a store or checkout whose name holds one has no unit file this tool can write,
/// and a file written without the whole path would start the pass somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).not.toBe(0); expect(stderr).toContain('a line break'); expect(existsSync(pathUnit)).toBe(false)
/// ```
#[test]
fn a_path_a_unit_file_cannot_carry_is_refused_before_a_file_is_written() {
    let fixture = Fixture::with_names("data\nhere", "work\nhere");
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units-line-break");
    let output = fixture.run(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "a line break in the path refuses the command: {}",
        text(&output.stdout)
    );
    let said = text(&output.stderr);
    assert!(
        said.contains("line break"),
        "the sentence names the character it cannot carry: {said}"
    );
    assert!(
        said.contains("data") && said.contains("here"),
        "the sentence names the path it cannot carry: {said}"
    );
    assert!(
        !units.join("mpm-shadow-prune-repo.path").exists()
            && !units.join("mpm-shadow-prune-repo.service").exists(),
        "no unit file is written for a path the grammar cannot carry: {said}"
    );
}

/// What:
/// The control that the two unit texts hold what the answer names and type no number.
/// Why:
/// The path unit names the marker it watches,
/// the service holds `Type=oneshot` and the command the scope needs,
/// and a duration,
/// a burst or a limit typed into either file would be a number this build chose for a manager
/// that already holds a default for it
/// (the container record of 2026-12-04 shows the manager's own 5 starts in 10 s and 200 triggers in 2 s).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathUnit).toContain(`PathExists=${store}/an-install-finished`);
/// expect(serviceUnit).toContain('Type=oneshot');
/// expect(stripped).not.toMatch(/\d/);
/// ```
#[test]
fn the_units_of_a_checkout_name_its_marker_and_its_command_and_type_no_number() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let units = fixture.directory.path().join("units");
    let output = fixture.run(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "`service-install --no-enable` writes the two units: {}",
        text(&output.stderr)
    );
    let path_unit = fs::read_to_string(units.join("mpm-shadow-prune-repo.path"))
        .expect("read the path unit the command wrote");
    let service_unit = fs::read_to_string(units.join("mpm-shadow-prune-repo.service"))
        .expect("read the service unit the command wrote");
    assert!(
        path_unit.contains(&format!("PathExists={}", fixture.marker().display())),
        "the path unit watches the marker the install leaves: {path_unit}"
    );
    assert!(path_unit.contains("[Path]"), "{path_unit}");
    assert!(
        path_unit.contains("WantedBy=default.target"),
        "the path unit carries the [Install] section `enable` reads: {path_unit}"
    );
    assert!(service_unit.contains("[Service]"), "{service_unit}");
    assert!(
        service_unit.contains("Type=oneshot"),
        "the pass runs once and the unit ends with it: {service_unit}"
    );
    assert!(
        service_unit.contains(&format!(
            "ExecStart={} prune --toolchain",
            as_a_command_word_carries_it(&fixture.exposure_link().display().to_string())
        )),
        "the service runs the store's own prune from the farm link, written as a command line's word: {service_unit}"
    );
    assert!(
        service_unit.contains(&format!("WorkingDirectory={}", fixture.work().display())),
        "a checkout's pass starts where the plan is: {service_unit}"
    );
    assert!(
        service_unit.ends_with(AFTER_SUCCESS),
        "only the successful service resets its own start count: {service_unit}"
    );
    let pairs = the_pairs_a_unit_text_interpolates(&fixture, &units);
    for (name, unit) in [
        ("the path unit", &path_unit),
        ("the service unit", &service_unit),
    ] {
        let stripped = without_the_fixtures_paths(unit, &pairs);
        let typed: String = stripped
            .chars()
            .filter(|character| return character.is_ascii_digit())
            .collect();
        assert!(
            typed.is_empty(),
            "{name} types the number(s) {typed:?}, and the manager already holds a default for every limit: {stripped}"
        );
    }
}

/// What:
/// The control that a machine-wide install's two units name the machine-wide store and no checkout.
/// Why:
/// The record leaves the scope undecided for a machine with no checkout,
/// and the proposal this build takes runs `prune --global --toolchain` there:
/// a plain `prune --toolchain` started from `/` finds no plan and refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceUnit).toContain('prune --global --toolchain');
/// expect(serviceUnit).not.toContain('WorkingDirectory=');
/// ```
#[test]
fn the_units_of_the_machine_wide_scope_name_that_store_and_no_checkout() {
    let fixture = Fixture::new();
    fixture.plant_the_machine_wide_farm();
    let units = fixture.directory.path().join("global-units");
    let output = fixture.run(&[
        "service-install",
        "--global",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "`service-install --global --no-enable` writes the two units: {}",
        text(&output.stderr)
    );
    let path_unit = fs::read_to_string(units.join("mpm-shadow-prune-global.path"))
        .expect("read the machine-wide path unit");
    let service_unit = fs::read_to_string(units.join("mpm-shadow-prune-global.service"))
        .expect("read the machine-wide service unit");
    assert!(
        path_unit.contains(&format!(
            "PathExists={}",
            fixture.global_store().join("an-install-finished").display()
        )),
        "the machine-wide path unit watches the machine-wide store's marker: {path_unit}"
    );
    assert!(
        service_unit.contains(&format!(
            "ExecStart={} prune --global --toolchain",
            as_a_command_word_carries_it(
                &fixture
                    .global_store()
                    .join("exposure")
                    .join("mpm-shadow")
                    .display()
                    .to_string()
            )
        )),
        "the machine-wide pass names its own scope, written as a command line's word: {service_unit}"
    );
    assert!(
        !service_unit.contains("WorkingDirectory="),
        "a machine with no checkout has no folder to start in: {service_unit}"
    );
    assert!(
        service_unit.ends_with(AFTER_SUCCESS),
        "only the successful service resets its own start count: {service_unit}"
    );
    let pairs = the_pairs_a_unit_text_interpolates(&fixture, &units);
    for (name, unit) in [
        ("the machine-wide path unit", &path_unit),
        ("the machine-wide service unit", &service_unit),
    ] {
        let stripped = without_the_fixtures_paths(unit, &pairs);
        let typed: String = stripped
            .chars()
            .filter(|character| return character.is_ascii_digit())
            .collect();
        assert!(
            typed.is_empty(),
            "{name} types the number(s) {typed:?}: {stripped}"
        );
    }
}

/// What:
/// The control that the command asks the manager to enable the path unit and then to start it,
/// with no reload of the manager between the two calls.
/// Why:
/// The record's own words are that the command "enables its unit without a reload of the manager" /// (line 8357),
/// and the container run of 2026-12-04 showed `enable --now` reloads while `enable --no-reload` followed by
/// `start` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(log).toBe('--user --no-ask-password enable --no-reload mpm-shadow-prune-repo.path\n--user --no-ask-password start mpm-shadow-prune-repo.path\n');
/// ```
#[test]
fn the_command_enables_the_path_unit_and_starts_it_with_no_reload() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    let log = fixture.write_stand_in_systemctl(0, "the stand-in agreed");
    let units = fixture.directory.path().join("units");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the command ends 0 when the stand-in agrees: {}",
        text(&output.stderr)
    );
    let asked = fs::read_to_string(&log).expect("read what the stand-in was asked");
    assert_eq!(
        asked,
        "--user --no-ask-password enable --no-reload mpm-shadow-prune-repo.path\n\
         --user --no-ask-password start mpm-shadow-prune-repo.path\n",
        "the command asks for the path unit twice and never for a reload: {asked}"
    );
}

/// What:
/// The control that a manager which refuses makes the command refuse in words and end non-zero.
/// Why:
/// The record says the command "refuses with words where no user manager answers" (line 8358),
/// so a machine with no manager gets a sentence and a status rather than a promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).not.toBe(0);
/// expect(stderr).toContain('systemctl');
/// expect(stderr).toContain('the stand-in refused');
/// ```
#[test]
fn a_manager_that_refuses_makes_the_command_refuse_in_words() {
    let fixture = Fixture::new();
    fixture.plant_the_exposure_link();
    fixture.write_stand_in_systemctl(1, "the stand-in refused");
    let units = fixture.directory.path().join("units");
    let output = fixture.run_with_programs(&[
        "service-install",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "the command ends non-zero when the manager refuses: {}",
        text(&stdout_and_stderr(&output))
    );
    let said = text(&output.stderr);
    assert!(
        said.contains("systemctl"),
        "the refusal names the manager it asked: {said}"
    );
    assert!(
        said.contains("the stand-in refused"),
        "the refusal carries the manager's own words: {said}"
    );
}

/// What:
/// The control that the command refuses when the farm link its unit names is not a file.
/// Why:
/// `ExecStart=` may never name a build folder or a path that is not there:
/// a unit written that way fails on every trigger,
/// and the person who enabled it learns of it from the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).not.toBe(0);
/// expect(stderr).toContain(exposureLink);
/// ```
#[test]
fn the_command_refuses_when_the_farm_link_is_not_there() {
    let fixture = Fixture::new();
    let units = fixture.directory.path().join("units");
    let output = fixture.run(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "the command refuses a farm link that is not a file: {}",
        text(&output.stdout)
    );
    let said = text(&output.stderr);
    assert!(
        said.contains(&fixture.exposure_link().display().to_string()),
        "the refusal names the path the unit would have run: {said}"
    );
}

/// What:
/// The control that the refusal for a farm link that is not there names the install of the scope the command was
/// asked for:
/// `mpm-shadow install -g` for the machine-wide store,
/// and `mpm-shadow install` for a checkout's.
/// Why:
/// The sentence read the same in both scopes until this round,
/// and for the machine-wide store the command it named is not one that makes that link:
/// a person who typed it met the same refusal again,
/// or exited 2 outside every checkout
/// (the second-pass read of `0.2.7-alpha.39`,
/// M1).
/// The program's other refusals spell the scope in the command they name,
/// and `the_command` is the one builder that spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const global = install(['--global']); expect(global.stderr).toContain('mpm-shadow install -g')
/// const repo = install([]); expect(repo.stderr).toContain('mpm-shadow install')
/// ```
#[test]
fn a_refusal_of_a_missing_farm_link_names_the_install_of_the_runs_own_scope() {
    let fixture = Fixture::new();
    let units = fixture.directory.path().join("units-no-farm");
    let global = fixture.run(&[
        "service-install",
        "--global",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_ne!(
        global.status.code(),
        Some(0),
        "a machine-wide install with no farm link refuses: {}",
        text(&global.stdout)
    );
    let said = text(&global.stderr);
    assert!(
        said.contains("mpm-shadow install -g"),
        "the machine-wide refusal names the command that makes the machine-wide link: {said}"
    );
    let repo = fixture.run(&[
        "service-install",
        "--no-enable",
        "--unit-directory",
        &units.display().to_string(),
    ]);
    assert_ne!(
        repo.status.code(),
        Some(0),
        "a checkout's install with no farm link refuses: {}",
        text(&repo.stdout)
    );
    let said_in_a_checkout: String = text(&repo.stderr);
    assert!(
        said_in_a_checkout.contains("mpm-shadow install"),
        "the checkout's refusal names the install of its own scope: {said_in_a_checkout}"
    );
    assert!(
        !said_in_a_checkout.contains(" -g"),
        "the checkout's refusal names no scope word: {said_in_a_checkout}"
    );
}

/// What:
/// Both streams of a finished command as one text,
/// which is what an arm whose sentence may reach either stream reads.
/// Why:
/// A command's failure sentence goes to standard error and a report goes to standard output,
/// and an arm that asserts "the command said" should not depend on which one carried it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdoutAndStderr(output: Output): Buffer { return Buffer.concat([output.stdout, output.stderr]) }
/// ```
fn stdout_and_stderr(output: &Output) -> Vec<u8> {
    let mut both: Vec<u8> = output.stdout.clone();
    both.extend_from_slice(&output.stderr);
    return both;
}

/// What:
/// The control that `install` leaves the marker where its install step ends.
/// Why:
/// The answer's words are "`install` writes the marker file when it ends,
/// and starts nothing",
/// and the store is where the pass looks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(marker)).toBe(true);
/// ```
#[test]
fn install_leaves_the_marker_at_the_end_of_its_install_step() {
    let fixture = Fixture::new();
    fixture.use_the_empty_plan();
    let output = fixture.run(&["install"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the install that converges nothing ends 0: {}",
        text(&output.stderr)
    );
    assert!(
        fixture.marker().is_file(),
        "the install left the marker at {}: {}",
        fixture.marker().display(),
        text(&stdout_and_stderr(&output))
    );
}

/// What:
/// The control that neither `--lockfile-only` arm of `install` leaves a marker.
/// Why:
/// Such a run installs nothing,
/// so a pass that started from its marker would judge a store nothing changed;
/// the record says only that "`install` writes the marker file when it ends",
/// and this is the reading this build takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(marker)).toBe(false);
/// ```
#[test]
fn neither_lockfile_only_arm_leaves_a_marker() {
    let fixture = Fixture::new();
    fixture.use_the_empty_plan();
    // The resolving arm writes the lock; the offline arm rewrites the lock it finds.
    let written = fixture.run(&["install", "--lockfile-only"]);
    assert_eq!(
        written.status.code(),
        Some(0),
        "the resolving arm ends 0: {}",
        text(&written.stderr)
    );
    assert!(
        !fixture.marker().exists(),
        "`install --lockfile-only` installed nothing, so it leaves no marker: {}",
        text(&stdout_and_stderr(&written))
    );
    let offline = fixture.run(&["install", "--lockfile-only", "--offline"]);
    assert_eq!(
        offline.status.code(),
        Some(0),
        "the offline arm ends 0: {}",
        text(&offline.stderr)
    );
    assert!(
        !fixture.marker().exists(),
        "`install --lockfile-only --offline` installed nothing, so it leaves no marker: {}",
        text(&stdout_and_stderr(&offline))
    );
}

/// What:
/// The control that an install whose marker cannot be written says one line naming the folder and ends non-zero.
/// Why:
/// A miss in silence would hide that no pass will run on that account,
/// and the run that cannot record its lock's line already ends this way
/// (`package/mpm-shadow/cli/README.md`,
/// the paragraph on the lock record).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).not.toBe(0);
/// expect(stderr).toContain(marker);
/// expect(stderr).toContain('Is a directory');
/// ```
#[test]
fn an_install_that_cannot_leave_the_marker_names_it_and_ends_non_zero() {
    let fixture = Fixture::new();
    fixture.use_the_empty_plan();
    // A directory at the marker's own path is the one state that refuses the write and nothing before it:
    // the store is there and writable, and only this name cannot become a file.
    fs::create_dir_all(fixture.marker()).expect("plant a directory where the marker goes");
    let output = fixture.run(&["install"]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "an install that could not leave the marker ends non-zero: {}",
        text(&output.stdout)
    );
    let said = text(&output.stderr);
    assert!(
        said.contains(&fixture.marker().display().to_string()),
        "the sentence names the marker it could not write: {said}"
    );
    assert!(
        said.contains("Is a directory"),
        "the sentence carries the kernel's own words: {said}"
    );
}

/// What:
/// The control that the pass removes the marker before it deletes anything.
/// Why:
/// The answer's words are "The pass removes the file first,
/// then cleans",
/// and the report is where a person sees the order:
/// the first path a run names is the marker it removed,
/// and everything the run deleted comes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lines[0]).toContain('an-install-finished');
/// expect(existsSync(marker)).toBe(false);
/// expect(existsSync(versionDirectory)).toBe(false);
/// ```
#[test]
fn the_pass_removes_the_marker_before_it_deletes_a_version() {
    let fixture = Fixture::new();
    fixture.git_init();
    fixture.plant_a_version_no_lock_names();
    fixture.plant_the_marker();
    let output = fixture.run(&["prune", "--toolchain"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the pass ends 0: {}",
        text(&output.stderr)
    );
    let printed = text(&output.stdout);
    let lines: Vec<&str> = printed.lines().collect();
    // What: the marker's own line, which is the first path the run names.
    // Why: the answer's words are that the pass removes the file first and then cleans, so the marker is the first
    //  path in the report and every other path it names stands after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lines[0]).toContain(marker)
    // ```
    assert!(
        lines
            .first()
            .is_some_and(|line| return line.contains(&fixture.marker().display().to_string())),
        "the marker is the first path the run names: {printed}"
    );
    assert!(
        !fixture.marker().exists(),
        "the pass removed the marker: {printed}"
    );
    // What: the version's own deletion, asserted only for its place in the report and not for its happening.
    // Why: a cleanup pass keeps a version a running process holds, and one that hides what it runs keeps a version
    //  born while it ran
    //  (`src/toolchain/prune_cargo/what_the_running_processes_hold.rs`, the owner's rule of 2026-11-29).
    //  In a suite that runs this binary's controls side by side, a sibling control's process can keep the version,
    //  which is the product behaving correctly and not this control's subject;
    //  the version's own deletion is the subject of the crate's controls of the cleanup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of lines.slice(1)) expect(line).toContain(store)
    // if (lines.some((line) => line.includes(version))) expect(lines.indexOf(versionLine)).toBeGreaterThan(0)
    // ```
    for line in &lines[1..] {
        assert!(
            line.starts_with("deleted "),
            "every later line of the report names a path the run deleted: {printed}"
        );
    }
}

/// What:
/// The control that a pass that refuses after removing the marker leaves none.
/// Why:
/// This is what the removal's order costs,
/// and it is the state the README has to state:
/// nothing starts that pass again until the next install leaves a marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code).not.toBe(0);
/// expect(existsSync(marker)).toBe(false);
/// ```
#[test]
fn a_pass_that_refuses_leaves_no_marker() {
    let fixture = Fixture::new();
    fixture.git_init();
    fixture.plant_the_marker();
    let absent = fixture
        .directory
        .path()
        .join("a-lock-that-is-not-there.json");
    let output = fixture.run(&[
        "prune",
        "--toolchain",
        "--lock",
        &absent.display().to_string(),
    ]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "a `--lock` file that is not there refuses the pass: {}",
        text(&output.stdout)
    );
    assert!(
        !fixture.marker().exists(),
        "the marker went before the refusal, so nothing starts this pass again: {}",
        text(&stdout_and_stderr(&output))
    );
}

/// What:
/// The control that a `--dry-run` pass names the marker it would remove and removes nothing.
/// Why:
/// A read-only verb writes nothing
/// (`package/mpm-shadow/cli/README.md`,
/// the paragraph on the lock record),
/// and a person asking what a pass would delete has to be told about the marker too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lines[0]).toContain('would delete');
/// expect(lines[0]).toContain('an-install-finished');
/// expect(existsSync(marker)).toBe(true);
/// ```
#[test]
fn a_dry_run_names_the_marker_and_removes_nothing() {
    let fixture = Fixture::new();
    fixture.git_init();
    fixture.plant_a_version_no_lock_names();
    let version = fixture
        .store()
        .join("cargo")
        .join("monochromatic-old")
        .join("0.1.0");
    fixture.plant_the_marker();
    let output = fixture.run(&["prune", "--toolchain", "--dry-run"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the dry run ends 0: {}",
        text(&output.stderr)
    );
    let printed = text(&output.stdout);
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines
            .first()
            .is_some_and(|line| return line.contains("would delete")
                && line.contains(&fixture.marker().display().to_string())),
        "the first line names the marker it would remove: {printed}"
    );
    assert!(
        fixture.marker().is_file(),
        "a dry run removes no marker: {printed}"
    );
    assert!(version.is_dir(), "a dry run removes no version: {printed}");
}

/// What:
/// The control that `prune --managers` leaves the marker.
/// Why:
/// Only the toolchain pass cleans a store;
/// a manager retirement deletes packages and never the file that says a store changed,
/// so a `--managers` run must leave the next pass its trigger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(marker)).toBe(true);
/// ```
#[test]
fn the_manager_pass_leaves_the_marker() {
    let fixture = Fixture::new();
    fixture.git_init();
    fixture.sign_lock();
    fixture.plant_the_marker();
    let output = fixture.run(&["prune", "--managers"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the manager pass ends 0: {}",
        text(&output.stderr)
    );
    assert!(
        fixture.marker().is_file(),
        "`prune --managers` leaves the marker for the pass that cleans a store: {}",
        text(&stdout_and_stderr(&output))
    );
}

/// What:
/// The control that a store holding the marker does not read that file as a tool folder.
/// Why:
/// The pass names every tool folder no lock it reads names,
/// and the marker is a file at the store's root:
/// a run that read it as a folder would tell a person about a tool they do not have,
/// and a tool id that became that name would collide with the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout + stderr).not.toContain('names the tool folder');
/// ```
#[test]
fn the_pass_does_not_read_the_marker_as_a_tool_folder() {
    let fixture = Fixture::new();
    fixture.git_init();
    fixture.plant_the_marker();
    let output = fixture.run(&["prune", "--toolchain", "--dry-run"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the dry run over a store holding only the marker ends 0: {}",
        text(&output.stderr)
    );
    let said = text(&stdout_and_stderr(&output));
    assert!(
        !said.contains("names the tool folder"),
        "no line calls the marker a tool folder: {said}"
    );
    assert!(
        said.contains(&fixture.marker().display().to_string()),
        "and the run still names the marker it would remove: {said}"
    );
}

/// The binary's own help,
/// so a verb this file names but the grammar lost fails here first.
#[test]
fn the_grammar_offers_the_command_that_installs_the_units() {
    let fixture = Fixture::new();
    let output = fixture.run(&["--help"]);
    let help = text(&output.stdout);
    assert!(
        help.lines()
            .any(|line| return line.split_whitespace().next() == Some("service-install")),
        "`--help` lists the command that writes and enables the units:\n{help}"
    );
}
