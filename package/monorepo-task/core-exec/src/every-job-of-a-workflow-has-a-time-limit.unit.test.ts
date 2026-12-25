/**
 Holds every job of every workflow to a time limit of its own.

 A job without `timeout-minutes` may run for six hours, GitHub's default, so one that hangs keeps a machine from every
 other run. A job that calls another workflow cannot have a limit: GitHub reads none there, and the called workflow's
 jobs carry theirs. That holds for a workflow of this repository, which this suite reads; one of another repository is
 reported.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parse, } from 'yaml';

const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

const OWN_WORKFLOWS = './.github/workflows/';

type Job = {
  readonly uses?: string;
  readonly 'timeout-minutes'?: unknown;
};

type Workflow = { readonly jobs?: Readonly<Record<string, Job>>; };

/** Every workflow file, parsed, by its path from the repository root. */
async function readWorkflows(): Promise<ReadonlyMap<string, Workflow>> {
  const paths = await Array.fromAsync(glob(
    '.github/workflows/*.{yml,yaml}',
    { cwd: repositoryRoot, },
  ),);
  const entries = await Promise.all(paths.toSorted()
    .map(async function read(path,): Promise<readonly [string, Workflow,]> {
      const text = await readFile(
        join(repositoryRoot, path,),
        'utf8',
      );
      return [path, parse(text,) as Workflow,];
    },),);
  return new Map(entries,);
}

/** Whether a value limits a job: a number above zero, or an expression GitHub evaluates. */
function limitsAJob(value: unknown,): boolean {
  if ((typeof value) === 'number')
    return value > 0;
  return ((typeof value) === 'string') && value.startsWith('${{',);
}

/** Every job that nothing stops, as its workflow's path and its name. */
function jobsWithoutALimit(workflows: ReadonlyMap<string, Workflow>,): readonly string[] {
  return [...workflows,].flatMap(function ofWorkflow([path, workflow,],) {
    return Object.entries(workflow.jobs ?? {},)
      .filter(function hasNone([, job,],) {
        return (job.uses === undefined)
          ? !limitsAJob(job['timeout-minutes'],)
          : !job.uses.startsWith(OWN_WORKFLOWS,);
      },)
      .map(function named([id,],) {
        return `${path} job ${id}`;
      },);
  },);
}

/** What the rule reports for one job. */
function reportedFor(job: Job,): readonly string[] {
  return jobsWithoutALimit(new Map([['w.yml', { jobs: { job, }, },],],),);
}

const workflows = await readWorkflows();

await describe({
  name: 'every job of a workflow has a time limit',
  children: [
    it({
      name: 'finds jobs in the workflow files, so the rule below cannot pass on nothing',
      fn: async () => {
        const jobs = [...workflows.values(),].flatMap(function jobsOf(workflow,) {
          return Object.keys(workflow.jobs ?? {},);
        },);
        expect(jobs.length,).toBeGreaterThan(workflows.size,);
      },
    },),
    it({
      name: 'every job of every workflow file has one, or calls a workflow of this repository',
      fn: async () => {
        expect(jobsWithoutALimit(workflows,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'reports a job without a limit, with an empty one, with zero, and one that calls a workflow of another repository',
      fn: async () => {
        for (const job of [
          {},
          { 'timeout-minutes': null, },
          { 'timeout-minutes': 0, },
          { uses: 'someone/else/.github/workflows/a.yml@main', },
        ]) {
          expect({ job, found: reportedFor(job,), },).toStrictEqual({ job, found: ['w.yml job job',], },);
        }
      },
    },),
    it({
      name: 'accepts a number, an expression, and a call of a workflow of this repository',
      fn: async () => {
        for (const job of [
          { 'timeout-minutes': 15, },
          { 'timeout-minutes': `\${{ matrix.minutes }}`, },
          { uses: './.github/workflows/a.yml', },
        ]) {
          expect({ job, found: reportedFor(job,), },).toStrictEqual({ job, found: [], },);
        }
      },
    },),
  ],
},);
