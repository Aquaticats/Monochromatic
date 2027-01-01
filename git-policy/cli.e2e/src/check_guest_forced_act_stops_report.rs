//! The forced-act driver's `stops-report` step.
//!
//! What:
//!  Runs the stop's own arm phase on a caller-named machine and copies its log back as evidence.
//! Why:
//!  The stop asks a real manager on a machine the run owns,
//!  and the journal entry behind the line is read with the same machine's journal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runTheStopsReportPhase(chosen);
//! ```

/// Import the marker lines a completed stops-report phase prints.
/// What:
///     `STOPS_REPORT_MARKERS` lists the lines that name the ZFS node,
///     the running manager,
///     the journal's begin and end and the finished phase.
/// Why:
///     `run_the_stops_report_phase` requires every one in the machine's printed log,
///     so a phase that watched no such stop fails instead of passing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOPS_REPORT_MARKERS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::STOPS_REPORT_MARKERS;
/// Import the bound the stops-report script is given.
/// What:
///     `STOPS_REPORT_TIMEOUT_MS` is the milliseconds the phase gets,
///     because it builds one crate test and does one phase of kernel work on a rented machine.
/// Why:
///     `run_the_stops_report_phase` runs its script under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOPS_REPORT_TIMEOUT_MS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::STOPS_REPORT_TIMEOUT_MS;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     `run_the_stops_report_phase` answers `Result<(), CheckGuestForcedActError>`,
///     so a refused script,
///     missing marker or failed copy keeps the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("the machine's log lacks REPORT phase=finished; no such stop was watched");
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the four execution helpers the stops-report step uses.
/// What:
///     `backend_words_of` builds the guest's backend words,
///     `chosen_of` builds the chosen guest record,
///     `require_log_markers` refuses a log missing a marker and `run_guest_script_with_words` runs one script and returns
///     its log text.
/// Why:
///     The stops-report step runs its script,
///     checks its markers and names its guest through those helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendWordsOf, chosenOf, requireLogMarkers, runGuestScriptWithWords } from './check-guest-forced-act-execution.ts';
/// ```
use crate::check_guest_forced_act_execution::{
    backend_words_of,
    chosen_of,
    require_log_markers,
    run_guest_script_with_words,
};
/// Import the shared host command runner.
/// What:
///     `host(runner, logFolder, program, args, log, timeout)` runs one logged host command and keeps its log.
/// Why:
///     The stops-report step copies the machine's log to its evidence name with the host's `cp` through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await host({ chosen, command: 'cp', args: [source, destination], log: 'host-keep-stops-report.log' });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run one step and one host query.
/// Why:
///     `run_the_stops_report_phase` is generic in `Runner: ProgramRunner` so tests pass a scripted runner and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     `run_the_stops_report_phase` takes the resolved backend to build its guest's script words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the bound one host command may take.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     The stops-report step's `cp` host command runs under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the log folder record the host command takes.
/// What:
///     `GuestLogFolder` holds only the guest's log folder,
///     which the `host` helper needs to place its log.
/// Why:
///     The stops-report step builds one from the chosen guest for its `cp` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestLogFolder } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     `run_the_stops_report_phase` reads the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The stops-report step builds one from the options to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does.
/// Why:
///     The stops-report step builds the machine log and evidence paths with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, log_name);
/// ```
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
    let destination: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("forced-act-stops-report.log"),
    ]);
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
