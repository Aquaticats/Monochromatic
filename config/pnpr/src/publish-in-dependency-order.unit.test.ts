/**
 Unit tests for publishing packed tarballs in dependency order, where a package the push checks failed, or that could not
 be packed, holds back itself and what depends on it, never the others, and a package without a passed result yet waits.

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
  type PackResult,
  type PlannedPublish,
  publishFailureMessage,
  publishInDependencyOrder,
  publishPackedVersion,
  refuseForItself,
  waitingAmong,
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
   What the plan says of it: published unless given.
   */
  readonly hold?: 'red' | 'waiting';
  /**
   What the pack job made of it: a tarball unless given, `failed` to pack, or nothing at all.
   */
  readonly pack?: 'failed' | 'unreported';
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
  /**
   The ones of those that only wait for the push checks.
   */
  readonly waiting: readonly string[];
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

 @returns The steps taken, the failures and which of them wait.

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
        planned: {
          name: nameOf(planned.id,),
          folder: `package/example/${planned.id}`,
          version: VERSION,
          hold: planned.hold ?? 'none',
          reason: planned.hold === undefined ? '' : `stand-in reason of a ${planned.hold} package`,
          untested: planned.untested ?? '',
        },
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
   What the pack job reported, by folder: nothing of a held package, one blocked by a held one, or one left unreported.
   */
  const packed = new Map<string, PackResult>(packages.filter(function wasReported(planned,) {
    return (planned.pack !== 'unreported') && (planned.hold === undefined);
  },)
    .map(function toResult(planned,) {
      return [
        `package/example/${planned.id}`,
        {
          folder: `package/example/${planned.id}`,
          tarball: planned.pack === 'failed' ? '' : `${planned.id}.tgz`,
          reason: planned.pack === 'failed' ? 'it could not be built and packed: stand-in' : '',
        },
      ];
    },),);
  /**
   Short name of a planned item.
   */
  function idOf(item: PlannedPublish,): string {
    return item.entry
      .name
      .slice(nameOf('',).length,);
  }
  const failures = await publishInDependencyOrder({
    order: [...byName.keys(),],
    byName,
    checkItself: function checkItself(item,) {
      refuseForItself({
        item,
        packed,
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
      await publishPackedVersion({
        item,
        packed,
        directory: '/packed',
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
            steps.push(`upload ${tarball.slice('/packed/'.length, -'.tgz'.length,)}`,);
          },
        },
      },);
    },
  },);
  return {
    steps,
    failures,
    waiting: [...waitingAmong({
      failures,
      byName,
    },),],
  };
}

//endregion Fixtures

await describe({
  name: publishInDependencyOrder.name,
  // One case reads the warnings it logs, and the logger may join the warnings of cases that run together.
  concurrency: 1,
  children: [
    it({
      name: 'reads the packed tarball, asks the registry, and only then uploads',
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
      name: 'holds back a package the push checks failed, and what depends on it, while the others publish',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', hold: 'red', },
            // The pack job builds nothing of a package held back by a dependency, which must not read as a failed pack.
            { id: 'direct', needs: ['broken',], pack: 'unreported', },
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
        expect(outcome.waiting,).toEqual([],);
      },
    },),
    it({
      name: 'ends with a message naming the held-back package and why',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', hold: 'red', },
            { id: 'independent', },
          ],
        },);
        const message = publishFailureMessage(outcome.failures,);
        expect(message,).toContain(`- ${nameOf('broken',)}: HeldBackError: held back: stand-in reason of a red package`,);
        expect(message,).not
          .toContain(nameOf('independent',),);
      },
    },),
    it({
      name: 'counts as waiting a package without a passed result and what only it blocks, and not what a failure blocks too',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'pending', hold: 'waiting', },
            { id: 'after-pending', needs: ['pending',], },
            { id: 'broken', hold: 'red', },
            { id: 'after-both', needs: ['pending', 'broken',], },
            { id: 'independent', },
          ],
        },);
        expect(took(outcome, 'upload',),).toEqual(['independent',],);
        expect(outcome.waiting,).toEqual([
          nameOf('pending',),
          nameOf('after-pending',),
        ],);
        expect(outcome.failures
          .get(nameOf('pending',),),).toContain('waits for the push checks: stand-in reason of a waiting package',);
      },
    },),
    it({
      name: 'reports the own failure of a failed package whose dependency is held back too',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', hold: 'red', },
            { id: 'unpackable', needs: ['broken',], pack: 'failed', },
          ],
        },);
        expect(outcome.failures
          .get(nameOf('unpackable',),),).toContain('it could not be built and packed: stand-in',);
      },
    },),
    it({
      name: 'holds back a package the pack job reported nothing of',
      fn: async () => {
        const outcome = await runPublish({ packages: [{ id: 'lost', pack: 'unreported', },], },);
        expect(outcome.steps,).toEqual([],);
        expect(outcome.failures
          .get(nameOf('lost',),),).toContain('the pack job reported nothing of it',);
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
      name: 'asks the registry nothing and uploads nothing on a dry run, and still holds back a failed package',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'broken', hold: 'red', },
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
        expect(outcome.waiting,).toEqual([],);
      },
    },),
    it({
      name: 'holds back the dependent of a deferred package the push checks failed',
      fn: async () => {
        const outcome = await runPublish({
          packages: [
            { id: 'refused', hold: 'red', },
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
