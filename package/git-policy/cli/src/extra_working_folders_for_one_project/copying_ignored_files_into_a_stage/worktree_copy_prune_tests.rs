//! The main checkout's leave-out rule:
//! each marker family,
//! the folder that holds nothing but another command's stage container,
//! the root `.cache` exception,
//! and the run-record toggle.

use super::*;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::LEAVE_OUT_RULES_VERSION;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// The rule with run records skipped,
/// which is what the crate ships.
const SKIPPING: Prune = Prune::MainCheckout {
    run_records: false,
};

/// The rule with run records copied,
/// which the toggle allows.
const COPYING: Prune = Prune::MainCheckout {
    run_records: true,
};

/// The shipped toggle skips run records,
/// and the shipped rule is built from it.
#[test]
fn shipped_rule_follows_the_toggle() {
    assert_eq!(
        Prune::main_checkout(),
        Prune::MainCheckout {
            run_records: COPY_RUN_RECORDS
        }
    );
    // The owner answered 2026-11-02 "Skip run records (Recommended)", so the shipped rule leaves a run record out.
    assert!(Prune::main_checkout().skips_path(b"node_modules/.monochromatic/2026-11-01/log.jsonl"));
}

/// Dependencies and builds are never left out,
/// whichever setting applies.
#[test]
fn dependencies_and_builds_are_kept() {
    for prune in [SKIPPING, COPYING] {
        for kept in [
            "node_modules",
            "node_modules/.pnpm/pkg@1.0.0/node_modules/pkg/index.js",
            "package/git-policy/cli/node_modules/@scope/pkg",
            "package/git-policy/cli/target",
            "package/git-policy/cli/target/debug/deps/libx.rlib",
            "package/git-policy/cli/target/debug/build/x/out",
            "package/git-policy/cli/target/debug/.fingerprint/x",
            "package/x/dist/index.js",
            "package/x/build/out.bin",
            ".cache",
            ".cache/chromapm-bin/node",
            ".cache/forbidden-strings.rules.txt",
            "mise.local.toml",
            ".env.local.json",
        ] {
            assert!(
                !prune.skips_path(kept.as_bytes()),
                "{kept} is needed by a new worktree"
            );
        }
    }
}

/// Caches are left out under both settings,
/// and the repository root's own `.cache` is the one exception.
#[test]
fn caches_are_left_out_except_the_root_cache() {
    for prune in [SKIPPING, COPYING] {
        for cache in [
            ".pnpm-store",
            ".pnpm-store/v11/files/ab",
            "node_modules/.pnpm-store",
            "node_modules/.cache",
            "node_modules/.cache/jiti/x.js",
            "package/x/.cache",
            "package/x/.cache/typescript/tsconfig.tsbuildinfo",
            "package/x/.gradle",
            "package/x/.kotlin/sessions",
            "package/x/.zig-cache",
            "package/x/.zig-cache/o/abc/main.o",
            "package/x/target/debug/incremental",
            "package/x/target/release/incremental/y",
            "package/x/target/x86_64-unknown-linux-gnu/debug/incremental",
            "package/x/target/zig-global-cache/z",
        ] {
            assert!(prune.skips_path(cache.as_bytes()), "{cache} is a cache");
        }
    }
}

/// Zig's build outputs are not caches:
/// only its project cache is,
/// and the installed artifacts are the build a worktree needs.
#[test]
fn zig_outputs_are_kept() {
    assert!(!SKIPPING.skips_path(b"package/x/zig-out"));
    assert!(!SKIPPING.skips_path(b"package/x/zig-out/bin/tool"));
}

/// `incremental` and `zig-global-cache` are caches only inside a build output directory.
#[test]
fn target_cache_names_apply_only_below_a_target_directory() {
    assert!(!SKIPPING.skips_path(b"package/x/incremental"));
    assert!(!SKIPPING.skips_path(b"package/x/zig-global-cache"));
    assert!(!SKIPPING.skips_path(b"package/x/src/incremental/data"));
}

