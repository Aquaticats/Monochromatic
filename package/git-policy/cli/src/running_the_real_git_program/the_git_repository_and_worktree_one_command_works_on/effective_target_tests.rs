//! What:
//!  Controls for worktree target classification and the tool-cache allowlist.
//! Why:
//!  An exemption must match whole path segments through symbolic links and must never widen to sibling directories.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(classifyEffectiveTarget(linkedIdentity, [])).toBe('linked-worktree');
//! ```
#![cfg(unix)]
/// Import the classification under test and shared fixtures.
use super::{
    EffectiveTarget,
    ToolCacheDirectory,
    classify_effective_target,
    matching_allowed_worktree_dir,
    matching_allowed_worktree_dir_for_repository,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::path::{
    Path,
    PathBuf,
};

/// One path's whole-segment answer,
///  the question each path of a repository is asked.
fn allowed(
    candidate: &Path,
    allowed_dirs: &[ToolCacheDirectory],
) -> bool {
    return matching_allowed_worktree_dir(&[candidate], allowed_dirs).is_some();
}

/// One tool cache directory as chromapm named it.
fn named(
    path: PathBuf,
    named_by: &str,
) -> ToolCacheDirectory {
    return ToolCacheDirectory {
        path,
        named_by: String::from(named_by),
    };
}

/// Containment is by whole segments through resolved links;
///  missing allowed directories drop out.
#[test]
fn allowlist_matches_whole_segments_through_links() {
    let root: PathBuf = fixture("allowlist");
    let cache: PathBuf = root.join("cache/plugins");
    std::fs::create_dir_all(cache.join("git/checkout/.git")).expect("cache layout");
    std::fs::create_dir_all(root.join("cache/plugins-other/.git")).expect("sibling layout");
    std::os::unix::fs::symlink(root.join("cache"), root.join("cache-link")).expect("symlink");
    let through_link: Vec<ToolCacheDirectory> = vec![
        named(root.join("missing"), "fixture cache"),
        named(root.join("cache-link/plugins"), "fixture store"),
    ];
    for (candidate, expected) in [
        (cache.join("git/checkout/.git"), true),
        (cache.clone(), true),
        (root.join("cache/plugins-other/.git"), false),
        (root.join("cache"), false),
        (root.clone(), false),
    ] {
        assert_eq!(
            allowed(candidate.as_path(), through_link.as_slice()),
            expected,
            "{candidate:?}"
        );
    }
    assert!(!allowed(cache.as_path(), &[]));
    assert!(!allowed(
        cache.as_path(),
        &[named(root.join("missing"), "fixture cache")]
    ));
    // The matched entry is the one whose chromapm answer is reported.
    assert_eq!(
        matching_allowed_worktree_dir(
            &[cache.join("git/checkout/.git").as_path()],
            through_link.as_slice()
        )
        .map(|found| return found.named_by.clone()),
        Some(String::from("fixture store"))
    );
    remove(root.as_path());
}

/// What:
///  Each identity maps to its target,
///  and the exemption needs the worktree itself inside the same allowed directory as its Git directory.
/// Why:
///  A linked worktree keeps its Git directory in the main clone
///  (`<clone>/.git/worktrees/<name>`) while its files stand wherever the person asked for them,
///  so a Git directory alone would exempt a checkout outside an allowed directory
///  and lose the uncommitted work there.
#[test]
fn identities_map_to_targets() {
    let root: PathBuf = fixture("targets");
    let cache: PathBuf = root.join("tool-cache");
    std::fs::create_dir_all(cache.join("clone/.git/worktrees/w")).expect("cache layout");
    let allowed: Vec<ToolCacheDirectory> = vec![named(cache.clone(), "fixture cache")];
    let main: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: PathBuf::from("/r/.git"),
        git_dir: PathBuf::from("/r/.git"),
        worktree_root: PathBuf::from("/r"),
    };
    let linked: WorktreeIdentity = WorktreeIdentity::LinkedWorktree {
        common_dir: PathBuf::from("/r/.git"),
        git_dir: PathBuf::from("/r/.git/worktrees/w"),
        worktree_root: PathBuf::from("/w"),
    };
    let cached_main: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: cache.join("clone/.git"),
        git_dir: cache.join("clone/.git"),
        worktree_root: cache.join("clone"),
    };
    // A linked worktree of the cached clone that the build step itself keeps inside the cache.
    let cached_linked: WorktreeIdentity = WorktreeIdentity::LinkedWorktree {
        common_dir: cache.join("clone/.git"),
        git_dir: cache.join("clone/.git/worktrees/w"),
        worktree_root: cache.join("clone/worktrees/w"),
    };
    // The same clone's linked worktree checked out where the person works: its Git directory is still
    //  inside the cache, and its files are not.
    let linked_outside_the_cache: WorktreeIdentity = WorktreeIdentity::LinkedWorktree {
        common_dir: cache.join("clone/.git"),
        git_dir: cache.join("clone/.git/worktrees/w"),
        worktree_root: root.join("the-persons-worktree"),
    };
    // The mirror image: files inside the cache, Git directory outside it.
    let linked_with_a_git_directory_outside_the_cache: WorktreeIdentity =
        WorktreeIdentity::LinkedWorktree {
            common_dir: PathBuf::from("/r/.git"),
            git_dir: PathBuf::from("/r/.git/worktrees/w"),
            worktree_root: cache.join("clone/worktrees/w"),
        };
    let bare: WorktreeIdentity = WorktreeIdentity::BareRepository {
        common_dir: cache.join("clone/.git"),
        git_dir: cache.join("clone/.git"),
    };
    for (identity, expected) in [
        (
            &WorktreeIdentity::OutsideWorktree,
            EffectiveTarget::OutsideWorktree,
        ),
        (&bare, EffectiveTarget::OutsideWorktree),
        (&main, EffectiveTarget::MainWorktree),
        (&linked, EffectiveTarget::LinkedWorktree),
        (&cached_main, EffectiveTarget::Allowlisted),
        (&cached_linked, EffectiveTarget::Allowlisted),
        (&linked_outside_the_cache, EffectiveTarget::LinkedWorktree),
        (
            &linked_with_a_git_directory_outside_the_cache,
            EffectiveTarget::LinkedWorktree,
        ),
    ] {
        assert_eq!(
            classify_effective_target(identity, allowed.as_slice()),
            expected,
            "{identity:?}"
        );
    }
    // Without an allowlist the cached repositories are ordinary worktrees.
    assert_eq!(
        classify_effective_target(&cached_main, &[]),
        EffectiveTarget::MainWorktree
    );
    assert_eq!(
        classify_effective_target(&cached_linked, &[]),
        EffectiveTarget::LinkedWorktree
    );
    // The main checkout of the cached clone is exempt through its own worktree top too, not only its Git directory.
    assert_eq!(
        matching_allowed_worktree_dir_for_repository(&cached_main, allowed.as_slice())
            .map(|found| return found.named_by.clone()),
        Some(String::from("fixture cache"))
    );
    assert_eq!(
        matching_allowed_worktree_dir_for_repository(&linked_outside_the_cache, allowed.as_slice())
            .map(|found| return found.named_by.clone()),
        None
    );
    remove(root.as_path());
}
