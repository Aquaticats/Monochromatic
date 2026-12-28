//! TypeScript unit-test terms for the preparation and gate scripts,
//! checked in Rust.

#[path = "remote_prepare_script_terms_support/mod.rs"]
mod script_support;

use script_support::field;
use script_support::load_fixture;
use script_support::pins_from_fixture;
use script_support::repository_root;

use git_policy_cli_container_tests::container_image_containerfile::TestContainerfileInput;
use git_policy_cli_container_tests::container_image_containerfile::test_containerfile;
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::*;
use git_policy_cli_container_tests::remote_prepare_gate_call_script::gate_call_prepare_script_of;
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::*;
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    ACCOUNT_WORDS,
    GATE_END_MARK,
    RENTED_CHECK_CRATE_MANIFESTS,
    STAMP_FILTER,
    check_path_assignment,
    line_as_the_account,
};
use git_policy_cli_container_tests::remote_prepare_gate_scripts::{
    checks_script_of,
    gate_script_of,
};
use git_policy_cli_container_tests::remote_prepare_machine_constants::*;
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
use git_policy_cli_container_tests::remote_prepare_prepare_script::prepare_script_of;
use git_policy_cli_container_tests::remote_prepare_release_types::RentedMachinePins;
use git_policy_cli_container_tests::rented_options_shared_constants::GATE_END_MARK as SHARED_GATE_END;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
#[test]
fn gate_preparation_covers_linter_and_leaves_pants_to_the_shared_preparation() {
    let fixture: Value = load_fixture("scripts.json");
    let pins: RentedMachinePins = pins_from_fixture(&fixture["fixturePins"]);
    let script: String = gate_preparation_script_of(&pins);
    let linter_tarball: &str = "/root/monochromatic-lint.tar.gz";
    assert!(script.contains(&format!(
        "curl --fail --location --retry 2 --max-time 600 --output {linter_tarball} {}",
        pins.lint.tarball_url
    )));
    assert!(script.contains(&format!(
        "printf '%s  %s\\n' {} {linter_tarball} | sha256sum --check --strict -",
        pins.lint.tarball_sha256
    )));
    assert!(script.contains(&format!(
        "tar --extract --gzip --file {linter_tarball} --directory {RENTED_LINTER_PREFIX} --strip-components=1"
    )));
    assert!(script.contains(&format!(
        "ln --force --symbolic {RENTED_LINTER_PREFIX}/monochromatic-lint /usr/local/bin/monochromatic-lint"
    )));
    assert!(script.contains("monochromatic-lint --version"));
    assert!(script.contains(GATE_PREPARATION_ALREADY_LINE));
    // Pants is installed by the shared preparation, once:
    // a second `pants --version` as root downloads a second copy of Pants.
    assert!(!script.contains("pants --version"));
    assert!(!script.contains(pins.pants.tarball_url.as_str()));
    let prepare: String = prepare_script_of(&pins);
    assert!(prepare.contains(pins.pants.tarball_url.as_str()));
    assert!(prepare.contains(&format!(
        "printf '%s  %s\\n' {} /root/pants | sha256sum --check --strict -",
        pins.pants.tarball_sha256
    )));
    assert!(prepare.contains(&format!("if test ! -x {RENTED_PANTS_PREFIX}/pants; then")));
    assert!(prepare.contains(&format!(
        "ln --force --symbolic {RENTED_PANTS_PREFIX}/pants /usr/local/bin/pants"
    )));
    assert!(prepare.contains("pants --version"));
    assert!(!prepare.contains("/usr/local/bin/launcher"));

    let gate: String = gate_script_of("/mnt/shared/subject.tar.gz", 900, None);
    let checks: String = checks_script_of("/mnt/shared/subject.tar.gz", 900, None);
    assert!(gate.contains(":/usr/local/bin:"));
    assert!(checks.contains(":/usr/local/bin:"));
    assert!(gate.contains("step_here build-context-folder"));
    assert!(!gate.contains("launcher-build"));
    assert!(!checks.contains("launcher-build"));
    for script_text in [&gate, &checks] {
        let install_at: usize = script_text
            .find("pnpm install --frozen-lockfile")
            .expect("install");
        let check_at: usize = script_text
            .find(&format!(
                "env {} timeout 900 'pants' '--no-pantsd' 'export-codegen'",
                check_path_assignment()
            ))
            .expect("check command");
        assert!(check_at > install_at);
    }
}

