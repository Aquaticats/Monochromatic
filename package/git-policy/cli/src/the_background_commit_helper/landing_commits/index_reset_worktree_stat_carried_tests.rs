//! Controls for the stat data a landing carries from the index the commit was staged through:
//!  one per condition the carry asks,
//!  one per way a path keeps the proof,
//!  and the count of file content a landing reads inside its index lock,
//!  which is zero for a carried path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const (scene, staging) = aSceneWithAStagingIndex(); const done = landingResetCarrying(.., staging); expect(entryOf('a').stat).toEqual(statOfFile('a'));
//! ```

use crate::the_background_commit_helper::landing_commits::index_reset_file::support::git_starts::git_with;
use crate::the_background_commit_helper::landing_commits::index_reset_file::support::reads_after_a_reset::{
    entry_of,
    index_bytes,
    listing,
    named,
    stat_of_file,
};
use crate::the_background_commit_helper::landing_commits::index_reset_file::support::scene_and_copy::{
    copy_of,
    finish,
    scene,
};
use crate::the_background_commit_helper::landing_commits::index_reset_file::support::scene_asked_for::{
    Edit,
    Plan,
    Scene,
};
use crate::the_background_commit_helper::landing_commits::index_reset_file::support::the_landings_reset::{
    landing_reset,
    landing_reset_carrying,
};
use crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_carried::{
    Carried,
    INDEX_ENTRIES_PER_PROVEN_PATH,
    carried_stat,
};
use crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_proofs::content_read;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::{
    IndexStamp,
    StatData,
};
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::IndexPaths;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::{
    Path,
    PathBuf,
};

/// The files of the first commit.
const FILES: &[(&str, &[u8], bool)] = &[
    ("a", b"a one\n", false),
    ("d/x", b"x one\n", false),
    ("z", b"z one\n", false),
];

/// The two paths every control of this file commits.
const CHANGED: &[&str] = &["a", "d/x"];

/// What:
///  The path of the staging index a control builds inside a scene's repository.
/// Why:
///   A control names the file the landing reads,
///  and it stands beside the live index the landing writes,
///  which is where the wrapper's own preparation keeps its private commit index (inside the commit's scratch tree).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stagingIndexPath = (repo) => join(repo, '.git', 'staging.index');
/// ```
fn staging_index_path(repo: &Path) -> PathBuf {
    return repo.join(".git").join("staging.index");
}

/// What:
///  Stages the worktree's named files into `index` as Git does,
///  so that index holds the object name and the stat data of the file whose bytes it hashed.
/// Why:
///   The staging index a landing reads is the one the client staged the commit through,
///  and a copy of the live index would hold the *first* commit's entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageInto(repo, index, paths) { gitInIndex(repo, index, ['read-tree', 'HEAD']); gitInIndex(repo, index, ['add', '--', ...paths]); }
/// ```
fn stage_into(
    repo: &Path,
    index: &Path,
    paths: &[&str],
) {
    let variables: [(&str, std::ffi::OsString); 1] =
        [("GIT_INDEX_FILE", index.as_os_str().to_os_string())];
    // A file the copy brought describes another directory's inodes, so the staging index is made fresh from the tree.
    if index.exists() {
        std::fs::remove_file(index).expect("the staging index is made again");
    }
    let read_tree: std::process::Output =
        git_with(repo, variables.as_slice(), &["read-tree", "HEAD"], None);
    assert!(
        read_tree.status.success(),
        "git read-tree: {}",
        String::from_utf8_lossy(&read_tree.stderr)
    );
    let mut arguments: Vec<&str> = vec!["add", "--"];
    arguments.extend(paths.iter().copied());
    let added: std::process::Output =
        git_with(repo, variables.as_slice(), arguments.as_slice(), None);
    assert!(
        added.status.success(),
        "git add: {}",
        String::from_utf8_lossy(&added.stderr)
    );
}

