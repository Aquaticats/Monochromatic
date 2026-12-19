/**
 Running one command line on an ephemeral Beam machine in a checkout of the
 caller's pushed commit, with the worktree's prepared template cached between
 runs.

 The command streams its own output while it runs and ends with its own exit
 code. The machine is made fresh for the run and destroyed when the run ends,
 on success, failure or a signal. The worktree's Beam template holds the pinned
 toolchain, the checkout and its ignored build folders between runs, so a
 second run pays neither the toolchain download nor the workspace install and
 no machine stays alive. Named result files are pulled out of the machine
 before it is destroyed.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { runCommitScriptOf, } from './commit-checkout.ts';
import {
  commitSourceOf,
  fullBeamNameOf,
} from './commit-source.ts';
import {
  BEAM_REMEDY,
  beamCommand,
  validateBeamName,
} from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import { acquireRunCommitLock, } from './run-commit-lock.ts';
import {
  ephemeralRunCommitMachineNameOf,
  worktreeMachineNameOf,
} from './run-commit-machine-name.ts';
import {
  bringBackRunCommitResults,
  resultTargetsOf,
} from './run-commit-results.ts';
import {
  createBeamTemplate,
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';
import { runCommitPreparationScriptOf, } from './run-commit-toolchain.ts';
import { runCommitNeedsOf, } from './run-commit-work-needs.ts';
import { readToolchainPins, } from './toolchain-pins.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one streaming `beam vm exec` may run before mvm stops it.
 */
const STREAM_EXEC_TIMEOUT_MS = 3_600_000;

//endregion Constants

//region Streaming exec

