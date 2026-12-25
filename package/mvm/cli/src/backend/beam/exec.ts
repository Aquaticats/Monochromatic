/**
 Exec, interactive shell, and ephemeral run on the Beam backend.

 Commands run through `beam vm exec`, whose JSON mode carries the guest command's
 exit code and both streams separately. File transfer lives in
 `beam-file-transfer.ts`, which also streams through `beam vm exec` because
 Beam's own `vm scp` needs SSH enabled and a create here passes `--no-ssh` so
 `ssh-keygen` never runs.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import type { RunOutcome, } from '../types.ts';
import {
  EXEC_TIMEOUT_MS,
  execResultOf,
} from './beam-exec-answer.ts';
import { beamClone, } from './clone.ts';
import { validateBeamName, } from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import { runBeam, } from './runner.ts';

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
  name,
  standardInput = 'end',
}: {
  readonly name: string;
  readonly command: string;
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
    deadlineMs: EXEC_TIMEOUT_MS,
    forwardStdin: standardInput === 'forward',
  },);
  return execResultOf(answer,);
}

//endregion Answers

//region Operations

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
  name,
  standardInput,
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  validateBeamName(name,);
  /**
   Line the guest's POSIX shell reads, built from the caller's words.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  return await runShellLine({
    command,
    name,
    ...(standardInput === undefined ? {} : { standardInput, }),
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

 @param from - source machine to clone from

 @param memoryGiB - least memory the fresh machine may have, in gibibytes

 @param network - whether the guest gets a network device; a Beam machine has the
 provider's interface, so `none` is refused here

 @param quotaWaitSeconds - longest the create waits for room under the account
 processor quota, in seconds, or omitted for no deadline

 @param vcpus - fewest virtual CPUs the fresh machine may have

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code, and whether the machine is
 confirmed gone

 @throws Error when a floor is asked beside a clone, or a guest with no network
 device is asked for

 @example
 ```ts
 const result = await beamRun({ words: ['uname -a'] });
 ```
 */
export function beamRun({
  from,
  image,
  measure,
  memoryGiB,
  network,
  quotaWaitSeconds,
  vcpus,
  words,
}: {
  readonly from?: string;
  readonly image?: string;
  readonly measure?: boolean;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly quotaWaitSeconds?: number;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<RunOutcome> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(network === undefined ? {} : { network, }),
  },);
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((image === undefined) ? {} : { image, }),
    ...((measure === undefined) ? {} : { measure, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...(network === undefined ? {} : { network, }),
    ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone: beamClone,
      create: beamCreate,
      destroy: beamDestroy,
      exec: beamExec,
      kind: 'beam',
    },
  },);
}

//endregion Operations
