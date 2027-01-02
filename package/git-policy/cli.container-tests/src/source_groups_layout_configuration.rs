//! What:
//!  What one repository linter configuration says about lifted packages' layout blocks.
//! Why:
//!  Every layout block naming a core-rust folder is checked for its one package,
//!  and every covered package must be named once and have a block.
//!  Captured from `the-layout-blocks-of-the-repository-configuration.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { COVERED_PACKAGES, CONFIGURATION_FILE, layoutBlocksReadingOf } from './the-layout-blocks-of-the-repository-configuration.ts';
//! ```

/// Import the block fault reader.
use crate::source_groups_layout_block_faults::faults_of_block;
/// Import block records and faults.
use crate::source_groups_layout_block_record::{
    CORE_RUST_FOLDER,
    LAYOUT_BLOCK_PREFIX,
    LayoutBlock,
    LayoutBlockFault,
    block_of,
    crate_glob_of,
    packages_of,
};
/// Import the JSONC block reader.
use crate::source_groups_layout_jsonc::configuration_blocks_of;
/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import JSON values for parsed block entries.
use serde_json::Value;
/// Import paths for the repository root.
use std::path::Path;

/// The packages this project has covered,
/// named by the folder under `package/` their crate stands in.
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

/// The repository linter configuration's file name.
pub const CONFIGURATION_FILE: &str = "monochromatic-lint.config.jsonc";

/// One block of this reading's shape and the package it covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CoveredBlock = { readonly block: string; readonly job: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoveredBlock {
    /// The block's name.
    pub block: String,
    /// The job name of the one package the block covers.
    pub job: String,
}

/// What one configuration says about the layout rules of lifted packages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlocksReading = { readonly covered: readonly CoveredBlock[]; readonly faults: readonly LayoutBlockFault[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutBlocksReading {
    /// Every block of this shape with the one package it covers.
    pub covered: Vec<CoveredBlock>,
    /// Every thing those blocks and the covered list say that the rules refuse.
    pub faults: Vec<LayoutBlockFault>,
}

/// Everything one configuration says about the layout rules of lifted packages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await layoutBlocksReadingOf({ root, covered = COVERED_PACKAGES })
/// ```
pub fn layout_blocks_reading_of(
    root: &Path,
    covered: Option<&[String]>,
) -> LayoutBlocksReading {
    // The configuration's whole text, or the operating system's refusal.
    let text: String = match std::fs::read_to_string(root.join(CONFIGURATION_FILE)) {
        Ok(found) => found,
        Err(error) => {
            return LayoutBlocksReading {
                covered: Vec::new(),
                faults: vec![LayoutBlockFault {
                    block: CONFIGURATION_FILE.to_string(),
                    message: format!(
                        "The configuration {CONFIGURATION_FILE} cannot be read from {}: {error}",
                        root.display()
                    ),
                }],
            };
        }
    };
    // The configuration's blocks, or its reader's refusal.
    let parsed: Vec<Value> = match configuration_blocks_of(&text) {
        Ok(found) => found,
        Err(error) => {
            return LayoutBlocksReading {
                covered: Vec::new(),
                faults: vec![LayoutBlockFault {
                    block: CONFIGURATION_FILE.to_string(),
                    message: format!(
                        "{CONFIGURATION_FILE} is a file whose blocks cannot be read from {}. {}",
                        root.display(),
                        error.message()
                    ),
                }],
            };
        }
    };
    // The blocks of this shape and each block's written record.
    let mut blocks: Vec<CoveredBlock> = Vec::new();
    let mut written: Vec<LayoutBlock> = Vec::new();
    // The packages a block of this shape covers.
    let mut covered_by_a_block: Vec<String> = Vec::new();
    // The shape faults in configuration order.
    let mut faults: Vec<LayoutBlockFault> = Vec::new();
    for entry in &parsed {
        let block: LayoutBlock = block_of(entry);
        if !block.name.starts_with(LAYOUT_BLOCK_PREFIX) {
            continue;
        }
        let jobs: Vec<String> = packages_of(&block.files);
        if jobs.is_empty() {
            continue;
        }
        if jobs.len() > 1 {
            faults.push(LayoutBlockFault {
                block: block.name.clone(),
                message: format!(
                    "The block \"{}\" names {} package folders under package/<job>/{CORE_RUST_FOLDER} ({}), and a layout block of a lifted package names exactly one.",
                    block.name,
                    jobs.len(),
                    jobs.join(", ")
                ),
            });
            continue;
        }
        let job: String = jobs.first().cloned().unwrap_or_default();
        covered_by_a_block.push(job.clone());
        blocks.push(CoveredBlock {
            block: block.name.clone(),
            job,
        });
        written.push(block);
    }
    // Each block's own faults in configuration order.
    for (index, one) in blocks.iter().enumerate() {
        let block = match written.get(index) {
            Some(found) => found,
            None => continue,
        };
        let block_faults = faults_of_block(&one.job, &one.block, &block.files, &block.rules, root);
        faults.extend(block_faults);
    }
    // The covered packages, defaulting to this project's list.
    let default_covered: Vec<String> = COVERED_PACKAGES
        .iter()
        .map(|name| return name.to_string())
        .collect();
    let covered_list: &[String] = covered.unwrap_or(&default_covered);
    // The packages already named in the covered list.
    let mut named: Vec<String> = Vec::new();
    for job in covered_list {
        if named.contains(job) {
            faults.push(LayoutBlockFault {
                block: CONFIGURATION_FILE.to_string(),
                message: format!(
                    "The package {job} is named more than once among the packages this project has covered, and each package is named once there."
                ),
            });
            continue;
        }
        named.push(job.clone());
        if covered_by_a_block.contains(job) {
            continue;
        }
        faults.push(LayoutBlockFault {
            block: CONFIGURATION_FILE.to_string(),
            message: format!(
                "The package {job} is named among the packages this project has covered, and no block of {CONFIGURATION_FILE} of the shape \"{LAYOUT_BLOCK_PREFIX}<job>\" covers {} with the two allow lists beside its crate.",
                crate_glob_of(job)
            ),
        });
    }
    return LayoutBlocksReading {
        covered: blocks,
        faults,
    };
}
