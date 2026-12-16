//! What:
//!  The perturbed empty-tree commit matrix of issue 6380:
//!  every commit shape that issue names,
//!  in each repository state it names,
//!  on both routes a commit takes,
//!  with the commit's private index removed,
//!  its scratch tree emptied,
//!  or that tree replaced by another directory,
//!  at each phase where the content that lands is read,
//!  and the tree every exit-zero commit left compared with
//!  the tree the same commit left untouched and with real Git's own.
//! Why:
//!  `git write-tree` answers with the empty tree for an index that is gone,
//!  and a listing against a gone index names every path of the base as deleted,
//!  so a commit that reads either one while the copy is gone lands a tree that holds nothing,
//!  and it exits `0`:
//!  the person's whole checkout is deleted from the branch by a command that reported success.
//!  A review of 2026-11-16 ran 1,170 such cells of the Git-built route and its harness lived only
//!  on an unmerged branch,
//!  so the issue's "what would count as done" could never be shown on the branch this program ships from.
//!  This file is that harness in the tree:
//!  a matrix measurement and not a control,
//!  `#[ignore]`d as the crate's measurements are,
//!  which writes one record per cell where `CLI_GIT_EMPTY_TREE_MATRIX_OUT` names a folder,
//!  prints one summary line,
//!  and fails when any exit-zero commit left a tree other than the one
//!  the same commit left when nothing was taken away.
//!  The named controls of `binary_private_index_lost_tests.rs` are the two road cases the issue asks for;
//!  this file is the breadth the audit asked to see measured again:
//!  two routes,
//!  three states,
//!  six shapes,
//!  two phases and four losses,
//!  288 cells,
//!  whose exact counts a reader finds in
//!  `package/git-policy/cli/doc/empty-tree-commit-matrix-of-issue-6380-2026-12-11.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const route of ROUTES) for (const state of STATES) for (const shape of SHAPES)
//!   for (const phase of phasesOf(route, shape)) for (const loss of LOSSES) runCell(route, state, shape, phase, loss);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::private_index_lost::{
    BUILD_START,
    CHANGED_PATHS_READ,
    Loss,
    PATIENCE,
    STAGED,
    TREE_READ,
    make_the_loss,
    private_index,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::native_git;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable that names the folder a run leaves its records in.
/// Why:
///  A measurement a reader can rerun must leave the numbers a reader can recount,
///  and the run's own output is captured by the test runner,
///  so the folder is stated by the run that means to keep it
///  (`/home/ubuntu/git-policy-cli-rented/matrix` on the rented machine).
const MATRIX_OUT_VARIABLE: &str = "CLI_GIT_EMPTY_TREE_MATRIX_OUT";

/// The two routes a commit takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Route {
    /// The service builds the commit itself,
    /// which is the default road.
    ServiceBuilt,
    /// Real `git commit` builds it in the scratch repository.
    GitBuilt,
}

impl Route {
    /// The word a record names this route by.
    fn name(self) -> &'static str {
        return match self {
            Route::ServiceBuilt => "service-built",
            Route::GitBuilt => "git-built",
        };
    }

    /// What:
    ///  The phases of this route at which the content that lands is read.
    /// Why:
    ///   Each route reads the private index at its own instants,
    ///  and a loss is made at the last one that route has:
    ///  the service's change list or amend tree,
    ///  and the child's own read in the Git-built road.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const phases = route === 'git-built' ? ['service-staged', 'service-build-start'] : ['service-staged', shape.amends ? 'service-tree-read' : 'service-changed-paths-read'];
    /// ```
    fn phases(
        self,
        shape: Shape,
    ) -> Vec<&'static str> {
        return match self {
            Route::ServiceBuilt => {
                vec![
                    STAGED,
                    if shape.amends() {
                        TREE_READ
                    } else {
                        CHANGED_PATHS_READ
                    },
                ]
            }
            Route::GitBuilt => vec![STAGED, BUILD_START],
        };
    }
}

