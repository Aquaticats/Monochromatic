//! What:
//!  Rung 2 of the cheap-worktree ladder through the built executable:
//! `git worktree add` from a clean worktree that is no subvolume is served by clones of its tracked files,
//! and the result equals what Git's own checkout makes.
//! Why:
//!  A clone shares data blocks with the source,
//! which Git's checkout never does,
//! so a shared physical extent is the sign
//!  that clones served the command;
//! contents,
//! status,
//! words and the ignored-state copy are compared with a control that real Git made from the same commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(physicalExtent('../topic/big.bin')).toBe(physicalExtent('big.bin'));
//! ```

use super::worktree_snapshot::{
    add_pair,
    age,
    commit_all,
    tracked,
    tracked_content,
};
use crate::support_btrfs_controls::on_btrfs_or_acknowledged;
use crate::support_first_physical_extent::first_physical_extent;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and the helpers of the snapshot controls.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_reflink_controls::on_a_reflink_capable_fixture;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
    stderr_without_wait_notices,
};
use crate::support_whole_tree_limit_controls::{
    on_a_filesystem_with_no_whole_tree_limit,
    on_a_filesystem_with_the_whole_tree_limit,
};
use crate::support_zfs_controls::run_wrapped_verbose;
use git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
    is_subvolume_root,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::the_smallest_mean_tracked_file;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    slot_of,
};

const SWEPT_SUFFIX_IN_CONTROL: &str = ".swept";
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// A repository that is an ordinary directory with a large aged file,
/// a second commit and an ignored directory.
fn ordinary_repository(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    tracked(repo.as_path(), ".gitignore", b"ignored/\n");
    tracked(repo.as_path(), "old.txt", b"old\n");
    tracked(repo.as_path(), "shared.txt", b"first\n");
    tracked(
        repo.as_path(),
        "big.bin",
        &(0..200_000u32)
            .flat_map(|value: u32| {
                return value.to_le_bytes();
            })
            .collect::<Vec<u8>>(),
    );
    commit_all(fixture, repo.as_path(), "first");
    std::fs::remove_file(repo.join("old.txt")).expect("delete");
    tracked(repo.as_path(), "shared.txt", b"second, longer\n");
    tracked(repo.as_path(), "new/added.txt", b"added\n");
    commit_all(fixture, repo.as_path(), "second");
    std::fs::create_dir_all(repo.join("ignored/pkg")).expect("ignored directory");
    std::fs::write(repo.join("ignored/pkg/index.js"), b"module.exports = 1;\n")
        .expect("ignored file");
    age(repo.join("ignored/pkg/index.js").as_path());
    return repo;
}

