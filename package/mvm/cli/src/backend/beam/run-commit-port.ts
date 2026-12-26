/**
 The Beam port of the provider-neutral `run-commit` core: Beam templates, the
 streaming `beam vm exec`, Beam file pull, and a destroy that waits for the
 listing to let the machine go.

 The commands and answers this port produces are the ones `beamRunCommit` used
 before the core moved out of this backend.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type {
  RunCommitAttempt,
  RunCommitCreateRequest,
  RunCommitPort,
} from '../run-commit/port.ts';
import {
  guestCommandOutcomeOf,
  type GuestCommandOutcome,
} from '../run-commit/connection-lost.ts';
import { fullBeamNameOf, } from '../run-commit/commit-source.ts';
import {
  BEAM_REMEDY,
  beamCommand,
  validateBeamName,
  validateBeamTemplateName,
} from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import { isBeamOutputTooLarge, } from './beam-exec-answer.ts';
import {
  beamExec,
  beamPull,
} from './exec.ts';
import { RUN_COMMIT_COMMAND_STATUS_PATH, } from '../run-commit/run-commit-command-status.ts';
import { kindOfBeamCreateFailure, } from './failure.ts';
import { isNameTakenRefusal, } from '../beam-failure.ts';
import {
  createBeamTemplate,
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';

//region Constants

/**
 Longest one streaming `beam vm exec` may run before mvm stops it.
 */
const STREAM_EXEC_TIMEOUT_MS = 3_600_000;

/**
 Characters of streamed standard error kept to recognise Beam's refusal, which
 is about 120 bytes and arrives at the client's end; sixteen kibibytes holds it
 with room for the text around it.
 */
const STREAMED_STDERR_TAIL_CHARS = 16_384;

/**
 Sentinel saying the guest left no readable command status file.
 */
const NO_COMMAND_STATUS: unique symbol = Symbol('NO_COMMAND_STATUS: guest left no readable command status file',);

/**
 What a long-output run says when the machine left no status file to recover the
 command's exit status from.
 */
const BEAM_COMMAND_STATUS_LOST_MESSAGE =
  'the command at Beam printed output larger than Beam passes on, and the machine left no exit status file, so its exit status was lost; write its output to a file in the guest and bring that back with `--pull` of `mvm run-commit`';

//endregion Constants

//region Streaming exec

/**
 Reads the exit status the command phase left in the guest with one short exec,
 or answers {@link NO_COMMAND_STATUS} when the file is absent or not a status.

 @param name - machine name without mvm's prefix

 @returns the guest command's exit status, or the no-status sentinel
 */
async function streamedCommandStatusOnBeam({ name, }: { readonly name: string; },): Promise<number | typeof NO_COMMAND_STATUS> {
  /**
   What the short exec answered.
   */
  const result = await beamExec({
    name,
    words: [`cat -- '${RUN_COMMIT_COMMAND_STATUS_PATH}'`,],
  },);
  if (result.exitCode !== 0)
    return NO_COMMAND_STATUS;
  /**
   Status text the guest file holds, trimmed of its line ending.
   */
  const text = result.stdout
    .trim();
  if (text === '')
    return NO_COMMAND_STATUS;
  /**
   Numeric status read from the file.
   */
  const status = Number(text,);
  /**
   Whether the parsed number is a whole status.
   */
  const isInteger = Number.isInteger(status,);
  /**
   Whether the parsed number fits one exit status.
   */
  const inRange = (status >= 0) && (status <= 255);
  /**
   Whether the text held only that status's digits, with no sign or decimal.
   */
  const sameDigits = String(status,) === text;
  if (
    (!isInteger)
      || (!inRange)
      || (!sameDigits)
  )
    return NO_COMMAND_STATUS;
  return status;
}

