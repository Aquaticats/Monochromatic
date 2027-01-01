/**
 Reading what one Cloud Run job execution printed, from Cloud Logging.

 Cloud Run keeps a container's output nowhere but in Cloud Logging. `gcloud beta run jobs logs read` prints plain text
 even when it is asked for JSON (gcloud 596.0.1, 2026-12-22), and that text names neither the stream a line came from
 nor the exit code of the command. `gcloud logging read` answers entries that hold both.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { runGcloud, } from '../gcloud-command-runner.ts';
import { isRecord, } from '../plain-record.ts';
import { maskGcloudText, } from '../gcloud-command-masking.ts';
import { gcloudRunJobName, } from './config.ts';

//region Constants

/**
 Milliseconds one `gcloud logging read` may take. The slowest of the reads measured on 2026-12-22 took under 2 s for
 650 entries.
 */
const LOG_READ_TIMEOUT_MS: number = 60_000;

/**
 Entries read for one execution, the newest first, so a long run keeps its end. A `cargo clippy` of the Git wrapper
 wrote 650 on 2026-12-22.
 */
const LOG_ENTRY_LIMIT: number = 5_000;

/**
 Milliseconds the reading waits for Cloud Logging to hold the execution's end.
 */
const LOG_WAIT_MS: number = 30_000;

/**
 Environment variable overriding {@link LOG_WAIT_MS}, in milliseconds; an invalid or negative value keeps the default.
 */
export const CLOUDRUN_LOG_WAIT_ENV: string = 'MVM_GCLOUD_RUN_LOG_WAIT_MS';

/**
 Milliseconds between two reads.
 */
const LOG_POLL_MS: number = 1_000;

/**
 What stands before the exit code in the line Cloud Run writes when the container's command ended by itself.
 */
const EXIT_LINE_START: string = 'Container called exit(';

/**
 What stands after the exit code in that line.
 */
const EXIT_LINE_END: string = ').';

/**
 Answer for a line that names no exit code.
 */
const NO_EXIT_CODE: unique symbol = Symbol('the line names no exit code',);

//endregion Constants

//region Entries

/**
 What one execution printed.
 */
export type ExecutionOutput = {
  /**
   Exit code of the command, or absent when Cloud Run wrote none, as when it stopped the container.
   */
  readonly exitCode?: number;
  /**
   The command's error output, what Cloud Run itself wrote about the container, and notes about what is missing.
   */
  readonly stderr: string;
  /**
   The command's normal output.
   */
  readonly stdout: string;
};

/**
 What one read of Cloud Logging answered.
 */
type LogRead = {
  /**
   Entries, the newest first.
   */
  readonly entries: readonly unknown[];
  /**
   Why no entries could be read, or absent when the read answered.
   */
  readonly failure?: string;
};

/**
 Joins lines into text that ends its last line.

 @param lines - lines without their line ends

 @returns the text, empty for no lines

 @example
 ```ts
 textOf(['one', 'two']); // 'one\ntwo\n'
 ```
 */
function textOf(lines: readonly string[],): string {
  return (lines.length === 0) ? '' : `${lines.join('\n',)}\n`;
}

/**
 Reads the exit code out of one line Cloud Run itself wrote.

 @param line - text of the entry

 @returns the exit code, or {@link NO_EXIT_CODE} for every other line

 @example
 ```ts
 exitCodeIn('Container called exit(101).'); // 101
 ```
 */
function exitCodeIn(line: string,): number | typeof NO_EXIT_CODE {
  if ((!line.startsWith(EXIT_LINE_START,)) || (!line.endsWith(EXIT_LINE_END,)))
    return NO_EXIT_CODE;
  /**
   The number the line spells, or NaN when it spells none.
   */
  const code = Number(line.slice(
    EXIT_LINE_START.length,
    -EXIT_LINE_END.length,
  ),);
  return Number.isSafeInteger(code,) ? code : NO_EXIT_CODE;
}

/**
 Sorts log entries into the two streams and finds the command's exit code.

 @param entries - entries as `gcloud logging read --order=desc` answers them

 @param notes - sentences added after the error output

 @returns the execution's output, in the order it was printed

 @example
 ```ts
 executionOutputOf({ entries: [], notes: [] }); // { stderr: '', stdout: '' }
 ```
 */
function executionOutputOf({
  entries,
  notes,
}: {
  readonly entries: readonly unknown[];
  readonly notes: readonly string[];
},): ExecutionOutput {
  /**
   Lines of the error output.
   */
  const errorLines: string[] = [];
  /**
   Lines of the normal output.
   */
  const outputLines: string[] = [];
  /**
   Exit codes Cloud Run named, one for one execution.
   */
  const exitCodes: number[] = [];
  for (const entry of entries.toReversed()) {
    if (!isRecord(entry,))
      continue;
    /**
     Text of one printed line, and the log it was written to.
     */
    const {
      logName,
      textPayload,
    } = entry;
    if (((typeof textPayload) !== 'string') || ((typeof logName) !== 'string'))
      continue;
    if (logName.endsWith('stdout',)) {
      outputLines.push(textPayload,);
      continue;
    }
    /**
     The exit code this line names. A command can print such a line itself, so only Cloud Run's own log is read for it.
     */
    const code = logName.endsWith('stderr',) ? NO_EXIT_CODE : exitCodeIn(textPayload,);
    if (code === NO_EXIT_CODE)
      errorLines.push(textPayload,);
    else
      exitCodes.push(code,);
  }
  /**
   The last exit code named, which is this execution's.
   */
  const exitCode = exitCodes.at(-1,);
  return {
    ...((exitCode === undefined) ? {} : { exitCode, }),
    stderr: textOf([
      ...errorLines,
      ...notes,
    ],),
    stdout: textOf(outputLines,),
  };
}

