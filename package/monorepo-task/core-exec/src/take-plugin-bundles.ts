#!/usr/bin/env node

/**
 Command-line entry of `pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles`: writes the bundle
 files a red GitHub run built into the checkout.

 The decision, validation and file writing live in `take-plugin-bundles-logic.ts` beside this file. This entry passes
 the real program runner and the process streams. It commits nothing.

 @example
 ```bash
 pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles -- 123456
 ```
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { runProgram, } from './github-actions-step-support.ts';
import {
  takePluginBundles,
  type TakePluginBundlesProgramAnswer,
  type TakePluginBundlesProgramRequest,
} from './take-plugin-bundles-logic.ts';

/**
 Runs one program with standard output and error captured, passing arguments without a shell.

 @param request - the program, its arguments and its working folder

 @returns its status and both streams
 */
async function runRealProgram(request: TakePluginBundlesProgramRequest,): Promise<TakePluginBundlesProgramAnswer> {
  /**
   What the program left.
   */
  const outcome = await runProgram({
    file: request.file,
    args: [...request.args,],
    cwd: request.cwd,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
    stderr: outcome.stderr,
  };
}

process.exitCode = await takePluginBundles({
  cwd: process.cwd(),
  argv: process.argv
    .slice(2,),
  temporaryRoot: join(
    homedir(),
    'temp',
    'agent',
  ),
  run: runRealProgram,
  print(line,) {
    process.stdout
      .write(`${line}\n`,);
  },
  printError(line,) {
    process.stderr
      .write(`${line}\n`,);
  },
},);
