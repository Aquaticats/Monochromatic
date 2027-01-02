#![allow(dead_code)]
//! What:
//!     Stops a test's local HTTP stand-in when it goes out of scope.
//! Why:
//!     Every stand-in test file kept the same `Drop` body;
//!     it stands here once.

/// Stop the stand-in's accept loop and join its thread when the stand-in drops.
macro_rules! stop_the_test_server_on_drop {
    () => {
        impl Drop for TestServer {
            fn drop(&mut self) {
                self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(handle) = self.handle.take() {
                    let _ = handle.join();
                }
            }
        }
    };
}
pub(crate) use stop_the_test_server_on_drop;
