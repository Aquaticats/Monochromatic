//! What:
//!  The pool of finished shadow repositories of a worktree Git no longer lists,
//! through the built executable:
//! the next landing removes it,
//! an ordinary command before it reads nothing of it,
//! and one of a worktree Git still lists never goes,
//! with what a member links to left alone.
//! Why:
//!  A worktree removed by a route the wrapper cannot see
//! (`git worktree prune`,
//! a registration deleted by hand) leaves the members of the pool for a worktree that is gone.
//! They are private repositories with their links into this one,
//! and no commit can ever claim one,
//!  so the commit service collects them beside the landing loop
//! (`shadow_pool.rs`,
//! `sweep_gone_worktrees`).
//!  The folder is the repository's own state and no control of a library call can show that a real landing
//!  removes it,
//! so these controls run the program a person runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mkdir(join(repo, '.git/monochromatic-git-policy-cli-shadow-pool/worktree-wt/member-a'));
//! // commit(); expect(await waitUntilGone(poolOfGoneWorktree)).toBe(true);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The fixture and the bounded wrapped command.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    run_wrapped,
    stderr_of,
};
/// One commit that lands through the service,
/// so the service's landing sweep runs.
use super::commit::run_commit;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    SHADOW_DRAWN_FOLDER,
    SHADOW_POOL_FOLDER,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for the landing sweep to remove what it planted.
const SWEEP_PATIENCE: Duration = Duration::from_secs(60);

/// What:
///  One member of a worktree's pool,
///  with a link where the creation puts one,
///  as a commit that took a member ahead left it.
fn a_pool_folder(
    common: &Path,
    key: &str,
) -> PathBuf {
    let member: PathBuf = common
        .join(SHADOW_POOL_FOLDER)
        .join(key)
        .join("member-a-finished-shadow");
    std::fs::create_dir_all(member.join("objects/info").as_path()).expect("a member");
    std::fs::write(
        member.join("config").as_path(),
        b"[core]\n\trepositoryformatversion = 0\n",
    )
    .expect("the member's config");
    std::fs::write(member.join("HEAD").as_path(), b"ref: refs/heads/main\n")
        .expect("the member's placeholder head");
    // The member's own entries are links to this repository's, so a removal that followed one would reach them.
    std::os::unix::fs::symlink(
        common.join("objects").as_path(),
        member.join("objects-kept").as_path(),
    )
    .expect("a link into the repository");
    return common.join(SHADOW_POOL_FOLDER).join(key);
}

/// What:
///  A landing removes the pool of a worktree Git no longer lists,
///  and an ordinary command before it leaves the pool alone.
/// Why:
///   `git worktree prune` runs in the repository and removes the registration alone,
///  so the pool of that worktree waits for the next landing,
///  whose service collects it beside the loop.
///  The member's link points at the repository's object directory,
///  which is still there afterwards:
///  nothing here follows a link.
#[test]
fn a_landing_removes_the_pool_of_a_worktree_git_no_longer_lists() {
    let fixture: Fixture = fixture("pool-of-a-pruned-worktree");
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        &fixture,
        OsStr::new("repo"),
    );
    let common: PathBuf = repo.join(".git");
    let gone: PathBuf = a_pool_folder(common.as_path(), "worktree-a-worktree-that-was-pruned");
    let main: PathBuf = a_pool_folder(common.as_path(), "main");
    // The landing's own commit may take a member of this pool, so a file no commit takes shows whether the sweep came.
    let kept: PathBuf = main.join("a-file-no-commit-takes");
    std::fs::write(kept.as_path(), b"").expect("a file beside the members");
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(
        observed.code,
        Some(0),
        "the command the person asked for still runs: {}",
        stderr_of(&observed)
    );
    assert!(
        gone.is_dir(),
        "an ordinary command leaves the pool for the next landing"
    );
    land_one_commit(&fixture, repo.as_path());
    wait_until_gone("the pool of the pruned worktree", gone.as_path());
    assert!(
        kept.is_file(),
        "the sweep leaves the main checkout's pool alone"
    );
    assert!(
        std::fs::symlink_metadata(common.join("objects").as_path()).is_ok(),
        "what the member linked to is still there"
    );
    remove(&fixture);
}