/// What:
///  The tree the index `index` holds,
///  written as a commit whose parent is the branch's commit.
/// Why:
///   The landed commit is the one the staging index describes,
///  which is what the wrapper's own route commits,
///  and a control that stages other bytes afterwards is the replay whose landed object differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = gitInIndex(repo, index, ['write-tree']); return gitText(repo, ['commit-tree', tree, '-p', 'HEAD', '-m', message]);
/// ```
fn commit_from(
    repo: &Path,
    index: &Path,
    message: &str,
) -> String {
    let variables: [(&str, std::ffi::OsString); 1] =
        [("GIT_INDEX_FILE", index.as_os_str().to_os_string())];
    let tree: std::process::Output = git_with(repo, variables.as_slice(), &["write-tree"], None);
    assert!(
        tree.status.success(),
        "git write-tree: {}",
        String::from_utf8_lossy(&tree.stderr)
    );
    let tree_name: String = String::from_utf8(tree.stdout)
        .expect("UTF-8")
        .trim_end()
        .to_string();
    let made: std::process::Output = git_with(
        repo,
        &[],
        &[
            "commit-tree",
            tree_name.as_str(),
            "-p",
            "HEAD",
            "-m",
            message,
        ],
        None,
    );
    assert!(
        made.status.success(),
        "git commit-tree: {}",
        String::from_utf8_lossy(&made.stderr)
    );
    return String::from_utf8(made.stdout)
        .expect("UTF-8")
        .trim_end()
        .to_string();
}

/// What:
///  An index holding the branch's tree with `path` naming a blob of `content`,
///  written without the worktree being read or touched.
/// Why:
///   A control for the object-name condition needs a landed commit whose bytes for a path differ from the ones the
///  staging index hashed,
///  while the worktree file and its `lstat` stay exactly as they were when it was staged;
///  a rewrite of the file would move its times and make the `lstat` condition refuse the path as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitHoldingOtherBytes(repo, index, path, content) { readTree(index, 'HEAD'); const blob = hashObject(content); updateIndexCacheinfo(index, `100644,${blob},${path}`); return commitFrom(repo, index, 'replayed'); }
/// ```
fn commit_holding_other_bytes(
    repo: &Path,
    index: &Path,
    path: &str,
    content: &[u8],
) -> String {
    let variables: [(&str, std::ffi::OsString); 1] =
        [("GIT_INDEX_FILE", index.as_os_str().to_os_string())];
    if index.exists() {
        std::fs::remove_file(index).expect("the index is made again");
    }
    let read_tree: std::process::Output =
        git_with(repo, variables.as_slice(), &["read-tree", "HEAD"], None);
    assert!(
        read_tree.status.success(),
        "git read-tree: {}",
        String::from_utf8_lossy(&read_tree.stderr)
    );
    let hashed: std::process::Output =
        git_with(repo, &[], &["hash-object", "-w", "--stdin"], Some(content));
    assert!(
        hashed.status.success(),
        "git hash-object: {}",
        String::from_utf8_lossy(&hashed.stderr)
    );
    let blob: String = String::from_utf8(hashed.stdout)
        .expect("UTF-8")
        .trim_end()
        .to_string();
    let cacheinfo: String = format!("100644,{blob},{path}");
    let updated: std::process::Output = git_with(
        repo,
        variables.as_slice(),
        &["update-index", "--add", "--cacheinfo", cacheinfo.as_str()],
        None,
    );
    assert!(
        updated.status.success(),
        "git update-index: {}",
        String::from_utf8_lossy(&updated.stderr)
    );
    return commit_from(repo, index, "replayed");
}

/// What `git status --porcelain=v1` prints in `repo`.
fn status(repo: &Path) -> String {
    let output: std::process::Output = git_output(repo, &["status", "--porcelain=v1"]);
    assert!(
        output.status.success(),
        "git status: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("UTF-8");
}

/// What:
///  A scene whose landed commit holds the bytes a staging index of the worktree describes,
///  and the path of that index.
/// Why:
///   Every control here asks what a landing writes for a path the staging index can vouch for,
///  so the index is built after the worktree holds the landed bytes,
///  and the files are aged so the entries are older than the index file the landing writes.
///  The scene's own second commit holds exactly those bytes,
///  so the staging index's object names are the landed commit's
///  and the carry's first condition holds by construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stagedScene(name) { const s = scene(name, plan); write the new bytes; age them; stageInto(s.repo, staging, CHANGED); return [s, staging]; }
/// ```
fn staged_scene(name: &str) -> (Scene, PathBuf) {
    let edits: Vec<Edit<'_>> = vec![
        Edit::Put {
            path: "a",
            mode: "100644",
            content: b"a two\n",
        },
        Edit::Put {
            path: "d/x",
            mode: "100644",
            content: b"x two\n",
        },
    ];
    let built: Scene = scene(
        name,
        &Plan {
            files: FILES,
            edits: edits.as_slice(),
            ..Plan::default()
        },
    );
    for (path, content) in [("a", b"a two\n".as_slice()), ("d/x", b"x two\n".as_slice())] {
        std::fs::write(built.repo.join(path), content)
            .expect("the worktree holds the landed bytes");
        age(built.repo.join(path).as_path());
    }
    let staging: PathBuf = staging_index_path(built.repo.as_path());
    stage_into(built.repo.as_path(), staging.as_path(), CHANGED);
    return (built, staging);
}

