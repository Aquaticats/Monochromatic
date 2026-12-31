/**
 Cases for the nightly container tests check: which tasks it finds in `BUILD` files, which changes select them, which
 runs start it, how a job runs its tasks, and how its record is read.

 The `BUILD` texts are stand-ins written in the shape of the committed files. The last suite reads the checkout's own
 files, so a renamed target fails here and not at night.

 The nextest lines are copied from `ci-push-checks-rust-tests-run.unit.test.ts`, which captured them from cargo-nextest
 0.9.154 on 2026-12-24.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';

import {
  carryTokenOf,
  CHECK_CATALOGUE,
  CONTAINER_TEST_EXEMPTIONS,
  CONTAINER_TEST_EXTRA_TASKS,
  CONTAINER_TEST_NEEDS,
  containerRedReasonOf,
  containerSummaryLinesOf,
  containerTestTaskNamesOf,
  containerTestsShardMatrixOf,
  containerTestsShardTasksOf,
  decideContainerTestsCheck,
  isContainerTaskAddress,
  isContainerTestCandidateName,
  namedContainerTestsDecisionOf,
  recordEntriesInJobsOf,
  recordStepNameOf,
  runContainerTasks,
  selectContainerTests,
  stepsBeforeTask,
  testableContainerTasksOf,
  setupNeedsOfTasks,
  type ContainerTestNeed,
  type PushCheck,
  type TestableContainerTasks,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { targetsIn, } from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region Stand-in BUILD files

/**
 The root `BUILD`: the files every test is given, and one package's declared input outside it.
 */
const ROOT_BUILD = [
  'files(name="sandbox_root_inputs", sources=["pants.toml", "pnpm-lock.yaml"])',
  'files(name="sandbox_tools", sources=["package/monorepo-task/core-exec/src/**"])',
  'files(name="external_inputs_package_a_app", sources=["notes/shared.txt"])',
  'files(name="gitignore", sources=[".gitignore"])',
].join('\n',);

/**
 One `adhoc_tool` target of the generated shape.

 @param name - its name

 @param programs - the programs it declares

 @param after - what it runs after

 @param script - the script Node is given

 @returns the target's text

 @example
 ```ts
 targetText({ name: 'test.wrap', programs: ['//:podman'] });
 ```
 */
function targetText({
  name,
  programs = [],
  after = [':sources',],
  script = 'run()',
}: {
  readonly name: string;
  readonly programs?: readonly string[];
  readonly after?: readonly string[];
  readonly script?: string;
},): string {
  return [
    'adhoc_tool(',
    `    name="${name}",`,
    '    runnable="//:node",',
    `    args=["-e", "${script}"],`,
    `    execution_dependencies=[${after.map(function quoted(address: string,): string {
      return `"${address}"`;
    },).join(', ',)}],`,
    ...(programs.length === 0
      ? []
      : [`    runnable_dependencies=[${programs.map(function quoted(address: string,): string {
        return `"${address}"`;
      },).join(', ',)}],`,]),
    ')',
    '',
  ].join('\n',);
}

/**
 The package `a/app`: a task that declares Podman, one named for a container, a composite whose step declares it, and
 tasks the check leaves alone.
 */
const APP_BUILD = [
  'files(name="sources", sources=["**/*"])',
  targetText({ name: 'test.wrap', programs: ['//:podman',], after: [':sources', '//package/a/base:image',], },),
  targetText({ name: 'test.container', },),
  targetText({ name: 'test.guards', after: [':_test.guards_step_0',], script: '', },),
  targetText({ name: '_test.guards_step_0', programs: ['//:podman',], },),
  targetText({ name: 'test.all', after: [':test.wrap',], script: '', },),
  targetText({ name: 'test.host', },),
  targetText({ name: 'inspect.probe', },),
  targetText({ name: 'test', programs: ['//:podman',], },),
  targetText({ name: 'test.unit', programs: ['//:podman',], },),
  targetText({ name: 'test.wayland', programs: ['//:podman',], },),
  targetText({ name: 'test.mutation.container', programs: ['//:podman',], },),
  targetText({ name: 'smoke.container', },),
  targetText({ name: 'lint.container', programs: ['//:podman',], },),
  targetText({ name: 'image', programs: ['//:podman',], },),
  'run_shell_command(\n    name="test.shell",\n    command="exec run",\n    runnable_dependencies=["//:podman"],\n)\n',
].join('\n',);

