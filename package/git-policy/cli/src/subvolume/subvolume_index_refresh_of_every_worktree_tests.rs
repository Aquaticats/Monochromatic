//! The claim one index rewrite takes:
//! a rewrite the report gave up on does not run when the pool's next thread finds it queued,
//! and one that took the claim first makes the report say its result is not known.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_runner_on_the_runtime::LinesToTheConsumer;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::{
    let_threads_start_again,
    refuse_threads_again,
    run_the_body_where_no_thread_can_start,
};

/// What:
///  A rewrite the report gave up on does not run afterwards,
///  although the pool had already queued it and its next thread runs what it queued.
/// Why:
///  The pool queues a job before it asks for a thread (`tokio-1.54.1/src/runtime/blocking/pool.rs`,
/// `spawn_task`),
/// so a report that says "given up on before it could start,
/// so those stay as they were" is only true
///  when the queued job finds the claim taken and does nothing.
///  That claim is the process's bound on blocking jobs (`blocking_jobs_within_the_budget.rs`):
/// it takes one claim on the closure it queues,
/// before that closure's first effect,
///  and takes the same claim when it answers that no thread could start the job.
///  The control lets the pool start a thread again and waits for a job it asks for after the queued one,
/// so the queued rewrite gets its turn before this control asserts that it did nothing:
///  the pool's queue is one queue whose back is pushed to and whose front is popped,
/// so a job asked for later runs later,
///  and `TOKIO_UNSTABLE_SHARDED_BLOCKING_QUEUE`,
/// read by `sharded_blocking_queue_default` in `tokio-1.54.1/src/runtime/builder.rs`,
/// is the only thing that would make it shards,
///  which this crate never sets.
/// The control runs in a child whose process limit is one,
/// because only a refused thread start queues a job this way.
#[test]
fn an_index_rewrite_reported_as_never_started_does_not_run_afterwards() {
    // The body refuses every thread of the process it runs in, so it belongs to the child alone (issue 6496),
    // which this helper starts and never runs in this process.
    run_the_body_where_no_thread_can_start(
        module_path!(),
        "an_index_rewrite_reported_as_never_started_does_not_run_afterwards",
        || {
            // A runtime with workers of its own, built while a thread may start.
            let_threads_start_again().expect("the process limit rises");
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {}).expect("the runtime");
            // Every thread this process starts is refused now, so the rewrite is queued and cannot start.
            refuse_threads_again().expect("the process limit falls");
            let ran: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let counter: Arc<AtomicUsize> = Arc::clone(&ran);
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |_index: &Path, _tree: &Path, _options: &RefreshOptions<'_>| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    return String::from("rewritten");
                },
            );
            let gave_no_result: Arc<RewritesThatGaveNoResult> =
                Arc::new(RewritesThatGaveNoResult::default());
            let item: RewriteEachIndex = RewriteEachIndex {
                rewrite,
                lock: IndexLock::Acquire,
                hash_length: Some(20),
                flushes_to_disk: false,
                gave_no_result: Arc::clone(&gave_no_result),
            };
            let target: IndexTarget = IndexTarget {
                index: PathBuf::from("/no/such/index"),
                tree: PathBuf::from("/no/such/tree"),
                references: Vec::new(),
            };
            let (sender, _receiver) = tokio::sync::mpsc::unbounded_channel::<
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::running_jobs_side_by_side::Message<String>,
            >();
            let line: String = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                return item
                    .run(0, &target, LinesToTheConsumer::new(&sender, 0))
                    .await;
            })
            .expect("the runtime");
            assert_eq!(
                gave_no_result.never_started.load(Ordering::SeqCst),
                1,
                "the item says its work was given up on before it could start: {line}"
            );
            assert_eq!(
                ran.load(Ordering::SeqCst),
                0,
                "a rewrite ran although no thread could start: {line}"
            );
            // What:     a thread may start again, and the pool's first new thread runs what it queued.
            // Why:      the job awaited here is queued after the rewrite above and one queue is run front first, so
            //           this job's own run is what proves the queued rewrite had its turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const afterTheQueue = await runOnRuntime(() => runBlockingJobWithinTheBudget(() => {}));
            // ```
            let_threads_start_again().expect("the process limit rises again");
            let after_the_queue: Result<
                Result<(), BlockingJobError>,
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::RuntimeError,
            > = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(
                    || (),
                )
                .await;
            });
            assert!(
                matches!(after_the_queue, Ok(Ok(()))),
                "the job that starts the pool's first thread and runs behind the queued rewrite ran: {after_the_queue:?}"
            );
            assert_eq!(
                ran.load(Ordering::SeqCst),
                0,
                "the rewrite the report gave up on ran afterwards, so the indexes are not as they were: {line}"
            );
        },
    );
}
