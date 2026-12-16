/**
 Drive the stop's own guest arm on a machine this round rented: the act's stop of a real unit of the machine's own user
 manager, the unit named in the line a person reads, the journal entry behind it, and the worktree gone afterwards.

 The arm is one phase of the forced act's guest arm
 (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_the_stops_report_tests.rs`,
 `the_stops_report_phase_alone`), which the machine runs as its own test. This step prepares that machine for it and
 nothing else: the ZFS userspace and module a file-backed pool needs, the account's own user manager, and the two
 environment names the fixture reads.

 The account's manager needs `loginctl enable-linger root`, because a machine nobody logs in to starts no user manager,
 and the phase runs as the machine's root, which is the account whose control groups the act may end. The journal the
 line is filed in is the machine's own: the step names its socket in `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET`, which no
 release build reads.

 Nothing here creates or destroys a machine: the caller names the machine it rented, and `native:rented:destroy` takes
 it away.
 */
import {
  join,
} from 'node:path';

import {
  guest,
} from '../bin/mvm-guest-script.ts';
import {
  host,
} from '../bin/mvm-guest-host-command.ts';
import type {
  GuestDriverOptions,
} from '../bin/mvm-guest-options.ts';

/**
 The folder a rented machine keeps this crate's tree and its build in.
 */
const RENTED_MACHINE_ROOT = '/home/ubuntu/git-policy-cli-rented';

/**
 The crate's folder inside that tree.
 */
const CRATE_DIR = `${RENTED_MACHINE_ROOT}/repository/package/git-policy/cli`;

/**
 The fixture root the phase's pool image lives under, which is root's own folder.
 */
const FIXTURE_ROOT = '/root/forced-act-fixture';

/**
 The pool the phase builds and destroys.
 */
const POOL = 'forcedreport';

/**
 The socket a build made for tests files an entry in where a caller names one, which the phase names the machine's own
 journal with.
 */
const JOURNAL_SOCKET = '/run/systemd/journal/socket';

/**
 Milliseconds the step may take: one crate test's build and one phase of kernel work, on a machine whose build folder a
 round already filled.
 */
const STOPS_REPORT_TIMEOUT_MS = 2_400_000;

/**
 The lines the phase must print, in the arm's own markers.
 */
const STOPS_REPORT_MARKERS = [
  'FORCEDACT phase=locked-unit-report-names-the-stop',
  'journal-unit-field=found',
  'unmount-after=accepted',
  'destroy-after=gone',
] as const;

/**
 What:
  Run the stop's own phase on the machine the caller rented, and pull its log back as this step's evidence.
 Why:
  The stop asks a real manager on a machine this round owns, so no control on a person's computer can show it, and the
  journal entry behind the line is read with `journalctl --user` on that same machine.

 @param chosen - the run's options, whose `name` is the rented machine's own

 @throws Error naming the marker the machine's log lacks

 @example
 ```ts
 await runTheStopsReportPhase({ name: 'uu-r1', logDir: '/logs', step: 'stops-report' });
 ```
 */
export async function runTheStopsReportPhase(chosen: GuestDriverOptions,): Promise<void> {
  /**
   The machine's own script: the ZFS userspace and module, the account's own manager, the phase, and the two journal
   reads its line is compared with.
   */
  const script = [
    'set -eu',
    // The image ships `zfs.ko` in its own kernel modules and no userspace, so only the tools are installed.
    'if ! command -v zpool > /dev/null; then',
    '  sudo --non-interactive apt-get --option Acquire::Retries=2 update',
    '  sudo --non-interactive env DEBIAN_FRONTEND=noninteractive apt-get --option Acquire::Retries=2 --yes install zfsutils-linux',
    'fi',
    'sudo --non-interactive modprobe zfs',
    'zpool version | head --lines=1',
    'test -c /dev/zfs && echo "REPORT phase=zfs node=there"',
    // The account's own user manager, which a machine nobody logs in to never starts.
    'sudo --non-interactive loginctl enable-linger root',
    'sudo --non-interactive loginctl show-user root --property=Linger --value',
    'for look in $(seq 1 240); do if sudo --non-interactive systemctl is-active --quiet user@0.service; then break; fi; sleep 0.5; done',
    'sudo --non-interactive systemctl is-active user@0.service',
    'echo "REPORT phase=manager running"',
    `sudo --non-interactive mkdir --parents ${FIXTURE_ROOT}`,
    `cd ${CRATE_DIR}`,
    `export CLI_GIT_ZFS_FORCED_ACT_GUEST="$(hostname)"`,
    `export CLI_GIT_ZFS_FORCED_ACT_POOL=${POOL}`,
    `export CLI_GIT_ZFS_FORCED_ACT_ROOT=${FIXTURE_ROOT}`,
    `export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=${JOURNAL_SOCKET}`,
    'export PATH=/home/ubuntu/.cargo/bin:$PATH',
    'export CARGO_HOME=/home/ubuntu/.cargo RUSTUP_HOME=/home/ubuntu/.rustup',
    'export XDG_RUNTIME_DIR=/run/user/0',
    'export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus',
    `if sudo --non-interactive env "PATH=$PATH" "CARGO_HOME=$CARGO_HOME" "RUSTUP_HOME=$RUSTUP_HOME" "CLI_GIT_ZFS_FORCED_ACT_GUEST=$CLI_GIT_ZFS_FORCED_ACT_GUEST" "CLI_GIT_ZFS_FORCED_ACT_POOL=$CLI_GIT_ZFS_FORCED_ACT_POOL" "CLI_GIT_ZFS_FORCED_ACT_ROOT=$CLI_GIT_ZFS_FORCED_ACT_ROOT" "CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=$CLI_GIT_TEST_ONLY_JOURNAL_SOCKET" "XDG_RUNTIME_DIR=/run/user/0" "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus" cargo nextest run --locked --offline --lib --features test-only-switches --run-ignored all --no-capture --status-level all --filterset "test(the_stops_report_phase_alone)" > /tmp/stops-report.log 2>&1; then status=0; else status=$?; fi`,
    'cat /tmp/stops-report.log',
    'test "$status" = 0',
    // The entry the stop filed, as the machine's own journal answers it: the phase compares the line with these fields,
    // and this read is what a person can repeat afterwards.
    'echo "REPORT phase=journal-begin"',
    'sudo --non-interactive journalctl --user --identifier=monochromatic-git-policy-cli --since "-20 min" --lines 40 --output=cat --no-hostname --no-pager || true',
    'echo "REPORT phase=journal-end"',
    'sudo --non-interactive journalctl --user --identifier=monochromatic-git-policy-cli --since "-20 min" --lines 40 --output=json --no-hostname --no-pager || true',
    'echo "REPORT phase=finished"',
  ]
    .join('\n',);
  /**
   Everything the machine printed, which is the arm's own log.
   */
  const printed: string = await guest({
    chosen,
    script,
    log: 'guest-forced-act-stops-report.log',
    timeoutMilliseconds: STOPS_REPORT_TIMEOUT_MS,
  },);
  for (const marker of STOPS_REPORT_MARKERS) {
    if (!printed
      .includes(marker,))
      throw new Error(`the machine's log lacks ${marker}; no such stop was watched`,);
  }
  await host({
    chosen,
    command: 'cp',
    args: [
      join(
        chosen.logDir,
        'guest-forced-act-stops-report.log',
      ),
      join(
        chosen.logDir,
        'forced-act-stops-report.log',
      ),
    ],
    log: 'host-keep-stops-report.log',
  },);
}
