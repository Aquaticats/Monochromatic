// The journal reader: journalctl's JSON output turned into the fields the classifier reads, plus the
// bounded reads that answer "what did the kernel say before the watcher started", "how did the last boot
// end" and the live follow.
//
// One reader, `readJournal`, does the work: it runs journalctl with the flags it is given, reads its
// standard output one line at a time, and hands each parsed record to a callback. The watcher's follower is
// that same function with `--follow` in its flags, so a test that feeds it recorded text through a stand-in
// journalctl runs the code the live path runs.

import { spawn, } from 'node:child_process';
import { createInterface, } from 'node:readline';
import {
  DECIMAL_RADIX,
  JOURNALCTL,
  KERNEL_STAMP_FIELD,
  MICROSECONDS_PER_MILLISECOND,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalRecord, } from './types.ts';

/**
 A journal reader a test can stand in for: the same flags, the same callback, no process.
 */
export type JournalReader = (options: Readonly<{
  flags: readonly string[];
  onRecord: (record: JournalRecord) => void;
  signal: AbortSignal;
  program?: string;
}>) => Promise<Found<number>>;

/**
 What one journal line's JSON fields are read as.
 */
type JournalJson = Readonly<Record<string, unknown>>;

/**
 Turns one journalctl JSON line into a record, keeping only the fields the watcher reads.
 
 @param line - one line of journalctl's `--output=json`
 
 @returns the record, or the absence when the line is not a journal record

 @example
 ```ts
 parseJournalLine('{"MESSAGE":"x","_TRANSPORT":"kernel"}',).found; // true
 ```
 */
export function parseJournalLine(line: string,): Found<JournalRecord> {
  if (line.trim() === '') return NOT_FOUND;
  /**
   The parsed line, or the absence when it is not JSON.
   */
  const parsed = parseJson(line,);
  if (!parsed.found) return NOT_FOUND;
  /**
   The entry's text, which every record has.
   */
  const message = field({
    parsed: parsed.value,
    name: 'MESSAGE',
  },);
  if (!message.found) return NOT_FOUND;
  /**
   Journald's microsecond stamp, as the number it holds.
   */
  const realtime = parsed.value
    .__REALTIME_TIMESTAMP;
  /**
   The same stamp as ISO 8601, or an empty string when the line holds none.
   */
  const at = ((typeof realtime) === 'string') || ((typeof realtime) === 'number')
    ? new Date(Number(realtime,) / MICROSECONDS_PER_MILLISECOND,).toISOString()
    : '';
  /**
   The container the entry came out of, when journald recorded one.
   */
  const named = field({
    parsed: parsed.value,
    name: 'CONTAINER_NAME',
  },);
  /**
   The container's id, when the name is not there.
   */
  const identified = field({
    parsed: parsed.value,
    name: 'CONTAINER_ID',
  },);
  /**
   The transport journald stamped on the entry, when it stamped one.
   */
  const transport = field({
    parsed: parsed.value,
    name: '_TRANSPORT',
  },);
  /**
   The kernel's own stamp of the record, when journald copied one.
   */
  const kernelStamp = microseconds(field({
    parsed: parsed.value,
    name: KERNEL_STAMP_FIELD,
  },),);
  return found({
    message: message.value,
    transport: transport.found ? transport.value : '',
    at,
    ...(kernelStamp.found ? { kernelStampUsec: kernelStamp.value, } : {}),
    ...spread({
      name: 'unit',
      value: field({
        parsed: parsed.value,
        name: '_SYSTEMD_UNIT',
      },),
    },),
    ...spread({
      name: 'comm',
      value: field({
        parsed: parsed.value,
        name: '_COMM',
      },),
    },),
    ...spread({
      name: 'syslogIdentifier',
      value: field({
        parsed: parsed.value,
        name: 'SYSLOG_IDENTIFIER',
      },),
    },),
    ...spread({
      name: 'pid',
      value: field({
        parsed: parsed.value,
        name: '_PID',
      },),
    },),
    ...spread({
      name: 'container',
      value: named.found ? named : identified,
    },),
    ...spread({
      name: 'file',
      value: field({
        parsed: parsed.value,
        name: 'FILE',
      },),
    },),
  },);
}

