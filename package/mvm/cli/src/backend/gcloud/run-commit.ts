/**
 Running one command line on an ephemeral Google Cloud machine in a checkout of
 the caller's pushed commit, keeping the worktree's kept boot disk between runs.

 The preflight, guest script, lock, teardown and exit status rules live in the
 provider-neutral core under `../run-commit/`; this module supplies the Google
 Cloud port.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { RentalKind, } from '../rental-kind.ts';
import {
  runCommitWithPorts,
} from '../run-commit/run-commit-core.ts';
import {
  gcloudRunCommitAttempt,
} from './run-commit-port.ts';
import { validateGcloudName, } from './config.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import { resolveGcloudProject, } from './runner.ts';
import { resolveGcloudZones, } from './zones.ts';
import type { ProviderSize, } from '../run-report/run-size-choice-types.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import type { RunCommitAttemptsInput, } from '../run-commit/run-commit-plan.ts';

/**
 Reads the sizes Google Cloud offers in every zone it lists, for clamping a
 recorded size choice to the provider's own catalogue.

 @returns offered sizes, or the fallback empty list when the catalogue cannot be read
 */
async function gcloudOfferedSizes(): Promise<readonly ProviderSize[]> {
  /**
   Project the machine types are read in.
   */
  const project = await resolveGcloudProject();
  /**
   Zones whose offered machine types are read.
   */
  const zones = await resolveGcloudZones({ project, },);
  return (await gcloudMachineTypes({
    project,
    wanted: [],
    zones,
  },))
    .map(function sizeOf(type,) {
      return {
        memoryGiB: type.memoryGiB,
        vcpus: type.vcpus,
      };
    },);
}

/**
 Builds the Google Cloud attempts for one sized run.

 @param input - attempts input carrying the effective arguments

 @returns the single Google Cloud attempt
 */
function gcloudAttempts(input: RunCommitAttemptsInput,): readonly RunCommitAttempt[] {
  /**
   Effective arguments for this attempt.
   */
  const {
    args: sizedArgs,
    lostPlace,
  } = input;
  return [
    gcloudRunCommitAttempt({
      ...(sizedArgs.diskGiB === undefined ? {} : { diskGiB: sizedArgs.diskGiB, }),
      ...(lostPlace === undefined ? {} : { lostPlace, }),
      ...(sizedArgs.memoryGiB === undefined ? {} : { memoryGiB: sizedArgs.memoryGiB, }),
      ...(sizedArgs.needs === undefined ? {} : { needs: sizedArgs.needs, }),
      ...(sizedArgs.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: sizedArgs.quotaWaitSeconds, }),
      ...(sizedArgs.rental === undefined ? {} : { rental: sizedArgs.rental, }),
      ...(sizedArgs.vcpus === undefined ? {} : { vcpus: sizedArgs.vcpus, }),
    },),
  ];
}

//region Operations

/**
 Runs one command line on an ephemeral Google Cloud machine in a checkout of the
 caller's pushed commit, keeping the worktree's kept disk between runs.

 @param name - name of the worktree's kept disk, or omitted for the name derived from the worktree path

 @param prefix - two-letter prefix for the ephemeral machine and derived template name

 @param vcpus - least virtual CPUs a fresh machine may have

 @param memoryGiB - least memory a fresh machine may have, in gibibytes

 @param needs - needs only a virtual machine meets; `kvm` picks a machine type whose guest has `/dev/kvm`

 @param quotaWaitSeconds - longest a quota wait may last, in seconds, or omitted for no deadline

 @param pull - guest file paths to bring back to the caller's working folder

 @param words - command line words after `--`

 @returns the command's exit code and whether its machine is confirmed gone

 @throws Error when the worktree cannot run, the machine cannot be made, the command cannot start, the template is busy, or a teardown failed

 @example
 ```ts
 const result = await gcloudRunCommit({ words: ['uname', '-a'] });
 ```
 */
export async function gcloudRunCommit({
  againWhenTakenAway,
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
   The core's answer, naming Google Cloud.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...(againWhenTakenAway === undefined ? {} : { againWhenTakenAway, }),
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
      ...(quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds, }),
      ...(writeMachineName === undefined ? {} : { writeMachineName, }),
      ...(rental === undefined ? {} : { rental, }),
      ...(vcpus === undefined ? {} : { vcpus, }),
      words,
    },
    attemptsFor: gcloudAttempts,
    logName: 'gcloudRunCommit',
    recordedSize: { providerSizesOf: gcloudOfferedSizes, },
    validateName: validateGcloudName,
  },);
  return {
    exitCode: outcome.exitCode,
    machineGone: outcome.machineGone,
  };
}

//endregion Operations
