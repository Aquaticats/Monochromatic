/**
 Turns what `strace` wrote about one thread into counts of work on the files under named folders,
 and the programs that thread started.

 @module
 */

import type { KindOfWork, } from '@monochromatic-dev/test-harness-core-expect/ts';
import { resolve, } from 'node:path';
import {
  DEEDS,
  OPENINGS,
  type PathArgument,
  RING_THAT_HIDES_WORK,
  WAITS_THAT_NAME_NO_FILE,
} from './disk-work-of-system-calls.data.ts';
import {
  NOT_A_CALL,
  NO_PATH,
  pathOfDescriptor,
  textOfQuoted,
  type TracedCall,
  tracedCallOfLine,
  UnreadableTraceLineError,
} from './read-one-line-of-strace.ts';

//region Errors

/**
 Thrown when a run cannot be counted, which must never read as a count of nothing.
 */
export class CannotCountDiskWorkError extends Error {
  /**
   Builds the error saying why.

   @param reason - what stood in the way

   @param errorText - what `strace` and the program wrote to standard error
   */
  constructor(
    {
      reason,
      errorText,
    }: {
      readonly reason: string;
      readonly errorText: string;
    },
  ) {
    super(`disk work cannot be counted: ${reason}; standard error: ${JSON.stringify(errorText,)}`,);
    this.name = 'CannotCountDiskWorkError';
  }
}

//endregion Errors

//region Folding the trace

/**
 The counts while they grow.
 */
export type Tally = {
  readonly paths: Map<string, Record<KindOfWork, number>>;
  readonly programs: string[];
};

/**
 What a run is placed against.
 */
type Placing = {
  readonly folders: readonly string[];
  readonly startFolder: string;
};

/**
 Counts one more of a kind on a path, when the path is under a named folder.

 @param tally - counts so far

 @param placing - which paths count

 @param path - path worked on

 @param kind - kind of work

 @param amount - how much of it

 @mutates tally - the path's counts grow

 @example
 ```ts
 count({ tally, placing, path: '/a/b', kind: 'reads', amount: 1, });
 ```
 */
function count(
  {
    tally,
    placing,
    path,
    kind,
    amount,
  }: {
    readonly tally: Tally;
    readonly placing: Placing;
    readonly path: string;
    readonly kind: KindOfWork;
    readonly amount: number;
  },
): void {
  // A wait that names no file is counted whatever the folders are, since it cannot be placed.
  if (path.startsWith('/',) && (!placing.folders
    .some(function holdsIt(folder: string,): boolean {
      return (path === folder) || path.startsWith(`${folder}/`,);
    },)))
    return;
  /**
   Counts of this path, started at nothing when it is new.
   */
  const counts = tally.paths
    .get(path,)
    ?? {
      opens: 0,
      failedOpens: 0,
      stats: 0,
      reads: 0,
      bytesRead: 0,
      listings: 0,
      maps: 0,
      writes: 0,
      syncs: 0,
      changes: 0,
    };
  counts[kind] += amount;
  /**
   Every path's counts.
   */
  const { paths, } = tally;
  paths.set(
    path,
    counts,
  );
}

/**
 The path an argument of a call names.

 @param call - the call

 @param of - where it names the path

 @param startFolder - folder a relative path without a descriptor is placed under

 @returns the path, or {@link NO_PATH} when the argument names none, as a socket or an anonymous mapping

 @throws UnreadableTraceLineError when the argument the path should be in is absent

 @example
 ```ts
 pathOfArgument({ call, of: { descriptor: 0, }, startFolder, });
 ```
 */
function pathOfArgument(
  {
    call,
    of,
    startFolder,
  }: {
    readonly call: TracedCall;
    readonly of: PathArgument;
    readonly startFolder: string;
  },
): string | typeof NO_PATH {
  /**
   Argument that holds the path or the descriptor.
   */
  const argument = call.args[('descriptor' in of) ? of.descriptor : of.path];
  if (argument === undefined) {
    /**
     The call's arguments as they stood on its line.
     */
    const written = call.args
      .join(', ',);
    throw new UnreadableTraceLineError(`${call.name}(${written}) = ${call.result}`,);
  }
  if ('descriptor' in of)
    return pathOfDescriptor(argument,);
  /**
   Path as the program gave it.
   */
  const given = textOfQuoted(argument,);
  if (given === NO_PATH)
    return NO_PATH;
  /**
   Folder the path is read from: the descriptor beside it, else the folder the command started in.
   */
  const folder = (of.folder === undefined) ? NO_PATH : pathOfDescriptor(call.args[of.folder] ?? '',);
  // An empty path beside a descriptor means the descriptor itself.
  return ((given === '') && (folder !== NO_PATH))
    ? folder
    : resolve(
      (folder === NO_PATH) ? startFolder : folder,
      given,
    );
}

