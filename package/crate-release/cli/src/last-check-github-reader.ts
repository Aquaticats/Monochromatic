/**
 The GitHub reads the last-checks report makes: workflow runs, the jobs of a run, its artifacts, and the log of one
 job. Each read is cached per run so the report asks GitHub once for the same answer.

 @module
 */

import {
  defaultWorkflow,
  ghProgram,
  lastCheckRunListLimit,
  workingDirectoryRepository,
} from './constants.ts';
import {
  failureText,
  jobMatches,
  type ListedArtifact,
  type ListedJob,
  type ListedRun,
  parseListedArtifacts,
  parseListedJobs,
  parseListedRuns,
} from './last-check-github-answers.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type {
  ReleaseCheckSource,
} from './release-checks.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Asks GitHub one request within the report's bounds.
 */
export type BoundedAsker = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Reads one file out of a run's artifact, or says why it is gone.
 */
export type ArtifactReader = (input: {
  readonly runId: string;
  readonly artifact: string;
  readonly file: string;
}) => Promise<Lookup<string>>;

/**
 A finished candidate run of one check, standalone or called from cargo-publish.
 */
export type CheckCandidate = {
  readonly run: ListedRun;
  readonly called: boolean;
  readonly jobs: readonly ListedJob[];
};

/**
 The GitHub reads one report shares across all its checks.
 */
export type GithubReader = {
  readonly listRuns: (workflow: string) => Promise<Lookup<readonly ListedRun[]>>;
  readonly jobsOf: (runId: string) => Promise<Lookup<readonly ListedJob[]>>;
  readonly cargoPublishRuns: () => Promise<Lookup<readonly ListedRun[]>>;
  readonly artifactsOf: (runId: string) => Promise<Lookup<readonly ListedArtifact[]>>;
  readonly sourceText: (input: {
    readonly source: ReleaseCheckSource;
    readonly run: CheckCandidate;
  }) => Promise<Lookup<string>>;
};

/**
 Make the GitHub reader of one report.

 @param root - repository root

 @param repo - optional repository

 @param ask - bounded asker of GitHub

 @param readArtifact - reader of an artifact's file

 @returns the cached reads

 @example
 ```ts
 const reader = createGithubReader({ root: '/r', repo: 'o/r', ask, readArtifact });
 ```
 */