/// What:
///  Checks that no preparation script installs or names the environment launcher.
/// Why:
///  the launcher package and its command are going,
///  and a rented machine must prepare itself without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(script).not.toContain('/usr/local/bin/launcher');
/// ```
#[test]
fn preparations_install_no_environment_launcher() {
    // `fixture` is the committed machine preparation corpus with the pins the scripts read.
    let fixture: Value = load_fixture("scripts.json");
    // `pins` are the releases the scripts name.
    let pins: RentedMachinePins = pins_from_fixture(&fixture["fixturePins"]);
    // `scripts` are every preparation and gate script a rented machine runs.
    let scripts: [String; 4] = [
        prepare_script_of(&pins),
        gate_call_prepare_script_of(&pins, None),
        gate_script_of("/mnt/shared/subject.tar.gz", 900, None),
        checks_script_of("/mnt/shared/subject.tar.gz", 900, None),
    ];
    for script in scripts {
        for forbidden in [
            "/usr/local/bin/launcher",
            "package/environment/launcher",
            "installing the environment launcher",
            "@monochromatic-dev/environment-launcher",
            "'launcher' 'exec' '--'",
        ] {
            assert!(
                !script.contains(forbidden),
                "the generated script still names {forbidden}: {script}"
            );
        }
    }
}

/// What:
///  Checks the ZFS guest recipe pins the same rustup release and digest as the rented preparation.
/// Why:
///  two guest tools that move apart would install different installers from the same lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recipe).toContain(`const RUSTUP_VERSION = '${RUSTUP_INIT_RELEASE}';`);
/// expect(recipe).toContain(`const RUSTUP_INIT_SHA256 = '${RUSTUP_INIT_SHA256}';`);
/// ```
#[test]
fn zfs_guest_recipe_pins_the_same_rustup_release_digest_and_archive_url() {
    // `root` is the repository root above this sidecar crate.
    let root: PathBuf = repository_root();
    // `recipe_path` is the ZFS guest recipe's Rust tools fixture file.
    let recipe_path: PathBuf = root.join(
        "package/zfs/request-to-openzfs-kernel-device/e2e/fixture.rust-tools-for-guest-builds.ts",
    );
    // `recipe` is the recipe file's whole text.
    let recipe: String = fs::read_to_string(recipe_path.as_path()).expect("ZFS recipe reads");
    assert!(recipe.contains(&format!("const RUSTUP_VERSION = '{RUSTUP_INIT_RELEASE}';")));
    assert!(recipe.contains(&format!(
        "const RUSTUP_INIT_SHA256 = '{RUSTUP_INIT_SHA256}';"
    )));
    assert!(recipe.contains("`https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init`"));
}

/// What:
///  Checks every check line runs Pants directly with only the repository's package command folder added to its path.
/// Why:
///  the checks no longer go through the environment launcher,
///  and the package commands stand in the repository's `node_modules/.bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(line).toContain(`env ${checkPathAssignment()} timeout 900 'pants'`);
/// ```
#[test]
fn every_check_call_puts_only_the_repository_package_commands_on_path() {
    // `command_words` are the quoted Pants words each check line carries.
    let command_words: String = String::from("'pants' '--no-pantsd' 'export-codegen'");
    // `path_assignment` is the one variable assignment each check line makes.
    let path_assignment: String = check_path_assignment();
    for script in [
        gate_script_of("subject.tar.gz", 900, None),
        checks_script_of("subject.tar.gz", 900, None),
    ] {
        // `check_lines` are the generated subshell lines that start the checks.
        let check_lines: Vec<&str> = script
            .lines()
            .filter(|line| return line.starts_with("( set -o pipefail"))
            .collect();
        assert_eq!(check_lines.len(), RECORDED_CHECK_TASKS.len());
        for line in check_lines {
            let account_words: String = ACCOUNT_WORDS.join(" ");
            let expected_prefix: String =
                format!("{account_words} env {path_assignment} timeout 900 {command_words} ");
            assert!(
                line.contains(expected_prefix.as_str()),
                "check line lacks {expected_prefix}: {line}"
            );
            for variable in [
                "ANDROID_HOME",
                "ANDROID_SDK_ROOT",
                "JAVA_HOME",
                "RUSTUP_TOOLCHAIN",
                "SLINT_EMIT_DEBUG_INFO",
                "SLINT_ENABLE_EXPERIMENTAL_FEATURES",
            ] {
                assert!(
                    !line.contains(&format!("{variable}=")),
                    "check line sets {variable}: {line}"
                );
            }
        }
    }
}

