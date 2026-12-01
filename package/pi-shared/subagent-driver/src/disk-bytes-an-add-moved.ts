/**
 The bytes an add moved on the disk, read from its process tree the way the wrapper reads a process it watches.

 The owner's answer of 2026-11-29 makes the wrapper's own rule the add's, and the wrapper counts a child's work in `/proc`, because
 a child whose output goes to a pipe prints nothing while it moves (`package/git-policy/cli/src/native/push/child_watch.rs`,
 "The signs of work are those the push reads"). One step of an add needs that reading and no line can give it:
 the copy of the checkout's ignored files runs inside the wrapper and prints only its standing notice, and on 2026-11-27 an add
 spent 801 to 891 seconds inside that copy while it moved bytes
 (`~/temp/agent/pi-runs/issue-6534-trash-removal-control-holds-threaded-start-failure.log`, quoted in the package's README). A bound
 that read only the lines would end that add at its window, which is the failure the answer exists to prevent.

 Which byte count is taken is the one decision here. The wrapper sums `rchar` and `wchar`, and it learned not to: `git-lfs` wrote
 fourteen bytes of its upload meter to its standard error about every ten seconds while it waited, "and each of those lines reset
 the window, so an upload that stayed on one connection was not ended in more than 260 seconds" (the same file). An add's own
 notices are that same account of waiting, written from inside the process whose bytes would be counted, so what is counted here is
 what the add moved on the disk: `read_bytes` plus `write_bytes` of `/proc/<pid>/io`, which a line written to a terminal or a pipe
 never moves, and which a copy of files always does.

 Processor time is left out for the same reason: the wrapper found that a helper charged one tick every three seconds while it
 polled a silent server "never reaches its connected window", so a process's own ticks are its report of waiting and not work. A
 task able to run or waiting for the disk, the wrapper's third sign ("state `R` or `D` in `/proc/<pid>/task/<tid>/stat`" of
 `push_progress.rs`), is left out because the second deciding sentence of the answer must stay true: a stuck add is noticed after the
 window, and a process wedged in the kernel is in neither bytes nor lines.

 No environment is read (`/proc/<pid>/environ` is never opened), and every read is one a process's own folder keeps.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';

//region Constants

/**
 Where this machine keeps one folder per process.
 */
const PROCESS_FOLDER = '/proc';

/**
 The name of the record that says what a process read and wrote.
 */
const IO_RECORD = 'io';

/**
 The name of the record that says which process a number is.
 */
const STAT_RECORD = 'stat';

/**
 The name of the record that lists the processes a process started.
 */
const CHILDREN_RECORD = 'children';

/**
 The folder, inside a process's own folder, that holds one entry per task.
 */
const TASK_FOLDER = 'task';

/**
 The failures that mean a process's record is not there to read: it ended while the tree was read, this account may not read it,
 or its entry is not a folder. A tree is read over several records, so a process may end between any two of them, and every such
 answer is "nothing read here" rather than a failure of the add.
 */
const RECORD_GONE_CODES: ReadonlySet<string> = new Set<string>([
  ...PROCESS_ENDED_CODES,
  'ENOTDIR',
  'EACCES',
  'EPERM',
]);

/**
 How many processes one look at a tree reads at most, which bounds a record that names a process as its own child: a copy's tree
 is the wrapper, its Git and the processes Git starts, and this number is far above any of them.
 */
const MOST_PROCESSES_IN_ONE_TREE = 4_096;

/**
 Where the tick a process started at sits among the fields of a `/proc/<pid>/stat` line that follow the program's name: `starttime`
 is field 22 of the line, which `proc(5)` numbers from the process number and the name, so it is the twentieth field after the name.
 */
const START_TICK_FIELD_AFTER_THE_NAME = 19;

/**
 A record this account may not read, as a symbol so no record's text can be mistaken for it.
 */
export const NO_RECORD: unique symbol = Symbol('a process record under /proc that this account may not read',);

/**
 A figure a record does not hold, as a symbol so no figure can be mistaken for it.
 */
export const NO_FIGURE: unique symbol = Symbol('the record holds no such figure',);

/**
 A process whose records could not be read whole, as a symbol so no process can be mistaken for it.
 */
export const NO_PROCESS: unique symbol = Symbol('this process cannot be read whole here',);

//endregion Constants

//region One process of a tree

/**
 What one process of an add's tree has moved on the disk, and which process it is.
 */
export type ProcessOfAnAddsTree = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The tick the kernel started it at, which tells it from a later process the kernel gave its number.
   */
  readonly started: number;

  /**
   `read_bytes` plus `write_bytes` of its `/proc/<pid>/io`: the bytes it caused to come from the block layer and go to it.
   */
  readonly bytes: number;
};