/// The repository states the issue names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    /// A checked-out branch,
    /// which is the state a person commits in.
    Branch,
    /// A detached head,
    /// which the service defers to real Git on by itself.
    Detached,
    /// A revert whose commit is still owed.
    Revert,
}

impl State {
    /// The word a record names this state by.
    fn name(self) -> &'static str {
        return match self {
            State::Branch => "checked-out-branch",
            State::Detached => "detached-head",
            State::Revert => "stopped-revert",
        };
    }
}

/// The commit shapes the issue names.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Shape {
    /// One named path.
    NamedPath,
    /// The whole index,
    /// with no path on the command line and `--no-only` stating that choice.
    /// Why `--no-only`:
    ///  The wrapper's commit-only rule refuses a pathless commit whose index differs from `HEAD`
    ///  unless the command states the whole index,
    /// and real Git reads the same word as the same choice,
    ///  so one command line runs both programs.
    WholeIndex,
    /// One named path through `--only`,
    /// which ignores the rest of the index.
    Only,
    /// One named path through `--pathspec-from-file`.
    PathspecFile,
    /// An amendment of one named path.
    AmendNamed,
    /// An amendment of the whole index,
    /// with `--no-only` stating that choice.
    AmendWhole,
}

impl Shape {
    /// The six shapes,
    /// in the order the record lists them.
    const ALL: [Shape; 6] = [
        Shape::NamedPath,
        Shape::WholeIndex,
        Shape::Only,
        Shape::PathspecFile,
        Shape::AmendNamed,
        Shape::AmendWhole,
    ];

    /// The word a record names this shape by.
    fn name(self) -> &'static str {
        return match self {
            Shape::NamedPath => "named-path",
            Shape::WholeIndex => "whole-index",
            Shape::Only => "only",
            Shape::PathspecFile => "pathspec-from-file",
            Shape::AmendNamed => "amend-named-path",
            Shape::AmendWhole => "amend-whole-index",
        };
    }

    /// Whether this shape amends the branch's tip.
    fn amends(self) -> bool {
        return matches!(self, Shape::AmendNamed | Shape::AmendWhole);
    }

    /// The words this shape hands the wrapper,
    /// and real Git beside it.
    /// Why:
    ///  The same words run both programs,
    ///  so a tree that differs is the programs' difference and never the command line's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words = ['commit', '--quiet', ...(shape.amend ? ['--amend'] : []), '--message=more', ...(shape.namesAPath ? ['--', 'a.txt'] : [])];
    /// ```
    fn words(self) -> Vec<String> {
        let quiet: &str = "--quiet";
        return match self {
            Shape::NamedPath => words(&["commit", quiet, "--message=more", "--", "a.txt"]),
            Shape::WholeIndex => words(&["commit", quiet, "--message=more", "--no-only"]),
            Shape::Only => words(&["commit", quiet, "--only", "--message=more", "--", "a.txt"]),
            Shape::PathspecFile => words(&[
                "commit",
                quiet,
                "--message=more",
                "--pathspec-from-file=.pathspecs",
            ]),
            Shape::AmendNamed => words(&[
                "commit",
                quiet,
                "--amend",
                "--message=amended",
                "--",
                "a.txt",
            ]),
            Shape::AmendWhole => {
                words(&["commit", quiet, "--amend", "--message=amended", "--no-only"])
            }
        };
    }
}

/// The four losses a cell makes,
/// which are the three states a review reproduced a landed empty tree from
/// and the ordinary commit that is the cell's own control.
const LOSSES: [Loss; 4] = [Loss::Nothing, Loss::TheIndex, Loss::Emptied, Loss::Replaced];

/// The word a record names one loss by,
/// and the one its `make_the_loss` case names.
fn loss_name(loss: Loss) -> &'static str {
    return match loss {
        Loss::Nothing => "none",
        Loss::TheIndex => "index-removed",
        Loss::Emptied => "tree-emptied",
        Loss::Replaced => "tree-replaced",
    };
}