/**
 Runs one command line inside a running Beam machine, streaming both of its
 output streams unchanged as they arrive.

 @param name - machine name without mvm's prefix

 @param words - guest command words

 @param signal - abort signal that stops the command when the run is interrupted

 @returns the guest command's exit code

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
async function streamBeamCommand({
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
          'inherit',
        ],
      },
    );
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
  return exitCode;
}

//endregion Streaming exec

//region Operations

/**
 Runs one command line on an ephemeral Beam machine in a checkout of the
 caller's pushed commit, keeping the worktree's template between runs.

 Refuses before any machine is made when the worktree has uncommitted changes or
 the commit is not pushed. Streams the command's output unchanged, returns its
 exit code, brings back named result files and destroys the machine, even when
 the command fails or the run is interrupted.

 @param name - name of the worktree's persistent Beam template, or omitted for the name derived from the worktree path

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param vcpus - least virtual CPUs a fresh machine may have

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param quotaWaitSeconds - longest the create waits for room under the account processor quota, in seconds, or omitted for no deadline

 @param pull - guest file paths to bring back to the caller's working folder

 @param words - command line words after `--`

 @returns the command's exit code and whether its machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the machine is busy with another caller, or a teardown failed

 @example
 ```ts
 const result = await beamRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function beamRunCommit({
  memoryGiB,
  name,
  prefix,
  pull = [],
  quotaWaitSeconds,
  vcpus,
  words,
}: {
  readonly memoryGiB?: number;
  readonly name?: string;
  readonly prefix?: string;
  readonly pull?: readonly string[];
  readonly quotaWaitSeconds?: number;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly machineGone: boolean;
}> {
  // The command's own standard output belongs to the command; mvm's progress goes to standard error.
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   Logger scoped to this run.
   */
  const rl = tagged({
    tag: beamRunCommit.name,
    l,
  },);
  /**
   Named result files and the host paths they are copied to.
   */
  const results = resultTargetsOf(pull,);
  /**
   Worktree whose HEAD is run.
   */
  const source = await commitSourceOf({ root: process.cwd(), },);
  /**
   Name of the worktree's persistent template and lock key.
   */
  const templateName = name ?? await worktreeMachineNameOf({
    root: process.cwd(),
    ...(prefix === undefined ? {} : { prefix, }),
  },);
  validateBeamName(templateName,);
  /**
   Ephemeral machine name this run uses, never reused.
   */
  const machineName = ephemeralRunCommitMachineNameOf(
    (prefix === undefined) ? {} : { prefix, },
  );
  validateBeamName(machineName,);
  /**
   What the command line asks the guest preparation for.
   */
  const needs = await runCommitNeedsOf({
    root: process.cwd(),
    words,
  },);
  /**
   Prepared toolchain lines, or none when the command needs no toolchain.
   */
  const preparationLines = await (async function toolchainLinesOf(): Promise<readonly string[]> {
    if ((!needs.needsToolchain) || (needs.lockRoot === undefined))
      return [];
    /**
     Pins and digest read from the worktree's lock file.
     */
    const {
      androidDigest,
      digest,
      pins,
    } = await readToolchainPins({ root: needs.lockRoot, },);
    return runCommitPreparationScriptOf({
      androidDigest,
      digest,
      needsAndroidSdk: needs.needsAndroidSdk,
      needsCCompiler: needs.needsCCompiler,
      needsWorkspace: needs.needsWorkspace,
      pins,
    },);
  })();
  /**
   Guest script checking out that commit, preparing the toolchain and running the command line.
   */
  const script = runCommitScriptOf({
    preparation: preparationLines,
    source,
    words,
  },);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(machineName,);
  /**
   Local lock held for this worktree's template, so two callers do not update one checkout at once.
   */
  await using _machineLock = await acquireRunCommitLock({
    name: templateName,
  },);
  /**
   Whether the worktree's prepared template already exists.
   */
  const templatePresent = (await listBeamTemplates()).includes(templateName,);
  rl.info((templatePresent) ? `making ${fullName} from the prepared template ${templateName}` : `making ${fullName} without a prepared template`,);
  await beamCreate({
    name: machineName,
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds, }),
    ...(templatePresent ? { template: templateName, } : {}),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
  /**
   Abort signal that stops the streaming command when the run is interrupted.
   */
  const abort = new AbortController();
  /**
   The one teardown of this run, shared by the guard, the signal handler and the
   run's own answer.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
  /**
   Destroys the ephemeral machine, reporting a failure that leaves it standing.
   */
  async function cleanup(): Promise<void> {
    rl.info(`destroying ${fullName}`,);
    try {
      await beamDestroy({ word: machineName, },);
    }
    catch (error: unknown) {
      rl.info(`cleanup failed for ${machineName}: ${caughtValueText(error,)}`,);
      process.stderr
        .write(`${machineMayStillStandSentence({
          kind: 'beam',
          name: machineName,
        },)}\n`,);
      teardown.failure = error;
    }
  }
  /**
   Starts this run's one teardown, or answers the one already running.
   */
  function teardownOnce(): Promise<void> {
    teardown.started ??= cleanup();
    return teardown.started;
  }
  /**
   Removes the listeners this run registered for both interruption signals.
   */
  function detachSignals(): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  /**
   Handler that stops the command, destroys the machine and re-raises the signal.

   @param signal - signal that ended the run
   */
  function onSignal(signal: NodeJS.Signals,): void {
    rl.info(`received ${signal}, cleaning up...`,);
    detachSignals();
    abort.abort();
    void (async function cleanUpThenReraise(): Promise<void> {
      await teardownOnce();
      process.kill(
        process.pid,
        signal,
      );
    })();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Guard that detaches signal handlers and destroys the ephemeral machine on scope exit.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      detachSignals();
      await teardownOnce();
    },
  };
  /**
   The command's own exit code.
   */
  const commandExitCode = await streamBeamCommand({
    name: machineName,
    signal: abort.signal,
    words: [
      'sh',
      '-c',
      script,
    ],
  },);
  /**
   Result files that could not be copied out of the machine.
   */
  const failures = await bringBackRunCommitResults({
    machineName,
    targets: results,
  },);
  for (const failure of failures) {
    rl.error(`could not bring back ${failure.guestPath}: ${failure.reason}`,);
  }
  /**
   Saves this run's prepared root as the worktree's template, replacing the one
   it booted from; a failure leaves the command's own status and output alone.
   */
  try {
    if (templatePresent)
      await removeBeamTemplate({ name: templateName, },);
    await createBeamTemplate({
      machineName,
      templateName,
    },);
  }
  catch (error: unknown) {
    rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
  }
  /**
   The command's status, or 1 when it succeeded but a named file did not come back.
   */
  const exitCode = ((failures.length > 0) && (commandExitCode === 0))
    ? 1
    : commandExitCode;
  await teardownOnce();
  return {
    exitCode,
    machineGone: teardown.failure === undefined,
  };
}

//endregion Operations
