/**
 Controls for judging a change of the push-check workflow per job: comments and other jobs do not count, top-level settings
 that reach every job do, and whatever cannot be followed counts as a change.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  allClosurePackages,
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  jobOfCheck,
  pathsForWorkflowJobOf,
  PUSH_CHECKS_WORKFLOW_PATH,
  workflowJobChangeOfRange,
  workflowJobChangedOf,
  workflowRelevantPartOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  coverageOf,
  decideOxlintCheck,
  type ChangedPaths,
  type DependencyGraph,
  manifestGraphOf,
  NOTHING_FOUND,
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
  planOf,
  present,
  selectOxlintPackages,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import measured from './ci-push-checks-workflow-job-change-measured-ranges/fixture.json' with { type: 'json', };

//region Fixtures

const BASE = '1'.repeat(40,);
const HEAD = '2'.repeat(40,);
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};

type DecisionCase = {
  readonly before: string;
  readonly after: string;
  readonly runs: boolean;
  readonly packages: string;
};

const WORKFLOW = [
  'name: push checks',
  'on:',
  '  push:',
  "    branches: ['main']",
  'env:',
  '  SHARED: one',
  'defaults:',
  '  run:',
  '    shell: bash',
  'permissions:',
  '  contents: read',
  'concurrency:',
  '  group: push',
  'jobs:',
  '  oxlint-packages:',
  '    needs: quick',
  '    if: always()',
  '    timeout-minutes: 30',
  '    steps:',
  '      - name: lint',
  '        run: echo one',
  '  closure-rust:',
  '    needs: quick',
  '    if: always()',
  '    timeout-minutes: 30',
  '    steps:',
  '      - name: closure',
  '        run: echo closure',
  '  other:',
  '    runs-on: ubuntu-latest',
  '    steps:',
  '      - name: other',
  '        run: echo other',
].join('\n',);

function rangeOf(paths: readonly string[],): ChangedPaths {
  return { start: BASE, paths: new Set(paths,), };
}

function catalogueCheck(id: string,): PushCheck {
  const check = CHECK_CATALOGUE.find((candidate,) => candidate.id === id,);
  if (check === undefined) throw new Error(`no check ${id}`);
  return check;
}

//endregion

//region Reading

await describe({
  name: 'the workflow this checkout holds',
  children: [
    it({
      name: 'can be followed for the job of every check, so no check selects every package for want of reading it',
      fn: async () => {
        const text = readFileSync(join(REPOSITORY_ROOT, PUSH_CHECKS_WORKFLOW_PATH,), 'utf8',);
        const unread = CHECK_CATALOGUE.filter((check,) => !workflowRelevantPartOf({ text, job: check.job, },).present,);
        expect(unread.map((check,) => check.id,),).toStrictEqual([],);
      },
    }),
    it({
      name: 'gives a job its own lines and none of the next job',
      fn: async () => {
        const part = workflowRelevantPartOf({ text: WORKFLOW, job: 'closure-rust', },);
        if (!part.present) throw new Error('the job was not found');
        expect(part.value,).toContain('run: echo closure',);
        expect(part.value,).toContain('SHARED: one',);
        for (const other of ['run: echo one', 'run: echo other', 'group: push', 'branches',]) expect(part.value,).not.toContain(other,);
      },
    }),
  ],
},);

//endregion

//region Job scope and comparison

await describe({
  name: 'what a workflow change means for one job',
  children: [
    it({
      name: 'ignores comments, the order of jobs, and name, on and concurrency changes, but keeps settings that reach every job',
      fn: async () => {
        const reordered = [
          '# a comment changes nothing',
          'concurrency:',
          '  group: push-renamed',
          'name: renamed',
          'env:',
          '  SHARED: one',
          'defaults:',
          '  run:',
          '    shell: bash',
          'permissions:',
          '  contents: read',
          'on:',
          '  pull_request:',
          '    branches: [main]',
          'jobs:',
          '  other:',
          '    runs-on: ubuntu-latest',
          '  oxlint-packages:',
          '    # a comment inside the job',
          '    needs: quick',
          '    if: always()',
          '',
          '    timeout-minutes: 30',
          '    steps:',
          '      - name: lint',
          '        run: echo one',
          '  closure-rust:',
          '    needs: quick',
        ].join('\n',);
        expect(workflowJobChangedOf({ before: WORKFLOW, after: reordered, job: 'oxlint-packages', },)).toBe(false,);
        for (const change of [
          WORKFLOW.replace('  SHARED: one', '  SHARED: two',),
          WORKFLOW.replace('    shell: bash', '    shell: sh',),
          WORKFLOW.replace('  contents: read', '  contents: write',),
          WORKFLOW.replace('concurrency:', 'a-key-nobody-listed: x\nconcurrency:',),
        ]) {
          expect(workflowJobChangedOf({ before: WORKFLOW, after: change, job: 'oxlint-packages', },),).toBe(true,);
        }
      },
    }),
    it({
      name: 'counts what can change whether or how the job runs: needs, if and timeout-minutes',
      fn: async () => {
        for (const change of [
          WORKFLOW.replace('    needs: quick\n    if: always()', '    needs: plan\n    if: always()',),
          WORKFLOW.replace('    if: always()', "    if: needs.choose-checks.outputs.x == 'true'",),
          WORKFLOW.replace('    timeout-minutes: 30', '    timeout-minutes: 5',),
        ]) {
          expect(workflowJobChangedOf({ before: WORKFLOW, after: change, job: 'oxlint-packages', },),).toBe(true,);
        }
      },
    }),
    it({
      name: 'keeps a change of another job out of this job, but counts its own changes',
      fn: async () => {
        expect(workflowJobChangedOf({
          before: WORKFLOW,
          after: WORKFLOW.replace('run: echo other', 'run: echo changed',),
          job: 'oxlint-packages',
        },)).toBe(false,);
        expect(workflowJobChangedOf({
          before: WORKFLOW,
          after: WORKFLOW.replace('run: echo closure', 'run: echo changed',),
          job: 'oxlint-packages',
        },)).toBe(false,);
        expect(workflowJobChangedOf({
          before: WORKFLOW,
          after: WORKFLOW.replace('run: echo closure', 'run: echo changed',),
          job: 'closure-rust',
        },)).toBe(true,);
      },
    }),
    it({
      name: 'takes the job from the repository catalogue rather than a second list',
      fn: async () => {
        for (const check of CHECK_CATALOGUE) {
          expect(jobOfCheck({ checkId: check.id, },)).toStrictEqual(present(check.job,),);
        }
        expect(jobOfCheck({ checkId: 'no-such-check', },)).toStrictEqual(NOTHING_FOUND,);
        const workflow = [
          'jobs:',
          '  music-player-android-app:',
          '    runs-on: ubuntu-latest',
          '    timeout-minutes: 30',
          '  quick:',
          '    runs-on: ubuntu-latest',
        ].join('\n',);
        const childChanged = workflow.replace('timeout-minutes: 30', 'timeout-minutes: 40',);
        const planChanged = workflow.replace('  quick:\n    runs-on: ubuntu-latest', '  quick:\n    runs-on: ubuntu-24.04',);
        expect(workflowJobChangedOf({
          before: workflow,
          after: childChanged,
          job: 'music-player-android-app',
        },)).toBe(true,);
        expect(workflowJobChangedOf({
          before: workflow,
          after: childChanged,
          job: 'quick',
        },)).toBe(false,);
        expect(workflowJobChangedOf({
          before: workflow,
          after: planChanged,
          job: 'music-player-android-app',
        },)).toBe(false,);
      },
    }),
    it({
      name: 'counts a change when either commit is unreadable, unparsable or lacks the job',
      fn: async () => {
        expect(workflowJobChangedOf({ before: '', after: WORKFLOW, job: 'oxlint-packages', },)).toBe(true,);
        expect(workflowJobChangedOf({ before: WORKFLOW, after: '', job: 'oxlint-packages', },)).toBe(true,);
        expect(workflowJobChangedOf({
          before: WORKFLOW,
          after: 'jobs:\n  oxlint-packages: [oops\n',
          job: 'oxlint-packages',
        },)).toBe(true,);
        expect(workflowJobChangedOf({
          before: WORKFLOW,
          after: WORKFLOW.replace('  oxlint-packages:\n', '  oxlint-packages-renamed:\n',),
          job: 'oxlint-packages',
        },)).toBe(true,);
        expect(workflowRelevantPartOf({ text: WORKFLOW, job: 'missing', },).present,).toBe(false,);
        // An alias takes its value from an anchor, which another job can hold.
        const aliased = WORKFLOW.replace('        run: echo one', '        run: *shared',);
        expect(workflowJobChangedOf({ before: aliased, after: aliased, job: 'oxlint-packages', },)).toBe(true,);
        // A script's own line that only looks like a comment counts.
        const scripted = WORKFLOW.replace('        run: echo one', '        run: |\n          #!/bin/sh',);
        expect(workflowJobChangedOf({
          before: scripted,
          after: scripted.replace('#!/bin/sh', '#!/bin/bash',),
          job: 'oxlint-packages',
        },)).toBe(true,);
        expect(await workflowJobChangeOfRange({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          checkId: OXLINT_PACKAGES_CHECK_ID,
          headCommit: HEAD,
          textAt: async ({ commit, }: { readonly commit: string; }) => commit === BASE ? '' : WORKFLOW,
        },)).toStrictEqual({ workflowJobChanged: true, },);
      },
    }),
  ],
});

//endregion

//region Selection and coverage

const CARGO_FOLDERS: ReadonlySet<string> = new Set(['package/a/core', 'package/b/core', 'package/c/core',],);

await describe({
  name: 'the checks that share the workflow file',
  children: [
    it({
      name: 'selects every Oxlint package only when the workflow changed the Oxlint job part',
      fn: async () => {
        expect(selectOxlintPackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          redPackages: [],
          workflowJobChanged: false,
        },),).toStrictEqual({ all: false, packages: [], },);
        expect(selectOxlintPackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          redPackages: [],
          workflowJobChanged: true,
        },),).toStrictEqual({
          all: true,
          packages: [],
          reason: `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed, so it lints every package`,
        },);
        expect(selectOxlintPackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          redPackages: [],
        },),).toStrictEqual({
          all: true,
          packages: [],
          reason: `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed, so it lints every package`,
        },);
        const otherChanged = WORKFLOW.replace('run: echo other', 'run: echo changed',);
        const ownChanged = WORKFLOW.replace('run: echo one', 'run: echo changed',);
        const cases: readonly DecisionCase[] = [
          { before: WORKFLOW, after: otherChanged, runs: false, packages: '', },
          { before: WORKFLOW, after: ownChanged, runs: true, packages: OXLINT_ALL_PACKAGES, },
        ];
        const decisions = await Promise.all(cases.map(
          async function decisionOf(one: DecisionCase,): Promise<{ readonly run: boolean; readonly packages: string; }> {
            const decision = await decideOxlintCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
              changedPathsFrom: async () => rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
              graph: NO_DECLARATIONS,
              headCommit: HEAD,
              textAt: async ({ commit, path, },) => path === PUSH_CHECKS_WORKFLOW_PATH
                ? (commit === BASE ? one.before : one.after)
                : '',
            },);
            return {
              run: decision.run,
              packages: decision.packages,
            };
          },
        ),);
        expect(decisions,).toStrictEqual(cases.map(function expectedOf(
          one: DecisionCase,
        ): { readonly run: boolean; readonly packages: string; } {
          return {
            run: one.runs,
            packages: one.packages,
          };
        },),);
      },
    }),
    it({
      name: 'selects every Rust package only when the workflow changed the closure job part',
      fn: async () => {
        expect(selectClosurePackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          cargoFolders: CARGO_FOLDERS,
          redPackages: [],
          workflowJobChanged: false,
        },),).toStrictEqual({ all: false, packages: [], },);
        expect(selectClosurePackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          cargoFolders: CARGO_FOLDERS,
          redPackages: [],
          workflowJobChanged: true,
        },),).toStrictEqual({
          all: true,
          packages: ['package/a/core', 'package/b/core', 'package/c/core',],
          reason: `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed, so it checks every Rust package`,
        },);
        expect(selectClosurePackages({
          changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          graph: NO_DECLARATIONS,
          cargoFolders: CARGO_FOLDERS,
          redPackages: [],
        },),).toStrictEqual({
          all: true,
          packages: ['package/a/core', 'package/b/core', 'package/c/core',],
          reason: `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed, so it checks every Rust package`,
        },);
        expect(allClosurePackages({ cargoFolders: CARGO_FOLDERS, },),).toStrictEqual([
          'package/a/core',
          'package/b/core',
          'package/c/core',
        ],);
      },
    }),
    it({
      name: 'measures every other check by the same joined job, and keeps a whole-tree check selecting',
      fn: async () => {
        const paths = [PUSH_CHECKS_WORKFLOW_PATH,];
        for (const id of ['music-player-android-app', 'linter-kotlin', 'catalog-specifiers',]) {
          const check = catalogueCheck(id,);
          expect(coverageOf({ check, changed: rangeOf(paths,), graph: NO_DECLARATIONS, workflowJobChanged: false, },).changeCount,).toBe(0,);
          expect(coverageOf({ check, changed: rangeOf(paths,), graph: NO_DECLARATIONS, workflowJobChanged: true, },).changeCount,).toBe(1,);
        }
        const lint = catalogueCheck('lint',);
        expect(coverageOf({ check: lint, changed: rangeOf(paths,), graph: NO_DECLARATIONS, workflowJobChanged: false, },).changeCount,).toBe(1,);
        const wholeTree = CHECK_CATALOGUE.find((check,) => check.wholeTree,);
        if (wholeTree === undefined) throw new Error('no whole-tree check');
        expect(coverageOf({ check: wholeTree, changed: rangeOf(paths,), graph: NO_DECLARATIONS, workflowJobChanged: false, },).changeCount,).toBe(1,);
      },
    }),
    it({
      name: 'leaves a change of any other path as it was when the workflow job part did not change',
      fn: async () => {
        const before = WORKFLOW;
        const after = WORKFLOW.replace('run: echo other', 'run: echo changed',);
        const decisions = await planOf({
          kind: 'push-main',
          headCommit: HEAD,
          baseCommit: '',
          dayStart: '',
          checks: [catalogueCheck(OXLINT_PACKAGES_CHECK_ID,),],
          graph: NO_DECLARATIONS,
          cargoFolders: CARGO_FOLDERS,
          recordOf: () => ({ kind: 'found', commit: BASE, state: 'state=0', }),
          changedPathsFrom: async () => rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
          textAt: async ({ commit, path, },) => path === PUSH_CHECKS_WORKFLOW_PATH
            ? (commit === BASE ? before : after)
            : '',
        },);
        expect(decisions[0]?.run,).toBe(false,);
        expect(pathsForWorkflowJobOf({ paths: [PUSH_CHECKS_WORKFLOW_PATH, 'BUILD',], workflowJobChanged: false, },),).toStrictEqual(['BUILD',],);
        expect(pathsForWorkflowJobOf({ paths: [PUSH_CHECKS_WORKFLOW_PATH, 'BUILD',], workflowJobChanged: true, },),).toStrictEqual([PUSH_CHECKS_WORKFLOW_PATH, 'BUILD',],);
      },
    }),
  ],
},);

//endregion

//region Recorded ranges

await describe({
  name: 'the recorded ranges of main',
  children: [
    it({
      name: 'counts a changed workflow only for the Oxlint and closure jobs whose own part changed',
      fn: async () => {
        const oxlintJob = jobOfCheck({ checkId: OXLINT_PACKAGES_CHECK_ID, },);
        const closureJob = jobOfCheck({ checkId: 'closure-rust', },);
        if ((!oxlintJob.present) || (!closureJob.present)) throw new Error('the checks are not in the catalogue');
        const oxlintChanges: boolean[] = [];
        for (const range of measured.ranges) {
          const paths = range.paths.split('\n',).filter((path,) => path !== '',);
          expect(paths,).toContain(PUSH_CHECKS_WORKFLOW_PATH,);
          const before = measured.workflows[range.before as keyof typeof measured.workflows] ?? '';
          const after = measured.workflows[range.after as keyof typeof measured.workflows] ?? '';
          const oxChanged = workflowJobChangedOf({ before, after, job: oxlintJob.value, },);
          oxlintChanges.push(oxChanged,);
          const closureChanged = workflowJobChangedOf({ before, after, job: closureJob.value, },);
          const withoutWorkflow = rangeOf(paths.filter((path,) => path !== PUSH_CHECKS_WORKFLOW_PATH,),);
          const oxBefore = selectOxlintPackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, redPackages: [], },);
          expect(oxBefore.all,).toBe(true,);
          const oxAfter = selectOxlintPackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, redPackages: [], workflowJobChanged: oxChanged, },);
          const oxWithout = selectOxlintPackages({ changed: withoutWorkflow, graph: NO_DECLARATIONS, redPackages: [], },);
          expect({ all: oxAfter.all, packages: oxAfter.packages, },).toStrictEqual(
            oxChanged ? { all: true, packages: [], } : { all: oxWithout.all, packages: oxWithout.packages, },
          );
          const closureBefore = selectClosurePackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], },);
          expect(closureBefore.all,).toBe(true,);
          const closureAfter = selectClosurePackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], workflowJobChanged: closureChanged, },);
          const closureWithout = selectClosurePackages({ changed: withoutWorkflow, graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], },);
          expect({ all: closureAfter.all, packages: closureAfter.packages, },).toStrictEqual(
            closureChanged
              ? { all: true, packages: ['package/a/core', 'package/b/core', 'package/c/core',], }
              : { all: closureWithout.all, packages: closureWithout.packages, },
          );
          const workflowOnly = rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],);
          expect(selectOxlintPackages({ changed: workflowOnly, graph: NO_DECLARATIONS, redPackages: [], workflowJobChanged: oxChanged, },).all,).toBe(oxChanged,);
          expect(selectClosurePackages({ changed: workflowOnly, graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], workflowJobChanged: closureChanged, },).all,).toBe(closureChanged,);
        }
        // The record holds a range of each kind.
        expect(new Set(oxlintChanges,),).toStrictEqual(new Set([true, false,],),);
      },
    }),
    it({
      name: 'ignores the quick job lines of run 51887156602, while its changed choosing programs still count',
      fn: async () => {
        const range = measured.ranges.find((candidate,) => candidate.range === 'bd2a58d..06aed1e6712',);
        if (range === undefined) throw new Error('the run 51887156602 range is not in the fixture');
        const paths = range.paths.split('\n',).filter((path,) => path !== '',);
        const before = measured.workflows[range.before as keyof typeof measured.workflows] ?? '';
        const after = measured.workflows[range.after as keyof typeof measured.workflows] ?? '';
        for (const job of ['quick', 'oxlint-packages', 'closure-rust',]) {
          expect(workflowRelevantPartOf({ text: before, job, },).present,).toBe(true,);
          expect(workflowRelevantPartOf({ text: after, job, },).present,).toBe(true,);
        }
        expect(workflowJobChangedOf({ before, after, job: 'quick', },),).toBe(true,);
        for (const job of ['oxlint-packages', 'closure-rust',]) {
          expect(workflowJobChangedOf({ before, after, job, },),).toBe(false,);
        }
        const workflowOnly = rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],);
        expect(selectOxlintPackages({ changed: workflowOnly, graph: NO_DECLARATIONS, redPackages: [], workflowJobChanged: false, },).all,).toBe(false,);
        expect(selectClosurePackages({ changed: workflowOnly, graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], workflowJobChanged: false, },).all,).toBe(false,);
        const choosing = paths.filter(function isChoosing(path: string,): boolean {
          return path.startsWith('package/monorepo-task/core-exec/src/ci-push-checks-',)
            && path.endsWith('.ts',)
            && (!path.endsWith('.unit.test.ts',));
        },);
        expect(choosing.length > 0,).toBe(true,);
        expect(selectOxlintPackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, redPackages: [], workflowJobChanged: false, },).all,).toBe(true,);
        expect(selectClosurePackages({ changed: rangeOf(paths,), graph: NO_DECLARATIONS, cargoFolders: CARGO_FOLDERS, redPackages: [], workflowJobChanged: false, },).all,).toBe(true,);
      },
    }),
  ],
},);

//endregion
