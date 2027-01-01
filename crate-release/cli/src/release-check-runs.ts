/* oxlint-disable tsdoc/require-example, stylistic/chain-per-line, stylistic/no-mixed-operators, stylistic/argument-per-line, stylistic/param-per-line, stylistic/import-per-line, eslint/no-await-in-loop, stylistic/destructure-per-line, stylistic/type-property-per-line, stylistic/object-property-per-line -- compact internal GitHub readers over the package's builders and parsers. */
/**
 GitHub reads and verdict selection of the release check report.

 @module
 */

import {
  buildCompareArguments,
  buildPathCommitsArguments,
  commitsAskedPerRequest,
  movedForward,
  parseBranchComparison,
  parseCommitsPage,
  type BranchComparison,
} from './branch-api.ts';
import {
  defaultRunListLimit,
  defaultWorkflow,
  ghProgram,
} from './constants.ts';
import { failureReason } from './follow-run.ts';
import { foundValue, type Lookup, missingValue } from './lookup.ts';
import type { ReleaseCheckSpec } from './release-checks.ts';
import {
  parseJobsPage,
  parseRunJobs,
  passingConclusions,
  type RunJob,
} from './run-outcome.ts';
import {
  buildRunJobsArguments,
  buildRunListArguments,
} from './run-request-arguments.ts';
import {
  type DispatchedRun,
  parseDispatchedRuns,
} from './run-results.ts';
import type { ProgramCall, ProgramResult } from './run-program.ts';

/**

 Runs one GitHub request.

 */
export type LastCheckRunner = (call: ProgramCall) => Promise<ProgramResult>;
/**
 Reads one artifact file.
 */
export type ArtifactReader = (input: { readonly runId: string; readonly artifact: string; readonly file: string }) => Promise<Lookup<string>>;
/**
 One finished candidate run.
 */
export type Candidate = { readonly run: DispatchedRun; readonly called: boolean; readonly matchedJobs: readonly RunJob[] };

/**

 Whether a job name matches one of the names.

 @param names - exact names or prefixes

 @param jobName - job name

 @returns true when it matches
 */
export function matchesJob({ names, jobName }: { readonly names: readonly string[]; readonly jobName: string }): boolean {
  return names.some(function startsWithName(name) {
    return jobName === name || jobName.startsWith(name);
  });
}

/**
 listRuns.

 @returns the result
 */
export async function listRuns({
  run,
  root,
  repo,
  workflow,
}: {
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly workflow: string;
}): Promise<Lookup<readonly DispatchedRun[]>> {
  /**
   result.
   */
  const result = await run({
    program: ghProgram,
    args: buildRunListArguments({
      workflow,
      limit: defaultRunListLimit,
      repo,
    }),
    cwd: root,
  });
  if (result.status !== 0)
    return missingValue(failureReason(result));
  /**
   parsed.

   @returns the result
   */
  const parsed = parseDispatchedRuns(result.stdout);
  return parsed.found ? foundValue([...parsed.value.runs].toReversed()) : parsed;
}

/**
 jobsOf.

 @returns the result
 */
export async function jobsOf({
  run,
  root,
  repo,
  runId,
  cache,
}: {
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly runId: string;
  readonly cache: Map<string, Promise<Lookup<readonly RunJob[]>>>;
}): Promise<Lookup<readonly RunJob[]>> {
  /**
   known.

   @param page - input

   @param read - input

   @returns the result
   */
  const known = cache.get(runId);
  if (known !== undefined)
    return await known;
  /**
   readPage.

   @param page - input

   @param read - input

   @returns the result
   */
  async function readPage({ page, read }: { readonly page: number; readonly read: readonly unknown[] }): Promise<Lookup<readonly unknown[]>> {
    /**
     result.
     */
    const result = await run({
      program: ghProgram,
      args: buildRunJobsArguments({
        runId,
        page,
        repo,
      }),
      cwd: root,
    });
    if (result.status !== 0)
      return missingValue(failureReason(result));
    /**
     listed.
     */
    const listed = parseJobsPage(result.stdout);
    if (!listed.found)
      return listed;
    /**
     jobs.
     */
    const jobs = [
      ...read,
      ...listed.value.jobs,
    ];
    if (jobs.length >= listed.value.total || listed.value.jobs.length === 0)
      return foundValue(jobs);
    return await readPage({ page: page + 1, read: jobs });
  }
  /**
   read.

   @returns the result
   */
  const read = (async function readJobs(): Promise<Lookup<readonly RunJob[]>> {
    /**
     raw.
     */
    const raw = await readPage({ page: 1, read: [] });
    return raw.found ? foundValue(parseRunJobs(raw.value)) : raw;
  })();
  cache.set(runId, read);
  return await read;
}

/**
 candidatesOf.

 @returns the result
 */
