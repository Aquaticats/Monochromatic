/**
 Tells whether a `git worktree add` is already running on this computer.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { LocalResourceSources, } from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-types.ts';

import { heavyKindOf, } from './heavy-work-programs.ts';
import type { HeavyWorkFiles, } from './heavy-work-types.ts';

//region Logger

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'pi-guardrail-worktree-add', },);

//endregion Logger

//region Processes

/**
 Folder that holds one entry per process.
 */
const PROCESS_TABLE = '/proc';

/**
 Tells whether one process is a `git worktree add`.

 Only its command line is read, never its environment.

 @param pid - entry of the process table

 @param sources - probe sources, which read the table

 @param files - file system questions of the reader of commands

 @returns whether it is one; a process that ended or cannot be read counts as none

 @example
 ```ts
 await isWorktreeAdd({ pid: '12', sources, files });
 ```
 */
async function isWorktreeAdd({
  pid,
  sources,
  files,
}: {
  readonly pid: string;
  readonly sources: LocalResourceSources;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  try {
    /**
     Words of the process, each ended by a NUL character.
     */
    const words = (await sources.readText(`${PROCESS_TABLE}/${pid}/cmdline`,)).split('\0',);
    if (!words.includes('worktree',))
      return false;
    return (await heavyKindOf({
      words,
      assignments: [],
      cwd: PROCESS_TABLE,
      folderKnown: false,
      inputIsGiven: false,
      files,
    },)) === 'worktree-add';
  }
  catch (error: unknown) {
    l.debug(`process ${pid} cannot be read: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Tells whether any process is a `git worktree add`.

 The command about to run is not one yet, so every one found is another.

 @param sources - probe sources, which read the process table

 @param files - file system questions of the reader of commands

 @returns whether one runs; false where there is no process table

 @example
 ```ts
 await aWorktreeAddRuns({ sources, files });
 ```
 */
async function aWorktreeAddRuns({
  sources,
  files,
}: {
  readonly sources: LocalResourceSources;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  try {
    /**
     Entries of the table whose name is a process number.
     */
    const pids = (await sources.listDirectory(PROCESS_TABLE,)).filter(function isNumber(name,) {
      return Number.isSafeInteger(Number(name,),);
    },);
    /**
     Whether each is one.
     */
    const answers = await Promise.all(pids.map(async function judged(pid,) {
      return await isWorktreeAdd({
        pid,
        sources,
        files,
      },);
    },),);
    return answers.includes(true,);
  }
  catch (error: unknown) {
    l.debug(`the process table cannot be listed: ${caughtValueText(error,)}`,);
    return false;
  }
}

//endregion Processes

export { aWorktreeAddRuns, };