/// One command line as owned words.
fn words(given: &[&str]) -> Vec<String> {
    return given.iter().map(|word| return (*word).to_owned()).collect();
}

/// The pathspec file a `--pathspec-from-file` shape names,
/// beside the edited file.
const PATHSPEC_FILE: &str = ".pathspecs";

/// The bytes the edited file holds before and after every cell.
const THE_EDIT: &str = "base\nmore\n";

/// What a repository showed before or after one cell.
struct Snapshot {
    tip: String,
    tree: Vec<String>,
    index: String,
    edit: String,
}

/// What one cell did.
struct Row {
    shape: Shape,
    phase: &'static str,
    loss: Loss,
    reached: bool,
    code: Option<i32>,
    landed: bool,
    tree: Vec<String>,
    edit_intact: bool,
    index_unchanged: bool,
    /// What the command wrote to standard error,
    /// without the phase marker's own warning lines:
    /// the sentence a reader needs to tell a refusal this matrix meant from one it did not.
    refusal: String,
}

/// What a whole matrix of one route and one state measured.
#[derive(Debug, Default)]
struct Summary {
    cells: usize,
    landed: usize,
    refused: usize,
    pause_not_reached: usize,
    landed_after_a_loss: usize,
    empty_trees: usize,
    discrepancies: Vec<String>,
}

/// What real Git did with one shape in one state,
/// which every written tree is compared with.
struct Oracle {
    state: State,
    shape: Shape,
    code: Option<i32>,
    landed: bool,
    tree: Vec<String>,
}

/// The records one test writes,
/// or none when the run named no folder.
struct Record {
    file: Option<std::fs::File>,
}

impl Record {
    /// What:
    ///  The record file of one route and state,
    ///  made in the folder the run named.
    /// Why:
    ///   One file per test keeps two tests of a parallel run from writing into one another,
    ///  and a name from the dimensions lets a reader join them without reading a header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const file = process.env[MATRIX_OUT] ? openSync(join(dir, `matrix-${route}-${state}.jsonl`), 'a') : undefined;
    /// ```
    fn of(
        route: Route,
        state: State,
    ) -> Record {
        let Some(named_folder) = std::env::var_os(MATRIX_OUT_VARIABLE) else {
            return Record {
                file: None,
            };
        };
        let folder: PathBuf = PathBuf::from(named_folder);
        std::fs::create_dir_all(folder.as_path()).expect("the matrix output folder");
        let path: PathBuf = folder.join(format!("matrix-{}-{}.jsonl", route.name(), state.name()));
        let file: std::fs::File = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path.as_path())
            .expect("the matrix record file");
        return Record {
            file: Some(file),
        };
    }

    /// Write one line,
    /// or nothing when the run named no folder.
    fn line(
        &mut self,
        text: &str,
    ) {
        let Some(file) = self.file.as_mut() else {
            return;
        };
        file.write_all(text.as_bytes()).expect("the matrix record");
        file.write_all(b"\n").expect("the matrix record");
    }
}

/// One cell's record as the JSON line a reader recounts.
fn row_line(
    route: Route,
    state: State,
    row: &Row,
) -> String {
    let code: String = row
        .code
        .map(|code| return code.to_string())
        .unwrap_or_else(|| return "null".to_owned());
    return format!(
        "{{\"kind\":\"cell\",\"route\":\"{}\",\"state\":\"{}\",\"shape\":\"{}\",\"phase\":\"{}\",\"loss\":\"{}\",\"reached\":{},\"code\":{},\"landed\":{},\"tree\":\"{}\",\"editIntact\":{},\"indexUnchanged\":{},\"refusal\":\"{}\"}}",
        route.name(),
        state.name(),
        row.shape.name(),
        row.phase,
        loss_name(row.loss),
        row.reached,
        code,
        row.landed,
        row.tree.join("|"),
        row.edit_intact,
        row.index_unchanged,
        json_body(row.refusal.as_str())
    );
}