/// What:
///  A landing of two paths whose staging index can vouch for both,
///  so each entry records that index's stat data and no file is read.
/// Why:
///   This is the whole change:
///  the entries the proof recorded,
///  reached with one `lstat` a path and one read of no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = contentRead(); landingResetCarrying(.., staging); expect(entryOf('a').stat).toEqual(statOfFile('a')); expect(contentRead()).toEqual(before);
/// ```
#[test]
fn a_path_the_staging_index_vouches_for_records_its_stat_data_without_a_read() {
    let (built, staging): (Scene, PathBuf) = staged_scene("index-reset-carried-happy");
    let names: Vec<Vec<u8>> = named(CHANGED);
    let reads_before: (u64, u64) = content_read();
    assert!(
        landing_reset_carrying(
            &git_context(),
            built.repo.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(staging.as_path()),
        ),
        "the reset is the plain case"
    );
    let reads_after: (u64, u64) = content_read();
    assert_eq!(
        entry_of(built.repo.as_path(), "a").stat,
        stat_of_file(built.repo.join("a").as_path()),
        "the carried entry records the stat data of the file the staging index hashed"
    );
    assert_eq!(
        entry_of(built.repo.as_path(), "d/x").stat,
        stat_of_file(built.repo.join("d/x").as_path()),
        "the nested path is carried too"
    );
    assert_eq!(
        reads_after.0, reads_before.0,
        "no file's content is read for a carried path"
    );
    assert_eq!(status(built.repo.as_path()), "", "nothing is hidden");
    finish(built);
}

/// How many files a control's many-path scene changes,
/// which is more than a landing writes before the count matters and small enough to build quickly.
const MANY: usize = 64;

/// What:
///  A scene whose second commit changes `MANY` files,
///  and the paths it changed.
/// Why:
///  The count of file content a landing reads is only worth reading over a change list long enough
///  that reading every one of them would show,
///  so the control says how many paths it landed.
///  The staging index is not made here:
///  a copy of the scene holds its own inodes and times,
///  so each arm stages the files beneath its own repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyScene(name) { const s = scene(name, plan of MANY files); write each; age each; return [s, changed]; }
/// ```
fn many_scene(name: &str) -> (Scene, Vec<String>) {
    let files: Vec<(String, Vec<u8>, bool)> = (0..MANY)
        .map(|number| {
            return (
                format!("many/f{number}.txt"),
                format!("one {number}\n").into_bytes(),
                false,
            );
        })
        .collect();
    let first: Vec<(&str, &[u8], bool)> = files
        .iter()
        .map(|(path, content, executable)| {
            return (path.as_str(), content.as_slice(), *executable);
        })
        .collect();
    let changed: Vec<(String, Vec<u8>)> = (0..MANY)
        .map(|number| {
            return (
                format!("many/f{number}.txt"),
                format!("two {number}\n").into_bytes(),
            );
        })
        .collect();
    let edits: Vec<Edit<'_>> = changed
        .iter()
        .map(|(path, content)| {
            return Edit::Put {
                path: path.as_str(),
                mode: "100644",
                content: content.as_slice(),
            };
        })
        .collect();
    let built: Scene = scene(
        name,
        &Plan {
            files: first.as_slice(),
            edits: edits.as_slice(),
            ..Plan::default()
        },
    );
    let mut staged: Vec<String> = Vec::new();
    for (path, content) in changed.iter() {
        std::fs::write(built.repo.join(path), content)
            .expect("the worktree holds the landed bytes");
        age(built.repo.join(path).as_path());
        staged.push(path.clone());
    }
    return (built, staged);
}

