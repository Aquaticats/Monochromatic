//! Controls for staged additions in explicit-path commits:
//! which entries are carried,
//! what the private index then holds,
//! how pathspec files read,
//! and what the ignored-path refusal says.

use super::*;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::initialize_commit_index;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::{
    list_changed_index_paths,
    write_private_tree,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_named_ignored_files::{
    NAMED_IGNORED_CODE,
    NAMED_IGNORED_CORE_ID,
    named_ignored_files,
    named_ignored_message,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_failure::SelectionStagingFailure;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::path::{
    Path,
    PathBuf,
};

/// A repository whose `*.js` files are ignored,
/// with `lib/_a.js` and `lib/_b.js` and `other.js` force-staged as additions,
/// as in issue #1807,
/// and the private indexes beside the real index.
fn scenario(name: &str) -> (PathBuf, PathBuf, CaptureIndexes, String) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), "*.js\n").expect("ignore file");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", ".gitignore", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::create_dir(repo.join("lib")).expect("lib");
    std::fs::write(repo.join("lib").join("_a.js"), "a1\n").expect("_a");
    std::fs::write(repo.join("lib").join("_b.js"), "b1\n").expect("_b");
    std::fs::write(repo.join("other.js"), "o1\n").expect("other");
    git(
        repo.as_path(),
        &["add", "--force", "lib/_a.js", "lib/_b.js", "other.js"],
    );
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return (root, repo, indexes, base);
}

/// Initializes the private index of an explicit-path commit and lists what it changes against the base.
fn selected(
    repo: &Path,
    indexes: &CaptureIndexes,
    base: &str,
    pathspecs: &[&str],
    file: Option<(&Path, bool)>,
) -> Result<Vec<String>, SelectionStagingFailure> {
    let specs: Vec<OsString> = pathspecs.iter().map(OsString::from).collect();
    let choice: IndexSelection = IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: specs.as_slice(),
        pathspec_file: file.map(|(path, _)| {
            return path;
        }),
        pathspec_file_nul: file.is_some_and(|(_, nul)| {
            return nul;
        }),
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base,
    };
    initialize_commit_index(
        &git_context(),
        repo,
        repo,
        repo.join(".git").join("index").as_path(),
        indexes,
        &choice,
    )?;
    return Ok(list_changed_index_paths(
        &git_context(),
        repo,
        indexes.commit_index.as_path(),
        base,
        indexes.object_directory.as_path(),
    )
    .expect("changed")
    .iter()
    .map(|path| {
        return String::from_utf8_lossy(path).into_owned();
    })
    .collect());
}

/// The text of a pathspec list as the reader returns it.
fn read(
    bytes: &[u8],
    nul: bool,
) -> Option<Vec<String>> {
    return pathspecs_of_file(bytes, nul).map(|list| {
        return list
            .iter()
            .map(|item| {
                return item.to_string_lossy().into_owned();
            })
            .collect();
    });
}

/// A directory pathspec carries the staged additions below it and leaves staged additions outside it.
#[test]
fn a_directory_pathspec_carries_the_staged_additions_below_it() {
    let (root, repo, indexes, base) = scenario("staged-additions-directory");
    assert_eq!(
        selected(&repo, &indexes, &base, &["lib"], None).expect("selects"),
        vec!["lib/_a.js", "lib/_b.js"]
    );
    remove(root.as_path());
}

/// File pathspecs that an ignore rule matches commit when the real index stages them.
#[test]
fn file_pathspecs_commit_staged_additions_that_an_ignore_rule_matches() {
    let (root, repo, indexes, base) = scenario("staged-additions-files");
    assert_eq!(
        selected(&repo, &indexes, &base, &["lib/_a.js", "lib/_b.js"], None).expect("selects"),
        vec!["lib/_a.js", "lib/_b.js"]
    );
    remove(root.as_path());
}

/// A selection of one staged addition leaves the others out of the commit.
#[test]
fn a_staged_addition_outside_the_selection_stays_out() {
    let (root, repo, indexes, base) = scenario("staged-additions-outside");
    assert_eq!(
        selected(&repo, &indexes, &base, &["lib/_a.js"], None).expect("selects"),
        vec!["lib/_a.js"]
    );
    remove(root.as_path());
}

