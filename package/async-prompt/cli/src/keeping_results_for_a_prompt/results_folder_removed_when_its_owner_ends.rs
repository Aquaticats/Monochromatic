//! What:
//! Owns one prompt's results folder and removes it when its owner ends,
//! including when the owner ends by a panic.
//! Why:
//! The design says the folder is removed when the worker ends;
//! a value that owns the folder and removes it in its drop step removes it on every normal end and every unwinding panic,
//! and an explicit `remove` reports a failure that a drop cannot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_results_for_a_prompt/results_folder_removed_when_its_owner_ends.ts
//! class ResultsFolder {
//!   readonly path: string;
//!   static create(): ResultsFolder;
//!   static createIn(runtimeDirectory: string): ResultsFolder;
//!   writeResult(segmentName: string, text: string): void;
//!   readResults(): Map<string, string>;
//!   remove(): void;
//!   // a finalizer removes the folder when the object is collected
//! }
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` is the standard table of Rust that keeps its keys in sorted order.
/// Its sibling `HashMap` looks a key up faster but forgets the order.
/// Why:
/// `read_results` hands every segment result back in that sorted map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The folder's path is lent to a caller that wants to show or inspect where results live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The owner keeps the folder's path for as long as it lives so it can write there and remove it when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the maker of a prompt's results folder.
/// What:
/// `create_results_folder_in` makes one private folder for one prompt under an existing runtime folder,
/// and `runtime_directory` gives this account's runtime folder from the environment.
/// Why:
/// Both the environment entry point and the direct constructor need the same folder creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createResultsFolderIn, runtimeDirectory } from './where_the_results_folder_of_a_prompt_lives.ts';
/// ```
use crate::keeping_results_for_a_prompt::where_the_results_folder_of_a_prompt_lives::{
    create_results_folder_in,
    runtime_directory,
};

/// Import the reading,
/// writing and removing of results.
/// What:
/// `write_result` writes one result whole by atomic rename,
/// `read_results` reads every result present,
/// and `remove_results_folder` removes the folder and everything inside it.
/// Why:
/// The owner delegates its operations to these functions while it keeps the folder's lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults, removeResultsFolder, writeResult } from './reading_writing_and_removing_results.ts';
/// ```
use crate::keeping_results_for_a_prompt::reading_writing_and_removing_results::{
    read_results,
    remove_results_folder,
    write_result,
};

/// What:
/// One prompt's results folder,
/// removed when this value ends.
/// Why:
/// The worker holds this value while it runs,
/// so the folder lives exactly as long as the worker,
/// and a worker ended by a panic still drops it and removes the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ResultsFolder {
///   private readonly folderPath: string;
///   private removed = false;
/// }
/// ```
pub struct ResultsFolder {
    /// Where the results files live.
    path: PathBuf,
    /// Whether the folder has already been removed,
    /// so drop does not try again after an explicit removal.
    removed: bool,
}

/// What:
///  The methods that make and explicitly remove one prompt's results folder.
/// Why:
///  The worker creates the folder at the start of a prompt and removes it when the prompt ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ResultsFolder { static create(): ResultsFolder; remove(): void }
/// ```
impl ResultsFolder {
    /// What:
    /// Makes one results folder for this prompt under the runtime folder named by the environment.
    /// Why:
    /// This is what the worker calls at the start of a prompt.
    /// When `XDG_RUNTIME_DIR` is unset,
    /// empty or relative,
    /// or the folder it names is unusable,
    /// it returns a failure and makes no folder,
    /// rather than guessing a shared place for results.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(): ResultsFolder {
    ///   const runtime = runtimeDirectory();
    ///   if (runtime === undefined) throw new Error('XDG_RUNTIME_DIR is not set or relative');
    ///   return ResultsFolder.createIn(runtime);
    /// }
    /// ```
    pub fn create() -> Result<ResultsFolder, String> {
        // What:
        // `runtime_directory()` returns the runtime folder path wrapped in `Option`.
        // `let Some(folder_path) = ... else` takes the path out and returns a failure when it is absent.
        // Why:
        // Without a usable runtime variable there is no private place the design allows for results.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runtime = runtimeDirectory();
        // if (runtime === undefined) throw new Error('...');
        // ```
        let Some(folder_path) = runtime_directory() else {
            // `missing_runtime_message` names the Windows variables on Windows and the XDG variable on Unix.
            let missing_runtime_message: &str = if cfg!(windows) {
                "neither an absolute XDG_RUNTIME_DIR nor an absolute TEMP or TMP is set, so no results folder was made"
            } else {
                "XDG_RUNTIME_DIR is unset, empty or not an absolute path, so no results folder was made"
            };
            return Err(String::from(missing_runtime_message));
        };
        // `ResultsFolder::create_in(&folder_path)` makes the folder under that runtime folder;
        // `&folder_path` lends the path to the call.
        return ResultsFolder::create_in(&folder_path);
    }

