//! What:
//!  Every runtime constant the source-folder mover's shared vocabulary holds.
//! Why:
//!  The mover's report writers and allow-list readers must spell the same paths,
//!  markers,
//!  suffixes,
//!  bounds and sentinel descriptions as the TypeScript.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`
//!  and the `NO_FILES_KEPT` sentinel of the folder-keeps module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { OLD_TOP_DOCS_PAGE, NO_FILE_AT_THE_PATH } from './native-source-folder-move-types.ts';
//! ```

/// What:
///  The underscore-separated page path under the crate's root that keeps
///  the top docs of the folder indexes a move replaced.
/// Why:
///  Every move writer and report reader names this one page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OLD_TOP_DOCS_PAGE = 'doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md';
/// ```
pub const OLD_TOP_DOCS_PAGE: &str =
    "doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md";

/// What:
///  The marker the planning data writes as a target for an item a named code change takes away.
/// Why:
///  A row with this target places nothing and must not be refused as stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_REMOVED_ITEM_MARKER = '(removed)';
/// ```
pub const THE_REMOVED_ITEM_MARKER: &str = "(removed)";

/// What:
///  The stem of every TypeScript file of the mover's own family under `bin`.
/// Why:
///  A move leaves these files unrewritten because their examples are their own sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THIS_TOOLS_OWN_FILE_STEM = 'native-source-folder-move';
/// ```
pub const THIS_TOOLS_OWN_FILE_STEM: &str = "native-source-folder-move";

/// What:
///  The file-keyed mover's own unit test file under `bin`.
/// Why:
///  Its fixture strings spell made-up folders,
///  so a folder sweep leaves it alone too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_FILE_KEYED_MOVERS_TEST_FILE = 'native-source-file-move.unit.test.ts';
/// ```
pub const THE_FILE_KEYED_MOVERS_TEST_FILE: &str =
    "native-source-file-move.unit.test.ts";

/// What:
///  How many paths a refusal sentence names before it counts the rest.
/// Why:
///  A long collision list stays readable while still naming five paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PATHS_NAMED_IN_A_REFUSAL = 5;
/// ```
pub const PATHS_NAMED_IN_A_REFUSAL: usize = 5;

/// What:
///  The file suffixes a move reads,
///  in code unit order.
/// Why:
///  A quoted path run ends at a segment carrying one of these suffixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_FILE_SUFFIXES_A_MOVE_READS = ['.json', '.md', '.rs', '.toml', '.txt'] as const;
/// ```
pub const THE_FILE_SUFFIXES_A_MOVE_READS: [&str; 5] = [
    ".json",
    ".md",
    ".rs",
    ".toml",
    ".txt",
];

/// What:
///  The most text one `///` line may carry between its marker and its end,
///  so the whole line stays under 120 characters.
/// Why:
///  The doc wrapper splits a shelf sentence at commas or colons under this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DOC_LINE_TEXT_LIMIT = 116;
/// ```
pub const DOC_LINE_TEXT_LIMIT: usize = 116;

/// What:
///  The sentinel of a step Git answered nothing for,
///  distinct from every string.
/// Why:
///  `UndoAnswer` must tell "nothing staged" apart from an empty Git answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NO_GIT_ANSWER: unique symbol = Symbol('git command that answered nothing at all');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoGitAnswer;

/// The TypeScript symbol description of the no-git-answer sentinel.
impl NoGitAnswer {
    /// What:
    ///  The description string of the TypeScript symbol.
    /// Why:
    ///  Captured fixtures compare the sentinel's description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// NO_GIT_ANSWER.description;
    /// ```
    pub const DESCRIPTION: &'static str =
        "git command that answered nothing at all";
}

/// The sentinel value of a Git answer that was absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NO_GIT_ANSWER;
/// ```
pub const NO_GIT_ANSWER: NoGitAnswer = NoGitAnswer;

/// What:
///  The sentinel of an allow-list line no branch answered.
/// Why:
///  Callers keep the line as it stands instead of treating the no-answer as empty lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NO_ALLOW_LINE_ANSWER: unique symbol = Symbol('every reading of the line answered none');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoAllowLineAnswer;

/// The TypeScript symbol description of the no-allow-line-answer sentinel.
impl NoAllowLineAnswer {
    /// What:
    ///  The description string of the TypeScript symbol.
    /// Why:
    ///  Captured fixtures compare the sentinel's description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// NO_ALLOW_LINE_ANSWER.description;
    /// ```
    pub const DESCRIPTION: &'static str =
        "every reading of the line answered none";
}

/// The sentinel value of a line every allow-list branch declined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NO_ALLOW_LINE_ANSWER;
/// ```
pub const NO_ALLOW_LINE_ANSWER: NoAllowLineAnswer = NoAllowLineAnswer;

/// What:
///  The sentinel of a file path no file of the crate stands at.
/// Why:
///  A missing read must not be read as an empty file's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NO_FILE_AT_THE_PATH: unique symbol = Symbol('the read found nothing there');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoFileAtThePath;

/// The TypeScript symbol description of the no-file-at-the-path sentinel.
impl NoFileAtThePath {
    /// What:
    ///  The description string of the TypeScript symbol.
    /// Why:
    ///  Captured fixtures compare the sentinel's description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// NO_FILE_AT_THE_PATH.description;
    /// ```
    pub const DESCRIPTION: &'static str = "the read found nothing there";
}

/// The sentinel value of a path where no file stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NO_FILE_AT_THE_PATH;
/// ```
pub const NO_FILE_AT_THE_PATH: NoFileAtThePath = NoFileAtThePath;

/// What:
///  The sentinel of a folder that keeps no file standing in it.
/// Why:
///  A whole-folder move and a folder whose files all stay are both told apart from a folder that keeps some files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NO_FILES_KEPT: unique symbol = Symbol('a folder that keeps nothing standing in it');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoFilesKept;

/// The TypeScript symbol description of the no-files-kept sentinel.
impl NoFilesKept {
    /// What:
    ///  The description string of the TypeScript symbol.
    /// Why:
    ///  Captured fixtures compare the sentinel's description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// NO_FILES_KEPT.description;
    /// ```
    pub const DESCRIPTION: &'static str =
        "a folder that keeps nothing standing in it";
}

/// The sentinel value of a folder that keeps no file standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NO_FILES_KEPT;
/// ```
pub const NO_FILES_KEPT: NoFilesKept = NoFilesKept;
