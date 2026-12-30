/**
 Reads how many processes the kernel killed for lack of memory while a shard's crates ran, and the job's peak memory.

 On a Namespace machine the job runs below its own control group `/sys/fs/cgroup/github-job` with the memory controller
 on, so `memory.events` holds `oom_kill` and `memory.peak` the job's peak. Both count every group below it too: the one
 the job's processes were moved into, and those a test makes beside it. A machine without that group uses
 the `oom_kill` counter of `/proc/vmstat`, which counts for the whole machine and records no per-job peak. A reading
 that cannot be taken answers that the machine does not tell, and never fails the job.

 Imports only `node:` modules, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

//region Paths and constants

/**
 Control-group directory the Namespace setup makes for the whole job.
 */
export const JOB_CGROUP_DIRECTORY = '/sys/fs/cgroup/github-job';

/**
 The control-group file holding its memory event counters.
 */
const MEMORY_EVENTS_FILE = 'memory.events';

/**
 The control-group file holding its peak memory in bytes.
 */
const MEMORY_PEAK_FILE = 'memory.peak';

/**
 The machine-wide counters file a machine without the job's control group uses.
 */
export const MACHINE_OOM_COUNTER_PATH = '/proc/vmstat';

/**
 The counter field naming processes the kernel killed for lack of memory in both files.
 */
const OOM_KILL_FIELD = 'oom_kill';

/**
 Bytes in one gibibyte, for the line's memory text.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Bytes in one mebibyte, for the line's memory text below one gibibyte.
 */
const BYTES_PER_MEBIBYTE = 1_048_576;

/**
 Marks text of a machine file that could not be read.
 */
const UNREADABLE_TEXT: unique symbol = Symbol('ci-push-checks-job-memory/no-file-text-could-be-read',);

/**
 Marks a memory counter that a file did not state.
 */
const ABSENT_COUNTER: unique symbol = Symbol('ci-push-checks-job-memory/no-counter-value-was-stated',);

/**
 Marks a byte count that a file did not state.
 */
const ABSENT_BYTE_COUNT: unique symbol = Symbol('ci-push-checks-job-memory/no-byte-count-was-stated',);

//endregion Paths and constants

//region Reading the machine's memory counters

/**
 Where one memory reading came from: the job's control group, the machine's counters, or neither.
 */
type MemoryReadingSource = 'control-group' | 'machine' | 'none';

/**
 One reading of the memory counters, with the source they came from.
 */
export type JobMemorySnapshot = {
  /**
   Which counters the reading came from.
   */
  readonly source: MemoryReadingSource;
  /**
   Processes the kernel killed for lack of memory so far, absent when the source does not state it.
   */
  readonly oomKills?: number;
  /**
   Peak memory of the job in bytes, absent when the source does not state it.
   */
  readonly peakBytes?: number;
};

/**
 Reads one machine file, answering a sentinel when it is absent or unreadable.

 @param path - absolute path of the file

 @returns the file text, or {@link UNREADABLE_TEXT}

 @example
 ```ts
 await readTextOf('/proc/vmstat');
 ```
 */
async function readTextOf(path: string,): Promise<string | typeof UNREADABLE_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,)) return UNREADABLE_TEXT;
    throw error;
  }
}

/**
 Reads one non-negative integer counter from a file of `field value` lines.

 @param text - file text to read

 @param field - counter field to find

 @returns the counter value, or {@link ABSENT_COUNTER} when no line states a valid value

 @example
 ```ts
 counterValueOf({ text: 'oom_kill 1\n', field: 'oom_kill' }); // 1
 ```
 */
function counterValueOf({
  text,
  field,
}: {
  readonly text: string;
  readonly field: string;
},): number | typeof ABSENT_COUNTER {
  for (const line of text.split('\n',)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith(`${field} `,)) continue;
    /**
     The text after the field name.
     */
    const afterField = trimmed.slice(field.length + 1,);
    /**
     The number in that text.
     */
    const value = Number(afterField.trim(),);
    if ((Number.isSafeInteger(value,)) && (value >= 0)) return value;
  }
  return ABSENT_COUNTER;
}

/**
 Reads a byte count from a file holding one integer.

 @param text - file text to read

 @returns the byte count, or {@link ABSENT_BYTE_COUNT} when the text is not a non-negative integer

 @example
 ```ts
 byteCountOf('459038720\n'); // 459038720
 ```
 */
function byteCountOf(text: string,): number | typeof ABSENT_BYTE_COUNT {
  /**
   The file's whole trimmed text as a number.
   */
  const value = Number(text.trim(),);
  if ((Number.isSafeInteger(value,)) && (value >= 0)) return value;
  return ABSENT_BYTE_COUNT;
}

/**
 Reads the job's and machine's memory counters at one moment.

 Reads the job control group's `memory.events` and `memory.peak` when the group is there, else the machine's
 `/proc/vmstat` counter. Returns a snapshot naming its source, and never throws when a file cannot be read.

 @param controlGroupDirectory - directory holding the job's control-group memory files

 @param machineOomCounterPath - machine counters file used when the job control group is absent

 @returns the reading with the source it came from

 @example
 ```ts
 await jobMemorySnapshotOf({ controlGroupDirectory: '/sys/fs/cgroup/github-job' });
 ```
 */