/// What:
///  The count of file content a landing reads inside its index lock:
///  one a path when no staging index is named,
///  which is the proof reading the file,
///  and none at all for the same paths when it is.
/// Why:
///   A count of zero is worth nothing unless the same count shows the read it spares.
///  Each arm lands over its own copy of one scene,
///  because a landing that finds the entry it would write already in the index writes nothing
///  and reads nothing,
///  and that zero would say nothing about carrying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = contentRead(); landingReset(copyA); expect(contentRead()[0] - proved[0]).toBe(2);
/// const carried = contentRead(); landingResetCarrying(copyB, stagingB); expect(contentRead()[0] - carried[0]).toBe(0);
/// ```
#[test]
fn a_landing_of_many_paths_reads_no_file_for_the_ones_the_staging_index_vouches_for() {
    let (built, changed): (Scene, Vec<String>) = many_scene("index-reset-carried-count");
    let copy: PathBuf = copy_of(&built);
    // The copy's own files are staged into its own index, so the record the landing reads describes the inodes and
    //  times of the files it is about to write.
    let borrowed: Vec<&str> = changed.iter().map(String::as_str).collect();
    let staging: PathBuf = staging_index_path(copy.as_path());
    stage_into(copy.as_path(), staging.as_path(), borrowed.as_slice());
    let names: Vec<Vec<u8>> = (0..MANY)
        .map(|number| {
            return format!("many/f{number}.txt").into_bytes();
        })
        .collect();
    let proved_before: (u64, u64) = content_read();
    assert!(
        landing_reset(
            &git_context(),
            built.repo.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice())
        ),
        "the reset is the plain case without a staging index"
    );
    let proved_after: (u64, u64) = content_read();
    assert_eq!(
        proved_after.0 - proved_before.0,
        MANY as u64,
        "the proof reads every path a landing writes when no staging index is named"
    );
    assert!(
        proved_after.1 > proved_before.1,
        "the proof read the files' bytes"
    );
    let carried_before: (u64, u64) = content_read();
    assert!(
        landing_reset_carrying(
            &git_context(),
            copy.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(staging.as_path()),
        ),
        "the reset is the plain case with the staging index"
    );
    let carried_after: (u64, u64) = content_read();
    assert_eq!(
        carried_after, carried_before,
        "the same landing over a copy in the same state reads no file and no byte"
    );
    assert_eq!(
        entry_of(copy.as_path(), "many/f0.txt").stat,
        stat_of_file(copy.join("many/f0.txt").as_path()),
        "and the entry it writes is the record of the file the staging index hashed"
    );
    finish(built);
}

/// How many files the figure's control commits,
/// which is an index of a size its changed paths can carry both sides of the figure over.
const FIGURE_FILES: usize = 480;

/// How many of them the figure's control changes,
/// so both sides of the figure exist below that count.
const FIGURE_CHANGED: usize = 8;

/// What:
///  A scene whose index holds `FIGURE_FILES` entries
///  and whose second commit changes `FIGURE_CHANGED` of them.
/// Why:
///   The figure is a share of the index's own entry count,
///  so a control that holds both of its sides needs an index larger than a handful of paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function figureScene(name) { const s = scene(name, plan of FIGURE_FILES files and FIGURE_CHANGED edits); return [s, changed]; }
/// ```
fn figure_scene(name: &str) -> (Scene, Vec<String>) {
    let files: Vec<(String, Vec<u8>, bool)> = (0..FIGURE_FILES)
        .map(|number| {
            return (format!("figure/f{number}.txt"), b"one\n".to_vec(), false);
        })
        .collect();
    let changed: Vec<String> = (0..FIGURE_CHANGED)
        .map(|number| {
            return format!("figure/f{number}.txt");
        })
        .collect();
    let file_refs: Vec<(&str, &[u8], bool)> = files
        .iter()
        .map(|(path, content, executable)| {
            return (path.as_str(), content.as_slice(), *executable);
        })
        .collect();
    let edited: Vec<&str> = changed.iter().map(String::as_str).collect();
    let edits: Vec<Edit<'_>> = edited
        .iter()
        .map(|path| {
            return Edit::Put {
                path,
                mode: "100644",
                content: b"two\n",
            };
        })
        .collect();
    let built: Scene = scene(
        name,
        &Plan {
            files: file_refs.as_slice(),
            edits: edits.as_slice(),
            ..Plan::default()
        },
    );
    for path in edited.iter() {
        std::fs::write(built.repo.join(path), b"two\n")
            .expect("the worktree holds the landed bytes");
        age(built.repo.join(path).as_path());
    }
    return (built, changed);
}

