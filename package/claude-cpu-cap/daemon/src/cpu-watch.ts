// Persistent guard for Claude sessions' CPU use, run as the user unit `claude-cpu-watch.service`.
// 1. Reconciles the `claude-code-bash` cgroup quota to the thread count in `~/.config/claude-cpu-cap/threads`
//    (Claude Code recreates that cgroup in every boot and has no CPU limit setting of its own).
// 2. Logs one line per alert or recovery when the system degrades; routine samples go to the sample log only.
// Test the alert path with e.g. `CPU_WATCH_LIMIT_CPU_SOME=0 node cpu-watch.ts`.
import { cpus, } from 'node:os';
import { join, } from 'node:path';
import { setInterval, } from 'node:timers/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  ABSENT,
  CHECK_START_ARGUMENT,
  INTERVAL_MS,
} from './constants.ts';
import {
  desktopNotifier,
  openNotificationLibrary,
} from './desktop-notification.ts';
import {
  hookRunEnding,
  resolveHookRunMode,
} from './hook-run-ending.ts';
import { discoverSensors, } from './hwmon.ts';
import { NOTIFICATION_LIBRARY_FILE_NAME, } from './installed-daemon-paths.ts';
import {
  FALLBACK_UID,
  resolveLimits,
  resolvePaths,
  resolveSessionLimits,
  resolveThermalTuning,
} from './paths.ts';
import { NO_READING, } from './power.ts';
import {
  INITIAL_STATE_BASE,
  runPass,
  stateAfterFailedPass,
} from './run-pass.ts';
import { INITIAL_STREAKS, } from './streak.ts';
import type {
  PassInputs,
  WatchState,
} from './types.ts';

/**
 Whether an error is the abort that ends the tick source.

 @param error - caught value

 @returns true for an `AbortError`

 @example
 ```ts
 isAbort(new DOMException('stop', 'AbortError',),); // true
 ```
 */
export function isAbort(error: unknown,): boolean {
  return (Error.isError(error,)) && (error.name === 'AbortError');
}

/**
 Runs a pass on every tick until the signal aborts; a failed pass is logged and the loop carries on
 with the state the pass reached, with its tick time advanced so the failure is not read as scheduler lag.

 @param inputs - constant pass inputs
 
 @param l - logger tagged for the loop
 
 @param signal - aborts the tick source and ends the loop

 @returns the last state

 @example
 ```ts
 await watchLoop({ inputs, l, signal: new AbortController().signal, },);
 ```
 */
export async function watchLoop({
  inputs,
  l,
  signal,
}: Readonly<{
  inputs: PassInputs;
  l: Logger;
  signal: AbortSignal;
}>,): Promise<WatchState> {
  /**
   State carried between passes, replaced after each good pass.
   */
  let state: WatchState = {
    ...INITIAL_STATE_BASE,
    streaks: INITIAL_STREAKS,
    reading: NO_READING,
    previousTickAt: performance.now(),
  };
  try {
    for await (const _tick of setInterval(
      INTERVAL_MS,
      undefined,
      { signal, },
    )) {
      /**
       Tick time of this pass, used whether the pass returns or throws.
       */
      const now = performance.now();
      try {
        state = await runPass({
          state,
          inputs,
          now,
        },);
      } catch (error) {
        l.error(`WATCHER-ERROR ${String(error,)}`,);
        state = stateAfterFailedPass({
          state,
          now,
        },);
      }
    }
  } catch (error) {
    if (!isAbort(error,)) throw error;
    l.debug(`watch loop ended by abort (${String(error,)})`,);
  }
  return state;
}

/**
 Waits for SIGTERM, logs the stop line, flushes the logger so the line is not lost, and aborts the watch loop.

 @param l - logger for the stop line
 
 @param controller - controller whose signal ends the watch loop

 @example
 ```ts
 await stopOnSigterm({ l, controller: new AbortController(), },);
 ```
 */
