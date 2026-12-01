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
//! a machine-wide listing naming the same lock and changing nothing
//! (`a_machine_wide_listing_names_the_same_lock_and_changes_nothing`),
//! the machine-wide sentence's own steps removing the copy
//! (`the_printed_steps_remove_the_old_copy_machine_wide`),
//! and the checkout's sentence's own steps removing it
//! (`the_printed_steps_remove_the_old_copy_in_a_checkout`).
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

    /// What:
    /// The directory that holds the programs a pasted command starts,
    /// ahead of the system's own on the `PATH` a sentence's shell is given.
    /// Why:
    /// A sentence names a program and not a path,
    /// so a control that runs it as printed needs that program on a `PATH`,
    /// and the built binary is what `mpm-shadow` and a checkout's `mpm` both are.
    fn programs(&self) -> PathBuf {
        return self.directory.path().join("programs");
    }

    /// What:
    /// Lays out the programs a printed command starts:
    /// `mpm-shadow`,
    /// the name a checkout's own install links as `mpm`,
    /// and the stand-in `cargo` a version's install reaches.
    /// Why:
    /// Two links to one file cost nothing and stand for the two names the plan's postinstall link
    /// and a machine-wide install put on `PATH`;
    /// the stand-in is the only `cargo` here,
    /// because a run in this home has no network.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.layOutThePrograms();
    /// ```
    fn lay_out_the_programs(&self) {
        let programs: PathBuf = self.programs();
        fs::create_dir_all(&programs).expect("make the programs directory");
        for name in ["mpm-shadow", "mpm"] {
            let link: PathBuf = programs.join(name);
            if fs::symlink_metadata(&link).is_err() {
                symlink(env!("CARGO_BIN_EXE_mpm-shadow"), &link)
                    .expect("link the program a sentence names");
            }
        }
        write_script(&programs.join("cargo"), STANDIN_CARGO);
    }

    /// What:
    /// Runs one command line through a shell in `directory`,
    /// with this fixture's home and the programs a pasted sentence names on `PATH`.
    /// Why:
    /// A control pastes the sentence's own command,
    /// so the line is read from the printed text and given to a shell as it stands;
    /// the fixture sits in this repository's build directory,
    /// so git's search stops at its root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ran = machine.shellIn(directory, command);
    /// ```
    fn shell_in(
        &self,
        directory: &Path,
        line: &str,
    ) -> Output {
        return Command::new("/bin/sh")
            .arg("-c")
            .arg(line)
            .current_dir(directory)
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", format!("{}:/usr/bin:/bin", self.programs().display()))
            // The fixture sits inside this repository's build directory: git must not find the repository above it.
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .output()
            .expect("run the printed command");
    }

    /// The machine's own plan file,
    /// the file people edit when the machine's lock is behind.
    fn machine_plan_file(&self) -> PathBuf {
        return self.global_config().join(PLAN_FILE_NAME);
    }

    /// The checkout's plan file.
    fn tree_plan_file(&self) -> PathBuf {
        return self.work().join(PLAN_FILE_NAME);
    }

    /// What:
    /// Writes the machine's plan and lock with its one row pinned to `version`.
    /// Why:
    /// A pinned row is the shape the old-copy sentence is about:
    /// `update` keeps a lock entry whose request did not change,
    /// so a lock can only move past the pin when the plan moves first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheMachinesPinnedPlanAndLock('0.4.5');
    /// ```
    fn write_the_machines_pinned_plan_and_lock(
        &self,
        version: &str,
    ) {
        fs::create_dir_all(self.global_config()).expect("make the machine's config directory");
        fs::write(self.machine_plan_file(), pinned_plan_text(version))
            .expect("write the machine's pinned plan");
        fs::write(
            self.global_config().join(LOCK_FILE_NAME),
            pinned_lock_text(version),
        )
        .expect("write the machine's pinned lock");
    }

    /// What:
    /// Edits the machine's plan so its row asks for `version`,
    /// and leaves the lock alone.
    /// Why:
    /// This is the edit a person makes from the sentence's words:
    /// the plan is the file people write and the lock is written only by this tool,
    /// so the lock stays behind until a command moves it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheMachinesPlanAskingFor('0.4.6');
    /// ```
    fn write_the_machines_plan_asking_for(
        &self,
        version: &str,
    ) {
        fs::write(self.machine_plan_file(), pinned_plan_text(version))
            .expect("write the machine's plan");
    }

    /// The checkout's plan and lock with its one row pinned to `version`.
    fn write_the_trees_pinned_plan_and_lock(
        &self,
        version: &str,
    ) {
        fs::write(self.tree_plan_file(), pinned_plan_text(version))
            .expect("write the checkout's pinned plan");
        fs::write(
            self.work().join(LOCK_FILE_NAME),
            pinned_lock_text(version),
        )
        .expect("write the checkout's pinned lock");
    }

    /// The checkout's plan edited to ask for `version`,
    /// with its lock left alone.
    fn write_the_trees_plan_asking_for(
        &self,
        version: &str,
    ) {
        fs::write(self.tree_plan_file(), pinned_plan_text(version))
            .expect("write the checkout's plan");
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

/// What:
/// The line of `printed` that holds `word`,
/// which is the sentence a control is about.
/// Why:
/// A run prints several sentences and one of them is the remedy under test,
/// so the commands have to be read from that sentence and not from whichever came first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = printed.split('\n').find((one) => one.includes(word)) ?? '';
/// ```
fn the_line_holding(
    printed: &str,
    word: &str,
) -> String {
    for line in printed.lines() {
        if line.contains(word) {
            return line.to_string();
        }
    }
    return String::new();
}

/// What:
/// The plan's text with its one row pinned to `version`.
/// Why:
/// The sentence's first step is an edit of this file,
/// and a pin is the shape where the lock cannot move until the plan does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinnedPlanText(version: string): string
/// ```
fn pinned_plan_text(version: &str) -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"cargo:{CRATE}\": {{\n      \"request\": \"cargo:{CRATE}@{version}\",\n      \"route\": \"cargo-binstall\",\n      \"manager\": \"cargo\",\n      \"packageId\": \"{CRATE}\",\n      \"bins\": [\"cli-git-native\"],\n      \"os\": [\"linux\"]\n    }}\n  }}\n}}\n"
    );
}