/// What:
///  Two landings over one index of the same size:
///  a change list one path short of the figure proves every path it writes,
///  and a change list at the figure carries them all without reading a file.
/// Why:
///   The staging index's whole read is paid once whatever the change list holds,
///  so the landing reads it only when the list is long enough for that read to pay for itself;
///  the figure is derived here from the same constant the landing uses,
///  so this control stays true if that constant moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const figure = Math.ceil(entries / INDEX_ENTRIES_PER_PROVEN_PATH);
/// landing(copyA, figure - 1); expect(contentRead()[0] - before).toBe(figure - 1);
/// landing(copyB, figure); expect(contentRead()[0] - before).toBe(0);
/// ```
///  Over this fixture's 480 entries the figure is four paths,
///  so the two landings are three paths and four.
#[test]
fn a_change_list_short_of_the_figure_proves_and_one_at_it_carries() {
    let (built, changed): (Scene, Vec<String>) = figure_scene("index-reset-carried-the-figure");
    let entries: usize = crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index(
        index_bytes(built.repo.as_path()).as_slice(),
        20,
    )
    .expect("an index this reader takes")
    .entries
    .len();
    let figure: usize = entries.div_ceil(INDEX_ENTRIES_PER_PROVEN_PATH);
    assert!(
        (2..=FIGURE_CHANGED).contains(&figure),
        "the fixture holds both sides of the figure, which is {figure} paths of {entries} entries"
    );
    let borrowed: Vec<&str> = changed.iter().map(String::as_str).collect();
    let proved: PathBuf = built.root.join("proved");
    let carried: PathBuf = built.root.join("carried");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(
        built.repo.as_path(),
        proved.as_path(),
        None,
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(
        built.repo.as_path(),
        carried.as_path(),
        None,
    );
    // Each copy's own files are staged into its own index, so every record describes the copy it is landed over.
    let proved_staging: PathBuf = staging_index_path(proved.as_path());
    let carried_staging: PathBuf = staging_index_path(carried.as_path());
    stage_into(
        proved.as_path(),
        proved_staging.as_path(),
        borrowed.as_slice(),
    );
    stage_into(
        carried.as_path(),
        carried_staging.as_path(),
        borrowed.as_slice(),
    );
    let short: Vec<Vec<u8>> = borrowed[..figure - 1]
        .iter()
        .map(|path| return path.as_bytes().to_vec())
        .collect();
    let at_the_figure: Vec<Vec<u8>> = borrowed[..figure]
        .iter()
        .map(|path| return path.as_bytes().to_vec())
        .collect();
    let short_before: (u64, u64) = content_read();
    assert!(
        landing_reset_carrying(
            &git_context(),
            proved.as_path(),
            built.new.as_str(),
            IndexPaths::Named(short.as_slice()),
            Some(proved_staging.as_path()),
        ),
        "the reset is the plain case with the staging index"
    );
    let short_after: (u64, u64) = content_read();
    assert_eq!(
        short_after.0 - short_before.0,
        (figure - 1) as u64,
        "a change list short of the figure proves every path it writes"
    );
    let at_before: (u64, u64) = content_read();
    assert!(
        landing_reset_carrying(
            &git_context(),
            carried.as_path(),
            built.new.as_str(),
            IndexPaths::Named(at_the_figure.as_slice()),
            Some(carried_staging.as_path()),
        ),
        "the reset is the plain case with the staging index"
    );
    let at_after: (u64, u64) = content_read();
    assert_eq!(
        at_after, at_before,
        "a change list at the figure reads no file and no byte"
    );
    assert_eq!(
        entry_of(carried.as_path(), "figure/f0.txt").stat,
        stat_of_file(carried.join("figure/f0.txt").as_path()),
        "the entry at the figure records the stat data the staging index took"
    );
    finish(built);
}

/// What:
///  A path whose file changed after it was staged keeps the proof's answer,
///  which is the zero value,
///  so the edit still reaches `git status`.
/// Why:
///   This is the condition that keeps a carried record from hiding a person's edit:
/// the file's `lstat` no longer equals the record the staging index took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('a', 'a TWO\n'); landingResetCarrying(.., staging); expect(entryOf('a').stat).toEqual(zeros); expect(status()).toBe(' M a\n');
/// ```
#[test]
fn a_path_edited_after_it_was_staged_records_no_carried_stat_data() {
    let (built, staging): (Scene, PathBuf) = staged_scene("index-reset-carried-edited");
    // The same size as what was staged, so only the times say the file moved.
    std::fs::write(built.repo.join("a"), b"a TWO\n").expect("the edit after the staging");
    let names: Vec<Vec<u8>> = named(CHANGED);
    assert!(
        landing_reset_carrying(
            &git_context(),
            built.repo.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(staging.as_path()),
        ),
        "the reset is the plain case"
    );
    assert_eq!(
        entry_of(built.repo.as_path(), "a").stat,
        StatData::default(),
        "a file whose lstat is not the staged record keeps the zero value"
    );
    assert_eq!(
        status(built.repo.as_path()),
        " M a\n",
        "the edit made after the staging is still the person's"
    );
    finish(built);
}

/// What:
///  A path whose landed object name is not the one the staging index recorded records no carried stat data,
///  so what the person staged but the landed commit does not hold still shows in `git status`.
/// Why:
///   The staged record describes the staging index's blob,
///  and writing it for a path the landed commit holds other bytes for would record stat data that describes a
///  content no reader hashed;
///  a replay over a moved branch produces exactly this,
///  and the worktree file is untouched,
///  so the `lstat` condition still holds and only this one can refuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = commitHoldingOtherBytes(repo, other, 'a', 'a merged\n'); updateRef('HEAD', landed); landingResetCarrying(.., staging); expect(entryOf('a').stat).toEqual(zeros); expect(status()).toBe(' M a\n');
/// ```
#[test]
fn a_path_whose_landed_object_differs_from_the_staged_one_records_no_carried_stat_data() {
    let (built, staging): (Scene, PathBuf) = staged_scene("index-reset-carried-replay");
    let other: PathBuf = built.repo.join(".git").join("landed.index");
    let elsewhere: String =
        commit_holding_other_bytes(built.repo.as_path(), other.as_path(), "a", b"a merged\n");
    git(
        built.repo.as_path(),
        &["update-ref", "HEAD", elsewhere.as_str()],
    );
    let names: Vec<Vec<u8>> = named(CHANGED);
    assert!(
        landing_reset_carrying(
            &git_context(),
            built.repo.as_path(),
            elsewhere.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(staging.as_path()),
        ),
        "the reset is the plain case"
    );
    assert_eq!(
        entry_of(built.repo.as_path(), "a").stat,
        StatData::default(),
        "a landed object the staging index did not hash keeps the zero value"
    );
    assert_eq!(
        entry_of(built.repo.as_path(), "d/x").stat,
        stat_of_file(built.repo.join("d/x").as_path()),
        "the other path's record is still the one the staging index took"
    );
    assert_eq!(
        status(built.repo.as_path()),
        " M a\n",
        "the path the landed commit holds other bytes for is still the person's"
    );
    finish(built);
}

/// What:
///  A staged record whose change time is a whole second carries nothing,
///  even when every other field equals the file's `lstat`.
/// Why:
///   On a file system that stores whole seconds a same-size rewrite whose modification time is put back inside that
///  second leaves every field equal,
///  so such a record cannot prove the file still holds the bytes the index hashed.
///  It is asked of the conditions directly,
///  because this host's file system carries nanoseconds
///  and cannot be made to report a whole second for a file it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(carriedStat({ ...facts, staged: { ...staged, ctimeNsec: 0 } })).toBeUndefined();
/// ```
#[test]
fn a_staged_record_whose_change_time_is_a_whole_second_carries_nothing() {
    let file: StatData = StatData {
        ctime_sec: 1_796_000_000,
        ctime_nsec: 155_898_517,
        mtime_sec: 1_795_999_000,
        mtime_nsec: 42,
        dev: 2_048,
        ino: 12_345,
        uid: 1_000,
        gid: 1_000,
        size: 6,
    };
    let whole_second: StatData = StatData {
        ctime_nsec: 0,
        ..file
    };
    let asked: Carried<'_> = Carried {
        staged_id: b"a name",
        landed_id: b"a name",
        staged_mode: 0o100_644,
        landed_mode: 0o100_644,
        staged: whole_second,
        file: whole_second,
        stamp: IndexStamp {
            seconds: 1_796_000_001,
            nanoseconds: 0,
        },
    };
    assert_eq!(
        carried_stat(&asked),
        None,
        "a whole-second change time cannot prove the bytes are one version"
    );
    // The same facts with nanoseconds carry, which shows the condition is the one that refused the record.
    let with_nanoseconds: Carried<'_> = Carried {
        staged: file,
        file,
        ..asked
    };
    assert_eq!(
        carried_stat(&with_nanoseconds),
        Some(file),
        "the same facts with nanoseconds carry the record"
    );
}

