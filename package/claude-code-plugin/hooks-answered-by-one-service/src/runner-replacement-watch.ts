/**
 Watching the folder that holds the service's own file for replacement, with no timer asking the disk.
 
 @module
 */

import {
  watch,
  type FSWatcher,
} from 'node:fs';
import { stat as defaultStat, } from 'node:fs/promises';
import {
  basename,
  dirname,
} from 'node:path';

import { errorNameOf, } from './hook-types.ts';
import { serviceLogger, } from './service-logger.ts';

/**
 File identity fields that tell a replacement from the same file.
 */
type FileStat = Readonly<{
  readonly dev: number;
  readonly ino: number;
  readonly mtimeMs: number;
  readonly ctimeMs: number;
  readonly size: number;
}>;

/**
 Stand-in or real stat reader.
 */
type StatFile = (path: string,) => Promise<FileStat>;

/**
 Stand-in or real folder watcher.
 */
type WatchFolder = typeof watch;

/**
 Test or system sources for watching a runner file.
 */
type RunnerWatchSources = Readonly<{
  readonly statFile?: StatFile;
  readonly watchFolder?: WatchFolder;
}>;

/**
 The watch returned to the service.
 */
type RunnerReplacementWatch = Readonly<{
  readonly checkBeforeAnswer: () => Promise<boolean>;
  readonly stop: () => void;
}>;

/**
 Sentinel for a folder watcher that is not open.
 */
const NO_WATCHER: unique symbol = Symbol('runner-replacement-watch/no-open-watcher',);

/**
 Reads the identity fields of a file that tell a replacement from the same file.
 
 @param path - file to stat
 
 @param statFile - stat reader to use
 
 @returns text combining device, inode, times and size
 
 @example
 ```ts
 await fileIdentity({ path: '/repo/bundle/node/index.mjs', statFile: defaultStat });
 ```
 */
async function fileIdentity({
  path,
  statFile,
}: {
  readonly path: string;
  readonly statFile: StatFile;
},): Promise<string> {
  /**
   File metadata read from the path.
   */
  const info = await statFile(path,);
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
 Says whether one folder watch event names the watched file, or names no file at all.
 
 @param filename - filename the event carried, or absent when the platform names none
 
 @param base - watched file's name inside its folder
 
 @returns true when the event can concern the watched file
 
 @example
 ```ts
 filenameMatches({ filename: 'index.mjs', base: 'index.mjs' }); // true
 ```
 */
function filenameMatches({
  filename,
  base,
}: {
  readonly filename: unknown;
  readonly base: string;
},): boolean {
  if ((filename === undefined) || (filename === null))
    return true;
  if ((typeof filename) === 'string')
    return filename === base;
  if (filename instanceof Uint8Array)
    return Buffer.from(filename,)
      .toString('utf8',)
      === base;
  return false;
}

/**
 Watches the folder that holds the runner file, or falls back to comparing the file before each answer.
 
 @param path - file path to watch
 
 @param onReplaced - called once when its identity changes
 
 @param sources - optional test stand-ins for stat and folder watch
 
 @returns handle that checks before an answer only in fallback mode and stops the watch
 
 @throws whichever filesystem error the first stat raises
 
 @example
 ```ts
 const watch = await watchRunnerFile({ path: '/repo/bundle/node/index.mjs', onReplaced });
 ```
 */
async function watchRunnerFile({
  path,
  onReplaced,
  sources,
}: {
  readonly path: string;
  readonly onReplaced: () => void;
  readonly sources?: RunnerWatchSources;
},): Promise<RunnerReplacementWatch> {
  /**
   Stat reader this watch uses.
   */
  const statFile = sources?.statFile ?? defaultStat;
  /**
   Folder watcher this watch uses.
   */
  const watchFolder = sources?.watchFolder ?? watch;
  /**
   Folder that holds the runner file.
   */
  const folder = dirname(path,);
  /**
   Runner file's name inside its folder.
   */
  const base = basename(path,);
  /**
   Identity fields read when watching began.
   */
  const initial = await fileIdentity({
    path,
    statFile,
  },);
  /**
   Watch state shared by its callbacks.
   */
  const state: {
    stopped: boolean;
    checking: boolean;
    pendingEvent: boolean;
    fallback: boolean;
    watcher: FSWatcher | typeof NO_WATCHER;
  } = {
    stopped: false,
    checking: false,
    pendingEvent: false,
    fallback: false,
    watcher: NO_WATCHER,
  };

  /**
   Closes the open folder watcher when one is open.
   */
  function stopWatcher(): void {
    if (state.watcher !== NO_WATCHER) {
      state.watcher
        .close();
      state.watcher = NO_WATCHER;
    }
  }

  /**
   Switches to comparing the file before each answer and says so once.
   
   @param reason - short name of the watch failure
   */
  function enterFallback(reason: string,): void {
    if (state.fallback || state.stopped)
      return;
    state.fallback = true;
    stopWatcher();
    serviceLogger.warn(`runner file watch unavailable; comparing the file once before each answer instead: ${reason}`,);
  }

  /**
   Marks the service replaced and stops watching.
   */
  function markReplaced(): void {
    if (state.stopped)
      return;
    state.stopped = true;
    stopWatcher();
    onReplaced();
  }

  /**
   Compares the file's current identity with the one read at start.
   
   @returns true when the file was replaced
   */
  async function checkOnce(): Promise<boolean> {
    if (state.stopped)
      return false;
    try {
      /**
       Identity fields read by this check.
       */
      const current = await fileIdentity({
        path,
        statFile,
      },);
      if (current !== initial) {
        markReplaced();
        return true;
      }
    }
    catch (error) {
      serviceLogger.debug(`runner file could not be statted while watching: ${errorNameOf(error,)}`,);
    }
    return false;
  }

  /**
   Handles one folder watch event without overlapping identity checks.
   
   @param filename - filename the event named, when it named one
   */
  function onFolderEvent(filename: unknown,): void {
    if (state.stopped || state.fallback)
      return;
    if (!filenameMatches({
      filename,
      base,
    }))
      return;
    if (state.checking) {
      state.pendingEvent = true;
      return;
    }
    state.checking = true;
    void (async function checkAfterEvent(): Promise<void> {
      state.pendingEvent = false;
      await checkOnce();
      if (state.pendingEvent && (!state.stopped)
        && (!state.fallback)) {
        state.checking = false;
        onFolderEvent(base,);
        return;
      }
      state.checking = false;
    })();
  }

  try {
    /**
     Watcher on the folder that holds the runner file.
     */
    const watcher = watchFolder(
      folder,
      function onWatchEvent(
        _eventType: string,
        filename: unknown,
      ): void {
        onFolderEvent(filename,);
      },
    );
    state.watcher = watcher;
    watcher.unref();
    watcher.on(
      'error',
      function onWatchError(error: unknown,): void {
        enterFallback(errorNameOf(error,),);
      },
    );
  }
  catch (error) {
    enterFallback(errorNameOf(error,),);
  }

  return {
    checkBeforeAnswer: async function checkBeforeAnswer(): Promise<boolean> {
      if ((!state.fallback) || state.stopped)
        return false;
      return await checkOnce();
    },
    stop: function stop(): void {
      state.stopped = true;
      stopWatcher();
    },
  };
}

export type {
  FileStat,
  RunnerReplacementWatch,
  RunnerWatchSources,
  StatFile,
  WatchFolder,
};
export { watchRunnerFile, };
