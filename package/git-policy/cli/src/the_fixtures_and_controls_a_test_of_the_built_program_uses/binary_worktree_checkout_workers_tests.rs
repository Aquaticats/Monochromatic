//! What:
//!  The checkout of a new worktree runs with Git's parallel checkout switched on only when the person's own configuration says
//!  nothing about it,
//! through the built executable and a stand-in Git that records the command line it receives.
//! Why:
//!  Git's `checkout.workers` defaults to one worker,
//! and a twenty-thousand-file checkout measured several times faster with
//!  parallel workers.
//! The owner decided on 2026-11-03 (question tool,
//! against the coordinator's recommendation) "Pass only if
//!  unset":
//! a value the person set in any scope Git reads,
//! in `GIT_CONFIG_*` or in a `-c` they typed always wins,
//! so the
//!  wrapper adds `-c checkout.workers=0` only where nothing sets it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const step = theCheckoutStep(lines);
//! // expect(step.carriesTheOption()).toBe(true);
//! // with the key set anywhere: expect(lineOfTheAdd).not.toContain('checkout.workers=0');
//! ```

use super::support::bounded;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and the bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::the_changed_file_cut;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The option the wrapper adds,
/// which opens the recorded command line:
/// the wrapper puts its own hook-switching options after the
///  person's leading global options and before the subcommand.
const ADDED: &str = "-c checkout.workers=0 ";

/// What:
///  The fewest tracked paths a source may have and still be declined by the clone rung's changed-path cut,
///  and one changed path more than the cut that count is judged by,
///  both asked of the build's own cut for the fixture root's filesystem.
/// Why:
///  The control watches the checkout of a new worktree,
///  and the run it reads must be Git's own checkout rather than a rung's copies,
///  so the source must be one the cut declines;
///  the cut is a quarter of the tracked paths on ZFS and a hundredth of them,
///  never fewer than 500,
///  on every other filesystem,
///  so a count typed into this test would be right on one fixture root and wrong on the next;
///  the package's own function answers it for the kind its own reader gives the fixture root,
///  as the whole-tree limit's controls ask theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSourceTheCutDeclines(fixture: Fixture): { tracked: number; changed: number } {
///   const kind = filesystemKind(fixture.root) ?? 'other';
///   for (let tracked = 1; ; tracked += 1) {
///     const cut = theChangedFileCut(tracked, kind);
///     if (cut < tracked) return { tracked, changed: cut + 1 };
///   }
/// }
/// ```
fn a_source_the_cut_declines(fixture: &Fixture) -> (usize, usize) {
    // What: the fixture root's filesystem, as the build's own reader names it, and the answer the safest measured
    //  one gives where that reader cannot read the root.
    // Why: the cut is chosen by the filesystem, so the counts a control writes its files to must be too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = filesystemKind(fixture.root) ?? 'other';
    // ```
    let kind: FilesystemKind =
        filesystem_kind(fixture.root.as_path()).unwrap_or(FilesystemKind::Other);
    // What: the smallest count of tracked paths whose own cut is below it, grown one at a time.
    // Why: one changed path more than the cut declines the source, and the tracked count must leave room for them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let tracked = 1;
    // while (theChangedFileCut(tracked, kind) >= tracked) tracked += 1;
    // ```
    let mut tracked: usize = 1;
    loop {
        let cut: usize = the_changed_file_cut(tracked, kind);
        if cut < tracked {
            // What: the pair handed back, as a tuple: the tracked paths and one changed path more than their cut.
            // Why: the caller writes that many files and edits that many, and the add then reaches Git's own
            //  checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { tracked, changed: cut + 1 };
            // ```
            return (tracked, cut + 1);
        }
        tracked += 1;
    }
}

