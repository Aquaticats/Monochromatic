/**
 Exec, interactive shell, and ephemeral run on the Beam backend.

 Commands run through `beam vm exec`, whose JSON mode carries the guest command's
 exit code and both streams separately. File transfer lives in
 `beam-file-transfer.ts`, which also streams through `beam vm exec` because
 Beam's own `vm scp` needs SSH enabled and a create here passes `--no-ssh` so
 `ssh-keygen` never runs.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  commandInRunCommitMachineOf,
  NO_RUN_COMMIT_COMMAND_CONTEXT,
  runCommitCommandContextOf,
  runCommitCommandContextOfName,
  type RunCommitCommandContext,
} from '../run-commit/exec-context.ts';
import { listBeamMachines, } from './machine-presence.ts';
import { refuseNetworkNoneOnRentedMachine, } from '../../network-mode.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import { refuseANeedTheProviderLacks, } from '../which-providers-meet-a-need.ts';
import type {
  Backend,
  RunOutcome,
} from '../types.ts';
import {
  EXEC_TIMEOUT_MS,
  execResultOf,
} from './beam-exec-answer.ts';
import { beamClientEndsWithGoneWords, } from './beam-client-end.ts';
import { beamClientGoneResult, } from './machine-after-client-gone.ts';
import { beamClone, } from './clone.ts';
import { validateBeamName, } from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import { runBeam, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

export { beamPush, } from './beam-push.ts';
export {
  PUSH_COMPRESSION_MIN_BYTES,
  pushRangePathOf,
  pushRangesOf,
  type PushRange,
} from './beam-push-ranges.ts';
export {
  beamPull,
  PULL_CHUNK_BYTES,
} from './beam-pull.ts';

//region Answers

/**
 Runs one shell line inside a Beam machine and returns the guest command's exit
 code and both streams.

 @param name - VM name without the mvm- prefix

 @param command - line the guest's shell reads

 @param standardInput - whether the guest command may read this process's input

 @returns captured stdout, stderr, and exit code

 @example
 ```ts
 const result = await runShellLine({ command: 'uname -a', name: 'dev-01' });
 ```
 */
async function runShellLine({
  command,
  deadlineMs = EXEC_TIMEOUT_MS,
  name,
  standardInput = 'end',
}: {
  readonly name: string;
  readonly command: string;
  readonly deadlineMs?: number;
  readonly standardInput?: 'end' | 'forward';
},): Promise<ExecResult> {
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   What the exec command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'sh',
      '-c',
      command,
    ],
    deadlineMs,
    forwardStdin: standardInput === 'forward',
  },);
  if ((!answer.timedOut) && beamClientEndsWithGoneWords(answer.stderr,))
    return await beamClientGoneResult({ name, },);
  return execResultOf({
    answer,
    command,
  },);
}

//endregion Answers

//region Operations

/**
 Reads what a Beam machine's record or listing says about a run-commit command.

 @param name - machine name without mvm's prefix

 @returns account and checkout, or {@link NO_RUN_COMMIT_COMMAND_CONTEXT}
 */
async function runCommitContextOfBeamMachine(name: string,): Promise<RunCommitCommandContext | typeof NO_RUN_COMMIT_COMMAND_CONTEXT> {
  /**
   Account and checkout the record on this computer names.
   */
  const fromRecord = await runCommitCommandContextOfName({ name, },);
  if (fromRecord !== NO_RUN_COMMIT_COMMAND_CONTEXT)
    return fromRecord;
  try {
    /**
     Machines the listing holds.
     */
    const machines = await listBeamMachines();
    /**
     Machine this name reaches.
     */
    const machine = machines.find(function named(candidate,) {
      return candidate.fullName === `${VM_PREFIX}${name}`;
    },);
    if (machine?.metadata === undefined)
      return NO_RUN_COMMIT_COMMAND_CONTEXT;
    return runCommitCommandContextOf({ metadata: machine.metadata, },);
  }
  catch (error: unknown) {
    tagged({
      l,
      tag: 'runCommitContextOfBeamMachine',
    },)
      .debug(`could not read Beam machine metadata: ${caughtValueText(error,)}`,);
    return NO_RUN_COMMIT_COMMAND_CONTEXT;
  }
}

/**
 Runs a command inside a Beam machine.

 @param name - VM name without the mvm- prefix

 @param standardInput - `end` to give the command an input already at its end,
 or `forward` to hand it this process's own standard input

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code

 @example
 ```ts
 const result = await beamExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function beamExec({
  deadlineMs,
  name,
  standardInput,
  words,
}: {
  readonly deadlineMs?: number;
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  validateBeamName(name,);
  /**
   Line the guest's POSIX shell reads, built from the caller's words.
   */
  const rawCommand = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Account and checkout of a run-commit machine, when this one is one.
   */
  const context = await runCommitContextOfBeamMachine(name,);
  /**
   Line the guest's shell reads, starting as a run-commit machine's command did.
   */
  const command = commandInRunCommitMachineOf({
    command: rawCommand,
    context,
  },);
  return await runShellLine({
    command,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    name,
    ...(standardInput === undefined ? {} : { standardInput, }),
  },);
}

/**
 Destroys an ephemeral Beam machine, treating a machine Beam's listing no longer
 names as already ended.

 @param word - machine name without mvm's prefix
 */
async function destroyEphemeralBeamMachine({ word, }: { readonly word: string; },): Promise<void> {
  await beamDestroy({
    allowAbsent: true,
    word,
  },);
}

/**
 Opens an interactive shell inside a Beam machine, attached to this process's
 own terminal streams.

 @param name - VM name without the mvm- prefix

 @example
 ```ts
 await beamShell({ name: 'dev-01' });
 ```
 */
export function beamShell({ name, }: { readonly name: string; },): Promise<void> {
  validateBeamName(name,);
  throw new Error(
    `mvm cannot open an interactive shell on the beam backend: every Beam machine is made with --no-ssh so ssh-keygen never runs (this workstation's AppArmor profile refuses ssh-keygen below ~/.beam/ssh), and an interactive shell needs SSH; run a command with \`mvm --backend beam exec ${name} -- <command>\`, or push a script and run it the same way`,
  );
}

/**
 Creates an ephemeral Beam machine, runs a command in it, then destroys it.

 @param args - what the run is given; a Beam machine always has the provider's
 network interface, so a guest without one is refused

 @returns captured stdout, stderr, and exit code, and whether the machine is
 confirmed gone

 @throws Error when a floor is asked beside a clone, or a guest with no network
 device is asked for

 @example
 ```ts
 const result = await beamRun({ words: ['uname -a'] });
 ```
 */
export function beamRun(args: Parameters<Backend['run']>[0],): Promise<RunOutcome> {
  refuseANeedTheProviderLacks({
    ...((args.needs === undefined) ? {} : { needs: args.needs, }),
    provider: 'beam',
  },);
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(args.network === undefined ? {} : { network: args.network, }),
  },);
  return ephemeralRun({
    // Whole, so that an argument a run learns later reaches the create too.
    ...args,
    ops: {
      clone: beamClone,
      create: beamCreate,
      destroy: destroyEphemeralBeamMachine,
      exec: beamExec,
      kind: 'beam',
    },
  },);
}

//endregion Operations
