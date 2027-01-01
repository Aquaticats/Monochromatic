//! What:
//! A real build through the shadow of a project whose lockfile names a Git dependency,
//! with an empty Cargo home.
//! Why:
//! A fresh clone or a fresh machine has no cached Git checkout,
//! and the checked lockfile must fetch what it names without a false failure or a changed lockfile.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a locked build fetches the git dependency the empty cache lacks', () => { /* ... */ })
//! ```

/// Gives every test program an empty home before main.
use monochromatic_empty_home as _;

/// What:
/// `mod paths_of_a_replayed_build;` compiles the folder that finds the built shadow and the scratch folder at run
/// time.
/// Why:
/// A replay on another machine extracts the program elsewhere,
/// so the compiled-in path may not exist there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as paths from './paths-of-a-replayed-build';
/// ```
mod paths_of_a_replayed_build;

/// What:
/// `use std::fs;` imports the standard library's file calls.
/// Why:
/// The fixture writes manifests,
/// sources and a catalog,
/// and the test reads the lockfile bytes before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::symlink;` imports the Unix call that makes a symbolic link.
/// Why:
/// The shadow acts as cargo when it is started through a link named `cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// `World` keeps the fixture folders as owned paths,
/// and the helper that runs a program borrows the folder it starts in as `Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::process::{Command, Output};` imports the builder that starts a program and the status and streams it left.
/// Why:
/// Every fixture step and every shadow run is a child program whose output the test judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync, SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `use paths_of_a_replayed_build::{built_executable, scratch_root};` imports the two run-time paths.
/// Why:
/// `World::new` links the built shadow as `cargo` and makes its temporary folder under the scratch root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { builtExecutable, scratchRoot } from './paths-of-a-replayed-build';
/// ```
use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// What:
/// `const DEPENDENCY: &str = "gitdep";` names the local Git dependency.
/// Why:
/// The manifest,
/// the dependency source and the assertion on the built program all name the same crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENCY = 'gitdep';
/// ```
const DEPENDENCY: &str = "gitdep";

/// What:
/// `const CRATE_NAME: &str = "player";` names the fixture's binary crate.
/// Why:
/// The test runs the built binary at `target/debug/player` and checks what it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_NAME = 'player';
/// ```
const CRATE_NAME: &str = "player";

/// What:
/// `struct World` is one case's folders,
/// its dependency commit and its empty Cargo home.
/// Why:
/// The folders are removed when the value is dropped,
/// and every test keeps its own `HOME`,
/// `CARGO_HOME` and `XDG_RUNTIME_DIR` below its own temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { root: string; crateRoot: string; cargoHome: string; home: string; runtime: string; shadow: string; revision: string };
/// ```
struct World {
    /// Removes the whole fixture when the test ends.
    _guard: tempfile::TempDir,
    /// The folder holding every other path below.
    root: PathBuf,
    /// The workspace whose lockfile names the Git dependency.
    crate_root: PathBuf,
    /// The empty Cargo home of the shadow run.
    cargo_home: PathBuf,
    /// The disposable home of the shadow run.
    home: PathBuf,
    /// The disposable runtime folder of the shadow run.
    runtime: PathBuf,
    /// The folder holding the `cargo` link to the built shadow.
    shadow: PathBuf,
}

/// What:
/// `fn toolchain_folder() -> PathBuf` is the folder of the Cargo that built the test,
/// which also holds `rustc`.
/// Why:
/// That folder's `cargo` is the real Cargo the shadow starts,
/// not a rustup proxy that would ask for a default toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolchainFolder = () => dirname(process.env.CARGO_BIN);
/// ```
fn toolchain_folder() -> PathBuf {
    // `parent()` takes the folder of a path; the Cargo path always has one.
    return Path::new(env!("CARGO"))
        .parent()
        .expect("Cargo has a folder")
        .to_path_buf();
}

/// What:
/// `fn isolated_command(program, directory, home, runtime)` starts a program with only the toolchain,
/// `/usr/bin` and `/bin` on `PATH`,
/// and no inherited session bus.
/// Why:
/// Git and Cargo must not read the account's home,
/// runtime folder or session bus while they build a throwaway fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isolated = (program: string, cwd: string, home: string, runtime: string) =>
///   spawnSync(program, [], { cwd, env: { PATH: toolchain + ':/usr/bin:/bin', HOME: home, XDG_RUNTIME_DIR: runtime } });
/// ```
fn isolated_command(
    program: &str,
    directory: &Path,
    home: &Path,
    runtime: &Path,
) -> Command {
    // Typed binding: `path: String`.
    // Macro `format!`: builds the search list from the toolchain folder and the system folders.
    let path: String = format!("{}:/usr/bin:/bin", toolchain_folder().display());
    // `Command` is a builder: each call records one setting and hands the builder back.
    let mut command: Command = Command::new(program);
    command
        .current_dir(directory)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime);
    return command;
}

