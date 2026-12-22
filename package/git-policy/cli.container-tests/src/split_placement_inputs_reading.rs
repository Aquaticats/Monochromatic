//! What:
//!  The records and constants every reading of the crate split's rounds shares,
//!  and the guard that turns a refused predicate into a red round reading.
//! Why:
//!  The rounds,
//!  placement checks and source readers pass one context,
//!  one source record and one reading shape between each other instead of
//!  each defining its own copies.
//!  The paths and words are the plan's own data and must not drift.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-reading.ts
//! ```

/// Import serialization and deserialization for the shared reading records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import the ordered map type for source texts keyed by path.
/// `BTreeMap` is the sibling of `HashMap`:
/// it keeps keys sorted so printed and
/// stored output does not depend on hash iteration order.
use std::collections::BTreeMap;
/// Import `PathBuf` for the repository root and source paths.
/// `PathBuf` owns the path where `Path` is only a borrowed view,
/// because the context outlives the call that reads its root.
use std::path::PathBuf;

//region What one round's reading is

/// What:
///  What one predicate read,
///  in the noun its line prints it as.
/// Why:
///  A count of zero is what a predicate that reached nothing reports,
///  and the command reads it as a failure rather than as a round that is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadReading = { count: number; noun: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadReading {
    /// How many files,
    /// entries or folders the predicate read.
    pub count: usize,
    /// The word printed beside the count:
    /// `source files`,
    /// `files`,
    /// `file` or `entry`.
    pub noun: String,
}

/// What:
///  One round's answer:
///  which round,
///  what it is called,
///  whether the tree reads
///  it done,
///  how much it read and why.
/// Why:
///  `tool_failure` is kept apart from a finding because a tool that could not
///  answer is a different refusal from a tree that answered "not done".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RoundReading = {
///   number: number;
///   round: string;
///   done: boolean;
///   read: ReadReading;
///   reason: string;
///   toolFailure?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundReading {
    /// The round's number in the plan's order.
    pub number: usize,
    /// The round's branch name,
    /// which the printed line uses.
    pub round: String,
    /// Whether the tree reads this round done.
    pub done: bool,
    /// What the predicate read.
    pub read: ReadReading,
    /// Why the line reads as it does.
    pub reason: String,
    /// What the predicate's tool refused,
    /// absent when no tool failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_failure: Option<String>,
}

/// What:
///  What every predicate is told:
///  the repository root to read and the program
///  the repository linter is found by.
/// Why:
///  The root is an input so planted controls read a fixture tree rather than
///  this checkout,
///  and a person can point the command at another copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadingContext = { root: string; lintProgram?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingContext {
    /// Repository root every path of the tree is resolved against.
    pub root: PathBuf,
    /// Program name or path of the repository linter,
    /// which only the linter's
    /// round starts.
    pub lint_program: Option<String>,
}

impl ReadingContext {
    /// What:
    ///  Build a context for one repository root with no linter program named.
    /// Why:
    ///  Most readers need only the root and should not write a `None` field by
    ///  hand in every fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readingContext(root: string): ReadingContext { return { root }; }
    /// ```
    pub fn new(root: impl Into<PathBuf>) -> Self {
        return Self {
            root: root.into(),
            lint_program: None,
        };
    }

    /// What:
    ///  Name the linter program this context hands round two.
    /// Why:
    ///  The linter round is the one predicate that starts a program,
    ///  and its tests inject a stand-in path instead of the real linter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// context.lintProgram = program;
    /// ```
    pub fn with_lint_program(
        mut self,
        program: impl Into<String>,
    ) -> Self {
        self.lint_program = Some(program.into());
        return self;
    }
}

/// What:
///  Every file of the program crate's source tree,
///  with the Rust sources' text,
///  so the round predicates read the tree once.
/// Why:
///  Every path is a `PathBuf` because the walk,
///  the text map and every file
///  comparison share owned paths;
///  the texts are kept in a sorted map so lookup
///  is deterministic and costs one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSources = {
///   files: readonly string[];
///   sources: readonly string[];
///   texts: ReadonlyMap<string, string>;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CrateSources {
    /// Absolute paths of every file under `src`,
    /// where the wait ledger and its
    /// guard are found by name.
    pub files: Vec<PathBuf>,
    /// Absolute paths of the Rust sources,
    /// in sorted path order.
    pub sources: Vec<PathBuf>,
    /// Each source's text,
    /// keyed by its absolute path,
    /// read once.
    pub texts: BTreeMap<PathBuf, String>,
}

