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
 A shell that can have started sudo, whose quoting the notice follows.
 */
export type Shell = 'bash' | 'dash' | 'fish' | 'powershell' | 'pwsh' | 'sh' | 'zsh';

/**
 Names of the shells in {@link Shell}, as `/proc/<pid>/comm` writes them.
 */
const SHELL_NAMES: ReadonlySet<string> = new Set<Shell>([
  'bash',
  'dash',
  'fish',
  'powershell',
  'pwsh',
  'sh',
  'zsh',
],);

/**
 Programs that only start others besides shells, so naming one says nothing about who asks.
 */
const OTHER_STARTERS: ReadonlySet<string> = new Set([
  'env',
  'nohup',
  'setsid',
  'sudo',
  'timeout',
  'xargs',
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

  /**
   Shell that started sudo, whose quoting the notice follows; none when no shell stood in the chain.
   */
  readonly shell?: Shell;
};

/**
 Who asks, and the shell that started sudo when one stood in the chain.
 */
type Asker = {
  /**
   Program behind the shells and other starters.
   */
  readonly program: Found<string>;

  /**
   Shell that started sudo; none when no shell stood in the chain.
   */
  readonly shell?: Shell;
};

/**
 Says whether a process name is a shell whose quoting the notice follows.

 @param name - name from `/proc/<pid>/comm`

 @returns whether it is one of the shells in {@link Shell}
 */
function isShell(name: string,): name is Shell {
  return SHELL_NAMES.has(name,);
}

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

 @returns its name, or the name of the first starter when there is nothing else; and the shell that started sudo
 */
async function askingProgram({
  procFolder,
  first,
}: {
  readonly procFolder: string;
  readonly first: number;
},): Promise<Asker> {
  /**
   Where the walk stands, how far it came, the name it began at and the nearest shell it passed.
   */
  const walk: {
    process: Found<number>;
    steps: number;
    nearest: Found<string>;
    shell: Found<Shell>;
  } = {
    process: found(first,),
    steps: 0,
    nearest: ABSENT,
    shell: ABSENT,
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
    /**
     Whether a shell was already found in the chain before this process.
     */
    const {
      found: shellAlreadyFound,
    } = walk.shell;
    if (isShell(name,)) {
      if (!shellAlreadyFound) {
        walk.shell = found(
          name,
        );
      }
    }
    else if (!OTHER_STARTERS.has(name,)) {
      /**
       The shell found so far, if any.
       */
      const shell: Found<Shell> = walk.shell;
      return {
        program: found(name,),
        ...(shell.found ? { shell: shell.value, } : {}),
      };
    }
    if (walk.steps === 0)
      walk.nearest = found(name,);
    walk.steps += 1;
    // oxlint-disable-next-line no-await-in-loop -- each process is found through the one before it
    walk.process = await parentOf({
      procFolder,
      process,
    },);
  }
  /**
   The shell found so far, if any.
   */
  const shell: Found<Shell> = walk.shell;
  return {
    program: walk.nearest,
    ...(shell.found ? { shell: shell.value, } : {}),
  };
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
   Who asks, which shell started sudo, and from where.
   */
  const [
    asking,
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
  /**
   The program behind the shells, and the shell that started sudo when one stood in the chain.
   */
  const {
    program,
    shell,
  } = asking;
  return found({
    words,
    ...(program.found ? { program: program.value, } : {}),
    ...(shell === undefined ? {} : { shell, }),
    ...(folder.found ? { folder: folder.value, } : {}),
  },);
}
