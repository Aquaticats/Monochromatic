// Sending one detached guest step through `mvm exec` and reading its framed answer.
//
// What:  takes the guest-side detached runner from `package/mvm/cli`, spawns one `mvm exec` attempt of it, and reads
//        the framed output records from the last committed byte offsets.

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import type { FileHandle, } from 'node:fs/promises';

import type { Options, } from './the-options-a-guest-run-names.ts';

//region The owner's guest-side detached runner

/**
 One framed record the mvm detached runner emits.
 */
type DetachedRecord =
  | {
    readonly bytes: Buffer;
    readonly kind: 'error' | 'output';
  }
    | {
      readonly kind: 'end';
      readonly status: number;
    }
    | { readonly kind: 'ready'; };

/**
 The detached runner and its protocol, taken from the one owner in
 `package/mvm/cli/src/backend/gcloud/run-commit-guest-runner.ts`.
 */
/* oxlint-disable typescript/no-unsafe-type-assertion -- a dynamic import's value is untyped; this shape is the owner module's own exports. */
const {
  detachedRecordOfLine,
  detachedRunnerScript,
} = await import(
  new URL(
    '../../../mvm/cli/src/backend/gcloud/run-commit-guest-runner.ts',
    import.meta.url,
  ).href
) as {
  readonly detachedRecordOfLine: (line: string,) => DetachedRecord | symbol;
  readonly detachedRunnerScript: () => string;
};
/* oxlint-enable typescript/no-unsafe-type-assertion */

//endregion The owner's guest-side detached runner

//region Reader settings

/**
 Characters of an attempt's standard error kept for a gone-machine message.
 */
const STDERR_TAIL_CHARACTERS = 8_000;

/**
 The exit status reported for an attempt a signal ended, as OpenSSH's convention.
 */
const UNKNOWN_EXIT_STATUS = 255;

//endregion Reader settings

//region One connection attempt

/**
 What one `mvm exec` attempt answered.
 */
export type DetachedAttemptAnswer = {
  readonly sawEnd: boolean;
  readonly endStatus: number;
  readonly exitStatus: number;
  readonly endedBySignal: boolean;
  readonly stderr: string;
  readonly unfinished: string;
};

/**
 Reads every complete line one attempt wrote and commits each record's bytes before moving its offset.

 @param stdout - the attempt's standard output stream

 @param onRecord - receives each framed record, awaited before the next line is read
 */
/**
 Decodes one stream chunk as text.

 @param chunk - what the stream gave

 @returns the chunk as text

 @throws Error when the chunk is neither text nor bytes
 */
function chunkText(chunk: unknown,): string {
  if ((typeof chunk) === 'string')
    return chunk;
  if (Buffer.isBuffer(chunk,))
    return chunk.toString('utf8',);
  throw new Error('an mvm exec stream gave a chunk that is neither text nor bytes',);
}

/**
 Reads every complete line one attempt wrote and commits each record's bytes before moving its offset.

 @param stdout - the attempt's standard output stream

 @param onRecord - receives each framed record, awaited before the next line is read

 @returns the unfinished final line, when the answer did not end with a newline
 */
async function readFramedRecords({
  onRecord,
  stdout,
}: {
  readonly onRecord: (record: DetachedRecord,) => Promise<void>;
  readonly stdout: NodeJS.ReadableStream;
},): Promise<string> {
  /**
   The unfinished last line carried between chunks.
   */
  const reading = { pending: '', };
  for await (const chunk of stdout) {
    reading.pending += chunkText(chunk,);
    for (;;) {
      /**
       Where the next complete line ends.
       */
      const newline = reading.pending
        .indexOf('\n',);
      if (newline === (-1))
        break;
      /**
       That line without its newline and carriage return.
       */
      const withoutNewline = reading.pending
        .slice(
        0,
        newline,
        );
      /**
       The line with any trailing carriage return removed.
       */
      const line = withoutNewline.endsWith('\r',) ? withoutNewline.slice(
        0,
        -1,
      ) : withoutNewline;
      reading.pending = reading.pending
        .slice(newline + 1,);
      /**
       What the line decoded to, when it is a record.
       */
      const record = detachedRecordOfLine(line,);
      if ((typeof record) === 'symbol')
        continue;
      // oxlint-disable-next-line no-await-in-loop -- one framed record at a time, committed before the next
      await onRecord(record,);
    }
  }
  // A line a dropped connection cut in half is discarded; its bytes are read again from the committed offset.
  return reading.pending;
}

