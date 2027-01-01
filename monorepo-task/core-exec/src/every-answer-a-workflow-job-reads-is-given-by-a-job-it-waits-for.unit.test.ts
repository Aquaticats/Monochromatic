/**
 Holds every job of every workflow to the answers it can read.

 `needs.<job>.outputs.<name>` is empty, with no word from GitHub, when the job that reads it does not wait for that job, or
 when that job declares no such output. A step whose condition asks that way is skipped and the run stays green. A merge
 of two changes to the push checks left five such lines on 2026-12-25, and the tests of that workflow passed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readWorkflowFiles, } from './workflow-files-fixture.ts';

const OWN_WORKFLOWS = './.github/workflows/';

type Outputs = Readonly<Record<string, unknown>>;

type Job = {
  readonly needs?: string | readonly string[];
  readonly uses?: string;
  readonly outputs?: Outputs;
  readonly if?: string;
};

type Workflow = {
  readonly on?: { readonly workflow_call?: { readonly outputs?: Outputs; }; };
  readonly jobs?: Readonly<Record<string, Job>>;
};

/* oxlint-disable no-restricted-syntax/no-regex -- why regex: the answers stand inside expressions of GitHub's own language, and each part ends at a character the next cannot hold, so the search is linear. */
/** One answer of another job, as an expression asks for it: one output, all of them, or how the job ended. */
const ASKED_ANSWER = /\bneeds\.(?<from>[\w\-]+)\.(?:outputs\.(?<output>[\w\-]+)|outputs|result)/gv;
/* oxlint-enable no-restricted-syntax/no-regex */

/** The answers one job asks for, each once. */
function answersAskedBy(job: Job,): readonly RegExpExecArray[] {
  const byText = new Map<string, RegExpExecArray>();
  const asked = JSON.stringify(job,)
    .matchAll(ASKED_ANSWER,);
  for (const answer of asked) {
    byText.set(
      answer[0],
      answer,
    );
  }
  return [...byText.values(),];
}

/** The outputs a job declares, itself or in the workflow of this repository it calls. */
function outputsOf({
  job,
  workflows,
}: {
  readonly job: Job;
  readonly workflows: ReadonlyMap<string, Workflow>;
},): Outputs {
  if (job.uses?.startsWith(OWN_WORKFLOWS,) !== true)
    return job.outputs ?? {};
  const called = workflows.get(job.uses
    .slice('./'.length,),);
  return called?.on
    ?.workflow_call
    ?.outputs ?? {};
}

/** Every answer that is always empty, with the workflow and the job that ask for it. */
function answersNobodyGives(workflows: ReadonlyMap<string, Workflow>,): readonly string[] {
  return [...workflows,].flatMap(function ofWorkflow([path, workflow,],) {
    const jobs = workflow.jobs ?? {};
    return Object.entries(jobs,)
      .flatMap(function ofJob([id, job,],) {
        const waitsFor = new Set([job.needs ?? [],].flat(),);
        return answersAskedBy(job,)
          .flatMap(function problemOf(asked,): readonly string[] {
            const from = asked.groups?.from ?? '';
            const output = asked.groups?.output;
            const given = jobs[from];
            if ((given === undefined) || (!waitsFor.has(from,)))
              return [`${path} job ${id} reads ${asked[0]} and does not wait for ${from}`,];
            if ((output === undefined) || (output in outputsOf({ job: given, workflows, },)))
              return [];
            return [`${path} job ${id} reads ${asked[0]}, which ${from} does not declare`,];
          },);
      },);
  },);
}

/** What the rule reports for a workflow of these jobs. */
function reportedFor(jobs: Readonly<Record<string, Job>>,): readonly string[] {
  return answersNobodyGives(new Map<string, Workflow>([
    ['w.yml', { jobs, },],
    ['.github/workflows/called.yml', { on: { workflow_call: { outputs: { version: {}, }, }, }, },],
  ],),);
}

const workflows = await readWorkflowFiles() as ReadonlyMap<string, Workflow>;

await describe({
  name: 'every answer a workflow job reads is given by a job it waits for',
  children: [
    it({
      name: 'finds answers in the workflow files, so the rule below cannot pass on nothing',
      fn: async () => {
        const asked = [...workflows.values(),].flatMap(function answersOf(workflow,) {
          return Object.values(workflow.jobs ?? {},)
            .flatMap(answersAskedBy,);
        },);
        expect(asked.length,).toBeGreaterThan(workflows.size,);
      },
    },),
    it({
      name: 'no job of any workflow file reads an answer that is always empty',
      fn: async () => {
        expect(answersNobodyGives(workflows,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'reports an answer of a job it does not wait for, of a job that is not there, and an output nobody declares',
      fn: async () => {
        const plan = { outputs: { runs: '', }, };
        const reads = { if: "needs.plan.outputs.runs == 'true'", };
        expect(reportedFor({ plan, quick: {}, tests: { needs: 'quick', ...reads, }, },),).toStrictEqual([
          'w.yml job tests reads needs.plan.outputs.runs and does not wait for plan',
        ],);
        expect(reportedFor({ tests: { needs: ['plan',], ...reads, }, },),).toStrictEqual([
          'w.yml job tests reads needs.plan.outputs.runs and does not wait for plan',
        ],);
        expect(reportedFor({ plan: {}, tests: { needs: ['plan',], ...reads, }, },),).toStrictEqual([
          'w.yml job tests reads needs.plan.outputs.runs, which plan does not declare',
        ],);
        expect(reportedFor({ plan, tests: { if: "needs.plan.result == 'success'", }, },),).toStrictEqual([
          'w.yml job tests reads needs.plan.result and does not wait for plan',
        ],);
      },
    },),
    it({
      name: 'accepts a declared output, all outputs, how a job ended, and an output of a called workflow',
      fn: async () => {
        expect(reportedFor({
          plan: { outputs: { runs: '', }, },
          release: { uses: './.github/workflows/called.yml', },
          tests: {
            needs: ['plan', 'release',],
            if: 'needs.plan.outputs.runs && needs.plan.result && toJSON(needs.plan.outputs) && needs.release.outputs.version',
          },
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