/// The worktree content wins over the staged content,
/// as native `git commit -- <path>` does.
#[test]
fn the_worktree_content_wins_over_the_staged_content() {
    let (root, repo, indexes, base) = scenario("staged-additions-worktree");
    std::fs::write(repo.join("lib").join("_a.js"), "a2\n").expect("edit");
    selected(&repo, &indexes, &base, &["lib/_a.js"], None).expect("selects");
    let tree: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", format!("{tree}:lib/_a.js").as_str()]
        ),
        "a2"
    );
    remove(root.as_path());
}

/// A path staged and then deleted from the worktree leaves the commit empty,
/// as it does for a tracked path.
#[test]
fn a_staged_addition_removed_from_the_worktree_commits_nothing() {
    let (root, repo, indexes, base) = scenario("staged-additions-removed");
    std::fs::remove_file(repo.join("lib").join("_a.js")).expect("remove");
    assert_eq!(
        selected(&repo, &indexes, &base, &["lib/_a.js"], None).expect("selects"),
        Vec::<String>::new()
    );
    remove(root.as_path());
}

/// The private tree equals the tree native Git commits for the same selection.
#[test]
fn the_private_tree_equals_the_tree_native_git_commits() {
    let (root, repo, indexes, base) = scenario("staged-additions-oracle-private");
    selected(&repo, &indexes, &base, &["lib"], None).expect("selects");
    let ours: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    let (native_root, native, _, _) = scenario("staged-additions-oracle-native");
    git(
        native.as_path(),
        &["commit", "--quiet", "--message=native", "--", "lib"],
    );
    assert_eq!(
        ours,
        git_text(native.as_path(), &["rev-parse", "HEAD^{tree}"])
    );
    remove(root.as_path());
    remove(native_root.as_path());
}

/// A pathspec file selects staged additions,
/// newline separated,
/// NUL separated and quoted.
#[test]
fn pathspec_files_select_staged_additions() {
    let (root, repo, indexes, base) = scenario("staged-additions-file-list");
    let list: PathBuf = root.join("list");
    std::fs::write(&list, "lib\n").expect("list");
    assert_eq!(
        selected(&repo, &indexes, &base, &[], Some((list.as_path(), false))).expect("newline"),
        vec!["lib/_a.js", "lib/_b.js"]
    );
    std::fs::write(&list, b"lib/_b.js\0").expect("list");
    assert_eq!(
        selected(&repo, &indexes, &base, &[], Some((list.as_path(), true))).expect("nul"),
        vec!["lib/_b.js"]
    );
    std::fs::write(&list, "\"lib/\\137a.js\"\n").expect("list");
    assert_eq!(
        selected(&repo, &indexes, &base, &[], Some((list.as_path(), false))).expect("quoted"),
        vec!["lib/_a.js"]
    );
    remove(root.as_path());
}

/// A path that is ignored and not staged is still refused,
/// and the message names the way forward.
#[test]
fn an_ignored_path_that_is_not_staged_is_refused_with_the_remedy() {
    let (root, repo, indexes, base) = scenario("staged-additions-refusal");
    std::fs::write(repo.join("lib").join("_c.js"), "c1\n").expect("_c");
    let stop: SelectionStagingFailure = selected(&repo, &indexes, &base, &["lib/_c.js"], None)
        .expect_err("an unstaged ignored path is refused");
    let SelectionStagingFailure::Git(failure) = stop else {
        panic!("the ignored refusal is Git's failure: {stop:?}");
    };
    assert!(
        failure
            .0
            .contains("ignored by one of your .gitignore files"),
        "{failure}"
    );
    assert!(failure.0.contains("git add --force -- <path>"), "{failure}");
    remove(root.as_path());
}

/// Another failure keeps its message unchanged.
#[test]
fn another_failure_keeps_its_message() {
    let other: GitFailure = GitFailure(String::from("git add failed: fatal: bad"));
    assert_eq!(explain_ignored_refusal(other.clone()), other);
}

/// The raw record reader takes a record and rejects a malformed one.
#[test]
fn raw_records_are_read_and_malformed_ones_are_rejected() {
    let oid: String = "1".repeat(40);
    let record: String = format!(":000000 100644 {} {oid} A\0lib/_a.js\0", "0".repeat(40));
    assert_eq!(
        parse_raw_additions(record.as_bytes()).expect("reads"),
        vec![StagedAddition {
            mode: String::from("100644"),
            oid,
            path: b"lib/_a.js".to_vec()
        }]
    );
    assert!(parse_raw_additions(b":000000 100644 0 1 A\0").is_err());
    assert!(parse_raw_additions(b":000000 100644 0 1 M\0path\0").is_err());
    assert!(parse_raw_additions(b"").expect("empty").is_empty());
}