/**
 The package `a/base`, whose image the first task of `a/app` runs after.
 */
const BASE_BUILD = [
  'files(name="sources", sources=["**/*"])',
  targetText({ name: 'image', programs: ['//:podman',], },),
].join('\n',);

/**
 A package whose one container task no other package reads.
 */
const OTHER_BUILD = [
  'files(name="sources", sources=["**/*"])',
  targetText({ name: 'test.container', },),
].join('\n',);

/**
 What the stand-in packages give the check to run.

 @param exemptions - the exempted addresses

 @param otherChecksTasks - the tasks other checks run

 @returns the testable tasks

 @example
 ```ts
 testableOf({});
 ```
 */
function testableOf({
  exemptions = [],
  otherChecksTasks = [],
}: {
  readonly exemptions?: readonly string[];
  readonly otherChecksTasks?: readonly string[];
},): TestableContainerTasks {
  return testableContainerTasksOf({
    buildFiles: new Map([
      ['package/a/app', APP_BUILD,],
      ['package/a/base', BASE_BUILD,],
      ['package/a/other', OTHER_BUILD,],
    ],),
    rootBuildText: ROOT_BUILD,
    otherChecksTasks,
    exemptions: exemptions.map(function exemptionOf(address: string,) {
      return {
        address,
        reason: 'stand-in',
      };
    },),
  },);
}

//endregion Stand-in BUILD files

//region Stand-in plan inputs

/**
 The graph: nothing depends on anything through a manifest.
 */
const NO_GRAPH = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 The commit a record names.
 */
const RECORDED = 'a'.repeat(40,);

/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);

/**
 A tool lock with some rows.

 @param versions - each tool's version

 @returns the lock's text

 @example
 ```ts
 toolLock({ rust: '1' });
 ```
 */
function toolLock(versions: Readonly<Record<string, string>>,): string {
  return JSON.stringify({
    tools: Object.fromEntries(Object.entries(versions,)
      .map(function rowOf([name, version,],) {
        return [name, { version, },];
      },),),
  },);
}

/**
 The rows every stand-in lock holds.
 */
const ROWS = {
  node: '1',
  pnpm: '1',
  pants: '1',
  rust: '1',
  'cargo:cargo-nextest': '1',
  'cargo:monochromatic-cargo-shadow': '1',
  zig: '1',
  'cargo:cargo-about': '1',
  bun: '1',
};

/**
 What one change of some paths selects among the stand-in tasks.

 @param paths - the changed paths

 @param redTasks - the tasks the record says were red

 @param testable - what can be run

 @param needs - the needs data

 @param after - the tool lock at the head

 @returns the selected addresses, or `every`

 @example
 ```ts
 await selectionOf({ paths: ['package/a/other/x'] });
 ```
 */
async function selectionOf({
  paths,
  redTasks = [],
  testable = testableOf({},),
  needs = [],
  after = toolLock(ROWS,),
}: {
  readonly paths: readonly string[];
  readonly redTasks?: readonly string[];
  readonly testable?: TestableContainerTasks;
  readonly needs?: readonly ContainerTestNeed[];
  readonly after?: string;
},): Promise<readonly string[] | 'every'> {
  /**
   The selection.
   */
  const selection = await selectContainerTests({
    changed: {
      start: RECORDED,
      paths: new Set(paths,),
    },
    redTasks,
    graph: NO_GRAPH,
    testable,
    headCommit: HEAD,
    textAt: async function textAt({ commit, },): Promise<string> {
      return commit === RECORDED ? toolLock(ROWS,) : after;
    },
    needs,
  },);
  return selection.all ? 'every' : selection.packages;
}

/**
 The check of this id in the catalogue.

 @param id - the check's id

 @returns the check

 @example
 ```ts
 catalogued('container-tests');
 ```
 */
function catalogued(id: string,): PushCheck {
  /**
   The check, when the catalogue holds it.
   */
  const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`no check ${id}`,);
  return check;
}

/**
 The decision for one kind of run of the stand-in packages.

 @param kind - the kind of run

 @param record - what the store answered

 @param isNamed - whether a manual run names the check

 @param paths - what changed since the record

 @returns the decision

 @example
 ```ts
 await decisionOf({ kind: 'schedule', record: { kind: 'absent' } });
 ```
 */
