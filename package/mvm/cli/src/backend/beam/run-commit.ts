/**
 Running one command line on a Beam machine in a checkout of the caller's pushed
 commit.

 The command streams its own output while it runs and ends with its own exit
 code. A machine named with `--name` is created when absent and kept standing;
 a call without `--name` derives a stable name from the worktree's canonical
 path, so the same worktree finds its warm machine again and another worktree
 never does. A per-machine lock keeps two local callers out of one checkout, and
 the guest script locks it with `flock` as well.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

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
import { listBeamMachines, } from './machine-presence.ts';
import { acquireRunCommitLock, } from './run-commit-lock.ts';
import { worktreeMachineNameOf, } from './run-commit-machine-name.ts';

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
 exit code. A machine created by this call is left standing with its checkout
 and ignored build folders, and no machine is removed when a create's answer is
 uncertain.

 @param name - machine name without mvm's prefix, or omitted for the worktree's derived name

 @param prefix - two-letter prefix for the derived name, ignored when `--name` is given

 @param vcpus - least virtual CPUs a fresh machine may have

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param words - command line words after `--`

 @returns the command's exit code and that no ephemeral machine cleanup is pending

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the machine is busy with another caller, or a teardown failed

 @example
 ```ts
 const result = await beamRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function beamRunCommit({
  name,
  prefix,
  vcpus,
  memoryGiB,
  words,
}: {
  readonly name?: string;
  readonly prefix?: string;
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
   Unprefixed machine name this run uses.
   */
  const machineName = name ?? await worktreeMachineNameOf({
    root: process.cwd(),
    ...(prefix === undefined ? {} : { prefix, }),
  },);
  validateBeamName(machineName,);
  /**
   Guest script checking out that commit and running the command line.
   */
  const script = runCommitScriptOf({
    source,
    words,
  },);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(machineName,);
  /**
   Local lock held for this machine, so two callers do not write its checkout at once.
   */
  await using _machineLock = await acquireRunCommitLock({
    name: machineName,
  },);
  /**
   Whether the named machine already stands.
   */
  const present = await machineStandsOnBeam({ fullName, },);
  if (!present) {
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
  return {
    exitCode,
    machineGone: true,
  };
}

//endregion Operations