/**
 Reads one record of a process folder, answering nothing rather than throwing when the record is not there.

 @param path - the record's path

 @returns the record's text, or nothing when this account may read none

 @example
 ```ts
 const io = await recordOrNothing('/proc/486667/io');
 ```
 */
async function recordOrNothing(path: string,): Promise<string | typeof NO_RECORD> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    /**
     Why the record could not be read.
     */
    const code = errorCodeOf(error,);
    if (RECORD_GONE_CODES.has(code,)) {
      return NO_RECORD;
    }
    throw error;
  }
}

/**
 Reads the fields of a `/proc/<pid>/stat` line that follow the program's name.

 The name sits in parentheses and may hold spaces and parentheses of its own, so the fields are read after the last closing one.

 @param stat - the line

 @returns those fields, or nothing when the line holds no name

 @example
 ```ts
 const fields = fieldsOfAStatLine({ stat: '486667 (node) S 486601 ...', });
 ```
 */
function fieldsOfAStatLine({ stat, }: { readonly stat: string },): readonly string[] | typeof NO_FIGURE {
  /**
   Where the program's name ends.
   */
  const afterName = stat.lastIndexOf(')',);
  if (afterName === (-1)) {
    return NO_FIGURE;
  }
  return stat.slice(afterName + 1,)
    .trim()
    .split(' ',);
}

/**
 Reads one counted field of a `/proc/<pid>/io` record.

 @param io - the record

 @param field - the field's name, which the kernel writes before a colon and a space

 @returns what that field counted, or nothing when the record holds no such field

 @example
 ```ts
 const written = countedInIo({ io, field: 'write_bytes', });
 ```
 */
function countedInIo({
  io,
  field,
}: {
  readonly io: string;
  readonly field: string;
},): number | typeof NO_FIGURE {
  for (const line of io.split('\n',)) {
    if (line.startsWith(`${field}: `,)) {
      /**
       The figure after the field's name.
       */
      const counted = Number(line.slice(field.length + ': '.length,),);
      return Number.isSafeInteger(counted,) ? counted : NO_FIGURE;
    }
  }
  return NO_FIGURE;
}

/**
 Reads one process of an add's tree: what it has moved on the disk, and which process it is.

 @param pid - the process to read

 @param processFolder - folder holding one entry per process, `/proc` here

 @returns what it moved, or nothing when it ended while its records were read

 @example
 ```ts
 const process = await oneProcessOfATree({ pid: 486667, });
 ```
 */
async function oneProcessOfATree({
  pid,
  processFolder,
}: {
  readonly pid: number;
  readonly processFolder: string;
},): Promise<ProcessOfAnAddsTree | typeof NO_PROCESS> {
  /**
   The record of what the process read and wrote.
   */
  const io = await recordOrNothing(join(
    processFolder,
    String(pid,),
    IO_RECORD,
  ),);
  /**
   The record that says which process this is.
   */
  const stat = await recordOrNothing(join(
    processFolder,
    String(pid,),
    STAT_RECORD,
  ),);
  if (((typeof io) === 'symbol') || ((typeof stat) === 'symbol')) {
    return NO_PROCESS;
  }
  /**
   The fields after the program's name, whose twenty-second is the tick the process started at.
   */
  const fields = fieldsOfAStatLine({ stat, },);
  /**
   The tick the process started at, when the line can be read.
   */
  const started = ((typeof fields) === 'symbol') ? NO_FIGURE : (fields[START_TICK_FIELD_AFTER_THE_NAME] ?? NO_FIGURE);
  /**
   What the process caused to come from the block layer.
   */
  const readBytes = countedInIo({
    io,
    field: 'read_bytes',
  },);
  /**
   What it caused to go to the block layer.
   */
  const writeBytes = countedInIo({
    io,
    field: 'write_bytes',
  },);
  // A kernel without task I/O accounting keeps no byte counts, and the wrapper then reads no bytes at all rather than reading
  // every process as still. Nothing is answered here for a process whose records cannot be read whole.
  /**
   Whether every figure the process needs could be read.
   */
  const readWhole = ((typeof readBytes) !== 'symbol')
    && ((typeof writeBytes) !== 'symbol')
    && ((typeof started) === 'string');
  if (!readWhole) {
    return NO_PROCESS;
  }
  return {
    pid,
    started: Number(started,),
    bytes: readBytes + writeBytes,
  };
}

//endregion One process of a tree

//region The tree one command started

/**
 The processes one look at an add's tree found, each the one the kernel has now for that number.

 @param rootPid - the process the tree is read from, which the caller started

 @param processFolder - folder holding one entry per process, `/proc` here

 @returns every process of the tree that could be read, the root included

 @example
 ```ts
 const tree = await lookAtTheTreeOfAnAdd({ rootPid: 486667, });
 ```
 */