    /// What:
    /// Makes one results folder inside the runtime folder the caller gives.
    /// Why:
    /// Tests and callers that already have a runtime folder path can make a results folder without reading the environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static createIn(runtimeDirectory: string): ResultsFolder {
    ///   const folderPath = createResultsFolderIn(runtimeDirectory);
    ///   return new ResultsFolder(folderPath);
    /// }
    /// ```
    pub fn create_in(runtime_directory: &Path) -> Result<ResultsFolder, String> {
        // What:
        // `create_results_folder_in` makes the private folder and returns its path as a `Result`;
        // the `?` after it returns a failure from this function at once.
        // Why:
        // The folder is made before the owner value exists to take responsibility for removing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderPath = createResultsFolderIn(runtimeDirectory);
        // ```
        let folder_path: PathBuf = create_results_folder_in(runtime_directory)?;
        // What:
        // `Ok(ResultsFolder { path: folder_path, removed: false })` builds the owner value
        // and wraps it in the success variant of `Result`.
        // Why:
        // From this point on, the folder is removed when the value is dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ResultsFolder(folderPath);
        // ```
        return Ok(ResultsFolder {
            path: folder_path,
            removed: false,
        });
    }

    /// What:
    /// Takes over a results folder that another step already created at `path`.
    /// `PathBuf` owns the folder path so the owner can remove it on drop;
    /// its sibling `&Path` would only lend a path that could vanish before the owner ends.
    /// Why:
    /// `async-prompt start` creates the prompt's folder before it leaves the worker,
    /// and the worker adopts that same folder so it is removed when the worker ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromExistingPath(path: string): ResultsFolder {
    ///   return new ResultsFolder(path);
    /// }
    /// ```
    pub fn from_existing_path(path: PathBuf) -> ResultsFolder {
        // What:
        // The struct literal wraps the owned path with `removed: false`.
        // Why:
        // From this point on the worker owns the folder's lifetime and removes it when dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ResultsFolder(path);
        // ```
        return ResultsFolder {
            path,
            removed: false,
        };
    }

    /// What:
    /// Borrows the folder's path for a caller that wants to inspect or show it.
    /// Why:
    /// A worker paints its results knowing where the folder is,
    /// and tests check the real folder's path and mode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.folderPath; }
    /// ```
    pub fn path(&self) -> &Path {
        // What:
        // `&self.path` borrows the path field as a `&Path`.
        // Why:
        // The caller looks at the path without taking it out of the owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.folderPath;
        // ```
        return &self.path;
    }

    /// What:
    /// Writes one segment's result text into the folder whole.
    /// Why:
    /// The worker calls this as each slow segment finishes,
    /// and a reader sees no result or the whole new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeResult(segmentName: string, text: string): void {
    ///   writeResult(this.folderPath, segmentName, text);
    /// }
    /// ```
    pub fn write_result(
        &self,
        segment_name: &str,
        text: &str,
    ) -> Result<(), String> {
        // `write_result` writes the result under this owner's folder path.
        return write_result(&self.path, segment_name, text);
    }

    /// What:
    /// Reads every result present in the folder into a map by segment name.
    /// Why:
    /// The shell draws whatever results have arrived so far,
    /// and a reader that starts before any result exists gets an empty map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readResults(): Map<string, string> {
    ///   return readResults(this.folderPath);
    /// }
    /// ```
    pub fn read_results(&self) -> BTreeMap<String, String> {
        // `read_results` scans this owner's folder and returns the results found.
        return read_results(&self.path);
    }

    /// What:
    /// Removes the folder now and reports a failure that a drop cannot report.
    /// Why:
    /// A worker that knows it is ending can learn whether removal failed;
    /// the drop step still removes the folder if no explicit call was made or if removal fails here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(): void {
    ///   if (this.removed) return;
    ///   removeResultsFolder(this.folderPath);
    ///   this.removed = true;
    /// }
    /// ```
    pub fn remove(&mut self) -> Result<(), String> {
        // If the folder was already removed, removing it again has nothing left to do.
        if self.removed {
            return Ok(());
        }
        // What:
        // `remove_results_folder(&self.path)` removes the folder and gives back a `Result`.
        // Why:
        // Only a successful removal lets the drop step skip trying again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = removeResultsFolder(this.folderPath);
        // ```
        let result: Result<(), String> = remove_results_folder(&self.path);
        // `result.is_ok()` is true when the removal succeeded and did not return an error string.
        if result.is_ok() {
            self.removed = true;
        }
        // `return result;` hands the success or failure to the caller.
        return result;
    }
}

/// What:
///  The release step that removes the folder whenever its owner value leaves scope.
/// Why:
///  Every early return,
///  error and unwinding panic must still leave no results folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no direct TS equivalent; a finalizer removes the folder when the object is collected
/// ```
impl Drop for ResultsFolder {
    /// What:
    /// Removes the results folder when the owner value leaves scope,
    /// including while a panic unwinds the stack.
    /// Why:
    /// The design says the folder is removed when its owner ends,
    /// and an unwinding panic,
    /// an early return and an ordinary end all drop this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer removes the folder when the object is collected
    /// ```
    fn drop(&mut self) {
        // A folder already removed by `remove` needs no work here.
        if self.removed {
            return;
        }
        // Mark it removed before trying so a failure during unwinding cannot recurse into drop.
        self.removed = true;
        // What:
        // `remove_results_folder(&self.path)` removes the folder;
        // `let _ = ...` discards its failure because a drop step cannot return one,
        // and a failed cleanup must not panic during another panic.
        // Why:
        // The owner is ending, so it tries once to leave no results folder behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(this.folderPath, { recursive: true, force: true }); } catch {}
        // ```
        let _ = remove_results_folder(&self.path);
    }
}
