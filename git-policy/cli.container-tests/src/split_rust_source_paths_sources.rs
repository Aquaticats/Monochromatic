//! What:
//!  The crate source record and the names the split's source readings share.
//! Why:
//!  Every reading of a source path,
//!  a standing module and a sidecar subject reads the same walked files and the same program manifest name,
//!  so one small record and one path translation serve them all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-reading.ts
//! ```

/// Import the selected source folder and manifest constants.
use crate::crate_loop_placement_data::{
    MANIFEST,
    PACKAGE,
};
/// Import the shared Node relative path calculation.
use crate::source_layout_node_paths::relative_posix;
/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  A source file is named inside its folder as Node spells its last component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(path);
/// ```
use monochromatic_fs_path::basename;
/// Import ordered maps for texts keyed by source path.
use std::collections::BTreeMap;
/// Import path types for the source root.
use std::path::Path;

/// What:
///  The program crate's own name in the placement data.
/// Why:
///  The source path reader falls back to this name for a fixture with no manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_CRATE = 'cli';
/// ```
pub const PROGRAM_CRATE: &str = "cli";

/// What:
///  The package folder whose sources,
///  manifest and records are read.
/// Why:
///  Reuse the crate-loop reader's existing constant instead of repeating the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_FOLDER = 'package/git-policy/cli';
/// ```
pub const PACKAGE_FOLDER: &str = PACKAGE;

/// What:
///  The program crate's own manifest path under the repository root.
/// Why:
///  `testTargetsOf` reads the `[[test]]` roots from this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_MANIFEST = `${PACKAGE_FOLDER}/Cargo.toml`;
/// ```
pub const PROGRAM_MANIFEST: &str = MANIFEST;

/// What:
///  The file names an index file of the crate carries.
/// Why:
///  Only an index file's `mod` lines declare files of its own folder,
///  which the sidecar subject reader tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_FILE_NAMES = ['mod.rs', 'lib.rs', 'main.rs'];
/// ```
pub const INDEX_FILE_NAMES: [&str; 3] = ["mod.rs", "lib.rs", "main.rs"];

/// What:
///  Every source file of one crate walk and the text of each Rust source.
/// Why:
///  The standing module,
///  declared file and sidecar subject readers all take one already-read walk,
///  so no file is read twice for one predicate.
///  Its fields are `String` rather than borrowed `&str` because the walk is
///  passed between helpers that do not share one lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSources = { files: string[]; sources: string[]; texts: ReadonlyMap<string, string> };
/// ```
#[derive(Debug, Clone, Default)]
pub struct CrateSources {
    /// The absolute paths of every file under `src`.
    pub files: Vec<String>,
    /// The absolute paths of the Rust sources,
    /// in walk order.
    pub sources: Vec<String>,
    /// Each source's whole text,
    /// keyed by its absolute path.
    pub texts: BTreeMap<String, String>,
}

/// What:
///  One file's path relative to a root,
///  with forward slashes.
/// Why:
///  A source path under `src` is the key every split reading uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(root, path).split(sep).join('/');
/// ```
pub fn name_in_tree(
    root: &Path,
    path: &str,
) -> String {
    // What: the root as the path text its relative calculation takes.
    let root_text = root.to_string_lossy();
    // What: Node's relative calculation spelled with forward slashes.
    return relative_posix(root_text.as_ref(), path);
}

/// What:
///  The last segment of one forward-slash path.
/// Why:
///  Node's `basename` names a source file inside its folder,
///  and the declared file reader asks it once per source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.slice(path.lastIndexOf('/') + 1);
/// ```
pub fn base_name_of(path: &str) -> &str {
    return basename(path);
}