async function decisionOf({
  kind,
  record = { kind: 'absent', },
  isNamed = false,
  paths = [],
}: {
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly record?: Parameters<typeof decideContainerTestsCheck>[0]['record'];
  readonly isNamed?: boolean;
  readonly paths?: readonly string[];
},) {
  return await decideContainerTestsCheck({
    record,
    kind,
    isNamed,
    requestChanged: {
      start: 'whole-tree',
      paths: new Set<string>(),
    },
    changedPathsFrom: async function changedSince(start: string,) {
      return {
        start,
        paths: new Set(paths,),
      };
    },
    graph: NO_GRAPH,
    testable: testableOf({},),
    headCommit: HEAD,
    textAt: async function textAt(): Promise<string> {
      return '';
    },
  },);
}

//endregion Stand-in plan inputs

//region Stand-in runs

/**
 A nextest run that passed one test.
 */
const PASSING = '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped';

/**
 A nextest run told to pass though it ran nothing.
 */
const RAN_NOTHING = '     Summary [   0.029s] 0 tests run: 0 passed, 1 skipped';

/**
 Runs some tasks with stand-ins that record what was asked.

 @param addresses - the tasks

 @param needs - the needs data

 @param failing - the needs and tasks that end with status 1

 @param deadline - when no further task starts

 @returns what was asked in order, what became of each task, and the lines printed

 @example
 ```ts
 await standInRun({ addresses: ['//package/a/app:test.wrap'] });
 ```
 */
async function standInRun({
  addresses,
  needs = [],
  failing = [],
  deadline,
}: {
  readonly addresses: readonly string[];
  readonly needs?: readonly ContainerTestNeed[];
  readonly failing?: readonly string[];
  readonly deadline?: number;
},) {
  /**
   What was asked of the stand-ins, in order.
   */
  const asked: string[] = [];
  /**
   The lines printed.
   */
  const printed: string[] = [];
  /**
   The moment, which each stand-in run moves on by one second.
   */
  const clock = { now: 0, };
  /**
   What became of each task.
   */
  const outcomes = await runContainerTasks({
    addresses,
    cwd: '/checkout',
    ...(deadline === undefined ? {} : { deadline, }),
    now: function now(): number {
      return clock.now;
    },
    needs,
    crateFolders: new Set(['package/a/app',],),
    runNeed: async function runNeed({ word, },) {
      asked.push(word,);
      return {
        status: failing.includes(word,) ? 1 : 0,
        output: '',
      };
    },
    runTask: async function runTask({ address, },) {
      asked.push(address,);
      clock.now += 1_000;
      return {
        status: failing.includes(address,) ? 1 : 0,
        output: PASSING,
      };
    },
    freeSpace: async function freeSpace(): Promise<string> {
      return '1.0';
    },
    print: function print(line: string,): void {
      printed.push(line,);
    },
    printError: function printError(line: string,): void {
      printed.push(line,);
    },
  },);
  return {
    asked,
    outcomes,
    printed,
  };
}

//endregion Stand-in runs

//region This checkout

/**
 The repository root, which a test file does not run from.
 */
const ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The text of each package's `BUILD` file, by its folder.
 */
const CHECKOUT_BUILD_FILES = new Map(execFileSync(
  'git',
  ['ls-files', '-z', '--', 'package/*/*/BUILD', EXCLUDE_GAMES,],
  {
    cwd: ROOT,
    encoding: 'utf8',
  },
)
  .split('\0',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },)
  .map(function folderAndText(path: string,) {
    return [
      path.slice(0, -'/BUILD'.length,),
      readFileSync(join(ROOT, path,), 'utf8',),
    ] as const;
  },),);

/**
 The addresses of every task of this checkout the check would run with some exemptions.

 @param exemptions - the exemptions

 @returns the testable tasks

 @example
 ```ts
 checkoutTasks([]);
 ```
 */
function checkoutTasks(exemptions: typeof CONTAINER_TEST_EXEMPTIONS,): TestableContainerTasks {
  return testableContainerTasksOf({
    buildFiles: CHECKOUT_BUILD_FILES,
    rootBuildText: readFileSync(join(ROOT, 'BUILD',), 'utf8',),
    otherChecksTasks: CHECK_CATALOGUE.flatMap(function taskOf(check: PushCheck,): readonly string[] {
      return check.task === undefined ? [] : [check.task,];
    },),
    exemptions,
  },);
}