/// Run records are left out only while the toggle says so.
#[test]
fn run_records_follow_the_toggle() {
    for record in [
        "node_modules/.monochromatic",
        "node_modules/.monochromatic/2026-11-01/log.jsonl",
        "package/x/node_modules/.monochromatic/log.jsonl",
        "node_modules/.pnpm/pkg/node_modules/.monochromatic",
        "package/x/target/verification",
        "package/x/target/verification/run/out.txt",
        "package/x/mutants.out",
        "package/x/mutants.out.old/outcomes.json",
        "playwright-report",
        "test-results/a.json",
        ".serena/cache/symbols",
    ] {
        assert!(
            SKIPPING.skips_path(record.as_bytes()),
            "{record} is a run record that is skipped"
        );
        assert!(
            !COPYING.skips_path(record.as_bytes()),
            "{record} is a run record that the toggle copies"
        );
    }
}

/// A `.monochromatic` outside a dependency tree,
/// a `verification` not directly under `target`,
/// and a `cache` not under `.serena` are ordinary names.
#[test]
fn record_names_need_their_parents() {
    for kept in [
        ".monochromatic",
        "package/x/.monochromatic/a",
        "package/x/verification/a",
        "package/x/cache/a",
        "target/debug/verification",
    ] {
        assert!(
            !SKIPPING.skips_path(kept.as_bytes()),
            "{kept} is not a run record"
        );
    }
}

/// Without a rule nothing is left out by name,
/// except another command's stage container.
#[test]
fn no_rule_leaves_out_nothing() {
    assert!(!Prune::Never.skips_path(b"node_modules/.pnpm-store"));
    assert!(!Prune::Never.skips_path(b"package/x/target/debug/incremental"));
    assert!(!Prune::Never.skips_checkout(&[b".git".to_vec()]));
}

/// What:
///  A stage container belongs to the one add or copy that is filling it,
/// so no rule carries it into another worktree.
/// Why:
///   A container is an ordinary directory holding the other worktree's whole payload (its ignored state,
/// credentials included) and its destination lies beside the one the snapshot is made for,
/// so a snapshot of the main checkout carries it whole and nothing names it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const prune of [SKIPPING, COPYING, Prune.Never]) assert(prune.skipsPath('.claude/worktrees/.cli-git-worktree-copy-8f14e45fceea167a5a36dedd4bea2543/payload/node_modules/pkg/index.js'))
/// ```
#[test]
fn a_stage_container_of_another_command_is_never_carried() {
    let container: &str = ".cli-git-worktree-copy-8f14e45fceea167a5a36dedd4bea2543";
    for prune in [SKIPPING, COPYING, Prune::Never] {
        for path in [
            container.to_string(),
            format!(".claude/worktrees/{container}"),
            format!(".claude/worktrees/{container}/payload/node_modules/pkg/index.js"),
        ] {
            assert!(
                prune.skips_path(path.as_bytes()),
                "{path} is another command's stage container"
            );
        }
    }
    assert!(
        !SKIPPING.skips_path(b"package/x/node_modules"),
        "a dependency tree of the source is not a stage"
    );
    assert!(
        !SKIPPING.skips_path(b"package/x/cli-git-worktree-copy-notes.md"),
        "a name that merely holds the prefix is not a stage"
    );
}

/// A directory holding `.git`,
/// as a file or as a directory,
/// is another checkout;
/// a lookalike name is not.
#[test]
fn a_directory_holding_dot_git_is_another_checkout() {
    assert!(SKIPPING.skips_checkout(&[b"src".to_vec(), b".git".to_vec()]));
    assert!(COPYING.skips_checkout(&[b".git".to_vec()]));
    assert!(!SKIPPING.skips_checkout(&[b".github".to_vec(), b"gitignore".to_vec()]));
    assert!(!SKIPPING.skips_checkout(&[]));
}