export async function jobMemorySnapshotOf({
  controlGroupDirectory = JOB_CGROUP_DIRECTORY,
  machineOomCounterPath = MACHINE_OOM_COUNTER_PATH,
}: {
  readonly controlGroupDirectory?: string;
  readonly machineOomCounterPath?: string;
} = {},): Promise<JobMemorySnapshot> {
  /**
   The job control group's event counters, or the unreadable sentinel.
   */
  const eventsText = await readTextOf(join(
    controlGroupDirectory,
    MEMORY_EVENTS_FILE,
  ),);
  if ((typeof eventsText) !== 'symbol') {
    /**
     The job control group's peak memory file, or the unreadable sentinel.
     */
    const peakText = await readTextOf(join(
      controlGroupDirectory,
      MEMORY_PEAK_FILE,
    ),);
    /**
     Value of the group's `oom_kill` counter, or the absent sentinel.
     */
    const oomKills = counterValueOf({
      text: eventsText,
      field: OOM_KILL_FIELD,
    },);
    /**
     Value of the group's peak memory, or the absent sentinel.
     */
    const peakBytes = (typeof peakText) === 'symbol'
      ? ABSENT_BYTE_COUNT
      : byteCountOf(peakText,);
    return {
      source: 'control-group',
      ...((typeof oomKills) === 'symbol' ? {} : { oomKills, }),
      ...((typeof peakBytes) === 'symbol' ? {} : { peakBytes, }),
    };
  }
  /**
   The machine-wide counters text, or the unreadable sentinel.
   */
  const vmstatText = await readTextOf(machineOomCounterPath,);
  if ((typeof vmstatText) === 'symbol') return { source: 'none', };
  /**
   Value of the machine-wide `oom_kill` counter, or the absent sentinel.
   */
  const oomKills = counterValueOf({
    text: vmstatText,
    field: OOM_KILL_FIELD,
  },);
  return {
    source: 'machine',
    ...((typeof oomKills) === 'symbol' ? {} : { oomKills, }),
  };
}

//endregion Reading the machine's memory counters

//region Printing the line beside a red crate

/**
 Memory bytes in whole units of one gibibyte or mebibyte, with the exact byte count.

 @param bytes - byte count to render

 @returns the memory text

 @example
 ```ts
 bytesTextOf(1_073_741_824); // '1.0 GiB (1073741824 bytes)'
 ```
 */
function bytesTextOf(bytes: number,): string {
  if (bytes >= BYTES_PER_GIBIBYTE) {
    return `${(bytes / BYTES_PER_GIBIBYTE).toFixed(1,)} GiB (${String(bytes,)} bytes)`;
  }
  return `${(bytes / BYTES_PER_MEBIBYTE).toFixed(1,)} MiB (${String(bytes,)} bytes)`;
}

/**
 The one line printed beside a red crate about memory kills during the run.

 Names how many processes the kernel killed for lack of memory between the readings, the job's peak memory and the
 machine's memory, or says that none was killed for lack of memory, or that the machine does not tell.

 @param folder - the red crate folder

 @param before - reading taken before the first crate

 @param after - reading taken after the red crate

 @param totalMemoryBytes - the machine's memory in bytes

 @returns the line to print

 @example
 ```ts
 memoryLineOfRedCrate({
   folder: 'package/a/core-rust',
   before: { source: 'control-group', oomKills: 0, peakBytes: 100 },
   after: { source: 'control-group', oomKills: 1, peakBytes: 4294967296 },
   totalMemoryBytes: 34359738368,
 });
 ```
 */
export function memoryLineOfRedCrate({
  folder,
  before,
  after,
  totalMemoryBytes,
}: {
  readonly folder: string;
  readonly before: JobMemorySnapshot;
  readonly after: JobMemorySnapshot;
  readonly totalMemoryBytes: number;
},): string {
  /**
   The line's prefix naming the red crate.
   */
  const prefix = `${folder}: `;
  /**
   Whether both readings came from one telling source with an `oom_kill` counter each.
   */
  const cannotTell = (before.source === 'none')
    || (after.source === 'none')
    || (before.source !== after.source)
    || (before.oomKills === undefined)
    || (after.oomKills === undefined);
  if (cannotTell) {
    return `${prefix}the machine does not tell how many processes were killed for lack of memory while the crates ran`;
  }
  /**
   Processes killed for lack of memory between the two readings.
   */
  const killed = after.oomKills - before.oomKills;
  if (killed < 0) {
    return `${prefix}the machine does not tell how many processes were killed for lack of memory while the crates ran`;
  }
  if (killed === 0) {
    return `${prefix}no process was killed for lack of memory while the crates ran`;
  }
  /**
   How many processes the kernel killed, in words.
   */
  const killedText = `${String(killed,)} ${killed === 1 ? 'process' : 'processes'}`;
  if (after.peakBytes === undefined) {
    return `${prefix}the kernel killed ${killedText} for lack of memory while the crates ran; `
      + `this machine does not tell the job's peak memory; `
      + `the machine's memory was ${bytesTextOf(totalMemoryBytes,)}`;
  }
  return `${prefix}the kernel killed ${killedText} for lack of memory while the crates ran; `
    + `the job's peak memory was ${bytesTextOf(after.peakBytes,)} of the machine's ${bytesTextOf(totalMemoryBytes,)}`;
}

//endregion Printing the line beside a red crate
