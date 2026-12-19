/** Exercise root task orchestration through its real process boundary. @module */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runBuildAndTestFixture, } from './build-and-test-fixture.ts';

/** The words the legacy task runner prefixes its child failure messages with. */
const TASK_RUNNER_RUN = ['mise', 'run',].join(' ',);

/** Invocation shapes choose root builds, package builds, and usage-parser quoting. */
const INVOCATIONS = [
  { name: 'no arguments', args: [], build: 'root-build', },
  { name: 'package test', args: ['package/fixture/demo/test.ts',], build: 'package-build', },
  { name: 'dot-prefixed package test', args: ['./package/fixture/demo/test.ts',], build: 'package-build', },
  { name: 'windows-separator package test', args: [String.raw`package\fixture\demo\test.ts`,], build: 'package-build', },
  { name: 'package test with spaces', args: ['package/fixture/demo/test file.ts',], build: 'package-build', },
] as const;

/** Phase outcomes distinguish build failure from test failure and combined failure. */
const OUTCOMES = [
  { name: 'both phases pass', buildFails: false, testFails: false, },
  { name: 'build fails and test passes', buildFails: true, testFails: false, },
  { name: 'build passes and test fails', buildFails: false, testFails: true, },
  { name: 'both phases fail', buildFails: true, testFails: true, },
] as const;

/** Multi-package requests prove argument order changes neither discovery nor build count. */
const MULTI_PACKAGE_ORDERS = [
  {
    name: 'demo then other',
    args: ['package/fixture/demo/test.ts', 'package/fixture/other/other.ts',],
    builds: ['package-build', 'other-build',],
  },
  {
    name: 'other then demo',
    args: ['package/fixture/other/other.ts', 'package/fixture/demo/test.ts',],
    builds: ['other-build', 'package-build',],
  },
] as const;

/** Build failure selection covers one failing package and both failing packages. */
const MULTI_PACKAGE_BUILD_FAILURES = [
  {
    name: 'only the demo build fails',
    failures: ['package-build',],
    failedOutput: ['fixture package-build failed',],
    passingOutput: 'fixture other-build failed',
  },
  {
    name: 'both package builds fail',
    failures: ['package-build', 'other-build',],
    failedOutput: ['fixture package-build failed', 'fixture other-build failed',],
    passingOutput: undefined,
  },
] as const;

