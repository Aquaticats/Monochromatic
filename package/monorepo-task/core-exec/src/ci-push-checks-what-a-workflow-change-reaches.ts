/**
 What a change of the push-checks workflow reaches for one check: its own job and the top-level settings that reach every
 job. Comments, key order, and the lines of another job or of a trigger do not count.

 A document that cannot be read or parsed, a job that is not found, and a check the catalogue does not name count as a
 change, so a caller selects every package instead of nothing.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type ChangedPaths,
} from './ci-push-checks-types.ts';
import {
  canonicalYamlOf,
  workflowDocumentOf,
  YAML_NULL,
  type YamlValue,
} from './ci-push-checks-workflow-yaml.ts';

//region Constants

/**
 The workflow file whose change is judged by the job each check runs in.
 */
export const PUSH_CHECKS_WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The top-level workflow settings that reach every job: their environment, defaults and token permissions.
 */
const EVERY_JOB_SETTINGS: readonly string[] = [
  'env',
  'defaults',
  'permissions',
];

//endregion Constants

//region The job a check runs in

/**
 The job the check catalogue records for one check.

 @param checkId - the check's id

 @returns its job id, or nothing when the catalogue names no such check

 @example
 ```ts
 jobOfCheck({ checkId: 'oxlint-packages' }); // present('oxlint-packages')
 ```
 */
export function jobOfCheck({ checkId, }: { readonly checkId: string; },): Absence<string> {
  /**
   The catalogue's entry for this check.
   */
  const check = CHECK_CATALOGUE.find(function isNamed(candidate,): boolean {
    return candidate.id === checkId;
  },);
  return check === undefined ? NOTHING_FOUND : present(check.job,);
}

//endregion The job a check runs in

//region Comparing one workflow for one job

/**
 One workflow file reduced to what a check's job reads: its own job and the top-level settings that reach every job.

 @param text - the workflow file's whole text

 @param job - the job id the check runs in

 @returns canonical text of the relevant part, or nothing when the file cannot be followed or holds no such job

 @example
 ```ts
 workflowRelevantPartOf({ text: 'jobs:\n  a:\n    runs-on: ubuntu-latest\n', job: 'a' });
 ```
 */
export function workflowRelevantPartOf({
  text,
  job,
}: {
  readonly text: string;
  readonly job: string;
},): Absence<string> {
  if (text === '') return NOTHING_FOUND;
  /**
   The parsed document.
   */
  const document = workflowDocumentOf({ text, },);
  if (!document.present) return NOTHING_FOUND;
  if (!(document.value instanceof Map)) return NOTHING_FOUND;
  /**
   The workflow's jobs mapping.
   */
  const jobs = document.value
    .get('jobs',);
  if (!(jobs instanceof Map)) return NOTHING_FOUND;
  /**
   The job's own mapping.
   */
  const jobValue = jobs
    .get(job,);
  if (!(jobValue instanceof Map)) return NOTHING_FOUND;
  /**
   The part of the workflow this job reads.
   */
  const relevant = new Map<string, YamlValue>();
  for (const key of EVERY_JOB_SETTINGS) {
    if (document.value
      .has(key,)) {
      relevant.set(
        key,
        document.value
          .get(key,)
          ?? YAML_NULL,
      );
    }
  }
  relevant.set(
    'job',
    jobValue,
  );
  return present(canonicalYamlOf(relevant,),);
}

/**
 Whether a change between two workflow texts changed what one check's job reads.

 @param before - the workflow at the range's start

 @param after - the workflow at the commit under test

 @param job - the job id the check runs in

 @returns whether the job's part changed, or either side could not be read or holds no such job

 @example
 ```ts
 workflowJobChangedOf({ before: 'jobs:\n  a:\n    runs-on: x\n', after: 'jobs:\n  a:\n    runs-on: y\n', job: 'a' }); // true
 ```
 */
export function workflowJobChangedOf({
  before,
  after,
  job,
}: {
  readonly before: string;
  readonly after: string;
  readonly job: string;
},): boolean {
  /**
   The job's part at the range's start.
   */
  const earlier = workflowRelevantPartOf({
    text: before,
    job,
  },);
  /**
   The job's part at the commit under test.
   */
  const later = workflowRelevantPartOf({
    text: after,
    job,
  },);
  if ((!earlier.present) || (!later.present)) return true;
  return earlier.value !== later.value;
}

/**
 The workflow's part in one range for one check: nothing when the range did not change the file or is the whole tree.

 @param changed - the range

 @param checkId - the check's id

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns an object holding whether the job's part changed, or holding nothing

 @example
 ```ts
 await workflowJobChangeOfRange({ changed, checkId: 'oxlint-packages', headCommit, textAt });
 ```
 */
export async function workflowJobChangeOfRange({
  changed,
  checkId,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly checkId: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<{ readonly workflowJobChanged?: boolean; }> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(PUSH_CHECKS_WORKFLOW_PATH,))) return {};
  /**
   The job the catalogue records for this check.
   */
  const job = jobOfCheck({ checkId, },);
  if (!job.present) return { workflowJobChanged: true, };
  try {
    /**
     The workflow at the range's two commits.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: changed.start,
        path: PUSH_CHECKS_WORKFLOW_PATH,
      },),
      textAt({
        commit: headCommit,
        path: PUSH_CHECKS_WORKFLOW_PATH,
      },),
    ],);
    return {
      workflowJobChanged: workflowJobChangedOf({
        before,
        after,
        job: job.value,
      },),
    };
  }
  catch (error) {
    // A file the reader cannot read counts as a change, so the check selects every package.
    void String(error,);
    return { workflowJobChanged: true, };
  }
}

/**
 The changed paths still judged by shared inputs: the workflow file is left out when its change did not reach this
 check's job.

 @param paths - the changed paths

 @param workflowJobChanged - whether the job's part changed, left out when it was not read

 @returns those paths

 @example
 ```ts
 pathsForWorkflowJobOf({ paths: ['.github/workflows/push-checks.yml'], workflowJobChanged: false }); // []
 ```
 */
export function pathsForWorkflowJobOf({
  paths,
  workflowJobChanged,
}: {
  readonly paths: readonly string[];
  readonly workflowJobChanged?: boolean;
},): readonly string[] {
  if (workflowJobChanged !== false) return paths;
  return paths.filter(function isAnother(path: string,): boolean {
    return path !== PUSH_CHECKS_WORKFLOW_PATH;
  },);
}

//endregion Comparing one workflow for one job
