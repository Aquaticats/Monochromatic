//! The background threads that draw large pictures ahead of time.
//!
//! What:
//!     `Bench` is the queue of views still to draw and the list of finished pictures,
//!     and `work` is the loop each background thread runs to draw from that queue.
//! Why:
//!     Drawing a large picture takes long enough that the game must do it away from the frame,
//!     then pick up finished pictures on later frames.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Bench { jobs: Mutex<[jobs, stop]>; more: Condvar; done: Mutex<Made[]> }
//! // function work(bench: Bench): void
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     `make` and `Made` from `drawn_picture`,
///     and the standard thread and mutex primitives `Arc`,
///     `Condvar` and `Mutex`.
/// Why:
///     The worker loop pulls a view and a side length from the shared queue,
///     draws that picture,
///     and pushes the result into the shared list of finished pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { make, type Made } from './drawn_picture';
/// ```
use super::*;

/// What the threads work on,
/// and what they have done.
#[derive(Default)]
pub(super) struct Bench {
    /// What:
    ///     `jobs` holds the pending `(view, side)` pairs and a stop flag that tells the threads to finish.
    /// Why:
    ///     All worker threads share one queue and check the same stop flag under one lock.
    pub(super) jobs: Mutex<(Vec<(usize, usize)>, bool)>,
    /// What:
    ///     `more` is the condition variable the workers wait on when the queue is empty.
    /// Why:
    ///     A worker sleeps without using processor time until the game pushes a new job or asks it to stop.
    pub(super) more: Condvar,
    /// What:
    ///     `done` holds the pictures the workers have finished but the game has not picked up yet.
    /// Why:
    ///     The frame loop takes one finished picture at a time without waiting for a drawing to end.
    pub(super) done: Mutex<Vec<Made>>,
}
/// What:
///     `fn work` is the loop of one background drawing thread.
///     It lowers its processor priority on Linux,
///     then waits for queued jobs and draws each picture until the stop flag is set.
/// Why:
///     Large pictures are useful but not urgent,
///     so they must give way to the game's main work and leave when the resource is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function work(bench: Bench): void {
///   const all = bake.models.all();
///   while (true) {
///     const job = takeJobOrStop(bench);
///     if (!job) return;
///     const made = make(all, job.view, job.side);
///     bench.done.lock().push(made);
///   }
/// }
/// ```
pub(super) fn work(bench: &Bench) {
    // Last in line for the processor.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
    }
    let all = bake::models::all();
    loop {
        let mut jobs = bench.jobs.lock().expect("the close-up job queue lock is only held while taking or adding a job");
        let (view, side) = loop {
            if jobs.1 {
                return;
            }
            match jobs.0.pop() {
                Some(j) => break j,
                None => jobs = bench.more.wait(jobs).expect("the close-up job queue lock is only held while taking or adding a job"),
            }
        };
        drop(jobs);
        let made = make(&all, view, side);
        bench.done.lock().expect("the finished close-up queue lock is only held while adding a picture").push(made);
    }
}
