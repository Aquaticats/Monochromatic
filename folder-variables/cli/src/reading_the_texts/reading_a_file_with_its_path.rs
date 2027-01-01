//! What:
//! Reads one JSONC file from disk and turns its failures into lines for the person.
//! Why:
//! An unreadable file and a broken file both need the path and the reason.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readFileSync } from 'node:fs';
//! ```

/// Import the file functions of the standard library.
/// What:
/// `fs::read_to_string` reads a file into a text,
/// and `fs::metadata` not here.
/// Why:
/// Both files are read whole and are small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import file kind checks.
/// What:
/// `Path::is_file` asks whether a path is a regular file.
/// Its sibling `exists` also counts folders and devices.
/// Why:
/// A folder named `.folder-variables.jsonc` is no project file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::path::Path;

/// Import the placed tree.
/// What:
/// `place` and `PlacedValue` are the JSONC tree with line numbers.
/// Why:
/// Every caller of this module validates that tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { place, type PlacedValue } from './placed_jsonc';
/// ```
use crate::reading_the_texts::placed_jsonc::{
    PlacedValue,
    place,
};

/// What:
/// A file that could not be read or parsed.
/// Why:
/// The sentence already names the path and the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FileProblem { constructor(readonly line: string) {} }
/// ```
#[derive(Clone, Debug)]
pub struct FileProblem {
    /// The complete sentence for the person.
    pub line: String,
}

/// What:
/// What reading a file gave.
/// Why:
/// `Missing` is told apart from a broken file,
/// because a missing allowed file is not a mistake in its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadOutcome = { kind: 'read'; tree: PlacedValue } | { kind: 'missing' } | { kind: 'problem'; problem: FileProblem };
/// ```
#[derive(Clone, Debug)]
pub enum ReadOutcome {
    /// The file was read and parsed.
    Read {
        /// The placed tree.
        tree: PlacedValue,
    },
    /// There is no file at that path.
    Missing,
    /// The file exists but cannot be read or parsed.
    Problem {
        /// The sentence for the person.
        problem: FileProblem,
    },
}

/// What:
/// Reads one JSONC file.
/// Why:
/// Every caller needs the same sentences for a missing,
/// unreadable or broken file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlaced(path: string): ReadOutcome
/// ```
pub fn read_placed(path: &Path) -> ReadOutcome {
    let source: String = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return ReadOutcome::Missing,
        Err(error) => {
            return ReadOutcome::Problem {
                problem: FileProblem {
                    line: format!("cannot read {}: {error}", path.display()),
                },
            };
        }
    };
    return match place(&source) {
        Ok(tree) => ReadOutcome::Read {
            tree,
        },
        Err(problem) => ReadOutcome::Problem {
            problem: FileProblem {
                line: format!(
                    "{}: line {}: {}",
                    path.display(),
                    problem.line,
                    problem.message
                ),
            },
        },
    };
}

/// What:
/// Whether a path holds a regular file.
/// Why:
/// Finding a project file walks upwards and only a real file counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAFile = (path: string) => statSync(path, { throwIfNoEntry: false })?.isFile() === true;
/// ```
pub fn is_a_file(path: &Path) -> bool {
    return fs::metadata(path).is_ok_and(|metadata| return metadata.is_file());
}
