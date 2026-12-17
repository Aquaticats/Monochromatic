/**
 Running one command line on a Beam machine in a checkout of the caller's pushed
 commit.

 The command streams its own output while it runs and ends with its own exit
 code. A named machine keeps its checkout and ignored build folders across runs;
 a run that names no machine makes an ephemeral one and destroys it when done.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { randomBytes, } from 'node:crypto';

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
import { listBeamMachines, } from './machine-presence.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Random bytes in an ephemeral machine's name suffix.
 */
const EPHEMERAL_NAME_RANDOM_BYTES = 4;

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

 @returns the guest command's exit code

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
async function streamBeamCommand({
  name,
  words,
}: {
  readonly name: string;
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
     Clears the bound timer when the child closes.
     */
    const timer: Disposable = {
      [Symbol.dispose](): void {
        clearTimeout(timeout,);
      },
    };
    child.once(
      'error',
      function onStartError(error: unknown,): void {
        timer[Symbol.dispose]();
        state.startError = error;
        resolve(1,);
      },
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        timer[Symbol.dispose]();
        resolve(((typeof code) === 'number') ? code : 1,);
      },
    );
  },);
  /**
   Refusal the kernel gave when the command could not start, if it did.
   */
  const {startError} = state;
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
 Whether one machine stands in Beam's listing under its full name.

 @param fullName - full machine name Beam knows the machine by

 @returns whether the listing holds it

 @example
 ```ts
 await machineStandsOnBeam({ fullName: 'mvm-qk-dev' });
 ```
 */
async function machineStandsOnBeam({ fullName, }: { readonly fullName: string; },): Promise<boolean> {
  /**
   Machines Beam lists now.
   */
  const machines = await listBeamMachines();
  return machines.some(function sameName(machine,): boolean {
    return machine.fullName === fullName;
  },);
}

/**
 Runs one command line on a Beam machine in a checkout of the caller's pushed
 commit.

 Refuses before any machine is made when the worktree has uncommitted changes or
 the commit is not pushed. Streams the command's output unchanged and answers its
 exit code. An ephemeral machine is destroyed even when the command fails; a
 machine the caller named is left standing with its checkout and ignored build
 folders.

 @param name - machine name without mvm's prefix, or omitted for an ephemeral machine

 @param vcpus - least virtual CPUs a fresh machine may have

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param words - command line words after `--`

 @returns the command's exit code and whether the ephemeral machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, or a teardown failed

 @example
 ```ts
 const result = await beamRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function beamRunCommit({
  name,
  vcpus,
  memoryGiB,
  words,
}: {
  readonly name?: string;
  readonly vcpus?: number;
  readonly memoryGiB?: number;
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
   Worktree whose HEAD is run.
   */
  const source = await commitSourceOf({ root: process.cwd(), },);
  /**
   Guest script checking out that commit and running the command line.
   */
  const script = runCommitScriptOf({
    source,
    words,
  },);
  /**
   Whether this run makes an ephemeral machine it must destroy.
   */
  const ephemeral = name === undefined;
  /**
   Unprefixed machine name this run uses.
   */
  const machineName = name
    ?? `ephemeral-${randomBytes(EPHEMERAL_NAME_RANDOM_BYTES,)
      .toString('hex',)}`;
  validateBeamName(machineName,);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(machineName,);
  /**
   Whether the named machine already stands.
   */
  const present = ephemeral ? false : await machineStandsOnBeam({ fullName, },);
  /**
   Whether this run made the machine itself, so it destroys what it made.
   */
  const madeHere = !present;
  if (madeHere) {
    rl.info(`making ${fullName}`,);
    await beamCreate({
      name: machineName,
      ...(memoryGiB === undefined ? {} : { memoryGiB, }),
      ...(vcpus === undefined ? {} : { vcpus, }),
    },);
  }
  else {
    rl.info(`using the standing machine ${fullName}`,);
  }
  /**
   What this run has to clean up: destroys the ephemeral machine once.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
  /**
   Destroys the ephemeral machine, reporting a failure that leaves it standing.
   */
  async function cleanup(): Promise<void> {
    if ((!ephemeral) || (!madeHere))
      return;
    try {
      await beamDestroy({ word: machineName, },);
    }
    catch (error: unknown) {
      process.stderr
        .write(`${machineMayStillStandSentence({
        kind: 'beam',
        name: machineName,
      },)}
`,);
      teardown.failure = error;
    }
  }
  /**
   Starts the one teardown, or answers the one already running.
   */
  function teardownOnce(): Promise<void> {
    teardown.started ??= cleanup();
    return teardown.started;
  }
  /**
   Handler that ends the ephemeral machine then re-raises the signal.

   @param signal - signal that ended the run
   */
  function onSignal(signal: NodeJS.Signals,): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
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
      process.removeListener(
        'SIGINT',
        onSignal,
      );
      process.removeListener(
        'SIGTERM',
        onSignal,
      );
      await teardownOnce();
    },
  };
  /**
   The command's own exit code.
   */
  const exitCode = await streamBeamCommand({
    name: machineName,
    words: [
      'sh',
      '-c',
      script,
    ],
  },);
  await teardownOnce();
  if (teardown.failure !== undefined)
    rl.info(`the ephemeral machine's destroy failed: ${caughtValueText(teardown.failure,)}`,);
  return {
    exitCode,
    machineGone: teardown.failure === undefined,
  };
}

//endregion Operations
