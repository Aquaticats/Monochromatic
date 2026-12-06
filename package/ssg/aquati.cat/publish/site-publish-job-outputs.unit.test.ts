/**
 The site-publish workflow's reads of job outputs against the jobs that make them.

 A step reads another job's output as `needs.<job>.outputs.<name>`, which GitHub fills only when `<job>` is listed in
 the reading job's `needs`; anything else expands to an empty string without an error. On 2026-12-06 the merged `build`
 job's manifest step read `needs.build.outputs.build`, its own output, and dry run 47660682514 stopped on
 "the build id is empty" (a step reads its own job's outputs as `steps.<id>.outputs.<name>`). So this suite fails when a
 job reads its own outputs through `needs`, or reads a job it does not list in `needs`.

 The readers scan strings rather than use regular expressions, as `no-restricted-syntax/no-regex` asks.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path/posix';
import { fileURLToPath, } from 'node:url';

//region Where things live

/**
 The repository root, four folders above this suite.
 */
const REPOSITORY_FOLDER = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow this suite reads.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_FOLDER,
  '.github',
  'workflows',
  'site-publish.yml',
);

/**
 The text that opens a read of another job's output.
 */
const NEEDS_PREFIX = 'needs.';

/**
 The text between a job's name and the output's name in such a read.
 */
const OUTPUTS_INFIX = '.outputs.';

/**
 The key that lists a job's dependencies.
 */
const NEEDS_KEY = 'needs:';

/**
 Indentation of a job's own key under `jobs:`.
 */
const JOB_INDENT = 2;

/**
 Indentation of a job's settings, such as `needs:`.
 */
const JOB_SETTING_INDENT = 4;

//endregion Where things live

//region Readers

/**
 One job as this suite reads it.
 */
type JobReads = {
  /**
   The job's key.
   */
  readonly job: string;
  /**
   The jobs its `needs` lists.
   */
  readonly needs: readonly string[];
  /**
   The jobs whose outputs its lines read through `needs.<job>.outputs`.
   */
  readonly reads: readonly string[];
};

/**
 Count the spaces a line starts with.

 @param line - one line of the workflow

 @returns how many leading spaces it has
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart().length;
}

/**
 The job names one line reads outputs of, in the order they appear.

 @param line - one line of the workflow

 @returns each `<job>` of a `needs.<job>.outputs.` read on the line
 */
function outputReadsOf(line: string,): readonly string[] {
  /**
   The names found so far.
   */
  const found: string[] = [];
  /**
   Where the scan resumes.
   */
  let from = 0;
  for (;;) {
    /**
     Where the next read opens, or -1.
     */
    const start = line.indexOf(
      NEEDS_PREFIX,
      from,
    );
    if (start === (-1))
      return found;
    /**
     Where the job's name ends, or -1 when this `needs.` is no output read.
     */
    const infix = line.indexOf(
      OUTPUTS_INFIX,
      start,
    );
    /**
     The text between the prefix and the infix, which is a job's name when it holds no dot or space.
     */
    const name = infix === (-1) ? '' : line.slice(
      start + NEEDS_PREFIX.length,
      infix,
    );
    if ((name !== '') && (!name.includes('.',)) && (!name.includes(' ',)))
      found.push(name,);
    from = start + NEEDS_PREFIX.length;
  }
}

/**
 The jobs a `needs:` line lists, written as one name or as a bracketed list.

 @param line - the `needs:` line, trimmed

 @returns the names it lists
 */
function needsOf(line: string,): readonly string[] {
  /**
   What follows the key, without its brackets.
   */
  const value = line
    .slice(NEEDS_KEY.length,)
    .replaceAll('[', '',)
    .replaceAll(']', '',);
  return value
    .split(',',)
    .map(function trimmed(name: string,) {
      return name.trim();
    },)
    .filter(function isName(name: string,) {
      return name !== '';
    },);
}

/**
 Read every job of the workflow with its `needs` and the outputs it reads.

 @param lines - the workflow's lines

 @returns one entry per job, in file order
 */
function jobReads(lines: readonly string[],): readonly JobReads[] {
  /**
   The jobs found so far, each with its mutable lists.
   */
  const jobs: { job: string; needs: string[]; reads: string[]; }[] = [];
  /**
   Whether the scan has passed the `jobs:` key.
   */
  let inJobs = false;
  for (const line of lines) {
    if (line.trimEnd() === 'jobs:') {
      inJobs = true;
      continue;
    }
    if (!inJobs || line.trimStart().startsWith('#',))
      continue;
    if ((indentOf(line,) === JOB_INDENT) && line.trimEnd().endsWith(':',)) {
      jobs.push({ job: line.trim().slice(0, -1,), needs: [], reads: [], },);
      continue;
    }
    /**
     The job the line belongs to.
     */
    const current = jobs.at(-1,);
    if (current === undefined)
      continue;
    if ((indentOf(line,) === JOB_SETTING_INDENT) && line.trimStart().startsWith(NEEDS_KEY,))
      current.needs.push(...needsOf(line.trim(),),);
    current.reads.push(...outputReadsOf(line,),);
  }
  return jobs;
}

//endregion Readers

await describe({
  name: 'the site-publish workflow\'s reads of job outputs',
  children: [
    it({
      name: 'read another job\'s outputs only through a job the reading job needs, and never its own',
      fn: async () => {
        /**
         Every job with its needs and reads.
         */
        const jobs = jobReads((await readFile(
          WORKFLOW_PATH,
          'utf8',
        )).split('\n',),);
        expect(jobs.length > 1,).toBe(true,);
        expect(jobs.some(function readsAnOutput(job: JobReads,) {
          return job.reads.length > 0;
        },),).toBe(true,);
        for (const job of jobs) {
          /**
           The reads that name the reading job itself or a job it does not need.
           */
          const unfilled = job.reads.filter(function isUnfilled(read: string,) {
            return (read === job.job) || (!job.needs.includes(read,));
          },);
          expect({ job: job.job, unfilled, },).toStrictEqual({ job: job.job, unfilled: [], },);
        }
      },
    },),
  ],
},);