/// What:
///  Only a directory named the way the wrapper names a trash is left out below the trash parent;
/// a directory of the person's own there is state of the source and is copied with the rest.
/// Why:
///  `info/exclude` keeps the whole trash parent out of every commit,
/// so a person may keep their own files there;
/// leaving out every path below the parent drops those files from the new worktree,
/// and on the snapshot path it moves them into this add's trash,
/// where the service deletes them as if the wrapper had made them.
/// The wrapper names a trash with forty lowercase hexadecimal digits (`new_trash_name`),
/// so a name of any other shape is not a trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const prune of [Prune.Never, Prune.main_checkout()]) {
///   assert(prune.skipsPath(`.claude/cli-git-trash/${"a".repeat(40)}/d0/payload`));
///   assert(!prune.skipsPath('.claude/cli-git-trash/personal/important-notes.txt'));
/// }
/// ```
#[test]
fn a_directory_below_the_trash_parent_that_is_no_trash_name_is_state_of_the_source() {
    let trash: String = format!(".claude/cli-git-trash/{}", "a".repeat(40));
    for prune in [SKIPPING, COPYING, Prune::Never] {
        assert!(
            prune.skips_path(trash.as_bytes()),
            "{trash} is a trash the wrapper made"
        );
        assert!(
            prune.skips_path(format!("{trash}/d0/payload").as_bytes()),
            "and everything below it is its own"
        );
        assert!(
            !prune.skips_path(b".claude/cli-git-trash"),
            "the parent is walked, so the person's own directories below it are seen"
        );
        assert!(
            !prune.skips_path(b".claude/cli-git-trash/personal/important-notes.txt"),
            "a directory of the person's own below the parent is copied"
        );
        assert!(
            !prune.skips_path(format!(".claude/cli-git-trash/{}", "b".repeat(39)).as_bytes()),
            "a name one digit short is not one the wrapper makes"
        );
        assert!(
            !prune.skips_path(format!(".claude/cli-git-trash/{}", "A".repeat(40)).as_bytes()),
            "and neither is one in upper case"
        );
    }
}

/// What:
///  A folder that holds another command's stage container and nothing else,
/// however many folders around the container hold nothing else either,
/// is left out whole;
/// everything else is state the copy keeps.
/// Why:
///  The copy leaves a container out,
/// so a folder that held nothing but one is no state of the source either,
/// and a conversion that kept it would hand the new worktree an empty folder nothing names.
/// A file,
/// an empty folder,
/// a link or a name that merely begins the prefix is the person's own state,
/// so the folders above it stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsOnlyPrivateStages('.claude/worktrees') // true while only a container is in it
/// ```
#[test]
fn a_folder_that_holds_nothing_but_a_stage_container_is_left_out_whole() {
    let root: PathBuf = fixture("prune-stage-only");
    let worktrees: PathBuf = root.join(".claude/worktrees");
    let container: PathBuf =
        worktrees.join(format!("{STAGE_PREFIX}8f14e45fceea167a5a36dedd4bea2543"));
    std::fs::create_dir_all(container.join("payload")).expect("the stage container");
    std::fs::write(container.join("payload/credentials"), b"token\n").expect("its payload");
    assert!(
        holds_only_private_stages(root.join(".claude").as_path()),
        "the folders around a container hold nothing else"
    );
    assert!(
        holds_only_private_stages(worktrees.as_path()),
        "and the folder the container sits in holds nothing else"
    );
    // A file of the person's own beside the container is state, so the folders above it stay.
    std::fs::write(worktrees.join("notes.txt"), b"mine\n").expect("a file of the person's own");
    assert!(
        !holds_only_private_stages(root.join(".claude").as_path()),
        "a file beside the container is state"
    );
    std::fs::remove_file(worktrees.join("notes.txt")).expect("drop the file");
    // An empty folder is state of its own, so it keeps the folders above it.
    std::fs::create_dir(worktrees.join("keep")).expect("an empty folder");
    assert!(
        !holds_only_private_stages(root.join(".claude").as_path()),
        "an empty folder is state of its own"
    );
    std::fs::remove_dir(worktrees.join("keep")).expect("drop the empty folder");
    // A link to the container is not followed: the folder it names is somewhere else.
    std::os::unix::fs::symlink(&container, root.join(".claude/elsewhere"))
        .expect("a link to the container");
    assert!(
        !holds_only_private_stages(root.join(".claude").as_path()),
        "a link is state, and nothing below it is looked at"
    );
    std::fs::remove_file(root.join(".claude/elsewhere")).expect("drop the link");
    // A name that merely begins the prefix is the person's own, as `names_a_private_stage` decides.
    std::fs::write(worktrees.join("cli-git-worktree-copy-notes.md"), b"notes\n")
        .expect("a name without the leading dot");
    assert!(
        !holds_only_private_stages(root.join(".claude").as_path()),
        "a name that merely begins the prefix is state"
    );
    std::fs::remove_file(worktrees.join("cli-git-worktree-copy-notes.md"))
        .expect("drop the lookalike");
    // A folder this user cannot list is not proven to hold nothing but a container, so the answer is no.
    let closed: PathBuf = worktrees.join("closed");
    std::fs::create_dir(closed.as_path()).expect("a folder");
    std::fs::set_permissions(
        closed.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o000),
    )
    .expect("close it");
    assert!(
        !holds_only_private_stages(root.join(".claude").as_path()),
        "a folder nothing can look inside is state"
    );
    std::fs::set_permissions(
        closed.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("open it again");
    std::fs::remove_dir(closed.as_path()).expect("drop it");
    assert!(
        holds_only_private_stages(worktrees.as_path()),
        "with only the container left it is left out whole again"
    );
    remove(root.as_path());
}

