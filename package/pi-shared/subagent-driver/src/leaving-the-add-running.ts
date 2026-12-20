/**
 Leaves a still-running worktree add running when its bound stops waiting: hands each of its pipes to a detached keeper that
 drains it, and lets this process end without waiting for the add.

 A pipe whose reader ended would break the next write the add makes, so a keeper holds each read end until the add closes it; the
 keeper is a Node process that reads and discards its standard input, and it ends when the add's pipe closes.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';

/**
 The program that drains one pipe and says nothing, as the text Node runs with `-e`.

 @returns the program text

 @example
 ```ts
 const program = drainingProgram();
 ```
 */
function drainingProgram(): string {
  return 'process.stdin.resume()';
}

/**
 Leaves a still-running command running: hands each of its pipes to a detached keeper that drains it, and lets this process end
 without waiting for the command.

 @param child - the still-running command

 @example
 ```ts
 leaveTheAddRunning({ child, });
 ```
 */
export function leaveTheAddRunning({ child, }: { readonly child: ChildProcess },): void {
  for (const stream of [
    child.stdout,
    child.stderr,
  ]) {
    if (stream === null) {
      continue;
    }
    stream.removeAllListeners('data',);
    stream.pause();
    /**
     The detached keeper draining this stream's pipe until the add closes it.
     */
    const keeper = spawn(
      process.execPath,
      [
        '-e',
        drainingProgram(),
      ],
      {
        stdio: [
          stream,
          'ignore',
          'ignore',
        ],
        detached: true,
      },
    );
    keeper.on(
      'error',
      function keeperUnableToStart() {
        // A keeper that could not start leaves the add's pipe as it was; the add still runs to its own end.
      },
    );
    keeper.unref();
  }
  child.unref();
}
