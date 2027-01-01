/**
 Finds the shell a person types in, so printed commands are quoted for that shell.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { ShellName, } from './shell-quote.ts';

/**
 Module logger for the walk over the process tree.
 */
const l = tagged({ tag: 'shell-of-the-person', },);

/**
 Shell used when no shell of the person can be found: the POSIX spelling works in bash and zsh.
 */
export const FALLBACK_SHELL: ShellName = 'bash';

/**
 Most parent processes looked at before the walk stops.
 No interactive shell is this far above the program it started.
 */
const LONGEST_ANCESTOR_WALK = 64;

/**
 Suffix of a Windows program name, which some shells also carry there.
 */
const WINDOWS_PROGRAM_SUFFIX = '.exe';

/**
 Length of {@link WINDOWS_PROGRAM_SUFFIX}, taken once so no count stands in the code.
 */
const WINDOWS_PROGRAM_SUFFIX_LENGTH = WINDOWS_PROGRAM_SUFFIX.length;

/**
 Result of asking whether a program is one of the four shells: its shell, or this value when it is not.
 */
export const NOT_ONE_OF_THE_SHELLS: unique symbol = Symbol('program is neither bash, fish, pwsh nor zsh',);

/**
 Result of reading a proc stat line that names no parent.
 */
const NO_PARENT_PROCESS: unique symbol = Symbol('the proc stat line names no parent process',);

/**
 Result of reading a process name that is gone or unreadable.
 */
const NO_PROCESS_NAME: unique symbol = Symbol('the process name could not be read',);

/**
 Names the shell of one program, or says the program is not one of the four shells.

 @param name - Program name or path, as a command line or a process name spells it.

 @returns The shell, or {@link NOT_ONE_OF_THE_SHELLS}.

 @example
 ```ts
 shellNameOfProgram({ name: '/usr/bin/fish' }); // 'fish'
 ```
 */
export function shellNameOfProgram({ name, }: { readonly name: string; },): ShellName | typeof NOT_ONE_OF_THE_SHELLS {
  /**
   Position of the last path separator of either kind, absent when the name carries none.
   */
  const lastSeparator = Math.max(
    name.lastIndexOf('/',),
    name.lastIndexOf('\\',),
  );
  /**
   Lower-cased file name of the program, so `/usr/bin/zsh` and `zsh.exe` both answer.
   */
  const lowerCased = (lastSeparator === (-1) ? name : name.slice(lastSeparator + 1,))
    .toLowerCase();
  /**
   File name without the Windows `.exe` suffix.
   */
  const file = lowerCased.endsWith(WINDOWS_PROGRAM_SUFFIX,)
    ? lowerCased.slice(
      0,
      -WINDOWS_PROGRAM_SUFFIX_LENGTH,
    )
    : lowerCased;
  if (file === 'bash')
    return 'bash';
  if (file === 'fish')
    return 'fish';
  if (file === 'pwsh')
    return 'pwsh';
  if (file === 'zsh')
    return 'zsh';
  return NOT_ONE_OF_THE_SHELLS;
}

/**
 Picks the shell of the person from the names of the processes that started this one,
 then from the person's `SHELL` variable, then the fallback.

 @param ancestorNames - Names of the ancestor processes, nearest first.

 @param shellVariable - Value of the person's `SHELL` variable, absent when it is unset.

 @returns The shell of the person.

 @example
 ```ts
 shellNameOfPerson({ ancestorNames: ['sudo', 'fish'], shellVariable: '/bin/bash' }); // 'fish'
 ```
 */
export function shellNameOfPerson(
  {
    ancestorNames,
    shellVariable,
  }: {
    readonly ancestorNames: readonly string[];
    readonly shellVariable?: string;
  },
): ShellName {
  for (const name of ancestorNames) {
    /**
     Shell this ancestor process runs.
     */
    const shell = shellNameOfProgram({ name, },);
    if ((typeof shell) !== 'symbol')
      return shell;
  }
  if ((shellVariable !== undefined) && (shellVariable !== '')) {
    /**
     Shell the person's `SHELL` variable names.
     */
    const fromVariable = shellNameOfProgram({ name: shellVariable, },);
    if ((typeof fromVariable) !== 'symbol')
      return fromVariable;
  }
  return FALLBACK_SHELL;
}

