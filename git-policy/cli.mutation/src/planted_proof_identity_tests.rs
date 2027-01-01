//! What:
//!  Sidecar test that an independent filesystem reader reproduces the identity of the compiled-in harness files.
//! Why:
//!  The proof identity must name the runner and judge sources that actually run,
//!  not a stale literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runningPlantedHarnessId()).toBe(await plantedHarnessDigest(sources));
//! ```

/// What:
/// `PlantedHarnessSources` is the record of the folder and files the filesystem reader hashes,
/// `RUNNING_SOURCES` lists the compiled-in runner and judge sources,
/// `planted_harness_digest` digests one source file
/// and `running_planted_harness_id` answers the compiled runner's identity.
/// Why:
/// this test compares the compiled-in identity against an independent filesystem read.
use super::{
    PlantedHarnessSources,
    RUNNING_SOURCES,
    planted_harness_digest,
    running_planted_harness_id,
};
/// What:
/// `Path` is a borrowed filesystem path used here for the source folder;
/// its sibling `PathBuf` would own a copy this test never needs.
/// Why:
/// the test joins its source folder with the manifest directory.
use std::path::Path;

/// What:
/// `running_harness_names_the_sources_that_run_and_judge_the_controls()` checks the compiled runner identity matches the digest of the source files on disk.
/// Why:
/// the proof identity must name the runner and judge sources that actually run,
/// not a stale literal.
#[test]
fn running_harness_names_the_sources_that_run_and_judge_the_controls() {
    let mut files: Vec<String> = Vec::with_capacity(RUNNING_SOURCES.len());
    for (name, _) in RUNNING_SOURCES {
        files.push((*name).to_owned());
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = planted_harness_digest(&PlantedHarnessSources {
        directory: &folder,
        files: &files,
    })
    .expect("the runner and judge sources used at build time");
    assert_eq!(running_planted_harness_id(), read);
    assert!(
        files
            .iter()
            .any(|file| return file.ends_with("planted_evidence_outcome.rs"))
    );
    assert!(
        files
            .iter()
            .any(|file| return file.ends_with("base_image_command_process.rs"))
    );
    assert!(
        files
            .iter()
            .any(|file| return file.ends_with("planted_guards_run_control.rs"))
    );
}
