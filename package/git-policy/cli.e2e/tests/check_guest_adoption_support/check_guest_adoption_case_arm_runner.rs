//! Runs one direct adoption arm case and compares its returned value or refusal.

use crate::probe;
use crate::support::{
    CaseFolder,
    ReferenceCase,
};
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_adoption_arm::run_the_adoption;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_adoption_crate_build::{
    CrateBuildSuite,
    build_in_guest,
};
use git_policy_cli_e2e::check_guest_adoption_delegation_arm::delegation;
use git_policy_cli_e2e::check_guest_adoption_holder_scan_arm::holder_scan_arms;
use git_policy_cli_e2e::check_guest_adoption_snapdir_arm::snapdir_matrix;
use git_policy_cli_e2e::check_guest_adoption_store_dataset::{
    publication_fsync,
    store_dataset,
};
use git_policy_cli_e2e::check_guest_adoption_sweep_arm::sweep_arms;
use git_policy_cli_e2e::check_guest_adoption_unmount_arm::unmount_arms;

/// Build one backend target from its recorded kind word.
pub fn target_of(word: &str) -> AdoptionGuestTarget {
    let backend = resolve_guest_backend(Some(word), None)
        .unwrap_or_else(|error| panic!("backend {word} resolves: {}", error.message()));
    return AdoptionGuestTarget::from_backend(backend, "");
}

/// Run one direct arm case and answer its returned value or refusal.
pub fn run_direct(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> Result<Option<String>, GuestScriptRefusal> {
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("");
    let target: AdoptionGuestTarget = target_of(backend_word);
    let chosen: GuestChosen = GuestChosen {
        name: test_case
            .chosen_name
            .clone()
            .unwrap_or_else(|| return String::from("git-policy-cli-adoption")),
        log_dir: folder.logs.to_string_lossy().into_owned(),
    };
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let module: &str = test_case.module.as_deref().unwrap_or("");
    let function: &str = test_case.function.as_deref().unwrap_or("");
    return match (module, function) {
        ("adoption-arm.ts", "runTheAdoption") => {
            run_the_adoption(&mut runner, &mut prepared, &target, &chosen).map(Some)
        }
        ("store-dataset-and-fsync.ts", "publicationFsync") => {
            publication_fsync(&mut runner, &mut prepared, &target, &chosen).map(Some)
        }
        ("store-dataset-and-fsync.ts", "storeDataset") => {
            store_dataset(&mut runner, &target, &chosen).map(|()| return None)
        }
        ("sweep-arm.ts", "sweepArms") => {
            sweep_arms(&mut runner, &mut prepared, &target, &chosen).map(Some)
        }
        ("holder-scan-arm.ts", "holderScanArms") => {
            holder_scan_arms(&mut runner, &mut prepared, &target, &chosen).map(Some)
        }
        ("unmount-arm.ts", "unmountArms") => {
            unmount_arms(&mut runner, &mut prepared, &target, &chosen).map(Some)
        }
        ("delegation-arm.ts", "delegation") => delegation(&mut runner, &target, &chosen).map(Some),
        ("snapdir-arm.ts", "snapdirMatrix") => {
            snapdir_matrix(&mut runner, &target, &chosen).map(Some)
        }
        ("crate-build.ts", "buildInGuest") => {
            let package_root = probe::materialize_package_root(folder.path());
            let suite: CrateBuildSuite = match test_case.suite.as_deref() {
                Some("add") => CrateBuildSuite::Add,
                Some("batch") => CrateBuildSuite::Batch,
                _ => CrateBuildSuite::Adoption,
            };
            build_in_guest(
                &mut runner,
                &mut prepared,
                &target,
                &chosen,
                package_root.as_path(),
                suite,
            )
            .map(|()| return None)
        }
        _ => panic!("unknown direct case {} {module} {function}", test_case.name),
    };
}

/// Compare the normalized outcome of one direct call with the reference.
pub fn check_direct_outcome(
    test_case: &ReferenceCase,
    result: &Result<Option<String>, GuestScriptRefusal>,
    folder: &CaseFolder,
) {
    if test_case.outcome.ok == Some(true) {
        let value = result.as_ref().unwrap_or_else(|error| {
            panic!("{} returned error {}", test_case.name, error.message())
        });
        let expected = test_case.outcome.value.as_deref();
        let actual: Option<String> = value
            .as_deref()
            .map(|text| return probe::normalize(text, folder.path()));
        assert_eq!(actual.as_deref(), expected, "value of {}", test_case.name);
        return;
    }
    let error = match result {
        Ok(_) => panic!("{} should refuse", test_case.name),
        Err(found) => found,
    };
    let expected = test_case
        .outcome
        .error
        .as_ref()
        .unwrap_or_else(|| panic!("{} has a recorded error", test_case.name));
    assert_eq!(
        error.name(),
        expected.name.as_str(),
        "name of {}",
        test_case.name
    );
    assert_eq!(
        probe::normalize(error.message(), folder.path()).as_str(),
        expected.message.as_str(),
        "message of {}",
        test_case.name
    );
}
