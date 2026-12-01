//! End-to-end tests of the built `mpm-shadow` binary retiring an old copy of this repository's own tool:
//! the git wrapper in the shared cargo bin directory,
//! the links to it in `~/.local/bin` and in a second checkout,
//! and a foreign link and a regular file that must stay.
//! The tree is a real (disposable) git repository with a second worktree,
//! so the binary asks the real `git` for the checkouts;
//! the environment is cleared and the home is disposable,
//! so nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//! No cargo is on `PATH`,
//! and the fixture has no cargo record for the copy unless a test writes one,
//! so the removal takes the direct path (the `cargo uninstall` path is covered by the unit tests and by a run of
//! the binary against a disposable cargo home).
//! A test that runs the binary as a machine-wide run writes the machine's own plan and lock first,
//! which the fixture leaves absent otherwise,
//! so no checkout's test sees a machine's files it did not ask for.
//! This file holds the disposable tree every test runs against;
//! each test is a file of its own beside it:
//! every link moving before the copy goes (`every_link_moves_and_the_old_copy_goes`),
//! the two `--lockfile-only` modes touching nothing (`lockfile_only_touches_no_link`),
//! a tree git cannot list keeping the copy (`a_tree_git_cannot_list_keeps_the_copy`),
//! a machine-wide run naming the machine's lock and keeping a copy its record outranks
//! (`a_machine_wide_run_names_the_machines_lock_and_keeps_the_copy`),
//! a machine-wide run moving the link when the record does not outrank it
//! (`a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank`),
//! and a machine-wide listing naming the same lock and changing nothing
//! (`a_machine_wide_listing_names_the_same_lock_and_changes_nothing`).
//! Why:
//! One fixture means the tests cannot disagree about what the binary sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies.test.ts
//! import { Fixture, makeLink, text, writeScript } from './old_copies/fixture.ts';
//! await import('./old_copies/every_link_moves_and_the_old_copy_goes.ts');
//! // ...one import per test...
//! ```

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

use std::process::{
    Command,
    Output,
};
use through_a_child_process::write_program;

use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
use mpm_shadow::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    ScopeKind,
};

/// The plan:
/// the git wrapper with the postinstall link the repository's plan gives it.
const PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "cargo:monochromatic-git-policy-cli": {
      "request": "cargo:monochromatic-git-policy-cli@latest",
      "route": "cargo-binstall",
      "packageId": "monochromatic-git-policy-cli",
      "bins": ["cli-git-native"],
      "os": ["linux"],
      "options": { "postinstall": { "when": "always", "link": { "sourceBin": "cli-git-native", "linkName": "git", "linkDir": ".cache/cli-git-bin" } } },
    },
  },
}
"#;

/// A lock without a digest,
/// signed by the test with the library.
const UNSIGNED_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "package/file-enforcer/core/src/toolchain/plan.ts",
  "tools": {
    "cargo:monochromatic-git-policy-cli": {
      "request": "cargo:monochromatic-git-policy-cli@latest", "version": "0.4.5", "route": "cargo-binstall", "packageId": "monochromatic-git-policy-cli",
      "bins": ["cli-git-native"], "os": ["linux"], "env": {},
      "options": { "postinstall": { "when": "always", "link": { "sourceBin": "cli-git-native", "linkName": "git", "linkDir": ".cache/cli-git-bin" } } },
      "artifacts": {}
    }
  }
}
"#;

/// A disposable home,
/// a git repository with a second worktree,
/// and the machine the owner has:
/// an old copy,
/// a finished managed copy,
/// and links to the old copy.
struct Fixture {
    /// The disposable directory everything sits in.
    directory: tempfile::TempDir,
}

/// The methods of `Fixture`.
impl Fixture {
    /// Builds the whole fixture.
    fn new() -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let fixture = Fixture {
            directory,
        };
        fs::create_dir_all(fixture.home()).expect("make the home");
        fs::create_dir_all(fixture.work()).expect("make the worktree");
        fixture.git(
            &fixture.work(),
            &["init", "--quiet", "--initial-branch=main"],
        );
        fixture.git(
            &fixture.work(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "two",
                &fixture.work_two().to_string_lossy(),
            ],
        );
        fs::write(fixture.work().join("toolchain.plan.jsonc"), PLAN).expect("write the plan");
        let parsed =
        parse_lock(ScopeKind::Repo, UNSIGNED_LOCK, "lock").expect("the fixture lock parses");
        fs::write(
            fixture.work().join("toolchain.lock.json"),
            render_lock(&parsed.lock),
        )
        .expect("write the signed lock");