await describe({
  name: 'root buildAndTest task',
  concurrency: 1,
  timeout: 60_000,
  children: [
    ...INVOCATIONS.flatMap(function invocationTests(invocation,): ReturnType<typeof it>[] {
      return OUTCOMES.map(function outcomeTest(outcome,): ReturnType<typeof it> {
        return it({
          name: `${invocation.name}: ${outcome.name}`,
          fn: async (): Promise<void> => {
            /** Fresh processes prevent prior task status or output from influencing this case. */
            const result = await runBuildAndTestFixture({ args: invocation.args, ...outcome, },);
            expect(result.exitCode,).toBe(outcome.buildFails || outcome.testFails ? 1 : 0,);
            expect(result.events,).toEqual([invocation.build, 'test',],);
            if (outcome.buildFails) {
              expect(result.output,).toContain(`fixture ${invocation.build} failed`,);
              expect(result.output,).toContain('build phase failed',);
              expect(result.output,).toContain(`[cause]: Error: Command failed: ${TASK_RUNNER_RUN} `,);
            }
            if (outcome.testFails) {
              expect(result.output,).toContain('fixture test failed',);
              expect(result.output,).toContain('test phase failed',);
              expect(result.output,).toContain(invocation.args.length === 0
                ? `[cause]: Error: Command failed: ${TASK_RUNNER_RUN} test`
                : '[cause]: Error: test files failed:',);
            }
          },
        },);
      },);
    },),
    ...[false, true,].map(function missingBuildTest(testFails,): ReturnType<typeof it> {
      return it({
        name: `missing package build still runs ${testFails ? 'failing' : 'passing'} tests`,
        fn: async (): Promise<void> => {
          /** Missing build tasks are not equivalent to attempted builds returning failure. */
          const result = await runBuildAndTestFixture({
            args: ['package/fixture/demo/test.ts',],
            packageBuild: false,
            buildFails: true,
            testFails,
          },);
          expect(result.exitCode,).toBe(testFails ? 1 : 0,);
          expect(result.events,).toEqual(['test',],);
        },
      },);
    },),
    it({
      name: 'builds the containing package for an absolute test path',
      fn: async (): Promise<void> => {
        /** Absolute paths must resolve to the same package as repository-relative paths. */
        const result = await runBuildAndTestFixture({
          args: ['package/fixture/demo/test.ts',],
          absoluteArgs: true,
          buildFails: false,
          testFails: false,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.events,).toEqual(['package-build', 'test',],);
      },
    },),
    ...['test.ts', 'package-paused/fixture/demo/test.ts',].map(function outsidePathTest(path,): ReturnType<typeof it> {
      return it({
        name: `refuses ${path} outside active package roots without building or testing`,
        fn: async (): Promise<void> => {
          /** Outside active roots no package build can be derived, and no full build may stand in for one. */
          const result = await runBuildAndTestFixture({
            args: [path,],
            buildFails: false,
            testFails: false,
          },);
          expect(result.exitCode,).toBe(1,);
          expect(result.events,).toEqual([],);
          expect(result.output,).toContain('outside active package/*/* roots',);
          expect(result.output,).toContain(path,);
        },
      },);
    },),
    ...MULTI_PACKAGE_ORDERS.map(function multiPackageOrderTest(request,): ReturnType<typeof it> {
      return it({
        name: `builds every named package once in either order: ${request.name}`,
        fn: async (): Promise<void> => {
          /** Each discovered package build runs once before any targeted test starts. */
          const result = await runBuildAndTestFixture({
            args: request.args,
            buildFails: false,
            testFails: false,
          },);
          expect(result.exitCode,).toBe(0,);
          expect(result.events.slice(0, 2,),).toEqual(request.builds,);
          expect(result.events.filter((event) => event === 'package-build',),).toHaveLength(1,);
          expect(result.events.filter((event) => event === 'other-build',),).toHaveLength(1,);
          expect(result.events.slice(2,).toSorted(),).toEqual(['other-test', 'test',],);
        },
      },);
    },),
    it({
      name: 'deduplicates one package named through mixed path spellings',
      fn: async (): Promise<void> => {
        /** Two spellings of the same package still build it once, beside the other package. */
        const result = await runBuildAndTestFixture({
          args: [
            'package/fixture/demo/test.ts',
            './package/fixture/demo/test file.ts',
            String.raw`package\fixture\other\other.ts`,
          ],
          buildFails: false,
          testFails: false,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.events.slice(0, 2,),).toEqual(['package-build', 'other-build',],);
        expect(result.events.filter((event) => event === 'package-build',),).toHaveLength(1,);
        expect(result.events.filter((event) => event === 'other-build',),).toHaveLength(1,);
        expect(result.events.slice(2,).toSorted(),).toEqual(['other-test', 'test', 'test',],);
      },
    },),
    ...MULTI_PACKAGE_BUILD_FAILURES.map(function multiPackageBuildFailureTest(testCase,): ReturnType<typeof it> {
      return it({
        name: `propagates every build failure while still building and testing (${testCase.name})`,
        fn: async (): Promise<void> => {
          /** A failing package build must not skip another build or the tests, and every failure must surface. */
          const result = await runBuildAndTestFixture({
            args: ['package/fixture/demo/test.ts', 'package/fixture/other/other.ts',],
            buildFailures: testCase.failures,
            buildFails: false,
            testFails: false,
          },);
          expect(result.exitCode,).toBe(1,);
          expect(result.events.slice(0, 2,),).toEqual(['package-build', 'other-build',],);
          expect(result.events.slice(2,).toSorted(),).toEqual(['other-test', 'test',],);
          expect(result.output,).toContain('build phase failed',);
          for (const message of testCase.failedOutput)
            expect(result.output,).toContain(message,);
          if (testCase.passingOutput !== undefined)
            expect(result.output,).not.toContain(testCase.passingOutput,);
        },
      },);
    },),
    it({
      name: 'explicit try task continues to tolerate build failure',
      fn: async (): Promise<void> => {
        /** The named tolerant boundary remains distinct from buildAndTest. */
        const result = await runBuildAndTestFixture({ task: 'try', args: ['build',], buildFails: true, testFails: false, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.events,).toEqual(['root-build',],);
        expect(result.output,).toContain('fixture root-build failed',);
      },
    },),
    it({
      name: 'explicit prepareAndBuild--allowFailure tolerates both phase failures',
      fn: async (): Promise<void> => {
        /** Preparation and build failures must both remain visible without failing this opt-in task. */
        const result = await runBuildAndTestFixture({
          task: 'prepareAndBuild--allowFailure',
          args: [],
          prepareFails: true,
          buildFails: true,
          testFails: false,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.events,).toEqual(['prepare', 'root-build',],);
        expect(result.output,).toContain('fixture prepare failed',);
        expect(result.output,).toContain('fixture root-build failed',);
      },
    },),
  ],
},);
