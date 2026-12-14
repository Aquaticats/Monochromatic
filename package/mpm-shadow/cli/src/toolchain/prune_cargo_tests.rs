//! Unit tests of the cleanup of unnamed cargo versions:
//! the pure rule with allowed and rejected cases,
//! the lock reader,
//! the worktree list,
//! and the command against a disposable toolchain root.

use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::an_unreadable_process_of_the_account_tests::{
    AStandInThatHidesItsRecord,
    the_program_is_refused,
};
use super::cargo_installs::{
    current_link,
    running_version,
    version_directory,
};
use super::error::ToolchainError;
use super::fakes::Rig;
use super::fakes_cargo::finish_install;
use super::prune_cargo::{
    PresentVersion,
    a_scan_that_holds_nothing,
    after_removing,
    named_by_all,
    named_versions,
    plan_prune,
    present_versions,
    prune_toolchain,
    read_the_table_as,
    the_line_about_a_lock_this_run_cannot_read,
    the_line_about_a_version_a_lock_names_now,
    the_lock_a_control_rewrites_while_the_prune_runs,
};
use super::worktrees::worktree_lock_files;

/// What:
/// One version directory of `crate_name` under `root` whose install never finished,
/// which is a directory cargo's record does not name.
/// Why:
/// A crate with no finished version is the only state in which a pass judges the crate's `current` link at all,
/// because a crate that keeps a finished version has the link moved to it instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUnfinishedVersion(root: string, crateName: string, version: string): void
/// ```
fn an_unfinished_version(
    root: &Path,
    crate_name: &str,
    version: &str,
) {
    let directory: PathBuf = version_directory(root, crate_name, version);
    fs::create_dir_all(directory.join("bin")).expect("make the version directory");
    fs::write(directory.join("bin").join("leftover"), "").expect("leave something in it");
}

/// What:
/// Two finished versions newer than any version a control stages,
/// so the version a control stages is one the keep rule leaves for the pass to remove.
/// Why:
/// The rule keeps a tool's two newest finished versions and every pinned one,
/// the owner's answer of 2026-11-15 read as a limit
/// (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 25 to 29),
/// and it keeps a crate this repository publishes on what is not older than its newest finished copy,
/// so a fixture holding one or two versions keeps them all for a crate this repository does not publish,
/// while for one it does publish the older of two finished versions goes,
/// and two finished versions newer than the staged one are what a control of a removal needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function twoNewerVersions(root: string, crateName: string): void
/// ```
fn two_newer_versions(
    root: &Path,
    crate_name: &str,
) {
    for version in ["1000.0.1", "1000.0.2"] {
        finish_install(
            &version_directory(root, crate_name, version),
            crate_name,
            version,
            &[],
        );
    }
}

fn present(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<PresentVersion>> {
    let mut map = BTreeMap::new();
    for (crate_name, versions) in entries {
        map.insert(
            (*crate_name).to_string(),
            versions
                .iter()
                .map(|version| {
                    return PresentVersion {
                        version: (*version).to_string(),
                        finished: true,
                    };
                })
                .collect(),
        );
    }
    return map;
}

fn named(entries: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    let mut map = BTreeMap::new();
    for (crate_name, versions) in entries {
        map.insert(
            (*crate_name).to_string(),
            versions
                .iter()
                .map(|version| return (*version).to_string())
                .collect(),
        );
    }
    return map;
}

/// What:
/// One finished copy of a crate no lock names,
/// with two newer names whose install never finished,
/// and the finished copy still there after a pass.
/// Why:
/// An unfinished name is not a version of a tool:
/// it is the leftover of a killed install or one still writing,
/// and letting it count toward the names that stay would plan the working copy for deletion while nothing
/// between the rule and the removal rescues it (`the_names_that_stay`'s own doc,
/// and the arm `main` has for a crate this repository publishes).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = finishInstall(versionDirectory(root, 'fd-find', '1.1.0'), 'fd-find', '1.1.0', ['fd']);
/// for (const newer of ['1.2.0', '1.3.0']) anUnfinishedVersion(root, 'fd-find', newer);
/// gitWorktree(fixture); pruneToolchain(scope, runner, [], false);
/// expect(finished.isDirectory()).toBe(true);
/// ```
#[test]
fn a_finished_copy_of_a_third_party_crate_stays_beneath_two_unfinished_names() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let finished: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&finished, "fd-find", "1.1.0", &["fd"]);
    for newer in ["1.2.0", "1.3.0"] {
        an_unfinished_version(&root, "fd-find", newer);
    }
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        finished.is_dir(),
        "the only finished copy of the crate went, and the tool is gone until an install finishes: {removed:?}"
    );
}

/// What:
/// The same state for a crate this repository publishes.
/// Why:
/// Its rule is stricter still,
/// `main`'s own arm,
/// and an unfinished name must not take the working copy with it there either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = finishInstall(versionDirectory(root, 'monochromatic-lint', '0.4.4'), 'monochromatic-lint', '0.4.4', ['monochromatic-lint']);
/// for (const newer of ['0.5.0', '0.6.0']) anUnfinishedVersion(root, 'monochromatic-lint', newer);
/// writeFileSync(lockFile, THE_LOCK_NAMING_THE_CRATE_AT_0_5_0); pruneToolchain(scope, runner, [], false);
/// expect(finished.isDirectory()).toBe(true);
/// ```
#[test]
fn a_finished_copy_of_a_repository_crate_stays_beneath_two_unfinished_names() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let finished: PathBuf = version_directory(&root, "monochromatic-lint", "0.4.4");
    finish_install(
        &finished,
        "monochromatic-lint",
        "0.4.4",
        &["monochromatic-lint"],
    );
    for newer in ["0.5.0", "0.6.0"] {
        an_unfinished_version(&root, "monochromatic-lint", newer);
    }
    // What: the lock names the crate at the version whose install is still writing, which is the row an install
    //  writes before its version arrives.
    // Why: that is the state in which an unfinished name can displace the finished copy a person runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(lockFile, JSON.stringify({ tools: { 'cargo:monochromatic-lint': { request: 'cargo:monochromatic-lint@latest', version: '0.5.0', route: 'cargo-binstall' } } }));
    // ```
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"0.5.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        finished.is_dir(),
        "the newest finished copy of the repository's crate went: {removed:?}"
    );
}

#[test]
fn a_third_party_crate_keeps_its_two_newest_versions_and_every_version_a_lock_names() {
    let found = present(&[("fd-find", &["1.1.0", "1.2.3", "1.3.0"])]);
    let removals = plan_prune(&found, &named(&[("fd-find", &["1.2.3", "1.3.0"])]));
    assert_eq!(removals, vec![("fd-find".to_string(), "1.1.0".to_string())]);
    let unnamed = plan_prune(&found, &named(&[]));
    assert_eq!(
        unnamed,
        vec![("fd-find".to_string(), "1.1.0".to_string())],
        "with no lock naming the crate the two newest finished versions stay and the older one goes"
    );
}