/// No pathspec reads nothing,
/// so an empty selection never starts Git.
#[test]
fn no_pathspec_reads_no_additions() {
    let (root, repo, _, base) = scenario("staged-additions-none");
    let none: Vec<StagedAddition> = staged_additions_selected(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        base.as_str(),
        &[],
    )
    .expect("reads");
    assert!(none.is_empty());
    remove(root.as_path());
}

/// Pathspec files read as Git reads them,
/// and anything unreadable is declined.
#[test]
fn pathspec_files_read_as_git_reads_them() {
    assert_eq!(
        read(b"a\nb\n", false),
        Some(vec![String::from("a"), String::from("b")])
    );
    assert_eq!(
        read(b"a\r\nb", false),
        Some(vec![String::from("a"), String::from("b")])
    );
    assert_eq!(
        read(b"a\0b\0", true),
        Some(vec![String::from("a"), String::from("b")])
    );
    assert_eq!(read(b"a\nb\n", true), Some(vec![String::from("a\nb\n")]));
    assert_eq!(
        read(b"\"q\\\"x\"\n", false),
        Some(vec![String::from("q\"x")])
    );
    assert_eq!(read(b"\"\"x\n", true), Some(vec![String::from("\"\"x\n")]));
    assert_eq!(read(b"a\n\nb\n", false), None);
    assert_eq!(read(b"a\0\0b\0", true), None);
    assert_eq!(read(b"\"open\n", false), None);
    assert_eq!(read(b"\"x\"y\"\n", false), None);
    assert_eq!(read(b"", false), Some(Vec::new()));
}

/// Every escape Git writes decodes to its byte,
/// and a malformed escape is declined.
#[test]
fn quoted_elements_decode_every_escape() {
    assert_eq!(
        unquote_c_style(b"\"\\a\\b\\f\\n\\r\\t\\v\\\\\\\"\""),
        Some(vec![7, 8, 12, b'\n', b'\r', b'\t', 11, b'\\', b'"'])
    );
    assert_eq!(unquote_c_style(b"\"\\303\\251\""), Some(vec![0xC3, 0xA9]));
    assert_eq!(unquote_c_style(b"\"\\400\""), None);
    assert_eq!(unquote_c_style(b"\"\\08x\""), None);
    assert_eq!(unquote_c_style(b"\"\\0\""), None);
    assert_eq!(unquote_c_style(b"\"\\q\""), None);
    assert_eq!(unquote_c_style(b"\"tail\\"), None);
    assert_eq!(unquote_c_style(b"plain"), None);
}

/// A selection longer than one `update-index` start carries its additions whole,
/// so the carry is no longer one start per 200 entries.
#[test]
fn a_long_selection_is_carried_whole() {
    let (root, repo, indexes, base) = scenario("staged-additions-chunks");
    // More entries than one `update-index` start takes, so a carry that still split itself would show here.
    let count: usize = ENTRIES_PER_START + 5;
    std::fs::create_dir(repo.join("many")).expect("many");
    for number in 0..count {
        std::fs::write(
            repo.join("many").join(format!("f{number}.js")),
            format!("{number}\n"),
        )
        .expect("file");
    }
    git(repo.as_path(), &["add", "--force", "many"]);
    assert_eq!(
        selected(&repo, &indexes, &base, &["many"], None)
            .expect("selects")
            .len(),
        count
    );
    remove(root.as_path());
}

//region What the carry hashes, what it records, and what it still refuses

/// The lines one counter file holds,
/// each of which one clean-filter run appended.
/// `usize` counts them because the count of lines is a count in memory,
/// never a byte length (`u64` and `u32` are its siblings).
fn counted_lines(counter: &Path) -> usize {
    let text: String = std::fs::read_to_string(counter).expect("the clean filter's counter");
    return text.lines().count();
}

