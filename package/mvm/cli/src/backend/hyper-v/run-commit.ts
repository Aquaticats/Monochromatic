/**
 Running one command line on an ephemeral machine under Hyper-V in a checkout of
 the caller's pushed commit, starting a fresh machine each run and keeping no
 template: a Linux machine by default, or a Windows machine with `--image
 windows`.

 The preflight, guest script, lock, teardown and exit status rules live in the
 provider-neutral core under `../run-commit/`; this module supplies the Hyper-V
 port.

 @module
 */

import { validateName, } from '../../config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';
import {
  createHyperVRunCommitPort,
  createHyperVRunCommitWindowsPort,
} from './run-commit-port.ts';

//region Operations

/**
 Runs one command line on an ephemeral machine under Hyper-V in a checkout of
 the caller's pushed commit, keeping no template between runs.

 Refuses before any machine is made when the worktree has uncommitted changes or
 the commit is not pushed. Streams the command's output unchanged, returns its
 exit code, brings back named result files and ends the machine, even when the
 command fails or the run is interrupted.

 @param host - host alias offering the hyper-v backend, or omitted for the one host that offers it

 @param image - `windows` for a Windows machine, omitted for Linux

 @param location - cloud-only option, refused for a Windows machine

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param name - worktree template name the run derives and locks on, or omitted for the name derived from the worktree path

 @param needs - needs only a virtual machine meets; accepted for the shared argument shape, refused for a Windows machine

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param pull - guest file paths to bring back to the caller's working folder

 @param quotaWaitSeconds - cloud-only option, refused for a Windows machine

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
  asNormalUser,
  commit,
  diskGiB,
  host,
  image,
  location,
  memoryGiB,
  addedNeeds,
  name,
  needs,
  prefix,
  pull = [],
  push = [],
  quietReport,
  quotaWaitSeconds,
  vcpus,
  writeMachineName,
  words,
}: {
  readonly asNormalUser?: boolean;
  readonly commit?: string;
  readonly diskGiB?: number;
  readonly host?: string;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly addedNeeds?: readonly string[];
  readonly name?: string;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly prefix?: string;
  readonly pull?: readonly string[];
  readonly push?: readonly string[];
  readonly quietReport?: boolean;
  readonly quotaWaitSeconds?: number;
  readonly vcpus?: number;
  readonly writeMachineName?: string;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly machineGone: boolean;
}> {
  if ((image !== undefined) && (image !== 'windows')) {
    throw new Error(`mvm run-commit does not support --image "${image}": leave out --image for a Linux machine, or use --image windows on --backend hyper-v`,);
  }
  if (image === 'windows') {
    /**
     Options that have no meaning for a Windows run-commit machine.
     */
    const meaningless = [
      ...((location === undefined) ? [] : ['--location']),
      ...((needs !== undefined) && (needs.length > 0) ? ['--needs-vm'] : []),
      ...((quotaWaitSeconds === undefined) ? [] : ['--quota-wait-seconds']),
    ];
    if (meaningless.length > 0) {
      throw new Error(`mvm run-commit --image windows has no meaning for ${meaningless.join(', ',)}: leave out ${meaningless.join(', ',)}`,);
    }
    /**
     The core's answer on a fresh Windows machine.
     */
    const outcome = await runCommitWithPorts({
      args: {
        ...(asNormalUser === undefined ? {} : { asNormalUser, }),
        ...(commit === undefined ? {} : { commit, }),
        ...(diskGiB === undefined ? {} : { diskGiB, }),
        image,
        ...(memoryGiB === undefined ? {} : { memoryGiB, }),
        ...(name === undefined ? {} : { name, }),
        ...(prefix === undefined ? {} : { prefix, }),
        pull,
        push,
        ...(quietReport === undefined ? {} : { quietReport, }),
        ...(vcpus === undefined ? {} : { vcpus, }),
        ...(writeMachineName === undefined ? {} : { writeMachineName, }),
        words,
      },
      attemptsFor: function hyperVWindowsAttempts() {
        return [{
          create: {
            ...(diskGiB === undefined ? {} : { diskGiB, }),
            ...(memoryGiB === undefined ? {} : { memoryGiB, }),
            ...(vcpus === undefined ? {} : { vcpus, }),
          },
          port: createHyperVRunCommitWindowsPort(host === undefined ? {} : { host, },),
          provider: 'hyper-v',
        },];
      },
      guestOs: 'windows',
      logName: hyperVRunCommit.name,
      validateName,
    },);
    return {
      exitCode: outcome.exitCode,
      machineGone: outcome.machineGone,
    };
  }
  /**
   The core's answer, naming hyper-v.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...(asNormalUser === undefined ? {} : { asNormalUser, }),
      ...(commit === undefined ? {} : { commit, }),
      ...(diskGiB === undefined ? {} : { diskGiB, }),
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
    attemptsFor: function hyperVAttempts() {
      return [{
        create: {
          ...(diskGiB === undefined ? {} : { diskGiB, }),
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
