//! Controls for the large files the conversion write leaves alone:
//! a file the clone holds as Git's checkout would write it is not written,
//! and every state in which that cannot be shown reaches Git,
//! which is read off the bytes and the inode of the file afterwards.
//! Why:
//!  The fixtures use the real `git-lfs`,
//!  because what its filter writes under each setting is the thing being asked.
//!  As in the sibling controls of the conversion write,
//!  the fixture's own work tree stands for the clone:
//!  a copy cannot carry the change times the index recorded.

/// The module under control.
use super::*;
/// The conversion fence read and write the step is part of.
use super::super::add_fill_conversion_write::{
    read_the_conversion_fence,
    write_the_conversion_paths,
};
/// The paths the fence left to Git.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence;
/// The paths' bytes as the fence names them,
/// and one Git run with the context's variables,
/// which finds `git-lfs` on this run's own `PATH`.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_git_reads::{
    run_in,
    words,
};
/// The attribute and setting values the filter's condition is asked about.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_rules::{
    AutoCrlf,
    EolAttribute,
    EolSetting,
    TextAttribute,
};
/// The condition that the large file filter converts a path alone.
use super::super::add_fill_large_files_settings_that_leave_them_alone::only_the_large_file_filter_converts;
/// The source as the add reads it.
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::{
    SnapshotSource,
    common_source,
};
/// The main worktree's identity and a tracked file written before the index is.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    main_identity,
    tracked,
};
/// The real `git-lfs`,
/// or the line that says the control did not run.
use crate::the_real_git_and_the_stand_ins_a_control_starts::real_git_lfs_the_run_requires::required;
/// A folder of its own,
/// the context whose variables keep a person's settings out,
/// and a repository in that folder.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// The fixture's removal.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Setting the executable bit in one control;
/// the inode that tells a written file from one left alone comes with the module's own `MetadataExt`.
use std::os::unix::fs::PermissionsExt as _;
/// The fixture's paths.
use std::path::PathBuf;

/// A large file longer than any pointer text,
/// so its stat data alone may prove it,
/// in folders of its own as large files mostly are.
const LONG: &str = "art/scans/long.bin";
/// A large file as short as a pointer text,
/// which is read.
const SHORT: &str = "short.bin";
/// What the short file holds.
const SHORT_CONTENT: &[u8] = b"short content\n";

/// An index time before every file,
/// so no file is taken on its stat data alone.
const NOTHING_IS_PROVEN_UNREAD: (i64, u32) = (0, 0);
/// An index time after every file,
/// so every unchanged file is proven by its stat data.
const EVERY_TIME_PROVES: (i64, u32) = (i64::MAX / 2, 0);

/// The settings `git lfs install` writes,
/// set in the fixture repository alone.
const STOCK_SETTINGS: &[(&str, &str)] = &[
    ("filter.lfs.clean", "git-lfs clean -- %f"),
    ("filter.lfs.smudge", "git-lfs smudge -- %f"),
    ("filter.lfs.process", "git-lfs filter-process"),
    ("filter.lfs.required", "true"),
];

/// The words that name the long file's blob in the commit.
fn long_blob() -> String {
    return format!("HEAD:{LONG}");
}

/// What the long file holds.
fn long_content() -> Vec<u8> {
    return vec![b'a'; BLOB_SIZE_CUTOFF * 3];
}