/// What real Git prints for one reading of one index file,
/// asked with `GIT_INDEX_FILE` naming that file.
/// `String` owns the bytes because every caller compares text,
/// and `&str` would borrow a buffer that is dropped here.
fn index_text(
    repo: &Path,
    index: &Path,
    arguments: &[&str],
) -> String {
    // The query's words, as the operating system text a start takes.
    let words: Vec<OsString> = arguments
        .iter()
        .map(|word| {
            return OsString::from(*word);
        })
        .collect();
    // The two configuration variables a fixture Git needs, and the index file this reading is of.
    let environment: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_INDEX_FILE"),
            index.as_os_str().to_os_string(),
        ),
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
    ];
    // The bounded wait the fixture's own bound ends, so no reading of an index holds a test open.
    let answer = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within(
        Path::new(REAL_GIT),
        Some(repo),
        environment.as_slice(),
        words.as_slice(),
        None,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND,
    );
    assert_eq!(
        answer.ending,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding::Itself,
        "the Git reading {arguments:?} did not answer within its bound"
    );
    assert!(
        answer.output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(answer.output.stderr.as_slice())
    );
    return String::from_utf8(answer.output.stdout).expect("UTF-8 Git output");
}

/// One counted-cleaning repository:
/// where its fixture is,
/// where its repository is,
/// the private indexes beside its real index,
/// the base revision its commit starts from,
/// the counter its clean filter appends to,
/// and the paths the fixture stages as additions.
/// A record rather than a tuple because six values read by name are what a failing assertion needs.
struct Counted {
    /// The fixture's own folder,
    /// removed by the control that made it.
    root: PathBuf,
    /// The repository the commit prepares in.
    repo: PathBuf,
    /// The captured and private indexes,
    /// and the object store the private Git writes to.
    indexes: CaptureIndexes,
    /// The commit the explicit-path commit starts from.
    base: String,
    /// The file every clean-filter run appends one line to.
    counter: PathBuf,
    /// The repository-relative paths staged as additions before the commit.
    added: Vec<String>,
}

