//! Guards that each adoption guest arm step runs every arm its nextest
//! filterset selects and keeps every arm's output and status line.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// The committed reference cases,
/// baked into the test binary.
const CASES_JSON: &str = include_str!("../fixtures/guest-adoption/cases.json");

/// One recorded artifact file.
#[derive(Deserialize)]
struct ArtifactFile {
    /// File content.
    content: String,
}

/// One recorded case's artifacts.
#[derive(Deserialize)]
struct Artifacts {
    /// Files keyed by relative path.
    files: BTreeMap<String, ArtifactFile>,
}

/// One recorded reference case.
#[derive(Deserialize)]
struct ReferenceCase {
    /// Case name.
    name: String,
    /// Recorded artifacts.
    artifacts: Artifacts,
}

/// The three arm step cases,
/// their script artifacts and filtersets.
const ARM_STEPS: [(&str, &str, &str, &str); 3] = [
    (
        "direct-adoption-success",
        "guest-adoption.log.step.sh",
        "test(zfs_adoption_guest)",
        "../cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_adoption_guest_tests.rs",
    ),
    (
        "direct-sweep-success",
        "guest-sweep.log.step.sh",
        "test(zfs_sweep_guest)",
        "../cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs",
    ),
    (
        "direct-unmount-success",
        "guest-unmount.log.step.sh",
        "test(zfs_unmount_guest)",
        "../cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_unmount_guest_tests.rs",
    ),
];

#[test]
fn adoption_guest_arm_commands_run_every_selected_arm() {
    let cases: Vec<ReferenceCase> =
        serde_json::from_str(CASES_JSON).expect("reference cases parse");
    for (case_name, script_name, filterset, module) in ARM_STEPS {
        let test_case = cases
            .iter()
            .find(|candidate| return candidate.name == case_name)
            .expect("arm case exists");
        let file = test_case
            .artifacts
            .files
            .get(script_name)
            .expect("step script artifact exists");
        assert!(file.content.contains("--no-fail-fast"));
        assert!(file.content.contains("--no-capture"));
        assert!(file.content.contains("--status-level all"));
        assert!(file.content.contains(filterset));
        let module_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(module);
        let text = fs::read_to_string(module_path.as_path())
            .expect("guest test module source is read");
        let tests: usize = text
            .lines()
            .filter(|line| return line.trim() == "#[test]")
            .count();
        assert!(tests > 1, "module {module} selects more than one test");
    }
}
