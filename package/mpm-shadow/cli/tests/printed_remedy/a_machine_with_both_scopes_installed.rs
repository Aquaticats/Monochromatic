//! What:
//! The fixture the printed-remedy tests build:
//! a disposable home laid out the way this machine's is,
//! with a machine-global plan and lock,
//! a repository worktree with its own plan and lock,
//! and the installed copies a machine that ran both installs holds.
//! Why:
//! The printed sentences are about state a person reaches from a fresh shell,
//! so a test must produce that state rather than write half of it by hand.
//! The versions:
//! the demo tool is installed at `INSTALLED`,
//! and the lock pins `LOCKED`,
//! so the warning and the command that clears it are the real ones.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/a_machine_with_both_scopes_installed.ts
//! export class Machine {
//!   static new(): Machine;
//!   installGlobal(): Output;
//!   installRepo(): Output;
//!   shell(line: string, place: Place): Output;
//! }
//! ```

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

use mpm_shadow::toolchain::archive_staging::COMPLETE_MARKER;
use mpm_shadow::toolchain::launcher::record_path;
use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
use mpm_shadow::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    ScopeKind,
};

use crate::{
    INSTALLED,
    LOCKED,
    TOOL_ID,
};

/// The bin the fixture's demo tool declares.
pub(super) const DEMO_BIN: &str = "tool";

/// The program every machine-global sentence names,
/// the name the scope's install links in its exposure farm.
pub(super) const SHADOW_PROGRAM: &str = "mpm-shadow";

/// The programs every shell has,
/// after the scope's own directories.
const SYSTEM_PATH: &str = "/usr/bin:/bin";

/// What:
/// The variable that names the directory a run reads as this account's process table,
/// and the name of the folder inside the fixture that such a run reads.
/// Why:
/// The prune keeps every copy a process that hides what it runs may have opened,
/// so every command this fixture runs through a shell hands the prune a table the fixture owns;
/// a named table that exists and holds nothing names no process and keeps nothing,
/// and the folder has to exist,
/// because one this run cannot list keeps every copy.
/// The variable's name is spelled here as well as in the crate because an integration test links the library
/// without its test-only items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const A_TABLE_A_CONTROL_NAMES = 'MPM_SHADOW_TEST_PROCESS_TABLE';
/// export const A_TABLE_THAT_NAMES_NO_PROCESS = 'a-table-that-names-no-process';
/// ```
pub(super) const A_TABLE_A_CONTROL_NAMES: &str = "MPM_SHADOW_TEST_PROCESS_TABLE";

/// The name of the folder inside the fixture that stands for this account's process table.
pub(super) const A_TABLE_THAT_NAMES_NO_PROCESS: &str = "a-table-that-names-no-process";

/// The repository-published tool the fixture's machine-global plan declares,
/// a crate of this repository so the older-lock warning applies to it.
const DEMO_CRATE: &str = "monochromatic-demo-tool";

/// The id the repository plan gives `mpm-shadow`,
/// the row whose postinstall link makes `mpm` this tool in a worktree.
const SHADOW_ID: &str = "mpm-shadow";

/// The postinstall directory of the repository plan's `mpm-shadow` row:
/// the one a worktree's `PATH` holds,
/// so `mpm` there is the shadow.
const SHADOW_LINK_DIR: &str = ".cache/mpm-shadow-bin";

/// What:
/// A disposable home laid out the way this machine's is:
/// a machine-global plan and lock,
/// a repository worktree with its own plan and lock,
/// and the installed copies a machine that ran both installs holds.
/// Why:
/// The printed sentences are about state a person reaches from a fresh shell,
/// so the test must produce that state rather than write half of it by hand.
/// The versions:
/// the demo tool is installed at `INSTALLED`,
/// and the lock pins `LOCKED`,
/// so the warning and the command that clears it are the real ones.
pub(super) struct Machine {
    directory: tempfile::TempDir,
}

/// Which scope's directories a fresh shell in the fixture has on `PATH`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Place {
    /// The worktree:
    /// the exposure farm and the postinstall link directory the plan declares.
    Repo,
    /// The machine:
    /// the global exposure farm and the global postinstall link directory.
    Global,
}