/// A clean worktree that is no subvolume is cloned:
/// the data blocks are shared,
/// the content equals the control,
/// the first status is clean,
/// and the caller sees Git's own words.
#[test]
fn a_clean_ordinary_main_checkout_is_cloned_and_equals_gits_own_checkout() {
    let fixture: Fixture = fixture("clone-main");
    if !on_btrfs_or_acknowledged(&fixture, "clone-main") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    let (created, control) = add_pair(
        &fixture,
        repo.as_path(),
        "topic",
        "control",
        &["-b", "NAME", "../NAME"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let wrapped: String = stderr_without_wait_notices(&created).replace("topic", "NAME");
    let git_words: String = stderr_of(&control).replace("control", "NAME");
    assert!(
        wrapped.starts_with(git_words.as_str()),
        "Git's own words come first: {wrapped}"
    );
    // Then the line that says why this was not a snapshot (the main checkout here is no subvolume), then the summary line of the
    //  ignored-state copy.
    let after_git: Vec<&str> = wrapped[git_words.len()..].lines().collect();
    assert!(
        after_git.first().is_some_and(|line: &&str| {
            return line.starts_with(
                "monochromatic-git-policy-cli: this worktree was not made as a snapshot",
            );
        }),
        "{wrapped}"
    );
    assert!(
        after_git.get(1).is_some_and(|line: &&str| {
            return line.starts_with("monochromatic-git-policy-cli: copied ");
        }),
        "then the summary line of the ignored-state copy: {wrapped}"
    );
    assert_eq!(
        String::from_utf8_lossy(&created.stdout),
        String::from_utf8_lossy(&control.stdout)
    );
    let topic: PathBuf = fixture.root.join("topic");
    assert!(
        is_subvolume_root(topic.as_path()).expect("probe"),
        "the clones went into a subvolume"
    );
    assert_eq!(
        first_physical_extent(topic.join("big.bin").as_path()),
        first_physical_extent(repo.join("big.bin").as_path()),
        "a clone shares the extent"
    );
    assert_ne!(
        first_physical_extent(fixture.root.join("control/big.bin").as_path()),
        first_physical_extent(repo.join("big.bin").as_path()),
        "Git's checkout wrote its own"
    );
    assert_eq!(
        tracked_content(&fixture, topic.as_path()),
        tracked_content(&fixture, fixture.root.join("control").as_path())
    );
    assert_eq!(
        git(
            &fixture,
            topic.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        )
        .stdout,
        b"",
        "clean on the first status"
    );
    assert!(
        topic.join("ignored").exists(),
        "the clones carry no ignored state; the copy of the main checkout does"
    );
    remove(&fixture);
}

/// An older target gets the difference applied by Git on top of the clones,
/// and equals the control.
#[test]
fn an_older_target_commit_is_cloned_and_updated() {
    let fixture: Fixture = fixture("clone-older");
    if !on_btrfs_or_acknowledged(&fixture, "clone-older") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    let (created, _control) = add_pair(
        &fixture,
        repo.as_path(),
        "old",
        "oldcontrol",
        &["--detach", "../NAME", "HEAD~1"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let old: PathBuf = fixture.root.join("old");
    assert_eq!(
        first_physical_extent(old.join("big.bin").as_path()),
        first_physical_extent(repo.join("big.bin").as_path())
    );
    assert_eq!(
        std::fs::read(old.join("shared.txt")).expect("shared"),
        b"first\n"
    );
    assert!(old.join("old.txt").is_file() && !old.join("new").exists());
    assert_eq!(
        tracked_content(&fixture, old.as_path()),
        tracked_content(&fixture, fixture.root.join("oldcontrol").as_path())
    );
    assert_eq!(
        git(&fixture, old.as_path(), &["status", "--porcelain=v1"]).stdout,
        b""
    );
    remove(&fixture);
}

/// A source whose only change is a tracked edit and whose tree is below the whole-tree limit is cloned from by
/// nothing:
/// Git's checkout runs and the log names no clone.
/// The control needs a root the rung could serve on,
/// so its answer is the limit's and not a filesystem's refusal,
/// and a root whose filesystem gives the limit a value at all:
/// the project dropped the whole-tree limit on btrfs,
/// because the round that measured the dirty shapes there found the clone no slower than Git's own checkout on
/// every one
/// (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
/// "The dirty-tree limit on Btrfs (D2)"),
/// so a dirty source on a btrfs root is cloned whatever its size and this control has no route to state there.
#[test]
fn a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned() {
    let fixture: Fixture = fixture("clone-dirty");
    if !on_a_reflink_capable_fixture(
        &fixture,
        "a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned",
    ) {
        remove(&fixture);
        return;
    }
    if !on_a_filesystem_with_the_whole_tree_limit(
        &fixture,
        "a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned",
    ) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    // A tracked change, which is the shape the whole-tree limit was measured on: the tree's few hundred kilobytes sit
    // far below the limit's bytes, so the add takes Git's own checkout.
    std::fs::write(repo.join("shared.txt"), b"the person's edit\n").expect("the edit");
    let created: Observed = run_wrapped_verbose(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "plain", "../plain"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    assert!(
        !stderr_of(&created).contains("clones served"),
        "the whole-tree limit sent the add to Git's own checkout: {}",
        stderr_of(&created)
    );
    let plain: PathBuf = fixture.root.join("plain");
    let control: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "control", "../control"],
    );
    assert_eq!(control.code, Some(0), "{}", stderr_of(&control));
    assert_eq!(
        tracked_content(&fixture, plain.as_path()),
        tracked_content(&fixture, fixture.root.join("control").as_path()),
        "Git's own checkout wrote the worktree"
    );
    assert_eq!(
        git(
            &fixture,
            plain.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        )
        .stdout,
        b"",
        "clean on the first status"
    );
    remove(&fixture);
}

/// A source whose only tracked change leaves its tree below the whole-tree limit is cloned:
/// the project gives a btrfs root no such limit,
/// because the round that measured the dirty shapes there found the clone no slower than Git's own checkout on
/// every one,
/// so a source with changes is cloned whatever its size and the log names the clone.
/// The control needs a root the rung could serve on and a root the decision exempted,
/// so its answer is that decision's and not a filesystem's refusal.
#[test]
fn a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned() {
    let fixture: Fixture = fixture("clone-dirty-no-limit");
    if !on_a_reflink_capable_fixture(
        &fixture,
        "a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned",
    ) {
        remove(&fixture);
        return;
    }
    if !on_a_filesystem_with_no_whole_tree_limit(
        &fixture,
        "a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned",
    ) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    // The same shape as the control above: one tracked change, and the tree's few hundred kilobytes well below any
    // whole-tree limit this build could hold.
    std::fs::write(repo.join("shared.txt"), b"the person's edit\n").expect("the edit");
    let created: Observed = run_wrapped_verbose(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "plain", "../plain"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let plain: PathBuf = fixture.root.join("plain");
    assert!(
        stderr_of(&created).contains(format!("clones served {}", plain.display()).as_str()),
        "the clone rung served a source with changes on a root the decision exempted: {}",
        stderr_of(&created)
    );
    let control: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "control", "../control"],
    );
    assert_eq!(control.code, Some(0), "{}", stderr_of(&control));
    assert_eq!(
        tracked_content(&fixture, plain.as_path()),
        tracked_content(&fixture, fixture.root.join("control").as_path()),
        "the bytes are Git's own checkout's"
    );
    assert_eq!(
        git(
            &fixture,
            plain.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        )
        .stdout,
        b"",
        "clean on the first status"
    );
    remove(&fixture);
}

/// A source whose only difference is an untracked file is cloned:
/// the untracked file is no tracked change,
/// so the rule for a source with no tracked change judges it,
/// the log names the clone,
/// and the new worktree holds Git's own bytes.
#[test]
fn an_untracked_only_source_is_cloned() {
    let fixture: Fixture = fixture("clone-untracked-only");
    if !on_a_reflink_capable_fixture(&fixture, "an_untracked_only_source_is_cloned") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    std::fs::write(repo.join("untracked.txt"), b"u").expect("untracked");
    let created: Observed = run_wrapped_verbose(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "-b", "topic", ".claude/worktrees/topic"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let topic: PathBuf = fixture.root.join("topic");
    assert!(
        stderr_of(&created).contains(format!("clones served {}", topic.display()).as_str()),
        "the clone rung served the add: {}",
        stderr_of(&created)
    );
    let control: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "control", "../control"],
    );
    assert_eq!(control.code, Some(0), "{}", stderr_of(&control));
    assert_eq!(
        tracked_content(&fixture, topic.as_path()),
        tracked_content(&fixture, fixture.root.join("control").as_path()),
        "the bytes are Git's own checkout's"
    );
    assert_eq!(
        git(
            &fixture,
            topic.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        )
        .stdout,
        b"",
        "clean on the first status"
    );
    assert!(
        !topic.join("untracked.txt").exists(),
        "an untracked file of the source reaches no worktree"
    );
    remove(&fixture);
}

/// The one line an add whose clone was declined prints,
///  found by the lead it starts with,
///  and read for the words that make it an account of an add that succeeded.
fn the_line_a_declined_add_prints(observed: &Observed) -> String {
    let said: String = stderr_of(observed);
    let lines: Vec<String> = said
        .lines()
        .filter(|line: &&str| {
            return line.starts_with(
                "monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because ",
            );
        })
        .map(str::to_string)
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "exactly one line says who wrote the worktree: {said}"
    );
    let line: &String = &lines[0];
    assert!(
        line.contains("would have been slower than Git writing them"),
        "the line says why the files were written rather than copied: {line}"
    );
    assert!(
        !line.contains("this rung") && !line.contains("declines") && !line.contains("too small"),
        "the line reads as an account of the add and names no internal step: {line}"
    );
    return lines[0].clone();
}

