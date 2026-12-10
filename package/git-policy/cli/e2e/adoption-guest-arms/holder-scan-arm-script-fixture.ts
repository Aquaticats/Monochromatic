/**
 The guest script plan step 9's holder-scan arm runs, kept where a unit test holds its text without a guest.

 `holder-scan-arm.ts` runs this script and judges the log it leaves; what the script says is here, so a test can read the
 step that takes down a previous run's mounts before the arm removes the folder they stand on. The backend is handed to
 the builder rather than read as the module loads, so the unit test that holds this text loads and passes with no
 backend named in its environment.

 @example
 ```ts
 const script = holderScanScript({ chosen, log: 'holder-scan-arm.log', backend });
 ```
 */

import {
  type GuestBackend,
  guestBackend,
} from '../../bin/mvm-guest-backend.ts';
import { shellQuote, } from '../../bin/mvm-guest-command-line.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';

import {
  crateDirectory,
  expectedScanMarkers,
  expectedScanMeasurements,
  openZfsPath,
  scanCheckout,
  scanGuestVariable,
  storePool,
} from './adoption-fixture.ts';
/**
 The script the holder-scan arm runs inside the guest: its own layout, one nextest run of plan step 9's arms, and the
 lines the driver reads back.

 @param chosen - the run's guest, whose name the arm's test binary reads

 @param log - the log's name inside the guest's shared folder, which the script writes and the driver pulls

 @param backend - the backend the guest lives on, which decides the hostname the script exports; a caller that reads no
 backend at all hands one in, which is what a unit test holding this text without a guest does

 @returns the whole shell script, one line per step

 @example
 ```ts
 const script = holderScanScript({ chosen, log: 'holder-scan-arm.log', backend });
 ```
 */
export function holderScanScript({
  chosen,
  log,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly backend?: GuestBackend;
},): string {
  return [
    'set -eu',
    `export PATH=${openZfsPath}`,
    // The arm's own run ends with the checkout's dataset still mounted at the folder below, and a run killed part-way
    // leaves the clone it attached at the slot inside it as well; the `rm` below refuses while anything stands there,
    // so every run takes down what a previous one left before it claims the folder. Every mount under the checkout
    // goes first, the slot a clone stands at included, then the checkout itself, which is the order the sweep arm
    // answers its own leftover in (`sweep-arm.ts`).
    `for target in $(findmnt --list --noheadings --output TARGET | grep --fixed-strings ${scanCheckout} || true); do umount --force "$target" 2>/dev/null || true; done`,
    `umount --force ${scanCheckout} 2>/dev/null || true`,
    `rm --recursive --force ${scanCheckout}`,
    `mkdir --parents ${scanCheckout}`,
    `cd ${crateDirectory}/package/git-policy/cli`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export ${scanGuestVariable}=${backend.hostnameOf(chosen.name)}`,
    `export CLI_GIT_ZFS_SCAN_POOL=${storePool}`,
    'export CLI_GIT_ZFS_SCAN_SBIN=/opt/openzfs-2.4.4/sbin',
    `export CLI_GIT_ZFS_SCAN_CHECKOUT=${scanCheckout}`,
    'if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all '
      + `--filterset "test(zfs_holder_scan_guest)" > /root/${log} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=80 /root/${log}`,
    'test "$status" = 0',
    // The arm's own line for the run it did not make: the guest test prints `SKIP <module>: <variable> is unset, ...` and
    // returns, which nextest counts as a pass (`guest()` in `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_holder_scan_guest_tests.rs`),
    // so the log alone says whether the arm performed its work. The word is anchored and ends with a space because
    // nextest prints its own skipped tests as `        SKIP [         ]`, indented and followed by a bracket: a pattern
    // that took any `SKIP` would refuse every run. It read `^SKIPPED` until 2026-12-03, which begins no line any
    // producer of this log prints, so it refused nothing.
    `if grep --quiet '^SKIP ' /root/${log}; then echo 'the holder-scan arm returned without running'; exit 1; fi`,
    ...expectedScanMarkers.map(function markerLine(marker,) {
      return `grep --quiet --fixed-strings ${shellQuote(marker,)} /root/${log}`;
    },),
    ...expectedScanMeasurements.map(function measurementLine(marker,) {
      return `grep --quiet --fixed-strings ${shellQuote(marker,)} /root/${log}`;
    },),
    `cp /root/${log} /mnt/shared/${log}`,
  ].join('\n',);
}