/// One Git command in `repo` that must succeed,
/// answering its standard output.
fn git_here(
    repo: &std::path::Path,
    arguments: &[&str],
) -> Vec<u8> {
    let output =
        run_in(&git_context(), repo, &words(arguments), None, Vec::new()).expect("Git starts");
    assert_eq!(
        output.code,
        Some(0),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return output.stdout;
}

/// A repository under `root` that tracks a long and a short large file,
/// both checked out as their content;
/// nothing where this machine has no `git-lfs`.
fn large_file_source(root: &std::path::Path) -> Option<PathBuf> {
    required("the large files the ZFS add leaves alone")?;
    let repo: PathBuf = repository(root, "source");
    for (key, value) in STOCK_SETTINGS {
        git_here(repo.as_path(), &["config", key, value]);
    }
    tracked(
        repo.as_path(),
        ".gitattributes",
        b"*.bin filter=lfs diff=lfs merge=lfs -text\n",
    );
    tracked(repo.as_path(), LONG, long_content().as_slice());
    tracked(repo.as_path(), SHORT, SHORT_CONTENT);
    commit(repo.as_path());
    return Some(repo);
}

/// Record every file of `repo` in a commit.
fn commit(repo: &std::path::Path) {
    git_here(repo, &["add", "--all"]);
    git_here(repo, &["commit", "--quiet", "--message=fixture"]);
}

/// The source of `repo` as the add proves it,
/// with its index as the fill's private index.
fn source_of(repo: &std::path::Path) -> SnapshotSource {
    let source: SnapshotSource =
        common_source(&git_context(), &main_identity(repo)).expect("a source");
    std::fs::write(
        repo.join(".git").join(PENDING_INDEX_NAME),
        source.clean.index_bytes.as_slice(),
    )
    .expect("the private index");
    return source;
}

/// Run the fill's conversion write on `repo` as its own clone,
/// and answer how many paths it gave Git.
fn written(
    repo: &std::path::Path,
    source: &SnapshotSource,
    context: &GitContext,
    source_index_mtime: (i64, u32),
) -> usize {
    let fence: Fence = read_the_conversion_fence(source, context).expect("the fence");
    return write_the_conversion_paths(
        source,
        context,
        (repo.join(".git").as_path(), repo),
        (source.clean.hash_length, source_index_mtime),
        fence,
    )
    .expect("the conversion write");
}

/// What the step decides for the two large files of `repo`.
fn decided(
    repo: &std::path::Path,
    source: &SnapshotSource,
    source_index_mtime: (i64, u32),
) -> Decided {
    let admin: PathBuf = repo.join(".git");
    let places: WhereTheFillWorks<'_> = WhereTheFillWorks {
        admin_path: admin.as_path(),
        clone_root: repo,
        common_dir: source.common_dir.as_path(),
        hash_length: source.clean.hash_length,
        source_index_mtime,
    };
    return leave_the_large_files_the_clone_holds(
        &git_context(),
        &places,
        vec![LONG.as_bytes().to_vec(), SHORT.as_bytes().to_vec()],
    );
}

/// The inode of `name` in `repo`,
/// which Git changes when it writes the file.
fn inode(
    repo: &std::path::Path,
    name: &str,
) -> u64 {
    return std::fs::metadata(repo.join(name)).expect("the file").ino();
}

/// The bytes of `name` in `repo`.
fn bytes(
    repo: &std::path::Path,
    name: &str,
) -> Vec<u8> {
    return std::fs::read(repo.join(name)).expect("the file");
}

/// Whether this run sets `GIT_LFS_SKIP_SMUDGE`,
/// in which case leaving the clone's content cannot be shown and the refusal is proved instead.
/// Why:
///  A run whose environment sets it asks Git for pointer texts,
///  so the step refuses every large file and Git writes the pointer texts that setting asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.GIT_LFS_SKIP_SMUDGE !== undefined) { console.info('LARGE FILE LEAVING CONTROL NOT RUN: ...'); assert(written(...) === 2); return true; }
/// ```
fn skip_smudge_in_the_environment_proves_the_refusal_instead(
    name: &str,
    repo: &std::path::Path,
    source: &SnapshotSource,
    root: &std::path::Path,
) -> bool {
    let Some(value) = std::env::var_os("GIT_LFS_SKIP_SMUDGE") else {
        return false;
    };
    eprintln!(
        "LARGE FILE LEAVING CONTROL NOT RUN: {name} (this run sets GIT_LFS_SKIP_SMUDGE={}, so the step refuses every large file and Git writes pointer texts; this control proves that refusal instead)",
        value.to_string_lossy()
    );
    let pointer_long: Vec<u8> = git_here(repo, &["cat-file", "blob", long_blob().as_str()]);
    let pointer_short: Vec<u8> = git_here(repo, &["cat-file", "blob", "HEAD:short.bin"]);
    assert!(
        written(repo, source, &git_context(), EVERY_TIME_PROVES) >= 2,
        "every large file goes to Git"
    );
    assert_eq!(
        bytes(repo, LONG),
        pointer_long,
        "Git writes the long file's pointer text"
    );
    assert_eq!(
        bytes(repo, SHORT),
        pointer_short,
        "Git writes the short file's pointer text"
    );
    remove(root);
    return true;
}

