//! What:
//!  The preparation script of a GitHub runner that runs the wrapper's release check.
//! Why:
//!  The runner is a fresh Ubuntu image with the same missing packages,
//!  tools and fixtures as a rented machine,
//!  so this script shares every preparation step the rented machine builds and adds only the account,
//!  the checkout link and the runner's disk measurement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runnerPrepareScriptOf({ pins, workspace, readyProgram, account })
//! ```

/// Import the constants of the rented account and its home.
use git_policy_rented_try::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_MACHINE_ACCOUNT,
    RENTED_MACHINE_ROOT,
};
/// Import the downloaded release install lines.
use git_policy_rented_try::remote_prepare_downloaded_release_lines::{
    git_lfs_lines_of,
    git_manual_pages_lines_of,
    pants_lines_of,
    pnpm_lines_of,
    pwsh_lines_of,
};
/// Import the shared preparation lines this script is composed of.
use crate::remote_prepare_gate_prepare_script::gate_preparation_script_of;
/// Import the repository folder the machine scripts read.
use git_policy_rented_try::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
/// Import the podman-shadow API address.
use crate::remote_prepare_podman_shadow_lines::PODMAN_SHADOW_TAGS_URL;
/// Import the shared base-preparation pieces.
use git_policy_rented_try::remote_prepare_prepare_script::{
    btrfs_lines_of,
    end_lines_of,
    git_lines_of,
    head_lines_of,
    machine_root_lines_of,
    package_lines_of,
};
/// Import the release pins.
use git_policy_rented_try::remote_prepare_release_types::RentedMachinePins;
/// Import the locked Rust toolchain lines.
use git_policy_rented_try::remote_prepare_rust_toolchain_lines::rust_toolchain_lines_of;
/// Import the timeline constant.
use crate::remote_verdict_script_constants::RENTED_GATE_TIMELINE;
/// Import the shell quote helper.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// The home folder of the ordinary account a runner script runs commands as.
pub fn runner_account_home_of(account: &str) -> String {
    return format!("/home/{account}");
}

/// Rewrite one shared rented-machine line to name the runner's ordinary account.
///
/// The machine root stays at `/home/ubuntu/git-policy-cli-rented`,
/// which the log readers and artifact paths share with a rented machine;
/// only the account's own home and `runuser` name change.
pub(crate) fn line_for_runner_account_of(
    line: &str,
    account: &str,
) -> String {
    let home: String = runner_account_home_of(account);
    let rewritten: String = line
        .replace(&format!("HOME={RENTED_ACCOUNT_HOME}"), &format!("HOME={home}"))
        .replace(
            &format!("{RENTED_ACCOUNT_HOME}/."),
            &format!("{home}/."),
        )
        .replace(
            &format!("chown --recursive {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_ACCOUNT_HOME}"),
            &format!("chown --recursive {account}:{account} {home}"),
        )
        .replace(
            &format!("chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT}"),
            &format!("chown {account}:{account}"),
        )
        .replace(
            &format!("runuser --user {RENTED_MACHINE_ACCOUNT} --"),
            &format!("runuser --user {account} --"),
        )
        .replace(
            &format!("{RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT}"),
            &format!("{account}:{account}"),
        )
        .replace(
            &format!("/home/{account}/.local"),
            &format!("{home}/.local"),
        );
    return rewritten;
}

/// Rewrite the tag-list curl line to send the job token from the environment as a curl config header.
fn line_with_github_token_from_environment(line: &str) -> String {
    if !line.contains(PODMAN_SHADOW_TAGS_URL) {
        return line.to_string();
    }
    return format!(
        "if ! printf 'header = \"Authorization: Bearer %s\"\\n' \"${{GITHUB_TOKEN}}\" | curl --config - --fail --location --retry 2 --max-time 60 --output /root/podman-shadow-refs.json '{PODMAN_SHADOW_TAGS_URL}'; then echo 'RENTED-MACHINE: the tag list of podman-shadow could not be fetched, so this gate cannot put our podman in front' >&2; exit 1; fi"
    );
}

