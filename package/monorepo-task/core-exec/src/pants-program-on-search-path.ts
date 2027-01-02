/**
 Chooses the Pants program the command guard hands a command to: the next `pants` on the search path that is not the
 guard, which is the program a shell would run if the guard's folder were not there.

 The guard must never start itself. It skips every `pants` whose real file is a guard program, of this checkout or
 another. A program that runs a guard again (a wrapper script, or the script Pants writes for a `runnable_dependencies`
 entry) is caught by a note the guard leaves in the environment. Imports only `node:` modules.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the search path is read before Pants starts, one entry after another, as a shell reads it. */

import {
  existsSync,
  realpathSync,
  statSync,
} from 'node:fs';
import {
  basename,
  delimiter,
  resolve,
} from 'node:path';

//region Constants

/**
 Program name searched for.
 */
export const PANTS_PROGRAM_NAME = 'pants';

/**
 The folder beside this module that holds only the `pants` command guard: a link named as the program, which continuous
 integration puts first on the search path.
 */
export const GUARD_FOLDER_NAME = 'on-search-path-before-the-locked-pants';

/**
 Start of the file name of the guard program, in its source and in anything built from it.
 */
export const GUARD_PROGRAM_NAME_START = 'pants-command-goal-guard.';

/**
 Environment variable in which a guard says which process it ran as, how many guards this chain of starts has passed,
 and which programs this process was handed to.
 */
export const GUARD_STARTS_VARIABLE = 'MONOCHROMATIC_PANTS_GUARD_STARTED';

/**
 How many guards one chain of starts may pass. A usual call passes one, because the guard takes its own folder off the
 search path it gives Pants, so what Pants starts does not meet it again. The other wrappers of this repository stop a
 chain at the same count (`MAX_ARRIVAL_HOPS` in `package/no-shadow-starts-a-shadow/core-rust/src/arrival_marker.rs`).
 */
export const MOST_GUARD_STARTS_IN_ONE_CHAIN = 8;

/**
 Status a shell gives a command it cannot find.
 */
const NOT_FOUND_STATUS = 127;

/**
 Permission bits that let somebody run a file.
 */
const RUN_PERMISSION_BITS = 0o111;

//endregion Constants

//region Sentinels

/**
 Answer of {@link pantsOnSearchPath} when no program is left to start.
 */
const NO_PANTS_PROGRAM: unique symbol = Symbol('no pants on PATH beside guards and tried programs',);

//endregion Sentinels

//region Errors

/**
 The guard cannot name a Pants program to start.
 */
export class PantsStartError extends Error {
  /**
   Exit status the guard ends with.
   */
  public readonly status: number;

  /**
   @param message - what the person reads

   @param status - exit status
   */
  public constructor({
    message,
    status,
  }: {
    readonly message: string;
    readonly status: number;
  },) {
    super(message,);
    this.name = 'PantsStartError';
    this.status = status;
  }
}

//endregion Errors

//region Programs

/**
 Whether a path is a file somebody may run, following links.

 @param path - candidate

 @returns true for a runnable file

 @example
 ```ts
 isRunnableFile('/bin/sh'); // true
 ```
 */
function isRunnableFile(path: string,): boolean {
  if (!existsSync(path,))
    return false;
  /**
   What the path leads to.
   */
  const found = statSync(path,);
  return found.isFile() && ((found.mode & RUN_PERMISSION_BITS) !== 0);
}

/**
 Whether an existing program is a Pants command guard.

 @param path - program that exists

 @returns true when its real file carries the guard program's name

 @example
 ```ts
 isGuardProgram('/repo/package/monorepo-task/core-exec/src/on-search-path-before-the-locked-pants/pants'); // true
 ```
 */
function isGuardProgram(path: string,): boolean {
  return basename(realpathSync(path,),)
    .startsWith(GUARD_PROGRAM_NAME_START,);
}

/**
 The first `pants` on a search path that is neither a guard nor already tried.

 @param searchPath - value of `PATH`

 @param tried - programs this process was already handed to, which led back to a guard

 @returns the program's absolute path, or {@link NO_PANTS_PROGRAM} when the search path has none left

 @example
 ```ts
 pantsOnSearchPath({ searchPath: '/repo/.cache/chromapm-bin', tried: [] });
 // '/repo/.cache/chromapm-bin/pants'
 ```
 */
function pantsOnSearchPath({
  searchPath,
  tried,
}: {
  readonly searchPath: string;
  readonly tried: readonly string[];
},): string | typeof NO_PANTS_PROGRAM {
  return searchPath.split(delimiter,)
    .map(function candidateIn(folder,) {
      // An empty entry is the current folder, as a shell reads it, and the path stays absolute either way.
      return resolve(
        folder,
        PANTS_PROGRAM_NAME,
      );
    },)
    .find(function startable(candidate,) {
      return isRunnableFile(candidate,)
        && (!isGuardProgram(candidate,))
        && (!tried.includes(candidate,));
    },)
    ?? NO_PANTS_PROGRAM;
}

