/**
 Watching the file the service started from for replacement on disk.
 
 @module
 */

import {
  stat,
} from 'node:fs/promises';

import { errorNameOf, } from './hook-types.ts';
import { serviceLogger, } from './service-logger.ts';

/**
 Milliseconds between checks that the service's own entry file was replaced.
 
 A replacement happens once per deploy, so a tenth of a second costs nothing and ends an idle service promptly.
 */
const RELOAD_POLL_MS = 100;

/**
 Sentinel for a timer that is not scheduled.
 */
const NO_TIMER: unique symbol = Symbol('runner-replacement-watch/no-timer-scheduled',);

/**
 Reads the identity fields of a file that tell a replacement from the same file.
 
 @param path - file to stat
 
 @returns text combining device, inode, times and size
 
 @example
 ```ts
 await fileIdentity('/repo/bundle/node/index.mjs');
 ```
 */
async function fileIdentity(path: string,): Promise<string> {
  /**
   File metadata read from the path.
   */
  const info = await stat(path,);
  return [
    String(info.dev,),
    String(info.ino,),
    String(info.mtimeMs,),
    String(info.ctimeMs,),
    String(info.size,),
  ]
    .join(':',);
}

/**
 Starts watching the file the service was started from for replacement.
 
 @param path - file path to watch
 
 @param onReplaced - called once when its identity changes
 
 @returns function stopping the watch
 
 @throws whichever filesystem error the first read raises
 
 @example
 ```ts
 const stop = await watchRunnerFile({ path: '/repo/bundle/node/index.mjs', onReplaced });
 ```
 */
async function watchRunnerFile({
  path,
  onReplaced,
}: {
  readonly path: string;
  readonly onReplaced: () => void;
},): Promise<() => void> {
  /**
   Identity fields read when watching began.
   */
  const initial = await fileIdentity(path,);
  /**
   Watch state shared by its timer callbacks.
   */
  const state: {
    stopped: boolean;
    timer: ReturnType<typeof setTimeout> | typeof NO_TIMER;
  } = {
    stopped: false,
    timer: NO_TIMER,
  };
  /**
   Checks the file's identity once, then schedules the next check.
   */
  async function poll(): Promise<void> {
    if (state.stopped)
      return;
    try {
      /**
       Identity fields read by this check.
       */
      const current = await fileIdentity(path,);
      if (current !== initial) {
        state.stopped = true;
        onReplaced();
        return;
      }
    }
    catch (error) {
      serviceLogger.debug(`runner file could not be statted while watching: ${errorNameOf(error,)}`,);
    }
    if (!state.stopped) {
      state.timer = setTimeout(
        function nextPoll(): void {
          void poll();
        },
        RELOAD_POLL_MS,
      );
      state.timer
        .unref();
    }
  }
  state.timer = setTimeout(
    function firstPoll(): void {
      void poll();
    },
    RELOAD_POLL_MS,
  );
  state.timer
    .unref();
  return function stopWatching(): void {
    state.stopped = true;
    if (state.timer !== NO_TIMER)
      clearTimeout(state.timer,);
  };
}

export { watchRunnerFile, };
