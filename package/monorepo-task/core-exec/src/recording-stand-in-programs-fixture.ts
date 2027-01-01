/**
 The recording stand-ins of `@monochromatic-dev/github-actions-step-test-fixture` for the tests of `core-exec`.

 The files of `core-exec` that write and read recording stand-ins and run a step program import this file under its old
 name. The stand-ins live in a package of their own so that a change to them starts only the tests of the part that uses
 them. What they start here is a program of this folder.

 @module
 */

import { runStepProgram as runStepProgramOf, } from '../../../github-actions-step/test-fixture/src/recording-stand-in-programs-fixture.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';

export {
  callsOf,
  writeRecorder,
} from '../../../github-actions-step/test-fixture/src/recording-stand-in-programs-fixture.ts';

/**
 Runs a step program of this folder on the disposable runner, with the Node that runs the test.

 @param request - disposable runner, file name of the program in this folder, its arguments and its variables

 @returns what the step left

 @example
 ```ts
 const run = await runStepProgram({ fixture, program: 'check-runner-architecture.ts', env: { MACHINE: 'x86_64', }, },);
 ```
 */
export async function runStepProgram(
  request: Readonly<Omit<Parameters<typeof runStepProgramOf>[0], 'directory'>>,
): Promise<StepRun> {
  return await runStepProgramOf({
    ...request,
    directory: import.meta.dirname,
  },);
}
