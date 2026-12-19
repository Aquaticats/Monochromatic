//! The rules-list grammar:
//! how `--rules`,
//! `FORBIDDEN_STRINGS_RULES`,
//! and `compile-rules --rules` name several rules files in one value.
//!
//! The grammar is one function of the value,
//! with no escape syntax:
//!
//! ```text
//! list  := entry ( "," entry )*
//! entry := path [ "?" ]
//! path  := one or more characters, none of them ","
//! ```
//!
//! - The value is split on every `,`,
//!   and nothing is trimmed.
//! - Exactly one trailing `?` marks an entry that may be absent;
//!    a path that itself ends in `?` is therefore nameable only as an optional entry (`name??`).
//! - An empty value,
//!   an empty entry (`a,,b`,
//!   a leading or trailing comma,
//!   a bare `?`),
//!   and a path named twice are errors,
//!   never silently dropped.
//! - A value with no `,` and no trailing `?` is one required entry equal to the whole value,
//!   which is the meaning it had before lists existed.
//!    A path holding a `,`,
//!   or a required path ending in `?`,
//!   cannot be named;
//!   that tradeoff was accepted
//!    when the list syntax was chosen.

/// Maps each path to the position that first named it,
/// so a path named twice is reported with both positions.
use std::collections::HashMap;
/// Owns the path of each named rules file,
/// which the caller reads later,
/// and carries the components its comparison key folds.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// The separator between entries.
const SEPARATOR: char = ',';
/// The suffix marking an entry that may be absent.
const OPTIONAL_MARKER: char = '?';
/// The committed shared appendix of repository-wide rules.
const SHARED_APPENDIX_FILE: &str = "forbidden-strings.append.txt";
/// The optional gitignored local appendix of repository-wide rules.
const LOCAL_APPENDIX_FILE: &str = "forbidden-strings.append.local.txt";

/// One rules file named by a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulesEntry {
    /// The file to read,
    /// exactly as written (relative paths resolve against the process working directory).
    pub path: PathBuf,
    /// Whether the entry may be absent;
    ///  an absent optional entry is skipped and logged,
    /// an absent required entry is an error.
    pub optional: bool,
}

/// Why a rules-list value was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesListError {
    /// The whole value is empty.
    Empty,
    /// An entry names no path:
    /// an empty entry or a bare `?`.
    EmptyEntry {
        /// 1-based position of the entry in the list.
        position: usize,
    },
    /// The same path is named by two entries,
    /// whether or not either is optional.
    DuplicatePath {
        /// 1-based position of the first entry naming the path.
        first: usize,
        /// 1-based position of the repeated entry.
        position: usize,
    },
}

/// Renders the refusal as one line that quotes no path text.
impl std::fmt::Display for RulesListError {
    /// Writes the refusal with the entry position,
    /// so a long list stays diagnosable.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Empty => {
                return write!(
                    formatter,
                    "the rules list is empty; name at least one rules file"
                );
            }
            Self::EmptyEntry {
                position,
            } => {
                return write!(
                    formatter,
                    "rules list entry {position} names no file (an empty entry between commas, or a bare '?')",
                );
            }
            Self::DuplicatePath {
                first,
                position,
            } => {
                return write!(
                    formatter,
                    "rules list entry {position} names the same file as entry {first}",
                );
            }
        }
    }
}

/// Lets the refusal travel through `anyhow` and `?`.
impl std::error::Error for RulesListError {}

/// Lexically normalizes a path for duplicate comparison without touching the filesystem.
///
/// What:
///  drops `.` components and folds an internal `..` against the preceding ordinary component,
///  keeping a leading `..` and any root or prefix.
///  Why:
///  two spellings of the same file (`foo` and `./foo`,
///  or `conf/rules.txt` and `conf/../conf/rules.txt`)
///  must compare equal before any file is read,
///  as the grammar promises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lexicalPathKey(path: Path): PathBuf { ... }
/// ```
pub(crate) fn lexical_path_key(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let last_normal = matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                );
                if last_normal {
                    normalized.pop();
                } else {
                    normalized.push(component.as_os_str());
                }
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    return normalized;
}

/// The identity key of one resolved rules path for duplicate detection.
///
/// What:
///  uses the filesystem's canonical path when it exists,
///  and the lexical normalization otherwise.
///  Why:
///  symlink and absolute spellings of one existing file must compare equal,
///  while an absent optional entry still needs a stable key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function path_identity_key(path: Path): PathBuf {
///   try { return realpathSync(path) } catch { return lexicalPathKey(path) }
/// }
/// ```
pub(crate) fn path_identity_key(path: &Path) -> PathBuf {
    if let Ok(canonical) = std::fs::canonicalize(path) {
        return canonical;
    }
    return lexical_path_key(path);
}