#[test]
fn a_repository_published_crate_keeps_only_its_newest_finished_version_even_when_locks_name_older_ones()
 {
    let found = present(&[("monochromatic-lint", &["0.3.0", "0.4.0", "0.4.4"])]);
    let removals = plan_prune(
        &found,
        &named(&[("monochromatic-lint", &["0.4.0", "0.3.0"])]),
    );
    assert_eq!(
        removals,
        vec![
            ("monochromatic-lint".to_string(), "0.3.0".to_string()),
            ("monochromatic-lint".to_string(), "0.4.0".to_string())
        ]
    );
    assert!(plan_prune(&found, &named(&[("monochromatic-lint", &["0.4.4"])])).len() == 2);
    assert_eq!(
        plan_prune(&found, &named(&[])).len(),
        3,
        "unnamed by any lock: all go"
    );
}

#[test]
fn an_unfinished_newer_version_is_never_deleted_by_the_newest_rule() {
    let mut found = present(&[("monochromatic-lint", &["0.4.0"])]);
    found
        .get_mut("monochromatic-lint")
        .expect("crate")
        .push(PresentVersion {
            version: "0.5.0".to_string(),
            finished: false,
        });
    let removals = plan_prune(&found, &named(&[("monochromatic-lint", &["0.5.0"])]));
    assert_eq!(
        removals,
        Vec::<(String, String)>::new(),
        "0.4.0 is the newest finished, 0.5.0 may be installing"
    );
}

#[test]
fn a_lock_in_either_format_names_its_binstall_crates() {
    let rust_format = r#"{"tools":{"cargo:fd-find":{"request":"cargo:fd-find@latest","version":"1.2.3","route":"cargo-binstall"},
        "node":{"version":"26.0.0","route":"archive"}}}"#;
    let typescript_format = r#"{"tools":{"cargo:dylint-link":{"request":{"track":"latest"},"version":"6.3.2","route":"cargo-binstall","packageId":"dylint-link"}}}"#;
    assert_eq!(
        named_versions(rust_format, "a").expect("reads"),
        named(&[("fd-find", &["1.2.3"])])
    );
    assert_eq!(
        named_versions(typescript_format, "b").expect("reads"),
        named(&[("dylint-link", &["6.3.2"])])
    );
    assert!(named_versions("not json", "c").is_err());
    assert!(named_versions("{}", "d").is_err());
}

/// A lock row whose `route` is there and is not text is no row this build reads,
/// and reading it as no route would remove every version of the crate it names:
/// this read keeps the version it names instead.
#[test]
fn a_lock_row_whose_route_is_not_text_keeps_the_crate_version_it_names() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let kept: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&kept, "fd-find", "1.1.0", &["fd"]);
    // What: the scope's lock with a row whose route is an object, at the version this crate has installed.
    // Why: a later lock format that changes that field's shape is the state the finding describes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(rig.scope.root, 'chromapm.lock.json'), JSON.stringify({ tools: { 'cargo:fd-find': { request: 'cargo:fd-find@latest', version: '1.1.0', route: { kind: 'cargo-binstall' }, packageId: 'fd-find' } } }));
    // ```
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        r#"{"tools":{"cargo:fd-find":{"request":"cargo:fd-find@latest","version":"1.1.0","route":{"kind":"cargo-binstall"},"packageId":"fd-find","bins":["fd"]}}}"#,
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        removed.is_empty(),
        "a row this build cannot place keeps the version it names: {removed:?}"
    );
    assert!(kept.is_dir(), "the version the row names is still there");
}

#[test]
fn the_worktree_list_gives_each_lock_and_names_a_worktree_it_could_not_read() {
    // What: the three shapes the worktree list can be in: a directory that is there, one git would prune, and one
    //  git lists while its directory is missing and it does not prune.
    // Why: a lock behind a missing directory cannot be read, and whether git would prune the entry says nothing
    //  about whether that checkout still wants what its lock asked for, so both are carried out as unreadable
    //  and the remedy differs between them: `git worktree prune` does nothing to a locked entry.
    let rig = Rig::new();
    let alive = rig._directory.path().join("alive");
    fs::create_dir_all(&alive).expect("make");
    let porcelain = format!(
        "worktree {}\nHEAD abc\nbranch refs/heads/x\n\nworktree /gone/and/prunable\nHEAD def\ndetached\nprunable gitdir file points to non-existent location\n\n",
        alive.display()
    );
    rig.runner.answer("git -C", &porcelain, 0);
    let (files, unreadable) = worktree_lock_files(&rig.runner, &rig.scope.root).expect("lists");
    assert_eq!(files, vec![alive.join("chromapm.lock.json")]);
    assert_eq!(unreadable.len(), 1, "{unreadable:?}");
    assert!(
        unreadable[0].file.starts_with("/gone/and/prunable"),
        "{:?}",
        unreadable[0].file
    );
    assert!(
        unreadable[0].remedy.contains("git worktree prune"),
        "a prunable entry is cleared by prune: {}",
        unreadable[0].remedy
    );

    let unmounted = Rig::new();
    unmounted.runner.answer(
        "git -C",
        "worktree /mnt/offline/tree\nHEAD abc\ndetached\nlocked on a disk that is not mounted\n\n",
        0,
    );
    let (nobody_here, locked_and_gone) =
        worktree_lock_files(&unmounted.runner, &unmounted.scope.root).expect("lists");
    assert!(nobody_here.is_empty(), "{nobody_here:?}");
    assert!(
        locked_and_gone[0].refusal().contains("/mnt/offline/tree")
            && locked_and_gone[0].refusal().contains("nothing was deleted"),
        "{:?}",
        locked_and_gone[0]
    );
    assert!(
        locked_and_gone[0].remedy.contains("git worktree unlock")
            && !locked_and_gone[0].remedy.contains("`git worktree prune`"),
        "a locked entry is not cleared by prune, so the remedy is unlock and remove: {}",
        locked_and_gone[0].remedy
    );

    let failing = Rig::new();
    failing.runner.fail("git -C", "not a repository");
    assert!(worktree_lock_files(&failing.runner, &failing.scope.root).is_err());
}

/// What:
/// A lock behind a symbolic link whose target is not there,
/// which is a lock that is there and cannot be read
/// through.
/// Why:
/// Reading through the link reports "no such file or directory",
/// which is the answer an absent lock gives too,
/// and
/// this command deletes directories:
/// a lock that is there may name the version it would delete
/// (the second-pass read of `0.2.7-alpha.28`,
/// M1).
#[test]
fn a_checkout_whose_own_lock_is_not_there_refuses_the_prune_instead_of_deleting_on_its_silence() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    // F5 of the second-pass read of 0.2.7-alpha.29: `install`, `list` and `prune` refuse a checkout whose
    // lock is missing, and `store prune` deleted the versions only that lock names, in silence.
    // What: a version folder no readable lock names, and a checkout whose own lock file is not there.
    // Why: the absence of the checkout's lock is not a failed read, but it is the same silence a person has to see, and
    //  the words are the ones the other three verbs print.
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    two_newer_versions(&root, "fd-find");
    fs::remove_file(&rig.scope.lock_file).expect("the checkout's lock is gone");
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        error
            .text()
            .contains(&rig.scope.lock_file.display().to_string())
            && error
                .text()
                .contains("does not exist; run `chromapm update`"),
        "the refusal is the one the other verbs print for the same state: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a checkout whose lock is missing deletes nothing"
    );
    // The control: the lock written back names nothing, which is its own answer, so the version goes.
    fs::write(&rig.scope.lock_file, "{\"tools\":{}}").expect("write the lock");
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a lock that names nothing is read");
    assert_eq!(
        removed,
        vec![version_directory(&root, "fd-find", "1.1.0")],
        "a lock that is there and names nothing is the lock's own answer"
    );
}

