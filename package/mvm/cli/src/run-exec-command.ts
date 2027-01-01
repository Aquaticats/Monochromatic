/**
 What `mvm exec` does with the arguments it parsed: it hands the command to the
 backend, passes a Hyper-V machine's streams onward while the command runs and
 ends the command in the machine on an interrupt, and ends the process with the
 command's own status.

 The streams of a backend that captures are written out unchanged once the
 command ends; a backend that streams already wrote its own bytes, so only the
 status is left to report.

 @module
 */

import type {
  Backend,
  BackendKind,
} from './backend/types.ts';
import type { MvmArgs, } from './index-parsers.ts';
import { forwardBackendResult, } from './forward-backend-result.ts';
import { keepCleaningUpThroughSignals, } from './backend/run-commit/keep-cleaning-up-through-signals.ts';
import { wordsInRunCommitMachineOf, } from './backend/run-commit/exec-context.ts';

//region Types

/**
 The parsed arguments of one `exec`, which the union narrows to that command.
 */
type ExecArgs = Extract<MvmArgs, { cmd: 'exec'; }>;

//endregion Types

//region Streams and signals

/**
 Guard used when the backend watches no signals: it disposes nothing.
 */
const NOTHING_HELD: Disposable = {
  [Symbol.dispose](): void {
    // A backend that captures its streams has no command in the machine to stop.
  },
};

/**
 Writes one chunk of standard output to this process's standard output.

 @param chunk - bytes the command wrote
 */
function writeStdoutChunk(chunk: Buffer,): void {
  process.stdout
    .write(chunk,);
}

/**
 Writes one chunk of standard error to this process's standard error.

 @param chunk - bytes the command wrote
 */
function writeStderrChunk(chunk: Buffer,): void {
  process.stderr
    .write(chunk,);
}

/**
 Answers a further interrupt with nothing: the first one already asked the machine's command to end.
 */
function sayNothingMore(): void {
  // Nothing is left to ask for.
}

//endregion Streams and signals

//region The command

/**
 Runs one command in an existing machine and sets this process's exit status to
 the command's own.

 @param args - the parsed command: the machine name, the whole line or words after `--`, and whether input is forwarded

 @param backend - the backend the command was resolved to

 @param kind - backend kind, which decides whether its streams travel while the command runs

 @example
 ```ts
 await runExecCommand({ args: { cmd: 'exec', name: 'win-1', words: ['Write-Output hi'] }, backend, kind: 'hyper-v' });
 ```
 */
export async function runExecCommand({
  args,
  backend,
  kind,
}: {
  readonly args: ExecArgs;
  readonly backend: Backend;
  readonly kind: BackendKind;
},): Promise<void> {
  /**
   Whether this backend streams a Hyper-V machine's output while its command
   runs, so an interrupt ends the command in the machine.
   */
  const streamsOutput = kind === 'hyper-v';
  /**
   Abort signal that ends the command in the machine when this run is interrupted.
   */
  const abort = new AbortController();
  /**
   Listening for the signals that end this run, when the backend streams.
   */
  using _watching = streamsOutput
    ? keepCleaningUpThroughSignals({
      onFirst: function stopCommand(): void {
        abort.abort();
      },
      onLater: sayNothingMore,
    },)
    : NOTHING_HELD;
  /**
   Words the provider turns into the guest's line, wrapped for a machine
   `run-commit` made.
   */
  const words = await wordsInRunCommitMachineOf({
    name: args.name,
    words: args.words,
  },);
  /**
   Execution result with stdout, stderr, and exit code.
   */
  const result = await backend.exec({
    name: args.name,
    ...(streamsOutput
      ? {
        onStderr: writeStderrChunk,
        onStdout: writeStdoutChunk,
        signal: abort.signal,
      }
      : {}),
    standardInput: args.standardInput ? 'forward' : 'end',
    words,
  },);
  if (result.streamed === true) {
    if (result.exitCode !== 0)
      process.exitCode = result.exitCode;
  }
  else
    forwardBackendResult(result,);
}

//endregion The command
