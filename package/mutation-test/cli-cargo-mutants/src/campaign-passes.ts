import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  openAttempt,
  openCampaign,
} from './campaign-attempt.ts';
import { executePass } from './campaign-container.ts';
import type { CampaignDefinition } from './campaign-definition.ts';
import {
  campaignFailureMessage,
  evidenceJson,
  exitRecord,
  skipBaselineArguments,
} from './campaign-files.ts';
import { runPassOne } from './campaign-pass-one.ts';
import {
  readScoredNames,
  scoredCount,
  type ScoredNames,
} from './campaign-ledger.ts';
import {
  composeReport,
  cumulativeStatus,
} from './campaign-report.ts';
import { CargoMutantsToolingError } from './error.ts';
import type { PodmanResult } from './podman.ts';

/**
 Directory below the campaign's evidence directory that holds pass 1.
 */
export const passOneDirectoryName = 'pass-1';

/**
 What pass 2 did in this invocation, absent fields when it did not run.
 */
type PassTwoOutcome = {
  readonly result?: PodmanResult;
  readonly attempt?: {
    readonly number: number;
    readonly seededMutants: number;
  };
};

/**
 Run pass 2: the whole suite on the mutants pass 1 missed or timed out, handed pass 1's other mutants as names to leave out.

 @param definition - the product's names, limits, command and hooks

 @param contextPath - throwaway build context directory

 @param baseImage - full content-addressed ID of the tested image

 @param containerCommand - the pass-2 command the container runs, with its baseline setting applied

 @param baselineProof - the product's proof that the image passed the whole suite, when the baseline is skipped

 @param key - the campaign's key, which names pass 2's container

 @param evidence - the campaign's evidence directory

 @param passOneNames - the names pass 1 scored

 @returns how the container ended and which attempt ran

 @example
 ```ts
 await runPassTwo({ definition, contextPath, baseImage, containerCommand, key, evidence, passOneNames });
 ```
 */
async function runPassTwo({
  definition,
  contextPath,
  baseImage,
  containerCommand,
  baselineProof,
  key,
  evidence,
  passOneNames,
}: {
  readonly definition: CampaignDefinition;
  readonly contextPath: string;
  readonly baseImage: string;
  readonly containerCommand: readonly string[];
  readonly baselineProof?: string;
  readonly key: string;
  readonly evidence: string;
  readonly passOneNames: ScoredNames;
}): Promise<Required<PassTwoOutcome>> {
  /**
   The pass-2 attempt, which leaves out what pass 1 caught or found unviable and what pass 2 scored before.
   */
  const attempt = await openAttempt({
    evidence,
    inherited: {
      caught: passOneNames.caught,
      missed: [],
      timeout: [],
      unviable: passOneNames.unviable,
    },
  });
  return {
    attempt,
    result: await executePass({
      definition,
      contextPath,
      baseImage,
      ...(baselineProof === undefined ? {} : { baselineProof }),
      command: containerCommand,
      attempt: {
        evidence,
        reportDirectory: attempt.reportDirectory,
        seededMutants: attempt.seededMutants,
      },
      containerName: `cargo-mutants-${key}`,
      pass: 2,
    }),
  };
}

/**
 Run a campaign in two passes and keep one report.

 Pass 1 runs `definition.passOne.command` in the `pass-1` directory of the campaign's evidence directory, as an ordinary
 resumable campaign of its own. When it has scored every mutant, pass 2 runs `definition.command` in the evidence
 directory itself, handed pass 1's caught and unviable mutants as names to leave out (the same `previously_caught.txt`
 seed a resume uses), so it scores exactly the mutants pass 1 missed or timed out, once each. The report in
 `mutants.out` is pass 1's with every mutant pass 2 scored replaced by pass 2's result, and the exit status follows that
 report.

 The campaign's key hashes the image, `definition.command` and `definition.keyParts` (when a product gives any), so it is
 the key a one-pass campaign of the same files and conditions has, and a different test selection in pass 1 (a changed source tree, say) does not start the campaign over: a
 mutant caught by any subset of the tests is caught.

 @param definition - the product's names, limits, command and hooks; `passOne` must be present

 @param contextPath - throwaway build context directory

 @param baseImage - full content-addressed ID of the tested image

 @param baselineProof - the product's proof that the image passed the whole suite, or nothing

 @throws CargoMutantsToolingError when a pass ends without scoring every mutant it listed, or the campaign ends with
 missed or timed-out mutants

 @example
 ```ts
 await runTwoPasses({ definition, contextPath, baseImage });
 ```
 */
