/**
 The failure report of the `mvm` command line: prints what went wrong, not where
 in the bundle it was thrown, and sets the failure exit status.

 @module
 */

import { inspect, } from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { REFUSAL_EXIT_STATUS, } from './branch-scan-exit-status.ts';
import { maskGcloudText, } from './backend/gcloud/masking.ts';
import { RUN_COMMIT_NO_MACHINE_EXIT_STATUS, } from './backend/run-commit/machine-gone.ts';
import { RunCommitNoMachineError, } from './backend/run-commit/no-machine-error.ts';

//region Constants

/**
 How many levels of nested causes a --verbose failure report shows.
 */
const CAUSE_CHAIN_DEPTH = 6;

//endregion Constants

//region Report

/**
 Prints one failure of the command line and sets the process exit status.

 @param args - parsed command arguments, naming the command that failed

 @param boundary - index of `--` in the raw words, so `--verbose` is read only before it

 @param error - the thrown value

 @param rawArgs - raw words after the script name

 @example
 ```ts
 reportCliFailure({ args, boundary, error, rawArgs });
 ```
 */
export function reportCliFailure({
  args,
  boundary,
  error,
  rawArgs,
}: {
  readonly args: { readonly cmd: string; };
  readonly boundary: number;
  readonly error: unknown;
  readonly rawArgs: readonly string[];
},): void {
  console.error(
    rawArgs
      .slice(
      0,
      boundary,
      )
      .includes('--verbose',)
      ? inspect(
        error,
        { depth: CAUSE_CHAIN_DEPTH, },
      )
      : caughtValueText(error,)
        .split('\n',)
        .map(function prefixed(line,) {
          return `mvm: ${args.cmd === 'update' ? maskGcloudText({ text: line, },) : line}`;
        },)
        .join('\n',),
  );
  process.exitCode = args.cmd === 'scan-a-branch'
    ? REFUSAL_EXIT_STATUS
    : (error instanceof RunCommitNoMachineError ? RUN_COMMIT_NO_MACHINE_EXIT_STATUS : 1);
}

//endregion Report