//endregion Entries

//region Reading

/**
 Reads how long to wait for the execution's end to reach Cloud Logging.

 @returns milliseconds from {@link CLOUDRUN_LOG_WAIT_ENV}, or {@link LOG_WAIT_MS} when unset or unusable

 @example
 ```ts
 cloudRunLogWaitMs(); // 30_000 without the variable
 ```
 */
function cloudRunLogWaitMs(): number {
  /**
   Text the variable holds, or absent when it is unset.
   */
  const written = process.env[CLOUDRUN_LOG_WAIT_ENV];
  if ((written === undefined) || (written === ''))
    return LOG_WAIT_MS;
  /**
   Whole milliseconds the text spells, or NaN.
   */
  const configured = Math.trunc(Number(written,),);
  return (Number.isFinite(configured,) && (configured >= 0)) ? configured : LOG_WAIT_MS;
}

/**
 Asks Cloud Logging once for the entries of the executions started since one moment.

 @param name - machine name without mvm's prefix

 @param region - region the job stands in

 @param since - moment just before the execution was asked for

 @returns the entries, or why none could be read

 @example
 ```ts
 const read = await readEntries({ name: 'dev-01', region: 'us-central1', since: new Date() });
 ```
 */
async function readEntries({
  name,
  region,
  since,
}: {
  readonly name: string;
  readonly region: string;
  readonly since: Date;
},): Promise<LogRead> {
  /**
   What `gcloud logging read` answered.
   */
  const answer = await runGcloud({
    args: [
      'logging',
      'read',
      [
        'resource.type="cloud_run_job"',
        `resource.labels.job_name="${gcloudRunJobName(name,)}"`,
        `resource.labels.location="${region}"`,
        `timestamp>="${since.toISOString()}"`,
        '(log_id("run.googleapis.com/stdout") OR log_id("run.googleapis.com/stderr") OR log_id("run.googleapis.com/varlog/system"))',
      ].join(' AND ',),
      '--order=desc',
      `--limit=${String(LOG_ENTRY_LIMIT,)}`,
    ],
    deadlineMs: LOG_READ_TIMEOUT_MS,
  },);
  if (answer.timedOut) {
    return {
      entries: [],
      failure: `gcloud logging read did not answer in ${String(LOG_READ_TIMEOUT_MS,)} ms`,
    };
  }
  if (answer.status !== 0) {
    return {
      entries: [],
      failure: maskGcloudText({
        text: answer.stderr
          .trim(),
      },),
    };
  }
  try {
    /**
     The parsed answer.
     */
    const parsed: unknown = JSON.parse(answer.stdout,);
    if (Array.isArray(parsed,))
      return { entries: parsed, };
  }
  catch (error: unknown) {
    return {
      entries: [],
      failure: `gcloud logging read answered text mvm cannot read as JSON (${String(error,)})`,
    };
  }
  return {
    entries: [],
    failure: 'gcloud logging read answered JSON that is no list of entries',
  };
}

/**
 Reads what one execution printed, waiting until Cloud Logging holds its end.

 An entry can reach Cloud Logging a moment after the execution ended, and not in order, so the reading ends when the
 command's exit code is there and a second read finds no more entries, or when the wait is over.

 @param name - machine name without mvm's prefix

 @param region - region the job stands in

 @param since - moment just before the execution was asked for

 @returns the execution's output, with a note for whatever is missing from it

 @example
 ```ts
 const output = await readExecutionOutput({ name: 'dev-01', region: 'us-central1', since });
 ```
 */
export async function readExecutionOutput({
  name,
  region,
  since,
}: {
  readonly name: string;
  readonly region: string;
  readonly since: Date;
},): Promise<ExecutionOutput> {
  /**
   When the reading stops waiting for more entries.
   */
  const deadlineAt = Date.now() + cloudRunLogWaitMs();
  /**
   How many entries each read before this one found.
   */
  const countsBefore: number[] = [];
  for (;;) {
    // oxlint-disable-next-line no-await-in-loop -- each read decides whether another is needed
    const read = await readEntries({
      name,
      region,
      since,
    },);
    /**
     What this read found, or why it found nothing.
     */
    const {
      entries,
      failure,
    } = read;
    /**
     The output these entries hold.
     */
    const output = executionOutputOf({
      entries,
      notes: (entries.length < LOG_ENTRY_LIMIT)
        ? []
        : [`mvm: only the last ${String(LOG_ENTRY_LIMIT,)} lines of this command's output are shown`,],
    },);
    if ((output.exitCode !== undefined) && (entries.length === countsBefore.at(-1,)))
      return output;
    if (Date.now() >= deadlineAt) {
      if (output.exitCode !== undefined)
        return output;
      return {
        ...output,
        stderr: `${output.stderr}mvm: this command's output may be incomplete, because Cloud Logging did not hold its end in time${
          (failure === undefined) ? '' : `: ${failure}`
        }\n`,
      };
    }
    countsBefore.push(entries.length,);
    // oxlint-disable-next-line no-await-in-loop -- the wait between two reads
    await wait(LOG_POLL_MS,);
  }
}

//endregion Reading
