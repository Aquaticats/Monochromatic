/**
 The enclosed-unit arm issue 7037 asks for, in a real guest:

 - a systemd unit enclosed like a Pi run holds a copy of every worktree mount, with its task working in one worktree,
   and the removal of another worktree goes through while that unit runs.

 The test is of the `native_binary` target and prints `SKIPPED` outside the guest, so a run that lacks its line
 fails here instead of reporting a green suite.

 @example
 ```ts
 await theEnclosedUnitArm({ chosen });
 ```
 */

import {
  holdsLineStartingWith,
  requireMarkers,
} from '../../bin/mvm-guest-arm-log.ts';
import { guestBackend, } from '../../bin/mvm-guest-backend.ts';
import { GuestDriverError, } from '../../bin/mvm-guest-error.ts';
import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import {
  armTimeoutMilliseconds,
  cratePackage,
  openZfsLibrary,
  openZfsPath,
} from './fixture.ts';
import { armEnvironment, } from './guest-test-run.ts';

/**
 The test this arm runs, as nextest prints it.
 */
const enclosedUnitTest = 'zfs_enclosed_unit_guest::zfs_enclosed_unit_guest';

/**
 The line a passing run must print.
 */
const enclosedUnitMarkers: readonly string[] = [
  'ENCLOSED-UNIT arm=idle-copy worktree=gone clone=gone',
] as const;

/**
 Run the enclosed-unit test inside the guest.

 @param chosen - the run's guest and log folder

 @returns the pulled log

 @throws GuestDriverError when the run failed, skipped its arm, or lacks its marker

 @example
 ```ts
 const pulled = await theEnclosedUnitArm({ chosen });
 ```
 */
export async function theEnclosedUnitArm({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  /**
   The log's name inside the guest's shared folder.
   */
  const log = 'guest-step19-enclosed-unit.log';
  /**
   The script: the crate's environment, the pool's OpenZFS prefix and hostname, one nextest run, and the log pulled
   to the shared folder before any assertion.
   */
  const script = [
    ...armEnvironment({ chosen, }),
    `export CLI_GIT_ZFS_SWEEP_SBIN=${openZfsPath.split(':')[0]}`,
    `export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST=${guestBackend()
      .hostnameOf(chosen.name)}`,
    `export CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST=${guestBackend()
      .hostnameOf(chosen.name)}`,
    `export PATH=/root/.cargo/bin:${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    `cd ${cratePackage}`,
    `if CARGO_BUILD_JOBS=1 cargo nextest run --release --locked --test native_binary --features test-only-switches --no-capture --no-fail-fast --status-level pass --filterset 'test(${enclosedUnitTest})' > /root/${log} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=200 /root/${log}`,
    'test "$status" = 0',
  ].join('\n',);
  /**
   The whole log the guest wrote, read back out of the log folder.
   */
  const pulled = await guest({
    chosen,
    script,
    log,
    timeoutMilliseconds: armTimeoutMilliseconds,
  },);
  if (holdsLineStartingWith({
    text: pulled,
    word: 'SKIPPED',
  },)) {
    throw new GuestDriverError('the pulled enclosed-unit log holds a SKIPPED line, so the arm did not run',);
  }
  if (!pulled.includes(enclosedUnitTest))
    throw new GuestDriverError(`the pulled enclosed-unit log lacks the test ${enclosedUnitTest}`,);
  requireMarkers({
    text: pulled,
    markers: enclosedUnitMarkers,
    subject: 'the pulled enclosed-unit log',
    because: 'the guest ran the arm without removing the worktree while the enclosed unit held its copy',
  },);
  return pulled;
}
