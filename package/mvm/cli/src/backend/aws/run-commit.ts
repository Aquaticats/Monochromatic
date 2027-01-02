/**
 Running one command line on an ephemeral AWS machine in a checkout of the
 caller's pushed commit, starting a fresh machine each run and keeping no
 template.

 The preflight, guest script, lock, teardown and exit status rules live in the
 provider-neutral core under `../run-commit/`; this module supplies the AWS
 port.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { RentalKind, } from '../rental-kind.ts';
import {
  runCommitWithPorts,
} from '../run-commit/run-commit-core.ts';
import { validateAwsName, } from './machine-name.ts';
import { awsRunCommitAttempt, } from './run-commit-port.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import type { RunCommitAttemptsInput, } from '../run-commit/run-commit-plan.ts';

//region Operations

/**
 Builds the AWS attempts for one sized run.

 @param input - attempts input carrying the effective arguments

 @returns the single AWS attempt
 */
function awsAttempts(input: RunCommitAttemptsInput,): readonly RunCommitAttempt[] {
  /**
   Effective arguments for this attempt.
   */
  const {
    args: sizedArgs,
    lostPlace,
  } = input;
  return [
    awsRunCommitAttempt({
      ...((sizedArgs.diskGiB === undefined) ? {} : { diskGiB: sizedArgs.diskGiB, }),
      ...((lostPlace === undefined) ? {} : { lostPlace, }),
      ...((sizedArgs.location === undefined) ? {} : { location: sizedArgs.location, }),
      ...((sizedArgs.memoryGiB === undefined) ? {} : { memoryGiB: sizedArgs.memoryGiB, }),
      ...((sizedArgs.needs === undefined) ? {} : { needs: sizedArgs.needs, }),
      ...((sizedArgs.rental === undefined) ? {} : { rental: sizedArgs.rental, }),
      ...((sizedArgs.vcpus === undefined) ? {} : { vcpus: sizedArgs.vcpus, }),
    },),
  ];
}

/**
 Runs one command line on an ephemeral AWS machine in a checkout of the caller's
 pushed commit, keeping no template between runs.

 @param location - regions the create may search, separated by commas, or omitted for every enabled one

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param name - worktree template name the run derives and locks on, or omitted for the name derived from the worktree path

 @param needs - needs only a virtual machine meets; `kvm` picks an instance type whose guest has `/dev/kvm`

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param quotaWaitSeconds - accepted for the shared argument shape; AWS waits for no quota

 @param pull - guest file paths to bring back to the caller's working folder

 @param quietReport - whether to leave the run report lines off standard error

 @param vcpus - least virtual CPUs a fresh machine may have

 @param words - command line words after `--`

 @returns the command's exit code and whether its machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the name is busy, or a teardown failed

 @example
 ```ts
 const result = await awsRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function awsRunCommit({
  againWhenTakenAway,
  asNormalUser,
  commit,
  diskGiB,
  keepNoDisk,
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
  writeMachineName,
  rental,
  vcpus,
  words,
}: {
  readonly againWhenTakenAway?: boolean;
  readonly asNormalUser?: boolean;
  readonly commit?: string;
  readonly diskGiB?: number;
  readonly keepNoDisk?: boolean;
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
  readonly writeMachineName?: string;
  readonly rental?: RentalKind;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly machineGone: boolean;
}> {
  /**
   The core's answer, naming AWS.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...((againWhenTakenAway === undefined) ? {} : { againWhenTakenAway, }),
      ...((asNormalUser === undefined) ? {} : { asNormalUser, }),
      ...((commit === undefined) ? {} : { commit, }),
      ...((diskGiB === undefined) ? {} : { diskGiB, }),
      ...((keepNoDisk === undefined) ? {} : { keepNoDisk, }),
      ...((location === undefined) ? {} : { location, }),
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...(addedNeeds === undefined ? {} : { addedNeeds, }),
      ...((name === undefined) ? {} : { name, }),
      ...((needs === undefined) ? {} : { needs, }),
      ...((prefix === undefined) ? {} : { prefix, }),
      pull,
      push,
      ...((quietReport === undefined) ? {} : { quietReport, }),
      ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
      ...((writeMachineName === undefined) ? {} : { writeMachineName, }),
      ...((rental === undefined) ? {} : { rental, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
      words,
    },
    attemptsFor: awsAttempts,
    logName: 'awsRunCommit',
    recordedSize: {},
    validateName: validateAwsName,
  },);
  return {
    exitCode: outcome.exitCode,
    machineGone: outcome.machineGone,
  };
}

//endregion Operations
