//! What:
//!  The record a run keeps of the write it is inside when that write is never ended:
//! which landing's folder holds the step file,
//! the detail that says what the write does,
//! and the step file that tells waiting clients what the service is stuck in.
//! Why:
//!  The plan puts it in the basic tools,
//!  which this folder is
//!  (`doc/planning/cli-git-source-layout.md`,
//!  "a small \"current step\" record in the basic tools that the runner writes and the service reads"),
//!  and the runner and the service are both above those tools,
//!  so neither has to name the other to say what it is inside
//!  (`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
//!  question 5).
//!  A record defined beside `GitContext` would make the folder that starts Git use the folder that lands,
//!  which lands in turn uses.
//!  The detail of the next write is a fact of the task that is writing,
//! so it stays a task-local in this file,
//! and a `&GitContext` never has to be written to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CurrentStepRecord = { directory?: string };
//! using step = record.enter(commandText); // writes the step file until the guard is dropped
//! ```

/// The detail of the next write,
/// and the guard that clears it.
/// A small text file read without ever waiting on a named pipe.
use crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// The thread-local slot that holds the detail of the next write.
use std::cell::RefCell;
/// A write of one whole file by a rename.
use std::io::Write;
/// The folder the step file is written in,
/// and the file's path.
use std::path::{
    Path,
    PathBuf,
};
/// The moment a step began,
/// in milliseconds.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// The file that names the write the landing thread is inside.
pub const STEP_FILE: &str = "step";

/// Milliseconds since 1970,
/// or zero when the clock is before it.
///  `u128` is an unsigned 128-bit integer,
/// whose sibling `u64` wraps around in the year 584942417355;
/// the step file holds this value in decimal,
/// and the reader subtracts it from another.
pub fn now_millis() -> u128 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_millis(),
        Err(_before_the_epoch) => 0,
    };
}

tokio::task_local! {
    /// What the landing knows about the next write that is never ended,
    /// for as long as that knowledge holds.
    static THE_NEXT_WRITE: RefCell<Option<String>>;
}

/// What:
///  Where the landing a run serves writes the step it is inside.
///  `PathBuf` is an owned filesystem path of raw OS bytes,
///  whose borrowed sibling is `&Path`;
/// the record owns its folder because it travels with the run's context.
/// Why:
///   The runner asks this value whether the step it is about to start is never ended,
///  and where to announce it,
///  so the answer travels with the run instead of being read from whichever task asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CurrentStepRecord = { directory?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CurrentStepRecord {
    /// The folder the step file lives in;
    ///  none when this run is not a landing.
    directory: Option<PathBuf>,
}

/// The record's own steps.
impl CurrentStepRecord {
    /// What:
    ///  The record of a run that is not a landing.
    /// Why:
    ///   Every command outside the commit service answers nothing here,
    ///  so a step it starts is never waited for without a bound and no file is written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const record: CurrentStepRecord = { directory: undefined };
    /// ```
    pub fn nothing() -> CurrentStepRecord {
        return CurrentStepRecord {
            directory: None,
        };
    }

    /// What:
    ///  The record of the landing that writes its step file into `directory`.
    /// Why:
    ///   The landing is the one operation that waits for a write it cannot end,
    ///  so it is the one run whose record names a folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const record: CurrentStepRecord = { directory };
    /// ```
    pub fn in_the_landing_at(directory: PathBuf) -> CurrentStepRecord {
        return CurrentStepRecord {
            directory: Some(directory),
        };
    }

    /// What:
    ///  Whether this run is a landing,
    ///  where a step is never ended.
    /// Why:
    ///   A step that cannot be run twice is waited for without a bound on a landing and left running elsewhere,
    ///  and this answer is what tells the two apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const onALanding = record.directory !== undefined;
    /// ```
    pub fn on_a_landing(&self) -> bool {
        return self.directory.is_some();
    }

