//! What:
//!  A measurement of the leave-out walk on a clone somebody prepared,
//!  run by hand on a guest with a real ZFS pool.
//! Why:
//!  The time of the leave-out depends on the filesystem under it,
//!  so no host fixture can give it;
//!  this prints what one prune of a prepared clone took.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.env.CLI_GIT_LEAVE_OUT_CLONE) console.log(timeOf(() => pruneSnapshot(clone, source)));
//! ```

/// Import everything the file under test declares.
/// What:
///     `use super::*` brings in the names of the module this test file is attached to.
/// Why:
///     The measurement calls `prune_snapshot`,
///     which that module declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './worktree_trash';
/// ```
use super::*;
/// Import the Git runner a test uses.
/// What:
///     `git_context` is the crate's own description of which Git a test runs.
/// Why:
///     Reading the configuration of the source needs a Git to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitContext } from './gitFixtures';
/// ```
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;

/// Time one prune of the clone named in the environment.
/// What:
///     Reads the source checkout and the clone from two variables,
///     does nothing when they are unset,
///     and prints one line holding the milliseconds and the number of folders set aside.
/// Why:
///     Before and after are compared by running the two builds in turns on the same pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('measure the leave-out', () => { if (clone) console.log(pruneSnapshot(clone, source)); });
/// ```
#[test]
fn zfs_leave_out_measurement() {
    // What:     `std::env::var_os` reads one environment variable, answering `None` when it is unset.
    //           `let (Some(a), Some(b)) = (..) else { return }` takes both values out or leaves the function.
    // Why:      An ordinary test run sets neither, and then there is nothing to measure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [source, clone] = [env.CLI_GIT_LEAVE_OUT_SOURCE, env.CLI_GIT_LEAVE_OUT_CLONE]; if (!source || !clone) return;
    // ```
    let (Some(root_value), Some(clone_value)) = (
        std::env::var_os("CLI_GIT_LEAVE_OUT_SOURCE"),
        std::env::var_os("CLI_GIT_LEAVE_OUT_CLONE"),
    ) else {
        return;
    };
    // What:     `PathBuf::from` turns the variable's text into an owned filesystem path.
    // Why:      Every call below takes a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = root; const stage = clone;
    // ```
    let repo: PathBuf = PathBuf::from(root_value);
    let stage: PathBuf = PathBuf::from(clone_value);
    // What:     the ordinary nested worktrees are the folders of `.claude/worktrees`.
    // Why:      The prune sets those aside one by one, as it does for the owner's checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nested = readdirSync(join(repo, '.claude/worktrees')).map(name => join(repo, '.claude/worktrees', name));
    // ```
    let mut nested: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(repo.join(".claude/worktrees")).expect("the nested worktrees") {
        nested.push(entry.expect("one nested worktree").path());
    }
    // What:     a `SnapshotSource` written out field by field,
    //           with the real index and configuration of the source.
    // Why:      The prune reads which paths are tracked from the index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = { root: repo, gitDir, commonDir, clean, nested, config, trashIgnored: true };
    // ```
    let source: SnapshotSource = SnapshotSource {
        root: repo.clone(),
        git_dir: repo.join(".git"),
        common_dir: repo.join(".git"),
        clean: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource {
            head_commit: String::new(),
            head_tree: Vec::new(),
            tracked: 0,
            index_seconds: 0,
            hash_length: 20,
            attribute_blobs: Vec::new(),
            index_bytes: std::fs::read(repo.join(".git/index")).expect("the index"),
        },
        nested,
        config: crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(
            &git_context(),
            repo.as_path(),
        )
        .expect("configuration"),
        trash_ignored: true,
        dirty: None,
    };
    // What:     `Instant::now()` is a monotonic clock reading and `elapsed` the time since.
    // Why:      The one number this measurement is for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now(); const pruned = pruneSnapshot(stage, source);
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    let pruned: Pruned = prune_snapshot(stage.as_path(), &source).expect("the prune");
    println!(
        "MEASUREMENT leave-out ms={} set_aside={}",
        began.elapsed().as_millis(),
        pruned.count
    );
}