export async function stopOnSigterm({
  l,
  controller,
}: Readonly<{
  l: Logger;
  controller: AbortController;
}>,): Promise<void> {
  /* oxlint-disable-next-line promise/avoid-new -- `process` reports SIGTERM through an event, so a promise that settles once is the only bridge (rule PP1). */
  await new Promise<void>(function waitForSigterm(resolve,) {
    process.once(
      'SIGTERM',
      resolve,
    );
  },);
  l.info('WATCHER-STOPPED claude-cpu-watch received SIGTERM; no alerts until it restarts',);
  await l.flush();
  controller.abort();
}

/**
 Starts the watcher: resolves paths, sensors, limits and inputs, logs the start line and either exits after the start check or
 runs the loop until SIGTERM.

 @param env - environment with optional `CPU_WATCH_*` overrides

 @param checkStart - when true, return after the start line and its flush instead of running the loop

 @throws Error when `checkStart` is true and the notification library beside this file cannot be opened

 @example
 ```ts
 await main({ env: process.env, checkStart: false, },);
 ```
 */
export async function main({
  env,
  checkStart,
}: Readonly<{
  env: Readonly<NodeJS.ProcessEnv>;
  checkStart: boolean;
}>): Promise<void> {
  /**
   Logger tagged with this function.
   */
  const l = tagged({ tag: main.name, },);
  /**
   Paths the watcher reads and writes.
   */
  const paths = resolvePaths({
    env,
    uid: process.getuid?.() ?? FALLBACK_UID,
  },);
  /**
   Sensor locations found on this host.
   */
  const sensors = await discoverSensors(paths.hwmonRoot,);
  /**
   Alert limits.
   */
  const limits = resolveLimits(env,);
  /**
   Limits of the session watch and of the host's memory.
   */
  const sessionLimits = resolveSessionLimits(env,);
  /**
   Whether a hook run that makes no progress is ended or only named as one that would be.
   */
  const hookRunMode = resolveHookRunMode(env,);
  /**
   The notification library the installer places beside the running bundle.
   */
  const libraryFile = join(
    import.meta.dirname,
    NOTIFICATION_LIBRARY_FILE_NAME,
  );
  try {
    await openNotificationLibrary({
      l,
      libraryFile,
    },);
  } catch (error) {
    // The installer does not switch to a copy that could show nothing; a running watcher still watches.
    if (checkStart) {
      throw new Error(
        `the notification library ${libraryFile} cannot be opened by this copy, which could show nothing: ${caughtValueText(error,)}`,
        { cause: error, },
      );
    }
    l.warn(`NOTIFICATION-LIBRARY-NOT-OPENED nothing is shown on the desktop: ${caughtValueText(error,)}`,);
  }
  /**
   Every constant input one pass reads, built before the start check returns so an invalid override fails there too.
   */
  const inputs: PassInputs = {
    paths,
    sensors,
    limits,
    ...resolveThermalTuning(env,),
    totalThreads: cpus()
      .length,
    sessionLimits,
    ending: hookRunEnding({
      mode: hookRunMode,
      l,
    },),
    notify: desktopNotifier({
      l,
      libraryFile,
    },),
    l,
  };
  l.info(
    `WATCHER-STARTED limits ${JSON.stringify(limits,)} session limits ${JSON.stringify(sessionLimits,)} hook runs ${
      hookRunMode === 'end' ? 'ENDED when nothing of a run moves across two intervals' : 'REPORTED, never ended'
    } temperature ${sensors.temperatureFile === ABSENT ? 'unavailable' : sensors.temperatureFile}`,
  );
  if (checkStart) {
    await l.flush();
    return;
  }
  /**
   Ends the watch loop when SIGTERM arrives.
   */
  const controller = new AbortController();
  await Promise.all([
    stopOnSigterm({
      l,
      controller,
    },),
    watchLoop({
      inputs,
      l,
      signal: controller.signal,
    },),
  ],);
}

if (import.meta.main) {
  /**
   Arguments the process was started with.
   */
  const { argv: processArguments } = process;
  await main({
    env: process.env,
    checkStart: processArguments.includes(CHECK_START_ARGUMENT,),
  },);
}