    /// What:
    ///  Record that this step is inside one that is never ended,
    /// until the guard is dropped;
    /// nothing on a run that is not a landing.
    /// Why:
    ///   Only the landing holds the service up,
    ///  so only its steps are recorded,
    ///  and the detail of the next write is read from the task that writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// using step = record.enter(commandText);
    /// ```
    pub fn enter(
        &self,
        command: &str,
    ) -> Option<StepGuard> {
        let directory: &PathBuf = self.directory.as_ref()?;
        let detail: Option<String> = the_next_write();
        let file: PathBuf = directory.join(STEP_FILE);
        let record: String = format!(
            "{}\n{}\n{}\n",
            now_millis(),
            one_line(command),
            detail.as_deref().map_or_else(String::new, one_line)
        );
        // What: `.ok()` turns "there is no record" and "the record cannot be read" into nothing.
        // Why:  a step inside a step (a Git command during the update of the index) has to give the outer record back.
        //  The steps of a landing run one inside another and never side by side, so the last one in is the first one out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const around = existsSync(file) ? readPlainText(file) : undefined;
        // ```
        let around: Option<String> = read_plain_text(file.as_path()).ok();
        // A step that cannot be recorded is still run; the clients just are not told about it.
        let _recorded = publish(file.as_path(), record.as_str());
        return Some(StepGuard {
            file,
            around,
        });
    }
}

/// What:
///  Run `body` with no detail of a next write,
///  which a landing does for the whole of one landing.
/// Why:
///   The detail belongs to the landing that is running,
///  so a landing starts with none and everything it calls on that task shares the one slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theNextWrite.run(undefined, body);
/// ```
pub fn with_the_next_write_named<Output>(body: impl FnOnce() -> Output) -> Output {
    return THE_NEXT_WRITE.sync_scope(RefCell::new(None), body);
}

/// What:
///  `with_the_next_write_named` for a body a caller holds as a function and its arguments.
/// Why:
///   A landing started from a named function passes the two,
///  and this shape keeps the one closure in this file beside the slot it fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theNextWrite.run(undefined, () => body(arguments));
/// ```
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "`tokio::task::LocalKey::sync_scope` accepts only a callable with no arguments, and it must carry the arguments and the function; see package/git-policy/cli/doc/closure-lint-suppressions.md"
    )
)]
pub fn with_the_next_write_named_with<Arguments, Output>(
    arguments: Arguments,
    body: fn(Arguments) -> Output,
) -> Output {
    // The arguments wait in an `Option`: the slot's callable takes none of its own.
    let mut waiting: Option<Arguments> = Some(arguments);
    return THE_NEXT_WRITE.sync_scope(RefCell::new(None), move || {
        let Some(carried) = waiting.take() else {
            unreachable!("the slot's callable runs once")
        };
        return body(carried);
    });
}

/// What:
///  `with_the_next_write_named` for a body that awaits.
/// Why:
///   A landing that runs as a task can move between worker threads at every await,
///  so its slot has to travel with the task and not with the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await theNextWrite.run(undefined, future);
/// ```
pub async fn with_the_next_write_named_awaiting<Output>(
    future: impl std::future::Future<Output = Output>
) -> Output {
    return THE_NEXT_WRITE.scope(RefCell::new(None), future).await;
}

/// What:
///  What the landing knows about the next write,
///  for the record `enter` writes and for the words of a stuck write.
/// Why:
///   A read outside the slot answers nothing,
///  as a landing that named no detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const detail = theNextWrite.getStore();
/// ```
fn the_next_write() -> Option<String> {
    // What: the slot's value, or nothing where this code runs in no landing's slot at all.
    // Why:  `try_with` answers a private error type for a missed slot, and a read outside the slot means "no detail".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const detail = theNextWrite.getStore();
    // ```
    let written: Option<Option<String>> = THE_NEXT_WRITE.try_with(read_next_write).ok();
    return written.flatten();
}

/// Clears the detail when the work it describes is over.
pub struct DetailGuard;

