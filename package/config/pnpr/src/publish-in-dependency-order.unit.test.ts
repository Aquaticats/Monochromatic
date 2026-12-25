/**
 Unit tests for publishing tested tarballs in dependency order, where a package no test shard reported green holds back
 itself and what depends on it, never the others.

 The cases drive the publish job's own per-package step: only the tarball read, the registry read, the token and the
 upload are stand-ins.

 @module
 */

import {
  describe,
  expect,
  it,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  greenResultOf,
  type PlannedPublish,
  publishFailureMessage,
  publishInDependencyOrder,
  publishTestedPackage,
  type TestedResult,
} from '../dist/final/node/index.mjs';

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
 Line a red shard result quotes, as the test harness writes a failed test's line
 (`package/test-harness/core/src/it.ts`).
 */
const FAILING_LINE = '[error] [2026-12-24T00:00:00.000Z] [example] [stands in for a failed test] [FAIL] (1ms)';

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
   What its shard reported: green unless given, or nothing at all for `unreported`.
   */
  readonly shard?: 'red' | 'unreported';
  /**
   Why nothing tested it.
   */
  readonly untested?: string;
  /**
   What the tarball says it holds, when not the planned release.
   */
  readonly holds?: string;
  /**
   Whether the registry already has the version.
   */
  readonly alreadyPublished?: boolean;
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
 Runs the publish job's order and per-package step over the given packages, listed dependencies first.

 @param packages - Planned packages in publish order.

 @param dryRun - Whether to stop before the registry is asked anything.

 @param refused - Short names the registry refused before any upload.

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
  const known = new Map(packages.map(function toPair(planned,) {
    return [
      planned.id,
      planned,
    ] as const;
  },),);
  /**
   Short name of a planned item.
   */
  function idOf(item: PlannedPublish,): string {
    return item.entry
      .name
      .slice(nameOf('',).length,);
  }
  /**
   What the stand-in shards reported, by package folder; nothing of a package no shard reported.
   */
  const results = new Map<string, TestedResult>(packages.filter(function wasReported(planned,) {
    return planned.shard !== 'unreported';
  },)
    .map(function toResult(planned,) {
      return [
        `package/example/${planned.id}`,
        {
          folder: `package/example/${planned.id}`,
          verdict: planned.shard === 'red' ? 'red' : 'green',
          reason: planned.shard === 'red' ? 'its test task ended with exit status 1' : '',
          failingLines: planned.shard === 'red' ? [FAILING_LINE,] : [],
          tarball: `${planned.id}.tgz`,
          untested: planned.untested ?? '',
        },
      ];
    },),);
  const failures = await publishInDependencyOrder({
    order: [...byName.keys(),],
    byName,
    checkItself: function checkItself(item,) {
      greenResultOf({
        results,
        folder: item.entry
          .directory,
      },);
    },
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
      const id = idOf(item,);
      const planned = known.get(id,);
      await publishTestedPackage({
        item,
        results,
        directory: '/tested',
        target: TARGET,
        origin: TARGET.origin,
        deadline: 0,
        dryRun,
        steps: {
          release: async function release() {
            steps.push(`read ${id}`,);
            return planned?.holds ?? `${nameOf(id,)}@${VERSION}`;
          },
          published: async function published() {
            steps.push(`ask ${id}`,);
            return { versions: new Set(planned?.alreadyPublished === true ? [VERSION,] : [],), };
          },
          requestToken: async function requestToken() {
            steps.push(`token ${id}`,);
            return 'stand-in-token';
          },
          upload: async function upload({ tarball, },) {
            steps.push(`upload ${tarball.slice('/tested/'.length, -'.tgz'.length,)}`,);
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
  // One case reads the warnings it logs, and the logger may join the warnings of cases that run together.
  concurrency: 1,
  children: [
    it({
      name: 'reads the tested tarball, asks the registry, and only then uploads',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'a', },], },);
        expect(outcome.steps,).toEqual([
          'read a',
          'ask a',
          'token a',
          'upload a',
        ],);
        expect([...outcome.failures,],).toEqual([],);
      },
    },),
    it({
      name: 'holds back a package its shard reported red, and what depends on it, while the others publish',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', shard: 'red', },
            { id: 'direct', needs: ['broken',], },
            { id: 'indirect', needs: ['direct',], },
            { id: 'independent', },
          ],
        },);
        expect(took(outcome, 'upload',),).toEqual(['independent',],);
        expect(took(outcome, 'token',),).toEqual(['independent',],);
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
      name: 'reports the own failure of a red package whose dependency is held back too',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', shard: 'red', },
            { id: 'broken-too', needs: ['broken',], shard: 'red', },
          ],
        },);
        expect(outcome.failures
          .get(nameOf('broken-too',),),).toContain(FAILING_LINE,);
      },
    },),
    it({
      name: 'ends with a message naming the held-back package, why, and its failing line',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', shard: 'red', },
            { id: 'independent', },
          ],
        },);
        const message = publishFailureMessage(outcome.failures,);
        expect(message,).toContain(`- ${nameOf('broken',)}: NotTestedGreenError: held back: its test task ended with exit status 1`,);
        expect(message,).toContain(FAILING_LINE,);
        expect(message,).not
          .toContain(nameOf('independent',),);
      },
    },),
    it({
      name: 'holds back a package no shard reported',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'lost', shard: 'unreported', },], },);
        expect(outcome.steps,).toEqual([],);
        expect(outcome.failures
          .get(nameOf('lost',),),).toContain('no test job reported it',);
      },
    },),
    it({
      name: 'publishes a package nothing tested, naming it in a warning',
      fn: async (context: TestContext,) => {
        const warning = context.sinon.spy(
          console,
          'warn',
        );
        const outcome = await runPublish({ packages: [{ id: 'bare', untested: 'stand-in reason', },], },);
        expect(took(outcome, 'upload',),).toEqual(['bare',],);
        expect(warning.getCalls()
          .map(function toText(call,) {
            return String(call.args[0],);
          },)
          .join('\n',),).toContain(`${nameOf('bare',)}: untested: stand-in reason`,);
      },
    },),
    it({
      name: 'refuses a tarball that holds another release',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'a', holds: '@monochromatic-dev/a@0.9.0', },], },);
        expect(took(outcome, 'upload',),).toEqual([],);
        expect(outcome.failures
          .get(nameOf('a',),),).toContain('holds @monochromatic-dev/a@0.9.0, not @monochromatic-dev/a@1.0.0',);
      },
    },),
    it({
      name: 'uploads nothing the registry already holds, and counts it as published',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'there', alreadyPublished: true, },
            { id: 'after', needs: ['there',], },
          ],
        },);
        expect(took(outcome, 'upload',),).toEqual(['after',],);
        expect([...outcome.failures,],).toEqual([],);
      },
    },),
    it({
      name: 'asks the registry nothing and uploads nothing on a dry run, and still ends red for a held-back package',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', shard: 'red', },
            { id: 'fine', },
          ],
          dryRun: true,
        },);
        expect(outcome.steps,).toEqual(['read fine',],);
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
        expect(took(outcome, 'read',),).toEqual([],);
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
      name: 'holds back the dependent of a deferred package its shard reported red',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'refused', shard: 'red', },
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
        let caught: unknown;
        try {
          await publishInDependencyOrder({
            order: [nameOf('missing',),],
            byName: new Map(),
            preflightRefused: new Map(),
            checkItself: () => {},
            publishOne: async () => {},
            recheckRefused: async () => new Map(),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(String(caught,),).toContain(`publish order contains unknown package ${nameOf('missing',)}`,);
      },
    },),
  ],
},);
