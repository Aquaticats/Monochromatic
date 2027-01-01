/**
 Stand-in programs that record how a step program called them, for the tests of the release step programs: each one is
 a small Node script on the disposable runner's `PATH` that appends its arguments to a record file and then does what
 the test wrote in its body.

 Stand-ins claim nothing about the real programs; a test that needs a real program's output says where it copied it from.

 @module
 */

import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import type {
  StepFixture,
  StepRun,
} from './github-actions-step-fixture-types.ts';

/**
 Writes a stand-in that records its arguments, one JSON line per call, then runs the body, which sees them as `args`.

 @param fixture - The disposable runner

 @param name - Program name on `PATH`

 @param body - Further CommonJS source

 @example
 ```ts
 await writeRecorder({ fixture, name: 'gh', body: 'process.exit(1);', },);
 ```
 */
export async function writeRecorder(
  {
    fixture,
    name,
    body = '',
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
    readonly body?: string;
  },
): Promise<void> {
  await fixture.writeProgram({
    name,
    source: `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${name}.jsonl'), JSON.stringify(args) + '\\n');
${body}
`,
  },);
}

/**
 Reads the calls a stand-in recorded.

 @param fixture - The disposable runner

 @param name - Program name

 @returns The argument list of each call, in order; none when it was never called

 @example
 ```ts
 const calls = await callsOf({ fixture, name: 'gh', },);
 ```
 */
export async function callsOf(
  {
    fixture,
    name,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
  },
): Promise<readonly unknown[]> {
  return (await readIfPresent(join(
    fixture.records,
    `${name}.jsonl`,
  ),))
    .split('\n',)
    .filter(function written(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 Runs a step program of the test's package on the disposable runner, with the Node that runs the test.

 @param fixture - The disposable runner

 @param program - File name of the program under the directory

 @param args - Arguments of the step's run line

 @param env - Variables of the step

 @param directory - Folder holding the program, the package's `src` folder when absent

 @returns What the step left

 @example
 ```ts
 const run = await runStepProgram({ fixture, program: 'check-runner-architecture.ts', env: { MACHINE: 'x86_64', }, },);
 ```
 */
export async function runStepProgram(
  {
    fixture,
    program,
    args = [],
    env = {},
    directory = join(
      process.cwd(),
      'src',
    ),
  }: {
    readonly fixture: StepFixture;
    readonly program: string;
    readonly args?: readonly string[];
    readonly env?: Readonly<Record<string, string>>;
    readonly directory?: string;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      join(
        directory,
        program,
      ),
      ...args,
    ],
    env,
  },);
}
