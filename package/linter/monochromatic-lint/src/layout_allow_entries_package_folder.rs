//! What:
//!  The package folder a list is read against,
//!  with the answers a line may ask of it:
//!  the longest name it holds and whether one of its folders holds a module file.
//! Why:
//!  A list of thousands of lines asks the same two questions over and over,
//!  so each answer belongs to the folder and is read at most once,
//!  and the counters the cost controls read sit beside the answers they count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class PackageFolder {
//!   #longest?: number;
//!   constructor(readonly path: Path) {}
//!   get longestName() { return (this.#longest ??= longestNameIn(this.path)); }
//! }
//! ```

/// Import the cells and the map that keep one answer per folder.
use std::cell::{
    OnceCell,
    RefCell,
};
/// Import the map that holds one answer per folder a line names.
use std::collections::BTreeMap;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The package folder a list is read against,
///  with the one answer about the longest name it holds,
///  read at most once however many lines ask for it.
/// Why:
///  A six-word `file-uses` line asks how long the longest name in the package folder is,
///  and a dead key line whose edited text is such a line asks the same question:
///  listing the folder once per line cost a list of 1,000 such lines 175 times the previous release's time
///  where the folder holds 5,000 entries (measured on 2026-11-27),
///  so the answer belongs to the folder and not to the line.
///  A list whose lines never ask reads the folder not at all.
///  One refusal also asks whether the folder it names holds a module file,
///  and a dead line whose edited text is such a line asks it once per line:
///  that answer is kept per folder as well,
///  because a list names one folder many times
///  (measured on 2026-11-28:
///  400 such lines over a folder of 20,000 files cost 5.4 s where the folder was listed per line).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PackageFolder {
///   #longest?: number;
///   constructor(readonly path: Path) {}
///   get longestName() { return (this.#longest ??= longestNameIn(this.path)); }
/// }
/// ```
pub(crate) struct PackageFolder<'base> {
    /// The folder every listed path is read back against.
    path: &'base Path,
    /// The length of the longest name the folder holds,
    /// once a line asks for it.
    longest_name: OnceCell<Option<usize>>,
    /// Whether each folder a line names holds a module file,
    /// once that line asks.
    module_file: RefCell<BTreeMap<PathBuf, bool>>,
}

/// What:
///  The package folder,
///  and the answers it gives about its own names.
/// Why:
///  A caller makes one of these for one list and passes it to every line it reads,
///  so the folder is listed once and never once per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageFolder = (base: Path) => new PackageFolder(base);
/// ```
impl<'base> PackageFolder<'base> {
    /// Build the reader of one package folder,
    /// which lists it only when a line asks.
    pub(crate) fn at(path: &'base Path) -> PackageFolder<'base> {
        return PackageFolder {
            path,
            longest_name: OnceCell::new(),
            module_file: RefCell::new(BTreeMap::new()),
        };
    }

    /// The folder every listed path is read back against.
    pub(crate) fn path(&self) -> &'base Path {
        return self.path;
    }

    /// The length in bytes of the longest name the folder holds,
    /// or nothing when it cannot be read.
    pub(crate) fn longest_name(&self) -> Option<usize> {
        // What: the answer this folder already gave, if any line asked before.
        // Why: a folder named twice is one question, and its names do not change while a list is read.
        if let Some(answer) = self.longest_name.get() {
            return *answer;
        }
        // What: the longest name the folder holds, asked of the file system once.
        // Why: the listing must not repeat for the second line that asks.
        let answer: Option<usize> = longest_name_in(self.path);
        let _ = self.longest_name.set(answer);
        return answer;
    }