/// What:
///  Which kind of value a guarded predicate threw.
/// Why:
///  The TypeScript guard records only whether `Error.isError` accepted the
///  thrown value;
///  a Rust caller states which arm it caught.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadingThrown = 'Error' | 'value that is no Error';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingThrown {
    /// The predicate threw an Error-like value.
    Error,
    /// The predicate threw a value that is no Error.
    NonError,
}

//endregion What one round's reading is

//region Where the plan's goals are written down

/// What:
///  The plan's placement data:
///  the crate,
///  target folder and file name every
///  module of the crate goes to.
/// Why:
///  It is read as a goal and never as a status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_DATA = 'doc/planning/cli-git-source-layout-groups.json';
/// ```
pub const PLACEMENT_DATA: &str = "doc/planning/cli-git-source-layout-groups.json";

/// What:
///  The program crate's own name in the placement data,
///  which every other crate of the split is a library beside.
/// Why:
///  The crate name is spelled once so no round compares a literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_CRATE = 'cli';
/// ```
pub const PROGRAM_CRATE: &str = "cli";

/// What:
///  The words both rounds that read a lift end every line with:
///  the facts of the plan's stand-alone test that no reading of files answers.
/// Why:
///  The same sentence names what the reading did not prove in every round
///  that reads a lifted library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREAD_LIFT = 'it does not read whether the package builds, ...';
/// ```
pub const UNREAD_LIFT: &str = "it does not read whether the package builds, lints and passes its tests from its own manifest, nor whether its README states its job without naming the wrapper";

/// What:
///  The library of test helpers step 9 lifts.
/// Why:
///  The plan names this library in its step 9 sentence and the round reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_FOLDERS_LIBRARY = 'disposable-test-folders';
/// ```
pub const TEST_FOLDERS_LIBRARY: &str = "disposable-test-folders";

/// What:
///  The folder under `package/<job>` where the plan puts every library's crate.
/// Why:
///  Every lifted-library path is built from this one segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CORE_RUST_FOLDER = 'core-rust';
/// ```
pub const CORE_RUST_FOLDER: &str = "core-rust";

/// What:
///  The prefix every crate of this repository shares.
/// Why:
///  A library's package name is built from the prefix and its job name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_NAME_PREFIX = 'monochromatic-';
/// ```
pub const PACKAGE_NAME_PREFIX: &str = "monochromatic-";

/// What:
///  The program crate's own package name.
/// Why:
///  The plan's data calls the crate `cli`,
///  while manifests and tests name the
///  package by this spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_PACKAGE = 'monochromatic-git-policy-cli';
/// ```
pub const PROGRAM_PACKAGE: &str = "monochromatic-git-policy-cli";

/// What:
///  The package folder whose sources,
///  manifest and allow lists the predicates
///  read.
/// Why:
///  Every repository-relative path of the program crate starts with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_FOLDER = 'package/git-policy/cli';
/// ```
pub const PACKAGE_FOLDER: &str = "package/git-policy/cli";

/// What:
///  The program crate's own manifest,
///  which step 11 keeps as what is left of
///  the program.
/// Why:
///  Round 13 reads this manifest and the test-target lookup names the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_MANIFEST = `${PACKAGE_FOLDER}/Cargo.toml`;
/// ```
pub const PROGRAM_MANIFEST: &str = "package/git-policy/cli/Cargo.toml";

/// What:
///  The file-loop allow list,
///  which round 3 empties of `file-uses` entries.
/// Why:
///  The round reads this path's text from the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_RULE_ALLOW_LIST = `${PACKAGE_FOLDER}/layout-allow-list/file-rule.txt`;
/// ```
pub const FILE_RULE_ALLOW_LIST: &str = "package/git-policy/cli/layout-allow-list/file-rule.txt";

