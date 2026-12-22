//! What:
//!  One sentence for each lifted package fact that does not hold.
//! Why:
//!  Round ten and round eleven print the sentences beside the lift reading,
//!  and every fact contributes in the same order the TypeScript reader prints.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-lifted-package-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { whyThePackageFallsShort } from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
//! ```

/// Import the package fact record and the page and task file names.
/// What:
///  `PackageFacts` carries the five answered facts,
///  and `README_FILE` and `BUILD_FILE` name the two files the sentences mention.
///  The sibling fact reader is the producer this checker reads.
/// Why:
///  The sentences stay tied to the fact record and constants they describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   BUILD_FILE,
///   README_FILE,
///   type PackageFacts,
/// } from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
/// ```
use crate::split_package_contents_package_facts::{
    BUILD_FILE,
    PackageFacts,
    README_FILE,
};
/// Import the shared few-name formatter.
/// What:
///  `first_few` prints up to three names and adds an ellipsis when more exist.
///  The sibling `Vec::join` would print every name however long the line grows.
/// Why:
///  The program-path sentence names a few files and stops when the list is longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstFew } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_syntax_in_code_lines::first_few;

/// What:
///  Build one sentence for each fact a lifted package falls short of,
///  in the captured order.
/// Why:
///  Round lines print every fault together,
///  and callers compare the exact sentences and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyThePackageFallsShort({ packageFacts, named }:
///   { packageFacts: PackageFacts; named: string }): readonly string[]
/// ```
pub fn why_the_package_falls_short(
    package_facts: &PackageFacts,
    named: &str,
) -> Vec<String> {
    // The sentences this reading adds.
    let mut said: Vec<String> = Vec::new();
    if !package_facts.readme_stands {
        said.push(format!("no {README_FILE} stands beside {named}"));
    }
    if !package_facts.build_stands {
        said.push(format!("no {BUILD_FILE} stands beside {named}"));
    }
    if !package_facts.unpinned_dependencies.is_empty() {
        said.push(format!(
            "its manifest holds no path dependency pinned to one version for {}",
            package_facts.unpinned_dependencies.join(", ")
        ));
    }
    if !package_facts.program_dependencies.is_empty() {
        said.push(format!(
            "its manifest depends on the program: {}",
            package_facts.program_dependencies.join("; ")
        ));
    }
    if !package_facts.program_paths.is_empty() {
        said.push(format!(
            "files of its package write the program crate's name: {}",
            first_few(package_facts.program_paths.as_slice())
        ));
    }
    return said;
}