/// What:
///  A folder the installed worktree does not hold carries nothing when everything below it is a stage container,
///  or a folder of them,
///  and a folder another command emptied by removing only its container carries nothing either;
///  a file,
///  a link,
///  or a name that merely begins the prefix is state.
/// Why:
///   The comparison of a conversion asks this about a folder the copy left out whole,
/// and a folder it emptied afterwards is no state of the old tree either,
///  while anything else below it is the person's own.
#[test]
fn a_folder_the_copy_left_out_carries_nothing_but_containers_and_empty_folders() {
    let root: PathBuf = fixture("prune-nothing-carried");
    let worktrees: PathBuf = root.join(".claude/worktrees");
    let container: PathBuf =
        worktrees.join(format!("{STAGE_PREFIX}8f14e45fceea167a5a36dedd4bea2543"));
    std::fs::create_dir_all(container.join("payload")).expect("the stage container");
    std::fs::write(container.join("payload/credentials"), b"token\n").expect("its payload");
    assert!(
        holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "a folder holding only a container carries nothing"
    );
    // A folder of the person's own that happens to be empty carries nothing either: a copy makes a folder for it, and one the
    // installed worktree does not hold at all was left out of the copy.
    std::fs::create_dir(worktrees.join("empty-of-their-own")).expect("an empty folder");
    assert!(
        holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "an empty folder holds nothing a copy carries"
    );
    std::fs::remove_dir(worktrees.join("empty-of-their-own")).expect("drop the empty folder");
    // The container another command removed leaves the folder it stood in empty, and that carries nothing.
    std::fs::remove_dir_all(container.as_path())
        .expect("the other command removes only its container");
    assert!(
        holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "the folder it emptied carries nothing"
    );
    // A file is state, whatever its name, and so is a link.
    std::fs::write(worktrees.join(format!("{STAGE_PREFIX}notes.md")), b"mine\n")
        .expect("a file whose name begins the prefix");
    assert!(
        !holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "a prefix-named file is not a container and is state"
    );
    std::fs::remove_file(worktrees.join(format!("{STAGE_PREFIX}notes.md"))).expect("drop the file");
    std::os::unix::fs::symlink(worktrees.as_path(), root.join(".claude/elsewhere"))
        .expect("a link");
    assert!(
        !holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "a link is state"
    );
    std::fs::remove_file(root.join(".claude/elsewhere")).expect("drop the link");
    // A link whose name begins the prefix is state as well: a container is a directory.
    std::os::unix::fs::symlink(
        worktrees.as_path(),
        worktrees.join(format!("{STAGE_PREFIX}link")).as_path(),
    )
    .expect("a prefix-named link");
    assert!(
        !holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "a prefix-named link is state"
    );
    std::fs::remove_file(worktrees.join(format!("{STAGE_PREFIX}link"))).expect("drop the link");
    assert!(
        holds_nothing_a_copy_carries(root.join(".claude").as_path()),
        "with only empty folders left it carries nothing again"
    );
    remove(root.as_path());
}