//endregion This checkout

await describe({
  name: '',
  children: [
    //region Finding the tasks
    describe({
      name: testableContainerTasksOf.name,
      children: [
        it({
          name: 'takes a test that declares Podman, one named for a container, a composite whose step declares it and a shell target',
          fn: async () => {
            expect([...testableOf({},).tested.keys(),].toSorted(),).toStrictEqual([
              '//package/a/app:test.container',
              '//package/a/app:test.guards',
              '//package/a/app:test.shell',
              '//package/a/app:test.wrap',
              '//package/a/other:test.container',
            ],);
          },
        },),
        it({
          name: 'leaves out a task another check runs, named as a task reference, and an exempted one',
          fn: async () => {
            expect([...testableOf({
              otherChecksTasks: ['//package/a/app:test:container',],
              exemptions: ['//package/a/app:test.wrap',],
            },).tested.keys(),].toSorted(),).toStrictEqual([
              '//package/a/app:test.guards',
              '//package/a/app:test.shell',
              '//package/a/other:test.container',
            ],);
          },
        },),
        it({
          name: 'takes an extra task its name and BUILD entry do not choose, and leaves it out when another check or an exemption names it',
          fn: async () => {
            /**
             The extra tasks a stand-in offers.
             */
            const extraTasks = [
              {
                address: '//package/a/app:inspect.probe',
                reason: 'stand-in',
              },
              {
                address: '//package/a/app:gone',
                reason: 'stand-in',
              },
            ];
            /**
             A package whose only task is an inspection no rule chooses.
             */
            const buildFiles = new Map([[
              'package/a/app',
              ['files(name="sources", sources=["**/*"])', targetText({ name: 'inspect.probe', },),].join('\n',),
            ],],);
            expect([...testableContainerTasksOf({
              buildFiles,
              rootBuildText: ROOT_BUILD,
              otherChecksTasks: [],
              exemptions: [],
              extraTasks,
            },).tested.keys(),],).toStrictEqual(['//package/a/app:inspect.probe',],);
            expect([...testableContainerTasksOf({
              buildFiles,
              rootBuildText: ROOT_BUILD,
              otherChecksTasks: ['//package/a/app:inspect.probe',],
              exemptions: [],
              extraTasks,
            },).tested.keys(),],).toStrictEqual([],);
            expect([...testableContainerTasksOf({
              buildFiles,
              rootBuildText: ROOT_BUILD,
              otherChecksTasks: [],
              exemptions: [{
                address: '//package/a/app:inspect.probe',
                reason: 'stand-in',
              },],
              extraTasks,
            },).tested.keys(),],).toStrictEqual([],);
          },
        },),
        it({
          name: 'says which other packages a task runs after and what it declares it reads outside its own and the shared block',
          fn: async () => {
            /**
             The task that runs after another package's image.
             */
            const task = testableOf({},).tested.get('//package/a/app:test.wrap',);
            expect(task?.taskDependencyFolders,).toStrictEqual(['package/a/base',],);
            expect(task?.outsideReads.toSorted(),).toStrictEqual(['notes/shared.txt', 'package/a/base/**/*',],);
          },
        },),
        it({
          name: 'reads a name as a test by its words, and leaves budgeted runs, other jobs\' suites and other families out',
          fn: async () => {
            /**
             Whether a name is taken.

             @param name - the name

             @returns whether it is

             @example
             ```ts
             isTaken('test.wrap'); // true
             ```
             */
            function isTaken(name: string,): boolean {
              return isContainerTestCandidateName(name,);
            }
            expect(['test.wrap', 'verify.container', 'native.test.container', 'test.integration',].map(function takenOf(name,) {
              return isTaken(name,);
            },),).toStrictEqual([true, true, true, true,],);
            expect(['test', 'test.unit', 'test.wayland', 'test.mutation.container', 'smoke.embedding.container',
              'fuzz.declared-types', 'lint.container', 'buildAndTest', '_test.container_step_0', 'image',]
              .filter(function takenOf(name,): boolean {
                return isTaken(name,);
              },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Finding the tasks
    //region Selecting
    describe({
      name: selectContainerTests.name,
      children: [
        it({
          name: 'selects the tasks of a changed package and of one that runs after its task, and no other',
          fn: async () => {
            expect(await selectionOf({ paths: ['package/a/other/src/x.ts',], },),)
              .toStrictEqual(['//package/a/other:test.container',],);
            expect(await selectionOf({ paths: ['package/a/base/Containerfile',], },),).toStrictEqual([
              '//package/a/app:test.container',
              '//package/a/app:test.guards',
              '//package/a/app:test.shell',
              '//package/a/app:test.wrap',
            ],);
            expect(await selectionOf({ paths: ['doc/readme.md',], },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'selects the tasks of a package whose need names a task of the changed one',
          fn: async () => {
            expect(await selectionOf({
              paths: ['package/a/base/x',],
              needs: [{
                of: 'package/a/other',
                needs: ['task://package/a/base:image',],
                reason: 'stand-in',
              },],
            },),).toContain('//package/a/other:test.container',);
          },
        },),
        it({
          name: 'selects a task that declares it reads the changed path outside its package',
          fn: async () => {
            expect(await selectionOf({ paths: ['notes/shared.txt',], },),).toStrictEqual([
              '//package/a/app:test.container',
              '//package/a/app:test.guards',
              '//package/a/app:test.shell',
              '//package/a/app:test.wrap',
            ],);
          },
        },),
        it({
          name: 'selects every task for a shared input, and for a moved row of the tool lock every task runs with',
          fn: async () => {
            expect(await selectionOf({ paths: ['package/test-harness/core-matrix/src/locked-rust-toolchain.ts',], },),)
              .toBe('every',);
            expect(await selectionOf({ paths: ['package/test-harness/core-matrix/src/container.ts',], },),).toStrictEqual([],);
            expect(await selectionOf({
              paths: ['chromapm.lock.json',],
              after: toolLock({ ...ROWS, rust: '2', },),
            },),).toBe('every',);
            expect(await selectionOf({
              paths: ['chromapm.lock.json',],
              after: toolLock({ ...ROWS, bun: '2', },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'keeps a red task the check still runs, and lets go of one it no longer does',
          fn: async () => {
            expect(await selectionOf({
              paths: [],
              redTasks: ['//package/a/other:test.container', '//package/a/gone:test.container',],
            },),).toStrictEqual(['//package/a/other:test.container',],);
          },
        },),
      ],
    },),
    //endregion Selecting
    //region Which runs start it
    describe({
      name: decideContainerTestsCheck.name,
      children: [
        it({
          name: 'starts for no push, no request and no manual run that does not name it, and records nothing there',
          fn: async () => {
            /**
             The decision of each of those kinds of run.
             */
            const decisions = await Promise.all((['push-main', 'push-other', 'request', 'dispatch',] as const)
              .map(async function decisionOfKind(kind,) {
                return await decisionOf({ kind, },);
              },),);
            for (const decision of decisions) {
              expect([decision.run, decision.record, decision.fail,],).toStrictEqual([false, 'never', false,],);
            }
          },
        },),
        it({
          name: 'runs every task for a manual run that names it, and records nothing',
          fn: async () => {
            /**
             The decision of the named run.
             */
            const decision = await decisionOf({ kind: 'dispatch', isNamed: true, },);
            expect([decision.run, decision.record, decision.packages.split(' ',).length,],).toStrictEqual([true, 'never', 5,],);
          },
        },),
        it({
          name: 'runs every task at night with no record, and only what changed and what was red with one',
          fn: async () => {
            expect((await decisionOf({ kind: 'schedule', },)).packages.split(' ',).length,).toBe(5,);
            /**
             A record of an earlier night, with one red task.
             */
            const record = {
              kind: 'found',
              commit: RECORDED,
              state: 'state=1://package/a/app:test.wrap',
            } as const;
            /**
             The decision when only the other package changed.
             */
            const decision = await decisionOf({
              kind: 'schedule',
              record,
              paths: ['package/a/other/x',],
            },);
            expect(decision.packages,).toBe('//package/a/app:test.wrap //package/a/other:test.container',);
            expect(decision.record,).toBe('on-success',);
          },
        },),
        it({
          name: 'starts no runner on a night with nothing changed and nothing red, and carries the pass',
          fn: async () => {
            /**
             The decision of the quiet night.
             */
            const decision = await decisionOf({
              kind: 'schedule',
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
            },);
            expect([decision.run, decision.record,],).toStrictEqual([false, 'always',],);
            expect(decision.reason,).toContain('container task',);
            expect(carryTokenOf({
              check: catalogued('container-tests',),
              kind: 'schedule',
              decision,
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
              headCommit: HEAD,
            },),).toBe(`state=0 passed=${HEAD}`,);
          },
        },),
        it({
          name: 'is reported failed without running when its record cannot be read',
          fn: async () => {
            /**
             The decision with an unreadable store.
             */
            const decision = await decisionOf({
              kind: 'schedule',
              record: {
                kind: 'unreadable',
                message: 'stand-in',
              },
            },);
            expect([decision.run, decision.fail,],).toStrictEqual([false, true,],);
          },
        },),
        it({
          name: 'is carried by the daily run alone, and a check of every push by a push alone',
          fn: async () => {
            /**
             A passed decision to carry.
             */
            const decision = {
              id: 'x',
              run: false,
              start: RECORDED,
              reason: '',
              record: 'always',
              fail: false,
            } as const;
            /**
             The record it carries from.
             */
            const record = { kind: 'found', commit: RECORDED, state: 'state=0', } as const;
            expect(carryTokenOf({ check: catalogued('container-tests',), kind: 'push-main', decision, record, headCommit: HEAD, },),)
              .toBe('',);
            expect(carryTokenOf({ check: catalogued('rust-tests',), kind: 'schedule', decision, record, headCommit: HEAD, },),)
              .toBe('',);
          },
        },),
        it({
          name: 'runs the named tasks and every task of a named package',
          fn: async () => {
            expect(namedContainerTestsDecisionOf({
              named: ['package/a/other', '//package/a/app:test.wrap',],
              testable: testableOf({},),
            },).packages,).toBe('//package/a/app:test.wrap //package/a/other:test.container',);
            expect(namedContainerTestsDecisionOf({
              named: ['package/a/base',],
              testable: testableOf({},),
            },).run,).toBe(false,);
          },
        },),
      ],
    },),
    //endregion Which runs start it
    //region The record
    describe({
      name: recordEntriesInJobsOf.name,
      children: [
        it({
          name: 'joins the red tasks of every leg, and reads no record while a leg is missing',
          fn: async () => {
            /**
             The record step's name up to its state.
             */
            const base = recordStepNameOf({ check: catalogued('container-tests',), },);
            /**
             One leg's successful record step.

             @param state - the tokens after the marker

             @returns the job's steps

             @example
             ```ts
             leg('state=0 part=1/2');
             ```
             */
            function leg(state: string,) {
              return [{
                name: `${base} ${state}`,
                succeeded: true,
              },];
            }
            expect(recordEntriesInJobsOf({
              jobs: [
                leg('state=1://package/a/app:test.wrap part=1/2',),
                leg('state=1://package/a/other:test.container part=2/2',),
              ],
              checks: CHECK_CATALOGUE,
            },).get('container-tests',)?.state,).toBe('state=2://package/a/app:test.wrap,//package/a/other:test.container',);
            expect(recordEntriesInJobsOf({
              jobs: [leg('state=0 part=1/2',),],
              checks: CHECK_CATALOGUE,
            },).has('container-tests',),).toBe(false,);
          },
        },),
        it({
          name: 'names a red task by its address, which the state token can hold',
          fn: async () => {
            expect(isContainerTaskAddress('//package/a/app:test.wrap',),).toBe(true,);
            expect(['package/a/app', '//package/a/app', '//package/a/app:', '//:test',]
              .filter(function isAddress(text,): boolean {
                return isContainerTaskAddress(text,);
              },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion The record
    //region Running a job
    describe({
      name: runContainerTasks.name,
      children: [
        it({
          name: 'meets the needs of a task and of the tasks it needs first, and runs a needed task once',
          fn: async () => {
            /**
             The run of two tasks of which the second needs the first.
             */
            const run = await standInRun({
              addresses: ['//package/a/app:test.wrap', '//package/a/app:test.shell',],
              needs: [
                {
                  of: '//package/a/app:test.wrap',
                  needs: ['task://package/a/app:test.shell',],
                  reason: 'stand-in',
                },
                {
                  of: '//package/a/app:test.shell',
                  needs: ['tool:zig', 'task://package/a/base:image',],
                  reason: 'stand-in',
                },
              ],
            },);
            expect(run.asked,).toStrictEqual([
              'crates:package/a/app',
              '//package/a/base:image',
              '//package/a/app:test.shell',
              '//package/a/app:test.wrap',
            ],);
            expect(run.outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toStrictEqual(['passed', 'passed',],);
          },
        },),
        it({
          name: 'is red with the need named when a need fails, and goes on to the next task',
          fn: async () => {
            /**
             The run whose first task's image fails to build.
             */
            const run = await standInRun({
              addresses: ['//package/a/app:test.wrap', '//package/a/other:test.container',],
              needs: [{
                of: '//package/a/app:test.wrap',
                needs: ['task://package/a/base:image',],
                reason: 'stand-in',
              },],
              failing: ['//package/a/base:image',],
            },);
            expect(run.outcomes[0]?.reason,).toBe(
              'task://package/a/base:image, which it needs, failed: its test task ended with exit status 1',
            );
            expect(run.asked,).not.toContain('//package/a/app:test.wrap',);
            expect(run.outcomes[1]?.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'starts no task after the deadline and counts it red',
          fn: async () => {
            /**
             The run whose time ends with its first task.
             */
            const run = await standInRun({
              addresses: ['//package/a/other:test.container', '//package/a/app:test.wrap',],
              deadline: 500,
            },);
            expect(run.outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toStrictEqual(['passed', 'not-looked-at',],);
            expect(containerSummaryLinesOf({ outcomes: run.outcomes, },)[0],).toBe('1 container task(s) passed, 1 red',);
          },
        },),
        it({
          name: 'is red for a status, for a target Pants ran nothing for and for a nextest run that ran no test',
          fn: async () => {
            expect(containerRedReasonOf({ run: { status: 0, output: PASSING, }, },),).toBe('',);
            // A task with no nextest of its own, such as an image build, is judged by its status.
            expect(containerRedReasonOf({ run: { status: 0, output: '', }, },),).toBe('',);
            expect(containerRedReasonOf({ run: { status: 1, output: PASSING, }, },),)
              .toBe('its test task ended with exit status 1',);
            // The line `ci-push-checks-package-tests-task.ts` holds as what Pants prints when a goal ran nothing.
            expect(containerRedReasonOf({ run: { status: 0, output: 'No codegen files/targets matched', }, },),)
              .toBe('its test task ran no target',);
            expect(containerRedReasonOf({ run: { status: 0, output: `${PASSING}\n${RAN_NOTHING}`, }, },),)
              .toBe('a nextest run of its task ran no test',);
          },
        },),
      ],
    },),
    //endregion Running a job
    //region Sharding
    describe({
      name: containerTestsShardTasksOf.name,
      children: [
        it({
          name: 'keeps the tasks of one package in one leg and gives every task to exactly one leg',
          fn: async () => {
            /**
             Tasks of three packages.
             */
            const addresses = [
              '//package/a/app:test.wrap',
              '//package/a/app:test.shell',
              '//package/a/other:test.container',
              '//package/a/base:test.container',
            ];
            /**
             The legs the check chooser starts for them.
             */
            const matrix: unknown = JSON.parse(containerTestsShardMatrixOf({ packages: addresses.join(' ',), },),);
            /**
             How many legs that is.
             */
            const legs = Array.isArray(matrix,) ? matrix.length : 0;
            /**
             Each leg's tasks.
             */
            const tasks = Array.from({ length: legs, }, function tasksOfLeg(_value: unknown, at: number,) {
              return containerTestsShardTasksOf({
                packages: addresses.join(' ',),
                shard: {
                  index: at + 1,
                  total: legs,
                },
              },);
            },);
            expect(tasks.flat().toSorted(),).toStrictEqual(addresses.toSorted(),);
            expect(tasks.filter(function holdsAnApp(leg,): boolean {
              return leg.some(function isApp(address: string,): boolean {
                return address.startsWith('//package/a/app:',);
              },);
            },).length,).toBe(1,);
          },
        },),
      ],
    },),
    //endregion Sharding
    //region This checkout
    describe({
      name: 'the data against this checkout',
      children: [
        it({
          name: 'finds tasks, so the cases below cannot pass on an empty set',
          fn: async () => {
            expect([...checkoutTasks(CONTAINER_TEST_EXEMPTIONS,).tested.keys(),],)
              .toContain('//package/search-shadow/cli:test.container',);
          },
        },),
        it({
          name: 'names each extra task for its package too, which is how the package tests know to leave it alone',
          fn: async () => {
            /**
             Each extra task whose package does not name it.
             */
            const unnamed = CONTAINER_TEST_EXTRA_TASKS.filter(function isUnnamed(extra,): boolean {
              /**
               The task's package folder and target name.
               */
              const [folder = '', name = '',] = extra.address
                .slice('//'.length,)
                .split(':',);
              return !containerTestTaskNamesOf({
                folder,
                targets: targetsIn(CHECKOUT_BUILD_FILES.get(folder,) ?? '',),
                otherChecksTasks: [],
                exemptions: CONTAINER_TEST_EXEMPTIONS,
              },)
                .includes(name,);
            },);
            expect(CONTAINER_TEST_EXTRA_TASKS.length,).toBeGreaterThan(0,);
            expect(unnamed,).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs the extra tasks its extra list names, which no BUILD entry chooses',
          fn: async () => {
            /**
             The tasks of this checkout the check runs.
             */
            const { tested } = checkoutTasks(CONTAINER_TEST_EXEMPTIONS,);
            expect(CONTAINER_TEST_EXTRA_TASKS.filter(function notRun(task,) {
              return !tested.has(task.address,);
            },).map(function addressOf(task,) {
              return task.address;
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'exempts only tasks the check would otherwise run, so a renamed or removed target drops its exemption',
          fn: async () => {
            /**
             Every task the check would run with no exemption.
             */
            const unexempted = checkoutTasks([],).tested;
            expect(CONTAINER_TEST_EXEMPTIONS.filter(function namesNoTask(exemption,): boolean {
              return !unexempted.has(exemption.address,);
            },).map(function addressOfExemption(exemption,): string {
              return exemption.address;
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'gives needs only to packages and tasks it runs, and needs only targets that exist',
          fn: async () => {
            /**
             The tasks of this checkout.
             */
            const { tested, } = checkoutTasks(CONTAINER_TEST_EXEMPTIONS,);
            /**
             Each name a need may be for.
             */
            const names = new Set([...tested.values(),].flatMap(function namesOf(task,): readonly string[] {
              return [task.folder, task.address,];
            },),);
            /**
             Every need word that names no target, and every entry for nothing the check runs.
             */
            const wrong = CONTAINER_TEST_NEEDS.flatMap(function faultsOf(need: ContainerTestNeed,): readonly string[] {
              return [
                ...(names.has(need.of,) ? [] : [`${need.of} is nothing the check runs`,]),
                ...need.needs.flatMap(function faultOfWord(word: string,): readonly string[] {
                  if (!word.startsWith('task:',)) return [];
                  /**
                   The needed target's folder and name.
                   */
                  const [folder, name,] = word.slice('task://'.length,).split(':',);
                  /**
                   Whether its `BUILD` file declares it.
                   */
                  const declared = (CHECKOUT_BUILD_FILES.get(folder ?? '',) ?? '').includes(`name="${name ?? ''}",`,);
                  return declared ? [] : [`${word} names no target`,];
                },),
              ];
            },);
            expect(wrong,).toStrictEqual([],);
          },
        },),
        it({
          name: 'orders the needs of the linter\'s anchor control: its crate, then the image, the snapshot and no tool',
          fn: async () => {
            expect(stepsBeforeTask({
              address: '//package/linter/monochromatic-lint:test.processors.anchor-control',
              needs: CONTAINER_TEST_NEEDS,
              hasCrate: function hasCrate(): boolean {
                return true;
              },
            },).map(function wordOf(step,): string {
              return step.word;
            },),).toStrictEqual([
              'crates:package/linter/monochromatic-lint',
              'task://package/linter/monochromatic-lint:test.processors.slice',
              'task://package/linter/monochromatic-lint:test.processors',
            ],);
          },
        },),
        it({
          name: 'installs the tools and Ubuntu packages of a task\'s package and of the tasks it needs',
          fn: async () => {
            expect(setupNeedsOfTasks({
              addresses: ['//package/ide/app:test.cli', '//package/search-shadow/cli:test.container',],
              needs: CONTAINER_TEST_NEEDS,
            },),).toStrictEqual({
              tools: [],
              libraries: ['bubblewrap', 'ripgrep',],
            },);
          },
        },),
      ],
    },),
    //endregion This checkout
  ],
},);
