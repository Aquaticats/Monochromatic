/**
 Runs one backend's `mvm update` inside the transient unit the daily update
 starts for it, and records a failed run for the next daily update to report.

 The daily update does not wait for this unit. On a failing run it writes a
 small record beside the daily update's state files, and the next run reads that
 record as one of its problems before starting a fresh attempt.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { parseArgs, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  IMAGE_UPDATE_FAILURE_REASON_CHARACTERS,
  type ImageUpdateFailureRecord,
} from './daily-update-image-update-failures.ts';

//region Constants

/**
 Prefix `reportCliFailure` in `package/mvm/cli/src/cli-failure-report.ts` puts
 before each failure line mvm prints.
 */
const FAILURE_LINE_PREFIX = 'mvm: ';

/**
 Exit status reported when the `mvm` command could not be started, the shell
 convention for "command not found".
 */
const START_FAILURE_EXIT_CODE = 127;

/**
 Exit status reported when the command ended by a signal without a status.
 */
const SIGNAL_EXIT_CODE = 128;

//endregion Constants

//region Waiting

/**
 How one update command ended, or that it could not start.
 */
type CommandEnding =
  | {
    /**
     Exit status the command ended with.
     */
    readonly exitCode: number;
    /**
     Whether the command could not be started.
     */
    readonly kind: 'ended';
    /**
     Signal that ended the command, empty when it exited by itself.
     */
    readonly signal: string;
  }
    | {
    /**
     Why the command could not be started.
     */
      readonly kind: 'unstarted';
    /**
     Sentence naming the start failure.
     */
      readonly reason: string;
    };

/**
 Waits for a spawned command to end or report that it could not start.

 @param child - the spawned command

 @returns how the command ended

 @example
 ```ts
 const ending = await waitForCommand(child,);
 ```
 */
function waitForCommand(child: ReturnType<typeof spawn>,): Promise<CommandEnding> {
  // oxlint-disable-next-line promise/avoid-new -- bridges the child_process event API, resolving once on close or start error
  return new Promise(function wait(resolve,) {
    child.once(
      'error',
      function onError(error: unknown,) {
        resolve({
          kind: 'unstarted',
          reason: caughtValueText(error,),
        },);
      },
    );
    child.once(
      'close',
      function onClose(
        code,
        signal,
      ) {
        resolve({
          exitCode: code ?? SIGNAL_EXIT_CODE,
          kind: 'ended',
          signal: signal ?? '',
        },);
      },
    );
  },);
}

//endregion Waiting

//region The failure reason

/**
 The standard-error line being collected and the complete failure lines kept.
 */
type StderrReason = {
  /**
   Text of the line not yet ended by a newline or carriage return.
   */
  line: string;
  /**
   Complete failure lines, one for each image that failed.
   */
  lines: string[];
};

/**
 Keeps one complete standard-error failure line, when it is a line mvm printed
 as a failure and not a download progress line.

 `writeWithProgress` in `package/mvm/cli/src/download-progress.ts` writes its
 progress lines after a carriage return with two spaces, beginning `downloading:`
 or `downloaded:`; the final one ends with spaces and a newline.

 @param line - complete line text without its line end

 @param state - reason state to update

 @mutates state - appends the line when it is kept
 */
function keepStderrLine({
  line,
  state,
}: {
  readonly line: string;
  readonly state: StderrReason;
},): void {
  /**
   The line without trailing spaces, which progress padding leaves.
   */
  const text = line.trimEnd();
  /**
   The line without leading spaces, which progress lines pad with two spaces.
   */
  const start = text.trimStart();
  if (
    (start === '')
      || start.startsWith('downloading:',)
      || start.startsWith('downloaded:',)
      || (!start.startsWith(FAILURE_LINE_PREFIX,))
  )
    return;
  /**
   The failure line bounded to the recorded length.
   */
  const kept = text.slice(
    0,
    IMAGE_UPDATE_FAILURE_REASON_CHARACTERS,
  );
  state.lines
    .push(kept,);
}

/**
 Feeds one chunk of standard error into the reason state, splitting on carriage
 returns as well as newlines because download progress uses carriage returns.

 @param chunk - bytes the update wrote to standard error

 @param state - reason state to update

 @mutates state - advances line and sets lastLine
 */
function keepStderrChunk({
  chunk,
  state,
}: {
  readonly chunk: Buffer;
  readonly state: StderrReason;
},): void {
  for (const character of chunk.toString('utf8',)) {
    if ((character === '\n') || (character === '\r')) {
      keepStderrLine({
        line: state.line,
        state,
      },);
      state.line = '';
      continue;
    }
    /**
     The line so far, whose length bounds what is kept.
     */
    const text = state.line;
    if (text.length < IMAGE_UPDATE_FAILURE_REASON_CHARACTERS)
      state.line += character;
  }
}

