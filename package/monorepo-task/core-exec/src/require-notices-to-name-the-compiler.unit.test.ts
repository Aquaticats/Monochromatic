/**
 Exercises the check that a release's notices name the compiler its program is built with, through the step program that
 asks for it, `write-license-notices-of-program.ts`.

 The released program and `rustc` are stand-ins. The two compiler lines are what trial run 51922346514 of the system
 monitor's release wrote into its notices and what compiled its program.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { join, } from 'node:path';

import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 The compiler of the job, as `rustc --version` says it.
 */
const COMPILER_OF_THE_JOB = 'rustc 1.103.0-nightly (6f5af70d5 2026-12-25)';

/**
 The compiler of the runner's image, as `rustc --version` says it.
 */
const COMPILER_OF_THE_IMAGE = 'rustc 1.100.1 (20ddd0171 2026-11-25)';

/**
 The line of a notices file that names a compiler, as `package/third-party-notices/core` writes it.

 @param compiler - compiler to name

 @returns the line

 @example
 ```ts
 const line = compilerLine('rustc 1.100.1 (20ddd0171 2026-11-25)');
 ```
 */
function compilerLine(compiler: string,): string {
  return `Compiled into the program from ${compiler}. This is the notice that toolchain ships (share/doc/rust/COPYRIGHT-library.html), converted to text.`;
}

/**
 Runs the notices step on a program that prints the given notices.

 @param notices - what the program prints

 @param rustc - source of the stand-in `rustc`

 @param asked - whether the step is asked to check the compiler

 @returns what the step left

 @example
 ```ts
 const run = await runCheck({ notices: 'no compiler here', });
 ```
 */
async function runCheck({
  notices,
  rustc = `console.log(${JSON.stringify(COMPILER_OF_THE_JOB,)});`,
  asked = true,
}: {
  readonly notices: string;
  readonly rustc?: string;
  readonly asked?: boolean;
},): Promise<StepRun> {
  await using fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'program',
    source: `console.log(${JSON.stringify(notices,)});`,
  },);
  await fixture.writeProgram({
    name: 'rustc',
    source: rustc,
  },);
  return await runStepProgram({
    fixture,
    program: 'write-license-notices-of-program.ts',
    env: {
      PROGRAM: join(
        fixture.root,
        'programs',
        'program',
      ),
      NOTICES_FILE: join(
        fixture.runnerTemp,
        'notices.txt',
      ),
      ...(asked ? { NOTICES_NAME_COMPILER: 'true', } : {}),
    },
  },);
}

await describe({
  name: 'the notices name the compiler of the job',
  children: [
    it({
      name: 'accepts notices that name the compiler the job builds with',
      fn: async () => {
        const run = await runCheck({ notices: `Notices\n${compilerLine(COMPILER_OF_THE_JOB,)}\nMore`, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`The notices name the compiler of this job: ${COMPILER_OF_THE_JOB}`,);
      },
    },),
    it({
      name: 'fails notices of another compiler and names both',
      fn: async () => {
        const run = await runCheck({ notices: `Notices\n${compilerLine(COMPILER_OF_THE_IMAGE,)}\nMore`, },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(`::error::The notices name ${COMPILER_OF_THE_IMAGE}, and this job builds the program with ${COMPILER_OF_THE_JOB}`,);
      },
    },),
    it({
      name: 'fails notices that name no compiler',
      fn: async () => {
        const run = await runCheck({ notices: 'Notices without the standard library', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::error::The notices name no compiler,',);
      },
    },),
    it({
      name: 'ends with the status of a compiler that cannot say its version',
      fn: async () => {
        const run = await runCheck({
          notices: compilerLine(COMPILER_OF_THE_JOB,),
          rustc: 'process.exit(7);',
        },);
        expect(run.status,).toBe(7,);
      },
    },),
    it({
      name: 'asks no compiler when the release does not check it',
      fn: async () => {
        const run = await runCheck({
          notices: compilerLine(COMPILER_OF_THE_IMAGE,),
          rustc: 'process.exit(7);',
          asked: false,
        },);
        expect(run.status,).toBe(0,);
      },
    },),
  ],
},);
