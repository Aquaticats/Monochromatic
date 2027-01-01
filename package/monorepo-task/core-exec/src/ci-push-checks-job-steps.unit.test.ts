/**
 Controls for which steps of the four package-by-package jobs count: every step of the real workflow has a judgement,
 a step that only reads out is left out of the job's files, a judging step is kept, and a step nobody judged counts.

 @module
 */

import { readFileSync, } from 'node:fs';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  jobProgramFilesOf,
  jobTextOf,
  judgingStepsOf,
  judgingStepTextsOf,
  stepCountsForPackages,
  stepJudgementOf,
  stepsOfJob,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region Fixtures

/**
 The jobs whose steps are judged.
 */
const JUDGED_JOBS: readonly string[] = [
  'browser-tests',
  'closure-rust',
  'oxlint-packages',
  'package-tests',
];

/**
 The workflow that holds those jobs.
 */
const WORKFLOW_TEXT = readFileSync(
  fileURLToPath(new URL(
    '../../../../.github/workflows/push-checks.yml',
    import.meta.url,
  ),),
  'utf8',
);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: stepsOfJob.name,
      children: [
        it({
          name: 'reads a job\'s named steps in order',
          fn: async () => {
            /**
             A small job with two named steps.
             */
            const jobText = [
              '  a:',
              '    steps:',
              '      - name: First step',
              '        run: echo one',
              '      - name: Second step',
              '        run: echo two',
            ].join('\n',);
            expect(stepsOfJob(jobText,).map(function nameOf(step,): string {
              return step.name;
            },),).toStrictEqual([
              'First step',
              'Second step',
            ],);
          },
        },),
        it({
          name: 'reads no item of a needs list as a step, though its items stand where a step starts',
          fn: async () => {
            /**
             A job whose needs list holds two items at the indentation of a step's first line.
             */
            const jobText = [
              '  a:',
              '    needs:',
              '      - other-job',
              '      - another-job',
              '    steps:',
              '      - name: One',
              '        run: x',
            ].join('\n',);
            expect(stepsOfJob(jobText,).map(function nameOf(step,): string {
              return step.name;
            },),).toStrictEqual(['One',],);
          },
        },),
      ],
    },),
    describe({
      name: 'the real workflow\'s four jobs',
      children: [
        it({
          name: 'has a judgement for every step of each job, so a new step fails until somebody judges it',
          fn: async () => {
            for (const job of JUDGED_JOBS) {
              /**
               The job's steps.
               */
              const steps = stepsOfJob(jobTextOf({
                workflowText: WORKFLOW_TEXT,
                job,
              },),);
              expect(steps.length,).toBeGreaterThan(0,);
              for (const step of steps) {
                /**
                 The table's judgement of this step.
                 */
                const judgement = stepJudgementOf({
                  job,
                  step: step.name,
                },);
                expect([
                  job,
                  step.name,
                  judgement.present,
                ],).toStrictEqual([
                  job,
                  step.name,
                  true,
                ],);
              }
            }
          },
        },),
        it({
          name: 'leaves out the steps that read out, record or upload and keeps the preparing and judging steps',
          fn: async () => {
            for (const job of JUDGED_JOBS) {
              /**
               The job's text.
               */
              const jobText = jobTextOf({
                workflowText: WORKFLOW_TEXT,
                job,
              },);
              /**
               The judging steps.
               */
              const kept = judgingStepsOf({
                job,
                jobText,
              },);
              expect(kept.some(function records(step,): boolean {
                return step.name.startsWith('record ',);
              },),).toBe(false,);
              expect(kept.some(function gates(step,): boolean {
                return step.name === 'End this job red when a check failed';
              },),).toBe(false,);
              expect(kept.some(function uploads(step,): boolean {
                return step.name === 'Keep what a red window test left';
              },),).toBe(false,);
            }
          },
        },),
      ],
    },),
    describe({
      name: judgingStepTextsOf.name,
      children: [
        it({
          name: 'keeps a judging step\'s program, leaves out a read-out step\'s, and counts a step nobody judged',
          fn: async () => {
            /**
             An invented workflow with one judged, one read-out and one new step.
             */
            const workflowText = [
              'jobs:',
              '  closure-rust:',
              '    steps:',
              '      - name: Check out this commit',
              '        run: node package/monorepo-task/core-exec/src/judging-program.ts',
              '      - name: End this job red when a check failed',
              '        run: node package/monorepo-task/core-exec/src/read-out-program.ts',
              '      - name: A step nobody has judged',
              '        run: node package/monorepo-task/core-exec/src/new-program.ts',
            ].join('\n',);
            /**
             The invented programs' texts.
             */
            const texts = new Map<string, string>([
              [
                '.github/workflows/push-checks.yml',
                workflowText,
              ],
              [
                'package/monorepo-task/core-exec/src/judging-program.ts',
                'export {};\n',
              ],
              [
                'package/monorepo-task/core-exec/src/read-out-program.ts',
                'export {};\n',
              ],
              [
                'package/monorepo-task/core-exec/src/new-program.ts',
                'export {};\n',
              ],
            ],);
            /**
             The job's text.
             */
            const jobText = jobTextOf({
              workflowText,
              job: 'closure-rust',
            },);
            expect(stepCountsForPackages({
              job: 'closure-rust',
              step: 'A step nobody has judged',
            },),).toBe(true,);
            expect(judgingStepTextsOf({
              job: 'closure-rust',
              jobText,
            },),).not.toContain('read-out-program.ts',);
            /**
             The job files read from the invented commit.
             */
            const files = await jobProgramFilesOf({
              job: 'closure-rust',
              buildTextOf: function noBuild() {
                return '';
              },
              textsOf: async function textsOf(paths: readonly string[],) {
                return new Map(paths.flatMap(function present(path: string,) {
                  /**
                   The file's text when the commit holds it.
                   */
                  const text = texts.get(path,);
                  return text === undefined ? [] : [[path, text,] as const,];
                },),);
              },
              folderOfName: new Map(),
            },);
            expect(files,).toContain('package/monorepo-task/core-exec/src/judging-program.ts',);
            expect(files,).toContain('package/monorepo-task/core-exec/src/new-program.ts',);
            expect(files,).not.toContain('package/monorepo-task/core-exec/src/read-out-program.ts',);
          },
        },),
      ],
    },),
  ],
},);