#[test]
fn a_lock_that_is_not_a_lock_refuses_with_a_remedy_for_its_own_text() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    // F4 of the second-pass read of 0.2.7-alpha.29: a lock cut short mid-write, or a folder where the lock belongs,
    // refused with a sentence that named no remedy and no outcome for `store prune`.
    // What: a lock file holding a prefix of one, and then a folder standing where a lock file belongs.
    // Why: the first is a write that died, and the second is a state a person moves aside; a refusal that named neither
    //  left its reader with nothing to do.
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(
        &rig.scope.lock_file,
        "{\"schemaVersion\": 1, \"tools\": {\"carg",
    )
    .expect("write a cut-short lock");
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        error.text().contains("is not JSON")
            && error.text().contains("nothing was deleted")
            && error.text().contains("`git checkout HEAD -- ")
            && error.text().contains("cut short"),
        "the refusal says what is wrong, that nothing was deleted and what to do: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a lock that is not a lock deletes nothing"
    );
    // What: a folder where the lock file belongs, which is the state a person moves aside.
    // Why: the remedy for a folder cannot be the one for a file this account may not read.
    fs::remove_file(&rig.scope.lock_file).expect("remove the file");
    fs::create_dir_all(&rig.scope.lock_file).expect("a folder stands where the lock belongs");
    let in_the_way = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        in_the_way
            .text()
            .contains("the path is a folder and not a lock file"),
        "the refusal names the state and what to do about it: {in_the_way}"
    );
}

#[test]
fn a_lock_that_is_a_link_whose_target_is_missing_refuses_the_prune_and_deletes_nothing() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    let link: PathBuf = rig
        .scope
        .root
        .join("other-worktree")
        .join("chromapm.lock.json");
    fs::create_dir_all(link.parent().expect("a parent")).expect("make the other worktree");
    // The worktree list names both checkouts, so the other one's lock is one this run reads.
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD a\n\nworktree {}\nHEAD b\ndetached\n",
            rig.scope.root.display(),
            link.parent().expect("a parent").display()
        ),
        0,
    );
    let target: PathBuf = rig._directory.path().join("moved-away-lock.json");
    std::os::unix::fs::symlink(&target, &link).expect("link the lock");
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        error.text().contains(&link.display().to_string())
            && error.text().contains("symbolic link whose target"),
        "the refusal names the file and why it cannot be read: {error}"
    );
    assert!(
        error.text().contains("so nothing was deleted;"),
        "the refusal says nothing happened: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a lock that is there and cannot be read through deletes nothing"
    );
    // The control: the same link with its target in place is read, so the lock's silence is its own and the version
    // it does not name is planned for deletion.
    two_newer_versions(&root, "fd-find");
    fs::write(&target, "{\"tools\":{}}").expect("write the target");
    let removed: Vec<PathBuf> = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("the same link with its target in place is read");
    assert_eq!(
        removed,
        vec![version_directory(&root, "fd-find", "1.1.0")],
        "a lock whose bytes are readable names nothing, which is its own answer"
    );
}

/// What:
/// A lock path that is a link to a directory,
/// a link loop,
/// and a link through a folder this account cannot search,
/// each with a lock behind it in the shape it needs.
/// Why:
/// Each is a lock that is there and cannot be read through,
/// and none of them may be read as a lock that names
/// nothing (the second-pass read of `0.2.7-alpha.28`,
/// M1).
#[test]
fn a_lock_that_cannot_be_read_through_refuses_the_prune_whatever_the_shape_of_the_link() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    let directory: PathBuf = rig._directory.path().join("linked-directory");
    fs::create_dir_all(&directory).expect("make the directory");
    let link: PathBuf = rig
        .scope
        .root
        .join("other-worktree")
        .join("chromapm.lock.json");
    fs::create_dir_all(link.parent().expect("a parent")).expect("make the other worktree");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD a\n\nworktree {}\nHEAD b\ndetached\n",
            rig.scope.root.display(),
            link.parent().expect("a parent").display()
        ),
        0,
    );
    std::os::unix::fs::symlink(&directory, &link).expect("link a directory");
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        error.text().contains(&link.display().to_string())
            && error.text().contains("nothing was deleted"),
        "a link to a directory is a lock that cannot be read: {error}"
    );
    fs::remove_file(&link).expect("take the link away");
    std::os::unix::fs::symlink(&link, &link).expect("link the link to itself");
    let looping = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(
        looping.text().contains("nothing was deleted"),
        "a link loop is a lock that cannot be read: {looping}"
    );
    assert!(version_directory(&root, "fd-find", "1.1.0").is_dir());
}

/// Writes a lock naming `crate_name` at `version` into `directory` and returns its path.
fn write_lock(
    directory: &PathBuf,
    crate_name: &str,
    version: &str,
) -> PathBuf {
    fs::create_dir_all(directory).expect("make");
    let path = directory.join("chromapm.lock.json");
    fs::write(&path, format!("{{\"tools\":{{\"cargo:{crate_name}\":{{\"request\":\"cargo:{crate_name}@latest\",\"version\":\"{version}\",\"route\":\"cargo-binstall\"}}}}}}")).expect("write");
    return path;
}

#[test]
fn the_command_keeps_every_version_a_listed_worktree_names_and_removes_the_rest() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for version in ["1.1.0", "1.2.3", "1.3.0"] {
        finish_install(
            &version_directory(&root, "fd-find", version),
            "fd-find",
            version,
            &["fd"],
        );
    }
    finish_install(
        &version_directory(&root, "cargo-nextest", "0.9.1"),
        "cargo-nextest",
        "0.9.1",
        &["cargo-nextest"],
    );
    two_newer_versions(&root, "cargo-nextest");
    for version in ["0.3.0", "0.4.0", "0.4.4"] {
        finish_install(
            &version_directory(&root, "monochromatic-lint", version),
            "monochromatic-lint",
            version,
            &["monochromatic-lint"],
        );
    }
    std::os::unix::fs::symlink("0.4.4", current_link(&root, "monochromatic-lint"))
        .expect("current");

    let other_tree = rig._directory.path().join("other-tree");
    write_lock(&other_tree, "fd-find", "1.3.0");
    write_lock(&rig.scope.root, "fd-find", "1.2.3");
    let own_lock = rig.scope.root.join("chromapm.lock.json");
    fs::write(&own_lock, "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.2.3\",\"route\":\"cargo-binstall\"},\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"0.4.0\",\"route\":\"cargo-binstall\"}}}").expect("write");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD a\n\nworktree {}\nHEAD b\n\n",
            rig.scope.root.display(),
            other_tree.display()
        ),
        0,
    );

    let planned = prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert_eq!(planned.len(), 4, "{planned:?}");
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a dry run deletes nothing"
    );

    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    // What: four versions go, not three.
    // Why: the lock names `monochromatic-lint` at 0.4.0, and a crate this repository publishes keeps only its newest
    //  finished copy, so the pinned 0.4.0 goes with 0.3.0
    //  (`doc/decision/file-enforcer-rust-rewrite.md`, lines 261 to 267).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(removed.length).toBe(4);
    // ```
    assert_eq!(removed.len(), 4, "{removed:?}");
    assert!(
        !version_directory(&root, "fd-find", "1.1.0").exists(),
        "named by no lock"
    );
    assert!(
        version_directory(&root, "fd-find", "1.2.3").is_dir(),
        "named by this tree"
    );
    assert!(
        version_directory(&root, "fd-find", "1.3.0").is_dir(),
        "named by the other worktree"
    );
    assert!(
        version_directory(&root, "cargo-nextest", "0.9.1").is_dir() == false,
        "the older version of a crate no lock names goes"
    );
    assert!(
        root.join("cargo").join("cargo-nextest").is_dir(),
        "and the crate keeps its two newest finished versions, so its directory stays"
    );
    assert!(
        !version_directory(&root, "monochromatic-lint", "0.3.0").exists(),
        "of a repository crate only the newest finished copy stays, so the older ones go"
    );
    assert!(
        !version_directory(&root, "monochromatic-lint", "0.4.0").exists(),
        "the older version a lock pins goes too: this repository's own tools keep the newest finished copy alone"
    );
    assert_eq!(
        running_version(&root, "monochromatic-lint").as_deref(),
        Some("0.4.4")
    );
    assert!(
        !current_link(&root, "fd-find").exists(),
        "a third-party crate never gets a current link"
    );
}

