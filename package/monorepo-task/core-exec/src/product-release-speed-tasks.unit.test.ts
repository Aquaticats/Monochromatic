/**
 Exercises the step that runs a released product's speed tasks: every speed task of every crate the product is built from
 runs one after another, and a red one names the task and folder and ends the step red so the release is withheld.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'product-release-speed-tasks.ts',
);

/**
 What a passing nextest run prints last.
 */
const PASSING_OUTPUT = '     Summary [   0.795s] 235 tests run: 235 passed, 31 skipped\n';

/**
 What a failing nextest run prints last.
 */
const FAILING_OUTPUT = '     Summary [   1.299s] 192/234 tests run: 191 passed, 1 failed, 1 skipped\n';

/**
 Source of a stand-in `pants` that records its arguments and answers by the last argument.

 @param answers - each answer by the text the last argument holds

 @returns the script source
 */
function pantsAnswering(answers: Readonly<Record<string, {
  readonly output: string;
  readonly status: number;
}>>,): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'pants.jsonl'), JSON.stringify(args) + '\\n');
const found = Object.entries(${JSON.stringify(answers,)}).find(([text]) => args.at(-1).includes(text));
if (found !== undefined) {
  process.stdout.write(found[1].output);
  process.exit(found[1].status);
}
`;
}

/**
 Writes a crate's `BUILD` file with the named targets.

 @param fixture - the disposable runner

 @param folder - the crate's package folder

 @param names - each target's name

 @param nextest - whether a target runs nextest
 */
async function writeBuild({
  fixture,
  folder,
  names,
  nextest,
}: {
  readonly fixture: StepFixture;
  readonly folder: string;
  readonly names: readonly string[];
  readonly nextest: (name: string,) => boolean;
}): Promise<void> {
  await mkdir(
    join(
      fixture.checkout,
      folder,
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.checkout,
      folder,
      'BUILD',
    ),
    names.map(function targetOf(name,) {
      return `adhoc_tool(\n    name="${name}",\n    runnable="//:cargo",\n    args=${nextest(name,) ? '["nextest", "run", "--release"]' : '["run", "--release"]'},\n)\n`;
    },)
      .join('',),
  );
}

/**
 The argument lists the stand-in `pants` was run with.

 @param fixture - the disposable runner

 @returns one list per run
 */
async function pantsRunsOf({ fixture, }: { readonly fixture: StepFixture; }): Promise<readonly (readonly string[])[]> {
  return (await readIfPresent(join(
    fixture.records,
    'pants.jsonl',
  ),))
    .split('\n',)
    .filter(function isLine(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Runs the program with the packages output of the selection step.

 @param fixture - the disposable runner

 @param packages - the `PACKAGES` value

 @returns what the step left
 */
async function runSpeedTasks({
  fixture,
  packages,
}: {
  readonly fixture: StepFixture;
  readonly packages: string;
}) {
  return await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: { PACKAGES: packages, },
  },);
}

await describe({
  name: 'the released product\'s speed tasks',
  children: [
    it({
      name: 'runs every speed task of every crate of the release, one after another, and no task that only prints numbers',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({
            '//package/a/cli:test.speed': {
              output: PASSING_OUTPUT,
              status: 0,
            },
            '//package/b/core-rust:test.speed': {
              output: PASSING_OUTPUT,
              status: 0,
            },
          },),
        },);
        await writeBuild({
          fixture,
          folder: 'package/a/cli',
          names: ['test', 'test.speed', 'bench',],
          nextest: function runsNextest(name,) {
            return (name === 'test') || (name === 'test.speed');
          },
        },);
        await writeBuild({
          fixture,
          folder: 'package/b/core-rust',
          names: ['test', 'test.speed',],
          nextest: function runsNextest() {
            return true;
          },
        },);
        const run = await runSpeedTasks({
          fixture,
          packages: 'package/a/cli package/b/core-rust',
        },);
        expect(run.status,).toBe(0,);
        expect(await pantsRunsOf({ fixture, },),).toEqual([
          ['--no-pantsd', 'export-codegen', '//package/a/cli:test.speed',],
          ['--no-pantsd', 'export-codegen', '//package/b/core-rust:test.speed',],
        ],);
      },
    },),
    it({
      name: 'says that nothing was timed, and does not claim a pass, when no crate of the release has a speed task',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({},),
        },);
        await writeBuild({
          fixture,
          folder: 'package/a/cli',
          names: ['test',],
          nextest: function runsNextest() {
            return true;
          },
        },);
        const run = await runSpeedTasks({
          fixture,
          packages: 'package/a/cli',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('::warning::None of the release\'s crates has a speed task, so nothing of this release was timed: package/a/cli',);
        expect(run.stdout,).not.toContain('passed',);
        expect(await pantsRunsOf({ fixture, },),).toEqual([],);
      },
    },),
    it({
      name: 'stops at a red speed task, names its folder and task, and runs no later task',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({
            '//package/a/cli:test.speed': {
              output: FAILING_OUTPUT,
              status: 1,
            },
            '//package/b/core-rust:test.speed': {
              output: PASSING_OUTPUT,
              status: 0,
            },
          },),
        },);
        await writeBuild({
          fixture,
          folder: 'package/a/cli',
          names: ['test.speed',],
          nextest: function runsNextest() {
            return true;
          },
        },);
        await writeBuild({
          fixture,
          folder: 'package/b/core-rust',
          names: ['test.speed',],
          nextest: function runsNextest() {
            return true;
          },
        },);
        const run = await runSpeedTasks({
          fixture,
          packages: 'package/a/cli package/b/core-rust',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('::error::the speed task //package/a/cli:test.speed of package/a/cli is red',);
        expect(run.stderr,).toContain('ended with exit status 1',);
        expect(run.stderr,).toContain('so the release is not published',);
        expect(await pantsRunsOf({ fixture, },),).toEqual([
          ['--no-pantsd', 'export-codegen', '//package/a/cli:test.speed',],
        ],);
      },
    },),
  ],
},);
