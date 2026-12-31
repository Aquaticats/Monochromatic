//! What dropping the playback engine does:
//! ask its worker thread to quit and wait for it,
//! so the AAudio stream the worker owns closes cleanly.
//! It lives in its own file so each engine file stays within the code-line budget.

/// What:
///      `use super::{Command, Engine};`.
///  The parent module's worker-command enum and the engine handle type.
/// Why:
///      The destructor tells the worker to quit and takes the thread handle off the engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command, Engine } from "./engine";
/// ```
use super::{
    Command,
    Engine,
};

/// What:
///      `impl Drop for Engine { ... }`.
///  Implement the `Drop` TRAIT for `Engine`.
///           `Drop` is Rust's DESTRUCTOR trait:
///  its `drop` method runs automatically the
///           moment an `Engine` goes out of scope (when Kotlin's JNI glue frees the handle).
/// Why:
///       Tell the worker to quit and wait for it,
///  so the AAudio stream the worker owns is closed cleanly before the process moves on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { [Symbol.dispose]() { /* send quit, then await worker */ } }
/// ```
impl Drop for Engine {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  The destructor method.
    ///  `&mut self` because tearing the engine down mutates it (it `.take()`s the worker handle out).
    ///  The runtime,
    ///           not your code,
    ///  calls this;
    ///  you never call `drop` by name.
    /// Why:
    ///       Run graceful shutdown at end of the engine's life.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { ... }
    /// ```
    fn drop(&mut self) {
        // What:     `let _ = self.tx.send(Command::Quit);`. `Command::Quit` is the unit
        //           WRAPPER CONSTRUCTOR for the `Quit` variant. `self.tx.send(...)` returns
        //           a `Result`; `let _ =` DISCARDS it (the worker may already be gone).
        // Why:      Ask the worker to break its loop and tear down its owned state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.tx.send({ kind: "quit" }); } catch {}
        // ```
        // A blocked provider has to wake before the worker can receive Quit.
        self.provider_wakeup = None;
        let _ = self.tx.send(Command::Quit);
        // What:     `if let Some(worker) = self.worker.take() { let _ = worker.join(); }`.
        //           `self.worker.take()` MOVES the `JoinHandle` out of the `Option`, leaving
        //           `None` behind and returning the old value (`Some(handle)` or `None`).
        //           `if let Some(worker) = ...` is a one-arm PATTERN MATCH that runs the body
        //           ONLY when the `Option` was `Some`, binding the inner handle to `worker`.
        //           Inside, `worker.join()` BLOCKS until the worker thread finishes and
        //           returns a `Result` (errs if the worker panicked); `let _ =` discards it.
        // Why:      Join exactly once (the `.take()` guarantees it) and wait for the worker
        //           so its AAudio stream is fully closed before we return; a worker panic is
        //           not worth acting on during shutdown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worker = this.worker;
        // this.worker = null;
        // if (worker) {
        //   try { await worker; } catch {} // ignore a worker panic on shutdown
        // }
        // ```
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
