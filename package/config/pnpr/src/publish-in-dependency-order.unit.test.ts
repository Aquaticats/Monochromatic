/**
 Unit tests for publishing planned versions in dependency order, where a package whose tests fail holds back
 itself and what depends on it, never the others.

 The cases drive the publish program's own per-package steps: only the build, pack, task run, token and upload are
 stand-ins, so reading each `BUILD`, testing, ordering and the final message are the program's.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type PlannedPublish,
  publishFailureMessage,
  publishInDependencyOrder,
  publishPlannedPackage,
  testIfDeclared,
} from '../dist/final/node/index.mjs';

import {
  BUILD_WITH_UNIT_TEST,
  BUILD_WITHOUT_TEST,
  caughtBy,
  FAILED_TEST_OUTPUT,
  FAILING_LINES,
  fixtureRepository,
} from './package-test-fixtures.ts';

//region Fixtures

/**
 Version every planned package carries.
 */
const VERSION = '1.0.0';

/**
 Registry target of the cases.
 */
const TARGET = {
  origin: 'https://pnpr.example.test',
  registryName: 'example',
  packageNames: [],
};

/**
 One package of a case.
 */
type Planned = {
  /**
   Short name, used for the package name and directory.
   */
  readonly id: string;
  /**
   Short names of the packages it depends on.
   */
  readonly needs?: readonly string[];
  /**
   Whether its test task fails.
   */
  readonly failsTests?: boolean;
  /**
   Whether its `BUILD` declares no test.
   */
  readonly untested?: boolean;
};

/**
 Full package name of a short name.

 @param id - Short name.

 @returns Package name.

 @example
 ```ts
 nameOf('a');
 // => '@monochromatic-dev/a'
 ```
 */
function nameOf(id: string,): string {
  return `@monochromatic-dev/${id}`;
}

/**
 What one publish run did.
 */
type Outcome = {
  /**
   Steps taken, each as `step id`, in order.
   */
  readonly steps: readonly string[];
  /**
   Packages that did not publish, with the reason.
   */
  readonly failures: ReadonlyMap<string, string>;
};

/**
 Short names in the order one step ran for them.

 @param outcome - What a run did.

 @param step - Step name.

 @returns Short names.

 @example
 ```ts
 took(outcome, 'upload');
 ```
 */
function took(
  outcome: Outcome,
  step: string,
): readonly string[] {
  return outcome.steps
    .filter(function isStep(line,) {
      return line.startsWith(`${step} `,);
    },)
    .map(function toId(line,) {
      return line.slice(`${step} `.length,);
    },);
}

/**
 Runs the publish program's order and per-package steps over the given packages, listed dependencies first.

 @param packages - Planned packages in publish order.

 @param dryRun - Whether to stop after the tests.

 @param refused - Short names the registry refused before any build.

 @param stillRefused - Short names it still refuses on the retry pass.

 @returns The steps taken and the failures.

 @example
 ```ts
 await runPublish({ packages: [{ id: 'a' }] });
 ```
 */
async function runPublish(
  {
    packages,
    dryRun = false,
    refused = [],
    stillRefused = [],
  }: {
    readonly packages: readonly Planned[];
    readonly dryRun?: boolean;
    readonly refused?: readonly string[];
    readonly stillRefused?: readonly string[];
  },
): Promise<Outcome> {
  /**
   `BUILD` of each package by its directory.
   */
  const builds = packages.map(function toBuild(planned,) {
    return [
      `package/example/${planned.id}/BUILD`,
      planned.untested === true ? BUILD_WITHOUT_TEST : BUILD_WITH_UNIT_TEST,
    ] as const;
  },);
  await using repository = await fixtureRepository(Object.fromEntries(builds,),);
  const steps: string[] = [];
  const byName = new Map<string, PlannedPublish>(packages.map(function toPair(planned,) {
    return [
      nameOf(planned.id,),
      {
        entry: {
          name: nameOf(planned.id,),
          directory: `package/example/${planned.id}`,
          manifest: {
            name: nameOf(planned.id,),
            version: VERSION,
          },
        },
        version: VERSION,
        dependencyNames: (planned.needs ?? []).map(nameOf,),
      },
    ];
  },),);
  /**
   Test tasks that fail.
   */
  const failing: ReadonlySet<string> = new Set(packages.filter(function fails(planned,) {
    return planned.failsTests === true;
  },)
    .map(function toTask(planned,) {
      return `//package/example/${planned.id}:test.unit`;
    },),);
  /**
   Short name of the package a step was given.
   */
  function idOf(entry: PlannedPublish['entry'],): string {
    return entry.name
      .slice(nameOf('',).length,);
  }
  const failures = await publishInDependencyOrder({
    order: [...byName.keys(),],
    byName,
    preflightRefused: new Map(refused.map(function toRefusal(id,) {
      return [
        nameOf(id,),
        'HTTP 403',
      ];
    },),),
    recheckRefused: async function recheck() {
      steps.push('recheck registry',);
      return new Map(stillRefused.map(function toRefusal(id,) {
        return [
          nameOf(id,),
          'HTTP 403',
        ];
      },),);
    },
    publishOne: async function publishOne(item,) {
      await publishPlannedPackage({
        item,
        target: TARGET,
        origin: TARGET.origin,
        deadline: 0,
        dryRun,
        steps: {
          build: async function build({ entry, },) {
            steps.push(`build ${idOf(entry,)}`,);
          },
          pack: async function pack({ entry, },) {
            steps.push(`pack ${idOf(entry,)}`,);
            return `${idOf(entry,)}.tgz`;
          },
          test: async function test({ entry, },) {
            steps.push(`test ${idOf(entry,)}`,);
            await testIfDeclared({
              entry,
              repositoryRoot: repository.root,
              run: async function run({ args, },) {
                return failing.has(args.at(-1,) ?? '',)
                  ? {
                    succeeded: false,
                    lines: FAILED_TEST_OUTPUT,
                  }
                  : {
                    succeeded: true,
                    lines: [],
                  };
              },
            },);
          },
          requestToken: async function requestToken() {
            steps.push(`token ${idOf(item.entry,)}`,);
            return 'stand-in-token';
          },
          upload: async function upload({ tarball, },) {
            steps.push(`upload ${tarball.slice(0, -'.tgz'.length,)}`,);
          },
        },
      },);
    },
  },);
  return {
    steps,
    failures,
  };
}

