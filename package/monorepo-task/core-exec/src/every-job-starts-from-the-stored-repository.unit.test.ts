/**
 Holds every Linux job that checks out the whole repository to the stored copy of it.

 `.github/workflows/store-the-repository-for-the-next-jobs.yml` stores the copy once a day and says why. A job takes it with
 one step before its checkout. A job that forgets the step still works, only half a minute slower, so nothing but this
 suite would tell. Three kinds of jobs do not need it, because they read less than one whole commit or run where the copy
 cannot be read: a checkout of a few folders, a checkout of the whole history, and a job that only runs on Windows or macOS.

 A job that makes or publishes a release must not take the copy. GitHub unpacks a stored entry without checking it, and it
 can put any file on the machine, so whoever changes the entry controls the job and its rights. The owner decided this on
 2026-12-31 (`doc/decision/owner-answers-of-2026-12-28-on-waste.md`).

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

import { familyOfKey, } from '../dist/final/node/testing-publish-and-cache-steps.mjs';

//region What is read

/**
 The repository root, which a test does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow that stores the copy.
 */
const STORING_WORKFLOW = '.github/workflows/store-the-repository-for-the-next-jobs.yml';

/**
 What every key of a stored copy starts with, which is also what a job asks for.
 */
const KEY_START = 'stored-repository-v1-';

/**
 Where Git keeps a checked out repository.
 */
const REPOSITORY_FOLDER = '.git';

/**
 One step, with the fields this rule reads.
 */