#[test]
fn an_extra_lock_keeps_the_version_it_names_and_an_unreadable_lock_deletes_nothing() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");

    let clone_lock = write_lock(&rig._directory.path().join("clone"), "fd-find", "1.1.0");
    assert!(
        prune_toolchain(&rig.scope, &rig.runner, &[clone_lock], false)
            .expect("pruned")
            .is_empty()
    );
    assert!(version_directory(&root, "fd-find", "1.1.0").is_dir());

    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "this is not json",
    )
    .expect("write");
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect_err("refuses");
    assert!(error.text().contains("not JSON"), "{error}");
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a lock that cannot be read deletes nothing"
    );
}

#[test]
fn a_repository_published_crate_keeps_the_longer_alpha_number_as_its_newest_version() {
    let found = present(&[("monochromatic-lint", &["0.4.5-alpha.9", "0.4.5-alpha.10"])]);
    let removals = plan_prune(
        &found,
        &named(&[("monochromatic-lint", &["0.4.5-alpha.9", "0.4.5-alpha.10"])]),
    );
    assert_eq!(
        removals,
        vec![(
            "monochromatic-lint".to_string(),
            "0.4.5-alpha.9".to_string()
        )]
    );
}

/// A crate directory keeps the two newest finished versions of its crate,
/// so it is not removed with what another run left in it:
/// a name the scan does not count as a version stays in the directory.
#[test]
fn a_crate_directory_that_holds_something_the_scan_does_not_count_stays() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    // What: the version directory the rule removes, named once so the stand-in's start is placed after that very
    //  directory's own second.
    // Why: the copy is the subject of both the fixture above and the assertion below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = versionDirectory(root, 'fd-find', '1.1.0');
    // ```
    let copy: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    // What: a process of this test's own whose record this account may not read, started certainly after the
    //  second the copy was born in.
    // Why: that is the state a read of this account's table keeps this copy for, so the case carries the state the
    //  answer it names has to override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standIn = AStandInThatHidesItsRecord.startedAfter(copy);
    // ```
    let stand_in: AStandInThatHidesItsRecord = AStandInThatHidesItsRecord::started_after(&copy);
    two_newer_versions(&root, "fd-find");
    // The lock names a version that is not installed, so `1.1.0` is the only version the rule removes.
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.2.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    // A link an `atomic_symlink` write of another run leaves behind: a name the scan skips, in the crate directory.
    let leftover = root.join("cargo").join("fd-find").join(".current.4242.tmp");
    fs::write(&leftover, "").expect("drop the leftover");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    // What: whether the stand-in was still alive and unreadable when the pass answered over it.
    // Why: a pass that read this machine's table would have kept the copy for this very process, so this line
    //  states the state the answer the case names overrode.
    assert!(
        the_program_is_refused(stand_in.pid()),
        "the stand-in lived through the pass"
    );
    assert_eq!(removed.len(), 1, "{removed:?}");
    assert!(
        !version_directory(&root, "fd-find", "1.1.0").exists(),
        "the unnamed version goes"
    );
    assert!(
        leftover.exists(),
        "the crate directory was removed with something inside it: {removed:?}"
    );
}

/// A version another `prune` removed while this one was reading the locks is no failure of this run:
/// two runs read the same locks and plan the same copy,
/// and the second one's removal meets a path that is gone.
/// The effect below removes the first planned version at the worktree listing,
/// which is after this run listed what is installed and before its deletions,
/// so the state is the one a second run meets and not a race the test waits for.
#[test]
fn a_version_another_prune_removed_before_this_one_reached_it_is_no_failure() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: two versions of two crates no lock names, so both are planned for deletion.
    // Why: the one that goes first is the copy the other run takes, and the second copy proves this run went on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takenByTheOtherRun = versionDirectory(root, 'fastmod', '0.2.0');
    // const stillHere = versionDirectory(root, 'fd-find', '1.1.0');
    // ```
    let taken_by_the_other_run: PathBuf = version_directory(&root, "fastmod", "0.2.0");
    finish_install(&taken_by_the_other_run, "fastmod", "0.2.0", &["fastmod"]);
    two_newer_versions(&root, "fastmod");
    let still_here: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&still_here, "fd-find", "1.1.0", &["fd"]);
    two_newer_versions(&root, "fd-find");
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    // What: whether the other run has taken its copy, so the effect runs once.
    // Why: the effect runs on every worktree listing, and the version can be taken only once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let taken = false;
    // ```
    let taken: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let the_copy_the_other_run_takes: PathBuf = taken_by_the_other_run.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            if taken.replace(true) {
                return;
            }
            fs::remove_dir_all(&the_copy_the_other_run_takes)
                .expect("the other run takes its version");
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect("a path another run already took is no failure");
    assert!(!taken_by_the_other_run.exists());
    assert_eq!(
        removed,
        vec![still_here.clone()],
        "the run goes on to the versions it still has: {removed:?}"
    );
    assert!(!still_here.exists(), "the version this run still had went");
}

/// A recursive removal that fails can have unlinked part of the tree before it gave up,
/// so the report names the directory it was removing and says so,
/// never that nothing was deleted.
#[test]
fn a_partly_removed_version_directory_says_part_of_it_may_be_gone() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let victim = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&victim, "fd-find", "1.1.0", &["fd"]);
    two_newer_versions(&root, "fd-find");
    // A directory the removal cannot empty: without its write bit, `remove_dir_all` stops partway through.
    let locked = victim.join("locked");
    fs::create_dir(&locked).expect("make");
    fs::write(locked.join("held"), "").expect("write");
    set_mode(&locked, 0o500);
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.2.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    set_mode(&locked, 0o755);
    let error = pruned.expect_err("the removal stops partway");
    assert!(
        error.text().contains(&victim.display().to_string()),
        "the report names the directory: {error}"
    );
    assert!(
        error.text().contains("part of it may be gone"),
        "the report hedges what a partial removal left: {error}"
    );
    assert!(
        !error.text().contains("nothing was deleted"),
        "a partial removal is not nothing: {error}"
    );
}

