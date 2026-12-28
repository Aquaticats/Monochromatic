/**
 Prints what the last release check that counts for a release found red. A run counts when its commit is contained in
 the release's commit; cancelled runs, runs whose verdict job was skipped, and red runs whose logs are gone are stepped
 over and counted in the same line. It never stops a preparation.

 @module
 */

/* oxlint-disable stylistic/chain-per-line, stylistic/no-mixed-operators, stylistic/import-per-line, stylistic/object-property-per-line, stylistic/type-property-per-line, stylistic/destructure-per-line, eslint/no-await-in-loop -- compact internal report helpers over short local values. */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { defaultWorkflow } from './constants.ts';
import { foundValue, type Lookup, missingValue } from './lookup.ts';
import { oneLine, redNamesOf } from './release-check-logs.ts';
import type { ReleaseCheckSpec } from './release-checks.ts';
import { movedForward } from './branch-api.ts';
import {
  type ArtifactReader,
  type Candidate,
  candidatesOf,
  commitsAfter,
  compareCommit,
  jobsOf,
  type LastCheckRunner,
  listRuns,
  verdictOf,
} from './release-check-runs.ts';
import type { RunJob } from './run-outcome.ts';
import type { DispatchedRun } from './run-results.ts';

/**
 Put skipped newer runs in words.

 @param skipped - counts by reason

 @returns suffix
 */
function skippedText(skipped: { readonly cancelled: number; readonly verdictSkipped: number; readonly logGone: number }): string {
  /**
   Suffix parts.
   */
  const parts: string[] = [];
  if (skipped.cancelled > 0) parts.push(`${String(skipped.cancelled)} newer ${skipped.cancelled === 1 ? 'run was' : 'runs were'} cancelled`);
  if (skipped.verdictSkipped > 0) parts.push(`${String(skipped.verdictSkipped)} newer ${skipped.verdictSkipped === 1 ? 'run had its' : 'runs had their'} verdict job skipped`);
  if (skipped.logGone > 0) parts.push(`${String(skipped.logGone)} newer ${skipped.logGone === 1 ? "run's log was" : "runs' logs were"} gone`);
  return parts.length === 0 ? '' : ` (${parts.join('; ')})`;
}

/**
 Put the commit count in words.

 @param count - count lookup

 @returns phrase
 */
function commitsText(count: Lookup<number>): string {
  if (!count.found) return `commits of this package after it not known (${oneLine(count.reason)})`;
  return count.value === 1 ? '1 commit of this package after it' : `${String(count.value)} commits of this package after it`;
}

/**
 Link GitHub gives a run.

 @param run - run

 @param repo - repository

 @returns link
 */
function linkOf({ run, repo }: { readonly run: DispatchedRun; readonly repo: string }): string {
  return run.htmlUrl === undefined || run.htmlUrl === '' ? `https://github.com/${repo}/actions/runs/${run.runId}` : run.htmlUrl;
}

/**
 Find and print each check's last counted run, never throwing.

 @param checks - reports to print

 @param root - repository root

 @param repo - repository owner/name

 @param targetCommit - commit the release is prepared from

 @param crateDirectory - crate path in the repository

 @param run - GitHub request runner

 @param readArtifact - artifact reader

 @param print - line printer

 @example
 ```ts
 await reportLastChecks({ checks, root: '/r', repo: 'o/r', targetCommit, crateDirectory: 'package/a', run, readArtifact, print: console.log });
 ```
 */