/// Make one commit land through the wrapper and its service,
///  so the service's landing sweep runs.
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(repo + '/landing.txt', 'landing\n'); git(repo, ['add', '--', 'landing.txt']); expect(runCommit(...).code).toBe(0);
/// ```
fn land_one_commit(
    fixture: &Fixture,
    repo: &Path,
) {
    std::fs::write(repo.join("landing.txt"), b"landing\n").expect("a file to commit");
    git(fixture, repo, &["add", "--", "landing.txt"]);
    let landed: Observed = run_commit(
        fixture,
        repo,
        &[
            "commit",
            "--quiet",
            "--message=landing",
            "--",
            "landing.txt",
        ],
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the landing failed: {}",
        stderr_of(&landed)
    );
}

/// Wait until `path` is gone,
///  bounded by this file's patience,
///  and fail naming what still stood.
/// In TS you'd write (pseudocode):
/// ```ts
/// while (exists(path)) { if (elapsed > SWEEP_PATIENCE) throw new Error(what); }
/// ```
fn wait_until_gone(
    what: &str,
    path: &Path,
) {
    let began: Instant = Instant::now();
    while std::fs::symlink_metadata(path).is_ok() {
        assert!(
            began.elapsed() < SWEEP_PATIENCE,
            "{what} still stands at {} after {:?}",
            path.display(),
            SWEEP_PATIENCE
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  A landing removes a drawn shadow nothing renewed and leaves one a commit holds,
///  and an ordinary command before it leaves both alone.
/// Why:
///  A drawn tree is used where it stands,
///  so no other sweep reaches it:
///  the pool's own removal takes the pool's folder,
///  and the release of a commit's scratch takes the scratch tree.
///  The landing's sweep collects what a killed command left,
///  and the age is the scratch tree's own,
///  so a tree a live command renews is never old enough.
#[test]
fn a_landing_removes_a_drawn_shadow_nothing_renewed_and_leaves_a_fresh_one() {
    let fixture: Fixture = fixture("drawn-shadow-swept");
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        &fixture,
        OsStr::new("repo"),
    );
    let common: PathBuf = repo.join(".git");
    let drawn: PathBuf = common.join(SHADOW_DRAWN_FOLDER).join("main");
    let held: PathBuf = drawn.join("drawn-a-tree-a-commit-holds");
    let stopped: PathBuf = drawn.join("drawn-a-tree-a-command-that-stopped");
    std::fs::create_dir_all(held.as_path()).expect("a tree a commit holds");
    std::fs::create_dir_all(stopped.as_path()).expect("a tree nothing renews");
    let abandoned: std::time::Duration = std::time::Duration::from_secs(3 * 60 * 60);
    std::fs::File::open(stopped.as_path())
        .expect("the stopped tree")
        .set_modified(std::time::SystemTime::now() - abandoned)
        .expect("an age");
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(
        observed.code,
        Some(0),
        "the command the person asked for still runs: {}",
        stderr_of(&observed)
    );
    assert!(
        stopped.is_dir(),
        "an ordinary command leaves the drawn tree for the next landing"
    );
    land_one_commit(&fixture, repo.as_path());
    wait_until_gone("the drawn tree nothing renewed", stopped.as_path());
    assert!(held.is_dir(), "the tree a command is renewing stays");
    remove(&fixture);
}

/// What:
///  A landing keeps the pool of a worktree Git still lists.
/// Why:
///   Git's own list still names a linked worktree whose checkout is gone until `git worktree prune` runs,
///  and it names every worktree Git is adding before its checkout exists.
///  Its pool is the pool of a worktree that is there,
///  so a sweep of a landing while the worktree stands removes nothing.
#[test]
fn a_landing_keeps_the_pool_of_a_worktree_git_lists() {
    let fixture: Fixture = fixture("pool-of-a-listed-worktree");
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        &fixture,
        OsStr::new("repo"),
    );
    let common: PathBuf = repo.join(".git");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "../linked", "--quiet", "-b", "topic"],
    );
    let listed: PathBuf = a_pool_folder(common.as_path(), "worktree-linked");
    land_one_commit(&fixture, repo.as_path());
    assert!(
        listed.join("member-a-finished-shadow").is_dir(),
        "the pool of a worktree Git lists stays"
    );
    remove(&fixture);
}
