/**
 Cases for the nightly fuzz check: which tasks it finds in `.fuzz` packages' `BUILD` files, the lines it prints for a
 failing run, the shards it starts and what a manual run may name.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  fuzzFailingLinesOf,
  fuzzSummaryLinesOf,
  fuzzTaskNamesOf,
  fuzzTasksShardMatrixOf,
  fuzzTasksShardTasksOf,
  isFuzzTaskCandidateName,
  namedFuzzTasksDecisionOf,
  testableFuzzTasksOf,
  type FuzzTaskExemption,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Stand-in BUILD files

/**
 One target of a stand-in `BUILD` file.

 @param name - its target name

 @param after - what it runs after

 @param script - the script its body passes Node

 @returns the target's text

 @example
 ```ts
 targetText({ name: 'fuzz' });
 ```
 */
function targetText({
  name,
  after = [':sources',],
  script = 'run()',
}: {
  readonly name: string;
  readonly after?: readonly string[];
  readonly script?: string;
},): string {
  return [
    'adhoc_tool(',
    `    name="${name}",`,
    '    runnable="//:node",',
    `    args=["-e", "${script}"],`,
    `    execution_dependencies=[${after.map(function quoted(part: string,): string {
      return `"${part}"`;
    },).join(', ',)}],`,
    ')',
    '',
  ].join('\n',);
}

/**
 A `.fuzz` package with every kind of task the check could see.

 @returns its targets' text

 @example
 ```ts
 fuzzPackageBuild();
 ```
 */
function fuzzPackageBuild(): string {
  return [
    'files(name="sources", sources=["**/*"])',
    targetText({ name: 'fuzz', },),
    targetText({ name: 'fuzz.coverage', },),
    targetText({ name: 'smoke', after: [':_smoke_step_0',], script: '', },),
    targetText({ name: '_smoke_step_0', },),
    targetText({ name: 'test.planted', },),
    targetText({ name: 'smoke.embedding.container', },),
    targetText({ name: 'fuzz.declared-types', },),
    targetText({ name: 'lint.types', },),
    '',
  ].join('\n',);
}

const EXEMPTIONS: readonly FuzzTaskExemption[] = [
  {
    address: '//package/a/core.fuzz:smoke.embedding.container',
    reason: 'it holds no base image',
  },
  {
    address: '//package/a/core.fuzz:fuzz.declared-types',
    reason: 'it takes a seed',
  },
];

//endregion Stand-in BUILD files

await describe({
  name: 'the fuzz check',
  children: [
    it({
      name: 'takes fuzz, smoke and planted-controls names, and leaves other families and steps out',
      fn: async () => {
        expect(isFuzzTaskCandidateName('fuzz',),).toBe(true,);
        expect(isFuzzTaskCandidateName('fuzz.coverage',),).toBe(true,);
        expect(isFuzzTaskCandidateName('smoke.embedding.container',),).toBe(true,);
        expect(isFuzzTaskCandidateName('test.planted',),).toBe(true,);
        expect(isFuzzTaskCandidateName('lint.types',),).toBe(false,);
        expect(isFuzzTaskCandidateName('_smoke_step_0',),).toBe(false,);
        expect(isFuzzTaskCandidateName('fuzzing',),).toBe(false,);
      },
    },),
    it({
      name: 'finds a fuzz package\'s tasks, steps and wrappers included, and leaves exemptions and other checks out',
      fn: async () => {
        expect(fuzzTaskNamesOf({
          folder: 'package/a/core.fuzz',
          targets: new Map(),
          otherChecksTasks: [],
          exemptions: [],
        },),).toStrictEqual([],);
        const tasks = testableFuzzTasksOf({
          buildFiles: new Map([
            ['package/a/core.fuzz', fuzzPackageBuild(),],
            ['package/a/core', targetText({ name: 'smoke', },),],
          ],),
          rootBuildText: '',
          otherChecksTasks: ['//package/a/core.fuzz:smoke'],
          exemptions: EXEMPTIONS,
        },);
        expect([...tasks.tested.keys(),].toSorted(),).toStrictEqual([
          '//package/a/core.fuzz:fuzz',
          '//package/a/core.fuzz:fuzz.coverage',
          '//package/a/core.fuzz:test.planted',
        ],);
      },
    },),
    it({
      name: 'prints the seed and smallest failing input of a red run, and names fuzz tasks in its summary',
      fn: async () => {
        const lines = fuzzFailingLinesOf({
          output: [
            '\u001B[31mProperty failed by returning false\u001B[0m',
            'Counterexample: "a"',
            'Seed: 42',
          ].join('\n',),
        },);
        expect(lines,).toContain('Property failed by returning false',);
        expect(lines,).toContain('Counterexample: "a"',);
        expect(lines,).toContain('Seed: 42',);
        const summary = fuzzSummaryLinesOf({
          outcomes: [{
            address: '//package/a/core.fuzz:fuzz',
            verdict: 'failed',
            reason: 'its test task ended with exit status 1',
            failingLines: lines,
            milliseconds: 1_000,
          },],
        },);
        expect(summary[0],).toBe('0 fuzz task(s) passed, 1 red',);
        expect(summary,).toContain('    Seed: 42',);
      },
    },),
    it({
      name: 'sizes shards from the tasks\' measured times and keeps one package in one leg',
      fn: async () => {
        const packages = [
          '//package/a/core.fuzz:fuzz',
          '//package/a/core.fuzz:fuzz.coverage',
          '//package/b/core.fuzz:fuzz',
          '//package/b/core.fuzz:fuzz.coverage',
        ].join(' ',);
        expect(fuzzTasksShardMatrixOf({ packages, },),).toBe('[{"shard":1,"shards":1}]',);
        expect(fuzzTasksShardTasksOf({
          packages,
          shard: { index: 1, total: 1 },
        },),).toStrictEqual(packages.split(' ',),);
      },
    },),
    it({
      name: 'runs exactly the tasks a manual run names by folder or address',
      fn: async () => {
        const decision = namedFuzzTasksDecisionOf({
          named: ['package/a/core.fuzz',],
          testable: {
            tested: new Map([
              ['//package/a/core.fuzz:fuzz', {
                folder: 'package/a/core.fuzz',
                address: '//package/a/core.fuzz:fuzz',
                outsideReads: [],
                taskDependencyFolders: [],
              },],
              ['//package/b/core.fuzz:fuzz', {
                folder: 'package/b/core.fuzz',
                address: '//package/b/core.fuzz:fuzz',
                outsideReads: [],
                taskDependencyFolders: [],
              },],
            ],),
          },
        },);
        expect(decision.run,).toBe(true,);
        expect(decision.packages,).toBe('//package/a/core.fuzz:fuzz',);
        expect(decision.record,).toBe('never',);
      },
    },),
  ],
},);