/**
 Runs one `mvm exec` attempt of the detached runner and commits what it framed before it came back.

 @param active - children this step must kill when a signal ends it

 @param guestCommand - the step's guest command line

 @param offsets - byte offsets already committed to the host log

 @param options - the run's options, whose guest and backend the command names

 @param output - the host log file records are written to

 @param runId - run folder id shared by every attempt of this step

 @param timeout - milliseconds this attempt may take

 @returns what the attempt answered

 @example
 ```ts
 await runDetachedAttempt({ active, guestCommand, offsets, options, output, runId, timeout });
 ```
 */
export async function runDetachedAttempt({
  active,
  guestCommand,
  offsets,
  options,
  output,
  runId,
  timeout,
}: {
  readonly active: Set<ChildProcess>;
  readonly guestCommand: string;
  readonly offsets: {
    output: number;
    error: number
  };
  readonly options: Options;
  readonly output: FileHandle;
  readonly runId: string;
  readonly timeout: number;
},): Promise<DetachedAttemptAnswer> {
  /**
   The local `mvm exec` process of this attempt.
   */
  const child = spawn(
    'mvm',
    [
      ...options.backend
        .mvmArgumentWords,
      'exec',
      options.name,
      '--',
      'sh',
      '-c',
      detachedRunnerScript(),
      'mvm-detached',
      runId,
      guestCommand,
      String(offsets.output,),
      String(offsets.error,),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout,
      killSignal: 'SIGKILL',
    },
  );
  active.add(child,);
  /**
   Removes this attempt's child from the set while a signal may still end it.
   */
  using _activeChild = {
    [Symbol.dispose](): void {
      active.delete(child,);
    },
  };
  /**
   The attempt's standard output and standard error streams.
   */
  const {
    stderr: stderrStream,
    stdout: stdoutStream,
  } = child;
  if ((stdoutStream === null) || (stderrStream === null))
    throw new Error('mvm exec was started without its two output streams',);
  /**
   What the attempt's records and standard error said.
   */
  const seen = {
    end: false,
    endStatus: 0,
    stderr: '',
  };
  /**
   Reads standard error to its end, keeping its bounded tail.
   */
  async function readStderr(): Promise<void> {
    for await (const chunk of stderrStream) {
      seen.stderr = (seen.stderr + chunkText(chunk,))
        .slice(-STDERR_TAIL_CHARACTERS,);
    }
  }
  /**
   The child's close arguments beside both streams read to their ends.
   */
  const [closed, unfinished,] = await Promise.all([
    once(
      child,
      'close',
    ),
    readFramedRecords({
      stdout: stdoutStream,
      async onRecord(record,) {
        if (record.kind === 'ready')
          return;
        if (record.kind === 'end') {
          seen.end = true;
          seen.endStatus = record.status;
          return;
        }
        await output.write(record.bytes,);
        if (record.kind === 'output')
          offsets.output += record.bytes
            .length;
        else
          offsets.error += record.bytes
            .length;
      },
    },),
    readStderr(),
  ],);
  /**
   The exit status the child reported, or nothing when a signal ended it.
   */
  const code: unknown = Array.isArray(closed,) ? closed.at(0,) : undefined;
  return {
    sawEnd: seen.end,
    endStatus: seen.endStatus,
    exitStatus: ((typeof code) === 'number') ? code : UNKNOWN_EXIT_STATUS,
    endedBySignal: (typeof code) !== 'number',
    stderr: seen.stderr,
    unfinished,
  };
}

//endregion One connection attempt