/// A crate no lock names loses every version,
/// so its `current` link goes before them:
/// a run killed in between leaves no link rather than one naming a version that is deleted.
#[test]
fn a_crate_no_lock_names_loses_its_current_link_before_its_versions() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "monochromatic-lint", "1.1.0"),
        "monochromatic-lint",
        "1.1.0",
        &["monochromatic-lint"],
    );
    std::os::unix::fs::symlink("1.1.0", current_link(&root, "monochromatic-lint"))
        .expect("current");
    // A leftover the scan does not count keeps the directory, so what happens to the link is the link's own
    // and not the directory removal's.
    let leftover = root
        .join("cargo")
        .join("monochromatic-lint")
        .join(".current.4242.tmp");
    fs::write(&leftover, "").expect("drop the leftover");
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        !version_directory(&root, "monochromatic-lint", "1.1.0").exists(),
        "the version goes: {removed:?}"
    );
    assert!(
        std::fs::symlink_metadata(current_link(&root, "monochromatic-lint")).is_err(),
        "the link that named the deleted version is still there"
    );
    assert!(
        leftover.exists(),
        "the leftover keeps the directory: {removed:?}"
    );
}

/// A prune that cannot repoint `current` deletes nothing:
/// the link is moved to the newest finished version before the older one goes,
/// so a run that stops at the link has never deleted the version the link named.
#[test]
fn a_prune_that_cannot_repoint_current_deletes_no_version() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for version in ["1.1.0", "1.2.0"] {
        finish_install(
            &version_directory(&root, "monochromatic-lint", version),
            "monochromatic-lint",
            version,
            &["monochromatic-lint"],
        );
    }
    // `current` is a directory here, so the atomic link write cannot land: the prune stops at the repoint.
    fs::create_dir(current_link(&root, "monochromatic-lint")).expect("squat the link");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"1.1.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    let error = pruned.expect_err("the link cannot be written over a directory");
    assert!(
        error.text().contains("current"),
        "the message names the link: {error}"
    );
    assert!(
        version_directory(&root, "monochromatic-lint", "1.1.0").is_dir(),
        "the version `current` named was deleted"
    );
    assert!(
        version_directory(&root, "monochromatic-lint", "1.2.0").is_dir(),
        "the newest finished version was deleted"
    );
}

/// A version installed while the prune runs is never deleted:
/// the prune lists what is present before it reads any lock,
/// so an install that lands afterwards is not in the list it deletes from.
#[test]
fn an_installation_that_lands_while_the_prune_runs_is_never_deleted() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.0.0"),
        "fd-find",
        "1.0.0",
        &["fd"],
    );
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.1.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    // What: two finished names newer than the crate's two, so `1.0.0` is outside the two the owner's answer keeps.
    // Why: a third-party crate keeps its two newest finished versions, so a crate holding two would prune nothing and
    //  the control could not show an unnamed version going while the named one stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const newer of ['1000.0.1', '1000.0.2']) finishInstall(versionDirectory(root, 'fd-find', newer), 'fd-find', newer, []);
    // ```
    for newer in ["1000.0.1", "1000.0.2"] {
        finish_install(
            &version_directory(&root, "fd-find", newer),
            "fd-find",
            newer,
            &[],
        );
    }
    // Another run finishes installing 1.2.0 while this prune lists worktrees, before it reads any lock.
    let installed_into = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            finish_install(
                &version_directory(&installed_into, "fd-find", "1.2.0"),
                "fd-find",
                "1.2.0",
                &["fd"],
            );
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        version_directory(&root, "fd-find", "1.2.0").is_dir(),
        "the version installed after the prune listed what was present was deleted: {removed:?}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "the named version stays"
    );
    assert!(
        !version_directory(&root, "fd-find", "1.0.0").exists(),
        "a version that was there and unnamed is still pruned"
    );
}

/// A lock that gains a row naming a version while the prune runs keeps that version:
/// the read the plan was made from saw no row for it,
/// and the read the deletion takes again does.
/// Issue 6381 records the loss this control holds:
/// the version a lock names is a working tool,
/// and the worktree that pinned it reinstalls at its next install.
#[test]
fn a_version_a_lock_gains_a_row_for_while_the_prune_runs_stays() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: one finished copy of a crate no lock names, beside the two newest finished versions the keep rule keeps.
    // Why: the two newer finished versions stay whatever any lock says, so this older copy is the one version the plan
    //  deletes and the row the control adds is the one thing that can keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gained = versionDirectory(root, 'fd-find', '1.1.0');
    // finishInstall(gained, 'fd-find', '1.1.0', ['fd']);
    // twoNewerVersions(root, 'fd-find');
    // ```
    let gained: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&gained, "fd-find", "1.1.0", &["fd"]);
    two_newer_versions(&root, "fd-find");
    // What: the lock this scope's own install writes, naming no tool yet.
    // Why: the plan is made from this text, so the version above is planned for deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = join(scope.root, 'chromapm.lock.json');
    // writeFileSync(lock, '{"tools":{}}');
    // ```
    let lock: PathBuf = rig.scope.root.join("chromapm.lock.json");
    fs::write(&lock, "{\"tools\":{}}").expect("write the lock that names nothing");
    // What: the row the lock gains, naming the version the plan deletes at the version it holds.
    // Why: this is what a worktree's install writes when it pins a tool while another run prunes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = '{"tools":{"cargo:fd-find":{"request":"cargo:fd-find@latest","version":"1.1.0","route":"cargo-binstall","bins":["fd"]}}}';
    // ```
    let row: String = "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.1.0\",\"route\":\"cargo-binstall\",\"bins\":[\"fd\"]}}}"
        .to_string();
    // What: whether the row is written, so a second read of a second deletion writes nothing again.
    // Why: the hook runs once per version the pass is about to delete, and a second write of one row says nothing new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = false;
    // ```
    let written: std::cell::Cell<bool> = std::cell::Cell::new(false);
    // What: the hook that gives the lock its row in the window between the two reads.
    // Why: no program of this crate writes a lock while it prunes, so a control is the only writer of that state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed = theLockAControlRewritesWhileThePruneRuns(() => { if (written) return; written = true; writeFileSync(lock, row); });
    // ```
    let the_lock_the_control_rewrites: PathBuf = lock.clone();
    let _armed = the_lock_a_control_rewrites_while_the_prune_runs(Box::new(move || {
        if written.replace(true) {
            return;
        }
        fs::write(&the_lock_the_control_rewrites, &row).expect("the lock gains the row");
    }));
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        gained.is_dir(),
        "the version a lock gained a row for while the prune ran was deleted: {removed:?}"
    );
    assert!(
        removed.is_empty(),
        "the plan held nothing else, so this run removed nothing: {removed:?}"
    );
    // What: the line the run says about the version it kept, which names the lock that keeps it.
    // Why: a version kept with no word is a store that grows with nothing saying which tree still wants it, and the
    //  line is the only place a person learns which lock asked for the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAboutAVersionALockNamesNow(gained, lock);
    // expect(line).toContain(lock);
    // ```
    let line: String = the_line_about_a_version_a_lock_names_now(&gained, &lock);
    assert!(
        line.contains(&lock.display().to_string()) && line.contains(&gained.display().to_string()),
        "the line names the lock that keeps the version and the version it keeps: {line}"
    );
}