/// What:
/// The lock's text for the same pinned row,
/// signed with this crate's own `render_lock`.
/// Why:
/// `install` and `list` refuse a lock whose digest does not match,
/// so a fixture lock the tool is to read is the real thing and not text written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinnedLockText(version: string): string {
///   const row = `"cargo:${CRATE}":{..."version":"${version}"...}`;
///   return renderLock(parseLock(documentWith(row)));
/// }
/// ```
fn pinned_lock_text(version: &str) -> String {
    let row: String = format!(
        "\"cargo:{CRATE}\":{{\"request\":\"cargo:{CRATE}@{version}\",\"version\":\"{version}\",\"route\":\"cargo-binstall\",\"manager\":\"cargo\",\"packageId\":\"{CRATE}\",\"bins\":[\"cli-git-native\"],\"os\":[\"linux\"],\"env\":{{}},\"options\":{{}},\"artifacts\":{{}}}}"
    );
    let unsigned: String = format!("{{\"schemaVersion\":1,\"tools\":{{{row}}}}}");
    let parsed = parse_lock(ScopeKind::Repo, &unsigned, "the fixture's pinned lock")
        .expect("the fixture's pinned lock parses");
    return render_lock(&parsed.lock);
}

/// What:
/// The crate the fixture's rows name,
/// which its cargo record and its stand-in `cargo` both spell.
/// Why:
/// The record and the program that writes one have to agree on the crate name,
/// or the copy the run judges is a different crate's.
const CRATE: &str = "monochromatic-git-policy-cli";

/// What:
/// A stand-in for `cargo`,
/// this fixture's own and the only one here,
/// for the runs that install a version:
/// `binstall` writes the bin and the record a finished `cargo binstall --root` writes,
/// `uninstall` drops the crate's record line,
/// and any other call is refused.
/// Why:
/// A run here has no network,
/// so `cargo binstall` could not fetch the crate.
/// The stand-in is a stand-in and says so:
/// no claim about real cargo's output rests on it,
/// and the bin it writes is the fixture's own `cli-git-native`.
/// It removes no file:
/// this tool removes the old copy itself once cargo's record no longer names it,
/// which is the step that has to be real for the control to hold.
const STANDIN_CARGO: &str = "set -u
first=$1
shift
case $first in
  binstall)
    root=
    version=
    previous=
    for argument in \"$@\"; do
      if [ \"$previous\" = \"--root\" ]; then root=$argument; fi
      if [ \"$previous\" = \"--version\" ]; then version=$argument; fi
      previous=$argument
    done
    mkdir --parents \"$root/bin\"
    printf '#!/bin/sh\\necho managed %s\\n' \"$version\" > \"$root/bin/cli-git-native\"
    chmod 755 \"$root/bin/cli-git-native\"
    printf '[v1]\\n\"monochromatic-git-policy-cli %s (registry+https://github.com/rust-lang/crates.io-index)\" = [\"cli-git-native\"]\\n' \"$version\" > \"$root/.crates.toml\"
    exit 0
    ;;
  uninstall)
    root=
    previous=
    for argument in \"$@\"; do
      if [ \"$previous\" = \"--root\" ]; then root=$argument; fi
      previous=$argument
    done
    printf '[v1]\\n' > \"$root/.crates.toml\"
    exit 0
    ;;
esac
printf 'stand-in cargo: refusing `%s`\\n' \"$first\" >&2
exit 1
";

/// What:
/// Every command a printed sentence names,
/// in the order the sentence prints them,
/// as the text between the backticks that starts with one of the two programs.
/// Why:
/// A control on a sentence runs the command the sentence prints and not one the test typed,
/// so the command has to be read out of the text;
/// a sentence that names two steps is held for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandsPrintedIn(sentence: string): string[] {
///   return [...sentence.matchAll(/`((?:mpm-shadow|mpm) [a-z][^`]*)`/g)].map((found) => found[1]);
/// }
/// ```
fn commands_printed_in(sentence: &str) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    let mut rest: &str = sentence;
    while let Some(open) = rest.find('`') {
        let after_open: &str = &rest[open + 1..];
        let Some(close) = after_open.find('`') else {
            break;
        };
        let span: &str = &after_open[..close];
        let names_a_command: bool = span.starts_with("mpm-shadow ") || span.starts_with("mpm ");
        if names_a_command {
            commands.push(span.to_string());
        }
        rest = &after_open[close + 1..];
    }
    return commands;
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

/// The machine-wide sentence's own steps,
/// run as printed,
/// removing the old copy.
#[path = "old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs"]
mod the_printed_steps_remove_the_old_copy_machine_wide;

/// The checkout's sentence's own steps,
/// run as printed,
/// removing the old copy.
#[path = "old_copies/the_printed_steps_remove_the_old_copy_in_a_checkout.rs"]
mod the_printed_steps_remove_the_old_copy_in_a_checkout;
