/**
 The refused-removal arm issue 7031 asks for, in a real guest:

 - a removal whose unmount is refused by a holder in the clone ends with status one and takes its own request back,
   and after the holder ends the shipped handler's sweep leaves the worktree mounted with its file;
 - a removal killed after writing its unmount request leaves no plan,
   the sweep refuses that request and the worktree stays mounted,
   and `cancel-worktree-removal` finishes the kill's state with status zero.

 Both tests are of the `native_binary` target and print `SKIPPED` outside the guest, so a run that lacks their lines
 fails here instead of reporting a green suite.

 @example
 ```ts
 await theRefusedRemovalArm({ chosen });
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
 The two tests this arm runs, as nextest prints them.
 */
const refusedRemovalTests: readonly string[] = [
  'zfs_refused_removal_guest::zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted',
  'zfs_refused_removal_guest::zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted',
] as const;

/**
 The lines both tests must print.
 */
const refusedRemovalMarkers: readonly string[] = [
  'REFUSED-REMOVAL arm=ended request=withdrawn worktree=mounted file=kept',
  'REFUSED-REMOVAL arm=ended done',
  'REFUSED-REMOVAL arm=killed request=refused worktree=mounted file=kept cancel=reversed',
  'REFUSED-REMOVAL arm=killed done',
] as const;

/**
 Run both refused-removal tests inside the guest.

 @param chosen - the run's guest and log folder

 @returns the pulled log

 @throws GuestDriverError when the run failed, skipped its arms, or lacks a marker

 @example
 ```ts
 const pulled = await theRefusedRemovalArm({ chosen });
 ```
 */
export async function theRefusedRemovalArm({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  /**
   The log's name inside the guest's shared folder.
   */
  const log = 'guest-step19-refused-removal.log';
  /**
   The script: the crate's environment, the pool's OpenZFS prefix and hostname, one nextest run over both tests, and
   the log pulled to the shared folder before any assertion.
   */
  const script = [
    ...armEnvironment({ chosen, }),
    `export CLI_GIT_ZFS_SWEEP_SBIN=${openZfsPath.split(':')[0]}`,
    `export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST=${guestBackend()
      .hostnameOf(chosen.name)}`,
    `export PATH=/root/.cargo/bin:${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    `cd ${cratePackage}`,
    `if CARGO_BUILD_JOBS=1 cargo nextest run --release --locked --test native_binary --features test-only-switches --no-capture --no-fail-fast --status-level pass --filterset 'test(zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted) | test(zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted)' > /root/${log} 2>&1; then status=0; else status=$?; fi`,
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
    throw new GuestDriverError('the pulled refused-removal log holds a SKIPPED line, so the arms did not run',);
  }
  for (const test of refusedRemovalTests) {
    if (!pulled.includes(test))
      throw new GuestDriverError(`the pulled refused-removal log lacks the test ${test}`,);
  }
  requireMarkers({
    text: pulled,
    markers: refusedRemovalMarkers,
    subject: 'the pulled refused-removal log',
    because: 'the guest ran the arms without leaving the worktree mounted or reversing the killed removal',
  },);
  return pulled;
}