/**
 Reads the parent process number from a proc stat line.

 @param stat - Text of `/proc/<pid>/stat`.

 @returns The parent process number, or {@link NO_PARENT_PROCESS}.

 @example
 ```ts
 parentProcessOfStat({ stat: '1 (init) S 0 1 1 0 -1' });
 ```
 */
function parentProcessOfStat({ stat, }: { readonly stat: string; },): number | typeof NO_PARENT_PROCESS {
  /**
   End of the parenthesized command field, which may hold spaces or parentheses itself.
   */
  const commandEnd = stat.lastIndexOf(')',);
  if (commandEnd === (-1))
    return NO_PARENT_PROCESS;
  /**
   Fields after the command: state first, then parent process number.
   */
  const fields = stat.slice(commandEnd + 1,)
    .trim()
    .split(' ',);
  /**
   Parent process number.
   */
  const parent = Number(fields.at(1,) ?? '',);
  if (!Number.isSafeInteger(parent,))
    return NO_PARENT_PROCESS;
  if (parent <= 0)
    return NO_PARENT_PROCESS;
  return parent;
}

/**
 Reads the name of a process from `/proc/<pid>/comm`, or says it could not be read.

 @param pid - Process number.

 @returns Its process name, trimmed, or {@link NO_PROCESS_NAME}.

 @example
 ```ts
 await processNameOf({ pid: 1 });
 ```
 */
async function processNameOf({ pid, }: { readonly pid: number; },): Promise<string | typeof NO_PROCESS_NAME> {
  try {
    /**
     Contents of the process name file.
     */
    const comm = await readFile(
      `/proc/${String(pid,)}/comm`,
      'utf8',
    );
    return comm.trim();
  }
  catch (error) {
    l.debug(`process name of ${String(pid,)} could not be read: ${String(error,)}`,);
    return NO_PROCESS_NAME;
  }
}

/**
 Reads the names of the processes that started this one, nearest first.

 @returns The ancestor process names, in order.

 @example
 ```ts
 await ancestorProcessNames();
 ```
 */
export async function ancestorProcessNames(): Promise<readonly string[]> {
  /**
   Names collected so far.
   */
  const names: string[] = [];
  for (let child = process.pid, step = 0; step < LONGEST_ANCESTOR_WALK; step += 1) {
    /**
     Stat text of the child process.
     */
    let stat = '';
    try {
      // The ancestor chain is read one parent at a time: each parent's number comes from the process before it.
      // oxlint-disable-next-line no-await-in-loop -- Each parent number comes from the process before it.
      stat = await readFile(
        `/proc/${String(child,)}/stat`,
        'utf8',
      );
    }
    catch (error) {
      l.debug(`process stat of ${String(child,)} could not be read: ${String(error,)}`,);
      return names;
    }
    /**
     Number of its parent.
     */
    const parent = parentProcessOfStat({ stat, },);
    if ((typeof parent) === 'symbol')
      return names;
    if (parent === child)
      return names;
    /**
     Name of the parent process, trimmed, or the sentinel when it vanished.
     */
    // The ancestor chain is read one parent at a time: the next process number is the one just read.
    // oxlint-disable-next-line no-await-in-loop -- Each name belongs to the process number the previous read gave.
    const name = await processNameOf({ pid: parent, },);
    if ((typeof name) === 'symbol')
      return names;
    names.push(name,);
    child = parent;
  }
  return names;
}

/**
 Finds the shell the person who started this process types in.

 @returns The shell of the person, falling back to bash's POSIX spelling when none can be found.

 @example
 ```ts
 await shellOfPerson();
 ```
 */
export async function shellOfPerson(): Promise<ShellName> {
  /**
   Names of the processes that started this one.
   */
  const ancestorNames = await ancestorProcessNames();
  /**
   The person's login shell path, absent when the variable is unset.
   */
  const shellVariable = process.env
    .SHELL;
  if (shellVariable === undefined)
    return shellNameOfPerson({ ancestorNames, },);
  return shellNameOfPerson({
    ancestorNames,
    shellVariable,
  },);
}