/**
 Parses one line as JSON, without trusting what it holds.
 
 @param line - the text to parse
 
 @returns the parsed value, or the absence when the line is not JSON

 @example
 ```ts
 parseJson('{"a":1}',).found; // true
 ```
 */
function parseJson(line: string,): Found<JournalJson> {
  try {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- JSON.parse returns `any`; every field is then checked with `typeof` before it is used, and a line whose shape is wrong is answered as absent.
    return found(JSON.parse(line,) as JournalJson,);
  } catch (error) {
    // journalctl writes a warning to standard output on some failures; a line that is not JSON is not a
    // record, and the reader's caller keeps reading the next one.
    if (Error.isError(error,)) return NOT_FOUND;
    throw error;
  }
}

/**
 Reads one string field of a journal line.
 
 @param parsed - the parsed line
 
 @param name - the field's name
 
 @returns the field's text, or the absence when it is absent or not text

 @example
 ```ts
 field({ parsed: { _TRANSPORT: 'kernel' }, name: '_TRANSPORT', },); // { found: true, value: 'kernel' }
 ```
 */
function field({
  parsed,
  name,
}: Readonly<{
  parsed: JournalJson;
  name: string;
}>): Found<string> {
  /**
   The field's value, whatever the line held under that name.
   */
  const value = parsed[name];
  if ((typeof value) === 'string') return found(value,);
  if ((typeof value) === 'number') return found(String(value,),);
  return NOT_FOUND;
}

/**
 Reads one field as a number of microseconds.
 
 @param value - the field's text, or the absence when the journal had none
 
 @returns the number, or the absence when the field is absent or is not a whole count

 @example
 ```ts
 microseconds({ found: true, value: '2550381148' },); // { found: true, value: 2550381148 }
 ```
 */
function microseconds(value: Found<string>,): Found<number> {
  if (!value.found) return NOT_FOUND;
  /**
   The field read as a decimal count.
   */
  const parsed = Number.parseInt(
    value.value,
    DECIMAL_RADIX,
  );
  return Number.isSafeInteger(parsed,) && (parsed >= 0) ? found(parsed,) : NOT_FOUND;
}

/**
 Carries a record field only when the journal had one, so an absent field stays absent.
 
 @param name - the record's field name
 
 @param value - the field's text, when the journal had one
 
 @returns an object holding the field, or an empty object

 @example
 ```ts
 spread({ name: 'unit', value: { found: false, }, },); // {}
 ```
 */
function spread({
  name,
  value,
}: Readonly<{
  name: 'unit' | 'comm' | 'syslogIdentifier' | 'pid' | 'container' | 'file';
  value: Found<string>;
}>): Readonly<Record<string, string>> {
  return value.found ? { [name]: value.value, } : {};
}

/**
 Runs journalctl, hands every parsed record to `onRecord`, and stops at the end of its output or when the
 abortion signal fires.
 
 @param flags - journalctl's arguments, without the program name
 
 @param onRecord - called once per record, in the order journalctl printed them
 
 @param signal - aborts the reader; the child is killed when it fires
 
 @param program - the journalctl to run, so a test can point at a stand-in
 
 @returns the child's exit status, or the absence when it was killed

 @example
 ```ts
 await readJournal({ flags: ['--lines=1', '--output=json'], onRecord: keep, signal, },);
 ```
 */
