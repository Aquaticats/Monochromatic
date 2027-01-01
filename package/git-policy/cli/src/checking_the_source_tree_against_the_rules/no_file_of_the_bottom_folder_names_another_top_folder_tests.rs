//! What:
//!  The check that no file under the bottom folder,
//!  tests included,
//!  names another top folder of the program.
//! Why:
//!  The bottom folder becomes a package of its own,
//!  so a file of it that names another top folder cannot stand there,
//!  because the program is not a crate the package may depend on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = sourcesUnder('waits_logs_names_and_checksums_used_everywhere')
//!   .flatMap((file) => codeLinesOf(file).filter((line) => lineNamesAnotherTopFolder(line, topFolders)));
//! expect(found).toEqual([]);
//! ```

/// What:
///  `classified_sources` is every file the crate's build reaches,
///  release and test,
///  with the test-only flag the manifest's targets give it.
/// Why:
///  The check reads every file the bottom folder holds,
///  test files included,
///  and a walk of the tree that follows links would read a file once per chain of links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifiedSources } from './source_scan_tests/tree';
/// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
};
/// What:
///  `real_roots` and `source_root` are the crate's own targets and its `src` folder.
/// Why:
///  The walk starts where the build starts,
///  so a file no `mod` declaration reaches stops the check instead of passing unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realRoots, sourceRoot } from './source_scan_tests';
/// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};
/// What:
///  `BTreeSet` is a sorted set of borrowed strings.
/// Why:
///  One set of top folder names keeps the reading of each line independent of the folder list's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const topFolders = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// What:
///  `PathBuf` is an owned filesystem path.
/// Why:
///  The source root outlives the walk and is joined to each file's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'node:path';
/// ```
use std::path::PathBuf;

/// The bottom folder the check reads.
const THE_BOTTOM_FOLDER: &str = "waits_logs_names_and_checksums_used_everywhere";

/// No file under the bottom folder names another top folder of the program.
#[test]
fn no_file_of_the_bottom_folder_names_another_top_folder() {
    let root: PathBuf = source_root();
    let roots: Vec<CrateRoot> = real_roots();
    let sources: Vec<SourceFile> =
        classified_sources(root.as_path(), roots.as_slice()).expect("the crate's own sources");
    let mut top_folders: BTreeSet<String> = BTreeSet::new();
    for file in &sources {
        if let Some((top, _rest)) = file.path.split_once('/')
            && top != THE_BOTTOM_FOLDER
        {
            top_folders.insert(top.to_owned());
        }
    }
    let mut found: Vec<String> = Vec::new();
    for file in sources
        .iter()
        .filter(|file| return file.path.starts_with(&format!("{THE_BOTTOM_FOLDER}/")))
    {
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .expect("a source file of this crate");
        for (index, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for top in &top_folders {
                let crate_path: String = format!("crate::{top}::");
                let quoted_path: String = format!("\"{top}/");
                let relative_path: String = format!("../{top}/");
                let middle_path: String = format!("/{top}/");
                if line.contains(crate_path.as_str())
                    || line.contains(quoted_path.as_str())
                    || line.contains(relative_path.as_str())
                    || line.contains(middle_path.as_str())
                {
                    found.push(format!("{}:{} names {top}", file.path, index + 1));
                    break;
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "these places under the bottom folder name another top folder of the program:\n{}",
        found.join("\n")
    );
}