/// The implicit default rules file,
///  resolved at the repository root inside a repository and from the working directory outside one.
pub(crate) fn default_rules_path(repository_root: Option<&std::path::Path>) -> std::path::PathBuf {
    match repository_root {
        Some(root) => return root.join("forbidden-strings.local.txt"),
        None => return std::path::PathBuf::from("forbidden-strings.local.txt"),
    }
}

/// What:
///  The implicit rules list when neither `--rules` nor `FORBIDDEN_STRINGS_RULES` names one.
/// Why:
///  This repository keeps its rules in a committed shared appendix and an optional
///  gitignored local appendix instead of a root `forbidden-strings.local.txt`.
///  When the shared appendix exists,
///  the scanner loads both appendixes without any
///  environment variable;
///  otherwise it keeps the historical single-file default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultRulesEntries(root: string | undefined, builtin: boolean): RulesEntry[] {
///   const anchor = root ?? '.';
///   const shared = join(anchor, 'forbidden-strings.append.txt');
///   if (isFile(shared)) return [{ path: shared, optional: false }, { path: join(anchor, 'forbidden-strings.append.local.txt'), optional: true }];
///   return [{ path: defaultRulesPath(root), optional: builtin }];
/// }
/// ```
pub(crate) fn default_rules_entries(
    repository_root: Option<&Path>,
    builtin_rules: bool,
) -> Vec<RulesEntry> {
    let anchor: PathBuf = match repository_root {
        Some(root) => root.to_path_buf(),
        None => PathBuf::from("."),
    };
    let shared: PathBuf = anchor.join(SHARED_APPENDIX_FILE);
    if shared.is_file() {
        let local: PathBuf = anchor.join(LOCAL_APPENDIX_FILE);
        return vec![
            RulesEntry {
                path: shared,
                optional: false,
            },
            RulesEntry {
                path: local,
                optional: true,
            },
        ];
    }
    return vec![RulesEntry {
        path: default_rules_path(repository_root),
        optional: builtin_rules,
    }];
}

/// Resolves relative rules-list entries against the repository root when the
/// process runs inside a repository,
/// and refuses two entries that name one file under different spellings.
///
/// Absolute entries and standalone runs keep their paths as written,
/// so a run outside any repository still resolves relative entries against the working directory.
pub(crate) fn resolve_rules_list_entries(
    entries: &mut [RulesEntry],
    repository_root: Option<&std::path::Path>,
) -> Result<(), RulesListError> {
    if let Some(root) = repository_root {
        for entry in &mut *entries {
            if entry.path.is_relative() {
                entry.path = root.join(&entry.path);
            }
        }
    }
    let mut first_positions: std::collections::HashMap<std::path::PathBuf, usize> =
        std::collections::HashMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let position: usize = index + 1;
        let key: std::path::PathBuf = path_identity_key(&entry.path);
        if let Some(&first) = first_positions.get(&key) {
            return Err(RulesListError::DuplicatePath {
                first,
                position,
            });
        }
        first_positions.insert(key, position);
    }
    return Ok(());
}

/// Parses a rules-list value into its ordered entries.
///
/// A value without `,` or a trailing `?` yields one required entry holding the whole value.
///
/// # Errors
///
/// [`RulesListError::Empty`] for an empty value,
/// [`RulesListError::EmptyEntry`] for an entry without a path,
/// and [`RulesListError::DuplicatePath`] when two entries name the same path.
pub fn parse_rules_list(value: &str) -> Result<Vec<RulesEntry>, RulesListError> {
    if value.is_empty() {
        return Err(RulesListError::Empty);
    }
    let mut entries: Vec<RulesEntry> = Vec::new();
    // Maps each normalized path key to its first position, so duplicate detection stays linear in the value's length.
    let mut first_positions: HashMap<PathBuf, usize> = HashMap::new();
    for (index, raw) in value.split(SEPARATOR).enumerate() {
        let position: usize = index + 1;
        let (name, optional): (&str, bool) = match raw.strip_suffix(OPTIONAL_MARKER) {
            Some(without_marker) => (without_marker, true),
            None => (raw, false),
        };
        if name.is_empty() {
            return Err(RulesListError::EmptyEntry {
                position,
            });
        }
        let key: PathBuf = lexical_path_key(Path::new(name));
        if let Some(&first) = first_positions.get(&key) {
            return Err(RulesListError::DuplicatePath {
                first,
                position,
            });
        }
        first_positions.insert(key, position);
        entries.push(RulesEntry {
            path: PathBuf::from(name),
            optional,
        });
    }
    return Ok(entries);
}

/// Registers the grammar and adversarial-boundary tests (sidecar,
/// lint-exempt).
#[cfg(test)]
#[path = "rules_list_tests.rs"]
mod tests;
