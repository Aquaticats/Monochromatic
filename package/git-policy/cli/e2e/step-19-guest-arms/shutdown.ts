/**
 Plan step 19's stop line in a real shutdown:

 - the scene the shutdown meets: two clones with durable intent at their slots, one of them held by a process the arm
   starts, this boot's readiness published, and a journal that will keep this boot;
 - the guest's own reboot, asked through the backend's root words by `boot.ts`'s own step;
 - the reading after the machine answers: the previous boot's journal, the stop line's own lines, both clones' intents,
   and the holder's end.

 The arm itself is one library test of the crate,
 `binary_zfs_shutdown_stop_line_guest_tests.rs`,
 and `CLI_GIT_ZFS_STOP_PHASE` decides which of its two halves runs.
 A phase that printed no marker of its own is a failed step, because a test binary that skipped prints `SKIPPED` and
 exits zero (`AGENTS.md` rule `TRV`).

 @example
 ```ts
 await theStopsPassInARealShutdown({ chosen });
 ```
 */

import {
  holdsLineStartingWith,
  requireMarkers,
} from '../../bin/mvm-guest-arm-log.ts';
import { GuestDriverError, } from '../../bin/mvm-guest-error.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import {
  installThePlan,
  rebootTheGuest,
} from './boot.ts';
import { buildInGuest, } from './build.ts';
import { installTheProgram, } from './layout.ts';
import {
  armTimeoutMilliseconds,
  checkoutDataset,
  checkoutPath,
  containerDataset,
  openZfsSbin,
  pool,
  rebootTimeoutMilliseconds,
  releaseBinary,
} from './fixture.ts';
import { armEnvironment, } from './guest-test-run.ts';

/**
 The arm's own test, as libtest and nextest print it: the module path the crate's tree gives it, then its name.
 */
const stopTest = 'zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm';

/**
 The unit the arm starts to hold one file inside the busy clone's mount.

 It is the arm's own name for it, and the driver ends it on every path, so both files carry the same word.
 */
const holderUnit = 'step19-stop-holder.service';

/**
 The lines the scene phase must print, one per claim it makes.
 */
const sceneMarkers: readonly string[] = [
  'STEP19-STOP scene=start',
  'STEP19-STOP clone slot=one',
  'STEP19-STOP clone slot=two',
  'STEP19-STOP mounted slot=one',
  'STEP19-STOP mounted slot=two',
  'STEP19-STOP holder=started',
  'STEP19-STOP readiness=published',
  'STEP19-STOP journal=kept',
  'STEP19-STOP scene=ready',
];

/**
 The lines the reading phase must print, one per claim it makes.
 */
const readingMarkers: readonly string[] = [
  'STEP19-STOP read=start',
  'STEP19-STOP stop-line=',
  'STEP19-STOP readiness=withdrawn-by-the-stop',
  'STEP19-STOP idle=unmounted',
  'STEP19-STOP busy=held',
  'STEP19-STOP counts=2-1-1-0',
  'STEP19-STOP intent=unchanged',
  'STEP19-STOP holder=named',
  'STEP19-STOP holder=ended',
  'STEP19-STOP read=done',
];

/**
 The world the arm reads, as `export` lines the guest's own shell sets before the test starts.

 @param phase - `scene` before the reboot or `reading` after it

 @returns the exports the arm reads, in the crate's own words

 @example
 ```ts
 stopEnvironment({ phase: 'scene' });
 ```
 */
function stopEnvironment({
  phase,
}: {
  readonly phase: 'scene' | 'reading';
},): readonly string[] {
  return [
    `export CLI_GIT_ZFS_STOP_POOL=${pool}`,
    `export CLI_GIT_ZFS_STOP_SBIN=${openZfsSbin}`,
    `export CLI_GIT_ZFS_STOP_CHECKOUT=${checkoutPath}`,
    `export CLI_GIT_ZFS_STOP_CHECKOUT_DATASET=${checkoutDataset}`,
    `export CLI_GIT_ZFS_STOP_CONTAINER=${containerDataset}`,
    `export CLI_GIT_ZFS_STOP_PHASE=${phase}`,
  ];
}

/**
 Run one phase of the arm inside the guest and answer its whole log.

 The log is read for the libtest line and for the arm's own markers, because a filtered run that matched nothing prints
 `ok. 0 passed` and a skipped arm prints `SKIPPED`, and both exit zero.

 @param chosen - the run's guest and log folder

 @param phase - `scene` before the reboot or `reading` after it

 @returns the whole log the guest wrote

 @throws GuestDriverError when the run exited nonzero, printed no PASS line, printed a SKIPPED line, or lacks a marker

 @example
 ```ts
 const pulled = await runThePhase({ chosen, phase: 'scene' });
 ```
 */