/// What:
///  A staged entry whose mode is not the mode the entry is written with carries nothing,
///  and the same facts with one mode carry.
/// Why:
///   The stat data an entry records holds no mode,
///  so the mode is the only field that says the file is still the kind of file the entry names:
///  a path staged as a plain file and made executable afterwards must keep the zero value,
///  or the wrapper's own staleness walk would read an entry that describes another mode as clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(carriedStat({ ...facts, stagedMode: 0o100644, landedMode: 0o100755 })).toBeUndefined();
/// ```
#[test]
fn a_staged_entry_whose_mode_is_not_the_entry_s_own_carries_nothing() {
    let file: StatData = StatData {
        ctime_sec: 1_796_000_000,
        ctime_nsec: 155_898_517,
        mtime_sec: 1_795_999_000,
        mtime_nsec: 42,
        dev: 2_048,
        ino: 12_345,
        uid: 1_000,
        gid: 1_000,
        size: 6,
    };
    let asked: Carried<'_> = Carried {
        staged_id: b"a name",
        landed_id: b"a name",
        staged_mode: 0o100_644,
        landed_mode: 0o100_755,
        staged: file,
        file,
        stamp: IndexStamp {
            seconds: 1_796_000_001,
            nanoseconds: 0,
        },
    };
    assert_eq!(
        carried_stat(&asked),
        None,
        "a mode the staged entry did not record keeps the zero value"
    );
    // The same facts with both modes equal carry, which shows the mode is the condition that refused it.
    let agreeing: Carried<'_> = Carried {
        staged_mode: 0o100_755,
        ..asked
    };
    assert_eq!(
        carried_stat(&agreeing),
        Some(file),
        "the same facts with one mode carry the record"
    );
}