/// Clears the detail of the next write when its guard is dropped.
impl Drop for DetailGuard {
    /// Clears the stored detail of the next write on this thread.
    fn drop(&mut self) {
        let _cleared: Option<()> = THE_NEXT_WRITE.try_with(clear_next_write).ok();
    }
}

/// What:
///  Say what the write that follows does,
/// for as long as the guard lives;
/// the words of a stuck write carry it.
/// Why:
///   A person who reads that the service is stuck in a command also reads what that command is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using described = detail(text);
/// ```
pub fn detail(text: String) -> DetailGuard {
    if let Ok(slot) = THE_NEXT_WRITE.try_with(pointer_to_the_next_write) {
        // SAFETY: `try_with` ran on this task's own slot and answered a pointer to it; no await separates
        // that call from this write, so the scope that owns the slot is still on this task's stack.
        let _replaced = unsafe { (*slot).borrow_mut().replace(text) };
    }
    return DetailGuard;
}

/// What:
///  Copy the detail the task-local next-write slot holds.
/// Why:
///  `LocalKey::try_with` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNextWrite(slot: RefCell<Option<string>>): Option<string> {
///   return slot.borrow().clone();
/// }
/// ```
fn read_next_write(slot: &RefCell<Option<String>>) -> Option<String> {
    return slot.borrow().clone();
}

/// What:
///  Clear the detail the task-local next-write slot holds.
/// Why:
///  `LocalKey::try_with` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearNextWrite(slot: RefCell<Option<string>>): void {
///   slot.borrow_mut().take();
/// }
/// ```
fn clear_next_write(slot: &RefCell<Option<String>>) {
    let _taken: Option<String> = slot.borrow_mut().take();
}

/// What:
///  Answer the address of the task-local next-write slot.
/// Why:
///  `LocalKey::try_with` asks a named function,
///  and the caller needs the slot after the call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerToTheNextWrite(slot: RefCell<Option<string>>): RefCell<Option<string>> {
///   return slot;
/// }
/// ```
fn pointer_to_the_next_write(slot: &RefCell<Option<String>>) -> *const RefCell<Option<String>> {
    return slot;
}

/// Clears the running step when the write ends,
/// however it ends,
/// and gives back the record of the step around it where there is one.
pub struct StepGuard {
    /// The file that names the step.
    file: PathBuf,
    /// The record of the step this one runs inside,
    ///  and nothing for a step that runs inside none.
    around: Option<String>,
}

/// Restores the outer step record or removes the file when the write ends.
impl Drop for StepGuard {
    /// Gives back the record of the step around this one,
    /// or removes the step file when there is none.
    fn drop(&mut self) {
        // What: `match` runs one branch for a record to give back and the other for none.
        // Why:  the outer step is still under way, with the moment it began.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.around !== undefined) publish(this.file, this.around); else unlinkSync(this.file);
        // ```
        match &self.around {
            Some(record) => {
                let _restored = publish(self.file.as_path(), record.as_str());
            }
            None => {
                let _removed = std::fs::remove_file(self.file.as_path());
            }
        }
    }
}

/// What:
///  Text on one line:
/// the words of `text` joined by single spaces.
/// Why:
///  The step record is a file of lines,
/// so a command or detail with line breaks must not add lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (text: string) => text.split(/\s+/).filter(Boolean).join(' ');
/// ```
pub fn one_line(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// Write `text` to `path` as a complete file or not at all:
/// a rename of a file written beside it.
pub(crate) fn publish(
    path: &Path,
    text: &str,
) -> bool {
    let beside: PathBuf = path.with_extension("tmp");
    let written: bool = match std::fs::File::create(beside.as_path()) {
        Ok(mut file) => file.write_all(text.as_bytes()).is_ok(),
        Err(_refused) => false,
    };
    return written && std::fs::rename(beside.as_path(), path).is_ok();
}

/// The record's controls stay out of the release executable.
#[cfg(test)]
#[path = "current_step_record_tests.rs"]
mod tests;