/// A file-by-file copy leaves out a directory named `target` beside a `Cargo.toml`,
/// and keeps a `target` folder no Cargo manifest stands beside,
/// a symlink named `target`,
/// and a target folder in a snapshot's leave-out rule.
#[test]
fn a_file_by_file_copy_leaves_out_cargo_build_folders_and_keeps_other_target_folders() {
    let root: PathBuf = fixture("prune-cargo-build-folder");
    std::fs::create_dir_all(root.join("ws/target/debug")).expect("cargo target");
    std::fs::write(root.join("ws/Cargo.toml"), b"[workspace]\n").expect("manifest");
    std::fs::create_dir_all(root.join("tools/target")).expect("plain target");
    std::fs::write(root.join("tools/target/keep.txt"), b"keep\n").expect("kept file");
    std::fs::create_dir_all(root.join("linked")).expect("linked dir");
    std::fs::write(root.join("linked/Cargo.toml"), b"[workspace]\n").expect("linked manifest");
    std::os::unix::fs::symlink(root.join("outside"), root.join("linked/target"))
        .expect("target link");
    let copy_main: Prune = Prune::CopyMainCheckout {
        run_records: false,
    };
    let copy_ignored: Prune = Prune::CopyIgnored;
    for prune in [copy_main, copy_ignored] {
        assert!(
            prune.skips_cargo_build_folder(root.as_path(), b"ws/target", true),
            "a Cargo build folder is left out of a file-by-file copy"
        );
        assert!(!prune.skips_cargo_build_folder(root.as_path(), b"tools/target", true));
        assert!(!prune.skips_cargo_build_folder(root.as_path(), b"linked/target", false));
    }
    assert!(!Prune::main_checkout().skips_cargo_build_folder(root.as_path(), b"ws/target", true));
    assert!(!Prune::Never.skips_cargo_build_folder(root.as_path(), b"ws/target", true));
    remove(root.as_path());
}

/// Feed one rule token into the fingerprint.
fn feed_rule_token(
    digest: &mut u64,
    token: &[u8],
) {
    for byte in token {
        *digest ^= u64::from(*byte);
        *digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
    }
    *digest ^= 0xff;
    *digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
}

/// A fingerprint of every name and setting the main checkout's rule holds.
fn leave_out_rule_names_fingerprint() -> u64 {
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    feed_rule_token(&mut digest, b"cache");
    for name in CACHE_NAMES {
        feed_rule_token(&mut digest, name.as_bytes());
    }
    feed_rule_token(&mut digest, b"target-cache");
    for name in TARGET_CACHE_NAMES {
        feed_rule_token(&mut digest, name.as_bytes());
    }
    feed_rule_token(&mut digest, b"run-record");
    for name in RUN_RECORD_NAMES {
        feed_rule_token(&mut digest, name.as_bytes());
    }
    feed_rule_token(&mut digest, b"checkout");
    feed_rule_token(&mut digest, CHECKOUT_MARKER.as_bytes());
    feed_rule_token(&mut digest, b"stage");
    feed_rule_token(&mut digest, STAGE_PREFIX.as_bytes());
    feed_rule_token(&mut digest, b"trash-parent");
    feed_rule_token(
        &mut digest,
        crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT.as_bytes(),
    );
    feed_rule_token(
        &mut digest,
        if COPY_RUN_RECORDS {
            b"run-records-copied"
        } else {
            b"run-records-left-out"
        },
    );
    return digest;
}

/// The kept list's rules version is tied to the names and settings the rule holds:
/// changing a name without bumping the version fails this test,
/// and bumping the version without recording its fingerprint fails it too.
#[test]
fn the_leave_out_rules_version_is_tied_to_the_rule_names() {
    let pinned: &[(u32, u64)] = &[(1, 0xf14c_f9e4_ab2e_f7a4)];
    let Some((_version, expected)) = pinned
        .iter()
        .find(|(version, _fingerprint)| return *version == LEAVE_OUT_RULES_VERSION)
    else {
        panic!(
            "LEAVE_OUT_RULES_VERSION {LEAVE_OUT_RULES_VERSION} has no row in this test; record its rule-name fingerprint here"
        );
    };
    assert_eq!(
        leave_out_rule_names_fingerprint(),
        *expected,
        "the main checkout's leave-out rule names or settings changed while LEAVE_OUT_RULES_VERSION stayed {LEAVE_OUT_RULES_VERSION}; bump the version and record its new fingerprint"
    );
}
