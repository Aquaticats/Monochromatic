//! What:
//!  A thread of the ceiling that is reused by the next location read once its job ends.
//! Why:
//!  A commit asks for the location many times in one command;
//!  starting a new thread for every read cost about thirty threads for one commit.
//!  One idle thread is handed the next read,
//!  and a read that outlasts the ceiling leaves its
//!  busy thread behind and the next read starts a fresh one,
//!  so a mount that stopped answering
//!  still blocks no later read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const value = workWithinOnReusableThread(ceiling, job);
//! ```

use std::sync::{
    Mutex,
    OnceLock,
    mpsc,
};
use std::thread;
use std::time::Duration;

/// The job one read hands to a worker thread.
type Job = Box<dyn FnOnce() + Send>;
/// The worker's inbox.
type Worker = mpsc::Sender<Job>;

/// The idle workers of this process.
static IDLE_WORKERS: OnceLock<Mutex<Vec<Worker>>> = OnceLock::new();

/// What:
///  Run `job` on an idle ceiling thread or a fresh one and wait for it no longer than `ceiling`.
/// Why:
///  Every read of one command shares the thread of the last read when it is idle,
///  and a read that gave no answer leaves its worker busy and is not reused.
pub(crate) fn work_within_reusing_an_idle_thread<Value, JobFn>(
    ceiling: Duration,
    job: JobFn,
) -> Option<Value>
where
    Value: Send + 'static,
    JobFn: FnOnce() -> Value + Send + 'static,
{
    let idle: &Mutex<Vec<Worker>> = IDLE_WORKERS.get_or_init(|| return Mutex::new(Vec::new()));
    let reused: Option<Worker> = idle
        .lock()
        .ok()
        .and_then(|mut workers| return workers.pop());
    let worker: Worker = match reused {
        Some(worker) => worker,
        None => {
            let (worker, inbox): (Worker, mpsc::Receiver<Job>) = mpsc::channel();
            let spawned = thread::Builder::new()
                .name(String::from("bounded-work"))
                .spawn(move || {
                    while let Ok(next) = inbox.recv() {
                        next();
                    }
                });
            if spawned.is_err() {
                return None;
            }
            worker
        }
    };
    let (sender, receiver): (mpsc::Sender<Value>, mpsc::Receiver<Value>) = mpsc::channel();
    let run: Job = Box::new(move || {
        let _sent = sender.send(job());
    });
    if worker.send(run).is_err() {
        return None;
    }
    return match receiver.recv_timeout(ceiling) {
        Ok(value) => {
            if let Ok(mut workers) = idle.lock() {
                workers.push(worker);
            }
            Some(value)
        }
        Err(_) => None,
    };
}