/// One real-Git record as the JSON line a reader recounts.
fn oracle_line(oracle: &Oracle) -> String {
    let code: String = oracle
        .code
        .map(|code| return code.to_string())
        .unwrap_or_else(|| return "null".to_owned());
    return format!(
        "{{\"kind\":\"real-git\",\"state\":\"{}\",\"shape\":\"{}\",\"code\":{},\"landed\":{},\"tree\":\"{}\"}}",
        oracle.state.name(),
        oracle.shape.name(),
        code,
        oracle.landed,
        oracle.tree.join("|")
    );
}

/// One summary as the JSON line a reader recounts.
fn summary_line(
    route: Route,
    state: State,
    summary: &Summary,
) -> String {
    return format!(
        "{{\"kind\":\"summary\",\"route\":\"{}\",\"state\":\"{}\",\"cells\":{},\"landed\":{},\"refused\":{},\"pauseNotReached\":{},\"landedAfterALoss\":{},\"emptyTrees\":{},\"discrepancies\":{}}}",
        route.name(),
        state.name(),
        summary.cells,
        summary.landed,
        summary.refused,
        summary.pause_not_reached,
        summary.landed_after_a_loss,
        summary.empty_trees,
        summary.discrepancies.len()
    );
}

/// What:
///  A repository in one state,
///  with one file whose staged edit is what every shape commits.
/// Why:
///   Every cell needs the same starting point,
///  so a tree that differs is the loss's answer and never the fixture's.
///  The edit is staged as well as present,
///  which is what makes the whole-index and the named-path shapes commit the same content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = initRepo(); commit('seed'); commit('base'); if (revert) { commit('one'); git(['revert','--no-commit','HEAD']); } if (detached) git(['switch','--detach']); write('a.txt', 'base\nmore\n'); git(['add','a.txt']);
/// ```
fn base_repository(
    fixture: &Fixture,
    name: &str,
    state: State,
    route: Route,
    shape: Shape,
) -> PathBuf {
    let repo: PathBuf = fixture.root.join(name);
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("seed.txt"), "seed\n").expect("seed");
    git(fixture, repo.as_path(), &["add", "--", "seed.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=seed"],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    if state == State::Revert {
        std::fs::write(repo.join("reverted.txt"), "one\n").expect("reverted");
        git(fixture, repo.as_path(), &["add", "--", "reverted.txt"]);
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=one"],
        );
        git(fixture, repo.as_path(), &["revert", "--no-commit", "HEAD"]);
    }
    if state == State::Detached {
        git(fixture, repo.as_path(), &["switch", "--detach", "--quiet"]);
    }
    std::fs::write(repo.join("a.txt"), THE_EDIT).expect("edit");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    if route == Route::GitBuilt {
        git(
            fixture,
            repo.as_path(),
            &["config", "commit.verbose", "true"],
        );
    }
    git(
        fixture,
        repo.as_path(),
        &["config", "maintenance.autoDetach", "false"],
    );
    if shape == Shape::PathspecFile {
        std::fs::write(repo.join(PATHSPEC_FILE), "a.txt\n").expect("the pathspec file");
    }
    return repo;
}

