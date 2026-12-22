//! What:
//!  The uses and forbidden paths round five finds over all library files
//!  and manifests.
//! Why:
//!  One typed record holds the counts by use and beginning,
//!  the named forbidden entries and the counted library files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const found = { uses: noUsesFound(), program: [], below: [], unplaced: [], libraryFiles: [] };
//! ```

/// Import the manifest use record.
use crate::split_dependency_uses::LibraryManifestUse;
/// Import the counted path record,
/// use kinds,
/// beginning names and count helpers.
use crate::split_library_code_uses::{
    CountedPath,
    CountsByBeginning,
    FoundPaths,
    LibraryPathBeginning,
    Use,
    no_uses_found,
};
/// Import one named file and its counted paths.
use crate::split_round_five_files::NamedPaths;

/// What:
///  Every use and forbidden path round five found.
/// Why:
///  The printed reason and done verdict read one record rather than several
///  arrays passed separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Found = {
///   readonly uses: FoundPaths;
///   readonly program: string[];
///   readonly below: string[];
///   readonly unplaced: string[];
///   readonly libraryFiles: string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundFiveFound {
    /// Path and manifest counts by use and beginning.
    pub uses: FoundPaths,
    /// Every forbidden entry that names the program.
    pub program: Vec<String>,
    /// Every forbidden entry that names a library below the file's own.
    pub below: Vec<String>,
    /// Every path or manifest entry that cannot be placed.
    pub unplaced: Vec<String>,
    /// Every library file counted,
    /// in crate then package walk order.
    pub library_files: Vec<String>,
}

// The mutable count block for one use kind.
fn counts_for_use_mut(
    found: &mut FoundPaths,
    use_kind: Use,
) -> &mut CountsByBeginning {
    return match use_kind {
        Use::Program => &mut found.program,
        Use::Below => &mut found.below,
        Use::Above => &mut found.above,
        Use::Own => &mut found.own,
        Use::Unplaced => &mut found.unplaced,
    };
}

// The named list a forbidden use kind appends its entries to.
fn forbidden_list_mut(
    found: &mut RoundFiveFound,
    use_kind: Use,
) -> Option<&mut Vec<String>> {
    return match use_kind {
        Use::Program => Some(&mut found.program),
        Use::Below => Some(&mut found.below),
        Use::Unplaced => Some(&mut found.unplaced),
        Use::Above | Use::Own => None,
    };
}

/// What:
///  One found record with every count at zero.
/// Why:
///  Round five starts its counts before reading manifest and file uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = {
///   uses: noUsesFound(),
///   program: [],
///   below: [],
///   unplaced: [],
///   libraryFiles: [],
/// };
/// ```
impl RoundFiveFound {
    /// What:
    ///  Build an empty found record.
    /// Why:
    ///  Every count starts at zero and every list starts empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noFound();
    /// ```
    pub fn new() -> Self {
        return Self {
            uses: no_uses_found(),
            program: Vec::new(),
            below: Vec::new(),
            unplaced: Vec::new(),
            library_files: Vec::new(),
        };
    }

    /// What:
    ///  Count one forbidden manifest entry and name its manifest line.
    /// Why:
    ///  Each manifest entry is one use under the manifest beginning,
    ///  named by its manifest,
    ///  table and key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// found.uses[use.use].manifestEntry += 1;
    /// found[use.use].push(`${use.manifest}: [${use.table}] ${use.key}`);
    /// ```
    pub fn add_manifest_use(
        &mut self,
        one: &LibraryManifestUse,
    ) {
        // The count block this use kind adds to.
        let counts: &mut CountsByBeginning = counts_for_use_mut(&mut self.uses, one.use_kind);
        counts.add(LibraryPathBeginning::ManifestEntry, 1);
        // The manifest line this entry names.
        let label: String = format!(
            "{}: [{}] {}",
            one.manifest,
            one.table,
            one.key
        );
        // The forbidden list this entry joins,
        // when its use is forbidden.
        let held: Option<&mut Vec<String>> = forbidden_list_mut(self, one.use_kind);
        if let Some(list) = held {
            list.push(label);
        }
    }

    /// What:
    ///  Count every path of one library file and name each forbidden path.
    /// Why:
    ///  Every path adds to the total and its use,
    ///  a brace list entry also adds to the brace count,
    ///  and a forbidden path is named by its file and written text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// found.libraryFiles.push(file.named);
    /// for (const path of file.paths) {
    ///   found.uses.all[path.beginning] += 1;
    ///   found.uses[path.use][path.beginning] += 1;
    ///   if (path.inBraceList) found.uses.brace[path.beginning] += 1;
    ///   if (path.use === 'program') found.program.push(`${file.named}: ${path.written}`);
    ///   if (path.use === 'below') found.below.push(`${file.named}: ${path.written}`);
    ///   if (path.use === 'unplaced') found.unplaced.push(`${file.named}: ${path.written}`);
    /// }
    /// ```
    pub fn add_file(&mut self, file: &NamedPaths) {
        self.library_files.push(file.named.clone());
        for path in &file.paths {
            self.add_path(file.named.as_str(), path);
        }
    }

    // Count one path of one named file and name it when forbidden.
    fn add_path(
        &mut self,
        file_name: &str,
        path: &CountedPath,
    ) {
        self.uses.all.add(path.beginning, 1);
        let counts: &mut CountsByBeginning = counts_for_use_mut(&mut self.uses, path.use_kind);
        counts.add(path.beginning, 1);
        if path.in_brace_list {
            self.uses.brace.add(path.beginning, 1);
        }
        // The file and path text a forbidden entry names.
        let label: String = format!("{file_name}: {}", path.written);
        let held: Option<&mut Vec<String>> = forbidden_list_mut(self, path.use_kind);
        if let Some(list) = held {
            list.push(label);
        }
    }

    /// What:
    ///  The forbidden entries in printed order:
    ///  program first,
    ///  then below,
    ///  then unplaced.
    /// Why:
    ///  The reason sentence and done verdict read these entries in that order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const forbidden = [...found.program, ...found.below, ...found.unplaced];
    /// ```
    pub fn forbidden(&self) -> Vec<String> {
        // The forbidden entries in the order the reason prints them.
        let mut entries: Vec<String> = Vec::new();
        entries.extend(self.program.iter().cloned());
        entries.extend(self.below.iter().cloned());
        entries.extend(self.unplaced.iter().cloned());
        return entries;
    }
}

/// What:
///  The empty found record a new reading starts from.
/// Why:
///  Callers that only build a record use one constructor name.
impl Default for RoundFiveFound {
    /// What:
    ///  Build an empty found record.
    /// Why:
    ///  Every count starts at zero and every list starts empty.
    fn default() -> Self {
        return Self::new();
    }
}
