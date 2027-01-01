//! What:
//!  The use category,
//!  path beginnings,
//!  labels,
//!  counted-path record and count readouts of round five.
//! Why:
//!  The counted path reading and its command line print the same five use names,
//!  five beginning names and seven count groups,
//!  so one module defines those public records and readouts.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-library-file-uses.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { beginningLabelOf, noPathsCounted, noUsesFound, countedBy, totalOf } from './the-crate-split-rounds-left-library-file-uses.ts';
//! ```

/// Import the path beginning enum and its line label helper.
/// What:
///     `PathBeginning` names crate,
///     self and super beginnings,
///     and `beginning_text` spells each one for a count line.
/// Why:
///     Four of the five library path beginnings are the path-token beginnings,
///     so labels reuse the existing spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beginningText, type PathBeginning } from './the-crate-split-rounds-left-paths-in-a-text.ts';
/// ```
use crate::split_rust_path_tokens_paths_in_text::{
    PathBeginning,
    beginning_text,
};
/// Import serde traits for fixture records.
/// What:
///     `Serialize` and `Deserialize` let use categories and counted paths round-trip through JSON.
/// Why:
///     The captured corpus compares those public record shapes with TypeScript answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Use = 'program' | 'below' | 'above' | 'own' | 'unplaced';
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What a counted path makes of the crate it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Use = 'program' | 'below' | 'above' | 'own' | 'unplaced';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Use {
    /// A use of the program or of a crate folded into it.
    Program,
    /// A use of a library the order puts below the file's own.
    Below,
    /// A use of a library the order puts above the file's own.
    Above,
    /// A use of the file's own crate.
    Own,
    /// A path no placed module answers.
    Unplaced,
}

/// The beginning a use of the program by a library carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryPathBeginning = PathBeginning | 'crateName' | 'manifestEntry';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LibraryPathBeginning {
    /// A path from the crate root.
    #[serde(rename = "crate")]
    Crate,
    /// A path from a parent module.
    #[serde(rename = "super")]
    Super,
    /// A path from the file's own module.
    #[serde(rename = "self")]
    ThisModule,
    /// A path beginning with a split crate's written name.
    #[serde(rename = "crateName")]
    CrateName,
    /// A dependency entry of a library's manifest.
    #[serde(rename = "manifestEntry")]
    ManifestEntry,
}

/// Every library path beginning in the order a count line names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_PATH_BEGINNINGS = [...PATH_BEGINNINGS, 'crateName', 'manifestEntry'];
/// ```
pub const LIBRARY_PATH_BEGINNINGS: [LibraryPathBeginning; 5] = [
    LibraryPathBeginning::Crate,
    LibraryPathBeginning::Super,
    LibraryPathBeginning::ThisModule,
    LibraryPathBeginning::CrateName,
    LibraryPathBeginning::ManifestEntry,
];

/// The label a count line prints for a path beginning with a crate's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_NAME_BEGINNING = 'a crate name::';
/// ```
const CRATE_NAME_BEGINNING: &str = "a crate name::";

/// The label a count line prints for one manifest dependency entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_ENTRY_BEGINNING = 'a manifest entry::';
/// ```
const MANIFEST_ENTRY_BEGINNING: &str = "a manifest entry::";

/// Turn a path beginning into one of the three path-token beginnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beginning === 'crate' ? 'crate' : beginning === 'self' ? 'self' : 'super';
/// ```
fn path_beginning_of(beginning: LibraryPathBeginning) -> Option<PathBeginning> {
    return match beginning {
        LibraryPathBeginning::Crate => Some(PathBeginning::Crate),
        LibraryPathBeginning::Super => Some(PathBeginning::Super),
        LibraryPathBeginning::ThisModule => Some(PathBeginning::ThisModule),
        LibraryPathBeginning::CrateName => None,
        LibraryPathBeginning::ManifestEntry => None,
    };
}

/// The word a count line names one path beginning by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beginningLabelOf({ beginning }): string {
///   if (beginning === 'crateName') return 'a crate name::';
///   if (beginning === 'manifestEntry') return 'a manifest entry::';
///   return beginningText({ beginning });
/// }
/// ```
pub fn beginning_label_of(beginning: LibraryPathBeginning) -> String {
    if beginning == LibraryPathBeginning::CrateName {
        return CRATE_NAME_BEGINNING.to_string();
    }
    if beginning == LibraryPathBeginning::ManifestEntry {
        return MANIFEST_ENTRY_BEGINNING.to_string();
    }
    // The shared path-token beginning behind this library beginning.
    let path_beginning: PathBeginning = match path_beginning_of(beginning) {
        Some(found) => found,
        None => return CRATE_NAME_BEGINNING.to_string(),
    };
    return beginning_text(path_beginning);
}

/// How many paths of each beginning were counted for one use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CountsByBeginning = Record<LibraryPathBeginning, number>;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CountsByBeginning {
    /// How many paths began at the crate root.
    #[serde(rename = "crate")]
    pub crate_count: usize,
    /// How many paths began with a crate's own name.
    #[serde(rename = "crateName")]
    pub crate_name: usize,
    /// How many uses came from manifest entries.
    #[serde(rename = "manifestEntry")]
    pub manifest_entry: usize,
    /// How many paths began at the file's own module.
    #[serde(rename = "self")]
    pub this_module: usize,
    /// How many paths began at a parent module.
    #[serde(rename = "super")]
    pub super_count: usize,
}

