/**
 Running one command line on an ephemeral local libvirt guest in a checkout of
 the caller's pushed commit, with the worktree's qcow2 template cached under
 `~/.local/share/mvm/run-commit/` between runs.

 The preflight, lock, teardown and exit status rules live in the provider-neutral
 core under `../run-commit/`; this module supplies the local port.

 @module
 */

import { validateName, } from '../../config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { createLibvirtRunCommitPort, } from './run-commit-port.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';

//region Operations

/**
 Runs one command line on an ephemeral local libvirt guest in a checkout of the
 caller's pushed commit, keeping the worktree's qcow2 template between runs.

 Refuses before any machine is made when the worktree has uncommitted changes or
 the commit is not pushed. Streams the command's output unchanged, returns its
 exit code, brings back named result files and destroys the machine, even when
 the command fails or the run is interrupted.

 @param name - name of the worktree's template, or omitted for the name derived from the worktree path

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param vcpus - least virtual CPUs a fresh machine may have

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param needs - needs only a virtual machine meets; accepted for the shared argument shape

 @param pull - guest file paths to bring back to the caller's working folder

 @param words - command line words after `--`

 @returns the command's exit code and whether its machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the machine is busy with another caller, or a teardown failed

 @example
 ```ts
 const result = await libvirtRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function libvirtRunCommit({
  asNormalUser,
  commit,
  diskGiB,
  keepNoDisk,
  memoryGiB,
  addedNeeds,
  name,
  needs,
  prefix,
  pull = [],
  push = [],
  quietReport,
  vcpus,
  writeMachineName,
  words,
}: {
  readonly asNormalUser?: boolean;
  readonly commit?: string;
  readonly diskGiB?: number;
  readonly keepNoDisk?: boolean;
  readonly memoryGiB?: number;
  readonly addedNeeds?: readonly string[];
  readonly name?: string;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly prefix?: string;
  readonly pull?: readonly string[];
  readonly push?: readonly string[];
  readonly quietReport?: boolean;
  readonly vcpus?: number;
  readonly writeMachineName?: string;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly machineGone: boolean;
}> {
  /**
   The core's answer, naming libvirt.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...(asNormalUser === undefined ? {} : { asNormalUser, }),
      ...(commit === undefined ? {} : { commit, }),
      ...(diskGiB === undefined ? {} : { diskGiB, }),
      ...(keepNoDisk === undefined ? {} : { keepNoDisk, }),
      ...(memoryGiB === undefined ? {} : { memoryGiB, }),
      ...(addedNeeds === undefined ? {} : { addedNeeds, }),
      ...(name === undefined ? {} : { name, }),
      ...(needs === undefined ? {} : { needs, }),
      ...(prefix === undefined ? {} : { prefix, }),
      pull,
      push,
      ...(quietReport === undefined ? {} : { quietReport, }),
      ...(vcpus === undefined ? {} : { vcpus, }),
      ...(writeMachineName === undefined ? {} : { writeMachineName, }),
      words,
    },
    attemptsFor: function libvirtAttempts() {
      return [{
        create: {
          ...(diskGiB === undefined ? {} : { diskGiB, }),
          ...(memoryGiB === undefined ? {} : { memoryGiB, }),
          ...(vcpus === undefined ? {} : { vcpus, }),
        },
        port: createLibvirtRunCommitPort(),
        provider: 'libvirt',
      },];
    },
    logName: libvirtRunCommit.name,
    validateName,
  },);
  return {
    exitCode: outcome.exitCode,
    machineGone: outcome.machineGone,
  };
}

//endregion Operations