/// What:
/// `fn git_in(world, directory, arguments) -> Output` runs plain `git` with the fixture's isolated home and runtime.
/// Why:
/// The local dependency repository is made with Git itself,
/// with an explicit pathspec so the repository's Git guard accepts the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitIn = (world: World, cwd: string, args: string[]) => spawnSync('git', args, { cwd, env: isolated(world) });
/// ```
fn git(
    world: &World,
    directory: &Path,
    arguments: &[&str],
) -> Output {
    return isolated_command("git", directory, &world.home, &world.runtime)
        .args(arguments)
        .output()
        .expect("run git");
}

impl World {
    /// What:
    /// `World::new()` builds a catalog repository with one binary crate whose lockfile names a local Git dependency
    /// at a fixed commit,
    /// and an empty Cargo home.
    /// Why:
    /// This is the fresh-clone state a person meets on a new machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newWorld(): World { /* write fixture files, commit dependency, generate lockfile */ }
    /// ```
    fn new() -> World {
        // What:     `tempfile::tempdir_in` makes a unique folder under the given parent and deletes it on drop.
        // Why:      The fixture must stay out of `/tmp` and be removed even when an assertion fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = mkdtempSync(join(scratchRoot(), 'fixture-'));
        // ```
        let guard: tempfile::TempDir =
            tempfile::tempdir_in(scratch_root()).expect("make a scratch folder");
        // The owned copy of the temporary folder's path.
        let root: PathBuf = guard.path().to_path_buf();
        // Typed binding: `dependency: PathBuf`.
        // What:     `Path::join` appends a name to a folder and hands back an owned path.
        // Why:      The dependency repository and the project both live below the one fixture root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dependency = join(root, 'dependency');
        // ```
        let dependency: PathBuf = root.join("dependency");
        let crate_root: PathBuf = root.join("repository/package/x/y");
        let cargo_home: PathBuf = root.join("cargo-home");
        let home: PathBuf = root.join("home");
        let runtime: PathBuf = root.join("run");
        let shadow: PathBuf = root.join("shadow");
        let lock_home: PathBuf = root.join("lock-home");
        for directory in [
            dependency.join("src"),
            crate_root.join("src"),
            cargo_home.clone(),
            home.clone(),
            runtime.clone(),
            shadow.clone(),
            lock_home.clone(),
        ] {
            fs::create_dir_all(&directory).expect("make a fixture folder");
        }
        fs::write(
            dependency.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{DEPENDENCY}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
            ),
        )
        .expect("dependency manifest");
        fs::write(
            dependency.join("src/lib.rs"),
            "pub fn answer() -> u32 {\n    42\n}\n",
        )
        .expect("dependency source");
        // Typed binding: `world: World`.
        // What:     A struct literal builds the value by naming every field once.
        // Why:      The Git calls below take the isolated home and runtime through `world`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const world = { guard, root, crateRoot, cargoHome, home, runtime, shadow };
        // ```
        let world: World = World {
            _guard: guard,
            root,
            crate_root,
            cargo_home,
            home,
            runtime,
            shadow,
        };
        // `initialize` with the current branch name `main`, then stage and commit the two files.
        let init: Output = git(
            &world,
            &dependency,
            &["init", "--quiet", "--initial-branch=main"],
        );
        assert!(init.status.success(), "{}", said(&init));
        let added: Output = git(
            &world,
            &dependency,
            &["add", "--", "Cargo.toml", "src/lib.rs"],
        );
        assert!(added.status.success(), "{}", said(&added));
        let committed: Output = git(
            &world,
            &dependency,
            &[
                "-c",
                "user.name=Probe",
                "-c",
                "user.email=probe@example.invalid",
                "commit",
                "--quiet",
                "--message",
                "init",
                "--",
                "Cargo.toml",
                "src/lib.rs",
            ],
        );
        assert!(committed.status.success(), "{}", said(&committed));
        let revision: Output = git(&world, &dependency, &["rev-parse", "HEAD"]);
        assert!(revision.status.success(), "{}", said(&revision));
        let revision_text: String = String::from_utf8_lossy(&revision.stdout).trim().to_string();
        fs::write(
            world.crate_root.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{CRATE_NAME}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{DEPENDENCY} = {{ git = \"file://{}\", rev = \"{revision_text}\" }}\n\n[workspace]\n",
                dependency.display()
            ),
        )
        .expect("project manifest");
        fs::write(
            world.crate_root.join("src/main.rs"),
            format!("fn main() {{\n    println!(\"{{}}\", {DEPENDENCY}::answer());\n}}\n"),
        )
        .expect("project source");
        fs::write(
            world.root.join("repository/rust-catalog.toml"),
            "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
        )
        .expect("catalog");
        symlink(built_executable(), world.shadow.join("cargo")).expect("link the shadow as cargo");
        let generated: Output = isolated_command(
            env!("CARGO"),
            &world.crate_root,
            &world.home,
            &world.runtime,
        )
        .env("CARGO_HOME", &lock_home)
        .arg("generate-lockfile")
        .output()
        .expect("generate the lockfile with real Cargo");
        assert!(generated.status.success(), "{}", said(&generated));
        return world;
    }

