// Running one phase and one restart of the restarted guest test on this runner.
//
// What:  runs a container step, prints the test's result lines, stops and starts the container with a fresh pool
//        import, and drives one failing boot's break, read and restore.
// Why here: the check that orders the phases stays under the file length limit and both files read one helper for the
//        step and the restart.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  printRestartGuestDiagnostics,
} from './collecting-the-restart-guest-diagnostics.ts';
import {
  breakProviderLines,
  GUEST_CONTAINER,
  inContainerCommand,
  phaseScript,
  POOL,
  RESTART_GUEST_TEST,
  restoreProviderLines,
  waitForBootScript,
  withOpenZfs,
} from './the-restart-guest-setup-on-this-runner.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 How long one container start and phase may take.
 */
export const CONTAINER_STEP_TIMEOUT_MS = 300_000;

/**
 The log lines every phase prints from the test binary.
 */
const RESULT_MARKERS: readonly string[] = [
  RESTART_GUEST_TEST,
  'test result:',
  'panicked at',
];

/**
 The trailing lines a failed step repeats.
 */
const FAILED_LOG_TAIL_LINES = 60;

/**
 How many seconds the container's systemd is given to stop.
 */
const CONTAINER_STOP_SECONDS = 60;

/**
 Print the test result lines one phase log holds.

 @param options - run options naming the log folder

 @param log - the log's name under that folder

 @example
 ```ts
 await printResultLines({ options, log: 'restart-phase-install.log' });
 ```
 */
async function printResultLines({
  options,
  log,
}: {
  readonly options: Options;
  readonly log: string;
},): Promise<void> {
  /**
   The whole phase log the guest command wrote.
   */
  const text = await readFile(
    join(
      options.logDir,
      log,
    ),
    'utf8',
  );
  for (const line of text.split('\n',)) {
    if (RESULT_MARKERS.some(function markerOf(marker: string,): boolean {
      return line.includes(marker,);
    },))
      console.log(`restart guest: ${line}`,);
  }
}

/**
 Run one phase inside the container and print the test name's result, or the log tail when it failed.

 @param options - run options

 @param log - the log's name

 @param script - the command the host runs, which enters the container

 @param timeout - the bound in milliseconds

 @example
 ```ts
 await runStep({ options, log: 'a.log', script: 'true', timeout: 1000 });
 ```
 */
export async function runStep({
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
    await printResultLines({
      options,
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
      console.log(`restart guest: ${log} has no readable log: ${String(readError,)}`,);
    }
    console.log(`restart guest: ${log} failed; last lines:`,);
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
 Run one async body and answer the error it threw, or no value when it passed.

 @param body - the work to run

 @returns the thrown error, or no value when the body passed

 @example
 ```ts
 const failure = await attemptPhase(async () => { await runStep({ options, log: 'a.log', script: 'true', timeout: 1000 }); });
 ```
 */
export async function attemptPhase(body: () => Promise<void>,): Promise<unknown> {
  try {
    await body();
    return undefined;
  }
  catch (error) {
    console.log(`restart guest: a phase threw: ${String(error,)}`,);
    return error;
  }
}

/**
 Stop the container, export the pool, start the container again and wait for its systemd.

 @param options - run options

 @param label - the word the wait line prints

 @param index - the restart number, used in the log name

 @example
 ```ts
 await restartGuest({ options, label: 'boot-2', index: 1 });
 ```
 */
export async function restartGuest({
  options,
  label,
  index,
}: {
  readonly options: Options;
  readonly label: string;
  readonly index: number;
},): Promise<void> {
  /**
   The stop, pool export, start and wait script on the host.
   */
  const script = [
    'set -eu',
    `export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib`,
    `export PATH=/opt/openzfs-2.4.4/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    `podman stop --time ${String(CONTAINER_STOP_SECONDS,)} ${GUEST_CONTAINER}`,
    `if zpool list -H -o name ${POOL} >/dev/null 2>&1; then zpool export -f ${POOL}; fi`,
    `if zpool list -H -o name ${POOL} >/dev/null 2>&1; then echo "the pool ${POOL} is still imported after the export, so the next systemd boot would not import it anew; zpool status says:" >&2; zpool status ${POOL} >&2; exit 1; fi`,
    `if test -f /opt/openzfs-2.4.4/etc/zfs/zpool.cache.restart; then cp --force /opt/openzfs-2.4.4/etc/zfs/zpool.cache.restart /opt/openzfs-2.4.4/etc/zfs/zpool.cache; fi`,
    `podman start ${GUEST_CONTAINER}`,
    waitForBootScript(label,),
  ].join('\n',);
  await runStep({
    options,
    log: `restart-reboot-${String(index,)}.log`,
    script,
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
}

/**
 Break one provider, restart the container, read the failed boot and restore the provider.

 @param options - run options

 @param provider - `import`, `key` or `checkout-mount`

 @param index - the restart number, used in the log name

 @example
 ```ts
 await failingBoot({ options, provider: 'key', index: 3 });
 ```
 */
export async function failingBoot({
  options,
  provider,
  index,
}: {
  readonly options: Options;
  readonly provider: string;
  readonly index: number;
},): Promise<void> {
  /**
   The script that breaks the provider inside the container.
   */
  const breakScript = withOpenZfs(breakProviderLines(provider,),);
  await runStep({
    options,
    log: `restart-break-${provider}.log`,
    script: inContainerCommand(breakScript,),
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
  await restartGuest({
    options,
    label: `boot-${String(index + 1,)}`,
    index,
  },);
  await runStep({
    options,
    log: `restart-phase-read-failed-${provider}.log`,
    script: inContainerCommand(phaseScript({
      phase: 'read',
      expectation: 'failed',
    },),),
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
  /**
   The script that restores the provider inside the container.
   */
  const restoreScript = withOpenZfs(restoreProviderLines(provider,),);
  await runStep({
    options,
    log: `restart-restore-${provider}.log`,
    script: inContainerCommand(restoreScript,),
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
}