export async function reportLastChecks({
  checks,
  root,
  repo,
  targetCommit,
  crateDirectory,
  run,
  readArtifact,
  print,
}: {
  readonly checks: readonly ReleaseCheckSpec[];
  readonly root: string;
  readonly repo: string;
  readonly targetCommit: string;
  readonly crateDirectory: string;
  readonly run: LastCheckRunner;
  readonly readArtifact: ArtifactReader;
  readonly print: (line: string) => void;
}): Promise<void> {
  if (checks.length === 0)
    return;
  /**
   Jobs cache.
   */
  const jobsCache = new Map<string, Promise<Lookup<readonly RunJob[]>>>();
  /**
   cargoCell.
   */
  const cargoCell: { value?: Promise<Lookup<readonly DispatchedRun[]>> } = {};
  /**
   readCargoRuns.
   */
  /**
   Read cargo-publish runs once.

   @returns runs
   */
  function readCargoRuns(): Promise<Lookup<readonly DispatchedRun[]>> {
    /**
     read.
     */
    const read = cargoCell.value ?? listRuns({
      run,
      root,
      repo,
      workflow: defaultWorkflow,
    });
    cargoCell.value = read;
    return read;
  }
  for (const check of checks) {
    try {
      /**
       candidates.
       */
      const candidates = await candidatesOf({
        check,
        run,
        root,
        repo,
        cargoRuns: readCargoRuns,
        jobsCache,
      });
      if (!candidates.found) {
        print(`last ${check.name}: could not ask GitHub: ${oneLine(candidates.reason)}`);
        continue;
      }
      /**
       skipped.
       */
      const skipped = {
        cancelled: 0,
        verdictSkipped: 0,
        logGone: 0,
      };
      /**
       other.
       */
      const other: { value?: Candidate } = {};
      /**
       reported.
       */
      const reported = { done: false };
      for (const candidate of candidates.value) {
        /**
         comparison.
         */
        const comparison = await compareCommit({
          run,
          root,
          repo,
          checked: candidate.run.headSha,
          target: targetCommit,
        });
        if (!comparison.found) {
          print(`last ${check.name}: could not ask GitHub: ${oneLine(comparison.reason)}`);
          reported.done = true;
          break;
        }
        if (!movedForward(comparison.value)) {
          other.value ??= candidate;
          continue;
        }
        if (!candidate.called && candidate.run.conclusion === 'cancelled') {
          skipped.cancelled += 1;
          continue;
        }
        if (candidate.called
          && (candidate.run.conclusion === 'cancelled'
            || candidate.matchedJobs.some(function cancelledJob(job) {
              return job.conclusion === 'cancelled';
            }))) {
          skipped.cancelled += 1;
          continue;
        }
        /**
         jobs.
         */
        const jobs = candidate.called
          ? foundValue(candidate.matchedJobs)
          : await jobsOf({
            run,
            root,
            repo,
            runId: candidate.run.runId,
            cache: jobsCache,
          });
        if (!jobs.found) {
          print(`last ${check.name}: could not ask GitHub: ${oneLine(jobs.reason)}`);
          reported.done = true;
          break;
        }
        /**
         verdict.
         */
        const verdict = verdictOf({
          candidate,
          check,
          jobs: jobs.value,
        });
        if (verdict === 'skipped') {
          skipped.verdictSkipped += 1;
          continue;
        }
        /**
         link.
         */
        const link = linkOf({ run: candidate.run, repo });
        /**
         suffix.
         */
        const suffix = skippedText(skipped);
        if (verdict === 'green') {
          /**
           count.
           */
          const count = await commitsAfter({
            run,
            root,
            repo,
            target: targetCommit,
            checked: candidate.run,
            crateDirectory,
            comparison: comparison.value,
          });
          print(`last ${check.name}: commit ${candidate.run.headSha} at ${candidate.run.createdAt}, ${commitsText(count)}: nothing red; ${link}${suffix}`);
          reported.done = true;
          break;
        }
        /**
         names.
         */
        const names = await redNamesOf({
          check,
          candidate,
          jobs: jobs.value,
          run,
          root,
          repo,
          readArtifact,
        });
        if (!names.found) {
          skipped.logGone += 1;
          continue;
        }
        /**
         redCount.
         */
        const redCount = await commitsAfter({
          run,
          root,
          repo,
          target: targetCommit,
          checked: candidate.run,
          crateDirectory,
          comparison: comparison.value,
        });
        /**
         redTests.
         */
        const redTests = names.value.tests.length === 0 ? 'none named' : names.value.tests.join(', ');
        /**
         redStages.
         */
        const redStages = names.value.stages.length === 0 ? 'none named' : names.value.stages.join(', ');
        print(`last ${check.name}: commit ${candidate.run.headSha} at ${candidate.run.createdAt}, ${commitsText(redCount)}: red tests: ${redTests}; red stages: ${redStages}; ${link}${suffix}`);
        reported.done = true;
        break;
      }
      if (reported.done)
        continue;
      /**
       suffix.
       */
      const suffix = skippedText(skipped);
      if (candidates.value.length === 0)
        print(`last ${check.name}: no finished run at GitHub${suffix}`);
      else if (other.value !== undefined)
        print(`last ${check.name}: no finished run counts for commit ${targetCommit}; the newest run looked at another branch: ${linkOf({ run: other.value.run, repo })} (commit ${other.value.run.headSha} at ${other.value.run.createdAt})${suffix}`);
      else
        print(`last ${check.name}: no finished run counts for commit ${targetCommit}${suffix}`);
    }
    catch (error) {
      print(`last ${check.name}: could not ask GitHub: ${oneLine(caughtValueText(error))}`);
    }
  }
}
