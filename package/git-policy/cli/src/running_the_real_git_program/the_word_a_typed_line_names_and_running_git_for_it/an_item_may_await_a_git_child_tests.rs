//! What:
//!  The one control of an awaited ordered run whose item awaits a real Git child.
//! Why:
//!  The awaited form of the ordered runner exists for an item whose work waits on Git,
//!  because a job of the blocking pool cannot await anything:
//!  this control puts a real question to Git from an item of the run
//!  and proves that every item is answered by the Git child it awaited.
//!  It stands beside the program's own file for an awaited Git step,
//!  `transaction_git_awaiting.rs`,
//!  and no longer beside the library's runner
//!  (`foundation/parallel_runner_on_the_runtime_awaiting.rs`),
//!  because it needs the program's Git context and its fixture repository,
//!  and a library that stands on its own may name no file of the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a control of one ordered run of items whose item awaits `git rev-parse --show-toplevel`
//! // through the wrapper's awaited step, and whose every answer is the repository's own path
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::running_jobs_side_by_side::Event;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::running_jobs_side_by_side::OrderedEvents;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_runner_on_the_runtime::LinesToTheConsumer;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_runner_on_the_runtime_awaiting::OrderedAwaitingWork;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_runner_on_the_runtime_awaiting::OrderedRunOfAwaitingOwned;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_runner_on_the_runtime_awaiting::run_ordered_awaiting_on_the_runtime;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_failed_run_says_to_a_person::OrderedRunError;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

/// What:
///  `const ITEMS: usize = 4` is how many items this control starts in one run,
///  one lane each.
///  The siblings a reader might expect are `u32` and `u64`:
/// Why:
///  The runner takes a count of items and a count of workers,
///  and its vectors are indexed by `usize`,
///  the width that addresses any element of memory on either a 32-bit or a 64-bit machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ITEMS = 4;
/// ```
const ITEMS: usize = 4;

/// What:
///  `fn single_lanes(count: usize) -> Arc<[Vec<usize>]>` builds one lane for each of `count` items,
///  each lane holding that item's index alone.
///  `Vec<usize>` is a growable list of counts,
///  `Arc<[Vec<usize>]>` is one shared,
///  fixed-length list of those lanes,
///  and its siblings `Rc<[Vec<usize>]>` and `Box<[Vec<usize>]>` are single-threaded and unshared.
/// Why:
///  A lane runs its items one after another,
///  so one lane per item is what lets all four items be in flight at once;
///  the run hands the same lanes to every task it starts,
///  which is why they are shared behind one `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const singleLanes = (count) => Array.from({ length: count }, (_, index) => [index]);
/// ```
fn single_lanes(count: usize) -> Arc<[Vec<usize>]> {
    // What:     `let mut lanes: Vec<Vec<usize>> = Vec::new()` starts an empty growable list of lanes, `mut` says the
    //           loop below may push into it, and `Vec::new()` is the empty constructor.
    // Why:      One lane is added for each item, so the count of lanes starts at nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lanes: number[][] = [];
    // ```
    let mut lanes: Vec<Vec<usize>> = Vec::new();
    // What:     `for index in 0..count` walks the counts from zero up to but not including `count`; a range is the
    //           language's counted loop.
    // Why:      Each item is given the index of itself alone.
    for index in 0..count {
        // What:     `lanes.push(vec![index])` adds one lane holding this index, and `vec![index]` is a list of one.
        // Why:      A lane of one item never makes that item wait for another one of the same lane.
        lanes.push(vec![index]);
    }
    // What:     `Arc::from(lanes)` wraps the list in one shared, fixed-length list, and this is the tail, so it is the
    //           answer.
    // Why:      Every task of the run is handed the same lanes, which is what `Arc` is for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lanes;
    // ```
    return Arc::from(lanes);
}

/// What:
///  `struct AskGit` is the work of one item:
///  it puts one question to real Git and answers what Git printed,
///  and it holds the Git context the step runs under plus the folder of the repository it asks.
///  `GitContext` and `PathBuf` are owned values,
///  whose siblings `&GitContext` and `&Path` are borrowed.
/// Why:
///  The item travels into a task of the runtime,
///  which needs its own values (`'static`),
///  so the context and the path are owned here rather than borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskGit = { context: GitContext; directory: string };
/// ```
struct AskGit {
    /// What:
    ///  `context: GitContext` is the program's record of where real Git stands and what its configuration says,
    ///  and `GitContext` is the owned form whose sibling `&GitContext` borrows it.
    /// Why:
    ///  The awaited Git step takes this context by reference,
    ///  and the item owns it so a task of the runtime may hold it.
    context: GitContext,
    /// What:
    ///  `directory: PathBuf` is the repository folder the question is asked in,
    ///  and `PathBuf` is the owned path whose siblings are `&Path` (borrowed) and `String` (text only).
    /// Why:
    ///  The run outlives the call that made the fixtures,
    ///  so the item keeps its own copy of the path.
    directory: PathBuf,
}

