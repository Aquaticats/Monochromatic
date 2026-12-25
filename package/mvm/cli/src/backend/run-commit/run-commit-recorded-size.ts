/**
 Applying the recorded size choice to one `run-commit` call's arguments before
 any provider attempt reads them.

 @module
 */

import type { RunJob, } from '../run-report/job.ts';
import { runCommitJobOf, } from './run-commit-report.ts';
import { chooseSizeForJobFromRunRecords, } from '../run-report/recorded-size-choice.ts';
import type { ProviderSize, } from '../run-report/run-size-choice-types.ts';
import type { RunCommitArguments, } from './run-commit-plan.ts';

//region Choice

/**
 Said by a provider that rents a virtual machine: a run without a size takes one
 from the job's records, held to the sizes the provider offers when it can list
 them.
 */
export type RecordedSizeReader = {
  readonly providerSizesOf?: () => Promise<readonly ProviderSize[]>;
};

/**
 Names the job of one run-commit call defensively and answers the arguments
 provider attempts read.

 @param args - arguments the caller gave

 @param commit - full commit the run checked out

 @param cwd - worktree folder the run started in

 @param knownRemoteUrl - anonymous remote URL the run already resolved

 @param temporaryNames - temporary machine names of this run

 @param words - caller's command words

 @param recordedSize - present when this provider rents a virtual machine, with its size reader

 @returns the job identity when named, and the arguments attempts should read

 @example
 ```ts
 const sized = await runCommitJobAndArgs({ args: { words: ['true'] }, commit, cwd: root, knownRemoteUrl: url, temporaryNames: [name], words: ['true'] });
 ```
 */
export async function runCommitJobAndArgs({
  args,
  commit,
  cwd,
  knownRemoteUrl,
  recordedSize,
  temporaryNames,
  words,
}: {
  readonly args: RunCommitArguments;
  readonly commit: string;
  readonly cwd: string;
  readonly knownRemoteUrl: string;
  readonly recordedSize?: RecordedSizeReader;
  readonly temporaryNames: readonly string[];
  readonly words: readonly string[];
},): Promise<{
  readonly job?: RunJob;
  readonly args: RunCommitArguments;
}> {
  /**
   Job identity the run's record belongs to, absent when it cannot be derived
   without failing the run.
   */
  const { job, } = await runCommitJobOf({
    commit,
    cwd,
    knownRemoteUrl,
    temporaryNames,
    words,
  },);
  /**
   Arguments every attempt reads: the recorded choice's numbers when the caller
   named neither and this provider rents a virtual machine, else the caller's.
   */
  const sizedArgs = await runCommitArgsWithRecordedSize({
    args,
    ...((job === undefined) ? {} : { job, }),
    ...((recordedSize === undefined) ? {} : { recordedSize, }),
  },);
  return {
    ...((job === undefined) ? {} : { job, }),
    args: sizedArgs,
  };
}

/**
 Answers the arguments provider attempts read: the recorded choice's numbers
 when the caller named neither and this provider rents a virtual machine, else
 the caller's own.

 @param args - arguments the caller gave

 @param job - job identity the records are keyed by, absent when naming it failed

 @param recordedSize - present when this provider rents a virtual machine, with its size reader

 @returns the arguments attempts should read

 @example
 ```ts
 const effective = await runCommitArgsWithRecordedSize({ args: { words: ['true'] }, recordedSize: {} });
 ```
 */
export async function runCommitArgsWithRecordedSize({
  args,
  job,
  recordedSize,
}: {
  readonly args: RunCommitArguments;
  readonly job?: RunJob;
  readonly recordedSize?: RecordedSizeReader;
},): Promise<RunCommitArguments> {
  if ((recordedSize === undefined)
    || (args.vcpus !== undefined)
    || (args.memoryGiB !== undefined))
    return args;
  /**
   Chosen size and its line.
   */
  const choice = await chooseSizeForJobFromRunRecords({
    ...((job === undefined) ? {} : { job, }),
    ...((recordedSize.providerSizesOf === undefined)
      ? {}
      : { providerSizesOf: recordedSize.providerSizesOf, }),
  },);
  process.stderr
    .write(`${choice.line}\n`,);
  return {
    ...args,
    memoryGiB: choice.memoryGiB,
    vcpus: choice.vcpus,
  };
}

//endregion Choice
