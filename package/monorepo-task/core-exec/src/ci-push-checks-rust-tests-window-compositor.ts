/**
 The nested compositor (`package/nested-wayland-session/cli`) that every window test of the Rust tests check starts: its
 build, once a leg, and what it draws with on the runner.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  redReasonOf,
} from './ci-push-checks-package-tests-task.ts';
import { WINDOW_COMPOSITOR_CRATE, } from './ci-push-checks-rust-tests-other-checks.ts';
import type {
  CrateFetcher,
  NeededStepRunner,
} from './ci-push-checks-rust-tests-run.ts';
import { runProgram, } from './github-actions-step-support.ts';

//region Constants

/**
 The task that builds the compositor, which every window test starts.
 */
export const WINDOW_COMPOSITOR_BUILD_TASK: string = `//${WINDOW_COMPOSITOR_CRATE}:build`;

/**
 Where the built compositor lies under the checkout.
 */
const COMPOSITOR_PROGRAM = `${WINDOW_COMPOSITOR_CRATE}/target/release/monochromatic-nested-wayland-session`;

//endregion Constants

//region Building it and asking what it draws with

/**
 Says which driver the window tests draw with, in the compositor's own words.

 @param cwd - the checkout root

 @returns the lines the compositor answered

 @example
 ```ts
 await drawingLinesOf({ cwd: process.cwd() });
 ```
 */
export async function drawingLinesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly string[]> {
  /**
   What the compositor lists of this runner.
   */
  const listed = await runProgram({
    file: join(
      cwd,
      COMPOSITOR_PROGRAM,
    ),
    args: ['--list-gpus',],
    cwd,
    captureStdout: true,
  },);
  return [
    `Window tests draw on the processor, a hosted runner has no graphics card. The compositor's --list-gpus ended with status ${String(listed.status,)}:`,
    ...listed.stdout
      .trimEnd()
      .split('\n',)
      .map(function indented(line: string,): string {
        return `    ${line}`;
      },),
  ];
}

/**
 Why the compositor cannot be used, or an empty string when it is built. Its locked dependencies are fetched first, as
 each crate's are.

 @param cwd - the checkout root

 @param fetch - fetches one crate's dependencies

 @param runNeeded - meets one step

 @returns the reason, or an empty string

 @example
 ```ts
 await compositorFailureOf({ cwd: process.cwd(), fetch, runNeeded });
 ```
 */
export async function compositorFailureOf({
  cwd,
  fetch,
  runNeeded,
}: {
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly runNeeded: NeededStepRunner;
},): Promise<string> {
  /**
   What fetching the compositor's locked dependencies left.
   */
  const fetched = await fetch({
    folder: WINDOW_COMPOSITOR_CRATE,
    cwd,
  },);
  if (fetched.status !== 0) {
    return `the locked dependencies of the nested compositor could not be fetched: cargo ended with exit status ${String(fetched.status,)}`;
  }
  /**
   What building it left.
   */
  const built = await runNeeded({
    step: {
      kind: 'task',
      target: WINDOW_COMPOSITOR_BUILD_TASK,
    },
    cwd,
  },);
  /**
   Why the build is red, or an empty string.
   */
  const reason = redReasonOf({ run: built, },);
  return reason === '' ? '' : `the nested compositor could not be built: ${reason}`;
}

//endregion Building it and asking what it draws with