#[test]
fn locked_pins_match_the_lock_rows() {
    let root: PathBuf = repository_root();
    let lock_text: String = fs::read_to_string(root.join("chromapm.lock.json")).expect("lock");
    let lock: Value = serde_json::from_str(lock_text.as_str()).expect("lock JSON");
    let pins = repository_rented_machine_pins().expect("pins");
    let tools: &Value = &lock["tools"];
    let lint_row: &Value = &tools["cargo:monochromatic-lint"];
    assert_eq!(pins.lint.release, field(lint_row, "version"));
    let artifact: &Value = &lint_row["artifacts"]["linux-x64"];
    assert_eq!(pins.lint.tarball_url, field(artifact, "url"));
    assert_eq!(pins.lint.tarball_sha256, field(artifact, "sha256"));
    assert_eq!(pins.pnpm.release, field(&tools["pnpm"], "version"));
    assert_eq!(
        pins.pnpm.tarball_url,
        field(&tools["pnpm"]["artifacts"]["linux-x64"], "url")
    );
    assert_eq!(pins.node.release, field(&tools["node"], "version"));
    assert_eq!(pins.pants.release, field(&tools["pants"], "version"));
    assert_eq!(pins.pwsh.release, field(&tools["pwsh"], "version"));
    assert_eq!(
        pins.pwsh.tarball_url,
        field(&tools["pwsh"]["artifacts"]["linux-x64"], "url")
    );
    assert_eq!(
        pins.pwsh.tarball_sha256,
        field(&tools["pwsh"]["artifacts"]["linux-x64"], "sha256")
    );
    assert_eq!(pins.rust, field(&tools["rust"], "version"));
    assert_eq!(
        pins.nextest,
        field(&tools["cargo:cargo-nextest"], "version")
    );
}

