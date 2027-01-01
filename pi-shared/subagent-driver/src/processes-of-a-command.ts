/**
 The processes one shell command of a run has, read from the process folder the way the rest of the driver reads a process's tree:
 its own record, what it wrote, its command line, the control group it is in, and the children the kernel lists for it.

 A shell Pi's bash tool starts is detached, so the process whose group is its own and which is a direct child of Pi is the command
 the agent called; everything the shell started is below it, or shares that group while it waits. Reading the tree this way keeps
 every file read bounded to the command's own processes, except when a command waits on a unit of its own, whose processes are in a
 control group the manager started and are found by their cgroup unit name.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { unitNameIn, } from './own-work-of-a-run.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';

//region Constants

/**
 Where the kernel puts the parent's process number on a `/proc/<pid>/stat` line, among the fields after the program's name: state
 is first, and the parent follows it.
 */
const PARENT_FIELD = 1;

/**
 Where the kernel puts the process group on that line, after the parent.
 */
const PGROUP_FIELD = 2;

/**
 Where the kernel puts the process's start on its boot clock on that line, which is the twentieth counted field.
 */
const STARTTIME_FIELD = 19;

/**
 The failures that mean a process has no record this account can read, or that a folder has no children record: a process that
 ended, a folder this account may not read, or an entry that is not a folder.
 */
const UNREADABLE_RECORD_CODES: ReadonlySet<string> = new Set<string>([
  'EACCES',
  'EPERM',
  'ENOTDIR',
],);

/**
 The answer for a process whose written counter could not be read, as a symbol so no count can be mistaken for it.
 */
export const NO_WCHAR: unique symbol = Symbol('the io record held no counter this code can use',);

/**
 The answer for one record a process folder gave nothing readable for, as a symbol so no text can be mistaken for it.
 */
export const NOTHING_READ_FROM_THAT_RECORD: unique symbol = Symbol('that record gave no text this account may use',);

/**
 The answer for a stat line that ended before the fields after the program's name, as a symbol so no fields can be mistaken for
 it.
 */
export const NO_FIELDS_IN_THAT_STAT_LINE: unique symbol = Symbol('the kernel line for a process ended before its counted fields began',);

/**
 The answer for a process whose folder holds no record this account may read, as a symbol so no process can be mistaken for it.
 */
export const NO_PROCESS_IN_THAT_FOLDER: unique symbol = Symbol('the process folder held no readable record for that number',);

//endregion Constants

//region Types

/**
 One process of a command, as the process folder describes it.
 */
export type ProcessOfACommand = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The process number of the process that started it.
   */
  readonly parentPid: number;

  /**
   The process group it is in.
   */
  readonly pgroup: number;

  /**
   When it started on the machine's boot clock, in ticks.
   */
  readonly startedTicks: number;

  /**
   How many bytes the process wrote, as `/proc/<pid>/io` counts them, or {@link NO_WCHAR} when that record could not be read.
   */
  readonly wchar: number | typeof NO_WCHAR;

  /**
   Its command line's words, as the kernel separated them with null bytes.
   */
  readonly argv: readonly string[];

  /**
   Its command line's words joined by spaces, for matching against the command an agent called.
   */
  readonly commandLine: string;

  /**
   The unit or scope of its control group, or empty text when that record could not be read.
   */
  readonly cgroupUnit: string;
};

//endregion Types

//region Reading one process

/**
 Reads one record of a process's folder, or the symbol saying it gave nothing this account may use.

 @param path - the record's own path

 @param reads - how one record is read, which a test replaces

 @returns the record's text, or {@link NOTHING_READ_FROM_THAT_RECORD}

 @throws the error the operating system gave, other than a process that ended or a record this account may not read
 */