/// Both files the clone holds are left as they are,
/// the long one without a read and the short one after its hash matched;
/// with no file proven by its stat data,
/// both are read and still left.
#[test]
fn a_large_file_the_clone_holds_is_not_written_and_a_long_one_is_not_read() {
    let root: PathBuf = fixture("large-files-held");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_large_file_the_clone_holds_is_not_written_and_a_long_one_is_not_read",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    let before: (u64, u64) = (inode(repo.as_path(), LONG), inode(repo.as_path(), SHORT));
    assert_eq!(
        written(repo.as_path(), &source, &git_context(), EVERY_TIME_PROVES),
        0,
        "no large file the clone holds is given to Git"
    );
    assert_eq!(
        (inode(repo.as_path(), LONG), inode(repo.as_path(), SHORT)),
        before,
        "neither file was written"
    );
    let proven: Decided = decided(repo.as_path(), &source, EVERY_TIME_PROVES);
    assert_eq!(
        (proven.left_unread, proven.left_after_hashing),
        (1, 1),
        "the long file is left unread and the short one is hashed"
    );
    let unproven: Decided = decided(repo.as_path(), &source, NOTHING_IS_PROVEN_UNREAD);
    assert_eq!(
        (unproven.left_unread, unproven.left_after_hashing),
        (0, 2),
        "a file the times do not prove is read"
    );
    assert!(unproven.git_writes.is_empty());
    remove(root.as_path());
}

/// A file written after the index recorded it,
/// at the same length,
/// is written again by Git.
#[test]
fn a_changed_large_file_goes_to_git() {
    let root: PathBuf = fixture("large-files-changed");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_changed_large_file_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    std::fs::write(repo.join(LONG), vec![b'b'; long_content().len()]).expect("a later write");
    assert_eq!(
        written(repo.as_path(), &source, &git_context(), EVERY_TIME_PROVES),
        1
    );
    assert_eq!(bytes(repo.as_path(), LONG), long_content());
    remove(root.as_path());
}

/// A file checked out as its pointer text,
/// which the index records as it stands,
/// is written with its content.
#[test]
fn a_pointer_text_where_the_content_belongs_goes_to_git() {
    let root: PathBuf = fixture("large-files-pointer-text");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let pointer: Vec<u8> = git_here(repo.as_path(), &["cat-file", "blob", long_blob().as_str()]);
    tracked(repo.as_path(), LONG, pointer.as_slice());
    git_here(repo.as_path(), &["add", LONG]);
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_pointer_text_where_the_content_belongs_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    assert_eq!(
        written(repo.as_path(), &source, &git_context(), EVERY_TIME_PROVES),
        1
    );
    assert_eq!(bytes(repo.as_path(), LONG), long_content());
    remove(root.as_path());
}