export async function runTwoPasses({
  definition,
  contextPath,
  baseImage,
  baselineProof,
}: {
  readonly definition: CampaignDefinition;
  readonly contextPath: string;
  readonly baseImage: string;
  readonly baselineProof?: string;
}): Promise<void> {
  if (definition.passOne === undefined)
    throw new CargoMutantsToolingError('runTwoPasses needs a pass-1 command in the campaign definition.');
  /**
   Applies the baseline decision to a pass's command.

   @param command - the pass's command with its baseline run

   @returns the command the container runs
   */
  function withBaseline(command: readonly string[]): readonly string[] {
    return baselineProof === undefined ? command : skipBaselineArguments(command);
  }
  /**
   The campaign's evidence directory and the right to run it, held through both passes.
   */
  await using campaign = await openCampaign({
    evidenceRoot: definition.evidenceRoot,
    evidencePrefix: definition.evidencePrefix,
    baseImage,
    command: definition.command,
    ...(definition.keyParts === undefined ? {} : { keyParts: definition.keyParts }),
    passes: 2,
  });
  /**
   Pass 1's evidence directory.
   */
  const passOneEvidence = join(
    campaign.evidence,
    passOneDirectoryName,
  );
  await mkdir(
    passOneEvidence,
    { recursive: true },
  );
  /**
   What pass 1 left.
   */
  const one = await runPassOne({
    definition,
    contextPath,
    baseImage,
    containerCommand: withBaseline(definition.passOne
      .command),
    ...(baselineProof === undefined ? {} : { baselineProof }),
    containerName: `cargo-mutants-${campaign.key}-${passOneDirectoryName}`,
    passOneEvidence,
  });
  /**
   Mutants pass 1 missed or timed out, which pass 2 scores.
   */
  const survivors = [
    ...one.names
      .missed,
    ...one.names
      .timeout
  ];
  /**
   Every mutant pass 2 scored in earlier invocations.
   */
  const twoBefore = await readScoredNames(campaign.evidence);
  /**
   Names pass 2 has scored.
   */
  const twoScored = new Set([
    ...twoBefore.caught,
    ...twoBefore.missed,
    ...twoBefore.timeout,
    ...twoBefore.unviable,
  ]);
  /**
   Survivors no pass-2 attempt has scored yet, none when pass 1 did not finish.
   */
  const unscored = one.failure === undefined ? survivors.filter(function isUnscored(name) {
    return !twoScored.has(name);
  }) : [];
  console.log(`Pass 1: ${scoredCount(one.names)} mutants scored, ${survivors.length} missed or timed out; pass 2 scores ${unscored.length} of them with the whole suite.`);
  /**
   What pass 2 did; nothing when there was nothing to score or pass 1 did not finish.
   */
  const two: PassTwoOutcome = unscored.length === 0 ? {} : await runPassTwo({
    definition,
    contextPath,
    baseImage,
    containerCommand: withBaseline(definition.command),
    ...(baselineProof === undefined ? {} : { baselineProof }),
    key: campaign.key,
    evidence: campaign.evidence,
    passOneNames: one.names,
  });
  // Preserve evidence even when missed mutants correctly make the campaign nonzero.
  /**
   Names of the whole campaign: pass 1's, each replaced by pass 2's where pass 2 scored the mutant.
   */
  const names = await composeReport({
    evidence: campaign.evidence,
    earlier: passOneEvidence,
  });
  /**
   Exit status of the whole campaign.
   */
  const status = one.failure === undefined
    ? cumulativeStatus({
      attemptStatus: two.result
        ?.status
        ?? 0,
      names,
    })
    : one.failure
      .status;
  /**
   Signal that ended the last container, absent when none ended it.
   */
  const signal = two.result
    ?.signal
    ?? one.failure
      ?.signal
    ?? '';
  await writeFile(
    join(
      campaign.evidence,
      'exit.json',
    ),
    evidenceJson(exitRecord({
      status,
      signal: signal === '' ? undefined : signal,
      reportCopied: true,
      ...(two.attempt === undefined ? {} : {
        attempt: two.attempt
          .number,
        skippedMutants: two.attempt
          .seededMutants,
      }),
      passes: {
        passOne: {
          finished: one.failure === undefined,
          attempt: one.attempt ?? null,
          scored: scoredCount(one.names),
          survivors: survivors.length,
        },
        passTwo: {
          ran: two.result !== undefined,
          unscoredSurvivors: one.failure === undefined ? unscored.length : null,
        },
      },
    })),
  );
  if (status !== 0) {
    throw new CargoMutantsToolingError(one.failure === undefined
      ? campaignFailureMessage({
        status,
        reportCopied: true,
        evidence: campaign.evidence,
      })
      : `Pass 1 of the mutation campaign did not finish (status ${status}); ${campaignFailureMessage({
        status,
        reportCopied: true,
        evidence: passOneEvidence,
      })}`);
  }
  await definition.afterReport?.(campaign.evidence);
}