/// What:
///  A staged record as new as the index file the entry is written into carries nothing,
///  which is Git's own rule for an entry it would hash from the worktree anyway.
/// Why:
///   The proof beside this one refuses a file that is not older than the index for the same reason,
///  and a landing that carried such a record would either hide a same-second write
///  or force the whole update to leave the index to Git.
///  It is asked of the conditions directly,
///  because the landing leaves such an index to Git's own `reset`
///  and never writes an entry to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(carriedStat({ ...facts, stamp: { seconds: staged.mtimeSec, nanoseconds: 0 } })).toBeUndefined();
/// ```
#[test]
fn a_staged_record_as_new_as_the_index_carries_nothing() {
    let file: StatData = StatData {
        ctime_sec: 1_796_000_000,
        ctime_nsec: 155_898_517,
        mtime_sec: 1_795_999_000,
        mtime_nsec: 42,
        dev: 2_048,
        ino: 12_345,
        uid: 1_000,
        gid: 1_000,
        size: 6,
    };
    let asked: Carried<'_> = Carried {
        staged_id: b"a name",
        landed_id: b"a name",
        staged_mode: 0o100_644,
        landed_mode: 0o100_644,
        staged: file,
        file,
        stamp: IndexStamp {
            seconds: file.mtime_sec,
            nanoseconds: 0,
        },
    };
    assert_eq!(
        carried_stat(&asked),
        None,
        "an entry as new as the index is racily clean and proves nothing"
    );
    // The same facts with an index file a second past the record carry, which shows the rule is the one that refused it.
    let older: Carried<'_> = Carried {
        stamp: IndexStamp {
            seconds: file.mtime_sec + 1,
            nanoseconds: 0,
        },
        ..asked
    };
    assert_eq!(
        carried_stat(&older),
        Some(file),
        "a record older than the index file is carried"
    );
}

/// What:
///  A request that names no staging index keeps the proof,
///  which reads the file and records its stat data:
///  the route of a release before this field,
///  and of the reconciliation's own index update.
/// Why:
///   Both write entries for paths no staging index describes,
///  and what they write must be exactly what the landing wrote before carrying existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landingReset(.., CHANGED); expect(entryOf('a').stat).toEqual(statOfFile('a')); expect(contentRead()[0] - before).toBe(2);
/// ```
#[test]
fn a_landing_that_names_no_staging_index_keeps_the_proof() {
    let (built, _staging): (Scene, PathBuf) = staged_scene("index-reset-carried-no-index");
    let names: Vec<Vec<u8>> = named(CHANGED);
    let before: (u64, u64) = content_read();
    assert!(
        landing_reset(
            &git_context(),
            built.repo.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice())
        ),
        "the reset is the plain case"
    );
    let after: (u64, u64) = content_read();
    assert_eq!(after.0 - before.0, 2, "the proof reads each path it writes");
    assert_eq!(
        entry_of(built.repo.as_path(), "a").stat,
        stat_of_file(built.repo.join("a").as_path()),
        "the proof records the stat data of the file it read"
    );
    finish(built);
}

/// What:
///  A landing whose staging index is gone keeps the proof:
///  the shape a restarted service meets once the client's tree was swept.
/// Why:
///   The record names a place and not a copy of it,
///  so a file that is no longer there is a landing with no staging index at all,
///  and every path keeps the proof rather than a record of another state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landingResetCarrying(.., missing); expect(entryOf('a').stat).toEqual(statOfFile('a')); expect(contentRead()[0] - before).toBe(2);
/// ```
#[test]
fn a_landing_whose_staging_index_is_gone_keeps_the_proof() {
    let (built, staging): (Scene, PathBuf) = staged_scene("index-reset-carried-gone");
    std::fs::remove_file(staging.as_path()).expect("the staging index is gone");
    let names: Vec<Vec<u8>> = named(CHANGED);
    let before: (u64, u64) = content_read();
    assert!(
        landing_reset_carrying(
            &git_context(),
            built.repo.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(staging.as_path()),
        ),
        "the reset is the plain case"
    );
    let after: (u64, u64) = content_read();
    assert_eq!(
        after.0 - before.0,
        2,
        "a staging index that is gone leaves every path to the proof"
    );
    assert_eq!(
        entry_of(built.repo.as_path(), "a").stat,
        stat_of_file(built.repo.join("a").as_path()),
        "the proof records the stat data of the file it read"
    );
    finish(built);
}