/// Make the index of `repo` name other content for the long file than the file holds,
/// while its stat data stays the file's own,
/// and answer that other content.
/// Both contents are tracked,
/// so Git can write either.
fn index_names_other_content(
    repo: &std::path::Path,
    length: usize,
) -> Vec<u8> {
    let other: Vec<u8> = vec![b'c'; length];
    tracked(repo, "other.bin", other.as_slice());
    commit(repo);
    std::fs::write(
        repo.join(".git").join("other-pointer"),
        git_here(repo, &["cat-file", "blob", "HEAD:other.bin"]),
    )
    .expect("the other pointer");
    // `--renormalize` runs the clean filter on the unchanged file again, which here names the other content.
    // Git runs no clean command while `filter.lfs.process` is set, so that key is taken out for this one `add`.
    git_here(repo, &["config", "--unset", "filter.lfs.process"]);
    git_here(
        repo,
        &[
            "config",
            "filter.lfs.clean",
            "cat >/dev/null; cat .git/other-pointer",
        ],
    );
    git_here(repo, &["add", "--renormalize", LONG]);
    for (key, value) in STOCK_SETTINGS {
        git_here(repo, &["config", key, value]);
    }
    git_here(repo, &["commit", "--quiet", "--message=other"]);
    return other;
}

/// An index whose pointer names other content of the same length:
/// a file that is read is found to hold the wrong content,
/// and Git writes the content the index names.
#[test]
fn a_file_read_and_found_to_hold_other_content_goes_to_git() {
    let root: PathBuf = fixture("large-files-wrong-name");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let other: Vec<u8> = index_names_other_content(repo.as_path(), long_content().len());
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_file_read_and_found_to_hold_other_content_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    assert_eq!(bytes(repo.as_path(), LONG), long_content());
    assert_eq!(
        written(
            repo.as_path(),
            &source,
            &git_context(),
            NOTHING_IS_PROVEN_UNREAD
        ),
        1
    );
    assert_eq!(bytes(repo.as_path(), LONG), other);
    remove(root.as_path());
}

/// A file that is not as long as its pointer says goes to Git,
/// also where its stat data would leave it unread.
#[test]
fn a_file_of_another_length_than_its_pointer_says_goes_to_git() {
    let root: PathBuf = fixture("large-files-wrong-length");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let other: Vec<u8> = index_names_other_content(repo.as_path(), long_content().len() + 1);
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_file_of_another_length_than_its_pointer_says_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    assert_eq!(
        written(repo.as_path(), &source, &git_context(), EVERY_TIME_PROVES),
        1
    );
    assert_eq!(bytes(repo.as_path(), LONG), other);
    remove(root.as_path());
}

/// A file whose executable bit is not the entry's goes to Git,
/// though its stat data is the one the index recorded.
/// The source proof refuses such a checkout,
/// so the step is asked directly.
#[test]
fn a_large_file_with_another_executable_bit_goes_to_git() {
    let root: PathBuf = fixture("large-files-mode");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_large_file_with_another_executable_bit_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    git_here(repo.as_path(), &["config", "core.filemode", "false"]);
    std::fs::set_permissions(repo.join(LONG), std::fs::Permissions::from_mode(0o755))
        .expect("an executable file");
    // Taken out and added again, so the entry records the file's stat data as it now is, and, with `core.filemode`
    // off, the mode of a file that cannot be run. A plain `git add` would leave the old entry: Git compares times
    // to the second.
    git_here(repo.as_path(), &["rm", "--cached", "--quiet", LONG]);
    git_here(repo.as_path(), &["add", LONG]);
    std::fs::copy(
        repo.join(".git").join("index"),
        repo.join(".git").join(PENDING_INDEX_NAME),
    )
    .expect("the private index that records the executable file as not executable");
    let proven: Decided = decided(repo.as_path(), &source, EVERY_TIME_PROVES);
    assert_eq!(proven.git_writes, vec![LONG.as_bytes().to_vec()]);
    remove(root.as_path());
}

