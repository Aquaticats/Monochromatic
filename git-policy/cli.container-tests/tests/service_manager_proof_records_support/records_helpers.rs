//! What:
//!  Disposable folders,
//!  recording printer and sleeper,
//!  and placeholder normalization for the service-manager proof replays.
//! Why:
//!  Every replay writes only under the crate build directory,
//!  captures printed lines and waits without touching host state,
//!  and normalizes only the captured placeholder fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! mkdtempSync(join(scratchParent, name)); const lines = []; const calls = [];
//! ```

use crate::support::string_list;
use git_policy_cli_container_tests::service_manager_proof_context::{
    ProofPrinter,
    ProofSleeper,
};
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::Duration;

/// Unique counter for disposable test folders.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// What:
///  `DisposableFolder` is a uniquely named folder under the crate target folder.
/// Why:
///  Tests write generated unit files and machine identity files in a disposable folder removed on drop,
///  never in the host temporary or user state.
pub struct DisposableFolder {
    /// Absolute path of this test's folder.
    path: PathBuf,
}

impl DisposableFolder {
    /// What:
    ///  `new` creates a unique folder for one named test.
    /// Why:
    ///  Concurrent tests share the build folder and must not share a folder.
    pub fn new(name: &str) -> Self {
        let base: PathBuf =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/service-manager-proof-tests");
        fs::create_dir_all(base.as_path()).expect("fixture base is creatable");
        let count: u64 = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let folder: PathBuf = base.join(format!("{name}-{}-{count}", std::process::id()));
        fs::create_dir_all(folder.as_path()).expect("fixture folder is creatable");
        return Self {
            path: folder,
        };
    }

    /// Borrow the folder path.
    pub fn path(&self) -> &Path {
        return self.path.as_path();
    }
}

impl Drop for DisposableFolder {
    /// What:
    ///  `drop` removes the folder and everything under it.
    /// Why:
    ///  A passing or failing test leaves no fixture behind.
    fn drop(&mut self) {
        let removed = fs::remove_dir_all(self.path.as_path());
        if let Err(_error) = removed {
            // Nothing may panic in drop after the test already reported.
        }
    }
}

/// What:
///  `RecordedOutput` collects printed lines and error lines from a proof context.
/// Why:
///  The captured TypeScript outcomes hold console lines and console errors separately.
#[derive(Clone, Default)]
pub struct RecordedOutput {
    /// Ordinary report lines in call order.
    pub lines: Rc<RefCell<Vec<String>>>,
    /// Error lines in call order.
    pub errors: Rc<RefCell<Vec<String>>>,
}

impl RecordedOutput {
    /// Borrow the current ordinary lines.
    pub fn line_values(&self) -> Vec<String> {
        return self.lines.borrow().clone();
    }

    /// Borrow the current error lines.
    pub fn error_values(&self) -> Vec<String> {
        return self.errors.borrow().clone();
    }
}

/// What:
///  `RecordingPrinter` pushes lines into a shared `RecordedOutput`.
/// Why:
///  Tests compare the proof's printed report with the captured TypeScript run.
pub struct RecordingPrinter {
    /// Where lines and errors are collected.
    record: RecordedOutput,
}

impl RecordingPrinter {
    /// Build a printer writing into the given record.
    pub fn new(record: &RecordedOutput) -> Self {
        return Self {
            record: record.clone(),
        };
    }
}

impl ProofPrinter for RecordingPrinter {
    /// Push one ordinary line.
    fn line(
        &mut self,
        text: &str,
    ) {
        self.record.lines.borrow_mut().push(text.to_owned());
    }

    /// Push one error line.
    fn error(
        &mut self,
        text: &str,
    ) {
        self.record.errors.borrow_mut().push(text.to_owned());
    }
}

/// What:
///  `RecordingSleeper` records wait durations instead of sleeping.
/// Why:
///  Captured retry and desktop-read waits run without wall time or host load.
#[derive(Clone, Default)]
pub struct RecordingSleeper {
    /// Waited durations in call order.
    pub durations: Rc<RefCell<Vec<Duration>>>,
}

impl RecordingSleeper {
    /// Borrow the recorded durations.
    pub fn values(&self) -> Vec<Duration> {
        return self.durations.borrow().clone();
    }
}

impl ProofSleeper for RecordingSleeper {
    /// Record one requested wait.
    fn sleep(
        &mut self,
        duration: Duration,
    ) {
        self.durations.borrow_mut().push(duration);
    }
}

/// What:
///  `normalize_text` replaces the derived container name and scratch path with placeholders.
/// Why:
///  Those are the only fields the captured corpus normalized.
pub fn normalize_text(
    text: &str,
    container: &str,
    scratch: &Path,
) -> String {
    let scratch_text: String = scratch.to_string_lossy().into_owned();
    let with_scratch: String = text.replace(scratch_text.as_str(), "<scratch>");
    return with_scratch.replace(container, "<container>");
}

/// Normalize one full command word array.
pub fn normalize_command(
    words: &[String],
    container: &str,
    scratch: &Path,
) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for word in words {
        output.push(normalize_text(word.as_str(), container, scratch));
    }
    return output;
}

/// Normalize every string in a line list.
pub fn normalize_lines(
    lines: &[String],
    container: &str,
    scratch: &Path,
) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for line in lines {
        output.push(normalize_text(line.as_str(), container, scratch));
    }
    return output;
}

/// Prepend the implied `podman` program word to a captured argument array.
pub fn expected_full_commands(expected: &Value) -> Vec<Vec<String>> {
    let mut commands: Vec<Vec<String>> = Vec::new();
    for command in expected.as_array().expect("expected command list") {
        let mut words: Vec<String> = vec![String::from("podman")];
        words.extend(string_list(command));
        commands.push(words);
    }
    return commands;
}
