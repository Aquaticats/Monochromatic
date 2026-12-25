#!/usr/bin/env node

/**
 The readonly semantic bridge host-evidence step for the runners Pants does not support.

 Windows has no Pants archive, so the three commands the Linux job runs through Pants run here as the direct Node
 programs the package's tasks declare. The build runs first, then the two host-evidence programs, each in the package
 folder; every command starts whatever the ones before it did, and the step ends with status 1 once they have all run.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node before any
 dependency is installed.

 @module
 */

import { join, } from 'node:path';

import {
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The number of failures that is no failure at all.
 */
const NO_FAILURES = 0;

/**
 One failed command's count.
 */
const ONE_FAILURE = 1;

/**
 The package folder the commands run in, relative to the checkout root.
 */
const PACKAGE_FOLDER: readonly string[] = [
  'package',
  'oxlint-plugin',
  'prefer-readonly-parameter-type',
];

/**
 Preload that fails a test file ending with status 0 without having run a test, as the package's tasks start each.
 */
const REFUSE_A_FILE_THAT_RAN_NO_TEST =
  '--import=@monochromatic-dev/test-harness-core/ts/refuse-a-test-file-that-ran-no-test.ts';

/**
 The commands of the readonly semantic bridge host evidence, in the order the workflow runs them.
 */
const COMMANDS: readonly (readonly string[])[] = [
  [
    '../../../node_modules/rolldown/bin/cli.mjs',
    '--configLoader',
    'native',
    '--config',
    'rolldown.node.config.ts',
  ],
  [
    REFUSE_A_FILE_THAT_RAN_NO_TEST,
    'src/typescript-sync-adapter.unit.test.ts',
  ],
  [
    REFUSE_A_FILE_THAT_RAN_NO_TEST,
    'src/external-consumer.unit.test.ts',
  ],
];

/**
 Runs one command and returns one when it failed, so the next command still starts.

 @param args - the command's arguments

 @param cwd - the folder the command runs in

 @returns 0 when the command passed, 1 when it failed

 @example
 ```ts
 const failures = await runOneCommand({ args: ['src/external-consumer.unit.test.ts'], cwd });
 ```
 */
async function runOneCommand({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<number> {
  /**
   What the command left; its own output is the step's.
   */
  const outcome = await runProgram({
    file: process.execPath,
    args,
    cwd,
  },);
  /**
   The command line as the log names it.
   */
  const name = args.join(' ',);
  if (outcome.status === NO_FAILURES) {
    say(`- passed: ${name}`,);
    return NO_FAILURES;
  }
  sayOnStandardError(`::error::${name} failed`,);
  say(`- failed: ${name}`,);
  return ONE_FAILURE;
}

/**
 Runs the readonly semantic bridge host-evidence commands.

 @throws {@link StepExitError} With status 1 when any command failed

 @example
 ```ts
 await runSemanticBridgeHostEvidence();
 ```
 */
async function runSemanticBridgeHostEvidence(): Promise<void> {
  /**
   The package folder every command runs in.
   */
  const cwd = join(
    process.cwd(),
    ...PACKAGE_FOLDER,
  );
  /**
   How many commands failed.
   */
  const failures = await COMMANDS.reduce(
    async function runNext(
      previous: Promise<number>,
      args: readonly string[],
    ): Promise<number> {
      /**
       The failures the earlier commands left.
       */
      const failedBefore = await previous;
      return failedBefore + await runOneCommand({
        args,
        cwd,
      },);
    },
    Promise.resolve(NO_FAILURES,),
  );
  if (failures !== NO_FAILURES) throw new StepExitError(1,);
}

await runStep(runSemanticBridgeHostEvidence,);
