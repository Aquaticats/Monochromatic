/**
 Controls for the order of the Oxlint package check's work: what it builds together, what it builds by itself, and how many
 packages it lints at once.

 Every call is given its stand-ins, so no case needs Pants or a linter.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  buildInOneCall,
  oxlintChangedPackages,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 A package another one imports built output of.
 */
const IMPORTED = 'package/imported/core';

/**
 The packages the check lints, in its order.
 */
const LINTED = [
  'package/a/core',
  'package/b/core',
  'package/c/core',
  'package/d/core',
] as const;

/**
 The package that imports the other one's output.
 */
const [IMPORTING,] = LINTED;

/**
 What a clean lint prints.
 */
const CLEAN = 'Found 0 warnings and 0 errors.\n';

/**
 The status a program ends with when it failed.
 */
const FAILED_STATUS = 1;

/**
 Runs the check over {@link LINTED}, each needing its own build and one importing {@link IMPORTED}.

 @param together - whether the builds of one call succeed

 @param atOnce - how many packages may be linted at once

 @param failing - a package whose build fails

 @returns what happened in order, the most packages linted at the same time, and the check's status

 @example
 ```ts
 await runCheck({ together: true, atOnce: 2 });
 ```
 */
async function runCheck({
  together,
  atOnce,
  failing,
}: {
  readonly together: boolean;
  readonly atOnce: number;
  readonly failing?: string;
},): Promise<{
  readonly events: readonly string[];
  readonly most: number;
  readonly status: number;
}> {
  /**
   What the check did, in order.
   */
  const events: string[] = [];
  /**
   How many packages are linted now, and the most there were.
   */
  const running = {
    now: 0,
    most: 0,
  };
  /**
   The check's status.
   */
  const status = await oxlintChangedPackages({
    since: 'whole-tree',
    cwd: '/checkout',
    packages: LINTED.join(' ',),
    atOnce,
    hasTask: async function everyTask() {
      return true;
    },
    hasBuild: async function everyBuild() {
      return true;
    },
    dependencyFoldersOf: async function importedBy({ folder, },) {
      return folder === IMPORTING ? [IMPORTED,] : [];
    },
    buildTogether: async function joint({ folders, },) {
      events.push(`together ${folders.join(' ',)}`,);
      return together ? folders : [];
    },
    runBuild: async function alone({ folder, },) {
      events.push(`build ${folder}`,);
      return {
        status: folder === failing ? FAILED_STATUS : 0,
        stdout: '',
      };
    },
    runTask: async function lint({ folder, },) {
      events.push(`lint ${folder}`,);
      running.now += 1;
      running.most = Math.max(
        running.most,
        running.now,
      );
      // The others get their turn before this one ends.
      await new Promise(function later(resolve,) {
        setImmediate(resolve,);
      },);
      running.now -= 1;
      return {
        status: 0,
        stdout: CLEAN,
      };
    },
    print: function ignore() {
      // The lines are asserted elsewhere.
    },
    printError: function ignoreError() {
      // The lines are asserted elsewhere.
    },
  },);
  return {
    events,
    most: running.most,
    status,
  };
}

//endregion Fixtures

await describe({
  name: 'the order of the Oxlint package check',
  children: [
    it({
      name: 'builds imported packages in one call, the others in the next, and lints when both are over',
      fn: async () => {
        expect((await runCheck({
          together: true,
          atOnce: LINTED.length,
        },)).events,).toStrictEqual([
          `together ${IMPORTED}`,
          `together ${LINTED.join(' ',)}`,
          ...LINTED.map(function linted(folder,) {
            return `lint ${folder}`;
          },),
        ],);
      },
    },),
    it({
      name: 'builds each package by itself after a call that built none, and leaves out only the lint of the one that fails',
      fn: async () => {
        const [, failing,] = LINTED;
        const { events, status, } = await runCheck({
          together: false,
          atOnce: LINTED.length,
          failing,
        },);
        expect(status,).toBe(1,);
        expect(events.filter(function isAlone(event,) {
          return event.startsWith('build ',);
        },),).toStrictEqual([
          IMPORTED,
          ...LINTED,
        ].map(function built(folder,) {
          return `build ${folder}`;
        },),);
        expect(events.filter(function isLint(event,) {
          return event.startsWith('lint ',);
        },),).toStrictEqual(LINTED.filter(function isWell(folder,) {
          return folder !== failing;
        },)
          .map(function linted(folder,) {
            return `lint ${folder}`;
          },),);
      },
    },),
    ...[1, 2, LINTED.length,].map(function bounded(atOnce,) {
      return it({
        name: `lints ${String(atOnce,)} at once and never more when told so`,
        fn: async () => {
          expect((await runCheck({
            together: true,
            atOnce,
          },)).most,).toBe(atOnce,);
        },
      },);
    },),
  ],
},);

await describe({
  name: buildInOneCall.name,
  children: [
    it({
      name: 'gives Pants every build in one call, leaves out a package without one, and answers none when the call fails',
      fn: async () => {
        await using checkout = await usingTempDirectory({ prefix: 'builds-in-one-call-', },);
        const [whole, script, without,] = LINTED;
        await Promise.all(Object.entries({
          [whole]: 'adhoc_tool(\n    name="build",\n)\n',
          [script]: 'adhoc_tool(\n    name="build.js",\n)\nadhoc_tool(\n    name="build",\n)\n',
          [without]: 'adhoc_tool(\n    name="lint.oxlint",\n)\n',
        },)
          .map(async function writePackage([folder, text,],) {
            await mkdir(
              join(
                checkout.path,
                folder,
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                checkout.path,
                folder,
                'BUILD',
              ),
              text,
            );
          },),);
        await Promise.all([0, FAILED_STATUS,].map(async function callEndsWith(status,) {
          /**
           The arguments of each call.
           */
          const calls: (readonly string[])[] = [];
          expect(await buildInOneCall({
            folders: [whole, script, without,],
            cwd: checkout.path,
            atOnce: 2,
            run: async function pants({ args, },) {
              calls.push(args,);
              return {
                status,
                stdout: '',
              };
            },
          },),).toStrictEqual(status === 0 ? [whole, script,] : [],);
          expect(calls,).toStrictEqual([
            [
              // Without it Pants starts builds again whenever another one writes its output.
              '--no-watch-filesystem',
              '--no-pantsd',
              'export-codegen',
              `//${whole}:build`,
              `//${script}:build.js`,
            ],
          ],);
        },),);
      },
    },),
    it({
      name: 'starts nothing for a single build, which gains nothing from it',
      fn: async () => {
        await using checkout = await usingTempDirectory({ prefix: 'one-build-alone-', },);
        const [only,] = LINTED;
        await mkdir(
          join(
            checkout.path,
            only,
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            checkout.path,
            only,
            'BUILD',
          ),
          'adhoc_tool(\n    name="build",\n)\n',
        );
        expect(await buildInOneCall({
          folders: [only,],
          cwd: checkout.path,
          atOnce: 1,
          run: async function unexpected() {
            throw new Error('Pants was started for a single build',);
          },
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
