//! A fetch or pull that would cut the history every linked worktree shares is refused through the built executable,
//! against real Git and a local remote.

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use std::ffi::OsStr;
use std::path::PathBuf;

/// The start of this policy's finding,
/// as it stands inside the finding line.
const FINDING: &str = "\"policyId\":\"shallow-fetch\"";

/// The option of the refusal.
const OPT_OUT: &str = "--no-enforce-shallow-fetch";

/// A repository whose `main` holds more than one commit,
/// with a linked worktree and a local remote.
struct World {
    /// The main checkout.
    main: PathBuf,
    /// The linked worktree,
    /// on the branch `topic`.
    linked: PathBuf,
}

/// The remote's address as a URL,
/// so Git fetches through its transport and honors a depth.
fn world(
    fixture: &Fixture,
    with_linked_worktree: bool,
) -> World {
    let main: PathBuf = repository(fixture, OsStr::new("repo"));
    git(
        fixture,
        main.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=second"],
    );
    git(fixture, main.as_path(), &["tag", "old", "HEAD~1"]);
    let bare: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &["init", "--quiet", "--bare", bare.to_str().expect("path")],
    );
    let url: String = format!("file://{}", bare.display());
    git(
        fixture,
        main.as_path(),
        &["remote", "add", "origin", url.as_str()],
    );
    git(
        fixture,
        main.as_path(),
        &["push", "--quiet", "--tags", "-u", "origin", "main"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    if with_linked_worktree {
        git(
            fixture,
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "topic",
                linked.to_str().expect("path"),
            ],
        );
    }
    return World {
        main,
        linked,
    };
}

/// Assert the command was refused by this policy and the repository stayed whole.
fn assert_refused(
    observed: &Observed,
    world: &World,
    command: &[&str],
) {
    let stderr: String = stderr_of(observed);
    assert_eq!(observed.code, Some(1), "{command:?}: {stderr}");
    assert!(stderr.contains(FINDING), "{command:?}: {stderr}");
    assert!(stderr.contains("every worktree"), "{command:?}: {stderr}");
    assert!(
        stderr.contains("Leave the option out"),
        "{command:?}: {stderr}"
    );
    assert!(
        stderr.contains("scratch repository"),
        "{command:?}: {stderr}"
    );
    assert!(stderr.contains(OPT_OUT), "{command:?}: {stderr}");
    assert!(
        !world.main.join(".git/shallow").exists(),
        "{command:?} made the repository shallow"
    );
}

/// Assert the command ran without this policy's finding.
fn assert_passed(
    observed: &Observed,
    command: &[&str],
) {
    let stderr: String = stderr_of(observed);
    assert_eq!(observed.code, Some(0), "{command:?}: {stderr}");
    assert!(!stderr.contains(FINDING), "{command:?}: {stderr}");
}

/// The command with the option of the refusal directly after its first word.
fn with_opt_out<'a>(command: &[&'a str]) -> Vec<&'a str> {
    let mut changed: Vec<&str> = command.to_vec();
    changed.insert(1, OPT_OUT);
    return changed;
}

/// Each option of the kind,
/// attached,
/// separate and shortened,
/// for `fetch` and `pull`.
const CUTTING: &[&[&str]] = &[
    &["fetch", "--depth=1", "origin", "main"],
    &["fetch", "--depth", "1", "origin", "main"],
    &["fetch", "--dep=1", "origin", "main"],
    &["fetch", "origin", "main", "--depth=1"],
    &["fetch", "--shallow-since=2000-01-01", "origin", "main"],
    &["fetch", "--shallow-since", "2000-01-01", "origin", "main"],
    &["fetch", "--shallow-exclude=old", "origin", "main"],
    &["fetch", "--shallow-exclude", "old", "origin", "main"],
    &["fetch", "--shallow-e=old", "origin", "main"],
    &["fetch", "--deepen=1", "origin", "main"],
    &["fetch", "--deepen", "1", "origin", "main"],
    &["fetch", "--update-shallow", "origin", "main"],
    &["fetch", "--update-sh", "origin", "main"],
    &["pull", "--depth=1", "origin", "main"],
    &["pull", "--depth", "1", "origin", "main"],
    &["pull", "--dep=1", "origin", "main"],
    &["pull", "--shallow-since=2000-01-01", "origin", "main"],
    &["pull", "--shallow-exclude=old", "origin", "main"],
    &["pull", "--deepen=1", "origin", "main"],
    &["pull", "--update-shallow", "origin", "main"],
];

