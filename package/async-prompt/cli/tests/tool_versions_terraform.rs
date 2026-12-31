#![cfg(unix)]

//! What:
//! Tests the Terraform workspace and version readers.
//! Why:
//! The workspace comes from environment variables and one file without a command,
//! while the version comes from two commands tried in order,
//! and each source needs its own disposable fixture.

use monochromatic_empty_home as _;

mod c_gradle_terraform_package_fixtures;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_terraform_version::parse_terraform_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_terraform_version::read_the_terraform_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_terraform_workspace::read_the_terraform_workspace;

use crate::c_gradle_terraform_package_fixtures::ScratchFolder;
use crate::c_gradle_terraform_package_fixtures::fresh_cancellation;
use crate::c_gradle_terraform_package_fixtures::machine_with_variables;
use crate::c_gradle_terraform_package_fixtures::write_file;

/// The Terraform workspace prefers `TF_WORKSPACE`,
/// then `TF_DATA_DIR` or `.terraform`,
/// then the environment file.
#[test]
fn terraform_workspace_reads_each_source_in_order() {
    let scratch = ScratchFolder::new();
    let folder: PathBuf = scratch.dir("terraform");

    let with_workspace_var = machine_with_variables(&[("TF_WORKSPACE", "prod")]);
    assert_eq!(
        read_the_terraform_workspace(&folder, &with_workspace_var).as_deref(),
        Some("prod")
    );

    let empty_workspace_var = machine_with_variables(&[("TF_WORKSPACE", "")]);
    assert_eq!(
        read_the_terraform_workspace(&folder, &empty_workspace_var).as_deref(),
        Some("")
    );

    let no_variables = machine_with_variables(&[]);
    assert_eq!(
        read_the_terraform_workspace(&folder, &no_variables).as_deref(),
        Some("default")
    );

    write_file(&folder.join(".terraform/environment"), "staging\n");
    assert_eq!(
        read_the_terraform_workspace(&folder, &no_variables).as_deref(),
        Some("staging\n")
    );
    assert_eq!(
        read_the_terraform_workspace(&folder, &with_workspace_var).as_deref(),
        Some("prod")
    );

    let absolute_data: PathBuf = scratch.dir("absolute-data");
    write_file(&absolute_data.join("environment"), "from-absolute");
    let absolute_text: String = absolute_data.to_string_lossy().to_string();
    let absolute_machine = machine_with_variables(&[("TF_DATA_DIR", absolute_text.as_str())]);
    assert_eq!(
        read_the_terraform_workspace(&folder, &absolute_machine).as_deref(),
        Some("from-absolute")
    );

    let relative_dir: PathBuf = scratch.dir("terraform/custom-data");
    write_file(&relative_dir.join("environment"), "from-relative");
    let relative_machine = machine_with_variables(&[("TF_DATA_DIR", "custom-data")]);
    assert_eq!(
        read_the_terraform_workspace(&folder, &relative_machine).as_deref(),
        Some("from-relative")
    );

    let unreadable: PathBuf = scratch.dir("unreadable-workspace");
    fs::create_dir_all(unreadable.join(".terraform/environment")).expect("make environment folder");
    assert_eq!(
        read_the_terraform_workspace(&unreadable, &no_variables),
        None
    );
}

/// Reading the workspace starts no command,
/// even when stand-in Terraform programs are on the search path.
#[test]
fn terraform_workspace_runs_no_command() {
    let scratch = ScratchFolder::new();
    let folder: PathBuf = scratch.dir("terraform");
    let terraform_marker: PathBuf = scratch.path().join("terraform-ran");
    let tofu_marker: PathBuf = scratch.path().join("tofu-ran");
    scratch.write_stand_in(
        "terraform",
        &format!("echo ran > '{}'\n", terraform_marker.display()),
    );
    scratch.write_stand_in("tofu", &format!("echo ran > '{}'\n", tofu_marker.display()));
    let machine = scratch.machine_with_bin();
    assert_eq!(
        read_the_terraform_workspace(&folder, &machine).as_deref(),
        Some("default")
    );
    assert!(!terraform_marker.exists());
    assert!(!tofu_marker.exists());
}

/// The Terraform version parser reads the first line,
/// trims a product prefix,
/// trims whitespace and strips a leading `v`.
#[test]
fn terraform_version_parser_handles_each_output_shape() {
    assert_eq!(
        parse_terraform_version("Terraform v0.12.14").as_deref(),
        Some("0.12.14")
    );
    assert_eq!(
        parse_terraform_version("OpenTofu v1.7.2\non darwin_arm64\n").as_deref(),
        Some("1.7.2")
    );
    assert_eq!(
        parse_terraform_version("Terraform v0.12.14-dev (cca89f74)").as_deref(),
        Some("0.12.14-dev (cca89f74)")
    );
    assert_eq!(
        parse_terraform_version("Terraform v1.2.3  \nsecond line").as_deref(),
        Some("1.2.3")
    );
    // Starship trims the product prefix before trimming whitespace, so leading spaces stay.
    assert_eq!(
        parse_terraform_version("  Terraform  v1.2.3  \n").as_deref(),
        Some("Terraform  v1.2.3")
    );
    assert_eq!(
        parse_terraform_version("Terraform v0.12.13\n\nnew version available\n").as_deref(),
        Some("0.12.13")
    );
    assert_eq!(parse_terraform_version(""), None);
}

/// The Terraform version reader tries terraform first and falls back to tofu on any failure.
#[test]
fn terraform_version_falls_back_from_terraform_to_tofu() {
    let scratch = ScratchFolder::new();
    let folder: PathBuf = scratch.dir("terraform");
    let machine = scratch.machine_with_bin();
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    let tofu_marker: PathBuf = scratch.path().join("tofu-ran");

    scratch.write_stand_in("terraform", "echo 'not found' >&2\nexit 1\n");
    scratch.write_stand_in(
        "tofu",
        &format!(
            "echo ran > '{}'\necho 'OpenTofu v1.7.2'\n",
            tofu_marker.display()
        ),
    );
    let tofu_version = read_the_terraform_version(&folder, &machine, timeout, &cancellation)
        .expect("tofu answers");
    assert_eq!(tofu_version, "v1.7.2");
    assert!(tofu_marker.exists());

    fs::remove_file(&tofu_marker).expect("clear tofu marker");
    scratch.write_stand_in("terraform", "echo 'Terraform v0.12.14'\n");
    let terraform_version = read_the_terraform_version(&folder, &machine, timeout, &cancellation)
        .expect("terraform answers");
    assert_eq!(terraform_version, "v0.12.14");
    assert!(!tofu_marker.exists());

    scratch.write_stand_in("terraform", "exit 0\n");
    scratch.write_stand_in("tofu", "echo 'OpenTofu v1.7.2'\n");
    assert_eq!(
        read_the_terraform_version(&folder, &machine, timeout, &cancellation),
        None
    );

    scratch.write_stand_in("terraform", "exit 1\n");
    scratch.write_stand_in("tofu", "exit 1\n");
    assert_eq!(
        read_the_terraform_version(&folder, &machine, timeout, &cancellation),
        None
    );
}