    /// What:
    /// `world.run_shadow(arguments)` runs the built shadow as `cargo` in the fixture crate with the empty Cargo home.
    /// Why:
    /// Every assertion below reads what a person's own cargo command would print and leave behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// world.runShadow = (args: string[]) => spawnSync(join(world.shadow, 'cargo'), args, { cwd: world.crateRoot, env: ... });
    /// ```
    fn run_shadow(
        &self,
        arguments: &[&str],
    ) -> Output {
        let path: String = format!(
            "{}:{}:/usr/bin:/bin",
            self.shadow.display(),
            toolchain_folder().display()
        );
        return Command::new(self.shadow.join("cargo"))
            .args(arguments)
            .current_dir(&self.crate_root)
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.home)
            .env("CARGO_HOME", &self.cargo_home)
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .output()
            .expect("start the shadow");
    }

    /// The lockfile bytes the fixture started with.
    fn lock(&self) -> String {
        return fs::read_to_string(self.crate_root.join("Cargo.lock")).expect("read the lockfile");
    }
}

/// What:
/// `fn said(output: &Output) -> String` joins a program's status and both streams for an assertion message.
/// Why:
/// A failed case shows what the listener saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = (o) => `status ${o.status}\n${o.stdout}${o.stderr}`;
/// ```
fn said(output: &Output) -> String {
    return format!(
        "status {:?}\n{}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// The test a listener meets on a fresh clone:
/// `cargo build --locked` fetches the Git dependency the empty Cargo home lacks,
/// keeps the lockfile byte for byte,
/// and builds the program without a false failure.
/// Why:
/// The check used to run its own cargo call offline outside CI and print `Frozen install failed` although the lockfile
/// was satisfied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a locked build fetches a git dependency an empty cargo home lacks', () => { ... })
/// ```
#[test]
fn a_locked_build_fetches_a_git_dependency_an_empty_cargo_home_lacks() {
    let world: World = World::new();
    let before: String = world.lock();

    let built: Output = world.run_shadow(&["build", "--locked"]);
    let text: String = said(&built);

    assert!(built.status.success(), "{text}");
    assert!(!text.contains("Frozen install failed"), "{text}");
    assert_eq!(world.lock(), before, "the lockfile changed:\n{text}");
    // Typed binding: `binary: PathBuf`.
    let binary: PathBuf = world.crate_root.join(format!("target/debug/{CRATE_NAME}"));
    assert!(binary.is_file(), "the build left no binary:\n{text}");
    let ran: Output = Command::new(&binary)
        .output()
        .expect("run the built program");
    assert!(ran.status.success(), "{}", said(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout).trim(), "42");
}

/// What:
/// A locked check of a satisfied lockfile with an empty Cargo home also fetches the Git dependency and reports no false
/// failure.
/// Why:
/// `cargo check` is another install-step command,
/// and the brief's fresh machine also met the same failure with `cargo clippy`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a locked check fetches a git dependency an empty cargo home lacks', () => { ... })
/// ```
#[test]
fn a_locked_check_fetches_a_git_dependency_an_empty_cargo_home_lacks() {
    let world: World = World::new();
    let before: String = world.lock();

    let checked: Output = world.run_shadow(&["check", "--locked"]);
    let text: String = said(&checked);

    assert!(checked.status.success(), "{text}");
    assert!(!text.contains("Frozen install failed"), "{text}");
    assert_eq!(world.lock(), before, "the lockfile changed:\n{text}");
}

/// What:
/// A build of a satisfied lockfile with a cold cache runs as typed:
/// the check fetches the missing dependency instead of calling the lockfile stale and printing a failure.
/// Why:
/// Without `--locked` the same check used to misread the missing cache as staleness and warn that `--locked` was added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a build of a satisfied lockfile does not report a stale lockfile', () => { ... })
/// ```
#[test]
fn a_build_of_a_satisfied_lockfile_does_not_report_a_stale_lockfile() {
    let world: World = World::new();
    let before: String = world.lock();

    let built: Output = world.run_shadow(&["build"]);
    let text: String = said(&built);

    assert!(built.status.success(), "{text}");
    assert!(!text.contains("install step did not complete"), "{text}");
    assert!(!text.contains("lockfile is stale"), "{text}");
    assert_eq!(world.lock(), before, "the lockfile changed:\n{text}");
}
