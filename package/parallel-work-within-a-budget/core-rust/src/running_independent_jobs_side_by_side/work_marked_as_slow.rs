//! What:
//!  The mark that says a task does work nobody waits for.
//! Why:
//!  A lane of slow work starts its jobs in many places,
//!  and a job must know whose it is without every caller on the way naming it.

tokio::task_local! {
    // Whether this task is slow work, so every blocking job it asks for takes a slow place.
    static SLOW_WORK: ();
}

/// What:
///  Runs `future` as slow work:
///  every blocking job it asks for takes a place slow work may take.
/// Why:
///   The lane's storage looks and its handlers ask through the same blocking pool,
///   so one place kept free of them must hold for every job the lane starts and not only the ones that name the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await slowWork.run(() => future);
/// ```
pub async fn run_as_slow_work<F: std::future::Future>(future: F) -> F::Output {
    return SLOW_WORK.scope((), future).await;
}

/// Whether the current task is slow work.
pub(super) fn is_slow_work() -> bool {
    return SLOW_WORK.try_with(|_| ()).is_ok();
}