/// A path another filter converts is written by that filter,
/// though its blob is a pointer that names the file's content.
#[test]
fn a_path_of_another_filter_goes_to_git() {
    let root: PathBuf = fixture("large-files-other-filter");
    let Some(repo) = large_file_source(root.as_path()) else {
        return;
    };
    for (key, value) in [
        ("filter.shout.clean", "git-lfs clean -- %f"),
        ("filter.shout.smudge", "tr a-z A-Z"),
    ] {
        git_here(repo.as_path(), &["config", key, value]);
    }
    std::fs::create_dir_all(repo.join(".git").join("info")).expect("the info folder");
    std::fs::write(
        repo.join(".git").join("info").join("attributes"),
        b"word.shout filter=shout\n",
    )
    .expect("the attributes of this repository");
    tracked(repo.as_path(), "word.shout", long_content().as_slice());
    commit(repo.as_path());
    let pointer: Vec<u8> = git_here(repo.as_path(), &["cat-file", "blob", "HEAD:word.shout"]);
    let source: SnapshotSource = source_of(repo.as_path());
    if skip_smudge_in_the_environment_proves_the_refusal_instead(
        "a_path_of_another_filter_goes_to_git",
        repo.as_path(),
        &source,
        root.as_path(),
    ) {
        return;
    }
    assert_eq!(
        written(repo.as_path(), &source, &git_context(), EVERY_TIME_PROVES),
        1
    );
    assert_eq!(
        bytes(repo.as_path(), "word.shout"),
        pointer.to_ascii_uppercase()
    );
    remove(root.as_path());
}

/// One setting under which a large file may not come out as its content.
struct Setting {
    /// Its name in a failure.
    name: &'static str,
    /// Configuration keys set after the commit,
    /// `None` for a key that is removed.
    settings: &'static [(&'static str, Option<&'static str>)],
    /// The `.lfsconfig` text,
    /// where one is written.
    lfsconfig: Option<&'static str>,
    /// Whether the `.lfsconfig` is committed and then removed from the work tree.
    lfsconfig_in_the_index_alone: bool,
    /// Whether the context sets `GIT_LFS_SKIP_SMUDGE`.
    skip_smudge: bool,
    /// Whether Git then writes the pointer text rather than the content.
    pointer_text: bool,
}

/// A setting that changes nothing,
/// the base of each case.
const UNCHANGED: Setting = Setting {
    name: "",
    settings: &[],
    lfsconfig: None,
    lfsconfig_in_the_index_alone: false,
    skip_smudge: false,
    pointer_text: true,
};

/// The settings under which every large file goes to Git.
const SETTINGS: &[Setting] = &[
    Setting {
        name: "GIT_LFS_SKIP_SMUDGE",
        skip_smudge: true,
        ..UNCHANGED
    },
    Setting {
        name: "a skipping filter process",
        settings: &[("filter.lfs.process", Some("git-lfs filter-process --skip"))],
        ..UNCHANGED
    },
    Setting {
        name: "a skipping smudge command",
        settings: &[
            ("filter.lfs.process", None),
            ("filter.lfs.smudge", Some("git-lfs smudge --skip -- %f")),
        ],
        ..UNCHANGED
    },
    Setting {
        name: "no command that writes content",
        settings: &[
            ("filter.lfs.process", None),
            ("filter.lfs.smudge", None),
            ("filter.lfs.required", Some("false")),
        ],
        ..UNCHANGED
    },
    Setting {
        name: "another clean command",
        settings: &[("filter.lfs.clean", Some("git-lfs clean %f"))],
        pointer_text: false,
        ..UNCHANGED
    },
    Setting {
        name: "lfs.fetchexclude",
        settings: &[("lfs.fetchexclude", Some("*"))],
        ..UNCHANGED
    },
    Setting {
        name: "lfs.fetchinclude",
        settings: &[("lfs.fetchinclude", Some("nothing/*"))],
        ..UNCHANGED
    },
    Setting {
        name: "a fetch filter in .lfsconfig",
        lfsconfig: Some("[lfs]\n\tfetchExclude = *\n"),
        ..UNCHANGED
    },
    Setting {
        name: "a fetch filter in the index's .lfsconfig",
        lfsconfig: Some("[lfs]\n\tfetchexclude = *\n"),
        lfsconfig_in_the_index_alone: true,
        ..UNCHANGED
    },
];

