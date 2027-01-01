//! What:
//!  Exercises the planted workflow's top-level entry and direct refusal branches.
//! Why:
//!  The evidence folder stays,
//!  the disposable root is removed,
//!  and source,
//!  controls,
//!  baseline and IO failures return their typed errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct runPlant and runPlantedControls failure cases
//! ```

use crate::fuzz_controls_support::{
    disposable,
    object_of,
};
use crate::fuzz_controls_support_fixtures::{
    materialize_plant_repository,
    write_stand_in,
};
use git_policy_cli_container_tests::fuzz_controls_plant::Plant;
use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
use git_policy_cli_container_tests::fuzz_controls_planted_inputs::scratch_base;
use git_policy_cli_container_tests::fuzz_controls_planted_run::{
    PlantedControlsError,
    SupervisedGeneratorControls,
    run_plant_in_copy,
};
use git_policy_cli_container_tests::fuzz_controls_planted_workflow::{
    run_planted_controls,
    run_planted_controls_in_copy,
};
use git_policy_cli_container_tests::fuzz_options_source_file::FuzzSourceFileFinder;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn fuzz_controls_top_level_keeps_evidence_and_removes_root() {
    // What: `parent` holds a fixture repository and working directory for one baseline failure.
    // Why:  The top-level entry creates retained evidence under target/verification and removes its copy root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await assert.rejects(runPlantedControls({ repository, workingDirectory }), /Unplanted generator controls did not pass/);
    // ```
    let parent = disposable("fuzz-controls-top-level-");
    let repo: PathBuf = parent.path().join("repo");
    let working: PathBuf = parent.path().join("cwd");
    let program_directory: PathBuf = parent.path().join("bin");
    if let Err(error) = fs::create_dir_all(repo.as_path()) {
        panic!("create top-level repo: {error}");
    }
    if let Err(error) = fs::create_dir_all(working.as_path()) {
        panic!("create top-level working directory: {error}");
    }
    materialize_plant_repository(repo.as_path());
    let outcome: Value = object_of(vec![
        (
            "stdout",
            Value::from("FAIL [ 0.1s] ( 1/1) controls::tests::baseline\n"),
        ),
        ("stderr", Value::from("baseline error\n")),
        ("status", Value::from(1)),
    ]);
    let program: PathBuf =
        write_stand_in(program_directory.as_path(), &Value::Array(vec![outcome]));
    let program_text: &str = match program.to_str() {
        Some(text) => text,
        None => panic!("stand-in path is UTF-8"),
    };
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program(program_text, Duration::from_secs(10));
    let result = run_planted_controls(repo.as_path(), working.as_path(), &controls);
    let failure = match result {
        Ok(_) => panic!("baseline failure must reject"),
        Err(caught) => caught,
    };
    let evidence: &PathBuf = match &failure.error {
        PlantedControlsError::Unplanted {
            evidence,
        } => evidence,
        other => panic!("expected unplanted refusal, got {other}"),
    };
    assert!(
        evidence.starts_with(working.join("target").join("verification")),
        "evidence lives under the working directory verification folder"
    );
    let baseline_log: PathBuf = evidence.join("baseline.log");
    assert_eq!(
        fs::read_to_string(baseline_log.as_path()).expect("baseline log is readable"),
        "FAIL [ 0.1s] ( 1/1) controls::tests::baseline\n\nbaseline error\n"
    );
    // What: Inspect the scratch parent after return.
    // Why:  The disposable copy root must be removed while evidence stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal((await readdir(scratchBase)).filter((name) => name.startsWith('cli-git-fuzz-planted-')).length, 0);
    // ```
    let scratch: PathBuf = scratch_base(repo.as_path());
    if let Ok(entries) = fs::read_dir(scratch.as_path()) {
        for entry_result in entries {
            let entry = match entry_result {
                Ok(found) => found,
                Err(error) => panic!("read scratch entry: {error}"),
            };
            let name: String = entry.file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("cli-git-fuzz-planted-"),
                "disposable root {name} was removed"
            );
        }
    }
}

