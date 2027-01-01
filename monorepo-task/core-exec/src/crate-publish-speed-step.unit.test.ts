/**
 Exercises the speed task step program and the function beside `speedTasksOf` it calls: a passing speed task writes the
 record the publish and release jobs require, and a red one names the task and reason and writes no record.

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
 The speed step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'crate-publish-speed-step.ts',
);

/**
 The commit the run of these tests publishes.
 */
const COMMIT = 'the-published-commit';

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
 Writes a package's `BUILD` file with one optimized test task.

 @param fixture - the disposable runner

 @param name - the task's name

 @param folder - the package's folder
 */
async function writeBuild({
  fixture,
  name,
  folder = 'package/a/cli',
}: {
  readonly fixture: StepFixture;
  readonly name: string;
  readonly folder?: string;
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
    `adhoc_tool(\n    name="${name}",\n    runnable="//:cargo",\n    args=["nextest", "run", "--release"],\n)\n`,
  );
}

await describe({
  name: 'the speed task step',
  children: [
    it({
      name: 'runs the crate\'s speed task and writes the record when it passes',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({ '//package/a/cli:test.speed': {
            output: PASSING_OUTPUT,
            status: 0,
          }, },),
        },);
        await writeBuild({
          fixture,
          name: 'test.speed',
        },);
        const run = await fixture.run({
          command: [process.execPath, PROGRAM,],
          env: {
            LEG: JSON.stringify({
              crate: 'a',
              version: '1.0.0',
              directory: 'package/a/cli',
            },),
            GITHUB_SHA: COMMIT,
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(0,);
        /**
         The record the step wrote.
         */
        const record = await readIfPresent(join(
          fixture.runnerTemp,
          'speed/a',
        ),);
        expect(record,).toBe(`${COMMIT}\npassed\n`,);
      },
    },),
    it({
      name: 'names the red speed task and its reason, and writes no record',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({ '//package/a/cli:test.speed': {
            output: FAILING_OUTPUT,
            status: 1,
          }, },),
        },);
        await writeBuild({
          fixture,
          name: 'test.speed',
        },);
        const run = await fixture.run({
          command: [process.execPath, PROGRAM,],
          env: {
            LEG: JSON.stringify({
              crate: 'a',
              version: '1.0.0',
              directory: 'package/a/cli',
            },),
            GITHUB_SHA: COMMIT,
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('the speed task //package/a/cli:test.speed of package/a/cli is red',);
        expect(run.stderr,).toContain('ended with exit status 1',);
        /**
         The record path, absent when no record was written.
         */
        const record = await readIfPresent(join(
          fixture.runnerTemp,
          'speed/a',
        ),);
        expect(record,).toBe('',);
      },
    },),
    it({
      name: 'runs the optimized test task of the .bench package beside the crate, and names it when it is red',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({ '//package/a/cli.bench:test': {
            output: FAILING_OUTPUT,
            status: 1,
          }, },),
        },);
        await writeBuild({
          fixture,
          name: 'test',
          folder: 'package/a/cli.bench',
        },);
        const run = await fixture.run({
          command: [process.execPath, PROGRAM,],
          env: {
            LEG: JSON.stringify({
              crate: 'a',
              version: '1.0.0',
              directory: 'package/a/cli',
            },),
            GITHUB_SHA: COMMIT,
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('the speed task //package/a/cli.bench:test of package/a/cli is red',);
        expect(run.stderr,).toContain('ended with exit status 1',);
        /**
         The record path, absent when no record was written.
         */
        const record = await readIfPresent(join(
          fixture.runnerTemp,
          'speed/a',
        ),);
        expect(record,).toBe('',);
      },
    },),
    it({
      name: 'refuses a speed test task that printed no nextest summary',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: pantsAnswering({ '//package/a/cli:test.speed': {
            output: '     Running tests\n',
            status: 0,
          }, },),
        },);
        await writeBuild({
          fixture,
          name: 'test.speed',
        },);
        const run = await fixture.run({
          command: [process.execPath, PROGRAM,],
          env: {
            LEG: JSON.stringify({
              crate: 'a',
              version: '1.0.0',
              directory: 'package/a/cli',
            },),
            GITHUB_SHA: COMMIT,
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('printed no nextest summary',);
        /**
         The record path, absent when no record was written.
         */
        const record = await readIfPresent(join(
          fixture.runnerTemp,
          'speed/a',
        ),);
        expect(record,).toBe('',);
      },
    },),
  ],
},);