/// A repository,
/// and a stand-in Git ahead of real Git that appends every command line it receives to a log,
/// then runs real Git.
/// Its tracked paths carry changes enough for the clone rung's changed-path cut to decline the add,
/// counted for the root's own filesystem (`a_source_the_cut_declines`),
/// so Git's own checkout writes the new worktree on every filesystem the fixture root may be on:
/// the ladder asks that cut before it copies anything;
/// the snapshot rung needs a source that is a btrfs subvolume root,
/// which a fixture folder is on no filesystem,
/// so Git's own checkout is the run these controls watch.
fn recorded_repository(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    // What: the counts the clone rung's cut needs of this source on this fixture root.
    // Why: the repository below is written to them, so the add is declined by the cut and Git's checkout is the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { tracked, changed } = aSourceTheCutDeclines(fixture);
    // ```
    let (tracked, changed): (usize, usize) = a_source_the_cut_declines(fixture);
    // What: the source's tracked paths and their first content, written before the commit below.
    // Why: a tracked path is what the cut counts; an untracked file is no change to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = Array.from({ length: tracked }, (_, index) => `tracked-${index}.txt`);
    // for (const path of paths) writeFileSync(join(repo, path), "the person's first\n");
    // ```
    let mut paths: Vec<String> = Vec::new();
    for index in 0..tracked {
        // What: one path's name, and its first content in the repository.
        // Why: each of them becomes a tracked path the cut is asked about.
        let path: String = format!("tracked-{index}.txt");
        std::fs::write(repo.join(path.as_str()), b"the person's first\n").expect("tracked file");
        paths.push(path);
    }
    // What: the one commit that makes every path above tracked.
    // Why: `git status` counts tracked paths only, and the cut is asked of the index.
    git(fixture, repo.as_path(), &["add", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    // What: the edit itself: `changed` tracked files whose bytes and size differ from their index entries.
    // Why: `git status` counts them as changed tracked paths, which is the count the cut declines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of paths.slice(0, changed)) writeFileSync(join(repo, path), "the person's edit\n");
    // ```
    for path in paths[0..changed].iter() {
        std::fs::write(repo.join(path.as_str()), b"the person's edit\n").expect("the edit");
    }
    std::fs::create_dir(fixture.root.join("shim")).expect("shim directory");
    executable(fixture.root.join("shim/git").as_path(), b"#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CLI_GIT_TEST_SPAWN_LOG\"\nexec /usr/bin/git \"$@\"\n");
    let log: PathBuf = fixture.root.join("spawn.log");
    std::fs::write(&log, b"").expect("empty spawn log");
    return (repo, log);
}

/// Run `git <arguments>` through the wrapper in `repo` with the stand-in behind it and `extra` variables added;
/// return what the
///  caller saw and the command lines the stand-in recorded.
fn run_recorded(
    fixture: &Fixture,
    repo: &Path,
    log: &Path,
    arguments: &[&str],
    extra: &[(&str, &str)],
) -> (Observed, Vec<String>) {
    let mut path: OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(fixture.root.join("shim"));
    let mut command = bounded(
        fixture,
        fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
    );
    command
        .env("CLI_GIT_TEST_SPAWN_LOG", log)
        .current_dir(repo)
        .args(arguments);
    for (name, value) in extra {
        command.env(name, value);
    }
    let observed: Observed = observe(&mut command, b"");
    let lines: Vec<String> = std::fs::read_to_string(log)
        .expect("spawn log")
        .lines()
        .map(str::to_owned)
        .collect();
    return (observed, lines);
}

/// The one recorded line that is the checkout of the new worktree,
/// or the panic that says it was not run.
fn add_line(
    lines: &[String],
    observed: &Observed,
) -> String {
    let found: Vec<&String> = lines
        .iter()
        .filter(|line: &&String| {
            return line.contains("worktree add");
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one worktree add reached Git: {lines:?} {}",
        stderr_of(observed)
    );
    return found[0].clone();
}

/// What:
///  Which step of an add checked the new worktree's files out,
///  with the command line the stand-in recorded for it.
/// Why:
///  The option belongs to the checkout that makes the new worktree,
/// and two steps can be that checkout:
/// the person's own `git worktree add`,
/// and the wrapper's own `git reset --hard`,
/// which completes a worktree Git added `--no-checkout`
/// (`worktree_ladder_finish_git_checkout.rs`'s `checkout_like_git_with`).
/// A control that named the person's line alone would state a route a root can take only where no subvolume can be
/// made at the destination
/// (`worktree_subvolume.rs`'s `prepare_subvolume_destination`),
/// so the control reads which step was the checkout from the recorded lines instead of assuming one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutStep = { kind: 'the-persons-add' | 'the-wrappers-reset'; line: string };
/// ```
enum CheckoutStep {
    /// The person's own `git worktree add`,
    /// which checked the tree out itself.
    ThePersonsAdd(String),

    /// The wrapper's own `git reset --hard`,
    /// which completes a worktree Git added `--no-checkout`.
    TheWrappersReset(String),
}

impl CheckoutStep {
    /// What:
    ///  The command line the stand-in recorded for this step.
    /// Why:
    ///  A failing assertion prints the line it judged,
    /// so a reader of the log sees the command rather than a name for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const line = step.line();
    /// ```
    fn line(&self) -> &str {
        return match self {
            Self::ThePersonsAdd(line) | Self::TheWrappersReset(line) => line.as_str(),
        };
    }

    /// What:
    ///  The step's own name,
    /// as one of the two recorded shapes.
    /// Why:
    ///  The control prints it on every run,
    /// so a reader of a passing run learns which of the two checkouts this fixture root gave,
    /// and a reader of a failing one sees the shape beside the line it judged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const kind = step.kind();
    /// ```
    fn kind(&self) -> &'static str {
        return match self {
            Self::ThePersonsAdd(_) => "the person's worktree add",
            Self::TheWrappersReset(_) => "the wrapper's reset --hard",
        };
    }

    /// What:
    ///  Whether the recorded line puts `-c checkout.workers=0` immediately before the step's subcommand.
    /// Why:
    ///  Git takes `-c` only as a global option,
    /// and the wrapper's own step already carries `-C <destination>`,
    /// so the option may open the person's line or stand after that `-C`,
    /// and this is what a person's next `git` command reads either way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const carries = step.kind === 'the-persons-add'
    ///   ? line.startsWith('-c checkout.workers=0 ')
    ///   : line.includes('-c checkout.workers=0 reset --hard');
    /// ```
    fn carries_the_option(&self) -> bool {
        return match self {
            Self::ThePersonsAdd(line) => line.starts_with(ADDED) && line.contains(" worktree add "),
            Self::TheWrappersReset(line) => line.contains(format!("{ADDED}reset --hard").as_str()),
        };
    }
}

/// What:
///  The step that checked the new worktree out,
///  read from the lines the stand-in recorded.
/// Why:
///  The wrapper adds `--no-checkout` to the person's add when its own checkout completes the worktree,
/// so the recorded add line itself says which step was the checkout;
/// a run that recorded neither is a route this control does not know,
/// and it fails naming the lines rather than judging one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCheckoutStep(lines: string[], observed: Observed): CheckoutStep;
/// ```
fn the_checkout_step(
    lines: &[String],
    observed: &Observed,
) -> CheckoutStep {
    let add: String = add_line(lines, observed);
    if !add.contains("--no-checkout") {
        return CheckoutStep::ThePersonsAdd(add);
    }
    let resets: Vec<&String> = lines
        .iter()
        .filter(|line: &&String| {
            return line.contains(" reset --hard");
        })
        .collect();
    assert_eq!(
        resets.len(),
        1,
        "one reset --hard reached Git under the wrapper's --no-checkout add: {lines:?} {}",
        stderr_of(observed)
    );
    return CheckoutStep::TheWrappersReset(resets[0].clone());
}

/// With nothing set,
/// the checkout that makes the new worktree gets `-c checkout.workers=0` before its subcommand,
/// and succeeds:
/// the person's own add where the wrapper leaves that add to check the tree out,
/// and the wrapper's own `reset --hard` where it added `--no-checkout`.
/// Every fixture root this round ran reached the person's add,
/// because the fixture's source carries more changed tracked paths than the clone rung's changed-file cut allows
/// on the root's own filesystem;
/// the wrapper's own `reset --hard` is the shape a rung that ends after its `--no-checkout` add leaves,
/// and no arm of this round reached one.
#[test]
fn an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand() {
    let fixture: Fixture = fixture("workers-unset");
    let (repo, log) = recorded_repository(&fixture);
    let (observed, lines) = run_recorded(
        &fixture,
        repo.as_path(),
        log.as_path(),
        &["worktree", "add", "-b", "topic", "../topic"],
        &[],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    let step: CheckoutStep = the_checkout_step(&lines, &observed);
    // Which of the two checkouts this fixture root gave is a fact of the run, so it is said aloud rather than read
    // only when the assertion fails.
    eprintln!(
        "CHECKOUT OF THE WORKTREE: {} ({})",
        step.kind(),
        step.line()
    );
    assert!(
        step.carries_the_option(),
        "{}\n{}",
        step.line(),
        stderr_of(&observed)
    );
    assert!(
        fixture.root.join("topic/.git").exists(),
        "the worktree was made"
    );
    remove(&fixture);
}

/// A value in the repository's configuration,
/// any value,
/// stops the addition and leaves Git the person's value.
#[test]
fn a_checkout_workers_in_the_configuration_is_left_alone() {
    let fixture: Fixture = fixture("workers-config");
    let (repo, log) = recorded_repository(&fixture);
    for (index, value) in ["1", "4", "-1", "0"].iter().enumerate() {
        git(
            &fixture,
            repo.as_path(),
            &["config", "checkout.workers", value],
        );
        std::fs::write(&log, b"").expect("empty spawn log");
        let name: String = format!("topic{index}");
        let (observed, lines) = run_recorded(
            &fixture,
            repo.as_path(),
            log.as_path(),
            &[
                "worktree",
                "add",
                "-b",
                name.as_str(),
                format!("../{name}").as_str(),
            ],
            &[],
        );
        assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
        let line: String = add_line(&lines, &observed);
        assert!(
            !line.contains("checkout.workers"),
            "the person's value {value} stands alone: {line}"
        );
    }
    remove(&fixture);
}

/// A `-c checkout.workers=<n>` the person typed,
/// and the `GIT_CONFIG_*` variables,
/// are the person's value too.
#[test]
fn a_typed_option_or_an_environment_value_is_left_alone() {
    let fixture: Fixture = fixture("workers-typed");
    let (repo, log) = recorded_repository(&fixture);
    let (typed, typed_lines) = run_recorded(
        &fixture,
        repo.as_path(),
        log.as_path(),
        &[
            "-c",
            "checkout.workers=3",
            "worktree",
            "add",
            "-b",
            "typed",
            "../typed",
        ],
        &[],
    );
    assert_eq!(typed.code, Some(0), "{}", stderr_of(&typed));
    let typed_line: String = add_line(&typed_lines, &typed);
    assert!(
        typed_line.starts_with("-c checkout.workers=3 ")
            && !typed_line.contains("checkout.workers=0"),
        "{typed_line}"
    );
    std::fs::write(&log, b"").expect("empty spawn log");
    let environment = [
        ("GIT_CONFIG_COUNT", "1"),
        ("GIT_CONFIG_KEY_0", "checkout.workers"),
        ("GIT_CONFIG_VALUE_0", "2"),
    ];
    let (set, set_lines) = run_recorded(
        &fixture,
        repo.as_path(),
        log.as_path(),
        &["worktree", "add", "-b", "environment", "../environment"],
        &environment,
    );
    assert_eq!(set.code, Some(0), "{}", stderr_of(&set));
    let set_line: String = add_line(&set_lines, &set);
    assert!(!set_line.contains("checkout.workers"), "{set_line}");
    remove(&fixture);
}