/// What:
///  The differential arm this round owes against the proof:
///  two copies of one state,
///  each with its own staging index of its own files,
///  one landing that carries and one that proves,
///  whose entries are the same in every field but the ones two copies' files cannot share.
/// Why:
///   A carried entry records the stat data the staging index took from the file it hashed,
///  and a proved entry records the stat data the proof read from the same file,
///  so the two must agree wherever the files agree;
///  two copies of one repository hold their own inodes and change times,
///  so the comparison blanks those nine fields and requires every other byte of the two installed indexes to be equal.
///  That is the same reading the controls that compare this update with `git reset --no-refresh` take,
///  with the proof standing where Git's own command stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carried = landingResetCarrying(copyA, stagingA); const proved = landingReset(copyB);
/// expect(withoutStat(carried)).toEqual(withoutStat(proved)); expect(carriedEntriesRecordStat).toBe(true);
/// ```
#[test]
fn a_carried_landing_is_the_proof_landing_in_every_field_but_the_stat_data() {
    let edits: Vec<Edit<'_>> = vec![
        Edit::Put {
            path: "a",
            mode: "100644",
            content: b"a two\n",
        },
        Edit::Put {
            path: "d/x",
            mode: "100644",
            content: b"x two\n",
        },
    ];
    let built: Scene = scene(
        "index-reset-carried-differential",
        &Plan {
            files: FILES,
            edits: edits.as_slice(),
            ..Plan::default()
        },
    );
    for (path, content) in [("a", b"a two\n".as_slice()), ("d/x", b"x two\n".as_slice())] {
        std::fs::write(built.repo.join(path), content)
            .expect("the worktree holds the landed bytes");
        age(built.repo.join(path).as_path());
    }
    let carrying: PathBuf = copy_of(&built);
    let proving: PathBuf = built.root.join("proving");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(
        built.repo.as_path(),
        proving.as_path(),
        None,
    );
    // Each copy stages its own files, so each staging index records the inodes of the files it describes.
    let carrying_staging: PathBuf = staging_index_path(carrying.as_path());
    stage_into(carrying.as_path(), carrying_staging.as_path(), CHANGED);
    let proving_staging: PathBuf = staging_index_path(proving.as_path());
    stage_into(proving.as_path(), proving_staging.as_path(), CHANGED);
    let names: Vec<Vec<u8>> = named(CHANGED);
    assert!(
        landing_reset_carrying(
            &git_context(),
            carrying.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice()),
            Some(carrying_staging.as_path()),
        ),
        "the carried arm is the plain case"
    );
    assert!(
        landing_reset(
            &git_context(),
            proving.as_path(),
            built.new.as_str(),
            IndexPaths::Named(names.as_slice())
        ),
        "the proving arm is the plain case"
    );
    assert_eq!(
        entry_of(carrying.as_path(), "a").stat,
        stat_of_file(carrying.join("a").as_path()),
        "the carried arm recorded the stat data of its own file"
    );
    assert_eq!(
        entry_of(proving.as_path(), "a").stat,
        stat_of_file(proving.join("a").as_path()),
        "the proving arm recorded the stat data of its own file"
    );
    assert_eq!(
        without_stat_data(index_bytes(carrying.as_path()).as_slice()),
        without_stat_data(index_bytes(proving.as_path()).as_slice()),
        "the two installed indexes differ in no field but the stat data\ncarried:\n{}\nproved:\n{}",
        listing(carrying.as_path()),
        listing(proving.as_path())
    );
    finish(built);
}

/// What:
///  `bytes` as the index holds it,
///  with the stat data of every entry set to zero.
/// Why:
///   Two copies of one state hold their own inodes and change times,
///  so a comparison of two landings over them keeps its value only for the fields those copies can share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutStat = (bytes) => { const index = parseFullIndex(bytes, 20); for (const entry of index.entries) entry.stat = zero; return index; };
/// ```
fn without_stat_data(bytes: &[u8]) -> crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex{
    let mut index: crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex =
        crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index(bytes, 20).expect("an index this reader takes");
    for entry in index.entries.iter_mut() {
        entry.stat = StatData::default();
    }
    return index;
}