/**
 A search path without the folders whose `pants` is a guard, every other entry as it was.

 @param searchPath - value of `PATH`

 @returns the value without guard folders

 @example
 ```ts
 searchPathWithoutGuardFolders('/guard-folder:/usr/bin'); // '/usr/bin'
 ```
 */
export function searchPathWithoutGuardFolders(searchPath: string,): string {
  return searchPath.split(delimiter,)
    .filter(function holdsNoGuard(folder,) {
      /**
       The `pants` of this folder, when there is one.
       */
      const candidate = resolve(
        folder,
        PANTS_PROGRAM_NAME,
      );
      return !(isRunnableFile(candidate,) && isGuardProgram(candidate,));
    },)
    .join(delimiter,);
}

//endregion Programs

//region The note a guard leaves

/**
 What an earlier guard of this chain noted.
 */
type GuardNote = {
  readonly process: string;
  readonly starts: number;
  readonly tried: readonly string[];
};

/**
 Reads an earlier guard's note.

 @param environment - environment the guard was started with

 @returns the note in {@link GUARD_STARTS_VARIABLE}, or one of no start when the variable is absent or no guard wrote it

 @example
 ```ts
 guardNoteOf({}); // { process: '', starts: 0, tried: [] }
 ```
 */
function guardNoteOf(environment: Readonly<NodeJS.ProcessEnv>,): GuardNote {
  /**
   The note of a chain no guard has started in.
   */
  const none: GuardNote = {
    process: '',
    starts: 0,
    tried: [],
  };
  /**
   What the variable holds; absent and empty both mean no earlier guard.
   */
  const value = environment[GUARD_STARTS_VARIABLE] ?? '';
  /**
   The lines a guard writes: the process, the count, then one program on each line.
   */
  const [processIds = '', starts = '', ...tried] = value.split('\n',);
  /**
   The count as a number.
   */
  const count = Number(starts,);
  return (Number.isSafeInteger(count,) && (count > 0)) ? {
    process: processIds,
    starts: count,
    tried,
  } : none;
}

/**
 The program to hand a command to and the environment to give it.

 @param environment - environment the guard was started with

 @param processIds - the guard's process and its parent, which stay the same when a program replaces itself with another

 @returns the program and its environment

 @throws {@link PantsStartError} when the search path has no Pants, or a program on it keeps leading back to a guard

 @example
 ```ts
 pantsStartOf({ environment: process.env, processIds: `${process.pid} ${process.ppid}` });
 ```
 */
export function pantsStartOf({
  environment,
  processIds,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly processIds: string;
},): {
  readonly program: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
} {
  /**
   What an earlier guard noted.
   */
  const note = guardNoteOf(environment,);
  /**
   Programs this same process already became, each of which ran a guard again.
   */
  const tried = note.process === processIds ? note.tried : [];
  /**
   Guards this chain has passed, this one included.
   */
  const starts = note.starts + 1;
  if (starts > MOST_GUARD_STARTS_IN_ONE_CHAIN) {
    /**
     Programs the last guard of the chain was handed to.
     */
    const last = note.tried
      .join(', ',);
    throw new PantsStartError({
      message: `pants: stopped after ${String(MOST_GUARD_STARTS_IN_ONE_CHAIN,)} starts of the command guard in one chain: a program on the search path runs the guard again instead of Pants. Last handed to: ${last}. Remove that program from PATH, or unset ${GUARD_STARTS_VARIABLE} if the chain is one you meant.`,
      status: 1,
    },);
  }
  /**
   The search path the guard was given.
   */
  const searchPath = environment.PATH ?? '';
  /**
   The program to start.
   */
  const program = pantsOnSearchPath({
    searchPath,
    tried,
  },);
  if (program === NO_PANTS_PROGRAM)
    throw new PantsStartError({
      message: [
        'pants: no Pants program on the search path after the command guard.',
        ...(tried.length === 0 ? [] : [`These ran the guard again: ${tried.join(', ',)}.`,]),
        `Searched: ${searchPath}`,
      ].join(' ',),
      status: NOT_FOUND_STATUS,
    },);
  return {
    program,
    environment: {
      ...environment,
      PATH: searchPathWithoutGuardFolders(searchPath,),
      [GUARD_STARTS_VARIABLE]: [
        processIds,
        String(starts,),
        ...tried,
        program,
      ].join('\n',),
    },
  };
}

//endregion The note a guard leaves