/// What:
///  `runner_prepare_script_of` returns the script that prepares one GitHub runner.
/// Why:
///  It uses the same package,
///  fixture,
///  Git,
///  tool and gate-piece lines a rented machine uses,
///  then points the machine's repository folder at the checked-out tree,
///  runs account commands as the job's own user and copies one ready-built gate program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runnerPrepareScriptOf({ pins, workspace, readyProgram, account }): string
/// ```
pub fn runner_prepare_script_of(
    pins: &RentedMachinePins,
    workspace: &str,
    ready_program: Option<&str>,
    account: &str,
) -> String {
    let home: String = runner_account_home_of(account);
    let mut lines: Vec<String> = Vec::new();
    for line in head_lines_of() {
        lines.push(line);
    }
    lines.push(format!(
        "install --directory --owner={account} --group={account} --mode=0755 {home}"
    ));
    lines.push(format!(
        "install --directory --owner={account} --group={account} --mode=0755 {RENTED_ACCOUNT_HOME}"
    ));
    lines.push(String::from("export CONTAINER_LIMIT_DISK_WEIGHT=off"));
    lines.push(format!("mkdir --parents {RENTED_MACHINE_ROOT}"));
    lines.push(format!(": > {RENTED_GATE_TIMELINE}"));
    lines.extend(package_lines_of());
    lines.push(String::from("if ! command -v nft > /dev/null 2>&1; then apt-get --option Acquire::Retries=2 update && apt-get --option Acquire::Retries=2 --yes install nftables; fi"));
    lines.push(String::from(
        "mkdir --parents /etc/containers/containers.conf.d",
    ));
    lines.push(String::from(
        "mkdir --parents /usr/share/containers/containers.conf.d /etc/containers/containers.conf.d",
    ));
    lines.push(String::from(
        "printf '%s\\n' '[containers]' 'netns = \"host\"' '[network]' 'firewall_driver = \"nftables\"' > /etc/containers/containers.conf.d/zz-runner-network.conf",
    ));
    lines.push(String::from(
        "cp --force /etc/containers/containers.conf.d/zz-runner-network.conf /usr/share/containers/containers.conf.d/zz-runner-network.conf",
    ));
    lines.push(String::from(
        "for conf_file in /etc/containers/containers.conf /usr/share/containers/containers.conf; do if test -f \"$conf_file\"; then sed --in-place 's/^#\\?firewall_driver *=.*/firewall_driver = \"nftables\"/' \"$conf_file\"; fi; done",
    ));
    lines.extend(machine_root_lines_of());
    lines.extend(btrfs_lines_of());
    lines.push(String::from(
        "chmod 1777 /home/ubuntu/git-policy-cli-rented/btrfs-fixture",
    ));
    lines.extend(git_lines_of(""));
    lines.extend(git_manual_pages_lines_of());
    lines.extend(git_lfs_lines_of());
    lines.extend(pnpm_lines_of(&pins.pnpm));
    lines.extend(pants_lines_of(&pins.pants));
    lines.extend(pwsh_lines_of(&pins.pwsh));
    lines.extend(rust_toolchain_lines_of(pins, false));
    lines.extend(end_lines_of());
    let gate_preparation: String = gate_preparation_script_of(pins);
    for line in gate_preparation.lines() {
        lines.push(line.to_string());
    }
    lines.push(String::from("echo \"RENTED-MACHINE: processors $(nproc)\""));
    lines.push(String::from("free --mebi"));
    lines.push(String::from("df --human-readable /"));
    lines.push(format!("rm --recursive --force {RENTED_REPOSITORY_DIR}"));
    lines.push(format!(
        "ln --force --symbolic {} {RENTED_REPOSITORY_DIR}",
        shell_quote(workspace)
    ));
    lines.push(format!(
        "chown --recursive {account}:{account} {RENTED_MACHINE_ROOT}"
    ));
    if let Some(program) = ready_program {
        let place: String =
            format!("{RENTED_MACHINE_ROOT}/ready-built/run_remote_verification_program");
        lines.push(format!(
            "install --directory --owner={account} --group={account} --mode=0755 {RENTED_MACHINE_ROOT}/ready-built"
        ));
        lines.push(format!(
            "install --mode=0755 {} {}",
            shell_quote(program),
            shell_quote(&place)
        ));
        lines.push(format!("chown {account}:{account} {}", shell_quote(&place)));
    }
    lines.push(String::from("free --mebi"));
    lines.push(String::from("df --human-readable /"));
    lines.push(String::from("echo \"RENTED-MACHINE: runner prepared\""));
    let converted: Vec<String> = lines
        .into_iter()
        .filter(|line| {
            return !line.contains(&format!(
                "useradd --create-home --shell /bin/bash {RENTED_MACHINE_ACCOUNT}"
            )) && !line.contains(&format!("id --user {RENTED_MACHINE_ACCOUNT}"));
        })
        .map(|line| {
            let account_line: String = line_for_runner_account_of(line.as_str(), account);
            return line_with_github_token_from_environment(account_line.as_str());
        })
        .collect();
    return format!("{}\n", converted.join("\n"));
}
