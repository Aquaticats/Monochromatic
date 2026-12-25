#!/usr/bin/env -S node --no-warnings

/**
 The `pants` that stands in front of the locked Pants: it ends a command whose `export-codegen` would leave out a named
 target, and turns itself into Pants for every other command.

 `pants export-codegen` on a `run_shell_command` target runs nothing and ends with status 0, which reads as a passed
 check. Decision: `doc/decision/a-pants-command-that-would-run-nothing-is-refused.md`.

 It is found on the search path through `on-search-path-before-the-locked-pants/pants`, a link to this file, and runs
 from source before any dependency is installed: it imports only `node:` modules and sibling files that do. It writes
 with `writeSync` and starts Node with `--no-warnings`, because opening `process.stderr` leaves the pipe it writes to
 non-blocking, and Pants would inherit that.

 @example
 ```bash
 pants --no-pantsd export-codegen //package/monorepo-task/core-exec:lint.oxlint
 # pants: nothing was run. ... Run it with: pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint
 ```

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- this process writes straight to file descriptor 2, see the file's head. */

import {
  writeSync,
} from 'node:fs';

import {
  NO_REFUSAL,
  pantsCommandRefusalOf,
  REFUSAL_EXIT_CODE,
} from './pants-goal-refusal.ts';
import {
  replaceWithPants,
} from './pants-hand-over.ts';
import {
  PantsStartError,
  pantsStartOf,
} from './pants-program-on-search-path.ts';

/**
 Status a shell gives a program it found and could not start.
 */
const COULD_NOT_START_STATUS = 126;

/**
 File descriptor of standard error.
 */
const STANDARD_ERROR = 2;

/**
 Writes one line to standard error without opening `process.stderr`.

 @param line - text without its line break

 @example
 ```ts
 say('pants: nothing was run.');
 ```
 */
function say(line: string,): void {
  writeSync(
    STANDARD_ERROR,
    `${line}\n`,
  );
}

/**
 The refusal for this command, or none when it cannot be judged.

 @param words - arguments given to Pants

 @returns the refusal message, or {@link NO_REFUSAL}

 @example
 ```ts
 refusalOrNone(['--version']); // NO_REFUSAL
 ```
 */
function refusalOrNone(words: readonly string[],): string | typeof NO_REFUSAL {
  try {
    return pantsCommandRefusalOf({
      words,
      workingDirectory: process.cwd(),
      reportUnreadable: say,
    },);
  }
  catch (error) {
    say(`pants: could not check this command, so Pants gets it as written: ${String(error,)}`,);
    return NO_REFUSAL;
  }
}

/**
 Arguments this invocation gives Pants.
 */
const words = process.argv
  .slice(2,);

/**
 Why nothing is run, when nothing is.
 */
const refusal = refusalOrNone(words,);

if (refusal === NO_REFUSAL) {
  try {
    /**
     The program that receives the command and its environment.
     */
    const start = pantsStartOf({
      environment: process.env,
      processIds: `${String(process.pid,)} ${String(process.ppid,)}`,
    },);
    replaceWithPants({
      program: start.program,
      words,
      environment: start.environment,
    },);
  }
  catch (error) {
    say(error instanceof PantsStartError
      ? error.message
      : `pants: could not start Pants: ${String(error,)}`,);
    process.exitCode = error instanceof PantsStartError ? error.status : COULD_NOT_START_STATUS;
  }
}
else {
  say(refusal,);
  process.exitCode = REFUSAL_EXIT_CODE;
}