impl OrderedAwaitingWork<u64, Option<String>> for AskGit {
    /// What:
    ///  `fn run<'a>(&'a self, index, item, say)` is what one item does:
    ///  it answers a future of one optional text,
    ///  boxed and pinned so the runner may hold it on the heap,
    ///  and `'a` is the lifetime of everything it borrows from the item.
    ///  The siblings a reader might expect for the answer are `String` (a present text) and `Result<String, _>` (a
    ///  failure to say with).
    /// Why:
    ///  `Option<String>` is the answer this run reports per item,
    ///  because a question that failed leaves no text to report and no failure of the run:
    ///  the control asserts on the answers,
    ///  so a refusal from Git has to be visible as "no answer".
    fn run<'a>(
        &'a self,
        _index: usize,
        _item: &'a u64,
        _say: LinesToTheConsumer<Option<String>>,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>> {
        // What:     `Box::pin(async move { .. })` puts the future on the heap and pins it there, so the runner can keep
        //           it while it may be moved around; `async move` lets the future take its own copies of what it reads.
        // Why:      The runner holds this future in a task of the runtime, and a future it had borrowed could not
        //           outlive the item.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (async () => { /* ...body below... */ })();
        // ```
        return Box::pin(async move {
            // What:     `let request: GitRequest = GitRequest::new(path, &["rev-parse", "--show-toplevel"])` builds
            //           the one Git command this item runs; the `&[...]` borrows the literal list of words read-only.
            // Why:      `rev-parse --show-toplevel` prints the repository's top folder, which the control compares
            //           with the fixture's own path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const request = new GitRequest(self.directory, ['rev-parse', '--show-toplevel']);
            // ```
            let request: GitRequest =
                GitRequest::new(self.directory.as_path(), &["rev-parse", "--show-toplevel"]);
            // What:     `let output = run_git_awaiting(&self.context, &request).await.ok()?;` asks Git and awaits its
            //           end on the runtime; the two `&` borrow the values read-only, `.await` gives control back while
            //           the child runs, `.ok()` drops the error into an `Option`, and the `?` returns "no answer" from
            //           the future when the step failed.
            // Why:      This is the whole point of the awaited form: the Git step holds no thread of the blocking pool
            //           while it runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const output = await runGitAwaiting(self.context, request); if (output === undefined) return undefined;
            // ```
            let output = crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting(
                &self.context,
                &request,
            )
            .await
            .ok()?;
            // What:     `Some(..)` is the present branch of `Option`, which wraps the text Git printed, and this is the
            //           future's tail, so the value is its answer.
            // Why:      The item answered its question, and the control reads that answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return String(output.stdout).trim();
            // ```
            return Some(
                String::from_utf8_lossy(output.stdout.as_slice())
                    .trim()
                    .to_string(),
            );
        });
    }
}

/// What:
///  `struct SeenAnswers` is the consumer of the run's events:
///  it keeps one answer for each item that ended,
///  in the order the ends arrived.
///  `Vec<String>` is a growable list of owned texts;
///  `#[derive(Default)]` gives it the empty list to start from.
/// Why:
///  The control's whole assertion is on the answers of the items,
///  so the consumer keeps exactly those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenAnswers = { answers: string[] }; // starts as []
/// ```
#[derive(Default)]
struct SeenAnswers {
    /// What:
    ///  `answers: Vec<String>` holds one text per item that ended,
    ///  and `String` is an owned text whose sibling `&str` borrows the bytes.
    /// Why:
    ///  The control reads these answers after the run ended,
    ///  so it owns them.
    answers: Vec<String>,
}

