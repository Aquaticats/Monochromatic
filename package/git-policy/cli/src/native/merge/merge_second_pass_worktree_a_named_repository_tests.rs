//! What:
//!  Controls for the layout a person's merge names its repository with:
//! the pass reads the conflicts from the repository Git located,
//!  whether the command line names it with `--git-dir` and `--work-tree`,
//! with a configuration option,
//!  or with `GIT_DIR` and `GIT_WORK_TREE` in the environment,
//! and the one way of naming it leaves the pass off,
//!  which the person is told.
//! Why:
//!   A person's merge gets the word-level second pass (`doc/planning/cli-git-merge-auto-resolution.md`),
//! and the wrapper's records name no layout it stops at.
//!  The walk-up layout reader declines every global option but `-C`,
//! so the pass was off for these command lines without a word,
//!  and a start at the top of the work tree finds no Git directory beside that tree unless the repository is named.
//!  Each control runs the person's own command line through real Git and then the wrapper's own two steps,
//!  `watch_before` and `resolve_after`,
//!  in a disposable repository of the fixture's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = watchBefore(forward); const code = await runLine(directory, forward.arguments, environment);
//! const resolution = resolveAfter(watch, forward, code, stderr, finishes);
//! expect(wordMergeLines(stderr)).toHaveLength(1);
//! ```

use super::*;
use crate::forwarded_command::{
    ResolvedCommand,
    Route,
};
use crate::merge_second_pass::tests::{
    ADJACENT,
    a_word_conflict_between_main_and_topic,
    corpus,
    tracked,
};
/// The bound and the answer of one real-Git query this file makes.
use crate::test_support::{
    FIXTURE_GIT_BOUND,
    QueryAnswer,
    REAL_GIT,
    fixture,
    git,
    isolated_overlay,
    real_git_within,
    remove,
};
use crate::worktree_identity::{
    WorktreeIdentity,
    resolve_worktree_identity,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The words of the merge the person types,
/// with an option the finish does not read so the operation stays stopped and the pass's own lines are the subject.
const MERGE_WORDS: &[&str] = &["merge", "--no-edit", "--no-comm", "topic"];

/// What:
///  What the line of one merged part opens with,
///  which the sentence for a command with an index of its own does not.
/// Why:
///   The part line is the pass's own report and the sentence is the wrapper's,
///  and both say "word-level merge",
///  so a control of one must not match the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partLineMark = () => `word-level merge: md1b.md: part 1 of`;
/// ```
fn part_line_mark() -> String {
    return format!("word-level merge: {}: part 1 of", tracked(ADJACENT));
}

/// What the line that says what the pass staged opens with.
fn staged_line_mark() -> String {
    return format!(
        "word-level merge: staged as resolved by the second merge pass: {}",
        tracked(ADJACENT)
    );
}

/// What:
///  The whole line a merge with an index of its own is told,
///  as `merge_second_pass_worktree_words::an_index_of_its_own_words` writes it for a merge.
/// Why:
///   A control that only looked for the variable's name would pass on a sentence a person cannot act on,
///  so the whole line is pinned here and the record quotes it from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSentence = 'monochromatic-git-policy-cli: the word-level merge pass did not run: ...';
/// ```
const THE_SENTENCE_WITH_AN_INDEX_OF_ITS_OWN: &str = "monochromatic-git-policy-cli: the word-level merge pass did not run: GIT_INDEX_FILE names an index other than the worktree's own, and the pass reads the conflicts a merge leaves from the worktree's index. Unset GIT_INDEX_FILE to give this merge the word pass, or resolve the conflicts Git listed and finish as you would with Git alone.\n";

/// A repository whose Git directory sits outside its work tree,
/// as the dotfiles pattern has it.
struct Named {
    /// The Git directory,
    ///  which Git finds from the work tree only when it is named.
    git_dir: PathBuf,
    /// The work tree the Git directory is paired with.
    work_tree: PathBuf,
}

impl Named {
    /// The two global options that name this repository,
    /// in the order Git reads them.
    fn options(&self) -> Vec<OsString> {
        return vec![
            OsString::from(format!("--git-dir={}", self.git_dir.display())),
            OsString::from(format!("--work-tree={}", self.work_tree.display())),
        ];
    }

    /// Run real Git in the work tree under those options,
    /// as the person's own line would be run there.
    fn git(
        &self,
        arguments: &[&str],
    ) {
        let mut words: Vec<OsString> = self.options();
        words.extend(arguments.iter().map(OsString::from));
        git(self.work_tree.as_path(), words.as_slice());
    }
}

/// A Git directory beside its work tree,
/// with that history in it.
fn named_repository(
    parent: &Path,
    name: &str,
) -> Named {
    let named: Named = Named {
        git_dir: parent.join(format!("{name}.git")),
        work_tree: parent.join(format!("{name}-worktree")),
    };
    std::fs::create_dir_all(named.work_tree.as_path()).expect("the work tree");
    git(
        parent,
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            named.git_dir.to_str().expect("a text path"),
        ],
    );
    a_word_conflict_between_main_and_topic(named.work_tree.as_path(), &|arguments: &[&str]| {
        return named.git(arguments);
    });
    // The commit a fixture makes starts Git's own housekeeping in the background, and no reading here wants it.
    named.git(&["config", "maintenance.auto", "false"]);
    return named;
}