export async function candidatesOf({
  check,
  run,
  root,
  repo,
  cargoRuns,
  jobsCache,
}: {
  readonly check: ReleaseCheckSpec;
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly cargoRuns: () => Promise<Lookup<readonly DispatchedRun[]>>;
  readonly jobsCache: Map<string, Promise<Lookup<readonly RunJob[]>>>;
}): Promise<Lookup<readonly Candidate[]>> {
  /**
   standalone.
   */
  const standalone = await listRuns({
    run,
    root,
    repo,
    workflow: check.workflow,
  });
  if (!standalone.found)
    return standalone;
  /**
   cargo.
   */
  const cargo = await cargoRuns();
  if (!cargo.found)
    return cargo;
  /**
   candidates.
   */
  const candidates: Candidate[] = standalone.value
    .filter(function isFinished(entry) {
      return entry.status === 'completed';
    })
    .map(function standaloneCandidate(entry) {
      return {
        run: entry,
        called: false,
        matchedJobs: [],
      };
    });
  for (const entry of cargo.value) {
    if (entry.status !== 'completed')
      continue;
    /**
     jobs.
     */
    const jobs = await jobsOf({
      run,
      root,
      repo,
      runId: entry.runId,
      cache: jobsCache,
    });
    if (!jobs.found)
      return jobs;
    /**
     matchedJobs.

     @returns the result
     */
    const matchedJobs = jobs.value.filter(function checkJob(job) {
      return matchesJob({ names: check.calledJobNames, jobName: job.name });
    });
    if (matchedJobs.length > 0)
      candidates.push({
        run: entry,
        called: true,
        matchedJobs,
      });
  }
  return foundValue(candidates.toSorted(function newestFirst(first, second) {
    return Date.parse(second.run.createdAt) - Date.parse(first.run.createdAt);
  }));
}

/**
 compareCommit.

 @returns the result
 */
export async function compareCommit({
  run,
  root,
  repo,
  checked,
  target,
}: {
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly checked: string;
  readonly target: string;
}): Promise<Lookup<BranchComparison>> {
  /**
   result.

   @returns the result
   */
  const result = await run({
    program: ghProgram,
    args: buildCompareArguments({
      repo,
      base: checked,
      head: target,
    }),
    cwd: root,
  });
  return result.status === 0 ? parseBranchComparison(result.stdout) : missingValue(failureReason(result));
}

/**
 commitsAfter.

 @returns the result
 */
export async function commitsAfter({
  run,
  root,
  repo,
  target,
  checked,
  crateDirectory,
  comparison,
}: {
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly target: string;
  readonly checked: DispatchedRun;
  readonly crateDirectory: string;
  readonly comparison: BranchComparison;
}): Promise<Lookup<number>> {
  if (comparison.status === 'identical')
    return foundValue(0);
  /**
   total.
   */
  const total = { count: 0 };
  for (let page = 1; ; page += 1) {
    /**
     result.
     */
    const result = await run({
      program: ghProgram,
      args: buildPathCommitsArguments({
        repo,
        sha: target,
        path: crateDirectory,
        since: checked.createdAt,
        page,
      }),
      cwd: root,
    });
    if (result.status !== 0)
      return missingValue(failureReason(result));
    /**
     count.

     @returns the result

     @returns the result
     */
    const count = parseCommitsPage(result.stdout);
    if (!count.found)
      return count;
    total.count += count.value;
    if (count.value < commitsAskedPerRequest)
      return foundValue(total.count);
  }
}

/**
 Decide a candidate verdict.

 @returns green, red, cancelled or skipped
 */
export function verdictOf({
  candidate,
  check,
  jobs,
}: {
  readonly candidate: Candidate;
  readonly check: ReleaseCheckSpec;
  readonly jobs: readonly RunJob[];
}): 'green' | 'red' | 'cancelled' | 'skipped' {
  /**
   Verdict job.
   */
  const verdictJob = jobs.find(function isVerdictJob(job) {
    return matchesJob({ names: [check.verdictJob], jobName: job.name });
  });
  if (!candidate.called)
    return verdictJob?.conclusion === 'skipped'
      ? 'skipped'
      : (candidate.run.conclusion === 'success'
        ? 'green'
        : (candidate.run.conclusion === 'cancelled' ? 'cancelled' : 'red'));
  if (candidate.run.conclusion === 'cancelled'
    || candidate.matchedJobs.some(function isCancelled(job) {
      return job.conclusion === 'cancelled';
    }))
    return 'cancelled';
  if (verdictJob?.conclusion === 'skipped')
    return 'skipped';
  return candidate.matchedJobs.some(function didNotPass(job) {
    return !passingConclusions.includes(job.conclusion);
  }) ? 'red' : 'green';
}

/**
 Put skipped newer runs in words.

 @param skipped - counts by reason

 @returns a parenthetical suffix
 */