//endregion Fixtures

await describe({
  name: publishInDependencyOrder.name,
  children: [
    it({
      name: 'builds, packs, tests and only then uploads a package whose tests pass',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'a', },], },);
        expect(outcome.steps,).toEqual([
          'build a',
          'pack a',
          'test a',
          'token a',
          'upload a',
        ],);
        expect([...outcome.failures,],).toEqual([],);
      },
    },),
    it({
      name: 'holds back a package whose tests fail, and what depends on it, while the others publish',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', failsTests: true, },
            { id: 'direct', needs: ['broken',], },
            { id: 'indirect', needs: ['direct',], },
            { id: 'independent', },
          ],
        },);
        expect(took(outcome, 'upload',),).toEqual(['independent',],);
        expect(took(outcome, 'token',),).toEqual(['independent',],);
        expect(took(outcome, 'build',),).toEqual([
          'broken',
          'independent',
        ],);
        expect([...outcome.failures.keys(),],).toEqual([
          nameOf('broken',),
          nameOf('direct',),
          nameOf('indirect',),
        ],);
        expect(outcome.failures
          .get(nameOf('direct',),),).toBe(`blocked by ${nameOf('broken',)}`,);
        expect(outcome.failures
          .get(nameOf('indirect',),),).toBe(`blocked by ${nameOf('direct',)}`,);
      },
    },),
    it({
      name: 'ends with a message naming the package and its failing test',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', failsTests: true, },
            { id: 'independent', },
          ],
        },);
        const message = publishFailureMessage(outcome.failures,);
        expect(message,).toContain(`- ${nameOf('broken',)}: PackageTestsFailedError`,);
        expect(message,).toContain('//package/example/broken:test.unit',);
        for (const line of FAILING_LINES)
          expect(message,).toContain(line,);
        expect(message,).not
          .toContain(nameOf('independent',),);
      },
    },),
    it({
      name: 'publishes a package that declares no test',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'bare', untested: true, },], },);
        expect(took(outcome, 'upload',),).toEqual(['bare',],);
        expect([...outcome.failures,],).toEqual([],);
      },
    },),
    it({
      name: 'runs the tests on a dry run and takes no token and uploads nothing',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', failsTests: true, },
            { id: 'fine', },
          ],
          dryRun: true,
        },);
        expect(took(outcome, 'test',),).toEqual([
          'broken',
          'fine',
        ],);
        expect(took(outcome, 'token',),).toEqual([],);
        expect(took(outcome, 'upload',),).toEqual([],);
        expect([...outcome.failures.keys(),],).toEqual([nameOf('broken',),],);
      },
    },),
    it({
      name: 'publishes refused names and their dependents after the others, once the registry takes them',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'refused', },
            { id: 'after-refused', needs: ['refused',], },
            { id: 'free', },
          ],
          refused: ['refused',],
        },);
        expect(took(outcome, 'upload',),).toEqual([
          'free',
          'refused',
          'after-refused',
        ],);
        expect([...outcome.failures,],).toEqual([],);
      },
    },),
    it({
      name: 'keeps a name the registry still refuses, and holds back its dependent',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'refused', },
            { id: 'after-refused', needs: ['refused',], },
          ],
          refused: ['refused',],
          stillRefused: ['refused',],
        },);
        expect(took(outcome, 'build',),).toEqual([],);
        expect([...outcome.failures,],).toEqual([
          [
            nameOf('refused',),
            'HTTP 403',
          ],
          [
            nameOf('after-refused',),
            `blocked by ${nameOf('refused',)}`,
          ],
        ],);
      },
    },),
    it({
      name: 'holds back the dependent of a deferred package whose tests fail on the second pass',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'refused', failsTests: true, },
            { id: 'after-refused', needs: ['refused',], },
          ],
          refused: ['refused',],
        },);
        expect(took(outcome, 'upload',),).toEqual([],);
        expect(outcome.failures
          .get(nameOf('after-refused',),),).toBe(`blocked by ${nameOf('refused',)}`,);
      },
    },),
    it({
      name: 'refuses an order naming a package with no planned publish',
      fn: async () => {
        const caught = await caughtBy(async () => {
          await publishInDependencyOrder({
            order: [nameOf('missing',),],
            byName: new Map(),
            preflightRefused: new Map(),
            publishOne: async () => {},
            recheckRefused: async () => new Map(),
          },);
        },);
        expect(String(caught,),).toContain(`publish order contains unknown package ${nameOf('missing',)}`,);
      },
    },),
  ],
},);