/// Every spelling is refused in the main checkout and in the linked worktree,
/// and goes through with the option of the
/// refusal.
#[test]
fn every_cutting_fetch_is_refused_and_its_opt_out_passes() {
    let fixture: Fixture = fixture("shallow-fetch-refused");
    let world: World = world(&fixture, true);
    let shallow: PathBuf = world.main.join(".git/shallow");
    let mut cut: usize = 0;
    for command in CUTTING {
        for directory in [world.main.as_path(), world.linked.as_path()] {
            assert_refused(&run_wrapped(&fixture, directory, command), &world, command);
            let escaped: Vec<&str> = with_opt_out(command);
            assert_passed(
                &run_wrapped(&fixture, directory, escaped.as_slice()),
                escaped.as_slice(),
            );
            if shallow.exists() {
                cut += 1;
                std::fs::remove_file(shallow.as_path()).expect("whole again for the next command");
            }
        }
    }
    // The positive control of the refusals: the commands let through do cut this repository.
    assert!(
        cut > 0,
        "no command let through made the repository shallow"
    );
    remove(&fixture);
}

/// An alias that names a depth is refused as the command it runs,
/// and a depth taken back is not.
#[test]
fn an_alias_is_refused_and_a_depth_taken_back_is_not() {
    let fixture: Fixture = fixture("shallow-fetch-alias");
    let world: World = world(&fixture, true);
    git(
        &fixture,
        world.main.as_path(),
        &["config", "alias.cut", "fetch --depth=1"],
    );
    let aliased: &[&str] = &["cut", "origin", "main"];
    assert_refused(
        &run_wrapped(&fixture, world.linked.as_path(), aliased),
        &world,
        aliased,
    );
    let taken_back: &[&str] = &["fetch", "--depth=1", "--no-depth", "origin", "main"];
    assert_passed(
        &run_wrapped(&fixture, world.linked.as_path(), taken_back),
        taken_back,
    );
    assert!(!world.main.join(".git/shallow").exists());
    remove(&fixture);
}

/// Without a linked worktree a depth cuts nobody else's history,
/// so it is Git's business.
#[test]
fn a_repository_without_linked_worktrees_passes() {
    let fixture: Fixture = fixture("shallow-fetch-alone");
    let world: World = world(&fixture, false);
    let command: &[&str] = &["fetch", "--depth=1", "origin", "main"];
    assert_passed(
        &run_wrapped(&fixture, world.main.as_path(), command),
        command,
    );
    assert!(world.main.join(".git/shallow").exists());
    remove(&fixture);
}

/// A repository that is shallow already passes,
/// as on a CI runner,
/// and `--unshallow` is the way back.
#[test]
fn a_shallow_repository_passes_and_can_be_made_whole() {
    let fixture: Fixture = fixture("shallow-fetch-already");
    let world: World = world(&fixture, true);
    let cut: &[&str] = &["fetch", OPT_OUT, "--depth=1", "origin", "main"];
    assert_passed(&run_wrapped(&fixture, world.linked.as_path(), cut), cut);
    assert!(world.main.join(".git/shallow").exists());
    for command in [
        &["fetch", "--depth=1", "origin", "main"],
        &["pull", "--depth=1", "origin", "main"],
    ] {
        assert_passed(
            &run_wrapped(&fixture, world.linked.as_path(), command),
            command,
        );
    }
    let back: &[&str] = &["fetch", "--unshallow", "origin"];
    assert_passed(&run_wrapped(&fixture, world.linked.as_path(), back), back);
    assert!(!world.main.join(".git/shallow").exists());
    remove(&fixture);
}
