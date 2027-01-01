//! What:
//!  Runs staging commands one after another on one queue.
//! Why:
//!  Native Git takes the shared index's `index.lock` for `git add`,
//!  and a forwarded index writer that finds a foreign lock ends as native Git does,
//!  so two adds of disjoint paths still must not overlap each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staging: StagingQueue = { tail: Promise.resolve() };
//! await runInStagingOrder({ queue: staging, command: async () => {} });
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::future::Future;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use tokio::sync::Mutex;

/// What:
///  The turn lock that runs staging commands one at a time.
/// Why:
///  The TypeScript queue chains one promise tail per staging command;
///  an async mutex is the same single-owner handoff and drops its guard when a staging command returns or panics,
///  releasing the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagingQueue = { tail: Promise<void> };
/// ```
#[derive(Debug)]
pub struct StagingQueue {
    /// Held for the duration of one staging command.
    turn: Mutex<()>,
}

/// What:
///  Construct an empty staging queue.
/// Why:
///  A scenario creates one queue before starting its staging commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue: StagingQueue = { tail: Promise.resolve() };
/// ```
impl Default for StagingQueue {
    /// What:
    ///  Build a queue whose first staging command can start immediately.
    /// Why:
    ///  The TypeScript initial tail is an already resolved promise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { tail: Promise.resolve() }
    /// ```
    fn default() -> Self {
        return Self {
            turn: Mutex::new(()),
        };
    }
}

/// What:
///  This `impl` block gives `StagingQueue` its constructor,
///  `new`,
///  which starts one empty staging queue with a fresh turn lock.
/// Why:
///  callers name one constructor instead of spelling the mutex field,
///  and a finished queue starts with no turn held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new StagingQueue()
/// ```
impl StagingQueue {
    /// What:
    ///  Build an empty staging queue.
    /// Why:
    ///  Callers name one constructor instead of spelling the mutex field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const queue: StagingQueue = { tail: Promise.resolve() };
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }
}

/// What:
///  Run one staging command after the previous staging command settled.
/// Why:
///  Every staging command awaits the shared turn,
///  so two `git add` invocations never overlap their index lock,
///  and a command that throws still releases the next turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const previous = queue.tail;
/// const turn = Promise.withResolvers<void>();
/// queue.tail = turn.promise;
/// await previous;
/// using _released = { [Symbol.dispose]() { turn.resolve(); } };
/// await command();
/// ```
pub async fn run_in_staging_order<F, T>(
    queue: &StagingQueue,
    command: F,
) -> T
where
    F: Future<Output = T>,
{
    let _turn = queue.turn.lock().await;
    return command.await;
}