type Step = {
  readonly uses?: string;
  readonly run?: string;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 The rights of a workflow or job: one word for all of them, or a level for each.
 */
type Permissions = string | Readonly<Record<string, string>>;

/**
 One job, with the fields this rule reads.
 */
type Job = {
  readonly 'runs-on'?: unknown;
  readonly permissions?: Permissions;
  readonly steps?: readonly Step[];
};

/**
 One workflow, with the fields this rule reads.
 */
type Workflow = {
  readonly on?: Readonly<Record<string, unknown>>;
  readonly permissions?: Permissions;
  readonly jobs?: Readonly<Record<string, Job>>;
};

/**
 One workflow file.
 */
type WorkflowSource = {
  readonly path: string;
  readonly workflow: Workflow;
};

/**
 Reads every workflow of the repository.

 @returns each workflow with its path, in path order

 @example
 ```ts
 const sources = await readSources();
 ```
 */
async function readSources(): Promise<readonly WorkflowSource[]> {
  /**
   Paths of every workflow file.
   */
  const paths = await Array.fromAsync(glob(
    '.github/workflows/*.{yml,yaml}',
    { cwd: REPOSITORY_ROOT, },
  ),);
  return await Promise.all(paths.toSorted()
    .map(async function read(path,): Promise<WorkflowSource> {
      return {
        path,
        workflow: parse(await readFile(
          join(
            REPOSITORY_ROOT,
            path,
          ),
          'utf8',
        ),) as Workflow,
      };
    },),);
}

//endregion What is read

//region The rule

/**
 Whether a step checks out.

 @param step - Step to read

 @returns true for the checkout action

 @example
 ```ts
 isCheckout({ uses: 'actions/checkout@abc' });
 ```
 */
function isCheckout(step: Step,): boolean {
  return (step.uses ?? '').startsWith('actions/checkout@',);
}

/**
 Whether a job can only run on Windows or macOS, where the cache holds no copy it could read.

 @param job - Job to read

 @returns true when its machines are named and none is Linux

 @example
 ```ts
 neverRunsOnLinux({ 'runs-on': 'windows-latest' });
 ```
 */
function neverRunsOnLinux(job: Job,): boolean {
  /**
   The machines as the workflow names them, an expression included.
   */
  const machines = JSON.stringify(job['runs-on'] ?? '',);
  return (machines.includes('windows',) || machines.includes('macos',))
    && (!machines.includes('ubuntu',))
    && (!machines.includes('matrix.',));
}

/**
 Whether a checkout brings one whole commit, which is what the stored copy holds.

 @param checkout - Checkout step to read

 @returns false for a few folders and for the whole history

 @example
 ```ts
 bringsOneWholeCommit({ with: { 'fetch-depth': 0 } });
 ```
 */
function bringsOneWholeCommit(checkout: Step,): boolean {
  return (checkout.with?.['sparse-checkout'] === undefined) && (checkout.with?.['fetch-depth'] !== 0);
}

/**
 Whether a step takes the stored copy.

 @param step - Step to read

 @returns true when it restores the repository folder by the start of the stored key

 @example
 ```ts
 takesTheStoredCopy(step);
 ```
 */
function takesTheStoredCopy(step: Step,): boolean {
  return (step.uses ?? '').startsWith('actions/cache/restore@',)
    && (step.with?.path === REPOSITORY_FOLDER)
    && (step.with?.['restore-keys'] === KEY_START)
    && String(step.with?.key,)
      .startsWith(KEY_START,);
}

/**
 The rights a job publishes with: releases and tags, packages, pages, a proof of origin, the name a registry trusts, and the
 start of a publishing workflow.
 */
const PUBLISHING_RIGHTS: ReadonlySet<string> = new Set([
  'actions',
  'attestations',
  'contents',
  'id-token',
  'packages',
  'pages',
],);

/**
 The jobs without such a right that make what another job then publishes.
 */
const JOBS_THAT_MAKE_A_RELEASE: readonly string[] = [
  '.github/workflows/browser-selector-release.yml build',
  '.github/workflows/cargo-publish.yml build-binary',
  '.github/workflows/cargo-publish.yml publish-crate-alpha',
  '.github/workflows/cargo-publish.yml speed-crate',
  '.github/workflows/ide-release.yml build',
  '.github/workflows/music-player-release.yml build-desktop',
  '.github/workflows/music-player-release.yml build-linux-x64',
  '.github/workflows/npm-publish.yml pack',
  '.github/workflows/player-page.yml build',
  '.github/workflows/pnpr-publish.yml pack',
  '.github/workflows/system-monitor-release.yml build',
];

/**
 The secret a job may read and still take the copy: the scan's own word list, which nothing is published with.
 */
const SECRET_OF_THE_SCAN = 'secrets.FORBIDDEN_STRINGS_LIST';

/**
 Whether a job makes or publishes a release, by its rights, its secrets or the list of the jobs that only make one.

 @param source - Workflow with its path

 @param id - Job identifier

 @param job - Job to judge

 @returns true when the job must not take the stored copy

 @example
 ```ts
 makesOrPublishes({ source, id: 'publish', job });
 ```
 */
function makesOrPublishes({
  source,
  id,
  job,
}: {
  readonly source: WorkflowSource;
  readonly id: string;
  readonly job: Job;
},): boolean {
  if (JOBS_THAT_MAKE_A_RELEASE.includes(`${source.path} ${id}`,))
    return true;
  /**
   The job's rights, which replace the workflow's when it names any.
   */
  const rights = job.permissions ?? source.workflow.permissions ?? {};
  if ((typeof rights) === 'string')
    return rights === 'write-all';
  /**
   The job's text around the one secret that publishes nothing.
   */
  const [first = '', ...rest] = JSON.stringify(job,)
    .split(SECRET_OF_THE_SCAN,);
  return first.includes('secrets.',)
    || rest.some(function namesAnother(text,): boolean {
      return text.includes('secrets.',);
    },)
    || Object.entries(rights,)
      .some(function publishesWithIt([right, level,],): boolean {
        return (level === 'write') && PUBLISHING_RIGHTS.has(right,);
      },);
}

/**
 The jobs of a workflow that make or publish a release and take the stored copy all the same.

 @param source - Workflow with its path

 @returns one line for each such job

 @example
 ```ts
 releasesFromTheCopy({ path, workflow });
 ```
 */
function releasesFromTheCopy(source: WorkflowSource,): readonly string[] {
  return Object.entries(source.workflow.jobs ?? {},)
    .filter(function takesItAllTheSame([id, job,],): boolean {
      return (job.steps ?? []).some(takesTheStoredCopy,)
        && makesOrPublishes({
          source,
          id,
          job,
        },);
    },)
    .map(function lineOf([id,],): string {
      return `${source.path} job ${id} makes or publishes a release; it has to download the repository fresh`;
    },);
}

/**
 The jobs of a workflow whose first checkout does not start from the stored copy.

 @param source - Workflow with its path

 @returns one line for each such job

 @example
 ```ts
 jobsWithoutTheCopy({ path, workflow });
 ```
 */
function jobsWithoutTheCopy({
  path,
  workflow,
}: WorkflowSource,): readonly string[] {
  if (path === STORING_WORKFLOW)
    return [];
  return Object.entries(workflow.jobs ?? {},)
    .flatMap(function ofJob([id, job,],): readonly string[] {
      /**
       The job's steps in order.
       */
      const steps = job.steps ?? [];
      /**
       Where the job first checks out; a later checkout finds the repository of the first.
       */
      const first = steps.findIndex(isCheckout,);
      /**
       That checkout, when there is one.
       */
      const checkout = steps[first];
      if ((checkout === undefined) || neverRunsOnLinux(job,)
        || (!bringsOneWholeCommit(checkout,))
        || makesOrPublishes({
          source: {
            path,
            workflow,
          },
          id,
          job,
        },))
        return [];
      /**
       Whether a step before that checkout takes the copy.
       */
      const startsFromTheCopy = steps.slice(
        0,
        first,
      )
        .some(takesTheStoredCopy,);
      return startsFromTheCopy
        ? []
        : [`${path} job ${id} downloads the whole repository; take the stored copy before its checkout`,];
    },);
}

/**
 What the rule says about one job in a made-up workflow.

 @param job - Job to judge

 @returns the lines of the rule

 @example
 ```ts
 saidAbout({ 'runs-on': 'ubuntu-latest', steps: [] });
 ```
 */
function saidAbout(job: Job,): readonly string[] {
  return jobsWithoutTheCopy({
    path: 'a.yml',
    workflow: { jobs: { build: job, }, },
  },);
}

//endregion The rule

/**
 Every workflow of the repository.
 */
const sources = await readSources();

/**
 The step every job takes the copy with.
 */
const TAKING_STEP: Step = {
  uses: 'actions/cache/restore@abc',
  with: {
    path: REPOSITORY_FOLDER,
    key: `${KEY_START}newest`,
    'restore-keys': KEY_START,
  },
};

/**
 A checkout of one whole commit.
 */
const WHOLE_CHECKOUT: Step = {
  uses: 'actions/checkout@abc',
  with: { 'fetch-depth': 1, },
};

await describe({
  name: 'every job starts from the stored repository',
  children: [
    it({
      name: 'finds no job that downloads the whole repository without the stored copy',
      fn: async () => {
        expect(sources.flatMap(jobsWithoutTheCopy,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'finds jobs that take the copy, so the rule cannot pass on nothing',
      fn: async () => {
        /**
         Workflows with at least one job that takes the copy.
         */
        const taking = sources
          .filter(function hasOne({ workflow, },): boolean {
            return Object.values(workflow.jobs ?? {},)
              .some(function takesIt(job,): boolean {
                return (job.steps ?? []).some(takesTheStoredCopy,);
              },);
          },)
          .map(function pathOf({ path, },): string {
            return path;
          },);
        expect(taking,).toContain('.github/workflows/push-checks.yml',);
        expect(taking,).toContain('.github/workflows/git-wrapper-zfs-worktree-tests.yml',);
      },
    },),
    it({
      name: 'finds no job that makes or publishes a release from the stored copy, and every job its list names',
      fn: async () => {
        expect(sources.flatMap(releasesFromTheCopy,),).toStrictEqual([],);
        /**
         Every job of the repository, as the list names it.
         */
        const jobs = new Set(sources.flatMap(function namesOf({
          path,
          workflow,
        },): readonly string[] {
          return Object.keys(workflow.jobs ?? {},)
            .map(function nameOf(id,): string {
              return `${path} ${id}`;
            },);
        },),);
        expect(JOBS_THAT_MAKE_A_RELEASE.filter(function isGone(name,): boolean {
          return !jobs.has(name,);
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'names a job that publishes with a right, a secret or the rights of its workflow and takes the copy, and asks none for it',
      fn: async () => {
        /**
         The steps of a job that takes the copy.
         */
        const steps = [
          TAKING_STEP,
          WHOLE_CHECKOUT,
        ];
        /**
         What the rule says about each of them.
         */
        const said = ['a.yml job publish makes or publishes a release; it has to download the repository fresh',];
        for (const workflow of [
          { jobs: { publish: { permissions: { 'id-token': 'write', }, steps, }, }, },
          { jobs: { publish: { steps: [...steps, { run: `sign \${{ secrets.SIGNING_KEY }}`, },], }, }, },
          { permissions: { contents: 'write', }, jobs: { publish: { steps, }, }, },
          { permissions: 'write-all', jobs: { publish: { steps, }, }, },
        ] satisfies readonly Workflow[]) {
          expect(releasesFromTheCopy({ path: 'a.yml', workflow, },),).toStrictEqual(said,);
        }
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          permissions: { contents: 'write', },
          steps: [WHOLE_CHECKOUT,],
        },),).toStrictEqual([],);
        expect(releasesFromTheCopy({
          path: 'a.yml',
          workflow: {
            permissions: { contents: 'write', },
            jobs: { test: { permissions: { contents: 'read', }, steps, }, },
          },
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'names a job without the step, with the step after its checkout, or with another key',
      fn: async () => {
        /**
         What the rule says about each of them.
         */
        const said = ['a.yml job build downloads the whole repository; take the stored copy before its checkout',];
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          steps: [WHOLE_CHECKOUT,],
        },),).toStrictEqual(said,);
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          steps: [
            WHOLE_CHECKOUT,
            TAKING_STEP,
          ],
        },),).toStrictEqual(said,);
        expect(saidAbout({
          'runs-on': `\${{ matrix.runner }}`,
          steps: [
            {
              ...TAKING_STEP,
              with: {
                ...TAKING_STEP.with,
                'restore-keys': 'another-key-',
              },
            },
            WHOLE_CHECKOUT,
          ],
        },),).toStrictEqual(said,);
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          steps: [
            TAKING_STEP,
            WHOLE_CHECKOUT,
          ],
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'leaves out a checkout of a few folders, one of the whole history and a job without Linux',
      fn: async () => {
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          steps: [{
            uses: 'actions/checkout@abc',
            with: { 'sparse-checkout': 'package/a', },
          },],
        },),).toStrictEqual([],);
        expect(saidAbout({
          'runs-on': 'ubuntu-latest',
          steps: [{
            uses: 'actions/checkout@abc',
            with: { 'fetch-depth': 0, },
          },],
        },),).toStrictEqual([],);
        expect(saidAbout({
          'runs-on': 'windows-latest',
          steps: [WHOLE_CHECKOUT,],
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'stores the copy every day under a key the jobs find, with a name a fetch can use, and lets the older ones go',
      fn: async () => {
        /**
         The workflow that stores the copy.
         */
        const storing = sources.find(function stores({ path, },): boolean {
          return path === STORING_WORKFLOW;
        },)
          ?.workflow;
        expect(storing?.on,).toHaveProperty('schedule',);
        /**
         The steps of its one job.
         */
        const steps = Object.values(storing?.jobs ?? {},)
          .flatMap(function stepsOf(job,): readonly Step[] {
            return job.steps ?? [];
          },);
        /**
         Where the stored commit gets its name.
         */
        const named = steps.findIndex(function names(step,): boolean {
          return (step.run ?? '').startsWith('git update-ref refs/stored/',);
        },);
        /**
         Where the copy is stored.
         */
        const saved = steps.findIndex(function saves(step,): boolean {
          return (step.uses ?? '').startsWith('actions/cache/save@',);
        },);
        expect(named,).toBeGreaterThan(steps.findIndex(isCheckout,),);
        // A copy that stands on a branch makes the checkout of every job print each file it does not find yet.
        expect(steps.find(isCheckout,)
          ?.with
          ?.ref,).toBe(`\${{ github.sha }}`,);
        expect(saved,).toBeGreaterThan(named,);
        expect(steps[saved]?.with?.path,).toBe(REPOSITORY_FOLDER,);
        expect(String(steps[saved]?.with?.key,)
          .startsWith(KEY_START,),).toBe(true,);
        expect(familyOfKey(`${KEY_START}52994296302-1`,),).toBe('stored-repository-v1',);
        expect(familyOfKey(`${KEY_START}newest`,),).toBe('',);
      },
    },),
  ],
},);