export async function lookAtTheTreeOfAnAdd({
  rootPid,
  processFolder = PROCESS_FOLDER,
}: {
  readonly rootPid: number;
  readonly processFolder?: string;
},): Promise<readonly ProcessOfAnAddsTree[]> {
  /**
   The processes still to read, which starts with the one the caller started.
   */
  const pending: number[] = [rootPid,];
  /**
   The processes already taken, so a record that names a process as its own child ends rather than looping.
   */
  const taken = new Set<number>();
  /**
   What the tree has shown so far.
   */
  const found: ProcessOfAnAddsTree[] = [];
  while ((pending.length > 0) && (taken.size < MOST_PROCESSES_IN_ONE_TREE)) {
    /**
     The next process whose records are read.
     */
    const pid = pending.pop();
    if ((pid === undefined) || taken.has(pid,)) {
      continue;
    }
    taken.add(pid,);
    /* oxlint-disable eslint/no-await-in-loop -- one process's own records, then the children its record names, which cannot be
       read before it; see doc/lint/sequential-awaits.md */
    /**
     What this process has moved, or nothing when it ended.
     */
    const process = await oneProcessOfATree({
      pid,
      processFolder,
    },);
    /**
     The processes it started.
     */
    const children = await recordOrNothing(join(
      processFolder,
      String(pid,),
      TASK_FOLDER,
      String(pid,),
      CHILDREN_RECORD,
    ),);
    /* oxlint-enable eslint/no-await-in-loop */
    if ((typeof process) !== 'symbol') {
      found.push(process,);
    }
    if ((typeof children) === 'symbol') {
      continue;
    }
    for (const child of children.split(' ',)) {
      /**
       The child's number, as the kernel wrote it.
       */
      const number = Number(child,);
      if (Number.isSafeInteger(number,) && (number > 0)
        && (!taken.has(number,))) {
        pending.push(number,);
      }
    }
  }
  return found;
}

//endregion The tree one command started

//region What the tree has moved since the look before

/**
 One process as the look before this one saw it: which process it was, and what it had moved.
 */
type SeenProcess = {
  /**
   The tick it started at, so a number the kernel reused is another process.
   */
  readonly started: number;

  /**
   What it had moved when it was last seen.
   */
  readonly bytes: number;
};

/**
 What the looks at an add's tree have seen so far, kept so a byte is counted once and never counted twice.

 A process that ends takes its counters with it, so each process is remembered by its number and the tick it started at, and only
 what it moved since it was last seen is counted, which is how the wrapper's `Meter` counts a tree.
 */
export type TreeOfAnAdd = {
  /**
   What each process of the tree had moved when it was last seen, by its number.
   */
  readonly seen: ReadonlyMap<number, SeenProcess>;
};

/**
 A tree before anything has been seen of it.

 @returns the empty tree

 @example
 ```ts
 const tree = aTreeNoLookHasSeen();
 ```
 */
export function aTreeNoLookHasSeen(): TreeOfAnAdd {
  return { seen: new Map<number, SeenProcess>(), };
}

/**
 Takes one look at an add's tree and says whether it moved anything since the look before.

 @param tree - what the looks before this one saw

 @param processes - what this look found

 @returns whether the tree moved bytes, and what the looks have seen of it now

 @example
 ```ts
 const look = movedSinceTheLookBefore({ tree, processes });
 ```
 */
export function movedSinceTheLookBefore({
  tree,
  processes,
}: {
  readonly tree: TreeOfAnAdd;
  readonly processes: readonly ProcessOfAnAddsTree[];
},): {
  readonly moved: boolean;

  /**
   What the looks have seen after this one.
   */
  readonly tree: TreeOfAnAdd;
} {
  /**
   Whether any process of this look moved a byte since it was last seen.
   */
  const moved = processes.some(function isMoved(process,): boolean {
    /**
     What the look before had of this process, which is nothing for a process that is new or that the kernel started again at
     the same number.
     */
    const before = tree.seen
      .get(process.pid,);
    /**
     Whether that entry is about this process rather than an earlier one the kernel gave the number to.
     */
    const theSameProcess = (before !== undefined) && (before.started === process.started);
    // A process first seen counts everything it has moved, as the wrapper counts a new member of a tree: its work is work, and
    // a tree read late would otherwise look still.
    return (!theSameProcess) || (process.bytes > before.bytes);
  },);
  /**
   What this look has seen, which replaces the look before it: a process that is gone is not counted again by its number.
   */
  const seen = new Map<number, SeenProcess>(processes.map(function entryOf(process,): readonly [
    number,
    SeenProcess
  ] {
    return [
      process.pid,
      {
        started: process.started,
        bytes: process.bytes,
      },
    ];
  },),);
  return {
    moved,
    tree: { seen, },
  };
}

//endregion What the tree has moved since the look before
