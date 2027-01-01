/**
 Reading an `strace` log: which file system calls touched the storage, on which thread, and how long each took.

 @packageDocumentation
 */

import {
  callEnd,
  callName,
  NOT_THAT_FORM,
  traceLine,
} from './strace-line.ts';

/**
 One finished call on a path of the storage.
 */
export type Call = {
  readonly thread: string;
  /**
   Thread id, which tells apart threads that carry no name.
   */
  readonly id: string;
  readonly name: string;
  readonly path: string;
  /**
   Milliseconds since midnight when the call began.
   */
  readonly atMs: number;
  readonly tookMs: number;
  /**
   Bytes a read or write moved, else 0.
   */
  readonly bytes: number;
};

/**
 Milliseconds in a second.
 */
const MS_PER_SECOND = 1_000;

/**
 Seconds in a minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Seconds in an hour.
 */
const SECONDS_PER_HOUR = 3_600;

/**
 Calls whose return value is a byte count.
 */
const BYTE_CALLS: ReadonlySet<string> = new Set([
  'pread64',
  'read',
  'write',
],);

/**
 Gives the path that begins with a storage's folder where a call first names it, up to the mark that closes it.

 @param whole - a call's text that names the folder after `<` or `"`

 @param root - the folder

 @returns the path
 */
function pathFrom({
  whole,
  root,
}: {
  readonly whole: string;
  readonly root: string
},): string {
  /**
   What begins at each mark's first mention of the folder, the earliest first.
   */
  const [at = 0,] = [
    whole.indexOf(`<${root}`,),
    whole.indexOf(`"${root}`,),
  ]
    .filter(function found(index,): boolean {
      return index !== (-1);
    },)
    .toSorted(function earliest(
      a,
      b,
    ): number {
      return a - b;
    },);
  /**
   The text from the path on.
   */
  const rest = whole.slice(at + 1,);
  /**
   Where the first closing mark of either kind stands.
   */
  const [end = rest.length,] = [
    rest.indexOf('>',),
    rest.indexOf('"',),
  ]
    .filter(function found(index,): boolean {
      return index !== (-1);
    },)
    .toSorted(function earliest(
      a,
      b,
    ): number {
      return a - b;
    },);
  return rest.slice(
    0,
    end,
  );
}

/**
 Reads a trace and keeps the calls that name a path under one of the roots.

 @param trace - the trace's text

 @param roots - folders of the storage
 
 @returns the calls in the order they ended

 @example
 ```ts
 storageCalls({ trace: '7<main> 10:00:00.000000 fsync(3</mnt/d/a>) = 0 <0.001000>', roots: ['/mnt/d',], },);
 ```
 */
export function storageCalls(
  {
    trace,
    roots,
  }: {
    readonly trace: string;
    readonly roots: readonly string[]
  },
): Call[] {
  /**
   First halves of calls another thread interrupted, by thread id.
   */
  const open = new Map<string, string>();
  /**
   Calls kept.
   */
  const calls: Call[] = [];
  /**
   Thread id of the program's main thread: the first one the trace names.
   */
  const main = trace.slice(
    0,
    trace.indexOf('<',),
  );
  for (const line of trace.split('\n',)) {
    /**
     Parts of the line.
     */
    const parts = traceLine(line,);
    if (parts === NOT_THAT_FORM)
      continue;
    /**
     Each of them by name.
     */
    const {
      id,
      thread,
      hours,
      minutes,
      seconds,
      rest,
    } = parts;
    if (rest.endsWith('<unfinished ...>',)) {
      open.set(
        id,
        rest,
      );
      continue;
    }
    /**
     The whole call, with its first half when it was interrupted.
     */
    const whole = rest.startsWith('<... ',) ? `${open.get(id,) ?? ''} ${rest}` : rest;
    /**
     Result and duration.
     */
    const end = callEnd(whole,);
    /**
     Root the call touched.
     */
    const root = roots.find(function inside(candidate,): boolean {
      return whole.includes(`<${candidate}`,) || whole.includes(`"${candidate}`,);
    },);
    if ((end === NOT_THAT_FORM) || (root === undefined))
      continue;
    /**
     Name of the call.
     */
    const name = callName(whole,);
    /**
     The path up to its closing mark.
     */
    const path = pathFrom({
      whole,
      root,
    },);
    /**
     Duration in milliseconds.
     */
    const tookMs = Number(end.duration,) * MS_PER_SECOND;
    /**
     Time of day of this line, which is the call's end when it was interrupted.
     */
    const stamp = ((Number(hours,) * SECONDS_PER_HOUR) + (Number(minutes,) * SECONDS_PER_MINUTE)
      + Number(seconds,))
      * MS_PER_SECOND;
    calls.push({
      id,
      thread: id === main ? 'main' : thread.startsWith('ld-linux',) ? 'unnamed-thread' : thread,
      name,
      path,
      atMs: rest.startsWith('<... ',) ? stamp - tookMs : stamp,
      tookMs,
      bytes: BYTE_CALLS.has(name,) ? Math.max(
        0,
        Number(end.result,),
      ) : 0,
    },);
  }
  return calls;
}

/**
 Calls of one kind on one thread, added up.
 */
export type CallTotal = {
  count: number;
  totalMs: number;
  maxMs: number;
  bytes: number;
};

/**
 Adds calls up by thread and call name.

 @param calls - calls to add up
 
 @returns totals keyed `thread call`

 @example
 ```ts
 totalsByThread([],);
 ```
 */
export function totalsByThread(calls: readonly Call[],): Record<string, CallTotal> {
  /**
   Totals so far.
   */
  const totals: Record<string, CallTotal> = {};
  for (const call of calls) {
    /**
     Total this call belongs to.
     */
    const total = totals[`${call.thread} ${call.name}`] ?? {
      count: 0,
      totalMs: 0,
      maxMs: 0,
      bytes: 0,
    };
    totals[`${call.thread} ${call.name}`] = total;
    total.count += 1;
    total.totalMs += call.tookMs;
    total.maxMs = Math.max(
      total.maxMs,
      call.tookMs,
    );
    total.bytes += call.bytes;
  }
  return totals;
}

/**
 Bytes of files that more than one thread read, beyond once each: what playing and measuring both fetched.

 @param calls - calls of one start of the program
 
 @returns bytes read a second time

 @example
 ```ts
 bytesReadTwice([],);
 ```
 */
export function bytesReadTwice(calls: readonly Call[],): number {
  /**
   Bytes each thread read of each file.
   */
  const files = new Map<string, Map<string, number>>();
  for (const call of calls) {
    if ((call.bytes === 0) || (call.name === 'write'))
      continue;
    /**
     This file's readers.
     */
    const readers = files.get(call.path,) ?? new Map<string, number>();
    readers.set(
      call.id,
      (readers.get(call.id,) ?? 0) + call.bytes,
    );
    files.set(
      call.path,
      readers,
    );
  }
  return [...files.values(),].reduce(
    function add(
      sum,
      readers,
    ): number {
    /**
     Each reader's bytes.
     */
      const counts = [...readers.values(),];
      return (sum + counts.reduce(
        function plus(
          a,
          b,
        ): number {
          return a + b;
        },
        0,
      )) - Math.max(...counts,);
    },
    0,
  );
}