/**
 Runs one command line inside a running Beam machine, streaming both of its
 output streams unchanged as they arrive.

 When Beam's client refuses an answer larger than its message ceiling, the
 command's status is read with one short exec from the file the shared command
 script leaves in the guest; without that file the refusal says what was lost
 and how to avoid it.

 @param name - machine name without mvm's prefix

 @param words - guest command words

 @param signal - abort signal that stops the command when the run is interrupted

 @returns the guest command's exit code

 @throws Error when Beam refused the output and the guest left no exit status file

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamBeamCommand({
  name,
  signal,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Beam command executable and any leading arguments.
   */
  const [executable, ...leading] = beamCommand();
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(name,);
  /**
   State of the spawned command: its refusal to start, when it had one.
   */
  const state: { startError?: unknown; } = {};
  /**
   Last characters of the streamed standard error, kept to recognise Beam's
   output-too-large refusal after the client ends.
   */
  let stderrTail = '';
  /**
   Exit status the child reported, resolved when it closes.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exitCode = await new Promise<number>(function runBeamExec(resolve,) {
    /**
     Child process running the beam command.
     */
    const child = startProcess(
      executable,
      [
        ...leading,
        '--no-input',
        'vm',
        'exec',
        '--cwd',
        '/root',
        fullName,
        '--',
        ...words,
      ],
      {
        stdio: [
          'ignore',
          'inherit',
          'pipe',
        ],
      },
    );
    /**
     Child's piped standard error, when the process started with it.
     */
    const { stderr, } = child;
    if (stderr !== null) {
      stderr.on(
        'data',
        function forwardStderr(chunk: Buffer,): void {
          stderrTail = (stderrTail + chunk.toString('utf8',)).slice(-STREAMED_STDERR_TAIL_CHARS,);
          process.stderr
            .write(chunk,);
        },
      );
    }
    /**
     Timer that kills a command that outlives its bound.
     */
    const timeout = setTimeout(
      function stopStuckCommand(): void {
        child.kill('SIGKILL',);
      },
      STREAM_EXEC_TIMEOUT_MS,
    );
    /**
     Handler that kills the child when this run is interrupted.
     */
    function onAbort(): void {
      child.kill('SIGKILL',);
    }
    signal?.addEventListener(
      'abort',
      onAbort,
      { once: true, },
    );
    if (signal?.aborted === true)
      onAbort();
    /**
     Removes this child's listeners and timer once it closes or fails to start.
     */
    const cleanup = {
      [Symbol.dispose](): void {
        clearTimeout(timeout,);
        signal?.removeEventListener(
          'abort',
          onAbort,
        );
      },
    };
    child.once(
      'error',
      function onStartError(error: unknown,): void {
        cleanup[Symbol.dispose]();
        state.startError = error;
        resolve(1,);
      },
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        cleanup[Symbol.dispose]();
        resolve(((typeof code) === 'number') ? code : 1,);
      },
    );
  },);
  /**
   Refusal the kernel gave when the command could not start, if it did.
   */
  const { startError, } = state;
  if (startError !== undefined) {
    if (isMissingExecutable(startError,))
      throw new ExecutableNotFoundError({
        cause: startError,
        executable,
        remedy: BEAM_REMEDY,
      },);
    if (Error.isError(startError,))
      throw startError;
    throw new Error(`the beam command could not be started: ${caughtValueText(startError,)}`,);
  }
  if ((signal?.aborted !== true) && isBeamOutputTooLarge(stderrTail,)) {
    /**
     Exit status the guest left in its status file, when it finished.
     */
    const status = await streamedCommandStatusOnBeam({ name, },);
    if ((typeof status) === 'number')
      return status;
    throw new Error(BEAM_COMMAND_STATUS_LOST_MESSAGE,);
  }
  return exitCode;
}

//endregion Streaming exec

//region Port

/**
 The Beam implementation of {@link RunCommitPort}, wrapping the existing Beam
 create, template, pull and destroy functions.

 @example
 ```ts
 const port: RunCommitPort = beamRunCommitPort;
 ```
 */
export const beamRunCommitPort: RunCommitPort = {
  kind: 'beam',
  nameIsTaken(error: unknown,) {
    return kindOfBeamCreateFailure(error,) === 'name-taken';
  },
  async createMachine(request: RunCommitCreateRequest,) {
    return await beamCreate({
      ...(request.cpuTier === undefined ? {} : { cpuTier: request.cpuTier, }),
      ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
      name: request.name,
      ...((request.worktree === undefined) ? {} : { metadata: [`mvm-worktree=${request.worktree}`,], }),
      ...(request.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: request.quotaWaitSeconds, }),
      ...((request.templatePresent) ? { template: request.templateName, } : {}),
      ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
    },);
  },
  async createTemplate({
    machineName,
    templateName,
    worktree,
  },) {
    await createBeamTemplate({
      ...((worktree === undefined) ? {} : { description: `mvm worktree ${worktree}`, }),
      machineName,
      templateName,
    },);
  },
  async destroyMachine({ name, },) {
    await beamDestroy({ word: name, },);
  },
  fullNameOf(name: string,) {
    return fullBeamNameOf(name,);
  },
  isRecoverableCreateFailure(error: unknown,) {
    /**
     Kind of refusal this Beam create ended with.
     */
    const kind = kindOfBeamCreateFailure(error,);
    return (kind === 'capacity') || (kind === 'account-quota')
      || (kind === 'outage')
      || (kind === 'shared-size');
  },
  async listTemplates() {
    return await listBeamTemplates();
  },
  mayStillStandSentence(name: string,) {
    return machineMayStillStandSentence({
      kind: 'beam',
      name,
    },);
  },
  async pullFile({
    guestPath,
    name,
  },) {
    return await beamPull({
      guestPath,
      name,
    },);
  },
  async removeTemplate({ templateName, },) {
    await removeBeamTemplate({ name: templateName, },);
  },
  async streamCommand({
    name,
    signal,
    words,
  },) {
    return await streamBeamCommand({
      name,
      ...(signal === undefined ? {} : { signal, }),
      words,
    },);
  },
  async streamCommandOutcome({
    name,
    signal,
    words,
  },): Promise<GuestCommandOutcome> {
    /**
     Exit status the streamed command reported.
     */
    const code = await streamBeamCommand({
      name,
      ...(signal === undefined ? {} : { signal, }),
      words,
    },);
    return guestCommandOutcomeOf({
      code,
      detail: `beam vm exec exited ${String(code,)}`,
    },);
  },
  templateBeforeCommand: true,
  templateIsSnapshotOfRunningMachine: true,
  validateName(name: string,) {
    validateBeamName(name,);
  },
  validateTemplateName(name: string,) {
    validateBeamTemplateName(name,);
  },
};

/**
 One ordered Beam attempt of the core.

 @param create - create arguments from the run-commit command

 @returns the single Beam attempt

 @example
 ```ts
 const attempt = beamRunCommitAttempt({ vcpus: 4 });
 ```
 */
export function beamRunCommitAttempt(create: RunCommitAttempt['create'] = {},): RunCommitAttempt {
  return {
    create,
    port: beamRunCommitPort,
    provider: 'beam',
  };
}


//endregion Port