async function runThePhase({
  chosen,
  phase,
}: {
  readonly chosen: GuestFacts;
  readonly phase: 'scene' | 'reading';
},): Promise<string> {
  /**
   The log's name inside the guest's own root folder, which the arm's output is written to.
   */
  const log = `guest-step19-stop-${phase}.log`;
  /**
   The phase's own script: the crate's environment, the arm's variables, one nextest run by its exact name, the log's
   last lines, and the two reads a status alone would not give.
   */
  const script = [
    ...armEnvironment({ chosen, },),
    ...stopEnvironment({ phase, },),
    `if CARGO_BUILD_JOBS=1 cargo nextest run --release --locked --test native_binary --features test-only-switches --no-fail-fast --no-capture ${stopTest} > /root/${log} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=200 /root/${log}`,
    'test "$status" = 0',
    `grep --quiet --extended-regexp '^ *PASS .*${stopTest}' /root/${log}`,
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
    throw new GuestDriverError(`the pulled ${phase} log holds a SKIPPED line, so the arm did not run`,);
  }
  requireMarkers({
    text: pulled,
    markers: phase === 'scene' ? sceneMarkers : readingMarkers,
    subject: `the pulled ${phase} log`,
    because: 'the guest ran the arm without performing the claim that line is named for',
  },);
  return pulled;
}

/**
 End the holder the arm started, wherever the run stopped.

 The unit is the arm's own and no boot starts it, so a stop on a machine where it never ran is the same state this
 asks for.

 @param chosen - the run's guest and log folder

 @returns the step's own log

 @throws GuestDriverError when the guest could not be reached

 @example
 ```ts
 await endTheHolder({ chosen });
 ```
 */
export async function endTheHolder({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await guest({
    chosen,
    script: [
      'set -eu',
      `systemctl stop ${holderUnit} > /dev/null 2>&1 || true`,
      `systemctl reset-failed ${holderUnit} > /dev/null 2>&1 || true`,
      'echo "STEP19-STOP holder=ended-by-the-driver"',
    ].join('\n',),
    log: 'guest-step19-stop-holder-end.log',
    timeoutMilliseconds: rebootTimeoutMilliseconds,
  },);
}

/**
 The holder the arm planted, as something whose disposal ends it.

 The step's `finally` ended the holder however its steps ended; a disposable does the same, whether the arm passed,
 threw, or was never reached, and the rule against `try...finally` asks for this shape.

 @param chosen - the run's guest and log folder

 @returns the holder, whose disposal ends it

 @example
 ```ts
 await using theHolder = theHolderEndedOnDisposal(chosen);
 ```
 */
function theHolderEndedOnDisposal(chosen: GuestFacts,): { readonly [Symbol.asyncDispose]: () => Promise<void>; } {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await endTheHolder({ chosen, },);
    },
  };
}

/**
 What:
  Build the scene, ask the guest for its own reboot, and read the previous boot's stop line.
 Why:
  the plan's acceptance sentence asks for a shutdown with an idle clone and with a busy one, and the two facts a shutdown
  adds are the unit's own stop bound and a holder alive when the stop line runs.
  The plan is installed first, because the gate whose `ExecStopPost` runs the pass must be enabled and started by a boot.

 @param chosen - the run's guest and log folder

 @returns the reading phase's own log, which is the arm's answer

 @throws GuestDriverError naming the phase that refused or the marker a pulled log lacks

 @example
 ```ts
 const read = await theStopsPassInARealShutdown({ chosen });
 ```
 */
export async function theStopsPassInARealShutdown({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  /**
   The holder the arm planted, ended however this step ends.
   */
  await using theHolder = theHolderEndedOnDisposal(chosen,);
  // This step's own tree, unpacked over the one the last build left, so the arm it runs is the arm of this worktree
  // and not the bytes an earlier step built.
  await buildInGuest({
    chosen,
    fresh: false,
  },);
  // The unit lines run the installed program, so the bytes the gate's stop line starts are this tree's and not the ones
  // an earlier step installed.
  await installTheProgram({
    chosen,
    releaseBinary,
  },);
  await installThePlan({ chosen, },);
  // The gate's `ExecStopPost` runs only for a unit a boot started. A plan written in this boot is enabled here and
  // started by the next one, so the reboot below is what puts the gate in the boot the stop line will run in.
  await rebootTheGuest({ chosen, },);
  await runThePhase({
    chosen,
    phase: 'scene',
  },);
  await rebootTheGuest({ chosen, },);
  return await runThePhase({
    chosen,
    phase: 'reading',
  },);
}