/// The inherent method that answers the count of one path beginning.
impl CountsByBeginning {
    /// The count held for one path beginning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// counts[beginning];
    /// ```
    pub fn count(
        &self,
        beginning: LibraryPathBeginning,
    ) -> usize {
        return match beginning {
            LibraryPathBeginning::Crate => self.crate_count,
            LibraryPathBeginning::CrateName => self.crate_name,
            LibraryPathBeginning::ManifestEntry => self.manifest_entry,
            LibraryPathBeginning::ThisModule => self.this_module,
            LibraryPathBeginning::Super => self.super_count,
        };
    }

    /// Add one count to one path beginning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// counts[beginning] += amount;
    /// ```
    pub fn add(
        &mut self,
        beginning: LibraryPathBeginning,
        amount: usize,
    ) {
        match beginning {
            LibraryPathBeginning::Crate => self.crate_count += amount,
            LibraryPathBeginning::CrateName => self.crate_name += amount,
            LibraryPathBeginning::ManifestEntry => self.manifest_entry += amount,
            LibraryPathBeginning::ThisModule => self.this_module += amount,
            LibraryPathBeginning::Super => self.super_count += amount,
        }
    }
}

/// One count of every path beginning standing at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noPathsCounted(): CountsByBeginning {
///   return { crate: 0, crateName: 0, manifestEntry: 0, self: 0, super: 0 };
/// }
/// ```
pub fn no_paths_counted() -> CountsByBeginning {
    return CountsByBeginning::default();
}

/// Every count one reading of round five prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundPaths = Record<Use | 'brace' | 'all', CountsByBeginning>;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FoundPaths {
    /// Paths that name the program.
    pub program: CountsByBeginning,
    /// Paths that name a library below the file's own.
    pub below: CountsByBeginning,
    /// Paths that name a library above the file's own.
    pub above: CountsByBeginning,
    /// Paths that name the file's own crate.
    pub own: CountsByBeginning,
    /// Paths no placed module answers.
    pub unplaced: CountsByBeginning,
    /// Paths written as brace-list entries.
    pub brace: CountsByBeginning,
    /// Every path read.
    pub all: CountsByBeginning,
}

/// One count of every use standing at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noUsesFound(): FoundPaths {
///   return { program: noPathsCounted(), below: noPathsCounted(), above: noPathsCounted(), own: noPathsCounted(), unplaced: noPathsCounted(), brace: noPathsCounted(), all: noPathsCounted() };
/// }
/// ```
pub fn no_uses_found() -> FoundPaths {
    return FoundPaths {
        program: no_paths_counted(),
        below: no_paths_counted(),
        above: no_paths_counted(),
        own: no_paths_counted(),
        unplaced: no_paths_counted(),
        brace: no_paths_counted(),
        all: no_paths_counted(),
    };
}

/// One count per beginning as a count line prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedBy({ counts }): string {
///   return LIBRARY_PATH_BEGINNINGS
///     .filter((beginning) => beginning !== 'manifestEntry' || counts[beginning] !== 0)
///     .map((beginning) => `${beginningLabelOf({ beginning })}${counts[beginning]}`)
///     .join(', ');
/// }
/// ```
pub fn counted_by(counts: &CountsByBeginning) -> String {
    // Each printed beginning and its count.
    let mut printed: Vec<String> = Vec::new();
    for beginning in LIBRARY_PATH_BEGINNINGS {
        let count: usize = counts.count(beginning);
        if beginning == LibraryPathBeginning::ManifestEntry && count == 0 {
            continue;
        }
        // The word the line writes before the count.
        let label: String = beginning_label_of(beginning);
        printed.push(format!("{label}{count}"));
    }
    return printed.join(", ");
}

/// How many paths were counted for one use over every beginning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function totalOf({ counts }): number {
///   let total = 0;
///   for (const beginning of LIBRARY_PATH_BEGINNINGS) total += counts[beginning];
///   return total;
/// }
/// ```
pub fn total_of(counts: &CountsByBeginning) -> usize {
    // The count of every beginning added together.
    let mut total: usize = 0;
    for beginning in LIBRARY_PATH_BEGINNINGS {
        total += counts.count(beginning);
    }
    return total;
}

/// One path a library file writes,
/// as the reading counts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CountedPath = {
///   readonly use: Use;
///   readonly beginning: LibraryPathBeginning;
///   readonly written: string;
///   readonly inBraceList: boolean;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CountedPath {
    /// The use this path makes.
    #[serde(rename = "use")]
    pub use_kind: Use,
    /// The beginning the path carries.
    pub beginning: LibraryPathBeginning,
    /// The path as the file wrote it.
    pub written: String,
    /// Whether the path was one entry of a brace list.
    pub in_brace_list: bool,
}

/// Maps a path-token beginning to the library path beginning it stands for.
impl From<PathBeginning> for LibraryPathBeginning {
    /// Turn one path-token beginning into the library path beginning it maps to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginning as LibraryPathBeginning;
    /// ```
    fn from(beginning: PathBeginning) -> Self {
        return match beginning {
            PathBeginning::Crate => LibraryPathBeginning::Crate,
            PathBeginning::Super => LibraryPathBeginning::Super,
            PathBeginning::ThisModule => LibraryPathBeginning::ThisModule,
        };
    }
}