/// A known lock this run cannot read when the deletion reads it again keeps the version it may name:
/// the read the plan was made from read the file,
/// so the plan stands,
/// and a lock read as naming nothing would let this run delete what that lock now names.
#[test]
fn a_version_a_lock_cannot_be_read_for_when_the_deletion_comes_stays() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: one finished copy of a crate no lock names, beside the two newest finished versions the keep rule keeps.
    // Why: this older copy is the one version the plan deletes, so the state of the lock is the only thing that can
    //  keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = versionDirectory(root, 'fd-find', '1.1.0');
    // finishInstall(kept, 'fd-find', '1.1.0', ['fd']);
    // twoNewerVersions(root, 'fd-find');
    // ```
    let kept: PathBuf = version_directory(&root, "fd-find", "1.1.0");
    finish_install(&kept, "fd-find", "1.1.0", &["fd"]);
    two_newer_versions(&root, "fd-find");
    // What: the lock this scope's own install writes, naming no tool yet.
    // Why: the plan is made from this text, so the version above is planned for deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = join(scope.root, 'chromapm.lock.json');
    // writeFileSync(lock, '{"tools":{}}');
    // ```
    let lock: PathBuf = rig.scope.root.join("chromapm.lock.json");
    fs::write(&lock, "{\"tools\":{}}").expect("write the lock that names nothing");
    // What: whether the lock is broken, so a second read of a second deletion writes nothing again.
    // Why: the hook runs once per version the pass is about to delete, and one rewrite of the file says it all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let broken = false;
    // ```
    let broken: std::cell::Cell<bool> = std::cell::Cell::new(false);
    // What: the hook that leaves the lock a text no lock of this build can be read as.
    // Why: a lock caught between create and write, or one a merge left markers in, is a file the first read refuses
    //  and the second read has to answer without deleting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed = theLockAControlRewritesWhileThePruneRuns(() => { if (broken) return; broken = true; writeFileSync(lock, '<<<<<<< HEAD\n{"tools":{}}\n=======\n>>>>>>> other\n'); });
    // ```
    let the_lock_the_control_rewrites: PathBuf = lock.clone();
    let _armed = the_lock_a_control_rewrites_while_the_prune_runs(Box::new(move || {
        if broken.replace(true) {
            return;
        }
        fs::write(
            &the_lock_the_control_rewrites,
            "<<<<<<< HEAD\n{\"tools\":{}}\n=======\n{\"tools\":{}}\n>>>>>>> other\n",
        )
        .expect("the lock becomes a text no lock of this build can be read as");
    }));
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        kept.is_dir(),
        "the version a lock this run cannot read may name was deleted: {removed:?}"
    );
    assert!(
        removed.is_empty(),
        "the plan held nothing else, so this run removed nothing: {removed:?}"
    );
    // What: the line the run says about the version it kept for that lock, which names the lock and where its words
    //  are.
    // Why: the refusal's own words say that nothing was deleted, which is not this run's state, so this line names
    //  the lock and points at the next run for the words about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAboutALockThisRunCannotRead(kept, lock);
    // expect(line).toContain(lock);
    // ```
    let line: String = the_line_about_a_lock_this_run_cannot_read(&kept, &lock);
    assert!(
        line.contains(&lock.display().to_string()) && line.contains(&kept.display().to_string()),
        "the line names the lock this run cannot read and the version it keeps: {line}"
    );
}

/// The link is never pointed at a version that is not there at that moment:
/// a concurrent install that finished a newer version and retired the one this run's snapshot keeps
/// must not be undone into a dangling link.
#[test]
fn the_link_is_not_pointed_at_a_version_a_concurrent_install_already_removed() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let crate_name = "monochromatic-lint";
    finish_install(
        &version_directory(&root, crate_name, "1.0.0"),
        crate_name,
        "1.0.0",
        &[crate_name],
    );
    std::os::unix::fs::symlink("1.0.0", current_link(&root, crate_name)).expect("current");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"1.0.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    // Another command finishes 1.1.0, points `current` at it and retires 1.0.0 while this run lists worktrees.
    let installed_into = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            finish_install(
                &version_directory(&installed_into, crate_name, "1.1.0"),
                crate_name,
                "1.1.0",
                &[crate_name],
            );
            let link = current_link(&installed_into, crate_name);
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink("1.1.0", link).expect("point at the new install");
            fs::remove_dir_all(version_directory(&installed_into, crate_name, "1.0.0"))
                .expect("retire the old one");
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");

    let link = current_link(&root, crate_name);
    assert_eq!(
        fs::read_link(&link).expect("a link"),
        PathBuf::from("1.1.0"),
        "the concurrent install's link is not undone"
    );
    assert!(fs::metadata(&link).is_ok(), "and it resolves");
}

/// A link that already names a finished version newer than the one this run's snapshot would pick stays as it is:
/// the snapshot is older than the install in front of it.
#[test]
fn the_link_already_naming_a_newer_finished_version_is_not_moved_back() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let crate_name = "monochromatic-lint";
    finish_install(
        &version_directory(&root, crate_name, "1.0.0"),
        crate_name,
        "1.0.0",
        &[crate_name],
    );
    std::os::unix::fs::symlink("1.0.0", current_link(&root, crate_name)).expect("current");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"1.0.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    let installed_into = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            finish_install(
                &version_directory(&installed_into, crate_name, "1.1.0"),
                crate_name,
                "1.1.0",
                &[crate_name],
            );
            let link = current_link(&installed_into, crate_name);
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink("1.1.0", link).expect("point at the new install");
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");

    let link = current_link(&root, crate_name);
    assert_eq!(
        fs::read_link(&link).expect("a link"),
        PathBuf::from("1.1.0"),
        "the newer install keeps the link"
    );
}

/// When the version the plan keeps has been retired by another command,
/// the link is settled rather than left:
/// a link naming a version this run deletes must not survive the link pass,
/// even though the guard above
/// refused to point it at the vanished version.
#[test]
fn the_link_is_settled_when_the_version_the_plan_keeps_has_vanished() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let crate_name = "monochromatic-lint";
    for version in ["0.9.0", "1.0.0"] {
        finish_install(
            &version_directory(&root, crate_name, version),
            crate_name,
            version,
            &[crate_name],
        );
    }
    std::os::unix::fs::symlink("0.9.0", current_link(&root, crate_name))
        .expect("current at the older version");
    two_newer_versions(&root, crate_name);
    // The rule keeps this repository's crate on what is not older than its newest finished copy, so 0.9.0 goes and
    //  `current` must move off it.
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-lint\":{\"request\":\"cargo:monochromatic-lint@latest\",\"version\":\"1.0.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    // What: another command retires every version this run keeps, while it lists worktrees.
    // Why: the rule keeps this repository's crate on its newest finished copy alone, so the version the link must be
    //  repointed to is the newest and has to be gone for the link to have nowhere to go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const version of ['1.0.0', '1000.0.1', '1000.0.2']) rmSync(versionDirectory(root, crateName, version), { recursive: true });
    // ```
    let installed_into = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            for version in ["1.0.0", "1000.0.1", "1000.0.2"] {
                fs::remove_dir_all(version_directory(&installed_into, crate_name, version))
                    .expect("retire a kept version");
            }
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let _ = prune_toolchain(&rig.scope, &rig.runner, &[], false);

    let link = current_link(&root, crate_name);
    assert!(
        !version_directory(&root, crate_name, "0.9.0").exists(),
        "the version the link named is deleted"
    );
    assert!(
        fs::symlink_metadata(&link).is_err(),
        "the link does not outlive the version it named"
    );
}