    /// Whether a folder holds a module file,
    /// answered once for each folder a list names.
    /// Why:
    ///  A refusal for a folder whose name holds whitespace asks this of the folder it names,
    ///  and every dead line whose edited text is such a line asks it again:
    ///  listing the folder once per line cost a list of 400 such lines 5.4 s over 20,000 files (measured 2026-11-28),
    ///  where the folder holds the same files for every line of the list.
    ///  The answer belongs to the folder,
    /// so the first line that names it lists it and every later line reads that answer.
    pub(crate) fn holds_a_module_file(
        &self,
        folder: &Path,
    ) -> bool {
        // What: the answer this list already has for this folder, if any line asked before.
        // Why: a folder named twice is one question, and the files it holds do not change while a list is read.
        if let Some(answer) = self.module_file.borrow().get(folder) {
            return *answer;
        }
        // What: whether the folder holds a module file, asked of the file system once.
        // Why: the walk must not repeat for the second line that names the same folder.
        let answer: bool = holds_a_module_file(folder);
        self.module_file
            .borrow_mut()
            .insert(folder.to_path_buf(), answer);
        return answer;
    }
}

/// What:
///  The length in bytes of the longest name a folder holds,
///  or nothing when the folder cannot be read.
/// Why:
///  A name of the package folder is the longest first folder a name beside a gap can have,
///  and the reader asks about a name whose first folder is longer than every one of them for nothing:
///  no folder of the package can be called it.
///  A name that is not valid UTF-8 is counted as the lossy spelling of it,
///  which is longer than the file system's name,
///  so the bound is looser than it could be and never skips a name a folder could be called.
///  Nothing is read when the folder cannot be listed,
///  and then every name is offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longestNameIn = (folder) => {
///   try { return Math.max(0, ...readdirSync(folder).map((one) => Buffer.byteLength(one))) } catch { return undefined }
/// }
/// ```
fn longest_name_in(folder: &Path) -> Option<usize> {
    // What: one listing of a folder, which a control counts.
    // Why: the answer is one per list, so a control that counts listings holds a reader that asks the folder again for every line.
    #[cfg(test)]
    counted_work::note_folder_listing();
    // What: the names the folder holds, or nothing when it cannot be read.
    // Why: a folder that cannot be listed gives no bound, and every name must then be offered.
    let entries: std::fs::ReadDir = std::fs::read_dir(folder).ok()?;
    let mut longest: usize = 0;
    for entry in entries.flatten() {
        // What: the name as one text, which is what the file system compares a folder's name with.
        // Why: the byte length of that text is the length a name of the folder has.
        let length: usize = entry.file_name().to_string_lossy().len();
        if length > longest {
            longest = length;
        }
    }
    return Some(longest);
}

/// What:
///  Whether a folder holds a module file,
///  which is what a loop of files inside it is made of.
/// Why:
///  The refusal for a folder whose name holds whitespace offers two edits:
///  rename the folder,
///  or untangle the loop of files inside it,
///  and a folder that holds no module file has no loop to untangle.
///  A `.rs` file is what a module file is,
///  and a folder that cannot be listed holds none the rules could read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAModuleFile = (folder) => {
///   try { return readdirSync(folder).some((one) => one.endsWith('.rs')) } catch { return false }
/// }
/// ```
fn holds_a_module_file(folder: &Path) -> bool {
    // What: one listing of a folder for a module file, which a control counts.
    // Why: the answer is kept per folder and list, so a control that counts listings holds a reader that asks the folder again for every line.
    #[cfg(test)]
    counted_work::note_module_file_listing();
    // What: the names the folder holds, or nothing when it cannot be read.
    // Why: a folder no reader can list holds no module file that any check would read.
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    for entry in entries.flatten() {
        // What: the name of one entry, which is a module file exactly when it ends in `.rs`.
        // Why: both places a module lives (`x.rs` and `x/mod.rs`) end in that extension.
        let name: std::ffi::OsString = entry.file_name();
        let extension: Option<&std::ffi::OsStr> = Path::new(&name).extension();
        if let Some(extension) = extension {
            if extension == "rs" {
                return true;
            }
        }
    }
    return false;
}

/// Counters of the names one list read asked the file system about,
///  for the cost controls;
///  the full block is the top doc of `layout_allow_entries_counted_work.rs`.
#[cfg(test)]
#[path = "layout_allow_entries_package_folder_counted_work.rs"]
pub(crate) mod counted_work;