impl Machine {
    /// The machine with both plans,
    /// both locks and every installed copy in place.
    pub(super) fn new() -> Machine {
        let machine = Machine {
            directory: tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))
                .expect("make a fixture root"),
        };
        fs::create_dir_all(machine.global_config()).expect("make the global config directory");
        fs::create_dir_all(machine.repo()).expect("make the worktree");
        fs::create_dir_all(machine.the_table_it_reads())
            .expect("make the process table the fixture owns");
        machine.write_global_plan(LOCKED);
        fs::write(machine.global_lock_file(), demo_tool_lock(LOCKED, LOCKED))
            .expect("write the global lock");
        machine.write_repo_plan_and_lock();
        machine.install_demo_tool();
        machine.install_shadow();
        return machine;
    }

    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// The worktree the fixture's repository commands run in.
    pub(super) fn repo(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// The directory a program started outside any worktree runs in.
    fn elsewhere(&self) -> PathBuf {
        let elsewhere: PathBuf = self.directory.path().join("away");
        fs::create_dir_all(&elsewhere).expect("make the directory");
        return elsewhere;
    }

    /// What:
    /// The process table every command a shell runs in this fixture reads.
    /// Why:
    /// The prune keeps every copy a process that hides what it runs may have opened,
    /// so a shell here hands it a folder of the fixture's own;
    /// the folder holds no process,
    /// so the verdict is the code's and not this account's.
    pub(super) fn the_table_it_reads(&self) -> PathBuf {
        return self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS);
    }

    fn global_config(&self) -> PathBuf {
        return self
            .home()
            .join(".config")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    pub(super) fn global_lock_file(&self) -> PathBuf {
        return self.global_config().join(LOCK_FILE_NAME);
    }

    /// The machine-global plan a run of that scope reads.
    pub(super) fn global_plan_file(&self) -> PathBuf {
        return self.global_config().join(PLAN_FILE_NAME);
    }

    /// What:
    /// The record of the locks this tool has read or written,
    /// which lives under the data home and belongs to the account rather than to a scope.
    /// Why:
    /// A record this account cannot read or write is the state a machine-wide run stops in before it installs
    /// anything,
    /// and only the real binary's own file is that state.
    pub(super) fn record_file(&self) -> PathBuf {
        return self
            .home()
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("mpm-shadow")
            .join("read-locks");
    }

    /// `<data home>/monochromatic-dev/toolchain-global`,
    /// which both scopes' tools share.
    fn global_root(&self) -> PathBuf {
        return self
            .home()
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("toolchain-global");
    }

    /// The machine-global exposure farm:
    /// the directory this machine's `mise` configuration puts on `PATH`.
    pub(super) fn farm(&self) -> PathBuf {
        return self.global_root().join("exposure");
    }

    /// The machine-global launcher directory,
    /// where `install --global` writes the records of the launchers it makes.
    pub(super) fn global_launcher_dir(&self) -> PathBuf {
        return self.global_root().join("launchers");
    }

    /// What:
    /// A rustup with an empty list of toolchains,
    /// ahead of the system programs on this machine's PATH.
    /// Why:
    /// The missing channel diagnostic needs a successful listing after the component query failed.
    /// The system directories need not hold rustup,
    /// and an install command in the message must stay in the fixture.
    /// Rustup 1.29.3 printed this line with an empty home and refused the invented channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.putInLocalBin('rustup', args => args === 'toolchain list' ? 'no installed toolchains' : refuse());
    /// ```
    pub(super) fn provide_rustup_without_toolchains(&self) {
        crate::through_a_child_process::write_program(
            &self.home().join(".local").join("bin").join("rustup"),
            b"#!/bin/sh\n[ \"$*\" = 'toolchain list' ] || exit 1\necho 'no installed toolchains'\n",
        );
    }

    /// What:
    /// Writes the machine-global lock so that its only row is `row`,
    /// with the digest a hand-written file never has.
    /// Why:
    /// A control that builds a state `list` reads needs a lock this tool wrote,
    /// because `install` and `list` refuse a lock whose digest does not match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.writeAGlobalLockWith('"rust":{...}');
    /// ```
    pub(super) fn write_a_global_lock_with(
        &self,
        row: &str,
    ) {
        fs::write(self.global_lock_file(), lock_with(row)).expect("write the machine-global lock");
    }

    /// What:
    /// Writes the machine-global record of what this tool installed through a manager,
    /// as the text given.
    /// Why:
    /// A control needs one recorded `rustup` install to be judged,
    /// and the record is the only thing that puts one there;
    /// writing it by hand is what a machine that installed it has on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.writeGlobalRecord('{"installs":{...},"superseded":[]}');
    /// ```
    pub(super) fn write_global_record(
        &self,
        text: &str,
    ) {
        fs::create_dir_all(self.global_launcher_dir()).expect("make the launcher directory");
        fs::write(
            self.global_launcher_dir().join(".manager-installs.json"),
            text,
        )
        .expect("write the machine-global record");
    }

    /// What:
    /// Copies this crate's built `mpm-shadow` into the machine-global launcher directory under `name`,
    /// writes the record beside it that names `real` as the program to run,
    /// and answers the path of the launcher.
    /// Why:
    /// A launcher is a program with a `.launch` record beside it,
    /// and a record that names its own launcher is the state a machine-global launcher is refused in:
    /// the control has to reach that refusal through the real binary,
    /// and not through a unit call.
    /// The copy is made by a child process,
    /// because a file this process made would be open for writing here
    /// and a child of another thread could inherit that descriptor (issue 6527).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const launcher = machine.placeALauncher('mpm', [scope: 'global', real: itself, lockFile]);
    /// ```
    pub(super) fn place_a_launcher(
        &self,
        name: &str,
        real: &Path,
        tool_id: &str,
        scope: &str,
        lock_file: &Path,
    ) -> PathBuf {
        fs::create_dir_all(self.global_launcher_dir()).expect("make the launcher directory");
        let launcher: PathBuf = self.global_launcher_dir().join(name);
        crate::through_a_child_process::copy_program(
            Path::new(env!("CARGO_BIN_EXE_mpm-shadow")),
            &launcher,
        );
        let record: String = format!(
            "{{\"toolId\":\"{tool_id}\",\"lockFile\":\"{}\",\"real\":\"{}\",\"scope\":\"{scope}\"}}",
            lock_file.display(),
            real.display()
        );
        fs::write(record_path(&launcher), record).expect("write the launcher record");
        return launcher;
    }

    /// What:
    /// Runs one command line through a shell whose `PATH` holds a program named `program` that refuses every call,
    /// ahead of the machine's own,
    /// so a question to that program fails the way it fails on a machine without it.
    /// Why:
    /// A run that needs `rustup`'s host tuple and cannot read it prints the sentence this control is about,
    /// and no control may ask the real `rustup` to answer it:
    /// a real one would write into the fixture's home and could download.
    /// The stand-in is a stand-in and says so where it is written:
    /// it answers nothing and refuses every call,
    /// so no claim about real `rustup` output rests on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const refused = machine.shellWithout('prune --managers --global --dry-run', Place.Global, 'rustup');
    /// ```
    pub(super) fn shell_without(
        &self,
        line: &str,
        place: Place,
        program: &str,
    ) -> Output {
        let refusing: PathBuf = self.home().join("a-program-that-refuses");
        fs::create_dir_all(&refusing).expect("make the refusing program's directory");
        let path: PathBuf = refusing.join(program);
        fs::write(&path, "#!/bin/sh\nexit 1\n").expect("write the refusing program");
        let mut permissions = fs::metadata(&path)
            .expect("read the program's mode")
            .permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
        fs::set_permissions(&path, permissions).expect("let the program run");
        return Command::new("/bin/sh")
            .arg("-c")
            .arg(line)
            .current_dir(self.elsewhere())
            .env_clear()
            .env("HOME", self.home())
            .env(
                "PATH",
                format!("{}:{}", refusing.display(), self.path(place)),
            )
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads())
            .output()
            .expect("run the command");
    }

    /// What:
    /// Runs `program` with no arguments,
    /// in the folder outside any checkout and with the `PATH` of `place`.
    /// Why:
    /// A launcher is started the way a person's shell starts it,
    /// and this fixture starts nothing through the real account's environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const refused = machine.runProgram(launcher, Place.Global);
    /// ```
    pub(super) fn run_program(
        &self,
        program: &Path,
        place: Place,
    ) -> Output {
        return self.run(program, &[], place);
    }

    /// The program of the fixture's `mpm-shadow` install,
    /// the path a run of that install has as its own.
    fn shadow_program(&self) -> PathBuf {
        let version: &str = env!("CARGO_PKG_VERSION");
        let folder: String = format!("monochromatic-mpm-shadow-{version}-x86_64-unknown-linux-gnu");
        return self
            .global_root()
            .join(SHADOW_ID)
            .join(version)
            .join(folder)
            .join(SHADOW_PROGRAM);
    }

    /// What:
    /// Writes a release archive's install of `mpm-shadow` into the machine-global toolchain root:
    /// a version directory with its completion marker,
    /// the program in the folder the archive unpacked into,
    /// the link named after the program,
    /// and `current` naming the version.
    /// Why:
    /// The sentences name `mpm-shadow` as the program a person runs,
    /// and only an installed copy is what the farm and the launchers may put on `PATH`.
    fn install_shadow(&self) {
        let version: &str = env!("CARGO_PKG_VERSION");
        let version_dir: PathBuf = self.global_root().join(SHADOW_ID).join(version);
        let program: PathBuf = self.shadow_program();
        fs::create_dir_all(program.parent().expect("a parent"))
            .expect("make the version directory");
        // What:     The farm links this program and a fresh shell starts it.
        // Why:      A copy this process made would be open for writing here, and a child of
        //           another thread could inherit that descriptor (issue 6527), so a child
        //           process makes the copy.
        crate::through_a_child_process::copy_program(
            Path::new(env!("CARGO_BIN_EXE_mpm-shadow")),
            &program,
        );
        fs::write(version_dir.join(COMPLETE_MARKER), format!("{version}\n"))
            .expect("mark the install finished");
        let folder: String = program
            .parent()
            .expect("a parent")
            .file_name()
            .expect("a folder name")
            .to_string_lossy()
            .to_string();
        symlink(
            format!("{folder}/{SHADOW_PROGRAM}"),
            version_dir.join(SHADOW_PROGRAM),
        )
        .expect("link the program beside its folder");
        symlink(version, self.global_root().join(SHADOW_ID).join("current")).expect("link current");
    }

    /// Puts the demo tool in the machine-global toolchain root at `INSTALLED`,
    /// the way `cargo binstall` records one.
    fn install_demo_tool(&self) {
        let version_dir: PathBuf = self
            .global_root()
            .join("cargo")
            .join(DEMO_CRATE)
            .join(INSTALLED);
        let program: PathBuf = version_dir.join("bin").join(DEMO_BIN);
        fs::create_dir_all(program.parent().expect("a parent")).expect("make the install");
        // A fresh shell starts this program, so a child process writes it.
        crate::through_a_child_process::write_program(
            &program,
            b"#!/bin/sh\necho the demo tool ran\n",
        );
        fs::write(
            version_dir.join(".crates.toml"),
            format!("[v1]\n\"{DEMO_CRATE} {INSTALLED} (registry+https://example.invalid/index)\" = [\"{DEMO_BIN}\"]\n"),
        )
        .expect("write cargo's record");
        symlink(
            INSTALLED,
            self.global_root()
                .join("cargo")
                .join(DEMO_CRATE)
                .join("current"),
        )
        .expect("link current");
    }

    /// The machine-global plan,
    /// asking for the demo tool at `request`.
    pub(super) fn write_global_plan(
        &self,
        request: &str,
    ) {
        let plan: String = format!(
            "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"cargo:{DEMO_CRATE}@{request}\",\n      \"route\": \"cargo-binstall\",\n      \"manager\": \"cargo\",\n      \"packageId\": \"{DEMO_CRATE}\",\n      \"bins\": [\"{DEMO_BIN}\"]\n    }}\n  }}\n}}\n"
        );
        self.write_global_plan_text(&plan);
    }

    /// What:
    /// The machine-global plan as this text,
    /// which a control writes when the state it builds is the text itself:
    /// a plan that declares no tool,
    /// or one whose row lost a bin its lock still holds.
    /// Why:
    /// The sentence a plan ahead of its lock prints is chosen by what differs,
    /// and a plan with no tool resolves nothing,
    /// so both states are cheap and neither reaches the network.
    pub(super) fn write_global_plan_text(
        &self,
        plan: &str,
    ) {
        fs::write(self.global_config().join(PLAN_FILE_NAME), plan).expect("write the global plan");
    }

    /// What:
    /// The machine-global plan with the demo tool's `bins` given as `bins`,
    /// keeping the pin the fixture's lock holds.
    /// Why:
    /// A row that lost a bin its lock still declares is the plan-ahead-of-lock state
    /// whose remedy is offline `install --lockfile-only`.
    pub(super) fn write_a_global_plan_with_bins(
        &self,
        bins: &[&str],
    ) {
        let declared: Vec<String> = bins.iter().map(|bin| return format!("\"{bin}\"")).collect();
        let plan: String = format!(
            "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"cargo:{DEMO_CRATE}@{LOCKED}\",\n      \"route\": \"cargo-binstall\",\n      \"manager\": \"cargo\",\n      \"packageId\": \"{DEMO_CRATE}\",\n      \"bins\": [{}]\n    }}\n  }}\n}}\n",
            declared.join(", ")
        );
        self.write_global_plan_text(&plan);
    }

    /// The repository worktree's plan and lock:
    /// the row the real plan carries for `mpm-shadow`,
    /// whose postinstall link makes `mpm` this tool in a worktree.
    fn write_repo_plan_and_lock(&self) {
        let plan: String = format!(
            "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{SHADOW_ID}\": {{\n      \"request\": \"github:Aquaticats/Monochromatic@latest\",\n      \"route\": \"archive\",\n      \"bins\": [\"mpm-shadow\"],\n      \"os\": [\"linux\"],\n      \"options\": {{\n        \"tagPrefix\": \"monochromatic-mpm-shadow-v\",\n        \"postinstall\": {{ \"when\": \"always\", \"link\": {{ \"sourceBin\": \"mpm-shadow\", \"linkName\": \"mpm\", \"linkDir\": \"{SHADOW_LINK_DIR}\" }} }}\n      }}\n    }}\n  }}\n}}\n"
        );
        fs::write(self.repo().join(PLAN_FILE_NAME), plan).expect("write the worktree's plan");
        let version: &str = env!("CARGO_PKG_VERSION");
        let row: String = format!(
            "\"{SHADOW_ID}\":{{\"request\":\"github:Aquaticats/Monochromatic@latest\",\"version\":\"{version}\",\"route\":\"archive\",\"bins\":[\"mpm-shadow\"],\"os\":[\"linux\"],\"env\":{{}},\"options\":{{\"tagPrefix\":\"monochromatic-mpm-shadow-v\"}},\"artifacts\":{{}}}}"
        );
        fs::write(self.repo().join(LOCK_FILE_NAME), lock_with(&row))
            .expect("write the worktree's lock");
    }

    /// The `PATH` a fresh shell in the fixture has:
    /// the scope's own directories first,
    /// then the system programs.
    fn path(
        &self,
        place: Place,
    ) -> String {
        let directories: Vec<PathBuf> = match place {
            Place::Global => vec![self.farm(), self.home().join(".local").join("bin")],
            Place::Repo => vec![
                self.repo().join(".cache").join("toolchain-bin"),
                self.repo().join(SHADOW_LINK_DIR),
            ],
        };
        let joined: Vec<String> = directories
            .iter()
            .map(|directory| return directory.display().to_string())
            .collect();
        return format!("{}:{SYSTEM_PATH}", joined.join(":"));
    }

    /// Runs `program` the way a person in this home would:
    /// no other environment,
    /// and the `PATH` of the scope the command belongs to.
    fn run(
        &self,
        program: &Path,
        arguments: &[&str],
        place: Place,
    ) -> Output {
        return Command::new(program)
            .args(arguments)
            .current_dir(self.elsewhere())
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", self.path(place))
            .output()
            .expect("run the program");
    }

    /// Runs one command line through a shell,
    /// so the fixture reads it exactly as a sentence printed it.
    pub(super) fn shell(
        &self,
        line: &str,
        place: Place,
    ) -> Output {
        return Command::new("/bin/sh")
            .arg("-c")
            .arg(line)
            .current_dir(self.elsewhere())
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", self.path(place))
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads())
            .output()
            .expect("run the printed command");
    }

    /// Runs the machine-global install from the installed copy,
    /// as a person on that machine would.
    pub(super) fn install_global(&self) -> Output {
        let program: PathBuf = self.shadow_program();
        return self.run(&program, &["install", "--global"], Place::Global);
    }

    /// Runs the worktree's install,
    /// which links `mpm` and the farm of that tree.
    pub(super) fn install_repo(&self) -> Output {
        let program: PathBuf = self
            .global_root()
            .join(SHADOW_ID)
            .join("current")
            .join(SHADOW_PROGRAM);
        return Command::new(&program)
            .args(["install"])
            .current_dir(self.repo())
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", self.path(Place::Global))
            .output()
            .expect("run the worktree's install");
    }
}

/// What:
/// The text of a lock file holding one tool row,
/// with the digest a hand-written file never has.
/// Why:
/// `install` refuses a lock it did not write,
/// so the fixture's files must be the real thing.
fn lock_with(row: &str) -> String {
    let text: String = format!("{{\"schemaVersion\":1,\"tools\":{{{row}}}}}");
    let parsed = parse_lock(ScopeKind::Repo, &text, "fixture").expect("the fixture lock parses");
    return render_lock(&parsed.lock);
}

/// The machine-global lock row for the demo tool:
/// the plan asks `request` and the lock names `version`.
fn demo_tool_lock(
    request: &str,
    version: &str,
) -> String {
    let row: String = format!(
        "\"{TOOL_ID}\":{{\"request\":\"cargo:{DEMO_CRATE}@{request}\",\"version\":\"{version}\",\"route\":\"cargo-binstall\",\"manager\":\"cargo\",\"packageId\":\"{DEMO_CRATE}\",\"bins\":[\"{DEMO_BIN}\"],\"env\":{{}},\"options\":{{}},\"artifacts\":{{}}}}"
    );
    return lock_with(&row);
}
