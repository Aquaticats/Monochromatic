//! What:
//!  A directory watch that never reports a change.
//! Why:
//!  Wait tests decide through their injected clock or fallback interval without kernel events.

use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_directory_watch::DirectoryWatch;
use std::future::Future;
use std::pin::Pin;

/// A directory watch whose change future stays pending forever.
pub struct PendingWatch;

impl DirectoryWatch for PendingWatch {
    fn changed(&mut self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        return Box::pin(std::future::pending::<()>());
    }

    fn close(&mut self) {}
}
