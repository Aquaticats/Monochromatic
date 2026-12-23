//! What:
//!  The path a sidecar test file keeps inside a library's package
//!  when the placing gives its declaring file the library.
//! Why:
//!  A sidecar the lift lost has no row of its own,
//!  so its name follows its subject's placement name and its folder.
//!  Captured from `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts`
//!  (`holdSidecarOf`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // holdSidecarOf in the-path-a-lifted-file-stands-at.ts
//! ```

/// Import the shared placement row record.
use crate::split_file_placement::PlacementRow;
/// Import the shared declared file record and path predicates.
use crate::split_rust_source_paths::{
    DeclaredFile,
    WhereEachTargetFolderStands,
    is_sidecar,
    module_of,
};
/// Import this group's path records and path builder.
use crate::split_lifted_path_claims_shapes::library_target_path_of;
/// Import the shapes the sidecar's path and given files are read in.
///
/// What:
///     `GivenFile` is one file the placing gives a library with the row or rule that placed it,
///     and `PlacedPath` is one placed path with its shelf;
///     their sibling loose path strings would lose the rule that placed each file.
/// Why:
///     a sidecar the program crate holds is followed to the path its given subject owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GivenFile, PlacedPath } from './split-lifted-path-claims-types.ts';
/// ```
use crate::split_lifted_path_claims_types::{
    GivenFile,
    PlacedPath,
};
/// Import borrowed path type.
use std::path::Path;

/// What:
///  The placed path of a sidecar whose declaring file stands in the program crate and is given to the library.
/// Why:
///  The sidecar's own name follows its subject's new name when it carries the subject's ending,
///  and its folder is the one the declaring file's row places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdSidecarOf({ declared, declaringFile, declaringUnder, given, library, stands, level })
/// ```
pub fn hold_sidecar_of(
    declared: &DeclaredFile,
    declaring_file: &Path,
    declaring_under: &str,
    given: &[GivenFile],
    library: &str,
    stands: &WhereEachTargetFolderStands,
    level: &str,
) -> Option<PlacedPath> {
    if !is_sidecar(declared.name.as_str()) {
        return None;
    }
    // The first given file at the declaring file's path,
    // and the row that placed it.
    let mut declaring_row: Option<&PlacementRow> = None;
    for one in given {
        if one.file.as_path() == declaring_file {
            declaring_row = Some(&one.row);
            break;
        }
    }
    let row: &PlacementRow = declaring_row?;
    if row.crate_name != library {
        return None;
    }
    // The module the declaring file's own name spells.
    let subject: String = module_of(declaring_under);
    // Whether the sidecar's name follows its subject's.
    let follows: bool = module_of(declared.name.as_str()) == format!("{subject}_tests");
    // The module the sidecar's new name carries.
    let module: String = if follows {
        let stem: &str = if row.file.is_empty() {
            subject.as_str()
        } else {
            row.file.as_str()
        };
        format!("{stem}_tests")
    } else {
        module_of(declared.name.as_str())
    };
    // The row with the sidecar's new file name.
    let sidecar_row = PlacementRow {
        crate_name: row.crate_name.clone(),
        folder: row.folder.clone(),
        file: module.clone(),
    };
    return Some(library_target_path_of(
        &sidecar_row,
        format!("{module}.rs").as_str(),
        stands,
        level,
    ));
}
