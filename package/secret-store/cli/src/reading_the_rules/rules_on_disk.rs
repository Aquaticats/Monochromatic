//! What:
//! The rules file,
//! read again only when it has changed.
//! Why:
//! A change counts at once,
//! and a request does not have to wait for reading and checking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class RulesOnDisk { current(): Rules }
//! ```

/// What:
/// Files.
/// `File` is an open one.
/// Why:
/// The marks and the text have to come from the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::File;

/// What:
/// Reading.
/// Why:
/// `Read` makes `read_to_string` available on an open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fileHandle.readFile()`.
/// ```
use std::io::Read;

/// What:
/// The numbers that Linux keeps about a file.
/// Why:
/// They tell whether it is still the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::os::unix::fs::MetadataExt;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The path is kept for as long as the service runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Sharing a value between threads.
/// `Arc` counts the owners of a value,
/// and `Mutex` lets one thread at a time look at one.
/// `MutexGuard` is the permission to look.
/// Why:
/// Many requests ask for the rules at the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
};

/// What:
/// The rules and what can be wrong with them.
/// Why:
/// They are kept until the file changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake, Rules } from './rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::{
    Mistake,
    Rules,
};

/// What:
/// What tells one state of a file from another.
/// Why:
/// `secret` replaces the file as a whole,
/// so the inode,
/// which is the number of a file on its disk,
/// is a new one each time.
/// The other marks notice a change by another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Marks = { inode: number; size: number; changed: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Marks {
    /// The number of the file on its disk.
    inode: u64,
    /// Its length.
    size: u64,
    /// The second of its last change.
    changed_seconds: i64,
    /// The part of that second.
    changed_nanoseconds: i64,
}

/// What:
/// What reading the file gave.
/// `Arc` lets a request keep using the rules it started with.
/// Why:
/// Mistakes are kept as well,
/// so a broken file is not read again for every request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = Rules | Mistake[];
/// ```
pub type Outcome = Result<Arc<Rules>, Vec<Mistake>>;

/// What:
/// The rules file and what it held last.
/// Why:
/// There is one of these for the whole service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RulesOnDisk { #path; #home; #last; }
/// ```
pub struct RulesOnDisk {
    /// Where the file is.
    path: PathBuf,
    /// The folder that `~/` stands for.
    home: String,
    /// What the file held when it had these marks.
    last: Mutex<Option<(Marks, Outcome)>>,
}

/// What:
/// Asking for the rules.
/// Why:
/// It is the only question there is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RulesOnDisk { /* ... */ }
/// ```
impl RulesOnDisk {
    /// What:
    /// Names the file.
    /// It is read at the first question.
    /// Why:
    /// The file may still be written when the service starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(path: string, home: string)
    /// ```
    pub fn new(
        path: PathBuf,
        home: String,
    ) -> RulesOnDisk {
        return RulesOnDisk {
            path,
            home,
            last: Mutex::new(None),
        };
    }

    /// What:
    /// The rules as they are now.
    /// Why:
    /// The marks are taken from the open file.
    /// If another one takes its place right after that,
    /// the next question notices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// current(): Rules // throws Mistake[]
    /// ```
    pub fn current(&self) -> Outcome {
        let mut file: File = match File::open(&self.path) {
            Ok(file) => file,
            Err(cause) => return Err(self.cannot_read(&cause)),
        };
        let marks: Marks = match file.metadata() {
            Ok(details) => Marks {
                inode: details.ino(),
                size: details.size(),
                changed_seconds: details.mtime(),
                changed_nanoseconds: details.mtime_nsec(),
            },
            Err(cause) => return Err(self.cannot_read(&cause)),
        };
        // What:
        // `lock` waits until no other thread looks at the value.
        // It fails if one of them crashed while looking,
        // and `into_inner` takes the value anyway.
        // Why:
        // The value is replaced in one step,
        // so a crash cannot leave half of one behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let last = this.#last;
        // ```
        let mut last: MutexGuard<'_, Option<(Marks, Outcome)>> =
            self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((known_marks, outcome)) = last.as_ref()
            && *known_marks == marks
        {
            return outcome.clone();
        }
        let mut source: String = String::new();
        if let Err(cause) = file.read_to_string(&mut source) {
            return Err(self.cannot_read(&cause));
        }
        let outcome: Outcome = match Rules::read(&source, &self.home) {
            Ok(rules) => Ok(Arc::new(rules)),
            Err(mistakes) => Err(mistakes),
        };
        *last = Some((marks, outcome.clone()));
        return outcome;
    }

    /// What:
    /// The one mistake that a file has which cannot be read.
    /// Why:
    /// It is told like any other,
    /// so nothing else has to know about it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #cannotRead(cause: Error): Mistake[]
    /// ```
    fn cannot_read(
        &self,
        cause: &std::io::Error,
    ) -> Vec<Mistake> {
        return vec![Mistake {
            place: String::from("rules.jsonc"),
            problem: format!("cannot read {}: {cause}", self.path.display()),
        }];
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rules_on_disk.unit.test.ts
/// ```
#[cfg(test)]
#[path = "rules_on_disk_tests.rs"]
mod tests;