/// A repository whose added `*.txt` files are each cleaned through a filter,
/// which appends one line to a counter per file it cleans,
/// the line being the first line of the content it cleaned,
/// with those files staged and a recorded index of them.
/// Why a clean filter counts hashing:
/// Git runs a clean filter only for content it reads,
/// so a line in the counter is one file Git hashed,
/// and the line names
/// which bytes that path had when it was hashed.
fn counted_repository(name: &str) -> Counted {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let counter: PathBuf = root.join("cleaned-lines");
    std::fs::write(counter.as_path(), b"").expect("the counter starts empty");
    // The filter copies its input here, takes that copy's first line into the counter and passes the bytes on, so one
    // cleaning is one line and the line names the bytes it stood for.
    let seen: PathBuf = root.join("cleaned-content");
    // `*.txt filter=counted` is what makes Git clean every text file through the filter below.
    std::fs::write(repo.join(".gitattributes"), "*.txt filter=counted\n").expect("attributes");
    std::fs::create_dir(repo.join("lib")).expect("lib");
    // The base file's name ends in `.md`, so the filter above never cleans it: an entry as new as this fixture's own
    // index is racy, and Git hashes a racy file whatever it records.
    std::fs::write(repo.join("lib").join("keep.md"), "kept\n").expect("keep");
    git(repo.as_path(), &["add", ".gitattributes", "lib/keep.md"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    // The filter appends the first line of the content it was handed and then passes that content through unchanged, so
    // the cleaned content is the file's own and the object names the two indexes hold agree.
    git(
        repo.as_path(),
        &[
            "config",
            "filter.counted.clean",
            format!(
                "cat > '{seen}'; sed -n 1p '{seen}' >> '{counter}'; cat '{seen}'",
                seen = seen.to_string_lossy(),
                counter = counter.to_string_lossy()
            )
            .as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["config", "filter.counted.required", "true"],
    );
    let added: Vec<String> = [
        "lib/a1.txt",
        "lib/a2.txt",
        "notes/a3.txt",
        "notes/a4.txt",
        "top.txt",
    ]
    .iter()
    .map(|path| return String::from(*path))
    .collect();
    std::fs::create_dir(repo.join("notes")).expect("notes");
    for path in &added {
        std::fs::write(repo.join(path), format!("{path} before the commit\n"))
            .expect("an added file");
    }
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    // The indexes name files inside the repository, so they are made before the record takes the repository's own path.
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return Counted {
        root,
        repo,
        indexes,
        base,
        counter,
        added,
    };
}

/// Move one file's modification and access times `seconds` into the past.
/// Why:
/// Git calls an entry racy when its record is as new as the index file,
/// and a racy entry is hashed whatever it records,
/// so a fixture that wants a recorded entry trusted gives its files an age.
fn aged(
    repo: &Path,
    path: &str,
    seconds: u64,
) {
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(repo.join(path))
        .expect("the file whose times move");
    let when: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
    file.set_times(
        std::fs::FileTimes::new()
            .set_accessed(when)
            .set_modified(when),
    )
    .expect("times in the past");
}

/// The paths of one index file as Git's own settled listing,
/// each line its mode,
/// object name,
/// stage and path.
fn staged_listing(
    repo: &Path,
    index: &Path,
) -> String {
    return index_text(repo, index, &["ls-files", "--stage"]);
}

/// The stat rows of `git ls-files --debug`:
/// the change and modification times,
/// the device and inode,
/// the owner and group,
/// and the size,
/// without the path and the flags line.
/// Why:
/// two index files record a path's own stat data in these rows and nowhere else.
fn stat_rows(listing: &str) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for line in listing.lines() {
        let row: &str = line.trim();
        if row.starts_with("ctime:")
            || row.starts_with("mtime:")
            || row.starts_with("dev:")
            || row.starts_with("uid:")
            || row.starts_with("size:")
        {
            rows.push(String::from(row));
        }
    }
    return rows;
}

/// Git hashes one carried addition whose bytes changed after it was staged,
/// and none whose bytes did not.
/// Why:
/// the carried entry records what the real index hashed,
/// so the staging finds every unchanged file current.
#[test]
fn a_clean_filter_counts_only_the_paths_changed_since_they_were_staged() {
    let counted: Counted = counted_repository("staged-additions-cleaned-count");
    for path in &counted.added {
        aged(counted.repo.as_path(), path.as_str(), 60);
    }
    let mut add: Vec<String> = vec![String::from("add"), String::from("--")];
    add.extend(counted.added.iter().cloned());
    git(counted.repo.as_path(), add.as_slice());
    // The staging above hashed every file once, and only what the commit hashes from here is this control's subject.
    std::fs::write(counted.counter.as_path(), b"").expect("the counter starts over");
    // The bytes of one file change after the real index hashed them, so its record no longer describes it.
    let rewritten: Vec<&str> = vec!["notes/a3.txt"];
    for path in &rewritten {
        std::fs::write(
            counted.repo.join(path),
            "these bytes were written after the staging\n",
        )
        .expect("a file changed after it was staged");
    }
    let names: Vec<&str> = counted.added.iter().map(String::as_str).collect();
    selected(
        counted.repo.as_path(),
        &counted.indexes,
        counted.base.as_str(),
        names.as_slice(),
        None,
    )
    .expect("the selection stages");
    assert_eq!(
        counted_lines(counted.counter.as_path()),
        rewritten.len(),
        "the clean filter must run once for each file whose bytes changed since it was staged, not once per carried \
path ({}), and it ran over these bytes: {}",
        counted.added.len(),
        std::fs::read_to_string(counted.counter.as_path()).unwrap_or_default()
    );
    remove(counted.root.as_path());
}

/// A carried entry records the stat data the real index recorded for it,
/// so the file it describes is found current.
#[test]
fn a_carried_entry_records_the_stat_data_the_real_index_recorded() {
    let counted: Counted = counted_repository("staged-additions-recorded-stat");
    for path in &counted.added {
        aged(counted.repo.as_path(), path.as_str(), 60);
    }
    let mut add: Vec<String> = vec![String::from("add"), String::from("--")];
    add.extend(counted.added.iter().cloned());
    git(counted.repo.as_path(), add.as_slice());
    let names: Vec<&str> = counted.added.iter().map(String::as_str).collect();
    selected(
        counted.repo.as_path(),
        &counted.indexes,
        counted.base.as_str(),
        names.as_slice(),
        None,
    )
    .expect("the selection stages");
    let real: PathBuf = counted.repo.join(".git").join("index");
    let private: String = index_text(
        counted.repo.as_path(),
        counted.indexes.commit_index.as_path(),
        &["ls-files", "--debug"],
    );
    let recorded: String = index_text(
        counted.repo.as_path(),
        real.as_path(),
        &["ls-files", "--debug"],
    );
    assert_eq!(
        stat_rows(private.as_str()),
        stat_rows(recorded.as_str()),
        "the private index must record the stat data the real index recorded"
    );
    remove(counted.root.as_path());
}

/// The carried entries and the tree the private index writes are the ones the real index holds,
/// so recording stat data changes nothing a commit lands.
#[test]
fn the_carried_entries_and_the_landed_tree_are_the_ones_the_real_index_holds() {
    let counted: Counted = counted_repository("staged-additions-entries-unchanged");
    for path in &counted.added {
        aged(counted.repo.as_path(), path.as_str(), 60);
    }
    let mut add: Vec<String> = vec![String::from("add"), String::from("--")];
    add.extend(counted.added.iter().cloned());
    git(counted.repo.as_path(), add.as_slice());
    let names: Vec<&str> = counted.added.iter().map(String::as_str).collect();
    selected(
        counted.repo.as_path(),
        &counted.indexes,
        counted.base.as_str(),
        names.as_slice(),
        None,
    )
    .expect("the selection stages");
    let real: PathBuf = counted.repo.join(".git").join("index");
    assert_eq!(
        staged_listing(
            counted.repo.as_path(),
            counted.indexes.commit_index.as_path()
        ),
        staged_listing(counted.repo.as_path(), real.as_path()),
        "the private index must hold the entries the real index holds"
    );
    let ours: String = write_private_tree(
        &git_context(),
        counted.repo.as_path(),
        counted.indexes.commit_index.as_path(),
        counted.indexes.object_directory.as_path(),
    )
    .expect("the private tree");
    assert_eq!(
        ours,
        index_text(counted.repo.as_path(), real.as_path(), &["write-tree"]).trim(),
        "the private index must write the tree the real index writes"
    );
    remove(counted.root.as_path());
}

/// An addition staged under an ignore rule commits,
/// and a named ignored file that no index entry holds is the refusal's input,
/// with its code and both ways forward.
#[test]
fn an_ignored_addition_commits_and_an_unstaged_one_is_refused_with_its_code() {
    let (root, repo, indexes, base) = scenario("staged-additions-ignored-both-ways");
    let staged: Vec<OsString> = vec![OsString::from("lib/_a.js")];
    let choice: IndexSelection = IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: staged.as_slice(),
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base.as_str(),
    };
    // The staged addition is what native Git tracks, so the commit takes the worktree's bytes of it.
    selected(&repo, &indexes, &base, &["lib/_a.js"], None).expect("the addition stages");
    let object: String = git_text(repo.as_path(), &["hash-object", "--", "lib/_a.js"]);
    assert!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path()).contains(object.as_str()),
        "the private index must hold the worktree bytes of a staged addition"
    );
    // A file no index entry holds that an ignore rule matches is the refusal's own input, decided before any `git add`.
    std::fs::write(repo.join("lib").join("_c.js"), "c1\n").expect("_c");
    let untracked: Vec<OsString> = vec![OsString::from("lib/_c.js")];
    let named: IndexSelection = IndexSelection {
        pathspecs: untracked.as_slice(),
        ..choice
    };
    let refused: Vec<Vec<u8>> = named_ignored_files(
        &git_context(),
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &named,
    )
    .expect("the ignore question is answered");
    assert_eq!(refused, vec![b"lib/_c.js".to_vec()]);
    assert_eq!(
        format!("{NAMED_IGNORED_CORE_ID}/{NAMED_IGNORED_CODE}"),
        "explicit-path-commit/named-path-ignored"
    );
    let message: String = named_ignored_message(refused.as_slice());
    assert!(
        message.contains("leave the ignored file out of the commit's paths"),
        "{message}"
    );
    assert!(message.contains("git add --force -- <path>"), "{message}");
    remove(root.as_path());
}