//endregion The failure reason

//region Running

/**
 Writes one backend's failure record beside the daily update's state files.

 @param backend - backend whose update failed

 @param endedAt - ISO 8601 instant the update ended

 @param exitCode - exit status the update ended with

 @param failureFile - absolute path of the record

 @param failureLines - failure lines the update printed, one for each image that failed

 @param signal - signal that ended the update, empty when it exited by itself

 @param startedAt - ISO 8601 instant the update started

 @example
 ```ts
 await writeFailure({ backend: 'podman', endedAt: '2027-01-01T00:01:00.000Z', exitCode: 1, failureFile: '/r/f.json', failureLines: ['mvm: failed',], signal: '', startedAt: '2027-01-01T00:00:00.000Z', },);
 ```
 */
async function writeFailure({
  backend,
  endedAt,
  exitCode,
  failureFile,
  failureLines,
  signal,
  startedAt,
}: {
  readonly backend: string;
  readonly endedAt: string;
  readonly exitCode: number;
  readonly failureFile: string;
  readonly failureLines: readonly string[];
  readonly signal: string;
  readonly startedAt: string;
},): Promise<void> {
  /**
   The record written to disk.
   */
  const record: ImageUpdateFailureRecord = {
    backend,
    endedAt,
    exitCode,
    failureLines,
    signal,
    startedAt,
  };
  await mkdir(
    dirname(failureFile,),
    { recursive: true, },
  );
  /**
   Temporary path in the same folder, renamed into place once whole.
   */
  const temporary = `${failureFile}.${String(process.pid,)}.tmp`;
  await writeFile(
    temporary,
    `${JSON.stringify(record,)}\n`,
  );
  await rename(
    temporary,
    failureFile,
  );
}

/**
 Runs `mvm --backend <backend> update --only-what-changed` and records a failing
 exit status.

 @param argv - arguments after the program name

 @returns the exit status the unit ends with

 @throws Error when the arguments name no backend or failure file

 @example
 ```ts
 process.exitCode = await main(['--backend', 'libvirt', '--failure-file', '/r/.cache/failure.json',]);
 ```
 */
export async function main(argv: readonly string[],): Promise<number> {
  /**
   Options after `--backend` and `--failure-file`.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      backend: { type: 'string', },
      'failure-file': { type: 'string', },
    },
    strict: true,
  },);
  /**
   Backend kind whose update runs.
   */
  const backend = values.backend ?? '';
  /**
   File where a failed run is recorded for the next daily update.
   */
  const failureFile = values['failure-file'] ?? '';
  if ((backend === '') || (failureFile === ''))
    throw new Error('the image update unit needs --backend and --failure-file',);
  /**
   Instant the update started, in ISO 8601.
   */
  const startedAt = new Date()
    .toISOString();
  /**
   Failure lines of this run, built while its output still goes to the journal.
   */
  const stderrReason: StderrReason = {
    line: '',
    lines: [],
  };
  /**
   The mvm update command, with its output kept in the unit's journal.
   */
  const child = spawn(
    'mvm',
    [
      '--backend',
      backend,
      'update',
      '--only-what-changed',
    ],
    { stdio: [
      'inherit',
      'inherit',
      'pipe',
    ], },
  );
  child.stderr
    ?.on(
    'data',
    function keepStandardError(chunk: Buffer,) {
      process.stderr
        .write(chunk,);
      keepStderrChunk({
        chunk,
        state: stderrReason,
      },);
    },
    );
  /**
   How the mvm update ended.
   */
  const ending = await waitForCommand(child,);
  keepStderrLine({
    line: stderrReason.line,
    state: stderrReason,
  },);
  /**
   Instant the update ended, in ISO 8601.
   */
  const endedAt = new Date()
    .toISOString();
  if (ending.kind === 'unstarted') {
    process.stderr
      .write(`daily-update: the mvm image update for ${backend} could not be started: ${ending.reason}\n`,);
    await writeFailure({
      backend,
      endedAt,
      exitCode: START_FAILURE_EXIT_CODE,
      failureFile,
      failureLines: stderrReason.lines,
      signal: '',
      startedAt,
    },);
    return START_FAILURE_EXIT_CODE;
  }
  if (ending.exitCode === 0) {
    await rm(
      failureFile,
      { force: true, },
    );
    return 0;
  }
  await writeFailure({
    backend,
    endedAt,
    exitCode: ending.exitCode,
    failureFile,
    failureLines: stderrReason.lines,
    signal: ending.signal,
    startedAt,
  },);
  return ending.exitCode;
}

//endregion Running

process.exitCode = await main(process.argv
  .slice(2,),);
