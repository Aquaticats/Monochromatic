/**
 The nested step runner of the x64 IDE release leg on a rented machine: runs one step program as the runner of GitHub
 does, with its own output file and what it added to the runner's files.

 Imports only `node:` and sibling files that need no installed package.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  valuesOfRunnerFile,
} from './ci-rented-machine-rules.ts';
import {
  failWith,
  runProgram,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The folder of the step programs of `core-exec`.
 */
const STEP_FOLDER = 'package/monorepo-task/core-exec/src';

/**
 What one nested step left for the step after it.
 */
export type StepResult = {
  readonly variables: Readonly<Record<string, string>>;
  readonly outputs: Readonly<Record<string, string>>;
  readonly folders: readonly string[];
};

/**
 The path of a step program of `core-exec`.

 @param name - The program file name

 @returns Its path from the checkout root

 @example
 ```ts
 stepPathOf('check-runner-architecture.ts');
 ```
 */
export function stepPathOf(name: string,): string {
  return join(
    STEP_FOLDER,
    name,
  );
}

/**
 The variables the steps see, from this process's own and what earlier steps wrote to the runner's files.

 @returns The variables copied from this process's environment

 @example
 ```ts
 const environment = initialEnvironment();
 ```
 */
export function initialEnvironment(): Record<string, string> {
  /**
   The variables copied so far.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if (value !== undefined) environment[name] = value;
  }
  return environment;
}

/**
 Runs one step program as the runner of GitHub does, with its own output file and what it added to the runner's files.

 @param program - Program path from the checkout root

 @param args - Arguments after the program

 @param cwd - Folder the program runs in

 @param environment - The variables the step sees

 @returns What the step added to the runner's environment, outputs and search path

 @throws {@link StepExitError} With the step's status when it fails

 @example
 ```ts
 await runStepProgram({ program: stepPathOf('check-runner-architecture.ts'), args: [], cwd: process.cwd(), environment });
 ```
 */
export async function runStepProgram({
  program,
  args = [],
  cwd,
  environment,
}: {
  readonly program: string;
  readonly args?: readonly string[];
  readonly cwd: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<StepResult> {
  /**
   Where the runner's files of this step stand.
   */
  const folder = join(
    environment.RUNNER_TEMP ?? failWith({
      message: '::error::RUNNER_TEMP is not set, so the rented leg has no folder for its steps.',
      status: 1,
    },),
    'steps',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The environment file of this step.
   */
  const environmentFile = join(
    folder,
    'environment',
  );
  /**
   The output file of this step.
   */
  const outputFile = join(
    folder,
    'output',
  );
  /**
   The search path file of this step.
   */
  const pathFile = join(
    folder,
    'path',
  );
  await Promise.all([
    writeFile(
      environmentFile,
      '',
    ),
    writeFile(
      outputFile,
      '',
    ),
    writeFile(
      pathFile,
      '',
    ),
  ],);
  /**
   How the step program ended.
   */
  const { status, } = await runProgram({
    file: process.execPath,
    args: [
      program,
      ...args,
    ],
    cwd,
    env: {
      ...environment,
      GITHUB_ENV: environmentFile,
      GITHUB_OUTPUT: outputFile,
      GITHUB_PATH: pathFile,
    },
  },);
  if (status !== 0)
    throw new StepExitError(status,);
  /**
   The variables the step wrote to the runner's files.
   */
  const variables = valuesOfRunnerFile(await readFile(
    environmentFile,
    'utf8',
  ),);
  /**
   The outputs the step wrote to the runner's files.
   */
  const outputs = valuesOfRunnerFile(await readFile(
    outputFile,
    'utf8',
  ),);
  /**
   The search path folders the step wrote to the runner's files.
   */
  const folders = (await readFile(
    pathFile,
    'utf8',
  ))
    .split('\n',)
    .filter(Boolean,);
  return {
    variables,
    outputs,
    folders,
  };
}

/**
 What the next step sees after one step.

 @param environment - The variables the step saw

 @param result - What the step left

 @returns The variables of the next step

 @example
 ```ts
 afterStep({ environment, result });
 ```
 */
export function afterStep({
  environment,
  result,
}: {
  readonly environment: Readonly<Record<string, string>>;
  readonly result: StepResult;
},): Record<string, string> {
  return {
    ...environment,
    ...result.variables,
    // A folder added later stands in front of those added before it.
    PATH: [
      ...result.folders
        .toReversed(),
      environment.PATH ?? '',
    ].join(':',),
  };
}