async function textAt({
  path,
  reads,
}: {
  readonly path: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string | typeof NOTHING_READ_FROM_THAT_RECORD> {
  try {
    return await reads.text(path,);
  }
  catch (error) {
    /**
     The code the operating system gave the read.
     */
    const code = errorCodeOf(error,);
    if ((PROCESS_ENDED_CODES.has(code,)) || (UNREADABLE_RECORD_CODES.has(code,))) {
      return NOTHING_READ_FROM_THAT_RECORD;
    }
    throw error;
  }
}

/**
 Reads the fields a `/proc/<pid>/stat` line holds after the program's name.

 @param stat - the process's `stat` record

 @returns the fields after the name, or {@link NO_FIELDS_IN_THAT_STAT_LINE} when the record holds none

 @example
 ```ts
 const fields = fieldsAfterNameOf({ stat: '12 (bash) S 10 12 12 0 -1', });
 ```
 */
function fieldsAfterNameOf({ stat, }: { readonly stat: string },): readonly string[] | typeof NO_FIELDS_IN_THAT_STAT_LINE {
  /**
   Where the program's name in parentheses ends.
   */
  const close = stat.lastIndexOf(')',);
  if (close === (-1)) {
    return NO_FIELDS_IN_THAT_STAT_LINE;
  }
  return stat.slice(close + 1,)
    .trim()
    .split(' ',)
    .filter(function isAField(field,) {
      return field !== '';
    },);
}

/**
 Reads the byte count a process's `io` record gives as `wchar`.

 @param io - the process's `io` record

 @returns the count, or {@link NO_WCHAR} when the record names none

 @example
 ```ts
 const count = wcharOfIo({ io: 'rchar: 1\nwchar: 42\n' });
 ```
 */
function wcharOfIo({ io, }: { readonly io: string },): number | typeof NO_WCHAR {
  /**
   The line that carries the count.
   */
  const wcharLine = io.split('\n',)
    .find(function isTheWcharLine(candidate,) {
      return candidate.trim()
        .startsWith('wchar:',);
    },);
  if (wcharLine === undefined) {
    return NO_WCHAR;
  }
  /**
   The number after the colon.
   */
  const count = Number(wcharLine.trim()
    .slice('wchar:'.length,)
    .trim(),);
  return (Number.isFinite(count,) && (count >= 0)) ? count : NO_WCHAR;
}

/**
 Splits a process's command line into its words.

 @param cmdline - the process's `cmdline` record

 @returns its words, without the empty words the kernel's trailing nulls leave

 @example
 ```ts
 const words = argvOf({ cmdline: 'bash\0-c\0sleep 30\0' });
 ```
 */
function argvOf({ cmdline, }: { readonly cmdline: string },): readonly string[] {
  return cmdline.split('\0',)
    .filter(function isAWord(word,) {
      return word !== '';
    },);
}

/**
 Reads one process out of the process folder.

 @param processFolder - folder holding one entry per process

 @param pid - process number to read

 @param reads - how one record is read, which a test replaces

 @returns the process, or {@link NO_PROCESS_IN_THAT_FOLDER} when it ended or its record is gone

 @example
 ```ts
 const process = await processOf({ processFolder: '/proc', pid: 486667, reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function processOf({
  processFolder,
  pid,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly pid: number;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<ProcessOfACommand | typeof NO_PROCESS_IN_THAT_FOLDER> {
  /**
   The folder of this process inside the process folder.
   */
  const folder = join(
    processFolder,
    String(pid,),
  );
  /**
   The records of this process, read together.
   */
  const [stat, io, cmdline, cgroup,] = await Promise.all([
    textAt({
      path: join(
        folder,
        'stat',
      ),
      reads,
    },),
    textAt({
      path: join(
        folder,
        'io',
      ),
      reads,
    },),
    textAt({
      path: join(
        folder,
        'cmdline',
      ),
      reads,
    },),
    cgroupOf({
      processFolder,
      entry: String(pid,),
      reads,
    },),
  ],);
  if ((typeof stat) === 'symbol') {
    return NO_PROCESS_IN_THAT_FOLDER;
  }
  /**
   The counted fields after the program's name.
   */
  const fields = fieldsAfterNameOf({ stat, },);
  if ((typeof fields) === 'symbol') {
    return NO_PROCESS_IN_THAT_FOLDER;
  }
  /**
   The process number of the process that started it.
   */
  const parentPid = Number(fields[PARENT_FIELD],);
  /**
   Its process group.
   */
  const pgroup = Number(fields[PGROUP_FIELD],);
  /**
   When it started, in ticks of the boot clock.
   */
  const startedTicks = Number(fields[STARTTIME_FIELD],);
  if (
    (!Number.isSafeInteger(parentPid,))
      || (!Number.isSafeInteger(pgroup,))
      || (!Number.isSafeInteger(startedTicks,))
  ) {
    return NO_PROCESS_IN_THAT_FOLDER;
  }
  /**
   Its command line's words.
   */
  const argv = ((typeof cmdline) === 'symbol') ? [] : argvOf({ cmdline, },);
  return {
    pid,
    parentPid,
    pgroup,
    startedTicks,
    wchar: ((typeof io) === 'symbol') ? NO_WCHAR : wcharOfIo({ io, },),
    argv,
    commandLine: argv.join(' ',),
    cgroupUnit: unitNameIn({ cgroup, },),
  };
}

//endregion Reading one process

//region Reading the tree of one command

/**
 Reads the process numbers of the children the kernel lists for one process.

 @param processFolder - folder holding one entry per process

 @param pid - process number whose children are wanted

 @param reads - how one record is read, which a test replaces

 @returns its children's process numbers, empty when it ended or has none

 @throws the error the operating system gave, other than a process that ended

 @example
 ```ts
 const children = await childPidsOf({ processFolder: '/proc', pid: 486667, reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function childPidsOf({
  processFolder,
  pid,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly pid: number;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<readonly number[]> {
  /**
   What the children record holds.
   */
  const text = await textAt({
    path: join(
      processFolder,
      String(pid,),
      'task',
      String(pid,),
      'children',
    ),
    reads,
  },);
  if ((typeof text) === 'symbol') {
    return [];
  }
  return text.trim()
    .split(' ',)
    .map(Number,)
    .filter(function isAProcessNumber(value,) {
      return (Number.isSafeInteger(value,)) && (value > 0);
    },);
}

