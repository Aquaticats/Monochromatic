/**
 Runs pass 1 of a two-pass campaign and records its exit status.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import { openAttempt } from './campaign-attempt.ts';
import { executePass } from './campaign-container.ts';
import type { CampaignDefinition } from './campaign-definition.ts';
import {
  evidenceJson,
  exitRecord,
} from './campaign-files.ts';
import {
  readScoredNames,
  scoredCount,
  type ScoredNames,
} from './campaign-ledger.ts';
import {
  composeReport,
  cumulativeStatus,
  plannedMutantCount,
} from './campaign-report.ts';
import {
  missedExitStatus,
  timeoutExitStatus,
} from './constants.ts';
import { isRecord } from './fs-guards.ts';

/**
 Exit statuses with which cargo-mutants finishes scoring every mutant it was given: all caught, some missed, some timed out.
 */
const finishedStatuses: ReadonlySet<number> = new Set([
  0,
  missedExitStatus,
  timeoutExitStatus,
]);

/**
 Status recorded for a pass that exited as if it had finished but did not score every mutant it listed.
 */
const unfinishedPassStatus = 1;

/**
 What one pass leaves for the next.
 */
type PassOutcome = {
  /**
   Names the pass has scored, over all its attempts.
   */
  readonly names: ScoredNames;
  /**
   Number of the attempt that ran in this invocation, absent when the pass was already finished.
   */
  readonly attempt?: number;
  /**
   Why the pass cannot lead to the next, absent when it finished.
   */
  readonly failure?: {
    readonly status: number;
    readonly signal: string;
  };
};

/**
 Check whether the last record of a pass names a finishing status.

 @param evidence - the pass's evidence directory

 @returns true when `exit.json` is complete JSON whose status is one of the finishing statuses

 @example
 ```ts
 await recordsFinishingStatus('/e/native-mutation-0123456789ab/pass-1');
 ```
 */
async function recordsFinishingStatus(evidence: string): Promise<boolean> {
  try {
    /**
     The parsed record.
     */
    const parsed: unknown = JSON.parse(await readFile(
      join(
        evidence,
        'exit.json',
      ),
      'utf8',
    ));
    return isRecord(parsed) && finishedStatuses.has(Number(parsed.status));
  }
  catch (error) {
    // No record yet, or a kill tore it: the pass did not finish.
    console.error(`No complete exit.json in ${evidence}: ${String(error)}`);
    return false;
  }
}

/**
 Check whether pass 1 finished in an earlier invocation.

 It finished when its last `exit.json` records a finishing status and its attempts scored every mutant the first attempt
 listed. A pass cut off by a kill, a reboot or a stop has no such record or fewer scored mutants, and runs again.

 @param passOneEvidence - pass 1's evidence directory

 @returns true when running pass 1 again would score nothing

 @example
 ```ts
 await passOneFinished('/e/native-mutation-0123456789ab/pass-1');
 ```
 */
async function passOneFinished(passOneEvidence: string): Promise<boolean> {
  if (!await recordsFinishingStatus(passOneEvidence))
    return false;
  /**
   Mutants the first attempt listed, as the only element, or none when the list is unknown.
   */
  const [planned] = await plannedMutantCount(passOneEvidence);
  return (planned !== undefined) && (scoredCount(await readScoredNames(passOneEvidence)) >= planned);
}

/**
 Run pass 1 unless an earlier invocation finished it.

 @param definition - the product's names, limits, command and hooks

 @param contextPath - throwaway build context directory

 @param baseImage - full content-addressed ID of the tested image

 @param containerCommand - the pass-1 command the container runs, with its baseline setting applied

 @param baselineProof - the product's proof that the image passed the whole suite, when the baseline is skipped

 @param containerName - the name of pass 1's container

 @param passOneEvidence - pass 1's evidence directory

 @returns the names pass 1 scored and, when it cannot lead to pass 2, why

 @example
 ```ts
 await runPassOne({ definition, contextPath, baseImage, containerCommand, containerName, passOneEvidence });
 ```
 */
export async function runPassOne({
  definition,
  contextPath,
  baseImage,
  containerCommand,
  baselineProof,
  containerName,
  passOneEvidence,
}: {
  readonly definition: CampaignDefinition;
  readonly contextPath: string;
  readonly baseImage: string;
  readonly containerCommand: readonly string[];
  readonly baselineProof?: string;
  readonly containerName: string;
  readonly passOneEvidence: string;
}): Promise<PassOutcome> {
  if (await passOneFinished(passOneEvidence)) {
    console.log('Pass 1: finished by an earlier run; it scores nothing again.');
    return { names: await readScoredNames(passOneEvidence) };
  }
  /**
   The attempt of pass 1 that this invocation runs.
   */
  const attempt = await openAttempt({ evidence: passOneEvidence });
  /**
   How the container ended.
   */
  const result = await executePass({
    definition,
    contextPath,
    baseImage,
    ...(baselineProof === undefined ? {} : { baselineProof }),
    command: containerCommand,
    attempt: {
      evidence: passOneEvidence,
      reportDirectory: attempt.reportDirectory,
      seededMutants: attempt.seededMutants,
    },
    containerName,
    pass: 1,
  });
  // Preserve evidence even when missed mutants correctly make the pass nonzero.
  /**
   Names pass 1 has scored, composed from all its attempts.
   */
  const names = await composeReport({ evidence: passOneEvidence });
  /**
   Mutants the first attempt listed, as the only element, or none when the list is unknown.
   */
  const [planned] = await plannedMutantCount(passOneEvidence);
  /**
   Exit status of pass 1 as a whole.
   */
  const status = cumulativeStatus({
    attemptStatus: result.status,
    names,
  });
  /**
   Whether pass 1 scored every mutant it listed.
   */
  const finished = finishedStatuses.has(status)
    && (planned !== undefined)
    && (scoredCount(names) >= planned);
  /**
   Status to record: the finishing one, or the failing one.
   */
  const recorded = (finished || (!finishedStatuses.has(status))) ? status : unfinishedPassStatus;
  await writeFile(
    join(
      passOneEvidence,
      'exit.json',
    ),
    evidenceJson(exitRecord({
      status: recorded,
      signal: result.signal === '' ? undefined : result.signal,
      reportCopied: true,
      attempt: attempt.number,
      skippedMutants: attempt.seededMutants,
    })),
  );
  return {
    names,
    attempt: attempt.number,
    ...(finished ? {} : {
      failure: {
        status: recorded,
        signal: result.signal,
      },
    }),
  };
}
