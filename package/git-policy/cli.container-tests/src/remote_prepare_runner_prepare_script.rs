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
//! // runnerPrepareScriptOf({ pins, workspace, readyProgram })
//! ```

/// Import the constants of the rented account and its home.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_MACHINE_ACCOUNT,
    RENTED_MACHINE_ROOT,
};
/// Import the downloaded release install lines.
use crate::remote_prepare_downloaded_release_lines::{
    git_lfs_lines_of,
    git_manual_pages_lines_of,
    openssh_lines_of,
    pants_lines_of,
    pnpm_lines_of,
    pwsh_lines_of,
};
/// Import the shared preparation lines this script is composed of.
use crate::remote_prepare_gate_prepare_script::gate_preparation_script_of;
/// Import the repository folder the machine scripts read.
use crate::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
/// Import the shared base-preparation pieces.
use crate::remote_prepare_prepare_script::{
    btrfs_lines_of,
    end_lines_of,
    git_lines_of,
    head_lines_of,
    machine_root_lines_of,
    package_lines_of,
};
/// Import the release pins.
use crate::remote_prepare_release_types::RentedMachinePins;
/// Import the locked Rust toolchain lines.
use crate::remote_prepare_rust_toolchain_lines::rust_toolchain_lines_of;
/// Import the timeline constant.
use crate::remote_verdict_script_constants::RENTED_GATE_TIMELINE;
/// Import the shell quote helper.
use crate::rented_commit_shell_quote::shell_quote;

/// What:
///  `runner_prepare_script_of` returns the script that prepares one GitHub runner.
/// Why:
///  It uses the same package,
///  fixture,
///  Git,
///  tool and gate-piece lines a rented machine uses,
///  then points the machine's repository folder at the checked-out tree and copies one ready-built gate program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runnerPrepareScriptOf({ pins, workspace, readyProgram }): string
/// ```
pub fn runner_prepare_script_of(
    pins: &RentedMachinePins,
    workspace: &str,
    ready_program: Option<&str>,
) -> String {
    let mut lines: Vec<String> = head_lines_of();
    lines.push(format!(
        "if ! id --user {RENTED_MACHINE_ACCOUNT} > /dev/null 2>&1; then useradd --create-home --shell /bin/bash {RENTED_MACHINE_ACCOUNT}; fi"
    ));
    lines.push(format!(
        "install --directory --owner={RENTED_MACHINE_ACCOUNT} --group={RENTED_MACHINE_ACCOUNT} --mode=0755 {RENTED_ACCOUNT_HOME}"
    ));
    lines.push(format!("chmod 0755 {RENTED_ACCOUNT_HOME}"));
    lines.push(String::from("export CONTAINER_LIMIT_DISK_WEIGHT=off"));
    lines.push(format!("mkdir --parents {RENTED_MACHINE_ROOT}"));
    lines.push(format!(": > {RENTED_GATE_TIMELINE}"));
    lines.extend(package_lines_of());
    lines.extend(machine_root_lines_of());
    lines.extend(btrfs_lines_of());
    lines.extend(git_lines_of(""));
    lines.extend(git_manual_pages_lines_of());
    lines.extend(git_lfs_lines_of());
    lines.extend(pnpm_lines_of(&pins.pnpm));
    lines.extend(pants_lines_of(&pins.pants));
    lines.extend(pwsh_lines_of(&pins.pwsh));
    lines.extend(openssh_lines_of());
    lines.extend(rust_toolchain_lines_of(pins, false));
    lines.extend(end_lines_of());
    let gate_preparation: String = gate_preparation_script_of(pins);
    for line in gate_preparation.lines() {
        lines.push(line.to_string());
    }
    lines.push(String::from("echo \"RENTED-MACHINE: processors $(nproc)\""));
    lines.push(String::from("free --mebibytes"));
    lines.push(String::from("df --human-readable /"));
    lines.push(format!("rm --recursive --force {RENTED_REPOSITORY_DIR}"));
    lines.push(format!(
        "ln --force --symbolic {} {RENTED_REPOSITORY_DIR}",
        shell_quote(workspace)
    ));
    lines.push(format!(
        "chown --recursive {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {} {RENTED_MACHINE_ROOT}",
        shell_quote(workspace)
    ));
    if let Some(program) = ready_program {
        let place: String =
            format!("{RENTED_MACHINE_ROOT}/ready-built/run_remote_verification_program");
        lines.push(format!(
            "install --directory --owner={RENTED_MACHINE_ACCOUNT} --group={RENTED_MACHINE_ACCOUNT} --mode=0755 {RENTED_MACHINE_ROOT}/ready-built"
        ));
        lines.push(format!(
            "install --mode=0755 {} {}",
            shell_quote(program),
            shell_quote(&place)
        ));
        lines.push(format!(
            "chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {}",
            shell_quote(&place)
        ));
    }
    lines.push(String::from("free --mebibytes"));
    lines.push(String::from("df --human-readable /"));
    lines.push(String::from("echo \"RENTED-MACHINE: runner prepared\""));
    lines.push(String::new());
    return lines.join("\n");
}
