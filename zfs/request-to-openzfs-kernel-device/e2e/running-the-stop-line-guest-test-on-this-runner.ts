// Running the shutdown stop-line guest test on a throwaway GitHub runner.
//
// What:  prepares this runner as the guest from the module cache, builds the library test and release programs,
//        starts a podman container whose boot id is a fresh random file and whose journal is a persistent volume,
//        installs the boot gate plan, runs the scene phase, stops the container so the unit's stop line runs, and
//        starts it again under a new boot id for the reading phase.
// Why:  the stop line's own unit shutdown and the previous boot's journal need two distinct boot identifiers and a
//        journal kept across them.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  buildAndInstallRestartedGuestPrograms,
} from './building-the-programs-a-restarted-guest-runs.ts';
import {
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  attemptPhase,
  CONTAINER_STEP_TIMEOUT_MS,
  runStep,
} from './running-a-restart-guest-phase-on-this-runner.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  printRestartGuestDiagnostics,
} from './collecting-the-restart-guest-diagnostics.ts';
import {
  GUEST_CONTAINER,
  inContainerCommand,
  layoutScript,
  POOL,
  recordCheckoutScript,
} from './the-restart-guest-setup-on-this-runner.ts';
import {
  limitArgumentsOfARestartedGuest,
} from './the-limits-of-a-restarted-guest-container.ts';
import {
  installGatePlanScript,
  stopLineContainerArguments,
  stopLinePhaseScript,
  stopLineRestartScript,
  stopLineRootfsScript,
  STOP_LINE_GUEST_TEST,
  waitForGateActiveScript,
} from './the-stop-line-guest-setup-on-this-runner.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 The log lines a stop-line phase prints that name its result.
 */
const STOP_LINE_RESULT_MARKERS: readonly string[] = [
  STOP_LINE_GUEST_TEST,
  'test result:',
  'panicked at',
];

/**
 The trailing lines a failed step repeats.
 */
const FAILED_LOG_TAIL_LINES = 60;

/**
 Print the result lines one stop-line phase log holds, and refuse a skipped or missing test.

 @param text - the phase log text

 @param log - the log's name

 @throws Error when the log holds a SKIPPED line or no one passed test

 @example
 ```ts
 refuseASkippedStopLineLog({ text: 'test result: ok. 1 passed', log: 'stop-line-phase-scene.log' });
 ```
 */
function refuseASkippedStopLineLog({
  text,
  log,
}: {
  readonly text: string;
  readonly log: string;
},): void {
  for (const line of text.split('\n',)) {
    if (STOP_LINE_RESULT_MARKERS.some(function markerOf(marker: string,): boolean {
      return line.includes(marker,);
    },))
      console.log(`stop-line guest: ${line}`,);
    if (line.startsWith('SKIPPED',))
      throw new Error(`${log} holds a SKIPPED line, so the arm did not run`,);
  }
  if ((!text.includes(STOP_LINE_GUEST_TEST,)) || (!text.includes('test result: ok. 1 passed',)))
    throw new Error(`${log} does not show the stop-line test passed once; a filter that ran no test is red`,);
}

/**
 Run one stop-line step, print its result lines, and print the log tail and diagnostics when it failed.

 @param options - run options

 @param log - the log's name

 @param script - the command the host runs

 @param timeout - the bound in milliseconds

 @example
 ```ts
 await runStopLineStep({ options, log: 'stop-line-phase-reading.log', script: 'true', timeout: 1000 });
 ```
 */
async function runStopLineStep({
  options,
  log,
  script,
  timeout,
}: {
  readonly options: Options;
  readonly log: string;
  readonly script: string;
  readonly timeout: number;
},): Promise<void> {
  try {
    await guest({
      options,
      script,
      log,
      timeout,
    },);
    refuseASkippedStopLineLog({
      text: await readFile(
        join(
          options.logDir,
          log,
        ),
        'utf8',
      ),
      log,
    },);
  }
  catch (error) {
    /**
     The log text when the failed step left one, or empty text when it did not.
     */
    let text = '';
    try {
      text = await readFile(
        join(
          options.logDir,
          log,
        ),
        'utf8',
      );
    }
    catch (readError) {
      console.log(`stop-line guest: ${log} has no readable log: ${String(readError,)}`,);
    }
    console.log(`stop-line guest: ${log} failed; last lines:`,);
    console.log(text.split('\n',)
      .slice(-FAILED_LOG_TAIL_LINES,)
      .join('\n',),);
    await printRestartGuestDiagnostics({
      options,
      log,
    },);
    throw error;
  }
}

/**
 Run the stop-line test's scene and reading phases across a real container shutdown on this runner.

 @param options - run options naming the log folder and checkout

 @throws Error when the preparation, shutdown or one phase failed

 @example
 ```ts
 await runStopLineGuestTestOnThisRunner(options);
 ```
 */
export async function runStopLineGuestTestOnThisRunner(options: Options,): Promise<void> {
  await prepareThisMachineAsGuest(options,);
  await guest({
    options,
    script: stopLineRootfsScript(),
    log: 'stop-line-rootfs.log',
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
  await buildAndInstallRestartedGuestPrograms({
    options,
    testWords: '--test native_binary',
    testKind: 'test',
    logPrefix: 'stop-line',
  },);
  /**
   The failure a phase threw, kept until the container is removed.
   */
  const failure = await attemptPhase(async function runPhases(): Promise<void> {
    await runStep({
      options,
      log: 'stop-line-container-start.log',
      script: [
        'set -eu',
        `podman rm --force ${GUEST_CONTAINER} 2>/dev/null || true`,
        `podman run ${[
          ...limitArgumentsOfARestartedGuest(),
          ...stopLineContainerArguments(),
        ]
          .map(function shellWord(word: string,): string {
            return shellQuote(word,);
          },)
          .join(' ',)}`,
        'for i in $(seq 1 90); do',
        `  state=$(podman exec ${GUEST_CONTAINER} systemctl is-system-running 2>/dev/null || true)`,
        '  case "$state" in running|degraded|maintenance) break ;; esac',
        '  sleep 1',
        'done',
        'echo "stop-line-boot-1 state=$state"',
      ].join('\n',),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'stop-line-layout.log',
      script: inContainerCommand([
        layoutScript(),
        recordCheckoutScript(),
        installGatePlanScript(),
      ].join('\n',),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'stop-line-boot-2.log',
      script: stopLineRestartScript('stop-line-boot-2',),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'stop-line-gate-active.log',
      script: inContainerCommand(waitForGateActiveScript(),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStopLineStep({
      options,
      log: 'stop-line-phase-scene.log',
      script: inContainerCommand(stopLinePhaseScript('scene',),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'stop-line-shutdown.log',
      script: stopLineRestartScript('stop-line-boot-3',),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStopLineStep({
      options,
      log: 'stop-line-phase-reading.log',
      script: inContainerCommand(stopLinePhaseScript('reading',),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
  },);
  try {
    await guest({
      options,
      script: [
        'set -eu',
        `podman stop --time 30 ${GUEST_CONTAINER} 2>/dev/null || true`,
        `podman rm --force ${GUEST_CONTAINER} 2>/dev/null || true`,
        `LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib PATH=/opt/openzfs-2.4.4/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin zpool export -f ${POOL} || true`,
      ].join('\n',),
      log: 'stop-line-cleanup.log',
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
  }
  catch (cleanupError) {
    console.log(`stop-line guest: cleanup failed: ${String(cleanupError,)}`,);
  }
  if (Error.isError(failure,))
    throw failure;
  if (failure !== undefined)
    throw new Error('a stop-line phase failed with a value that is no error',);
}
