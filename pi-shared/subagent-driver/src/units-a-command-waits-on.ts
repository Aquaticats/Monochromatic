/**
 The units a command of a run waits on: the unit names its `systemd-run` processes asked the manager for, and whether each unit
 still has a process of its own in the process folder.

 A command that waits with `systemd-run --user --unit=<name> --wait` has no bytes written by its own tree while the unit works: its
 work runs in a cgroup the manager made, off the tree of the shell the agent called. Reading the unit's own processes is what tells
 that waiting command from one that has gone quiet for good.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { errorCodeOf, } from './error-code-of.ts';
import { unitNameIn, } from './own-work-of-a-run.ts';
import type { ProcessOfACommand, } from './processes-of-a-command.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';

//region Constants

/**
 The name of the tool program a command waits with when it asks the manager for a unit of its own.
 */
const SYSTEMD_RUN = 'systemd-run';

/**
 The word that names a unit when it stands as an option of its own, before the unit's name.
 */
const UNIT_OPTION = '--unit';

/**
 The prefix that names a unit on the same word as the option.
 */
const UNIT_OPTION_PREFIX = '--unit=';

/**
 The answer for a process folder that is not there, as a symbol so no entry list can be mistaken for it.
 */
const NO_PROCESS_FOLDER_ENTRIES: unique symbol = Symbol('the process folder was not there to list',);

//endregion Constants

//region Units a command waits on

/**
 Reads the unit names the tree's `systemd-run` processes name with `--unit`, which are the units a command may be waiting on.

 @param processes - the processes of one command's tree

 @returns the unit names the tree's own `systemd-run` processes asked for, without repeats

 @example
 ```ts
 const units = unitsACommandWaitsOn({ processes, });
 ```
 */
export function unitsACommandWaitsOn({ processes, }: {
  readonly processes: readonly ProcessOfACommand[];
},): readonly string[] {
  /**
   Every unit name found so far.
   */
  const units = new Set<string>();
  for (const process of processes) {
    /**
     The program the process runs, as the last component of the first word of its command line.
     */
    const program = (process.argv[0] ?? '').split('/')
      .at(-1,)
      ?? '';
    if (program !== SYSTEMD_RUN) {
      continue;
    }
    /**
     The words the process was started with.
     */
    const words = process.argv;
    for (let at = 0; at < words.length; at += 1) {
      /**
       The word at this place of the command line.
       */
      const word = words[at];
      if ((word === undefined) || (word === '')) {
        continue;
      }
      if (word.startsWith(UNIT_OPTION_PREFIX,)) {
        /**
         The unit named on the same word as the option.
         */
        const unit = word.slice(UNIT_OPTION_PREFIX.length,);
        if (unit !== '') {
          units.add(unit,);
        }
        continue;
      }
      /**
       The word after `--unit`, when the unit stands apart.
       */
      const named = words[at + 1];
      if (
        (word === UNIT_OPTION)
          && (named !== undefined)
          && (named !== '')
      ) {
        units.add(named,);
      }
    }
  }
  return [...units,];
}

/**
 Reads which entries the process folder holds, or the symbol saying it is not there.

 @param processFolder - folder holding one entry per process

 @returns the entry names, or {@link NO_PROCESS_FOLDER_ENTRIES}

 @throws the error the operating system gave, other than the folder not being there
 */
async function entriesOfProcessFolder(processFolder: string,): Promise<readonly string[] | typeof NO_PROCESS_FOLDER_ENTRIES> {
  try {
    return await readdir(processFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return NO_PROCESS_FOLDER_ENTRIES;
    }
    throw error;
  }
}

/**
 Says whether a text is a run of decimal digits, which is what a process folder names its entries by.

 @param text - the entry name

 @returns whether it names a process entry

 @example
 ```ts
 const isAProcess = isDecimalDigits('486667',);
 ```
 */
function isDecimalDigits(text: string,): boolean {
  if (text === '') {
    return false;
  }
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Says whether a unit a command waits on still has a process of its own in the process folder.

 @param processFolder - folder holding one entry per process

 @param unit - the unit's name, as the waiting command spelled it

 @param reads - how one record is read, which a test replaces

 @returns whether any process's control group names that unit's service or scope

 @throws the error the operating system gave, other than the process folder not being there

 @example
 ```ts
 const runs = await aUnitHasAProcess({ processFolder: '/proc', unit: 'agent-build-7', reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function aUnitHasAProcess({
  processFolder,
  unit,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly unit: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<boolean> {
  /**
   What the process folder holds.
   */
  const entries = await entriesOfProcessFolder(processFolder,);
  if ((typeof entries) === 'symbol') {
    return false;
  }
  /**
   The unit names this unit can have in a cgroup's own name.
   */
  const names = new Set<string>([
    unit,
    `${unit}.service`,
    `${unit}.scope`,
  ],);
  /**
   The entries naming processes.
   */
  const processEntries = entries.filter(function isAProcessEntry(entry,) {
    return isDecimalDigits(entry,);
  },);
  /**
   Every process's cgroup unit, read together.
   */
  const units = await Promise.all(processEntries.map(async function unitOf(entry,) {
    /**
     The control group the process is in.
     */
    const cgroup = await cgroupOf({
      processFolder,
      entry,
      reads,
    },);
    return unitNameIn({ cgroup, },);
  },));
  return units.some(function isThisUnit(name,) {
    return names.has(name,);
  },);
}

//endregion Units a command waits on
