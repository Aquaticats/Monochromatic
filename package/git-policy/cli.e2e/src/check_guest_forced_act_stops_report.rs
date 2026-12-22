//! The forced-act driver's `stops-report` step.
//!
//! What:
//!  Runs the stop's own arm phase on a caller-named machine and copies its log
//!  back as evidence.
//! Why:
//!  The stop asks a real manager on a machine the run owns,
//!  and the journal
//!  entry behind the line is read with the same machine's journal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runTheStopsReportPhase(chosen);
//! ```

use crate::check_guest_forced_act_constants::STOPS_REPORT_MARKERS;
use crate::check_guest_forced_act_constants::STOPS_REPORT_TIMEOUT_MS;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use crate::check_guest_forced_act_execution::{
    backend_words_of,
    chosen_of,
    require_log_markers,
    run_guest_script_with_words,
};
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// The machine's own stops-report script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', 'if ! command -v zpool > /dev/null; then', ...].join('\n');
/// ```
const STOPS_REPORT_SCRIPT: &str = r#"set -eu
if ! command -v zpool > /dev/null; then
  sudo --non-interactive apt-get --option Acquire::Retries=2 update
  sudo --non-interactive env DEBIAN_FRONTEND=noninteractive apt-get --option Acquire::Retries=2 --yes install zfsutils-linux
fi
sudo --non-interactive modprobe zfs
zpool version | head --lines=1
test -c /dev/zfs && echo "REPORT phase=zfs node=there"
sudo --non-interactive loginctl enable-linger root
sudo --non-interactive loginctl show-user root --property=Linger --value
for look in $(seq 1 240); do if sudo --non-interactive systemctl is-active --quiet user@0.service; then break; fi; sleep 0.5; done
sudo --non-interactive systemctl is-active user@0.service
echo "REPORT phase=manager running"
sudo --non-interactive mkdir --parents /root/forced-act-fixture
cd /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
export CLI_GIT_ZFS_FORCED_ACT_GUEST="$(hostname)"
export CLI_GIT_ZFS_FORCED_ACT_POOL=forcedreport
export CLI_GIT_ZFS_FORCED_ACT_ROOT=/root/forced-act-fixture
export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket
export PATH=/home/ubuntu/.cargo/bin:$PATH
export CARGO_HOME=/home/ubuntu/.cargo RUSTUP_HOME=/home/ubuntu/.rustup
export XDG_RUNTIME_DIR=/run/user/0
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus
if sudo --non-interactive env "PATH=$PATH" "CARGO_HOME=$CARGO_HOME" "RUSTUP_HOME=$RUSTUP_HOME" "CLI_GIT_ZFS_FORCED_ACT_GUEST=$CLI_GIT_ZFS_FORCED_ACT_GUEST" "CLI_GIT_ZFS_FORCED_ACT_POOL=$CLI_GIT_ZFS_FORCED_ACT_POOL" "CLI_GIT_ZFS_FORCED_ACT_ROOT=$CLI_GIT_ZFS_FORCED_ACT_ROOT" "CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=$CLI_GIT_TEST_ONLY_JOURNAL_SOCKET" "XDG_RUNTIME_DIR=/run/user/0" "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus" cargo nextest run --locked --offline --lib --features test-only-switches --run-ignored all --no-capture --status-level all --filterset "test(the_stops_report_phase_alone)" > /tmp/stops-report.log 2>&1; then status=0; else status=$?; fi
cat /tmp/stops-report.log
test "$status" = 0
echo "REPORT phase=journal-begin"
sudo --non-interactive journalctl --user --identifier=monochromatic-git-policy-cli --since "-20 min" --lines 40 --output=cat --no-hostname --no-pager || true
echo "REPORT phase=journal-end"
sudo --non-interactive journalctl --user --identifier=monochromatic-git-policy-cli --since "-20 min" --lines 40 --output=json --no-hostname --no-pager || true
echo "REPORT phase=finished""#;

/// Run the stops-report phase and copy its log to the evidence name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStopsReportPhase(chosen);
/// ```
pub fn run_the_stops_report_phase<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    // Run the machine script through the resolved backend words.
    let chosen: GuestChosen = chosen_of(options);
    let words = backend_words_of(backend, chosen.name.as_str());
    let log_name: &str = "guest-forced-act-stops-report.log";
    let printed: String = run_guest_script_with_words(
        runner,
        &words,
        &chosen,
        STOPS_REPORT_SCRIPT,
        log_name,
        STOPS_REPORT_TIMEOUT_MS,
    )?;
    // The machine's log must name the stop, the journal and both readings.
    require_log_markers(
        printed.as_str(),
        &STOPS_REPORT_MARKERS,
        "the machine's log",
        "no such stop was watched",
    )?;
    // Copy the machine's log to the evidence name with the host's `cp`.
    let source: String = join_posix(&[chosen.log_dir.clone(), log_name.to_owned()]);
    let destination: String =
        join_posix(&[chosen.log_dir.clone(), String::from("forced-act-stops-report.log")]);
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    host(
        runner,
        &log_folder,
        "cp",
        &[source, destination],
        "host-keep-stops-report.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    return Ok(());
}