/// What a repository holds now:
/// its tip,
/// that tip's tree,
/// its real index,
/// and the edited file.
fn snapshot(
    fixture: &Fixture,
    repo: &Path,
) -> Snapshot {
    let tree: String = git_text(fixture, repo, &["ls-tree", "-r", "--name-only", "HEAD"]);
    return Snapshot {
        tip: git_text(fixture, repo, &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        tree: tree.lines().map(str::to_owned).collect(),
        index: git_text(fixture, repo, &["ls-files", "--stage"]),
        edit: std::fs::read_to_string(repo.join("a.txt")).expect("the edited file"),
    };
}

/// What:
///  The text a command wrote to standard error,
///  without the phase marker's own warning lines.
/// Why:
///   A pause and a release print a warning of their own,
///  and the refusal's sentence is what tells a refusal this matrix meant from one it did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = stderr.split('\n').filter((line) => !line.startsWith('[warn] ')).join(' ');
/// ```
fn refusal_text(seen: &Observed) -> String {
    return String::from_utf8_lossy(seen.stderr.as_slice())
        .lines()
        .filter(|line| return !line.starts_with("[warn] "))
        .collect::<Vec<&str>>()
        .join(" ");
}

/// What:
///  One string as a JSON string body,
///  cut to what a reader needs.
/// Why:
///   A record line is one JSON object,
///  and a refusal's words hold quotes,
///  backslashes and commas of their own;
///  the whole sentence is kept,
///  because the private index's own path and the words saying the commit was not made sit past its start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const body = JSON.stringify(text.slice(0, 700)).slice(1, -1);
/// ```
fn json_body(text: &str) -> String {
    let mut body: String = String::with_capacity(text.len());
    for character in text.chars().take(700) {
        match character {
            '"' => body.push_str("\\\""),
            '\\' => body.push_str("\\\\"),
            '\n' => body.push_str("\\n"),
            '\r' => body.push_str("\\r"),
            '\t' => body.push_str("\\t"),
            other => body.push(other),
        }
    }
    return body;
}

/// What one paused run answered.
struct Paused {
    seen: Observed,
    reached: bool,
}

/// What:
///  Runs one commit with the wrapper paused at `phase`,
///  makes `loss` while it waits,
///  and releases it.
/// Why:
///   The marker is the instant the phase names,
///  so a loss made here is the one a person meets when a sweep or another command takes the
///  wrapper's scratch tree in that window.
///  A shape that ends before the phase is never paused:
///  the answering thread reads the flag the observation sets and answers that the phase was not reached,
///  rather than waiting for a marker that will not come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = await runPaused(words, { at: phase, doing: () => makeLoss(loss) }); // { seen, reached, index }
/// ```
fn run_paused(
    fixture: &Fixture,
    repo: &Path,
    words: &[String],
    markers: &Path,
    phase: &str,
    loss: Loss,
) -> Paused {
    let borrowed: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
    let mut command: Command = wrapped_commit(fixture, repo, borrowed.as_slice());
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", markers.display()),
    );
    let done: AtomicBool = AtomicBool::new(false);
    return std::thread::scope(|scope| {
        let answering = scope.spawn(|| {
            let reached: PathBuf = markers.join(format!("{phase}-1.reached"));
            let began: Instant = Instant::now();
            while !reached.exists() {
                if done.load(Ordering::SeqCst) {
                    return None;
                }
                assert!(
                    began.elapsed() < PATIENCE,
                    "never happened: the commit reached {phase} and is held there"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            let index: PathBuf = private_index(repo);
            make_the_loss(repo, loss);
            std::fs::write(markers.join(format!("{phase}-1.release")), "").expect("release");
            return Some(index);
        });
        let seen: Observed = observe(&mut command, b"");
        done.store(true, Ordering::SeqCst);
        let index: Option<PathBuf> = answering.join().expect("the answering thread");
        return Paused {
            seen,
            reached: index.is_some(),
        };
    });
}

/// What:
///  One cell:
///  a fresh repository in `state`,
///  one paused commit at `phase`,
///  and the loss made there.
/// Why:
///   A fresh repository per cell is what lets every cell start from the same tip,
///  so the row's `landed` is the cell's own and never a previous cell's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = runCell({ route, state, shape, phase, loss, number });
/// ```
fn one_cell(
    fixture: &Fixture,
    route: Route,
    state: State,
    shape: Shape,
    phase: &'static str,
    loss: Loss,
    markers_root: &Path,
    number: usize,
) -> Row {
    let name: String = format!("repo-{number}");
    let repo: PathBuf = base_repository(fixture, name.as_str(), state, route, shape);
    let before: Snapshot = snapshot(fixture, repo.as_path());
    let markers: PathBuf = markers_root.join(name.as_str());
    std::fs::create_dir(markers.as_path()).expect("the marker folder of one cell");
    let paused: Paused = run_paused(
        fixture,
        repo.as_path(),
        shape.words().as_slice(),
        markers.as_path(),
        phase,
        loss,
    );
    let after: Snapshot = snapshot(fixture, repo.as_path());
    return Row {
        shape,
        phase,
        loss,
        reached: paused.reached,
        code: paused.seen.code,
        landed: after.tip != before.tip,
        tree: after.tree,
        edit_intact: after.edit == THE_EDIT,
        index_unchanged: after.index == before.index,
        refusal: refusal_text(&paused.seen),
    };
}

/// What:
///  The real Git answer for one shape in one state,
///  from its own fresh repository and its own words.
/// Why:
///   Every written tree is compared with the tree Git itself would have written,
///  so a matrix that only compared the wrapper with itself would miss a tree both runs
///  of the wrapper share and Git refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oracle = realGitsCommit({ state, shape });
/// ```
fn real_gits_commit(
    fixture: &Fixture,
    state: State,
    shape: Shape,
    number: usize,
) -> Oracle {
    let name: String = format!("real-{number}");
    let repo: PathBuf = base_repository(fixture, name.as_str(), state, Route::ServiceBuilt, shape);
    let before: Snapshot = snapshot(fixture, repo.as_path());
    let output: std::process::Output =
        native_git(fixture, repo.as_path(), shape.words().as_slice());
    let after: Snapshot = snapshot(fixture, repo.as_path());
    return Oracle {
        state,
        shape,
        code: output.status.code(),
        landed: after.tip != before.tip,
        tree: after.tree,
    };
}

/// What:
///  Records one cell's row,
///  adds what it measured to `summary`,
///  and names what went wrong.
/// Why:
///   The matrix is one measurement of many cells,
///  so a cell that went wrong must not stop the ones after it:
///  each finding stands in the summary beside its cell's name
///  and the test fails once,
///  naming every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// judge({ row, baseline, summary });
/// ```
fn judge(
    route: Route,
    state: State,
    row: &Row,
    baseline: Option<&[String]>,
    summary: &mut Summary,
) {
    summary.cells += 1;
    let named: String = format!(
        "{} {} {} at {} with {}",
        route.name(),
        state.name(),
        row.shape.name(),
        row.phase,
        loss_name(row.loss)
    );
    if !row.edit_intact {
        summary.discrepancies.push(format!(
            "{named}: the person's edit is not in the worktree after the commit"
        ));
    }
    if !row.reached {
        // A shape that ends before the phase was never perturbed: the loss was never made, so the run
        // is an ordinary commit and says nothing about a loss. It is counted and not judged.
        summary.pause_not_reached += 1;
        return;
    }
    if !row.landed {
        summary.refused += 1;
        println!("refused {named}: code {:?}: {}", row.code, row.refusal);
        if !row.index_unchanged {
            summary
                .discrepancies
                .push(format!("{named}: a refused commit changed the real index"));
        }
        return;
    }
    summary.landed += 1;
    if row.tree.is_empty() {
        summary.empty_trees += 1;
        summary.discrepancies.push(format!(
            "{named}: landed the empty tree, so the branch holds nothing"
        ));
        return;
    }
    // What: the two files every fixture holds, whatever its state, so a landed tree that lost one is named.
    // Why: a comparison against the untouched commit alone would take a tree both runs share as the answer,
    //      and a commit that deleted the person's seed file from every branch would pass it.
    for required in ["a.txt", "seed.txt"] {
        if !row.tree.iter().any(|path| return path.as_str() == required) {
            summary.discrepancies.push(format!(
                "{named}: the tree the commit landed no longer holds {required}: {:?}",
                row.tree
            ));
        }
    }
    if row.loss != Loss::Nothing {
        match baseline {
            Some(expected) if row.tree.as_slice() == expected => {
                summary.landed_after_a_loss += 1;
            }
            Some(_other) => {
                summary.discrepancies.push(format!(
                    "{named}: landed a tree other than the one the same commit left untouched: {:?}",
                    row.tree
                ));
            }
            None => {
                summary.discrepancies.push(format!(
                    "{named}: landed where the same commit left untouched refused"
                ));
            }
        }
    }
}

/// What:
///  Runs every cell of one route in one state,
///  compares every written tree with the untouched commit and with real Git's tree,
///  and answers what the whole matrix measured.
/// Why:
///   A route and a state are one test's whole work,
///  so a matrix that takes minutes is split into six runs the runner can take in parallel
///  and no one test outlives the runner's own stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMatrix(route, state) { for (const shape of SHAPES) for (const phase of route.phases(shape)) { const none = run('none'); for (const loss of LOSSES) judge(run(loss), none.tree); } }
/// ```
fn the_matrix(
    fixture: &Fixture,
    route: Route,
    state: State,
) -> Summary {
    let markers_root: PathBuf =
        fixture
            .root
            .join(format!("markers-{}-{}", route.name(), state.name()));
    std::fs::create_dir(markers_root.as_path()).expect("the marker folder of one matrix");
    let mut record: Record = Record::of(route, state);
    let mut summary: Summary = Summary::default();
    let mut number: usize = 0;
    for shape in Shape::ALL {
        number += 1;
        let oracle: Oracle = real_gits_commit(fixture, state, shape, number);
        record.line(oracle_line(&oracle).as_str());
        let mut untouched: Option<Vec<String>> = None;
        for phase in route.phases(shape) {
            // What: the untouched commit first, so its tree is what the three losses are read against.
            // Why: a tree compared with a remembered number would not say what this build's ordinary
            //      commit writes, and a build that changed that would make every loss cell red or green
            //      for the wrong reason.
            let mut baseline: Option<Vec<String>> = None;
            for loss in LOSSES {
                number += 1;
                let row: Row = one_cell(
                    fixture,
                    route,
                    state,
                    shape,
                    phase,
                    loss,
                    markers_root.as_path(),
                    number,
                );
                record.line(row_line(route, state, &row).as_str());
                if loss == Loss::Nothing && row.reached && row.landed {
                    baseline = Some(row.tree.clone());
                    // What: the first untouched commit of this shape is the one real Git is compared with.
                    // Why: a second phase's untouched commit that landed a different tree is a commit
                    //      whose answer depends on where it was paused, and the report names that instead
                    //      of one tree standing for both.
                    if let Some(earlier) = untouched.as_ref()
                        && earlier.as_slice() != row.tree.as_slice()
                    {
                        summary.discrepancies.push(format!(
                            "{} {} {}: the untouched commit landed {:?} at one phase and {:?} at another",
                            route.name(),
                            state.name(),
                            shape.name(),
                            earlier,
                            row.tree
                        ));
                    }
                    if untouched.is_none() {
                        untouched = Some(row.tree.clone());
                    }
                }
                judge(route, state, &row, baseline.as_deref(), &mut summary);
            }
        }
        for landing in comparison_of_real_git(&oracle, untouched.as_deref()) {
            summary.discrepancies.push(landing);
        }
    }
    record.line(summary_line(route, state, &summary).as_str());
    return summary;
}

/// What:
///  What real Git's own answer says about the wrapper's untouched commit for one shape.
/// Why:
///   A wrapper that refuses where real Git commits,
///  or writes another tree where real Git writes one,
///  is a difference a reader must see;
///  a wrapper that lands where real Git refuses a partial commit during a revert follows the owner's warn-and-commit rule,
///  which the report names and which the matrix records as a note.
///  A tree is only compared when both programs landed a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compare(oracle, wrapperTree) // [] when equal, [sentence] when they differ
/// ```
fn comparison_of_real_git(
    oracle: &Oracle,
    wrapper_tree: Option<&[String]>,
) -> Vec<String> {
    let named: String = format!(
        "real Git and the wrapper differ on {} in {}",
        oracle.shape.name(),
        oracle.state.name()
    );
    let Some(landed_tree) = wrapper_tree else {
        return if oracle.landed {
            vec![format!(
                "{named}: real Git landed a commit and the wrapper's untouched commit refused"
            )]
        } else {
            Vec::new()
        };
    };
    if !oracle.landed {
        return if oracle.state == State::Revert {
            Vec::new()
        } else {
            vec![format!(
                "{named}: the wrapper landed a commit real Git refused"
            )]
        };
    }
    return if landed_tree == oracle.tree.as_slice() {
        Vec::new()
    } else {
        vec![format!(
            "{named}: the wrapper's tree {:?} is not real Git's {:?}",
            landed_tree, oracle.tree
        )]
    };
}

/// What:
///  One test's whole run:
///  a fixture,
///  its matrix,
///  its summary line,
///  and the removal of the fixture.
/// Why:
///   The six tests differ only in the route and the state they name,
///  and the assertions that turn a measurement into a failure stand here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMatrix(route, state, fixtureName) { const fixture = fixture(fixtureName); const summary = theMatrix(fixture, route, state); removeSettled(fixture); assert(summary.discrepancies.length === 0); }
/// ```
fn the_empty_tree_matrix(
    route: Route,
    state: State,
    fixture_name: &str,
) {
    let fixture: Fixture = fixture(fixture_name);
    let summary: Summary = the_matrix(&fixture, route, state);
    remove_settled(&fixture);
    println!(
        "empty-tree matrix {} in {}: {} cells, {} landed, {} refused, {} phases not reached, {} landed after a loss, {} empty trees, {} discrepancies",
        route.name(),
        state.name(),
        summary.cells,
        summary.landed,
        summary.refused,
        summary.pause_not_reached,
        summary.landed_after_a_loss,
        summary.empty_trees,
        summary.discrepancies.len()
    );
    assert!(
        summary.discrepancies.is_empty(),
        "the empty-tree matrix of {} in {} found {} discrepancies:\n{}",
        route.name(),
        state.name(),
        summary.discrepancies.len(),
        summary.discrepancies.join("\n")
    );
}

/// The default road on a checked-out branch,
/// which is the state a person commits in.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_service_built_route_on_a_checked_out_branch() {
    the_empty_tree_matrix(
        Route::ServiceBuilt,
        State::Branch,
        "empty-tree-matrix-service-built-branch",
    );
}

/// The default road on a detached head.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_service_built_route_on_a_detached_head() {
    the_empty_tree_matrix(
        Route::ServiceBuilt,
        State::Detached,
        "empty-tree-matrix-service-built-detached",
    );
}

/// The default road during a revert whose commit is still owed.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_service_built_route_in_a_stopped_revert() {
    the_empty_tree_matrix(
        Route::ServiceBuilt,
        State::Revert,
        "empty-tree-matrix-service-built-revert",
    );
}

/// The road real Git builds on a checked-out branch,
/// which a repository whose configuration signs takes at a desk.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_git_built_route_on_a_checked_out_branch() {
    the_empty_tree_matrix(
        Route::GitBuilt,
        State::Branch,
        "empty-tree-matrix-git-built-branch",
    );
}

/// The road real Git builds on a detached head.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_git_built_route_on_a_detached_head() {
    the_empty_tree_matrix(
        Route::GitBuilt,
        State::Detached,
        "empty-tree-matrix-git-built-detached",
    );
}

/// The road real Git builds during a revert whose commit is still owed.
#[test]
#[ignore = "a matrix measurement for issue 6380's report, not a control"]
fn the_empty_tree_matrix_of_the_git_built_route_in_a_stopped_revert() {
    the_empty_tree_matrix(
        Route::GitBuilt,
        State::Revert,
        "empty-tree-matrix-git-built-revert",
    );
}
