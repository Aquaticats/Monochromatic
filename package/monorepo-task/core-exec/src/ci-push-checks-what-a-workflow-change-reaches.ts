/**
 What a change of the push-checks workflow reaches for one check: the lines of its own job and the top-level settings that
 reach every job. Comments, blank lines and the lines of another job or of a trigger do not count.

 The file is cut by its indentation and not parsed. Whatever that cannot follow counts as a change, so a caller selects
 every package instead of nothing: a file that cannot be read, a job written in another form, an alias, the same keys in
 another order, and a check the catalogue does not name.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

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

//region Constants

/**
 The workflow file whose change is judged by the job each check runs in.
 */
export const PUSH_CHECKS_WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The top-level keys that reach no job's result: the workflow's name, what starts it, which runs replace each other, and the
 jobs, of which each check reads its own. Every other top-level key counts for every job, one this list does not know too.
 */
const TOP_LEVEL_KEYS_OF_NO_JOB: readonly string[] = [
  'name',
  'on',
  'concurrency',
  'jobs',
];

/**
 What stands before an alias, whose value is written at an anchor that can lie in another job.
 */
const ALIAS_STARTS: readonly string[] = [
  ': *',
  '- *',
  '[*',
  ', *',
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

//region Cutting one job out of the workflow

/**
 The lines of a workflow the runner reads, without blank lines and comments. A line such as `#!/bin/sh`, which a script
 inside the workflow can hold, is no comment here.

 @param text - the workflow's text

 @returns those lines in their order

 @example
 ```ts
 structureLinesOf('# note\njobs:\n'); // ['jobs:']
 ```
 */
function structureLinesOf(text: string,): readonly string[] {
  return text.split('\n',)
    .filter(function isStructure(line: string,): boolean {
      /**
       The line without its indentation.
       */
      const trimmed = line.trim();
      return (trimmed !== '')
        && (trimmed !== '#')
        && (!trimmed.startsWith('# ',));
    },);
}

/**
 The lines under one key: those after it that are indented deeper than the key.

 @param lines - the workflow's lines, without blank lines and comments

 @param key - the key's whole line

 @param indentation - the spaces the key stands behind

 @returns those lines, none when the key is not there

 @example
 ```ts
 linesUnder({ lines: ['jobs:', '  a:', 'env:'], key: 'jobs:', indentation: '' }); // ['  a:']
 ```
 */
function linesUnder({
  lines,
  key,
  indentation,
}: {
  readonly lines: readonly string[];
  readonly key: string;
  readonly indentation: string;
},): readonly string[] {
  /**
   Where the key stands.
   */
  const keyAt = lines.indexOf(key,);
  if (keyAt === (-1)) return [];
  /**
   Every line after the key.
   */
  const below = lines.slice(keyAt + 1,);
  /**
   Where the next key of the same depth or a lesser one stands.
   */
  const end = below.findIndex(function endsBlock(line: string,): boolean {
    return !line.startsWith(`${indentation} `,);
  },);
  return end === (-1) ? below : below.slice(
    0,
    end,
  );
}

/**
 One job's lines in a workflow, without comments and blank lines, which change nothing the runner does.

 @param text - the workflow's text

 @param job - the job's id, as `jobs.<id>` spells it

 @returns the lines joined, or an empty string for a workflow without the job

 @example
 ```ts
 jobBlockOf({ text: 'jobs:\n  a:\n    runs-on: x\n', job: 'a' }); // '    runs-on: x'
 ```
 */
export function jobBlockOf({
  text,
  job,
}: {
  readonly text: string;
  readonly job: string;
},): string {
  return linesUnder({
    lines: linesUnder({
      lines: structureLinesOf(text,),
      key: 'jobs:',
      indentation: '',
    },),
    key: `  ${job}:`,
    indentation: '  ',
  },)
    .join('\n',);
}

/**
 The top-level settings of a workflow that reach every job, such as its environment and its token's permissions.

 @param text - the workflow's text

 @returns their lines in their order

 @example
 ```ts
 settingsOfEveryJob('name: a\nenv:\n  B: c\n'); // ['env:', '  B: c']
 ```
 */
function settingsOfEveryJob(text: string,): readonly string[] {
  /**
   The lines that count.
   */
  const settings: string[] = [];
  /**
   Whether the lines read now stand under a key that counts.
   */
  let counts = true;
  for (const line of structureLinesOf(text,)) {
    if (!line.startsWith(' ',)) {
      counts = !TOP_LEVEL_KEYS_OF_NO_JOB.some(function isItsKey(key: string,): boolean {
        return (line === `${key}:`) || line.startsWith(`${key}: `,);
      },);
    }
    if (counts) settings.push(line,);
  }
  return settings;
}

//endregion Cutting one job out of the workflow

//region Comparing one workflow for one job

/**
 One workflow file reduced to what a check's job reads: its own lines and the top-level settings that reach every job.

 @param text - the workflow file's whole text

 @param job - the job id the check runs in

 @returns those lines as one text, or nothing when the file holds no such job or the lines name an alias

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
  /**
   The job's own lines.
   */
  const block = jobBlockOf({
    text,
    job,
  },);
  if (block === '') return NOTHING_FOUND;
  /**
   Everything of the file this job reads.
   */
  const relevant = [
    ...settingsOfEveryJob(text,),
    block,
  ].join('\n',);
  return ALIAS_STARTS.some(function isNamed(start: string,): boolean {
    return relevant.includes(start,);
  },)
    ? NOTHING_FOUND
    : present(relevant,);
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
