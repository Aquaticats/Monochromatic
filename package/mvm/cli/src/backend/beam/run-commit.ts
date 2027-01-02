/**
 Running one command line on an ephemeral Beam machine in a checkout of the
 caller's pushed commit, with the worktree's prepared template cached between
 runs.

 The preflight, guest script, lock, teardown and exit status rules live in the
 provider-neutral core under `../run-commit/`; this module supplies the Beam
 port and keeps `beamRunCommit`'s answers and errors.

 @module
 */

import { beamRunCommitAttempt, } from './run-commit-port.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';
import { validateBeamName, } from './config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { RentalKind, } from '../rental-kind.ts';
import { refuseANeedTheProviderLacks, } from '../which-providers-meet-a-need.ts';
import { runCommitNeedsOf, } from '../run-commit/run-commit-work-needs.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import type { RunCommitAttemptsInput, } from '../run-commit/run-commit-plan.ts';

//region Operations

/**
 Builds the Beam attempts for one sized run.

 @param input - attempts input carrying the effective arguments

 @returns the single Beam attempt
 */
function beamAttempts(input: RunCommitAttemptsInput,): readonly RunCommitAttempt[] {
  /**
   Effective arguments for this attempt.
   */
  const { args: sizedArgs, } = input;
  return [beamRunCommitAttempt({
    ...(sizedArgs.memoryGiB === undefined ? {} : { memoryGiB: sizedArgs.memoryGiB, }),
    ...(sizedArgs.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: sizedArgs.quotaWaitSeconds, }),
    ...(sizedArgs.rental === undefined ? {} : { rental: sizedArgs.rental, }),
    ...(sizedArgs.vcpus === undefined ? {} : { vcpus: sizedArgs.vcpus, }),
  },),];
}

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

 @param needs - needs the job declared; one Beam's machines cannot meet is refused before anything is made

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
  const needsOfCall = await runCommitNeedsOf({
    ...(addedNeeds === undefined ? {} : { addedNeeds, }),
    root: process.cwd(),
    words,
  },);
  refuseANeedTheProviderLacks({
    needs: [
      ...(needs ?? []),
      ...(needsOfCall.needsDesktop ? ['desktop',] as const : []),
      ...(needsOfCall.needsQmlRuntime ? ['qml',] as const : []),
      ...(needsOfCall.reasons.pinnedTools.length > 0 ? ['pinned-tools',] as const : []),
    ],
    provider: 'beam',
  },);
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'beam',
  },);
  /**
   The core's answer, naming Beam.
   */
  const outcome = await runCommitWithPorts({
    args: {
      ...(againWhenTakenAway === undefined ? {} : { againWhenTakenAway, }),
      ...(asNormalUser === undefined ? {} : { asNormalUser, }),
      ...(commit === undefined ? {} : { commit, }),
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
    attemptsFor: beamAttempts,
    logName: beamRunCommit.name,
    recordedSize: {},
    validateName: validateBeamName,
  },);
  return {
    exitCode: outcome.exitCode,
    machineGone: outcome.machineGone,
  };
}

//endregion Operations