/// The add did what was asked:
///  the new worktree is at the source's commit,
///  Git's own status there is empty,
///  it holds exactly the tracked files,
///  and the source registers it.
fn the_worktree_is_whole(
    fixture: &Fixture,
    repo: &Path,
    worktree: &Path,
) {
    assert_eq!(
        porcelain(fixture, worktree),
        "",
        "clean on the first status in {}",
        worktree.display()
    );
    let there: Output = git(fixture, worktree, &["rev-parse", "HEAD"]);
    let source: Output = git(fixture, repo, &["rev-parse", "HEAD"]);
    assert_eq!(
        String::from_utf8_lossy(there.stdout.as_slice()),
        String::from_utf8_lossy(source.stdout.as_slice()),
        "the new worktree stands at the source's commit"
    );
    let tracked_here: Output = git(fixture, worktree, &["ls-files"]);
    let tracked_there: Output = git(fixture, repo, &["ls-files"]);
    assert_eq!(
        tracked_here
            .stdout
            .split(|byte: &u8| {
                return *byte == b'\n';
            })
            .filter(|name: &&[u8]| {
                return !name.is_empty();
            })
            .count(),
        tracked_there
            .stdout
            .split(|byte: &u8| {
                return *byte == b'\n';
            })
            .filter(|name: &&[u8]| {
                return !name.is_empty();
            })
            .count(),
        "the new worktree holds every tracked file"
    );
    let registered: Output = git(fixture, repo, &["worktree", "list", "--porcelain"]);
    assert!(
        String::from_utf8_lossy(registered.stdout.as_slice())
            .lines()
            .any(|line: &str| {
                return line == format!("worktree {}", worktree.display());
            }),
        "the source registers the new worktree: {}",
        String::from_utf8_lossy(registered.stdout.as_slice())
    );
}

