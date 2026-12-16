/**
 How this package asks git a question: which folder, never a prompt, and within a bound.

 A git that would ask for a password does not wait for one: a launcher runs unattended, and a git waiting on a terminal nobody is
 at is a run that never starts.

 @module
 */

import type { RunCommand, } from './run-command.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';
import type { QuietWindows, } from './quiet-windows-of-the-git-wrapper.ts';
import { runWatchedCommand, } from './an-add-watched-while-it-runs.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 Variables that turn every prompt git could ask into a failure, which a caller reads instead of waiting for a key nobody will
 press.
 */
export const GIT_ENVIRONMENT: Readonly<Record<string, string>> = {
  GIT_ASKPASS: '',
  GIT_TERMINAL_PROMPT: '0',
};

/**
 Seconds one git question may take. A worktree add on this machine answered in seconds, and a status on the whole repository
 takes less than a minute; two minutes is the bound that ends a git waiting on an index lock or a filesystem that stopped
 answering, and it is a bound rather than a measurement.
 */
export const GIT_TIMEOUT_SECONDS = 120;

/**
 Builds the git runner from the seam that runs a command.

 A question with a bound of its own is a question this runner may end at that bound. A question that names the wrapper's quiet
 windows instead is one about work that prints its own progress, which is a worktree add: it is run by the runner that reads the
 add's lines and its process tree and ends it only after it has shown no sign of work, because a clock over that work is what
 killed twenty-four adds of 2026-11-27 while they were still copying (issue 6563).

 @param run - how a command is run, which a test replaces

 @param onLine - where the lines of a question judged by its progress go as they arrive

 @returns how one git question is asked

 @example
 ```ts
 const git = gitRunnerOf({ run: runCommandWithChildProcess });
 ```
 */
export function gitRunnerOf({
  run,
  onLine,
}: {
  readonly run: RunCommand;

  /**
   Where the lines of a question judged by its progress go as they arrive, or nothing when no caller shows them.
   */
  readonly onLine?: (line: string) => void;
},): GitRunner {
  return async function gitIn({
    words,
    folder,
    timeoutMilliseconds = GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
    silenceWindows,
  }) {
    if (silenceWindows !== undefined) {
      /**
       What the watched runner answered.
       */
      const answered = await runWatchedCommand({
        command: 'git',
        words,
        folder,
        environment: GIT_ENVIRONMENT,
        windows: silenceWindows,
        ...(onLine === undefined ? {} : { onLine, }),
      },);
      return answered.output;
    }
    return await run({
      command: 'git',
      words,
      folder,
      environment: GIT_ENVIRONMENT,
      timeoutMilliseconds,
    },);
  };
}
