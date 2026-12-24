/**
 Unit tests for choosing the task that tests a package before the registry takes it.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isJsonRecord,
  type PackageTestPlan,
  planPackageTest,
  UnrunnableTestTargetError,
} from '../dist/final/node/index.mjs';

import {
  caughtBy,
  fixtureRepository,
} from './package-test-fixtures.ts';

//region Fixtures

/**
 Repository-relative package directory of the cases.
 */
const DIRECTORY = 'package/example/core';

/**
 Plans the test run of a package whose `BUILD` holds the given text.

 @param buildText - `BUILD` contents.

 @returns The plan.

 @example
 ```ts
 await planFor('adhoc_tool(\n    name="test.unit",\n)\n');
 ```
 */
async function planFor(buildText: string,): Promise<PackageTestPlan> {
  await using repository = await fixtureRepository({ [`${DIRECTORY}/BUILD`]: buildText, },);
  return await planPackageTest({
    packageDirectory: join(
      repository.root,
      DIRECTORY,
    ),
    directory: DIRECTORY,
  },);
}

//endregion Fixtures

await describe({
  name: planPackageTest.name,
  children: [
    it({
      name: 'runs an adhoc_tool test.unit target through export-codegen',
      fn: async () => {
        expect(await planFor('adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n)\n',),)
          .toEqual({
            kind: 'task',
            target: 'test.unit',
            goal: 'export-codegen',
          },);
      },
    },),
    it({
      name: 'runs a run_shell_command test target through pants run, which export-codegen would leave unrun',
      fn: async () => {
        expect(await planFor('run_shell_command(\n    name="test.unit",\n    command="true",\n)\n',),)
          .toEqual({
            kind: 'task',
            target: 'test.unit',
            goal: 'run',
          },);
      },
    },),
    it({
      name: 'refuses a test target of a kind it has no goal for, naming the file, the target and the kind',
      fn: async () => {
        const caught = await caughtBy(async () => {
          await planFor('shell_command(\n    name="test.unit",\n    command="true",\n)\n',);
        },);
        expect(caught,).toBeInstanceOf(UnrunnableTestTargetError,);
        expect(String(caught,),).toContain(`${DIRECTORY}/BUILD declares test.unit as shell_command`,);
      },
    },),
    it({
      name: 'prefers test.unit over test',
      fn: async () => {
        expect(await planFor('adhoc_tool(\n    name="test",\n)\n\nadhoc_tool(\n    name="test.unit",\n)\n',),)
          .toEqual({
            kind: 'task',
            target: 'test.unit',
            goal: 'export-codegen',
          },);
      },
    },),
    it({
      name: 'runs test when there is no test.unit',
      fn: async () => {
        expect(await planFor('adhoc_tool(\n    name="test",\n)\n',),)
          .toEqual({
            kind: 'task',
            target: 'test',
            goal: 'export-codegen',
          },);
      },
    },),
    it({
      name: 'reads a target written on the line that opens it, with spaces around the equals sign',
      fn: async () => {
        expect(await planFor("run_shell_command(name = 'test.unit', command='true')\n",),)
          .toEqual({
            kind: 'task',
            target: 'test.unit',
            goal: 'run',
          },);
      },
    },),
    it({
      name: 'takes the kind of the call that holds the name, not of the call before it',
      fn: async () => {
        expect(await planFor('adhoc_tool(\n    name="lint",\n)\n\nrun_shell_command(\n    name="test.unit",\n)\n',),)
          .toEqual({
            kind: 'task',
            target: 'test.unit',
            goal: 'run',
          },);
      },
    },),
    it({
      name: 'finds no test in targets that only look like one',
      fn: async () => {
        expect(
          await planFor([
            'adhoc_tool(',
            '    name="test.mutation",',
            '    execution_dependencies=[":test.unit"],',
            String.raw`    args=["-e", "name=\"test.unit\","],`,
            ')',
            '',
          ].join('\n',),),
        )
          .toEqual({ kind: 'none', },);
      },
    },),
    it({
      name: 'finds no test in a package without a BUILD',
      fn: async () => {
        await using repository = await fixtureRepository({},);
        expect(await planPackageTest({
          packageDirectory: repository.root,
          directory: DIRECTORY,
        },),).toEqual({ kind: 'none', },);
      },
    },),
    it({
      name: 'surfaces a BUILD that cannot be read instead of calling the package untested',
      fn: async () => {
        await using repository = await fixtureRepository({},);
        await mkdir(join(
          repository.root,
          'BUILD',
        ),);
        const caught = await caughtBy(async () => {
          await planPackageTest({
            packageDirectory: repository.root,
            directory: DIRECTORY,
          },);
        },);
        expect(isJsonRecord(caught,) && caught.code,).toBe('EISDIR',);
      },
    },),
  ],
},);