/// What:
///  An add whose clone the whole-tree limit declined says Git's own checkout wrote the worktree,
///  says the copy would have been slower with the bytes it compared,
///  ends in status 0,
///  and leaves a whole worktree.
/// Why:
///   The owner's requirement is that such an add never look to the person as if it failed
///   (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///   "The run a clone limit is judged against"):
/// the words and the status are the two halves of what a person meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const created = wrapped(repo, ['worktree', 'add', '-b', 'plain', '../plain']);
/// expect(created.code).toBe(0); expect(stderrOf(created)).toContain('they come to'); expect(theWorktreeIsWhole).toBe(true);
/// ```
#[test]
fn a_source_below_the_whole_tree_limit_says_gits_checkout_wrote_the_worktree() {
    let name: &str = "a_source_below_the_whole_tree_limit_says_gits_checkout_wrote_the_worktree";
    let fixture: Fixture = fixture("declined-line-whole-tree");
    if !on_a_reflink_capable_fixture(&fixture, name) {
        remove(&fixture);
        return;
    }
    if !on_a_filesystem_with_the_whole_tree_limit(&fixture, name) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    std::fs::write(repo.join("shared.txt"), b"the person's edit\n").expect("the edit");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "-b", "plain", "../plain"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let line: String = the_line_a_declined_add_prints(&created);
    assert!(
        line.contains("they come to"),
        "the line names the bytes the tracked files come to: {line}"
    );
    assert!(
        line.contains(
            git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG
                .to_string()
                .as_str()
        ),
        "and the limit a copy needs to be quicker: {line}"
    );
    the_worktree_is_whole(
        &fixture,
        repo.as_path(),
        fixture.root.join("plain").as_path(),
    );
    remove(&fixture);
}

/// What:
///  An add whose clone the mean-file edge declined says the same,
///  with the mean it compared,
///  and leaves a whole worktree in status 0.
/// Why:
///   A clean source is declined by a second limit with its own numbers,
/// so the words and the status are held here as they are for the whole-tree limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderrOf(created)).toContain('they average'); expect(created.code).toBe(0);
/// ```
#[test]
fn a_source_below_the_mean_file_edge_says_gits_checkout_wrote_the_worktree() {
    let name: &str = "a_source_below_the_mean_file_edge_says_gits_checkout_wrote_the_worktree";
    let fixture: Fixture = fixture("declined-line-mean");
    if !on_a_reflink_capable_fixture(&fixture, name) {
        remove(&fixture);
        return;
    }
    let kind: FilesystemKind =
        filesystem_kind(fixture.root.as_path()).unwrap_or(FilesystemKind::Other);
    let Some(edge) = the_smallest_mean_tracked_file(kind) else {
        eprintln!(
            "MEAN-FILE LIMIT CONTROL NOT RUN: {name} (the fixture root {} is on {kind:?}, whose filesystem the project's answer gives no mean-file edge, so a clean source there is cloned whatever its mean)",
            fixture.root.display()
        );
        remove(&fixture);
        return;
    };
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    tracked(repo.as_path(), "one.txt", b"a byte\n");
    tracked(repo.as_path(), "two.txt", b"a byte\n");
    commit_all(&fixture, repo.as_path(), "a clean tree of tiny files");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "-b", "plain", "../plain"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let line: String = the_line_a_declined_add_prints(&created);
    assert!(
        line.contains("they average"),
        "the line names the mean it compared: {line}"
    );
    // ZFS has a measured edge of its own. Check the value in its sentence so a number in a path cannot satisfy it.
    assert!(
        line.contains(format!("a copy needs {edge} bytes a file or more").as_str()),
        "the line gives the threshold for {kind:?}: {line}"
    );
    the_worktree_is_whole(
        &fixture,
        repo.as_path(),
        fixture.root.join("plain").as_path(),
    );
    remove(&fixture);
}

