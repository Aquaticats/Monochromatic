//! What:
//!  Completes one future on the caller's tokio runtime,
//!  in place on a multi-thread runtime,
//!  on a fresh current-thread runtime otherwise.
//! Why:
//!  Blocking on a runtime handle inside its own worker panics or stalls,
//!  and sync callers need the same supervisor without writing a runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await future;
//! ```

/// Import the future trait.
use std::future::Future;
/// Import the runtime handle and its flavor check.
use tokio::runtime::{
    Handle,
    RuntimeFlavor,
};

/// What:
///  Completes one future on the current runtime or a disposable one.
/// Why:
///  Every synchronous bounded-tool entry shares one safe bridge to the async supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// blockOn(future);
/// ```
pub fn run_future_to_completion<F>(future: F) -> F::Output
where
    F: Future + Send,
    F::Output: Send,
{
    match Handle::try_current() {
        Ok(handle) => {
            if handle.runtime_flavor() == RuntimeFlavor::MultiThread {
                return tokio::task::block_in_place(|| {
                    return handle.block_on(future);
                });
            }
            return std::thread::scope(|scope| {
                let joined = scope.spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .expect("the bounded tool runtime builds");
                    return runtime.block_on(future);
                });
                return joined.join().expect("the bounded tool runtime thread ends");
            });
        }
        Err(_) => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the bounded tool runtime builds");
            return runtime.block_on(future);
        }
    }
}
