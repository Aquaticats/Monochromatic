// Typed child-process event waits for the IDE inspection scripts.

import type { ChildProcess } from 'node:child_process';
import type { ProcessResult } from './async-child-process.ts';

/**
 What a child process exit event reports.

 `code` and `signal` reuse the result fields from `node:child_process` so they stay the external status shapes.
 */
export type ChildExit = {
  readonly code: ProcessResult<string>['status'];
  readonly signal: ProcessResult<string>['signal'];
};

/**
 Wait for one child process to exit and return its exit status and signal.

 @param child - The running child process.

 @returns The exit status and signal reported by the `exit` event.

 @internal
 */
export function waitForChildExit(child: ChildProcess): Promise<ChildExit> {
  /**
   The settled exit promise.
   */
  const {
    promise,
    resolve
  } = Promise.withResolvers<ChildExit>();
  child.once(
    'exit',
    function childExited(
      code,
      signal
    ) {
      resolve({
        code,
        signal
      });
    }
  );
  return promise;
}
