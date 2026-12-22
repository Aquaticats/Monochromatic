//! Controls for the rented machine cleanup and refusal behavior ported from
//! `package/git-policy/cli/bin/native-rented-machine.unit.test.ts`.

#[path = "assert_machine_cleanup_after_refusals_support/mod.rs"]
mod support;

use git_policy_cli_container_tests::remote_machine_interrupt_notice::{
    INTERRUPT_SIGNALS,
    InterruptSignalRegistrar,
    InterruptWatch,
};
use git_policy_cli_container_tests::remote_machine_machines_of_a_round::prefix_of_the_machines_name;
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::{
    RENTED_GIT_LFS_RELEASE,
    RENTED_GIT_LFS_TARBALL_URL,
    RENTED_GIT_MANPAGES_TARBALL_URL,
    RENTED_GIT_RELEASE,
    RENTED_GIT_TARBALL_URL,
    RENTED_OPENSSH_PREFIX,
    RENTED_OPENSSH_PRIVSEP_PATH,
    RENTED_OPENSSH_RELEASE,
    RENTED_OPENSSH_TARBALL_URL,
};
use git_policy_cli_container_tests::remote_prepare_machine_constants::{
    RUSTUP_INIT_RELEASE,
    RUSTUP_INIT_SHA256,
    RUSTUP_INIT_URL,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use support::page_machine_names::machine_names_in_page;
use support::report_cases::replay_report_case;
use support::report_cases::repository_root;

#[derive(Default)]
struct FakeRegistrar {
    registered: Vec<String>,
    unregistered: Vec<String>,
}

impl InterruptSignalRegistrar for FakeRegistrar {
    fn register(&mut self, signal: &str) {
        self.registered.push(signal.to_owned());
    }

    fn unregister(&mut self, signal: &str) {
        self.unregistered.push(signal.to_owned());
    }
}

#[test]
fn interrupt_watch_registers_and_removes_the_named_signals() {
    let expected: Vec<String> = INTERRUPT_SIGNALS
        .iter()
        .map(|signal| return (*signal).to_owned())
        .collect();
    let mut registrar = FakeRegistrar::default();
    {
        let mut watch = InterruptWatch::install(&mut registrar);
        watch.dispose();
        watch.dispose();
    }
    assert_eq!(registrar.registered, expected);
    assert_eq!(registrar.unregistered, expected);
}

#[test]
fn git_tarball_url_ends_with_its_release_archive() {
    let expected_suffix: String = format!("{RENTED_GIT_RELEASE}.tar.xz");
    assert!(
        RENTED_GIT_TARBALL_URL.ends_with(expected_suffix.as_str()),
        "{RENTED_GIT_TARBALL_URL} does not end with {expected_suffix}"
    );
}

#[test]
fn git_lfs_tarball_url_ends_with_its_release_archive() {
    let expected_suffix: String = format!(
        "v{RENTED_GIT_LFS_RELEASE}/git-lfs-linux-amd64-v{RENTED_GIT_LFS_RELEASE}.tar.gz"
    );
    assert!(
        RENTED_GIT_LFS_TARBALL_URL.ends_with(expected_suffix.as_str()),
        "{RENTED_GIT_LFS_TARBALL_URL} does not end with {expected_suffix}"
    );
}

#[test]
fn git_manpages_tarball_url_ends_with_its_release_archive() {
    let expected_suffix: String = format!("git-manpages-{RENTED_GIT_RELEASE}.tar.xz");
    assert!(
        RENTED_GIT_MANPAGES_TARBALL_URL.ends_with(expected_suffix.as_str()),
        "{RENTED_GIT_MANPAGES_TARBALL_URL} does not end with {expected_suffix}"
    );
}

#[test]
fn openssh_tarball_url_and_privsep_path_sit_under_their_release_and_prefix() {
    let archive_suffix: String = format!("{RENTED_OPENSSH_RELEASE}.tar.gz");
    assert!(
        RENTED_OPENSSH_TARBALL_URL.ends_with(archive_suffix.as_str()),
        "{RENTED_OPENSSH_TARBALL_URL} does not end with {archive_suffix}"
    );
    let prefix_start: String = format!("{RENTED_OPENSSH_PREFIX}/");
    assert!(
        RENTED_OPENSSH_PRIVSEP_PATH.starts_with(prefix_start.as_str()),
        "{RENTED_OPENSSH_PRIVSEP_PATH} does not start with {prefix_start}"
    );
}

#[test]
fn zfs_guest_recipe_pins_match_rented_preparation_rustup_release() {
    let recipe_path: PathBuf = repository_root()
        .join("package/zfs/request-to-openzfs-kernel-device/e2e/fixture.rust-tools-for-guest-builds.ts");
    let recipe: String = fs::read_to_string(recipe_path.as_path()).expect("ZFS guest recipe is readable");
    let release_line: String = format!("const RUSTUP_VERSION = '{RUSTUP_INIT_RELEASE}';");
    assert!(recipe.contains(release_line.as_str()), "recipe names release {RUSTUP_INIT_RELEASE}");
    let digest_line: String = format!("const RUSTUP_INIT_SHA256 = '{RUSTUP_INIT_SHA256}';");
    assert!(recipe.contains(digest_line.as_str()), "recipe names the rented preparation digest");
    let url_template: &str = "`https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init`";
    assert!(recipe.contains(url_template), "recipe archive URL uses RUSTUP_VERSION");
    let expected_url: String = format!(
        "https://static.rust-lang.org/rustup/archive/{RUSTUP_INIT_RELEASE}/x86_64-unknown-linux-gnu/rustup-init"
    );
    assert_eq!(RUSTUP_INIT_URL, expected_url);
}

#[test]
fn create_reports_reusing_an_ovh_listed_machine_without_making_one() {
    replay_report_case("create/reuse-listed");
}

#[test]
fn create_reports_making_an_ovh_machine_when_the_listing_is_empty() {
    replay_report_case("create/create-none");
}

#[test]
fn destroy_ovh_reports_each_machine_of_the_rounds_prefix() {
    replay_report_case("destroy/ends-two");
}

#[test]
fn destroy_ovh_reports_only_the_rounds_prefix_machines() {
    replay_report_case("destroy/filters-other-prefixes");
}

#[test]
fn destroy_ovh_reports_other_machines_but_not_the_unlisted_own_name() {
    replay_report_case("destroy/ends-others-not-self");
}

#[test]
fn destroy_ovh_reports_the_survivor_and_its_command_after_a_failed_step() {
    replay_report_case("destroy/second-step-fails-still-standing");
}

#[test]
fn destroy_ovh_reports_each_survivor_and_its_command_when_two_steps_fail() {
    replay_report_case("destroy/both-survive-fail");
}

#[test]
fn destroy_ovh_reports_the_failed_machine_gone_when_no_machine_remains() {
    replay_report_case("destroy/first-fails-listing-empty");
}

#[test]
fn destroy_virtual_provider_passes_its_backend_and_reports_its_own_name() {
    replay_report_case("destroy/virtual-provider");
}

#[test]
fn documentation_sample_names_are_refused_by_prefix_check() {
    let pages: [&str; 5] = [
        "package/git-policy/cli/README.md",
        "package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md",
        "package/git-policy/cli/bin/native-rented-machine.ts",
        "package/git-policy/cli/bin/native-rented-gate-options.ts",
        "package/git-policy/cli/bin/native-rented-gate.ts",
    ];
    let sample_machine: &str = "sample-r1";
    let root: PathBuf = repository_root();
    let mut shown: BTreeSet<String> = BTreeSet::new();
    for page in pages {
        let text: String = match fs::read_to_string(root.join(page)) {
            Ok(text) => text,
            Err(error) => panic!("page {page} is readable: {error}"),
        };
        let page_names: Vec<String> = machine_names_in_page(text.as_str());
        assert!(
            page_names.iter().any(|name| return name == sample_machine),
            "page {page} shows {sample_machine}"
        );
        for name in page_names {
            shown.insert(name);
        }
    }
    let sorted_names: Vec<String> = shown.into_iter().collect();
    assert_eq!(sorted_names, vec![String::from(sample_machine)]);
    for name in sorted_names {
        let refusal = prefix_of_the_machines_name(name.as_str())
            .expect_err("sample name is refused by the prefix check");
        assert_eq!(refusal.name(), "RentedMachineError");
        assert!(refusal.message().contains(
            "does not begin with two lowercase Latin letters and a hyphen"
        ));
    }
}