impl OrderedEvents<Option<String>> for SeenAnswers {
    /// What:
    ///  `fn on_event(&mut self, event)` reads one event of the run:
    ///  a beginning,
    ///  a line said while the item works,
    ///  or the end of an item with its answer.
    ///  `&mut self` borrows the consumer so the event may be written into it.
    /// Why:
    ///  Only an ended item has an answer,
    ///  so the control keeps the text of `Event::End` and of nothing else.
    fn on_event(
        &mut self,
        event: Event<'_, Option<String>>,
    ) {
        // What:     `if let Event::End(_index, answer) = event` reads only the ending variant of the three, and
        //           `answer` is the item's own `Option<String>`.
        // Why:      A beginning and a line said carry no answer, so the control skips them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind !== 'end') return;
        // ```
        if let Event::End(_index, answer) = event {
            // What:     `answer.unwrap_or_else(|| return String::from("no answer"))` takes the text when the item
            //           answered and builds the words "no answer" when it did not; `String::from` makes an owned text
            //           out of the literal.
            // Why:      A question Git refused must be visible in the control's own words rather than as a missing
            //           entry that the comparison could not show.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.answers.push(answer ?? 'no answer');
            // ```
            self.answers
                .push(answer.unwrap_or_else(|| return String::from("no answer")));
        }
    }
}

/// What:
///  The control:
///  an item itself may await a Git child,
///  which is why this awaited form of the runner exists beside the blocking one.
/// Why:
///  A job of the blocking pool cannot await anything,
///  so a Git step taken from a job holds that thread for as long as Git runs;
///  an item of this run awaits the same step instead,
///  and every item's answer is the repository folder the child printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fixture('parallel-runner-awaiting-git');
/// const repo = repository(root, 'repo');
/// const seen = await runOrderedAwaitingOnTheRuntime({ items: [0,0,0,0], lanes, workers: 4, work: askGit, onEvent });
/// assert.equal(seen.answers, Array(4).fill(repo));
/// ```
#[test]
fn an_item_may_await_a_git_child() {
    // What:     `fixture("parallel-runner-awaiting-git")` makes this control's own folder under the fixture root,
    //           which the test thread removes when the test ends.
    // Why:      A fixture of its own keeps this control's repository apart from every other test's.
    let root: PathBuf = fixture("parallel-runner-awaiting-git");
    // What:     `repository(root.as_path(), "repo")` makes one Git repository inside that folder, and `as_path()`
    //           borrows the folder as a path.
    // Why:      The Git question needs a repository to answer about.
    let repo: PathBuf = repository(root.as_path(), "repo");
    // What:     `Arc::new(AskGit { .. })` shares one item's work with every task of the run, and `repo.clone()` is a
    //           second owned copy of the path for the item.
    // Why:      Four items run beside each other and each needs the work; the control keeps its own `repo` to compare
    //           the answers with.
    let work: Arc<AskGit> = Arc::new(AskGit {
        context: git_context(),
        directory: repo.clone(),
    });
    // What:     `SeenAnswers::default()` starts the consumer with no answers.
    // Why:      The run writes into it.
    let mut seen: SeenAnswers = SeenAnswers::default();
    // What:     `let finished: Result<(), OrderedRunError> = run_on_runtime(run_ordered_awaiting_on_the_runtime(..))`
    //           builds the run and awaits it on this process's runtime; `OrderedRunError` is the enum of every way a
    //           run can fail.
    // Why:      `ITEMS` items over `ITEMS` lanes with `ITEMS` workers puts every item in flight at once, which is the
    //           state the control is about.
    let finished: Result<(), OrderedRunError> = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        run_ordered_awaiting_on_the_runtime(OrderedRunOfAwaitingOwned {
            items: Arc::from(vec![0; ITEMS]),
            lanes: single_lanes(ITEMS),
            workers: ITEMS,
            work,
            on_event: &mut seen,
        }),
    )
    // What:     `.expect("the runtime")` unwraps the runtime's own answer and panics with those words when the
    //           runtime refused to run the work.
    // Why:      A refusal here is the control's own setup failing, not the code under test.
    .expect("the runtime");
    // What:     `.expect("the run finished")` unwraps the run's answer.
    // Why:      A run that failed has no answers to compare.
    finished.expect("the run finished");
    // What:     `let expected: String = repo.display().to_string()` writes the repository's path as text.
    // Why:      `git rev-parse --show-toplevel` prints the folder as text, and a path is not text on every system.
    let expected: String = repo.display().to_string();
    // What:     `assert_eq!(seen.answers, vec![expected; ITEMS], "..")` compares the answers with `ITEMS` copies of
    //           that text, and the message says what a mismatch means.
    // Why:      Every item must have been answered by the Git child it awaited.
    assert_eq!(
        seen.answers,
        vec![expected; ITEMS],
        "every item is answered by the Git child it awaited"
    );
    // What:     `remove(root.as_path())` deletes the fixture folder and waits, within a bound, while it still gains
    //           entries.
    // Why:      The control's own folder must not outlive it.
    remove(root.as_path());
}
