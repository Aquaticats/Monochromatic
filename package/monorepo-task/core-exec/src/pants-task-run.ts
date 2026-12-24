/**
 Running one task through Pants inside a push check, showing what it prints and keeping it for the verdict.

 Imports only `node:` modules and sibling files that do, because a push-check step runs on the runner's own Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 The line Pants prints when a goal found nothing to run, and it then ends with status 0: a run that printed it ran
 nothing.
 */
export const PANTS_RAN_NOTHING = 'No codegen files/targets matched';

/**
 What one task left: its exit status and everything it printed.
 */
export type CapturedPantsRun = {
  /**
   The exit status, which a signal replaces with 1.
   */
  readonly status: number;
  /**
   Standard output and standard error, in the order they arrived.
   */
  readonly output: string;
};

/**
 Runs one task through Pants, printing what it prints as it arrives and keeping it.

 @param task - a task reference such as `//package/logger/core:test:unit`

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runCapturedPantsTask({ task: '//package/or-throw/core:test:unit', cwd: process.cwd() });
 ```
 */
export async function runCapturedPantsTask({
  task,
  cwd,
}: {
  readonly task: string;
  readonly cwd: string;
},): Promise<CapturedPantsRun> {
  /**
   The Pants process.
   */
  const child = spawn(
    PANTS_PROGRAM,
    [...pantsExportCodegenArgsOf({ task, },),],
    {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Everything it prints, as it arrives.
   */
  const pieces: string[] = [];
  for (const stream of [
    child.stdout,
    child.stderr,
  ]) {
    stream.setEncoding('utf8',)
      .on(
      'data',
      function collectAndPrint(chunk: string,): void {
        pieces.push(chunk,);
        process.stdout
          .write(chunk,);
      },
      );
  }
  /**
   How the child ended.
   */
  const ended: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The exit status, which a signal replaces with 1.
   */
  const [code,] = ended;
  return {
    status: (typeof code) === 'number' ? code : 1,
    output: pieces.join('',),
  };
}