export function createGithubReader({
  root,
  repo,
  ask,
  readArtifact,
}: {
  readonly root: string;
  readonly repo?: string;
  readonly ask: BoundedAsker;
  readonly readArtifact: ArtifactReader;
}): GithubReader {
  /**
   Repository path of the REST endpoints this report reads.
   */
  const repositoryPath = `repos/${repo ?? workingDirectoryRepository}`;
  /**
   Jobs already read, by run identifier.
   */
  const jobsCache = new Map<string, Promise<Lookup<readonly ListedJob[]>>>();
  /**
   Artifacts already read, by run identifier.
   */
  const artifactsCache = new Map<string, Promise<Lookup<readonly ListedArtifact[]>>>();
  /**
   Recent cargo-publish runs, read once for all checks, kept in a cell because the read starts lazily.
   */
  const cargoRuns: { value?: Promise<Lookup<readonly ListedRun[]>> } = {};
  /**
   Recent runs of one workflow, newest first.

   @param workflow - workflow file name

   @returns the recent runs, or why they could not be listed
   */
  async function listRuns(workflow: string): Promise<Lookup<readonly ListedRun[]>> {
    /**
     How the request ended.
     */
    const result = await ask({
      program: ghProgram,
      args: [
        'api',
        `${repositoryPath}/actions/workflows/${encodeURIComponent(workflow)}/runs?per_page=${String(lastCheckRunListLimit)}`,
      ],
      cwd: root,
    });
    if (result.status !== 0)
      return missingValue(failureText(result));
    return parseListedRuns(result.stdout);
  }
  /**
   The jobs of a run, read once.

   @param runId - run identifier

   @returns the jobs, or why they could not be listed
   */
  function jobsOf(runId: string): Promise<Lookup<readonly ListedJob[]>> {
    /**
     The read in flight or finished.
     */
    const known = jobsCache.get(runId);
    if (known !== undefined)
      return known;
    /**
     Read of the jobs endpoint.
     */
    const read = (async function readJobs(): Promise<Lookup<readonly ListedJob[]>> {
      /**
       How the request ended.
       */
      const result = await ask({
        program: ghProgram,
        args: [
          'api',
          `${repositoryPath}/actions/runs/${runId}/jobs?per_page=100&page=1`,
        ],
        cwd: root,
      });
      if (result.status !== 0)
        return missingValue(failureText(result));
      return parseListedJobs(result.stdout);
    })();
    jobsCache.set(
      runId,
      read,
    );
    return read;
  }
  /**
   The artifacts of a run, read once.

   @param runId - run identifier

   @returns the artifacts, or why they could not be listed
   */
  function artifactsOf(runId: string): Promise<Lookup<readonly ListedArtifact[]>> {
    /**
     The read in flight or finished.
     */
    const known = artifactsCache.get(runId);
    if (known !== undefined)
      return known;
    /**
     Read of the artifacts endpoint.
     */
    const read = (async function readArtifacts(): Promise<Lookup<readonly ListedArtifact[]>> {
      /**
       How the request ended.
       */
      const result = await ask({
        program: ghProgram,
        args: [
          'api',
          `${repositoryPath}/actions/runs/${runId}/artifacts?per_page=100`,
        ],
        cwd: root,
      });
      if (result.status !== 0)
        return missingValue(failureText(result));
      return parseListedArtifacts(result.stdout);
    })();
    artifactsCache.set(
      runId,
      read,
    );
    return read;
  }
  /**
   Read the cargo-publish runs that may have called a check.

   @returns the recent cargo-publish runs, or why they could not be listed
   */
  function cargoPublishRuns(): Promise<Lookup<readonly ListedRun[]>> {
    /**
     The read already started or the new one.
     */
    const read = cargoRuns.value ?? listRuns(defaultWorkflow);
    cargoRuns.value = read;
    return read;
  }
  /**
   Read one source's text from the run.

   @param source - where the red names are kept

   @param run - the candidate run

   @returns the source's text, or why it is gone
   */
  async function sourceText({
    source,
    run: candidate,
  }: {
    readonly source: ReleaseCheckSource;
    readonly run: CheckCandidate;
  }): Promise<Lookup<string>> {
    if (source.kind === 'jobLog') {
      /**
       Jobs of the run.
       */
      const jobs = candidate.jobs
        .length
        > 0 ? foundValue(candidate.jobs) : await jobsOf(candidate.run
          .id);
      if (!jobs.found)
        return jobs;
      /**
       Job whose log holds the check's result.
       */
      const job = jobs.value
        .find(function isSourceJob(entry) {
          return jobMatches({
            names: [source.job],
            jobName: entry.name,
          });
        });
      if (job === undefined)
        return missingValue(`job ${JSON.stringify(source.job)} is not in run ${candidate.run
          .id}`);
      if (job.id === undefined)
        return missingValue(`job ${JSON.stringify(job.name)} has no identifier`);
      /**
       How the log request ended.
       */
      const result = await ask({
        program: ghProgram,
        args: [
          'api',
          `${repositoryPath}/actions/jobs/${job.id}/logs`,
          '--allow-escape-sequences',
        ],
        cwd: root,
      });
      if (result.status !== 0)
        return missingValue(`log of job ${JSON.stringify(job.name)} is gone: ${failureText(result)}`);
      return foundValue(result.stdout);
    }
    /**
     Artifacts the run keeps.
     */
    const artifacts = await artifactsOf(candidate.run
      .id);
    if (!artifacts.found)
      return missingValue(`artifacts of run ${candidate.run
        .id} could not be read: ${artifacts.reason}`);
    /**
     The artifact the source names.
     */
    const artifact = artifacts.value
      .find(function isNamed(entry) {
        return entry.name === source.artifact;
      });
    if (artifact === undefined)
      return missingValue(`artifact ${JSON.stringify(source.artifact)} is gone from run ${candidate.run
        .id}`);
    if (artifact.expired)
      return missingValue(`artifact ${JSON.stringify(source.artifact)} of run ${candidate.run
        .id} has expired`);
    return await readArtifact({
      runId: candidate.run
        .id,
      artifact: source.artifact,
      file: source.file,
    });
  }
  return {
    listRuns,
    jobsOf,
    artifactsOf,
    cargoPublishRuns,
    sourceText,
  };
}