/// A repoint that fails after another crate's link was removed says what already went,
/// the way an unlink failure does.
#[test]
fn a_repointing_failure_after_another_link_says_what_was_removed() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // `monochromatic-a` holds one version whose install has not finished, so no finished version of it stays,
    // and its link names a version an earlier command removed: this run removes that dangling link.
    an_unfinished_version(&root, "monochromatic-a", "1.0.0");
    std::os::unix::fs::symlink("0.0.9", current_link(&root, "monochromatic-a"))
        .expect("a link whose version is gone");
    // The newest finished version of `monochromatic-b` stays, and the link is on an older one it must be moved off.
    for version in ["0.9.0", "1.0.0"] {
        finish_install(
            &version_directory(&root, "monochromatic-b", version),
            "monochromatic-b",
            version,
            &["monochromatic-b"],
        );
    }
    two_newer_versions(&root, "monochromatic-b");
    std::os::unix::fs::symlink("0.9.0", current_link(&root, "monochromatic-b"))
        .expect("current at the older version");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        "{\"tools\":{\"cargo:monochromatic-b\":{\"request\":\"cargo:monochromatic-b@latest\",\"version\":\"1.0.0\",\"route\":\"cargo-binstall\"}}}",
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    // `monochromatic-b`'s crate directory may be read and searched but not written, so the new link cannot land.
    let unlistable = root.join("cargo").join("monochromatic-b");
    set_mode(&unlistable, 0o555);
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    set_mode(&unlistable, 0o755);
    let error = pruned.expect_err("the new link cannot be written");
    let gone = current_link(&root, "monochromatic-a");
    assert!(
        error.text().contains(&gone.display().to_string()),
        "the report names the link it removed: {error}"
    );
    assert!(
        !error.text().contains("nothing was deleted"),
        "a link was removed: {error}"
    );
}

/// A link this run already removed is not nothing:
/// a failure on the next crate says what went,
/// the way the recursive removals do.
#[test]
fn a_link_removal_failure_after_another_link_says_what_was_removed() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for crate_name in ["monochromatic-a", "monochromatic-b"] {
        // What: one version whose install has not finished, so no finished version of the crate stays,
        //  and a link naming a version an earlier command removed.
        // Why: a crate with a finished version keeps it and its link is repointed rather than removed,
        //  so this is the state in which this run removes a link at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anUnfinishedVersion(root, crateName, '1.0.0');
        // symlink('0.0.9', currentLink(root, crateName));
        // ```
        an_unfinished_version(&root, crate_name, "1.0.0");
        std::os::unix::fs::symlink("0.0.9", current_link(&root, crate_name))
            .expect("a link whose version is gone");
    }
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}")
        .expect("a lock that names nothing");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    // `monochromatic-b`'s crate directory may be read and searched but not written, so its link cannot be removed.
    let unlistable = root.join("cargo").join("monochromatic-b");
    set_mode(&unlistable, 0o555);
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    set_mode(&unlistable, 0o755);
    let error = pruned.expect_err("the second link cannot be removed");
    let gone = current_link(&root, "monochromatic-a");
    assert!(
        error.text().contains(&gone.display().to_string()),
        "the report names the link it removed: {error}"
    );
    assert!(
        !error.text().contains("nothing was deleted"),
        "a link was removed: {error}"
    );
}

/// The link removal takes only a version this run deletes or one that is already gone:
/// a `current` another command moved to a version it just installed is that command's to keep.
#[test]
fn the_link_removal_leaves_a_current_that_names_a_version_installed_meanwhile() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "monochromatic-lint", "1.1.0"),
        "monochromatic-lint",
        "1.1.0",
        &["monochromatic-lint"],
    );
    std::os::unix::fs::symlink("1.1.0", current_link(&root, "monochromatic-lint"))
        .expect("current");
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}")
        .expect("a lock that names nothing");
    // Another command finishes installing 1.2.0 and points `current` at it while this run lists worktrees.
    let installed_into = root.clone();
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            finish_install(
                &version_directory(&installed_into, "monochromatic-lint", "1.2.0"),
                "monochromatic-lint",
                "1.2.0",
                &["monochromatic-lint"],
            );
            let link = current_link(&installed_into, "monochromatic-lint");
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink("1.2.0", link).expect("point at the new install");
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");

    let link = current_link(&root, "monochromatic-lint");
    assert!(
        version_directory(&root, "monochromatic-lint", "1.2.0").is_dir(),
        "the concurrent install survives"
    );
    assert_eq!(
        fs::read_link(&link).expect("a link"),
        PathBuf::from("1.2.0"),
        "the concurrent install's link is gone"
    );
    assert!(fs::metadata(&link).is_ok(), "and it resolves");
}

/// Sets a directory's mode,
/// so a read of it can be made to fail.
fn set_mode(
    path: &std::path::Path,
    mode: u32,
) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
}

/// The scan reports a crate directory it could not read instead of leaving it out:
/// a caller that reads silence as "no versions are left" would delete the whole directory,
/// including a version a lock names.
#[test]
fn a_crate_directory_the_scan_cannot_read_is_an_error_and_not_an_empty_crate() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.2.0"),
        "fd-find",
        "1.2.0",
        &["fd"],
    );
    let crate_dir = root.join("cargo").join("fd-find");
    set_mode(&crate_dir, 0o000);
    let scanned = present_versions(&root);
    set_mode(&crate_dir, 0o755);
    let error = scanned.expect_err("a directory it cannot read proves nothing");
    assert!(
        error.text().contains(&crate_dir.display().to_string()),
        "the message names the directory: {error}"
    );
}

/// A refusal carries what the run has already removed;
/// with nothing removed it says so instead,
/// so a failure after a deletion never claims that nothing was deleted.
#[test]
fn a_refusal_after_a_removal_names_what_went_and_never_claims_nothing_was_deleted() {
    let gone: PathBuf = PathBuf::from("/tree/cargo/fd-find/1.1.0");
    let scan = "cannot read /tree/cargo: Permission denied (os error 13)";
    let after = after_removing(ToolchainError::failure(scan), std::slice::from_ref(&gone));
    assert!(
        after.text().contains(&gone.display().to_string()),
        "the message names what was removed: {after}"
    );
    assert!(after.text().contains("already removed"), "{after}");
    assert!(!after.text().contains("nothing was deleted"), "{after}");
    let before = after_removing(ToolchainError::failure(scan), &[]);
    assert!(
        before.text().contains("nothing was deleted"),
        "a failure before any removal says so: {before}"
    );
    assert_eq!(
        before.kind,
        ToolchainError::failure("").kind,
        "the refusal keeps the kind it was raised with"
    );
}