        write_script(&fixture.old_copy(), "echo old");
        let managed_version = fixture.managed_root().join("0.4.5");
        write_script(
            &managed_version.join("bin").join("cli-git-native"),
            "echo managed",
        );
        fs::write(
            managed_version.join(".crates.toml"),
            "[v1]\n\"monochromatic-git-policy-cli 0.4.5 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"cli-git-native\"]\n",
        )
        .expect("write cargo's record for the managed copy");
        symlink("0.4.5", fixture.managed_root().join("current"))
            .expect("point current at the managed copy");
        return fixture;
    }

    /// The disposable home.
    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// The first checkout.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// The second worktree of the repository.
    fn work_two(&self) -> PathBuf {
        return self.directory.path().join("work-two");
    }

    /// The old copy in the shared cargo bin directory.
    fn old_copy(&self) -> PathBuf {
        return self
            .home()
            .join(".cargo")
            .join("bin")
            .join("cli-git-native");
    }

    /// The managed crate directory (the version directories and `current`).
    fn managed_root(&self) -> PathBuf {
        return self
            .home()
            .join(".local/share/monochromatic-dev/toolchain/cargo/monochromatic-git-policy-cli");
    }

    /// Runs the real `git` in a cleared environment.
    fn git(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) {
        let output = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(arguments)
            .current_dir(directory)
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {arguments:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Runs the built binary in the first checkout with a cleared environment.
    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.run_in(&self.work(), arguments);
    }

    /// What:
    /// Runs the built binary as a machine-wide run:
    /// in a directory outside every checkout,
    /// over this fixture's own home and nothing of the account's.
    /// Why:
    /// A machine-wide sentence is pasted by a person whose shell is in no checkout,
    /// so the run that prints it has to be started the same way;
    /// a run started inside the worktree would be a repository run instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const installed = fixture.runGlobal(['install', '--global', '--frozen-lockfile']);
    /// ```
    fn run_global(
        &self,
        arguments: &[&str],
    ) -> Output {
        return self.run_in(&self.elsewhere(), arguments);
    }

    /// Runs the built binary in `directory` with only this fixture's home and the system programs in its environment.
    fn run_in(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_mpm-shadow"))
            .args(arguments)
            .current_dir(directory)
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", "/usr/bin:/bin")
            // The fixture sits inside this repository's build directory: git must not find the repository above it.
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .output()
            .expect("run mpm-shadow");
    }

    /// A directory outside every checkout,
    /// the way a person's shell is when they paste a machine-wide command.
    fn elsewhere(&self) -> PathBuf {
        let elsewhere: PathBuf = self.directory.path().join("away");
        fs::create_dir_all(&elsewhere).expect("make the directory outside the checkout");
        return elsewhere;
    }

    /// The machine-global config directory,
    /// `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain`.
    fn global_config(&self) -> PathBuf {
        return self
            .home()
            .join(".config")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// The machine's own lock file,
    /// the one a machine-wide run moves and a checkout's run never writes.
    fn machine_lock_file(&self) -> PathBuf {
        return self.global_config().join(LOCK_FILE_NAME);
    }

    /// What:
    /// Writes the machine's own plan and lock,
    /// holding the same row the checkout's lock does.
    /// Why:
    /// A machine-wide run reads the config directory's two files and nothing from a checkout,
    /// so a fixture for such a run must put the row there;
    /// the lock is signed with this crate's own `render_lock`,
    /// because `install` refuses a lock it did not write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheMachinesPlanAndLock();
    /// ```
    fn write_the_machines_plan_and_lock(&self) {
        fs::create_dir_all(self.global_config()).expect("make the machine's config directory");
        fs::write(self.global_config().join(PLAN_FILE_NAME), PLAN)
            .expect("write the machine's plan");
        let parsed = parse_lock(ScopeKind::Repo, UNSIGNED_LOCK, "the machine's lock")
            .expect("the fixture's machine-wide lock parses");
        fs::write(
            self.global_config().join(LOCK_FILE_NAME),
            render_lock(&parsed.lock),
        )
        .expect("write the machine's lock");
    }

    /// What:
    /// Writes cargo's record in the shared cargo home,
    /// naming the git wrapper crate at `version` for its one bin.
    /// Why:
    /// The record is the only file that says which version the old copy is,
    /// and the branch under test is the one that compares it with the managed copy's version;
    /// a record a person never wrote by hand is what cargo writes when the retired sync installed that copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeCargoRecord('0.4.6');
    /// ```
    fn write_cargo_record(
        &self,
        version: &str,
    ) {
        fs::create_dir_all(self.home().join(".cargo")).expect("make cargo's home");
        fs::write(
            self.home().join(".cargo").join(".crates.toml"),
            format!(
                "[v1]\n\"monochromatic-git-policy-cli {version} (registry+https://github.com/rust-lang/crates.io-index)\" = [\"cli-git-native\"]\n"
            ),
        )
        .expect("write cargo's record for the old copy");
    }
}

/// Writes an executable shell script,
/// making its directory.
fn write_script(
    path: &Path,
    body: &str,
) {
    // What:     A test starts this script as the tool an install wrote.
    // Why:      A write descriptor this process held on it would be inherited by a child of
    //           another test thread, and the start would be refused with `ETXTBSY`
    //           (issue 6527), so a child process writes it.
    write_program(path, format!("#!/bin/sh\n{body}\n").as_bytes());
}

/// Points `link` at `target`,
/// making the link's directory.
fn make_link(
    link: &Path,
    target: &Path,
) {
    fs::create_dir_all(link.parent().expect("a parent")).expect("make the directory");
    symlink(target, link).expect("make the link");
}

/// Standard output as text.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

/// The run that moves every link before the old copy goes.
#[path = "old_copies/every_link_moves_and_the_old_copy_goes.rs"]
mod every_link_moves_and_the_old_copy_goes;

/// The runs that show the two `--lockfile-only` modes touch no link and remove no copy.
#[path = "old_copies/lockfile_only_touches_no_link.rs"]
mod lockfile_only_touches_no_link;

/// The run that shows a tree git cannot list keeps the old copy and says why.
#[path = "old_copies/a_tree_git_cannot_list_keeps_the_copy.rs"]
mod a_tree_git_cannot_list_keeps_the_copy;

/// The machine-wide run that keeps a copy its record says is newer,
/// naming the machine's own lock and command.
#[path = "old_copies/a_machine_wide_run_names_the_machines_lock_and_keeps_the_copy.rs"]
mod a_machine_wide_run_names_the_machines_lock_and_keeps_the_copy;

/// The machine-wide run whose record does not outrank the managed copy:
/// the link moves and no upgrade is named.
#[path = "old_copies/a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank.rs"]
mod a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank;

/// The machine-wide listing that names the same lock and changes nothing.
#[path = "old_copies/a_machine_wide_listing_names_the_same_lock_and_changes_nothing.rs"]
mod a_machine_wide_listing_names_the_same_lock_and_changes_nothing;