/// A plain repository with that history in it.
fn plain_repository(
    parent: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = crate::test_support::repository(parent, name);
    a_word_conflict_between_main_and_topic(repo.as_path(), &|arguments: &[&str]| {
        git(repo.as_path(), arguments);
    });
    return repo;
}

/// The environment a real-Git query of this file starts with,
/// plus the variables the invocation's own environment names.
fn direct_environment(environment: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let mut variables: Vec<(OsString, OsString)> =
        vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))];
    variables.extend(isolated_overlay());
    variables.extend(environment.iter().cloned());
    return variables;
}

/// What:
///  The forward the wrapper makes for the merge `words` behind `prefix`,
///  whose Git children see the invocation's environment and overlay.
/// Why:
///  `watch_before` reads the layout from the wrapper's own steps,
/// and `resolve_after` starts Git at the top of the work tree,
///  so the control hands them the forward the wrapper builds for the person's own command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forward = { realGit, arguments, overlay, identity, command, environment, copy: null };
/// ```
fn merge_forward(
    prefix: Vec<OsString>,
    environment: Vec<(OsString, OsString)>,
    overlay: Vec<(OsString, OsString)>,
) -> CoordinatedForward {
    let identity: WorktreeIdentity =
        resolve_worktree_identity(Path::new(REAL_GIT), prefix.as_slice(), overlay.as_slice())
            .expect("identity");
    // The subcommand starts where the global options end.
    let subcommand_index: usize = prefix.len();
    let mut arguments: Vec<OsString> = prefix;
    arguments.extend(MERGE_WORDS.iter().map(|word| {
        return OsString::from(*word);
    }));
    let command: ResolvedCommand = ResolvedCommand {
        arguments: arguments.clone(),
        subcommand_index,
        subcommand: Some(OsString::from("merge")),
        route: Route::Direct,
        // A built-in merge runs no shell alias.
        shell_command: None,
    };
    return CoordinatedForward {
        real_git: PathBuf::from(REAL_GIT),
        arguments,
        overlay,
        identity,
        command,
        environment,
        copy: None,
    };
}

/// What:
///  Run the person's own command line through real Git and then the pass the wrapper runs after it,
///  answering the merge's exit status and the pass's words.
/// Why:
///   The two steps under test are the wrapper's own:
///  the watch before the command and the pass after it,
/// so the control makes exactly the run the wrapper makes,
///  and nothing here asserts about the watch itself:
/// a command line the pass does not watch is red at what the person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = watchBefore(forward); const code = run(forward.arguments); return { code, words: resolveAfter(watch, forward, code) };
/// ```
fn merge_then_the_pass(
    forward: &CoordinatedForward,
    directory: &Path,
) -> (i32, String) {
    let watch: Option<Watch> = watch_before(forward);
    let environment: Vec<(OsString, OsString)> = direct_environment(forward.environment.as_slice());
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        Some(directory),
        environment.as_slice(),
        forward.arguments.as_slice(),
        None,
        FIXTURE_GIT_BOUND,
    );
    let code: i32 = answer.output.status.code().unwrap_or(-1);
    assert_eq!(
        code,
        1,
        "the merge stops on its conflict: {}",
        String::from_utf8_lossy(answer.output.stderr.as_slice())
    );
    let mut words: Vec<u8> = Vec::new();
    let resolution: Resolution = resolve_after(
        watch.as_ref(),
        forward,
        code,
        &mut words,
        &mut crate::merge_second_pass_finish_nesting::FinishingDepth::nothing(),
    );
    assert!(
        matches!(resolution, Resolution::Nothing),
        "an option the finish does not read leaves the operation stopped"
    );
    return (code, String::from_utf8_lossy(words.as_slice()).into_owned());
}

