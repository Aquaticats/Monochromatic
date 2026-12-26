/**
 Running one command line on an ephemeral Linux machine under Hyper-V in a
 checkout of the caller's pushed commit, starting a fresh machine each run and
 keeping no template.

 The preflight, guest script, lock, teardown and exit status rules live in the
 provider-neutral core under `../run-commit/`; this module supplies the Hyper-V
 port.

 @module
 */

import { validateName, } from '../../config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';
import { createHyperVRunCommitPort, } from './run-commit-port.ts';

//region Operations

/**
 Runs one command line on an ephemeral Linux machine under Hyper-V in a checkout
 of the caller's pushed commit, keeping no template between runs.

 Refuses before any machine is made when the worktree has uncommitted changes or
 the commit is not pushed. Streams the command's output unchanged, returns its
 exit code, brings back named result files and ends the machine, even when the
 command fails or the run is interrupted.

 @param host - host alias offering the hyper-v backend, or omitted for the one host that offers it

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param name - worktree template name the run derives and locks on, or omitted for the name derived from the worktree path

 @param needs - needs only a virtual machine meets; accepted for the shared argument shape

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param pull - guest file paths to bring back to the caller's working folder

 @param quietReport - whether to leave the run report lines off standard error

 @param vcpus - least virtual CPUs a fresh machine may have

 @param words - command line words after `--`

 @returns the command's exit code and whether its machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the name is busy, or a teardown failed

 @example
 ```ts
 const result = await hyperVRunCommit({ host: 'x13-win', words: ['uname', '-a'] });
 ```
 */
export async function hyperVRunCommit({
  host,
  memoryGiB,
  name,
  needs,
  prefix,
  pull = [],
  quietReport,
  vcpus,
  words,
}: {
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name?: string;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly prefix?: string;
  readonly pull?: readonly string[];
  readonly quietReport?: boolean;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly machineGone: boolean;
}> {
  /**
   The core's answer, naming hyper-v.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...(memoryGiB === undefined ? {} : { memoryGiB, }),
      ...(name === undefined ? {} : { name, }),
      ...(needs === undefined ? {} : { needs, }),
      ...(prefix === undefined ? {} : { prefix, }),
      pull,
      ...(quietReport === undefined ? {} : { quietReport, }),
      ...(vcpus === undefined ? {} : { vcpus, }),
      words,
    },
    attemptsFor: function hyperVAttempts() {
      return [{
        create: {
          ...(memoryGiB === undefined ? {} : { memoryGiB, }),
          ...(vcpus === undefined ? {} : { vcpus, }),
        },
        port: createHyperVRunCommitPort(host === undefined ? {} : { host, },),
        provider: 'hyper-v',
      },];
    },
    logName: hyperVRunCommit.name,
    validateName,
  },);
  return {
    exitCode: outcome.exitCode,
    machineGone: outcome.machineGone,
  };
}

//endregion Operations