/**
 Reads every process of one command's tree: the root, the children the kernel lists for it, and their children.

 @param rootPid - process number of the command's shell, or of the program it became

 @param processFolder - folder holding one entry per process

 @param reads - how one record is read, which a test replaces

 @returns the processes of the tree, in the order they were read

 @example
 ```ts
 const processes = await processesOfACommand({ rootPid: 486667, processFolder: '/proc', reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function processesOfACommand({
  rootPid,
  processFolder,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly rootPid: number;
  readonly processFolder: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<readonly ProcessOfACommand[]> {
  /**
   Every process found so far.
   */
  const found: ProcessOfACommand[] = [];
  /**
   The process numbers already read, so a record that names a loop is read once.
   */
  const taken = new Set<number>();
  /**
   The process numbers whose children are still to be read. A work stack, so a deep tree costs no stack frames of its own.
   */
  const pending: number[] = [rootPid,];
  while (pending.length > 0) {
    /**
     The process read next.
     */
    const pid = pending.pop();
    if ((pid === undefined) || taken.has(pid,)) {
      continue;
    }
    taken.add(pid,);
    // One process and then its children: the children record names the next process numbers to read, so these reads cannot be asked
    // at once.
    /**
     The process at this number, when the folder still holds it.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each process is read before its children are known; see doc/lint/sequential-awaits.md
    const current = await processOf({
      processFolder,
      pid,
      reads,
    },);
    if ((typeof current) === 'symbol') {
      continue;
    }
    found.push(current,);
    /**
     The process numbers the kernel lists as this process's children.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the children of one process, read before they join the stack.
    const children = await childPidsOf({
      processFolder,
      pid,
      reads,
    },);
    for (const child of children) {
      if (!taken.has(child,)) {
        pending.push(child,);
      }
    }
  }
  return found;
}

//endregion Reading the tree of one command