/// The lines of the pass's own report for the conflicted file,
/// which are the ones that open with one of its two marks.
fn merge_lines(words: &str) -> Vec<String> {
    let part: String = part_line_mark();
    let staged: String = staged_line_mark();
    return words
        .lines()
        .filter(|line| {
            return line.contains(part.as_str()) || line.contains(staged.as_str());
        })
        .map(String::from)
        .collect();
}

/// What:
///  The paths real Git lists as unmerged,
///  read with the variables the command line is read under.
/// Why:
///  A conflict the pass did not settle is what a person then resolves,
/// and an empty list is the pass having staged the file it merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmerged = lsFilesZ(directory, ['--unmerged'], environment).split('\0').map(entry => entry.split('\t')[1]);
/// ```
fn unmerged_paths(
    directory: &Path,
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
) -> Vec<String> {
    let variables: Vec<(OsString, OsString)> = direct_environment(environment);
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        Some(directory),
        variables.as_slice(),
        arguments,
        None,
        FIXTURE_GIT_BOUND,
    );
    let mut paths: Vec<String> = answer
        .output
        .stdout
        .split(|byte| {
            return *byte == 0;
        })
        .filter_map(|entry| {
            return entry
                .split(|byte| {
                    return *byte == b'\t';
                })
                .nth(1);
        })
        .map(|path| {
            return String::from_utf8_lossy(path).into_owned();
        })
        .collect();
    paths.dedup();
    return paths;
}

/// The arguments of `git ls-files --unmerged -z`,
/// with `behind` in front of them.
fn unmerged_arguments(behind: &[OsString]) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = behind.to_vec();
    arguments.extend(["ls-files", "--unmerged", "-z"].map(OsString::from));
    return arguments;
}

/// What:
///  The checks every way of naming the repository owes a person:
///  the pass staged the conflicted file,
///  the file holds the word-level merge,
///  and standard error lists the merged part.
/// Why:
///   That is the person-visible difference at this site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unmerged).toEqual([]); expect(readFile(file)).toEqual(corpus('md1b', 'word.out'));
/// expect(mergeLines(words)).toEqual([expect.stringContaining('md1b.md')]);
/// ```
fn a_person_gets_the_pass(
    work_tree: &Path,
    words: &str,
    unmerged: Vec<String>,
) {
    assert_eq!(
        unmerged,
        Vec::<String>::new(),
        "the pass staged the conflicted file: {words}"
    );
    assert_eq!(
        std::fs::read(work_tree.join(tracked(ADJACENT))).expect("the merged file"),
        corpus(ADJACENT, "word.out"),
        "the file holds the word-level merge: {words}"
    );
    let lines: Vec<String> = merge_lines(words);
    assert_eq!(
        lines.len(),
        2,
        "one part line and one staged line name the file: {words}"
    );
}

/// A merge whose command line names its repository with `--git-dir` and `--work-tree` gets the word pass,
/// and the pass's own Git starts find the repository from the top of the work tree.
#[test]
fn a_merge_that_names_its_repository_by_git_dir_and_work_tree_gets_the_word_pass() {
    let parent: PathBuf = fixture("word-pass-named-by-options");
    let named: Named = named_repository(parent.as_path(), "cfg");
    let forward: CoordinatedForward =
        merge_forward(named.options(), Vec::new(), isolated_overlay());
    let (_, words): (i32, String) = merge_then_the_pass(&forward, named.work_tree.as_path());
    a_person_gets_the_pass(
        named.work_tree.as_path(),
        words.as_str(),
        unmerged_paths(
            named.work_tree.as_path(),
            unmerged_arguments(&named.options()).as_slice(),
            &[],
        ),
    );
    remove(parent.as_path());
}

