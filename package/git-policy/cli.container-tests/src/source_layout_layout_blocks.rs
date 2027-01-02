//! What:
//!  Everything one repository's linter configuration says about the layout rules
//!  of the packages this project has lifted.
//! Why:
//!  A lifted package's block and its two allow lists are one change,
//!  and a covered package with no matching block is a fault of the configuration.
//!  Captured from `package/git-policy/cli/bin/the-layout-blocks-of-the-repository-configuration.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { layoutBlocksReadingOf, COVERED_PACKAGES } from './the-layout-blocks-of-the-repository-configuration.ts';
//! ```

/// Import the configuration block parser.
use crate::source_layout_jsonc_configuration::configuration_blocks_of;
/// Import the layout block reader and its records.
use crate::source_layout_layout_block::{
    CORE_RUST_FOLDER,
    LAYOUT_BLOCK_PREFIX,
    LayoutBlock,
    LayoutBlockFault,
    block_of,
    crate_glob_of,
    faults_of_block,
    packages_of,
};
/// Import serialization for captured answers.
use serde::Serialize;
/// Import JSON values for rule settings.
use serde_json::Value;
/// Import the ordered set for covered packages.
use std::collections::BTreeSet;
/// Import path types.
use std::path::Path;

/// The packages whose layout blocks and allow lists this repository keeps.
pub const COVERED_PACKAGES: &[&str] = &[
    "cargo-build-folder-copy",
    "dependent-version-bump-check",
    "disposable-test-folders",
    "fix-packages-after-copying-a-folder",
    "git-policy-test-fixtures",
    "parallel-work-within-a-budget",
    "starting-and-watching-programs",
    "waits-logs-and-checksums",
];

/// The repository linter's configuration file,
/// relative to the repository root.
pub const CONFIGURATION_FILE: &str = "monochromatic-lint.config.jsonc";

/// What:
///  One block of this reader's shape and the package folder it covers.
/// Why:
///  A control counts these to show the reading reached the blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CoveredBlock = { block: string; job: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoveredBlock {
    /// The block's `name`,
    /// which the reader matched against the layout prefix.
    pub block: String,
    /// The job name of the package whose crate the block names,
    /// read from the glob beside its lifted crate.
    pub job: String,
}

/// What:
///  One configuration's covered blocks and every fault it draws.
/// Why:
///  Callers print the faults and tests hold both lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlocksReading = { covered: CoveredBlock[]; faults: LayoutBlockFault[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutBlocksReading {
    /// Every block of this shape paired with the package it covers,
    /// in the order the configuration lists them.
    pub covered: Vec<CoveredBlock>,
    /// Every fault in block order and then covered-package order,
    /// empty when the configuration holds none.
    pub faults: Vec<LayoutBlockFault>,
}

/// What:
///  `unreadable_reading` answers the reading of a configuration that could not be read or parsed.
/// Why:
///  its one fault names the configuration file instead of a block,
///  so the caller still gets a fault to print rather than an error to unwind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ covered: [], faults: [{ block: CONFIGURATION_FILE, message }] });
/// ```
fn unreadable_reading(message: String) -> LayoutBlocksReading {
    return LayoutBlocksReading {
        covered: Vec::new(),
        faults: vec![LayoutBlockFault {
            block: CONFIGURATION_FILE.to_string(),
            message,
        }],
    };
}

/// What:
///  Everything the repository configuration says about the covered packages' layout blocks.
/// Why:
///  The split command's rounds and the repository lint read the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// layoutBlocksReadingOf({ root, covered });
/// ```
pub fn layout_blocks_reading_of(
    root: &Path,
    covered: &[&str],
) -> LayoutBlocksReading {
    // The root as the refusal sentences spell it.
    let root_text: String = root.to_string_lossy().into_owned();
    // The configuration's whole text.
    let text: String = match std::fs::read_to_string(root.join(CONFIGURATION_FILE)) {
        Ok(read) => read,
        Err(error) => {
            return unreadable_reading(format!(
                "The configuration {CONFIGURATION_FILE} cannot be read from {root_text}: {error}"
            ));
        }
    };
    // The configuration's blocks, or the refusal sentence.
    let entries: Vec<Value> = match configuration_blocks_of(text.as_str()) {
        Ok(found) => found,
        Err(error) => {
            return unreadable_reading(format!(
                "{CONFIGURATION_FILE} is a file whose blocks cannot be read from {root_text}. {}",
                error.message(),
            ));
        }
    };
    // Every block of this shape with the package it names.
    let mut blocks: Vec<CoveredBlock> = Vec::new();
    // Each block as written, aligned with `blocks`.
    let mut written: Vec<LayoutBlock> = Vec::new();
    // The packages a block of this shape covers.
    let mut covered_by_a_block: BTreeSet<String> = BTreeSet::new();
    // Faults drawn by a block that names several packages.
    let mut shape_faults: Vec<LayoutBlockFault> = Vec::new();
    for entry in &entries {
        let block: LayoutBlock = block_of(entry);
        if !block.name.starts_with(LAYOUT_BLOCK_PREFIX) {
            continue;
        }
        let jobs: Vec<String> = packages_of(&block.files);
        if jobs.is_empty() {
            continue;
        }
        if jobs.len() > 1 {
            shape_faults.push(LayoutBlockFault {
                block: block.name.clone(),
                message: format!(
                    "The block \"{}\" names {} package folders under package/<job>/{CORE_RUST_FOLDER} ({}), and a layout block of a lifted package names exactly one.",
                    block.name,
                    jobs.len(),
                    jobs.join(", "),
                ),
            });
            continue;
        }
        let job: String = jobs[0].clone();
        let _ = covered_by_a_block.insert(job.clone());
        blocks.push(CoveredBlock {
            block: block.name.clone(),
            job,
        });
        written.push(block);
    }
    // Every fault, shape faults first and then each block's own.
    let mut faults: Vec<LayoutBlockFault> = shape_faults;
    for index in 0..blocks.len() {
        let one: &CoveredBlock = &blocks[index];
        let block: &LayoutBlock = &written[index];
        faults.extend(faults_of_block(
            one.job.as_str(),
            one.block.as_str(),
            block.files.as_slice(),
            &block.rules,
            root,
        ));
    }
    // The covered packages already named, for duplicate detection.
    let mut named: BTreeSet<String> = BTreeSet::new();
    for job in covered {
        if !named.insert((*job).to_string()) {
            faults.push(LayoutBlockFault {
                block: CONFIGURATION_FILE.to_string(),
                message: format!(
                    "The package {job} is named more than once among the packages this project has covered, and each package is named once there."
                ),
            });
            continue;
        }
        if covered_by_a_block.contains(*job) {
            continue;
        }
        faults.push(LayoutBlockFault {
            block: CONFIGURATION_FILE.to_string(),
            message: format!(
                "The package {job} is named among the packages this project has covered, and no block of {CONFIGURATION_FILE} of the shape \"{LAYOUT_BLOCK_PREFIX}<job>\" covers {} with the two allow lists beside its crate.",
                crate_glob_of(job),
            ),
        });
    }
    return LayoutBlocksReading {
        covered: blocks,
        faults,
    };
}

/// What:
///  The layout blocks reading with this project's own covered-package list.
/// Why:
///  The repository's linter check calls the default without repeating the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// layoutBlocksReadingOf({ root });
/// ```
pub fn layout_blocks_reading_of_repository(root: &Path) -> LayoutBlocksReading {
    return layout_blocks_reading_of(root, COVERED_PACKAGES);
}
