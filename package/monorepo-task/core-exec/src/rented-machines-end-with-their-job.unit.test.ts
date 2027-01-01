/**
 Keeps every job that can rent machines at Google from leaving one behind.

 GitHub interrupts only the shell of a step when a run is cancelled, so `mvm` is ended before it gives its machine back.
 Two cancelled runs left six machines of 32 processors on 2027-01-01, each of which Google would have kept for a day.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { parse, } from 'yaml';

//region Reading the jobs

/**
 The folder of the workflows.
 */
const WORKFLOWS = new URL('../../../../.github/workflows/', import.meta.url,);

/**
 The program that signs a job in at Google. A job that does not run it can rent nothing there.
 */
const SIGN_IN = 'ci-google-sign-in.ts';

/**
 What ends the machines of a job: those `mvm run-commit` made under the job's name, or those of a ZFS suite, which makes
 most of its machines with `mvm create` under names that begin with it.
 */
const ENDS_THEM = [
  'node package/mvm/cli/src/cli.ts --backend gcloud destroy --by run-name "$MACHINE_NAME"',
  'node package/monorepo-task/core-exec/src/ci-zfs-suite-ends-its-machines.ts',
];

/**
 The part of a step this check reads.
 */
type Step = {
  readonly id?: string;
  readonly if?: string;
  readonly run?: string;
};

/**
 The part of a job this check reads.
 */
type Job = {
  readonly 'timeout-minutes'?: number;
  readonly env?: Readonly<Record<string, string>>;
  readonly steps?: readonly Step[];
};

/**
 Every job that signs in at Google, with the workflow and the name it has there.

 @returns the jobs

 @example
 ```ts
 (await jobsThatSignIn()).map(({ name }) => name); // ['rust-checks-on-rented-machines.yml check', ...]
 ```
 */
async function jobsThatSignIn(): Promise<readonly {
  readonly name: string;
  readonly job: Job;
}[]> {
  /**
   The workflow files.
   */
  const files = (await readdir(WORKFLOWS,)).filter(function isWorkflow(file,) {
    return file.endsWith('.yml',);
  },);
  /**
   The jobs of each file.
   */
  const jobs = await Promise.all(files.map(async function jobsOfFile(file,) {
    /**
     The workflow's text, which most files end at: only a few sign in.
     */
    const text = await readFile(
      new URL(file, WORKFLOWS,),
      'utf8',
    );
    if (!text.includes(SIGN_IN,)) return [];
    /**
     The workflow as GitHub reads it.
     */
    const workflow = parse(text,) as { readonly jobs: Readonly<Record<string, Job>>; };
    return Object.entries(workflow.jobs,)
      .filter(function signsIn([, job,],) {
        return (job.steps ?? []).some(function isSignIn(step,) {
          return step.run?.includes(SIGN_IN,) ?? false;
        },);
      },)
      .map(function named([id, job,],) {
        return {
          name: `${file} ${id}`,
          job,
        };
      },);
  },),);
  return jobs.flat();
}

//endregion Reading the jobs

/**
 The jobs the cases are about.
 */
const jobs = await jobsThatSignIn();

await describe({
  name: 'a job that can rent machines at Google',
  children: [
    it({
      name: 'is found in the workflows, so the cases beside this one look at something',
      fn: async () => {
        expect(jobs.length,).toBeGreaterThan(0,);
      },
    },),
    ...jobs.map(function caseOf({
      name,
      job,
    },) {
      return describe({
        name,
        children: [
          it({
            name: 'ends its machines by their name in its last step, unless it is green',
            fn: async () => {
              /**
               The job's steps in order.
               */
              const steps = job.steps ?? [];
              /**
               The step that signs in, without which there is nothing to end and no right to.
               */
              const signIn = steps.find(function isSignIn(step,) {
                return step.run?.includes(SIGN_IN,) ?? false;
              },);
              expect(signIn?.id,).toBeDefined();
              /**
               The step that comes last.
               */
              const last = steps.at(-1,);
              expect(ENDS_THEM,).toContain(last?.run,);
              expect(last?.if,).toBe(`\${{ !success() && steps.${signIn?.id ?? ''}.outcome == 'success' }}`,);
            },
          },),
          it({
            name: 'names its machines after this run and attempt, so it ends no other run\'s',
            fn: async () => {
              expect(job.env?.MACHINE_NAME,).toContain(`-\${{ github.run_id }}-\${{ github.run_attempt }}`,);
            },
          },),
          it({
            name: 'asks Google to end each machine after the time the job itself may take',
            fn: async () => {
              expect(job['timeout-minutes'],).toBeDefined();
              expect(job.env?.MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER,).toBe(`${String(job['timeout-minutes'],)}m`,);
            },
          },),
        ],
      },);
    },),
  ],
},);