/// What:
///  An add whose clone the changed-path cut declined says the same,
///  with the two counts and the cut it compared,
///  and leaves a whole worktree in status 0.
/// Why:
///   The cut applies on every filesystem,
///  so this is the reason a person meets on a btrfs root,
/// where the two size limits have no value:
/// the arm runs where the fixture root's filesystem gives the whole-tree limit nothing,
/// because a small tree with changes would otherwise be declined by the size first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderrOf(created)).toContain('have changes'); expect(created.code).toBe(0);
/// ```
#[test]
fn a_source_over_the_changed_path_cut_says_gits_checkout_wrote_the_worktree() {
    let name: &str = "a_source_over_the_changed_path_cut_says_gits_checkout_wrote_the_worktree";
    let fixture: Fixture = fixture("declined-line-cut");
    if !on_a_reflink_capable_fixture(&fixture, name) {
        remove(&fixture);
        return;
    }
    if !on_a_filesystem_with_no_whole_tree_limit(&fixture, name) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // The cut has a floor of changed paths, so this tree must hold more tracked paths than that floor.
    // The control runs on a root that can reflink and has no whole-tree limit, which is btrfs, so it takes the
    // cut every filesystem but ZFS takes.
    let cut: usize = git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::the_changed_file_cut(
        0,
        FilesystemKind::Other,
    );
    let files: usize = cut + 2;
    for index in 0..files {
        tracked(
            repo.as_path(),
            format!("file-{index}.txt").as_str(),
            b"the commit's bytes\n",
        );
    }
    commit_all(&fixture, repo.as_path(), "a tree of the cut's paths");
    for index in 0..cut + 1 {
        std::fs::write(
            repo.join(format!("file-{index}.txt").as_str()),
            b"the person's change\n",
        )
        .expect("the change");
    }
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "-b", "plain", "../plain"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let line: String = the_line_a_declined_add_prints(&created);
    assert!(
        line.contains(format!("{} of its {} tracked files have changes", cut + 1, files).as_str()),
        "the line names the two counts it compared: {line}"
    );
    assert!(
        line.contains(format!("no more than {cut} of them changed").as_str()),
        "and the cut a copy needs to be quicker: {line}"
    );
    the_worktree_is_whole(
        &fixture,
        repo.as_path(),
        fixture.root.join("plain").as_path(),
    );
    remove(&fixture);
}

/// What:
///  A reflink add that registers a slot name clears an old swept mark of that name.
/// Why:
///  The mark belongs to an earlier cut-off add's folder,
///  not to the worktree this add has just created and registered;
///  a later hand deletion must not be explained by the old mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(mark); wrapped(repo, ['worktree', 'add', '-b', 'topic', '../topic']); expect(exists(mark)).toBe(false);
/// ```
#[test]
fn a_reflink_add_clears_the_slots_swept_mark() {
    let name: &str = "a_reflink_add_clears_the_slots_swept_mark";
    let fixture: Fixture = fixture("reflink-add-swept");
    if !on_a_reflink_capable_fixture(&fixture, name) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = ordinary_repository(&fixture);
    let destination: PathBuf = repo.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(destination.parent().expect("the worktrees folder"))
        .expect("the worktrees folder");
    let slot: String = slot_of(destination.as_path()).expect("the slot name");
    let home: PathBuf = home_folder(repo.join(".git").as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let mark: PathBuf = home.join(format!("{slot}{SWEPT_SUFFIX_IN_CONTROL}"));
    std::fs::write(mark.as_path(), b"cut-off add\n").expect("an old mark");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "-b", "topic", ".claude/worktrees/topic"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    assert!(
        is_subvolume_root(destination.as_path()).expect("probe"),
        "the reflink ladder served the add"
    );
    assert!(!mark.exists(), "the reflink add cleared the old mark");
    remove(&fixture);
}