/// Under each setting both large files go to Git,
/// whose checkout then writes what the setting makes of them.
#[test]
fn a_setting_under_which_git_may_write_something_else_sends_every_large_file_to_git() {
    let ambient_skip: bool = std::env::var_os("GIT_LFS_SKIP_SMUDGE").is_some();
    if ambient_skip {
        eprintln!(
            "LARGE FILE SETTING CONTROL NOT RUN: a_setting_under_which_git_may_write_something_else_sends_every_large_file_to_git (this run sets GIT_LFS_SKIP_SMUDGE, so the step refuses every large file under every setting and Git writes pointer texts; this control proves that refusal instead)"
        );
    }
    for case in SETTINGS {
        let root: PathBuf = fixture("large-files-settings");
        let Some(repo) = large_file_source(root.as_path()) else {
            return;
        };
        if case.lfsconfig_in_the_index_alone {
            tracked(
                repo.as_path(),
                ".lfsconfig",
                case.lfsconfig.expect("a text").as_bytes(),
            );
            commit(repo.as_path());
        }
        let source: SnapshotSource = source_of(repo.as_path());
        for (key, value) in case.settings {
            match value {
                Some(set) => git_here(repo.as_path(), &["config", key, set]),
                None => git_here(repo.as_path(), &["config", "--unset", key]),
            };
        }
        if case.lfsconfig_in_the_index_alone {
            std::fs::remove_file(repo.join(".lfsconfig")).expect("the index alone holds it");
        } else if let Some(text) = case.lfsconfig {
            std::fs::write(repo.join(".lfsconfig"), text).expect("the file");
        }
        let mut context: GitContext = git_context();
        if case.skip_smudge {
            context
                .overlay
                .push(("GIT_LFS_SKIP_SMUDGE".into(), "1".into()));
        }
        let pointer: Vec<u8> =
            git_here(repo.as_path(), &["cat-file", "blob", long_blob().as_str()]);
        let before: std::fs::Metadata =
            std::fs::metadata(repo.join(LONG)).expect("the file before the write");
        assert_eq!(
            written(repo.as_path(), &source, &context, EVERY_TIME_PROVES),
            2,
            "{}",
            case.name
        );
        let after: std::fs::Metadata =
            std::fs::metadata(repo.join(LONG)).expect("the file after the write");
        assert!(
            (before.ino(), before.mtime(), before.mtime_nsec())
                != (after.ino(), after.mtime(), after.mtime_nsec()),
            "{}",
            case.name
        );
        let expected: Vec<u8> = if ambient_skip || case.pointer_text {
            pointer
        } else {
            long_content()
        };
        assert_eq!(bytes(repo.as_path(), LONG), expected, "{}", case.name);
        remove(root.as_path());
    }
}

/// The large file filter stands alone only where no other rule of the path converts its bytes:
/// each other rule,
/// another filter's name and no filter at all answer no.
#[test]
fn only_the_large_file_filter_alone_lets_a_held_file_stand() {
    let quiet: ConversionRules = ConversionRules {
        auto_crlf: AutoCrlf::False,
        core_eol: EolSetting::Unset,
    };
    let alone: PathAttributes = PathAttributes {
        filter: true,
        large_file_filter: true,
        text: TextAttribute::Unset,
        ..PathAttributes::default()
    };
    assert!(only_the_large_file_filter_converts(&alone, &quiet));
    for held in [
        PathAttributes {
            large_file_filter: false,
            ..alone.clone()
        },
        PathAttributes {
            ident: true,
            ..alone.clone()
        },
        PathAttributes {
            encoding: true,
            ..alone.clone()
        },
        PathAttributes {
            text: TextAttribute::Other,
            ..alone.clone()
        },
        PathAttributes {
            eol: EolAttribute::Crlf,
            ..alone.clone()
        },
    ] {
        assert!(
            !only_the_large_file_filter_converts(&held, &quiet),
            "{held:?}"
        );
    }
    let adds_endings: ConversionRules = ConversionRules {
        auto_crlf: AutoCrlf::True,
        ..quiet
    };
    assert!(
        !only_the_large_file_filter_converts(&alone, &adds_endings),
        "an unset text attribute is read the careful way, so core.autocrlf sends the path to Git"
    );
}