#[test]
fn fuzz_controls_missing_module_refuses_before_edit() {
    // What: `root` has an empty wrapper source folder and `evidence` is a disposable folder.
    // Why:  A module file absent from its crate must become the typed source refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runPlant({ root, evidence, plant: plants[0], index: 0 });
    // ```
    let parent = disposable("fuzz-controls-missing-module-");
    let root: PathBuf = parent.path().join("root");
    let source_folder: PathBuf = root
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("src");
    if let Err(error) = fs::create_dir_all(source_folder.as_path()) {
        panic!("create empty source folder: {error}");
    }
    let evidence: PathBuf = parent.path().join("evidence");
    if let Err(error) = fs::create_dir_all(evidence.as_path()) {
        panic!("create evidence folder: {error}");
    }
    let table: Vec<Plant> = plants();
    let first: &Plant = match table.first() {
        Some(plant) => plant,
        None => panic!("planted table is not empty"),
    };
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program("missing-cargo", Duration::from_secs(1));
    let mut finder: FuzzSourceFileFinder = FuzzSourceFileFinder::new();
    let result = run_plant_in_copy(
        root.as_path(),
        evidence.as_path(),
        first,
        0,
        &mut finder,
        &controls,
    );
    let error: PlantedControlsError = match result {
        Ok(_) => panic!("missing module must refuse"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error.to_string().contains("holds 0 source files"),
        "source refusal names the missing module: {error}"
    );
}

#[test]
fn fuzz_controls_controls_start_failure_refuses_after_plant() {
    // What: `root` is a fixture repository whose first plant module exists.
    // Why:  A refused controls start after planting must return the typed controls stage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runPlant({ root, evidence, plant: plants[0], index: 0 });
    // ```
    let parent = disposable("fuzz-controls-start-failure-");
    let root: PathBuf = parent.path().join("root");
    if let Err(error) = fs::create_dir_all(root.as_path()) {
        panic!("create root: {error}");
    }
    materialize_plant_repository(root.as_path());
    let evidence: PathBuf = parent.path().join("evidence");
    if let Err(error) = fs::create_dir_all(evidence.as_path()) {
        panic!("create evidence folder: {error}");
    }
    let table: Vec<Plant> = plants();
    let first: &Plant = match table.first() {
        Some(plant) => plant,
        None => panic!("planted table is not empty"),
    };
    let missing_program: PathBuf = parent.path().join("no-such-program");
    let missing_text: &str = match missing_program.to_str() {
        Some(text) => text,
        None => panic!("missing program path is UTF-8"),
    };
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program(missing_text, Duration::from_secs(1));
    let mut finder: FuzzSourceFileFinder = FuzzSourceFileFinder::new();
    let result = run_plant_in_copy(
        root.as_path(),
        evidence.as_path(),
        first,
        0,
        &mut finder,
        &controls,
    );
    let error: PlantedControlsError = match result {
        Ok(_) => panic!("missing program must refuse"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error.to_string().contains("could not start"),
        "controls refusal names the failed start: {error}"
    );
}

#[test]
fn fuzz_controls_baseline_controls_error_returns_empty_lines() {
    // What: `root` is a fixture repository with a missing controls program.
    // Why:  The workflow reports the controls refusal before any baseline line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runPlantedControlsInCopy({ root, evidence, controls });
    // ```
    let parent = disposable("fuzz-controls-baseline-error-");
    let root: PathBuf = parent.path().join("root");
    let evidence: PathBuf = parent.path().join("evidence");
    if let Err(error) = fs::create_dir_all(root.as_path()) {
        panic!("create root: {error}");
    }
    if let Err(error) = fs::create_dir_all(evidence.as_path()) {
        panic!("create evidence folder: {error}");
    }
    materialize_plant_repository(root.as_path());
    let missing_program: PathBuf = parent.path().join("no-such-program");
    let missing_text: &str = match missing_program.to_str() {
        Some(text) => text,
        None => panic!("missing program path is UTF-8"),
    };
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program(missing_text, Duration::from_secs(1));
    let result = run_planted_controls_in_copy(root.as_path(), evidence.as_path(), &controls);
    let failure = match result {
        Ok(_) => panic!("missing program must reject baseline"),
        Err(caught) => caught,
    };
    assert!(failure.lines.is_empty(), "no baseline line was printed");
    assert_eq!(failure.error.name(), "NativeVerificationError");
    assert!(matches!(
        failure.error,
        PlantedControlsError::Controls { .. }
    ));
}

#[test]
fn fuzz_controls_evidence_write_failure_is_typed_io_error() {
    // What: `evidence_file` is a regular file rather than a folder.
    // Why:  Writing the planted log must return the typed IO refusal with Error class name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(evidence, 'planted-0.log'), run.output); // ENOTDIR
    // ```
    let parent = disposable("fuzz-controls-evidence-io-");
    let root: PathBuf = parent.path().join("root");
    if let Err(error) = fs::create_dir_all(root.as_path()) {
        panic!("create root: {error}");
    }
    materialize_plant_repository(root.as_path());
    let evidence_file: PathBuf = parent.path().join("evidence-file");
    if let Err(error) = fs::write(evidence_file.as_path(), b"not a folder") {
        panic!("write evidence file: {error}");
    }
    let table: Vec<Plant> = plants();
    let first: &Plant = match table.first() {
        Some(plant) => plant,
        None => panic!("planted table is not empty"),
    };
    let program_directory: PathBuf = parent.path().join("bin");
    let outcome: Value = object_of(vec![
        (
            "stdout",
            Value::from("FAIL [ 0.1s] ( 1/1) controls::tests::x\n"),
        ),
        ("stderr", Value::from("")),
        ("status", Value::from(1)),
    ]);
    let program: PathBuf =
        write_stand_in(program_directory.as_path(), &Value::Array(vec![outcome]));
    let program_text: &str = match program.to_str() {
        Some(text) => text,
        None => panic!("stand-in path is UTF-8"),
    };
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program(program_text, Duration::from_secs(10));
    let mut finder: FuzzSourceFileFinder = FuzzSourceFileFinder::new();
    let result = run_plant_in_copy(
        root.as_path(),
        evidence_file.as_path(),
        first,
        0,
        &mut finder,
        &controls,
    );
    let error: PlantedControlsError = match result {
        Ok(_) => panic!("file evidence path must fail"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "Error");
    assert!(matches!(
        error,
        PlantedControlsError::Io {
            operation: "write",
            ..
        }
    ));
}