export async function readJournal({
  flags,
  onRecord,
  signal,
  program = JOURNALCTL,
}: Readonly<{
  flags: readonly string[];
  onRecord: (record: JournalRecord) => void;
  signal: AbortSignal;
  program?: string;
}>): Promise<Found<number>> {
  /**
   The journalctl process.
   */
  const child = spawn(
    program,
    [...flags,],
    { stdio: [
      'ignore',
      'pipe',
      'pipe',
    ], },
  );
  /**
   Kills the child when the watch ends.
   */
  function abortChild(): void {
    child.kill();
  }
  signal.addEventListener(
    'abort',
    abortChild,
    { once: true, },
  );
  /**
   What journalctl wrote to standard error, in a property so the stream handler can append to it.
   */
  const complaints = { text: '', };
  child.stderr
    .setEncoding('utf8',);
  child.stderr
    .on(
    'data',
    function collect(chunk: string,) {
      complaints.text += chunk;
    },
    );
  /**
   The child's standard output, one line at a time.
   */
  const lines = createInterface({
    input: child.stdout,
    crlfDelay: Infinity,
  },);
  for await (const line of lines) {
    /**
     The line, when it is a journal record.
     */
    const parsed = parseJournalLine(line,);
    if (parsed.found) onRecord(parsed.value,);
  }
  /**
   The status journalctl ended with, or the absence when it was killed.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which AGENTS.md PP1 allows at a callback-API boundary.
  const status = await new Promise<Found<number>>(
    function settle(resolve,) {
      child.once(
        'close',
        function closed(code,) {
          resolve(code === null ? NOT_FOUND : found(code,),);
        },
      );
    },
  );
  signal.removeEventListener(
    'abort',
    abortChild,
  );
  if (complaints.text
    .trim()
    !== '') {
    throw new JournalReadError(`journalctl wrote to its standard error: ${complaints.text
      .trim()}`,);
  }
  return status;
}

/**
 A journal read that could not be completed, with journalctl's own words.
 */
export class JournalReadError extends Error {
  /**
   Names the reader so the watcher's log says which source failed.
   */
  public override readonly name = 'JournalReadError';

  /**
   Builds the error.
   
   @param message - journalctl's standard error, trimmed
   
   @example
   ```ts
   throw new JournalReadError('journalctl wrote to its standard error: ...',);
   ```
   */
  public constructor(message: string,) {
    super(message,);
  }
}

/**
 The flags a read of the journal since a moment uses.
 
 @param since - ISO 8601 time to start at
 
 @param lines - most records one read takes
 
 @returns journalctl's arguments

 @example
 ```ts
 sinceFlags({ since: '2026-11-29T05:19:26-05:00', lines: 5000, },);
 ```
 */
export function sinceFlags({
  since,
  lines,
}: Readonly<{
  since: string;
  lines: number;
}>): readonly string[] {
  return [
    '--system',
    `--lines=${String(lines,)}`,
    `--since=${since}`,
    '--output=json',
    '--no-pager',
  ];
}

/**
 The flags the live follower runs with: everything from now on, one record at a time.
 
 @returns journalctl's arguments

 @example
 ```ts
 followFlags(); // ['--system', '--follow', '--lines=0', '--output=json', '--no-pager']
 ```
 */
export function followFlags(): readonly string[] {
  return [
    '--system',
    '--follow',
    '--lines=0',
    '--output=json',
    '--no-pager',
  ];
}

/**
 The flags that read the tail of one boot, used to decide whether that boot ended cleanly.
 
 @param boot - the boot's journal index, negative for an earlier boot (`-1` is the one before this)
 
 @param lines - most records the tail holds
 
 @returns journalctl's arguments

 @example
 ```ts
 bootTailFlags({ boot: -1, lines: 40, },);
 ```
 */
export function bootTailFlags({
  boot,
  lines,
}: Readonly<{
  boot: number;
  lines: number;
}>): readonly string[] {
  return [
    '--system',
    `--boot=${String(boot,)}`,
    `--lines=${String(lines,)}`,
    '--output=json',
    '--no-pager',
  ];
}