#[test]
fn prepare_script_covers_the_machine_unit_terms() {
    let fixture: Value = load_fixture("scripts.json");
    let pins: RentedMachinePins = pins_from_fixture(&fixture["fixturePins"]);
    let script: String = prepare_script_of(&pins);
    assert!(RENTED_MACHINE_PACKAGES.contains(&"openssh-client"));
    assert!(RENTED_MACHINE_PACKAGES.contains(&"openssh-server"));
    assert!(!RENTED_MACHINE_PACKAGES.contains(&"git-lfs"));
    for name in ["bc", "bison", "flex", "kmod", "libelf-dev", "python3"] {
        assert!(RENTED_MACHINE_PACKAGES.contains(&name));
    }
    assert!(script.contains(&format!(
        "for package in {}; do",
        RENTED_MACHINE_PACKAGES.join(" ")
    )));
    assert!(script.contains("dpkg-query --list \"$package\""));
    assert!(script.contains("grep --quiet '^ii'"));
    assert!(script.contains(&format!(
        "rustup toolchain install {} --profile minimal --component clippy --component rustfmt --no-self-update",
        pins.rust
    )));
    assert!(script.contains(&format!("rustup default {}", pins.rust)));
    assert!(script.contains("--component rustfmt"));
    assert!(script.contains(&format!("{NEXTEST_DOWNLOAD_URL}/{}/linux", pins.nextest)));
    assert!(script.contains(&format!(
        "printf '%s  %s\\n' {RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -"
    )));
    assert!(script.contains(RUSTUP_INIT_URL));
    assert!(script.contains(RENTED_GIT_TARBALL_URL));
    assert!(script.contains(&format!(
        "printf '%s  %s\\n' {RENTED_GIT_TARBALL_SHA256} /root/git.tar.xz | sha256sum --check --strict -"
    )));
    assert!(script.contains(&format!("prefix={RENTED_GIT_PREFIX}")));
    assert!(script.contains("NO_GETTEXT=1"));
    assert!(script.contains(&format!(
        "if test -L /usr/bin/git || ! test /usr/bin/git -ef {RENTED_GIT_PREFIX}/bin/git; then"
    )));
    assert!(script.contains(&format!(
        "  ln --force {RENTED_GIT_PREFIX}/bin/git /usr/bin/git"
    )));
    assert!(!script.contains(&format!(
        "ln --force --symbolic {RENTED_GIT_PREFIX}/bin/git /usr/bin/git"
    )));
    assert!(script.contains(RENTED_GIT_LFS_TARBALL_URL));
    assert!(script.contains(&format!(
        "install --mode=0755 /root/git-lfs-{RENTED_GIT_LFS_RELEASE}/git-lfs {RENTED_GIT_LFS_PREFIX}/git-lfs"
    )));
    assert!(script.contains(&format!("mkdir --parents {RENTED_GIT_PREFIX}/etc")));
    let path_line: usize = script
        .find(&format!("export PATH={RENTED_GIT_PREFIX}/bin:$PATH"))
        .expect("pinned Git path");
    let filters_line: usize = script
        .find("git lfs install --skip-repo --system")
        .expect("pinned Git system filters");
    assert!(
        path_line < filters_line,
        "the filters use the pinned Git on PATH"
    );
    assert!(
        script
            .find(&format!("mkdir --parents {RENTED_GIT_PREFIX}/etc"))
            .expect("system config folder")
            < filters_line,
        "the system config folder exists before git-lfs writes it"
    );
    assert!(script.contains(RENTED_GIT_MANPAGES_TARBALL_URL));
    assert!(script.contains("dpkg-divert --quiet --remove --rename /usr/bin/man"));
    assert!(script.contains("mandb --quiet"));
    assert!(script.contains(pins.pnpm.tarball_url.as_str()));
    assert!(script.contains(&format!(
        "ln --force --symbolic {RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm"
    )));
    assert!(script.contains(RENTED_OPENSSH_TARBALL_URL));
    assert!(script.contains(&format!(
        "--with-privsep-path={RENTED_OPENSSH_PRIVSEP_PATH}"
    )));
    assert!(script.contains("make install-nokeys"));
    let naming_sshd: Vec<&str> = script
        .split('\n')
        .filter(|line| return line.contains("/usr/sbin/sshd"))
        .collect();
    assert_eq!(naming_sshd, vec!["/usr/sbin/sshd -V"]);
    assert!(!script.contains("/etc/ssh"));
    assert!(!script.contains("ssh-keygen"));
    assert!(!script.contains("ssh.socket"));
    assert!(!script.contains("ssh.service"));
    for line in script.split('\n') {
        if line.starts_with("rm ") || line.starts_with("mkdir ") {
            assert!(!line.contains('$'));
        }
    }
    assert!(script.contains("grep --quiet --word-regexp btrfs /proc/filesystems"));
    assert!(script.contains(&format!(
        "if ! mountpoint --quiet {RENTED_BTRFS_ROOT}; then"
    )));
    assert!(script.contains(&format!(
        "truncate --size={RENTED_BTRFS_IMAGE_SIZE} {RENTED_BTRFS_IMAGE}"
    )));
    assert!(script.contains("mkfs.btrfs --quiet"));
    assert!(script.contains("user_subvol_rm_allowed"));
    assert!(
        script.contains("sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0")
    );
    assert!(script.contains("ln --force --symbolic /bin/bash /bin/sh"));
    assert!(script.contains("KERNEL_RELEASE=$(uname -r)"));
    assert!(script.contains(&format!(
        "{RENTED_KERNEL_SOURCE_SITE}/v$KERNEL_SERIES.x/linux-$KERNEL_RELEASE.tar.xz"
    )));
    assert!(script.contains("scripts/config --module BTRFS_FS"));
    assert!(script.contains("scripts/config --enable BTRFS_FS_POSIX_ACL"));
    assert!(script.contains("CONFIG_MODVERSIONS=y"));
    assert!(script.contains("CONFIG_MODULE_SIG_FORCE=y"));
    assert!(script.contains("insmod $BTRFS_MODULE_DIR/btrfs.ko"));
    assert!(script.contains("blkcg_punt_bio_submit"));
    assert!(!script.contains("6.18.64"));
    assert!(!script.contains("linux-6."));
    assert!(!script.contains("plain directory"));
    assert!(
        script.find("modprobe btrfs").expect("modprobe")
            < script
                .find("building btrfs modules for kernel")
                .expect("build")
    );
    assert!(script.contains("kernel.org has no source tarball"));
    assert!(script.contains("still answers no btrfs after loading the modules"));
    assert!(script.contains("the btrfs tests did not run"));
    assert!(script.contains(&format!(
        "if test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then"
    )));
    assert!(script.contains(&format!(
        "if test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then"
    )));
    let lines: Vec<&str> = script.split('\n').collect();
    let hands_over = lines.iter().position(|line| {
        return *line
            == format!("chown --recursive {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_ACCOUNT_HOME}");
    }).expect("hands over home");
    for started in ["pants --version", "rustup default"] {
        let last = lines
            .iter()
            .rposition(|line| return line.trim().starts_with(started))
            .expect("started");
        assert!(last < hands_over);
    }
}