/// A prune that cannot read a crate directory deletes nothing and says so,
/// rather than reporting that there was nothing to prune.
#[test]
fn the_command_refuses_when_it_cannot_read_a_crate_directory() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    finish_install(
        &version_directory(&root, "fd-find", "1.2.0"),
        "fd-find",
        "1.2.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.2.0\",\"route\":\"cargo-binstall\"}}}").expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let crate_dir = root.join("cargo").join("fd-find");
    set_mode(&crate_dir, 0o000);
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    set_mode(&crate_dir, 0o755);
    let error = pruned.expect_err("a crate directory it cannot read proves nothing");
    assert!(
        error.text().contains(&crate_dir.display().to_string()),
        "the message names the directory: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.2.0").is_dir(),
        "the version the lock names was deleted"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "a version no lock names was deleted"
    );
}

/// A `cargo-binstall` row with no version is not a lock row this command can judge:
/// reading it as naming nothing would delete the crate it installs,
/// so the read refuses and the version stays.
#[test]
fn a_cargo_binstall_row_without_a_version_refuses_the_prune_and_deletes_nothing() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    let broken = rig
        ._directory
        .path()
        .join("clone")
        .join("chromapm.lock.json");
    fs::create_dir_all(rig._directory.path().join("clone")).expect("make");
    fs::write(&broken, "{\"tools\":{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"route\":\"cargo-binstall\"}}}").expect("write");
    let error = prune_toolchain(
        &rig.scope,
        &rig.runner,
        std::slice::from_ref(&broken),
        false,
    )
    .expect_err("the row names no version");
    assert!(
        error.text().contains("cargo:fd-find"),
        "the message names the row: {error}"
    );
    assert!(
        error.text().contains("nothing was deleted"),
        "the message says nothing happened: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "nothing was deleted"
    );
}

/// An explicit `--lockfile` whose file is gone by the time the command reads it refuses the prune:
/// a check that runs before the read can be outrun by a concurrent rename,
/// and then the lock would protect nothing while the prune deletes the version it names.
#[test]
fn an_explicit_lock_that_vanishes_before_it_is_read_refuses_the_prune_and_deletes_nothing() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    let clone_lock = write_lock(&rig._directory.path().join("clone"), "fd-find", "1.1.0");
    let moved_aside = clone_lock.with_file_name("chromapm.lock.json.moved");
    let vanished = clone_lock.clone();
    // A concurrent command renames the lock away while this run lists worktrees, before it reads any lock.
    rig.runner.on(
        "git -C",
        Box::new(move |_request| {
            if vanished.exists() {
                fs::rename(&vanished, &moved_aside).expect("move the lock aside");
            }
        }),
    );
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let error = prune_toolchain(
        &rig.scope,
        &rig.runner,
        std::slice::from_ref(&clone_lock),
        false,
    )
    .expect_err("the named lock is gone when it is read");
    assert!(
        error.text().contains(&clone_lock.display().to_string()),
        "the message names the path: {error}"
    );
    assert!(
        error.text().contains("cannot be read"),
        "the refusal comes from the read and not from a check before it: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "nothing was deleted"
    );
}

/// The read stage itself tells the two kinds of lock apart:
/// one discovery reported may be absent,
/// one the caller named may not.
#[test]
fn the_read_stage_refuses_a_missing_explicit_lock_and_skips_a_missing_discovered_one() {
    let rig = Rig::new();
    let absent: PathBuf = rig
        ._directory
        .path()
        .join("absent")
        .join("chromapm.lock.json");
    assert!(
        named_by_all(std::slice::from_ref(&absent), &[]).is_ok(),
        "a lock discovery reports may be absent"
    );
    let error = named_by_all(&[], std::slice::from_ref(&absent))
        .expect_err("a lock the caller named must be readable");
    assert!(
        error.text().contains(&absent.display().to_string()),
        "the message names the path: {error}"
    );
    assert!(
        error.text().contains("nothing was deleted"),
        "the message says nothing happened: {error}"
    );
}

/// An explicit `--lockfile` path that never existed refuses the prune too:
/// a deletion command must not read a mistyped path as protecting nothing.
#[test]
fn an_explicit_lock_file_that_does_not_exist_refuses_the_prune_and_deletes_nothing() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), "{\"tools\":{}}").expect("write");
    let missing: PathBuf = rig
        ._directory
        .path()
        .join("clone")
        .join("chromapm.lock.json");
    let error = prune_toolchain(
        &rig.scope,
        &rig.runner,
        std::slice::from_ref(&missing),
        false,
    )
    .expect_err("the named lock does not exist");
    assert!(
        error.text().contains(&missing.display().to_string()),
        "the message names the path: {error}"
    );
    assert!(
        version_directory(&root, "fd-find", "1.1.0").is_dir(),
        "nothing was deleted"
    );
}

/// The controls of a lock row this build cannot read:
/// the run stops before it deletes anything and names the file and the row,
/// and a lock whose rows are whole still leaves the pass the copies of a tool no lock names.
#[path = "prune_cargo_tests/a_lock_row_this_build_cannot_read_tests.rs"]
mod a_lock_row_this_build_cannot_read_tests;

/// The unit tests of the sentence about who removes a copy a `store prune` moved aside,
/// held against each answer the judge of a hidden name's owner can give.
#[path = "prune_cargo_tests/the_words_about_a_copy_moved_aside_tests.rs"]
mod the_words_about_a_copy_moved_aside_tests;

/// The controls of a version directory a running process holds:
/// the copy a real child stands in stays,
/// and the two times keep or let go a copy a process that hides what it runs may be holding.
#[path = "prune_cargo_tests/what_the_running_processes_hold_tests.rs"]
mod what_the_running_processes_hold_tests;

/// The controls of the flat downloads:
/// a finished one goes and is named in the run's report,
/// a half-written one and one a running child holds open stay,
/// a version's own folder of downloads is never touched,
/// and a dry run names the flat ones and leaves them.
#[path = "prune_cargo_tests/the_flat_downloads_a_finished_install_left_tests.rs"]
mod the_flat_downloads_a_finished_install_left_tests;

/// The controls of the order the cleanup uses over version names:
/// four names of a prefix and a whole number keep the two highest numbers in either listing order,
/// names the version order cannot place are all kept,
/// and the dotted names the release read used as its control are unchanged.
#[path = "prune_cargo_tests/the_order_the_cleanup_uses_for_version_names_tests.rs"]
mod the_order_the_cleanup_uses_for_version_names_tests;

/// Before switching the plan,
/// an account may have checkouts from both generations.
#[test]
fn both_lock_files_in_one_registered_checkout_protect_installs() {
    let rig = Rig::new();
    let root = rig.scope.root.clone();
    let old = root.join("toolchain.lock.json");
    let current = root.join("chromapm.lock.json");
    for path in [&old, &current] {
        fs::write(path, r#"{"tools":{}}"#).expect("lock file");
    }
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD abc\n\n", root.display()),
        0,
    );
    let (files, unreadable) = worktree_lock_files(&rig.runner, &root).expect("read locks");
    assert!(unreadable.is_empty(), "{unreadable:?}");
    assert!(
        files.contains(&current) && files.contains(&old),
        "{files:?}"
    );
    fs::remove_file(&current).expect("return to old layout");
    let (older, missing) = worktree_lock_files(&rig.runner, &root).expect("read older lock");
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(older, [old]);
}