/// What:
///  The folder,
///  link and file-list allow list,
///  which round 9 empties.
/// Why:
///  The rounds that read the folder and link lists share this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_RULE_ALLOW_LIST = `${PACKAGE_FOLDER}/layout-allow-list/folder-rule.txt`;
/// ```
pub const FOLDER_RULE_ALLOW_LIST: &str = "package/git-policy/cli/layout-allow-list/folder-rule.txt";

/// What:
///  The entry name a file loop is written as in the file-loop allow list,
///  which round 3 deletes the last of.
/// Why:
///  The round searches for this word rather than repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_USES_ENTRY = 'file-uses';
/// ```
pub const FILE_USES_ENTRY: &str = "file-uses";

/// What:
///  The folder holding the ledger that counts test waits still given no bound,
///  which round 12 empties.
/// Why:
///  One ledger file per source folder lets two rounds pay different folders
///  without touching one file;
///  the guard reads every file of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNBOUNDED_WAIT_LEDGER_FOLDER = 'test_waits_not_yet_bounded';
/// ```
pub const UNBOUNDED_WAIT_LEDGER_FOLDER: &str = "test_waits_not_yet_bounded";

/// What:
///  The guard that reads that ledger.
/// Why:
///  Its presence is what makes an empty ledger a reading rather than a missing
///  file,
///  so the round asks for it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_GUARD = 'every_test_wait_is_bounded_tests.rs';
/// ```
pub const WAIT_GUARD: &str = "every_test_wait_is_bounded_tests.rs";

/// What:
///  The repository linter's own configuration,
///  which round 2 hands it so the
///  exemptions are the project's.
/// Why:
///  The linter round passes the configuration path to its program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINT_CONFIGURATION = 'monochromatic-lint.config.jsonc';
/// ```
pub const LINT_CONFIGURATION: &str = "monochromatic-lint.config.jsonc";

/// What:
///  The file names an index file carries,
///  which a re-export belongs in and
///  which round 6 leaves alone.
/// Why:
///  The round checks the same three names in every folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_FILE_NAMES = ['mod.rs', 'lib.rs', 'main.rs'] as const;
/// ```
pub const INDEX_FILE_NAMES: &[&str] = &["mod.rs", "lib.rs", "main.rs"];

//endregion Where the plan's goals are written down

/// What:
///  Run one predicate and turn a refusal into a red round reading naming
///  what could not be read.
/// Why:
///  One predicate that cannot read the tree answers a red reading with its own
///  tool failure,
///  so it never ends the other twelve rounds.
///  The Rust closure reports `ReadingThrown::Error` or `ReadingThrown::NonError`
///  because Rust has no single thrown-value channel like JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function guarded({ number, round, read }): Promise<RoundReading> {
///   try { return await read(); }
///   catch (error) {
///     return {
///       number, round, done: false,
///       read: { count: 0, noun: 'entries' },
///       reason: 'the predicate could not read the tree',
///       toolFailure: Error.isError(error)
///         ? 'the predicate threw an Error'
///         : 'the predicate threw a value that is no Error',
///     };
///   }
/// }
/// ```
pub fn guarded<Read>(
    number: usize,
    round: &str,
    read: Read,
) -> RoundReading
where
    Read: FnOnce() -> Result<RoundReading, ReadingThrown>,
{
    // The predicate's own answer, when it could read the tree.
    match read() {
        Ok(found) => return found,
        Err(failure) => {
            // The TypeScript message differs only by whether the thrown value
            // was an Error; the caller already chose the matching arm.
            let thrown: &str = match failure {
                ReadingThrown::Error => "the predicate threw an Error",
                ReadingThrown::NonError => "the predicate threw a value that is no Error",
            };
            return RoundReading {
                number,
                round: round.to_string(),
                done: false,
                read: ReadReading {
                    count: 0,
                    noun: "entries".to_string(),
                },
                reason: "the predicate could not read the tree".to_string(),
                tool_failure: Some(thrown.to_string()),
            };
        }
    }
}
