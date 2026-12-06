/**
 Which of the two things the watcher does with a hook run that made no progress, and the boundary it sends a signal through.

 The word comes from the environment the unit starts the watcher with, `CPU_WATCH_HOOK_RUN_MODE`, and the repository's unit
 file starts it in `end`: the day of lines that was waited for held one run the watcher named and left alone, and the owner
 switched the ending on at 2026-12-06T07:48:51-05:00 after the session named the two hooks that wait by design (`README.md`,
 "A hook run that makes no progress"). `report` stays a mode this program has, and a watcher started with no word starts in
 it: it names a run it would end and signals nothing.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { INTERVAL_MS, } from './constants.ts';
import type {
  HookRunEnding,
  HookRunEndingMode,
  SignalDelivery,
} from './types.ts';

/**
 The mode a watcher starts in when the environment names none: it writes the line it would write and signals nothing.
 */
export const DEFAULT_HOOK_RUN_MODE: HookRunEndingMode = 'report';

/**
 The environment variable the unit starts the watcher with.
 */
export const HOOK_RUN_MODE_VARIABLE = 'CPU_WATCH_HOOK_RUN_MODE';

/**
 Reads the one word that chooses between reporting and ending.

 A word the watcher does not know is an error rather than a fallback: a watcher started with `env` misspelt must not silently
 end nothing or, worse, end everything.

 @param env - environment the watcher was started with

 @returns the mode

 @throws Error when the word is neither `report` nor `end`

 @example
 ```ts
 resolveHookRunMode({},); // 'report'
 resolveHookRunMode({ CPU_WATCH_HOOK_RUN_MODE: 'end', },); // 'end'
 ```
 */
export function resolveHookRunMode(env: Readonly<NodeJS.ProcessEnv>,): HookRunEndingMode {
  /**
   The word the environment holds, or the default when it holds none.
   */
  const word = env[HOOK_RUN_MODE_VARIABLE];
  if (word === undefined) return DEFAULT_HOOK_RUN_MODE;
  if ((word === 'report') || (word === 'end')) return word;
  throw new Error(
    `${HOOK_RUN_MODE_VARIABLE} is ${JSON.stringify(word,)}: it takes report, which names a hook run that makes no progress and `
      + 'signals nothing, or end, which ends that run; nothing else is a mode',
  );
}

/**
 Builds the ending the watcher's passes send their signals through, which is where a signal leaves this program.

 One signal is one `process.kill`, and a signal to a process that is already gone is ordinary: the process was judged from a
 reading of `/proc`, and between that reading and this call it may have ended. That error is logged at `debug` and never
 fails a pass, because a hook run that ended on its own is the outcome the ending wanted.

 @param mode - whether a run that makes no progress is ended or only named as one that would be
 
 @param l - logger of the watcher

 @returns the ending a pass hands its hook-run watch

 @example
 ```ts
 await runPass({ state, inputs: { ..., ending: hookRunEnding({ mode: 'report', l, },), }, now, },);
 ```
 */
export function hookRunEnding({
  mode,
  l,
}: Readonly<{
  mode: HookRunEndingMode;
  l: Logger;
}>,): HookRunEnding {
  /**
   Logger tagged with this function.
   */
  const el = tagged({
    tag: hookRunEnding.name,
    l,
  },);
  return {
    mode,
    intervalMs: INTERVAL_MS,
    send: function send(request: Readonly<{
      pid: number;
      signal: NodeJS.Signals
    }>,): SignalDelivery {
      try {
        process.kill(
          request.pid,
          request.signal,
        );
        return { state: 'sent', };
      } catch (error) {
        // A process that ended between the reading and this call is gone; anything else is a refusal, and is named as one.
        if ((Error.isError(error,)) && ('code' in error)
          && (error.code === 'ESRCH')) {
          el.debug(
            `HOOK-RUN-SIGNAL-NOT-SENT ${request.signal} to ${String(request.pid,)}: the process is gone `
              + `(${caughtValueText(error,)})`,
          );
          return { state: 'gone', };
        }
        return {
          state: 'refused',
          reason: caughtValueText(error,),
        };
      }
    },
  };
}