/// A merge whose command line names its repository with a configuration option gets the word pass.
#[test]
fn a_merge_that_names_its_repository_by_a_configuration_option_gets_the_word_pass() {
    let parent: PathBuf = fixture("word-pass-named-by-a-config-option");
    let repo: PathBuf = plain_repository(parent.as_path(), "repo");
    let prefix: Vec<OsString> = vec![
        OsString::from("-c"),
        OsString::from("rerere.enabled=false"),
        OsString::from("-C"),
        repo.as_os_str().to_os_string(),
    ];
    let forward: CoordinatedForward = merge_forward(prefix, Vec::new(), isolated_overlay());
    let (_, words): (i32, String) = merge_then_the_pass(&forward, repo.as_path());
    a_person_gets_the_pass(
        repo.as_path(),
        words.as_str(),
        unmerged_paths(repo.as_path(), unmerged_arguments(&[]).as_slice(), &[]),
    );
    remove(parent.as_path());
}

/// A merge whose repository is named by `GIT_DIR` and `GIT_WORK_TREE` in the environment gets the word pass.
#[test]
fn a_merge_that_names_its_repository_by_the_environment_gets_the_word_pass() {
    let parent: PathBuf = fixture("word-pass-named-by-the-environment");
    let named: Named = named_repository(parent.as_path(), "cfg");
    let environment: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_DIR"),
            named.git_dir.as_os_str().to_os_string(),
        ),
        (
            OsString::from("GIT_WORK_TREE"),
            named.work_tree.as_os_str().to_os_string(),
        ),
    ];
    // The variables of the invocation reach its Git children as the person's own environment does.
    let mut overlay: Vec<(OsString, OsString)> = isolated_overlay();
    overlay.extend(environment.iter().cloned());
    let forward: CoordinatedForward = merge_forward(Vec::new(), environment, overlay);
    let (_, words): (i32, String) = merge_then_the_pass(&forward, named.work_tree.as_path());
    // The same two variables read the list of unmerged paths, as the command itself was read.
    let named_by_the_environment: Vec<(OsString, OsString)> = forward.environment.clone();
    a_person_gets_the_pass(
        named.work_tree.as_path(),
        words.as_str(),
        unmerged_paths(
            named.work_tree.as_path(),
            unmerged_arguments(&[]).as_slice(),
            named_by_the_environment.as_slice(),
        ),
    );
    remove(parent.as_path());
}

/// What:
///  A merge whose command line gives it an index of its own is told the word pass did not run,
///  in words that name the variable and the way on.
/// Why:
///   The pass reads the conflicts from the worktree's own index,
/// so `GIT_INDEX_FILE` leaves it off;
///  a person who saw only Git's markers would look for the pass's lines and find none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { words } = mergeThenThePass(forward); expect(words).toContain('GIT_INDEX_FILE names an index other than the worktree');
/// ```
#[test]
fn a_merge_with_an_index_of_its_own_is_told_the_pass_did_not_run() {
    let parent: PathBuf = fixture("word-pass-an-index-of-its-own");
    let repo: PathBuf = plain_repository(parent.as_path(), "repo");
    let index: PathBuf = parent.join("its-own.index");
    let environment: Vec<(OsString, OsString)> = vec![(
        OsString::from("GIT_INDEX_FILE"),
        index.as_os_str().to_os_string(),
    )];
    let mut overlay: Vec<(OsString, OsString)> = isolated_overlay();
    overlay.extend(environment.iter().cloned());
    let prefix: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_os_string()];
    let forward: CoordinatedForward = merge_forward(prefix, environment, overlay);
    // The index the command writes is the one the person named, so it starts as the worktree's own.
    std::fs::copy(repo.join(".git/index"), index.as_path()).expect("the index the command writes");
    let (code, words): (i32, String) = merge_then_the_pass(&forward, repo.as_path());
    assert_eq!(code, 1, "{words}");
    assert_eq!(
        words, THE_SENTENCE_WITH_AN_INDEX_OF_ITS_OWN,
        "the person is told the pass did not run, in the one sentence of this control"
    );
    assert!(
        merge_lines(words.as_str()).is_empty(),
        "no part was merged by word: {words}"
    );
    remove(parent.as_path());
}
