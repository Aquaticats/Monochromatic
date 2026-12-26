/**
 What a sudo process was asked to run, and by whom.

 @module
 */

import { readlink, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ABSENT,
  found,
  type Found,
} from './found.ts';
import { processFile, } from './process-file.ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'sudo-request-notice', },);

/**
 Programs that only start others, so naming one says nothing about who asks.
 */
const STARTERS: ReadonlySet<string> = new Set([
  'bash',
  'dash',
  'env',
  'fish',
  'nohup',
  'setsid',
  'sh',
  'sudo',
  'timeout',
  'xargs',
  'zsh',
],);

/**
 Most programs looked at between sudo and the one that asks. No chain of starters is near this long; the bound
 ends the walk whatever `/proc` says.
 */
const LONGEST_CHAIN = 64;

/**
 Start of the line of `/proc/<pid>/status` that names the process that started this one.
 */
const PARENT_LINE = 'PPid:';

/**
 One request.

 @example
 ```ts
 const request: SudoRequest = { words: ['pacman', '--sync', 'vim',], program: 'claude', folder: '/home/me', };
 ```
 */
export type SudoRequest = {
  /**
   What follows `sudo` on its command line.
   */
  readonly words: readonly string[];

  /**
   Name of the program that asks; none when it has ended already.
   */
  readonly program?: string;

  /**
   Folder the request comes from; none when the program has ended already.
   */
  readonly folder?: string;
};

/**
 Reads which process started another.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the started process

 @returns number of the process that started it; absent for the first process and for one that has ended
 */
async function parentOf({
  procFolder,
  process,
}: {
  readonly procFolder: string;
  readonly process: number;
},): Promise<Found<number>> {
  /**
   Lines about the process.
   */
  const status = await processFile({
    procFolder,
    process,
    file: 'status',
  },);
  if (!status.found)
    return ABSENT;
  /**
   The lines themselves.
   */
  const { value: lines, } = status;
  /**
   The line for the parent.
   */
  const line = lines
    .split('\n',)
    .find(function namesTheParent(candidate,): boolean {
      return candidate.startsWith(PARENT_LINE,);
    },)
    ?? '';
  /**
   The number on it, zero for a process without a parent.
   */
  const parent = Number(line.slice(PARENT_LINE.length,),);
  return parent === 0 ? ABSENT : found(parent,);
}

/**
 Finds the program behind a request, passing over shells and other programs that only start one.

 @param procFolder - `/proc`, or a stand-in of a test

 @param first - number of the process that started sudo

 @returns its name; the name of the process that started sudo when there is nothing but starters; absent when that
 process has ended already
 */
async function askingProgram({
  procFolder,
  first,
}: {
  readonly procFolder: string;
  readonly first: number;
},): Promise<Found<string>> {
  /**
   Where the walk stands, how far it came, and the name it began at.
   */
  const walk: {
    process: Found<number>;
    steps: number;
    nearest: Found<string>;
  } = {
    process: found(first,),
    steps: 0,
    nearest: ABSENT,
  };
  while (walk.process
    .found
    && (walk.steps < LONGEST_CHAIN)) {
    /**
     Number of this process.
     */
    const { value: process, } = walk.process;
    /**
     Its name, which the file ends with a line break.
     */
    // oxlint-disable-next-line no-await-in-loop -- each process is found through the one before it
    const comm = await processFile({
      procFolder,
      process,
      file: 'comm',
    },);
    if (!comm.found)
      break;
    /**
     What the file holds.
     */
    const { value: line, } = comm;
    /**
     The name alone.
     */
    const name = line.trimEnd();
    if (!STARTERS.has(name,))
      return found(name,);
    if (walk.steps === 0)
      walk.nearest = found(name,);
    walk.steps += 1;
    // oxlint-disable-next-line no-await-in-loop -- each process is found through the one before it
    walk.process = await parentOf({
      procFolder,
      process,
    },);
  }
  return walk.nearest;
}

/**
 Reads the folder a process works in.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the process

 @returns the folder; absent when the process has ended or is another person's
 */
async function folderOf({
  procFolder,
  process,
}: {
  readonly procFolder: string;
  readonly process: number;
},): Promise<Found<string>> {
  try {
    return found(
      await readlink(join(
        procFolder,
        String(process,),
        'cwd',
      ),),
    );
  }
  catch (error: unknown) {
    l.debug(`the request is shown without a folder: ${caughtValueText(error,)}`,);
    return ABSENT;
  }
}

/**
 Reads what a sudo process was asked to run, and by whom.

 The words are read from sudo itself: they are what it was started with, and no program of the same person can
 change them afterwards.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the sudo process

 @returns the request; absent when sudo has ended

 @example
 ```ts
 const request = await readSudoRequest({ procFolder: '/proc', process: 4321, },);
 ```
 */
export async function readSudoRequest({
  procFolder,
  process,
}: {
  readonly procFolder: string;
  readonly process: number;
},): Promise<Found<SudoRequest>> {
  /**
   The words sudo was started with, each ended by a zero character.
   */
  const commandLine = await processFile({
    procFolder,
    process,
    file: 'cmdline',
  },);
  if ((!commandLine.found) || (commandLine.value === ''))
    return ABSENT;
  /**
   The words themselves. The last piece follows the last zero character, and the first is the name sudo was started
   under.
   */
  const { value: text, } = commandLine;
  /**
   What sudo was asked to run.
   */
  const words = text
    .split('\0',)
    .slice(
    1,
    -1,
    );
  /**
   Process that started sudo.
   */
  const starter = await parentOf({
    procFolder,
    process,
  },);
  if (!starter.found)
    return found({ words, },);
  /**
   Who asks, and from where.
   */
  const [
    program,
    folder,
  ] = await Promise.all([
    askingProgram({
      procFolder,
      first: starter.value,
    },),
    folderOf({
      procFolder,
      process: starter.value,
    },),
  ],);
  return found({
    words,
    ...(program.found ? { program: program.value, } : {}),
    ...(folder.found ? { folder: folder.value, } : {}),
  },);
}