/**
 Adds what one call did to the counts.

 @param call - the call

 @param tally - counts so far

 @param placing - which paths count

 @param errorText - standard error, for a refusal

 @throws {@link CannotCountDiskWorkError} for a ring that hides work

 @mutates tally - counts and programs grow

 @example
 ```ts
 addCall({ call, tally, placing, errorText, });
 ```
 */
function addCall(
  {
    call,
    tally,
    placing,
    errorText,
  }: {
    readonly call: TracedCall;
    readonly tally: Tally;
    readonly placing: Placing;
    readonly errorText: string;
  },
): void {
  /**
   Number the call answered, before any path or error note; not a number for a call that never returned.
   */
  const answered = Number(call.result
    .split(
    ' ',
    1,
    )
    .join('',)
    .split(
    '<',
    1,
    )
    .join('',),);
  if (call.name === 'io_uring_setup') {
    if (call.args
      .join(',',)
      .includes(RING_THAT_HIDES_WORK,)) {
      throw new CannotCountDiskWorkError({
        reason: 'the program made an io_uring ring the kernel reads by itself, so its file work shows in no call',
        errorText,
      },);
    }
    return;
  }
  if ((call.name === 'execve') || (call.name === 'execveat')) {
    /**
     Program file the call asked for.
     */
    const program = textOfQuoted(call.args[(call.name === 'execve') ? 0 : 1] ?? '',);
    if ((answered === 0) && (program !== NO_PATH))
      tally.programs
        .push(program,);
    return;
  }
  /**
   What a wait that names no file is counted under.
   */
  const unnamed = WAITS_THAT_NAME_NO_FILE[call.name];
  if (unnamed !== undefined) {
    count({
      tally,
      placing,
      path: unnamed,
      kind: 'syncs',
      amount: 1,
    },);
    return;
  }
  /**
   Whether the call opens a file, and where it names it.
   */
  const opening = OPENINGS[call.name];
  if (opening !== undefined) {
    /**
     Path the kernel gives for the opened descriptor, when the open succeeded.
     */
    const opened = (answered >= 0) ? pathOfDescriptor(call.result,) : NO_PATH;
    /**
     Path asked for, when it failed.
     */
    const asked = (opened === NO_PATH)
      ? pathOfArgument({
        call,
        of: opening,
        startFolder: placing.startFolder,
      },)
      : opened;
    if (asked !== NO_PATH) {
      count({
        tally,
        placing,
        path: asked,
        kind: (answered >= 0) ? 'opens' : 'failedOpens',
        amount: 1,
      },);
    }
    return;
  }
  for (const deed of DEEDS[call.name] ?? []) {
    /**
     Path this deed is done to.
     */
    const path = pathOfArgument({
      call,
      of: deed.of,
      startFolder: placing.startFolder,
    },);
    if (path === NO_PATH)
      continue;
    // A change that was refused changed nothing: the drive was only asked about the path, as making a folder
    // that is already there does.
    count({
      tally,
      placing,
      path,
      kind: ((deed.kind === 'changes') && (answered < 0)) ? 'stats' : deed.kind,
      amount: 1,
    },);
    if ((deed.bytes !== undefined) && (answered > 0)) {
      count({
        tally,
        placing,
        path,
        kind: deed.bytes,
        amount: answered,
      },);
    }
  }
}

/**
 What `indexOf` answers for a line that resumes no call.
 */
const NOT_RESUMED = -1;

/**
 Adds what one traced thread did, joining a call that was written in two halves.

 @param text - that thread's file of the trace

 @param tally - counts so far

 @param placing - which paths count

 @param errorText - standard error, for a refusal

 @mutates tally - counts and programs grow

 @example
 ```ts
 addThread({ text, tally, placing, errorText, });
 ```
 */
export function addThread(
  {
    text,
    tally,
    placing,
    errorText,
  }: {
    readonly text: string;
    readonly tally: Tally;
    readonly placing: Placing;
    readonly errorText: string;
  },
): void {
  /**
   First half of a call whose end is on a later line.
   */
  const begun = { text: '', };
  for (const line of text.split('\n',)) {
    if (line.endsWith('<unfinished ...>',)) {
      begun.text = line.slice(
        0,
        line.length - '<unfinished ...>'.length,
      );
      continue;
    }
    /**
     Where a resumed line's own text begins.
     */
    const resumed = line.indexOf(' resumed>',);
    /**
     Whole line of the call.
     */
    const whole = (line.startsWith('<... ',) && (resumed !== NOT_RESUMED))
      ? `${begun.text}${line.slice(resumed + ' resumed>'.length,)}`
      : line;
    /**
     The call, when the line records one.
     */
    const call = tracedCallOfLine(whole,);
    if (call !== NOT_A_CALL) {
      addCall({
        call,
        tally,
        placing,
        errorText,
      },);
    }
  }
}

//endregion Folding the trace
