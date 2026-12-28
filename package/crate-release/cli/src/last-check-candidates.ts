/**
 Finds the candidate finished runs of one release check, standalone or called inside a cargo-publish run, and reads
 the red test and stage names a red one keeps.

 @module
 */

import {
  jobMatches,
} from './last-check-github-answers.ts';
import type {
  CheckCandidate,
  GithubReader,
} from './last-check-github-reader.ts';
import {
  foundValue,
  type Lookup,
} from './lookup.ts';
import {
  parseGateFailures,
  parseNextestFailures,
  parseNextestSummary,
} from './release-check-logs.ts';
import type {
  ReleaseCheckSpec,
} from './release-checks.ts';

/**
 Find every finished candidate run of one check: its workflow's own runs and the cargo-publish runs holding its
 called jobs.

 @param reader - shared GitHub reader

 @param check - the check

 @returns the candidates, or why a GitHub answer was unusable

 @example
 ```ts
 findCandidates();
 ```
 */
export async function findCandidates({
  reader,
  check,
}: {
  readonly reader: GithubReader;
  readonly check: ReleaseCheckSpec;
}): Promise<Lookup<readonly CheckCandidate[]>> {
  /**
   Standalone runs of the check's workflow.
   */
  const standalone = await reader.listRuns(check.workflow);
  if (!standalone.found)
    return standalone;
  /**
   Cargo-publish runs that may hold called jobs of the check.
   */
  const cargo = await reader.cargoPublishRuns();
  if (!cargo.found)
    return cargo;
  /**
   Finished standalone runs.
   */
  const candidates: CheckCandidate[] = standalone.value
    .filter(function isFinished(run) {
      return run.status === 'completed';
    })
    .map(function standaloneCandidate(run) {
      return {
        run,
        called: false,
        jobs: [],
      };
    });
  for (const run of cargo.value) {
    if (run.status !== 'completed')
      continue;
    /**
     Jobs of this cargo-publish run.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the shared request bound is spent one run at a time and the first unfinished read ends the scan.
    const jobs = await reader.jobsOf(run.id);
    if (!jobs.found)
      return jobs;
    /**
     Jobs that belong to this check.
     */
    const matched = jobs.value
      .filter(function checkJob(job) {
        return jobMatches({
          names: check.calledJobNames,
          jobName: job.name,
        });
      });
    if (matched.length > 0)
      candidates.push({
        run,
        called: true,
        jobs: matched,
      });
  }
  return foundValue(candidates);
}

/**
 Read all red test and stage names of a red candidate, or say why a log is gone.

 @param reader - shared GitHub reader

 @param check - the check

 @param candidate - the red run

 @returns the names, or why a log is gone

 @example
 ```ts
 redNamesOf();
 ```
 */
export async function redNamesOf({
  reader,
  check,
  candidate,
}: {
  readonly reader: GithubReader;
  readonly check: ReleaseCheckSpec;
  readonly candidate: CheckCandidate;
}): Promise<Lookup<{
  readonly tests: readonly string[];
  readonly stages: readonly string[];
}>> {
  /**
   Test names collected so far.
   */
  const tests: string[] = [];
  /**
   Stage names collected so far.
   */
  const stages: string[] = [];
  /**
   Summary texts collected so far.
   */
  const summaries: string[] = [];
  for (const source of check.sources) {
    /**
     Text of this source.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- sources are read in declared order so names keep that order and a gone log stops the scan.
    const text = await reader.sourceText({
      source,
      run: candidate,
    });
    if (!text.found)
      return text;
    if (source.kind === 'gateLog') {
      /**
       Gate names.
       */
      const gate = parseGateFailures(text.value);
      for (const test of gate.tests) {
        if (!tests.includes(test))
          tests.push(test);
      }
      for (const stage of gate.stages) {
        if (!stages.includes(stage))
          stages.push(stage);
      }
    }
    else {
      for (const test of parseNextestFailures(text.value)) {
        if (!tests.includes(test))
          tests.push(test);
      }
      /**
       Summary line of this nextest log.
       */
      const summary = parseNextestSummary(text.value);
      if ((summary !== '') && (!summaries.includes(summary)))
        summaries.push(summary);
    }
  }
  if ((tests.length === 0) && (stages.length === 0)
    && (summaries.length > 0))
    stages.push(...summaries.map(function summaryText(summary) {
      return `Summary: ${summary}`;
    }));
  return foundValue({
    tests,
    stages,
  });
}