/// A repository with one committed file,
/// which a mark is put on,
/// and the private indexes beside the real index.
fn marked_repository(name: &str) -> (PathBuf, PathBuf, CaptureIndexes, String) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return (root, repo, indexes, base);
}

/// The worktree's own object name of one file,
/// which an index entry must record when the file's bytes were staged.
fn worktree_object(
    repo: &Path,
    path: &str,
) -> String {
    return git_text(repo, &["hash-object", "--", path]);
}

/// An intent-to-add entry leaves the private index holding the worktree's bytes of the path it marks.
/// Why:
/// the mark carries no stat data and a reset alone would keep it,
/// so the copy clears it before the reset writes the base's own entry there.
#[test]
fn an_intent_to_add_entry_still_stages_the_named_file_from_the_worktree() {
    let (root, repo, indexes, base) = marked_repository("staged-additions-marked-intent-to-add");
    std::fs::write(repo.join("extra.txt"), "extra\n").expect("extra");
    git(repo.as_path(), &["add", "--intent-to-add", "extra.txt"]);
    selected(&repo, &indexes, &base, &["extra.txt"], None).expect("the addition stages");
    assert!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path())
            .contains(worktree_object(repo.as_path(), "extra.txt").as_str()),
        "an intent-to-add entry must not keep the empty object it records"
    );
    remove(root.as_path());
}