#[test]
fn gate_script_unit_invariants_hold() {
    let fixture: Value = load_fixture("scripts.json");
    let gate: String = field(&fixture["gateScriptCases"][0], "expected").to_owned();
    let checks: String = field(&fixture["checksScriptCases"][0], "expected").to_owned();
    let account_prefix: String = line_as_the_account("");
    let account_words: &str = account_prefix.trim_end();
    let gate_program_lines: Vec<&str> = gate
        .split('\n')
        .filter(|line| return line.contains("target/debug/run_remote_verification_program"))
        .collect();
    assert_eq!(gate_program_lines.len(), 1);
    assert!(!gate_program_lines[0].contains("runuser"));
    for work in [
        "tar --extract --gzip --file",
        "pnpm install --frozen-lockfile",
        "cargo fetch --locked",
        "cargo fetch --locked --manifest-path ../cli.fuzz/Cargo.toml",
        "cargo build --locked --manifest-path ../cli.container-tests/Cargo.toml",
        "'pants' '--no-pantsd' 'export-codegen'",
    ] {
        let written: Vec<&str> = gate
            .split('\n')
            .filter(|line| return line.contains(work))
            .collect();
        assert!(!written.is_empty(), "gate work {work}");
        for line in written {
            let account_at: usize = line.find(account_words).expect("account words");
            assert!(account_at < line.find(work).expect("work"));
        }
    }
    for work in [
        "tar --extract --gzip --file",
        "pnpm install --frozen-lockfile",
        "'pants' '--no-pantsd' 'export-codegen'",
    ] {
        let written: Vec<&str> = checks
            .split('\n')
            .filter(|line| return line.contains(work))
            .collect();
        assert!(!written.is_empty(), "checks work {work}");
        for line in written {
            let account_at: usize = line.find(account_words).expect("account words");
            assert!(account_at < line.find(work).expect("work"));
        }
    }
    let ownership = gate
        .split('\n')
        .find(|line| return line.starts_with("chown ") && line.contains(RENTED_REPOSITORY_DIR))
        .expect("ownership line");
    assert!(ownership.contains("ubuntu:ubuntu"));
    let checks_ownership = checks
        .split('\n')
        .find(|line| return line.starts_with("chown ") && line.contains(RENTED_REPOSITORY_DIR))
        .expect("checks ownership");
    assert!(checks_ownership.contains("ubuntu:ubuntu"));
    assert!(gate.contains(STAMP_FILTER));
    assert!(gate.contains("set -o pipefail"));
    assert!(!gate.contains("PIPESTATUS"));
    assert!(gate.contains(GATE_END_MARK));
    assert_eq!(GATE_END_MARK, SHARED_GATE_END);
    for script in [&gate, &checks] {
        for line in script.split('\n') {
            if line.contains("rm ") {
                assert!(!line.contains('$'));
            }
        }
    }
    for name in [
        "format.rust.check",
        "cli.container-tests.test",
        "cli.e2e.test",
        "cli.mutation.test",
        "lint.types",
    ] {
        assert!(checks.contains(&format!("grep --quiet ' CHECKS-END: {name} 0$'")));
    }
    assert!(checks.contains("checks_failed=0"));
    assert!(checks.contains("exit \"$checks_failed\""));
    assert!(gate.contains("'../cli.container-tests/target/debug/run_remote_verification_program'"));
    assert!(gate.contains(&format!("cd '{}'", RENTED_CRATE_DIR)));
}

