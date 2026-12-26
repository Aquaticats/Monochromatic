//! What:
//!  A counting directory watch factory for checking how many watches stay open.
//! Why:
//!  A long wait must keep at most one watch open and close it before looking again.

use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_directory_watch::DirectoryWatch;
use std::future::Future;
use std::pin::Pin;
use std::sync::{
    Arc,
    Mutex,
};

/// Counters of opened watches and looks at the slots.
pub struct WatchState {
    /// Watches currently open.
    pub open: usize,
    /// Most watches open at one time.
    pub most_open: usize,
    /// Number of looks that created a watch.
    pub looks: usize,
}

/// One counting watch whose close decrements the open count.
pub struct CountingWatch {
    state: Arc<Mutex<WatchState>>,
}

impl DirectoryWatch for CountingWatch {
    fn changed(&mut self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        return Box::pin(std::future::pending::<()>());
    }

    fn close(&mut self) {
        let mut state = self.state.lock().expect("watch state lock");
        state.open = state.open.saturating_sub(1);
    }
}

/// Builds a watch factory that updates the shared counters.
pub fn counting_factory(state: Arc<Mutex<WatchState>>) -> impl Fn(&str) -> Box<dyn DirectoryWatch> {
    return move |_directory: &str| -> Box<dyn DirectoryWatch> {
        let mut locked = state.lock().expect("watch state lock");
        locked.looks += 1;
        locked.open += 1;
        if locked.open > locked.most_open {
            locked.most_open = locked.open;
        }
        return Box::new(CountingWatch {
            state: Arc::clone(&state),
        });
    };
}