/// An assume-unchanged entry leaves the private index staging the worktree's bytes of the path it marks,
/// because the private index is built from the base alone.
#[test]
fn an_assume_unchanged_entry_still_stages_the_named_file_from_the_worktree() {
    let (root, repo, indexes, base) = marked_repository("staged-additions-marked-assume-unchanged");
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "a.txt"],
    );
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    selected(&repo, &indexes, &base, &["a.txt"], None).expect("the path stages");
    assert!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path())
            .contains(worktree_object(repo.as_path(), "a.txt").as_str()),
        "an assume-unchanged entry must not keep the worktree's bytes out of the commit"
    );
    remove(root.as_path());
}

/// A skip-worktree entry leaves the private index staging the worktree's bytes of the path it marks,
/// because the private index is built from the base alone.
#[test]
fn a_skip_worktree_entry_still_stages_the_named_file_from_the_worktree() {
    let (root, repo, indexes, base) = marked_repository("staged-additions-marked-skip-worktree");
    git(
        repo.as_path(),
        &["update-index", "--skip-worktree", "a.txt"],
    );
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    selected(&repo, &indexes, &base, &["a.txt"], None).expect("the path stages");
    assert!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path())
            .contains(worktree_object(repo.as_path(), "a.txt").as_str()),
        "a skip-worktree entry must not keep the worktree's bytes out of the commit"
    );
    remove(root.as_path());
}

/// A carried addition whose name holds a glob character stages under the caller's own literal pathspec mode.
/// Why:
/// the staging start carries the caller's pathspec words,
/// and literal mode is the one that reads `*` as itself.
#[test]
fn a_carried_addition_whose_name_holds_a_glob_character_stages_under_literal_pathspecs() {
    let (root, repo, indexes, base) = scenario("staged-additions-literal-mode");
    std::fs::write(repo.join("star*.js"), "s1\n").expect("star");
    git(repo.as_path(), &["add", "--force", "star*.js"]);
    // The overlay reaches every Git child of this preparation, which is how a test names a pathspec mode.
    let mut context: GitContext = git_context();
    context
        .overlay
        .push((OsString::from("GIT_LITERAL_PATHSPECS"), OsString::from("1")));
    let specs: Vec<OsString> = vec![OsString::from("star*.js")];
    let choice: IndexSelection = IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: specs.as_slice(),
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base.as_str(),
    };
    initialize_commit_index(
        &context,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        &choice,
    )
    .expect("the literal path stages");
    assert!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path())
            .contains(worktree_object(repo.as_path(), "star*.js").as_str()),
        "a name holding a glob character must stage as that name"
    );
    remove(root.as_path());
}

/// A split index's staged addition is still carried through Git's own listing,
/// and the tree it writes is the real index's own.
/// Why:
/// the in-process reader declines a split index,
/// because its own file holds only the entries added since the split.
#[test]
fn a_split_index_carries_its_staged_addition_and_writes_the_same_tree() {
    let (root, repo, indexes, base) = marked_repository("staged-additions-split-index");
    std::fs::write(repo.join("extra.txt"), "extra\n").expect("extra");
    git(repo.as_path(), &["add", "--", "extra.txt"]);
    git(repo.as_path(), &["update-index", "--split-index"]);
    assert_eq!(
        selected(&repo, &indexes, &base, &["extra.txt"], None).expect("the addition stages"),
        vec![String::from("extra.txt")]
    );
    let real: PathBuf = repo.join(".git").join("index");
    assert_eq!(
        staged_listing(repo.as_path(), indexes.commit_index.as_path()),
        staged_listing(repo.as_path(), real.as_path()),
        "the private index must hold the entries the real index holds"
    );
    let ours: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("the private tree");
    assert_eq!(
        ours,
        index_text(repo.as_path(), real.as_path(), &["write-tree"]).trim(),
        "the private index must write the tree the real index writes"
    );
    remove(root.as_path());
}

//endregion