#[test]
fn containerfile_states_the_pid_namespace_controls_ran_elsewhere() {
    let text: String = test_containerfile(&TestContainerfileInput {
        base: "x",
        jobs: 4,
        settings_file: "s",
        path_crates: &[],
    });
    assert!(text.contains("CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1"));
}

/// Both scripts download every crate the checks need before the first check starts.
///
/// The checks run Cargo offline,
/// so a fresh machine without those crates fails them all.
/// The crates are the packages every recorded check names,
/// and every `test` target of the package's own `test.unit` target is a recorded check,
/// so a check added later fails here when its crate is not downloaded.
#[test]
fn both_scripts_download_the_crates_of_the_checks_before_they_start() {
    let build: String = fs::read_to_string(repository_root().join("package/git-policy/cli/BUILD"))
        .expect("BUILD reads");
    let target: &str = build
        .split("\n)\n")
        .find(|block| return block.contains("name=\"test.unit\""))
        .expect("the package has the target test.unit");
    let test_unit_tests: Vec<String> = target
        .split("\"//package/git-policy/")
        .skip(1)
        .filter_map(|rest| return rest.split_once(":test\"").map(|(name, _)| return name))
        .map(|name| return format!("//package/git-policy/{name}:test"))
        .collect();
    assert!(
        !test_unit_tests.is_empty(),
        "test.unit names the crates it tests: {target}"
    );
    for task in test_unit_tests {
        assert!(
            RECORDED_CHECK_TASKS.contains(&task.as_str()),
            "test.unit target {task} is not a recorded check"
        );
    }
    let mut wanted: Vec<String> = RECORDED_CHECK_TASKS
        .iter()
        .map(|task| {
            let (path, _target) = task
                .strip_prefix("//")
                .expect("a recorded check starts with //")
                .split_once(':')
                .expect("a recorded check names a target");
            return format!("{path}/Cargo.toml");
        })
        .collect();
    wanted.sort();
    wanted.dedup();
    let mut listed: Vec<String> = RENTED_CHECK_CRATE_MANIFESTS
        .iter()
        .map(|path| return (*path).to_owned())
        .collect();
    listed.sort();
    assert_eq!(listed, wanted);
    for script in [
        gate_script_of("subject.tar.gz", 60, None),
        checks_script_of("subject.tar.gz", 60, None),
    ] {
        let first_check: usize = script
            .find("( set -o pipefail")
            .expect("the script starts a check");
        let settings: usize = script
            .find("/.cargo/config.toml")
            .expect("the script writes the account's Cargo settings");
        assert!(
            settings < first_check,
            "the settings stand before the first check builds anything"
        );
        assert!(
            script.contains("incremental = false") && script.contains("debug = 0"),
            "{script}"
        );
        for manifest in RENTED_CHECK_CRATE_MANIFESTS {
            let line: String =
                line_as_the_account(&format!("cargo fetch --locked --manifest-path {manifest}"));
            let at: usize = script
                .find(line.as_str())
                .unwrap_or_else(|| panic!("no download of {manifest}: {script}"));
            assert!(
                at < first_check,
                "{manifest} is downloaded before the first check starts"
            );
        }
    }
}
