/**
 Runs one route of the release smoke step without a shell, with a bound, and with nothing installed.

 The release build's job installs no dependency: it checks out, adds the Rust target and builds the crate, so a program
 that job's step runs may import `node:`'s modules and its own sibling sources and nothing else. The package's gate runner,
 `native-gate-run.ts`, has the shape this needs but imports `@monochromatic-dev/caught-value-core/ts`, which is a
 workspace package and not there in that job, so this is the same runner for a run with no `node_modules`
 (`package/monorepo-task/core-exec/src/repo-tools-setup.ts` is run by a workflow for the same reason).

 Each route is started from a complete argument array, so no word is ever read by a shell, and it is given a deadline,
 because nothing here waits forever.
 */
import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import type { GateCommandOutcome, } from './native-gate-run.ts';

/**
 Largest output one route may print before it is cut off: the bound the package's gate runner keeps, which is far past
 what a `--help` or a `--version` prints.
 */
const captureLimitBytes = 16_777_216;

/**
 Signal that stops a route which ran past its deadline.
 */
const stopSignal = 'SIGKILL';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, because the generic `promisify(execFile)`
 form trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end or for its deadline.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The text a caught value carries, read by name and never stringified.

 This repository's `caughtValueText` is the helper a program with dependencies uses for this, and it lives in a
 workspace package: the release job installs nothing, so this file reads the one field a failure's message is in
 (`AGENTS.md`, rule `PP6`: the text goes in the thrown error and a report quotes it).

 @param caught - what was caught

 @returns its message, or a sentence saying the failure carried none

 @example
 ```ts
 caughtText({ caught: new Error('a refusal') });
 ```
 */
export function caughtText({ caught, }: { readonly caught: unknown; },): string {
  if ((typeof caught) !== 'object') return 'the failure carries no message';
  if (caught === null) return 'the failure carries no message';
  /**
   The message the value carries, when it carries one.
   */
  const message = textFieldOf(fieldOf({
    caught,
    key: 'message',
  },),);
  return message === '' ? 'the failure carries no message' : message;
}

/**
 Reads one field of a caught value, which is an error object this cannot name.

 @param caught - what was caught, known to be an object

 @param key - the field's name

 @returns the field's value, as anything

 @example
 ```ts
 fieldOf({ caught, key: 'code' });
 ```
 */
function fieldOf({
  caught,
  key,
}: {
  readonly caught: object;
  readonly key: string;
},): unknown {
  return Reflect.get(
    caught,
    key,
  );
}

/**
 Reads a field that should hold text.

 @param value - the field's value

 @returns the text, or empty text when the field holds anything else

 @example
 ```ts
 textFieldOf('a');
 ```
 */
function textFieldOf(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 Reads the status a route exited with.

 @param value - the status the failure carries

 @returns the status, or minus one when the failure carries none

 @example
 ```ts
 statusFieldOf(undefined);
 ```
 */
function statusFieldOf(value: unknown,): number {
  return ((typeof value) === 'number') ? value : -1;
}

/**
 Reads what a failed route reported.

 @param caught - what the failed route threw

 @returns its status, its output, whether the deadline stopped it, and why it never ran when it did not

 @example
 ```ts
 failureOf(new Error('x'));
 ```
 */
function failureOf(caught: unknown,): GateCommandOutcome {
  if (((typeof caught) !== 'object') || (caught === null)) {
    return {
      status: -1,
      stdout: '',
      stderr: '',
      timedOut: false,
      problem: caughtText({ caught, },),
    };
  }
  /**
   The failure in the shape this reads.
   */
  const failure: object = caught;
  /**
   The status the route exited with.
   */
  const status = statusFieldOf(fieldOf({
    caught: failure,
    key: 'code',
  },),);
  /**
   Whether `execFile` stopped the route because its deadline passed.
   */
  const timedOut = fieldOf({
    caught: failure,
    key: 'killed',
  },) === true;
  return {
    status,
    stdout: textFieldOf(fieldOf({
      caught: failure,
      key: 'stdout',
    },),),
    stderr: textFieldOf(fieldOf({
      caught: failure,
      key: 'stderr',
    },),),
    timedOut,
    ...(timedOut || (status !== (-1))
      ? {}
      : { problem: caughtText({ caught, },) }),
  };
}

/**
 Runs one route of the smoke step and reports how it ended.

 @param program - the program, found by path, never through a shell

 @param args - its arguments, each kept whole

 @param deadlineMilliseconds - how long it may run before it is stopped

 @param environment - its environment, which defaults to this process's

 @returns its status, its output and whether the deadline stopped it

 @example
 ```ts
 await runReleaseSmokeCommand({ program, args, deadlineMilliseconds: 120_000 });
 ```
 */
export async function runReleaseSmokeCommand({
  program,
  args,
  deadlineMilliseconds,
  environment = process.env,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly deadlineMilliseconds: number;
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<GateCommandOutcome> {
  try {
    /**
     What the route printed, which its check reads as the answer or as the refusal.
     */
    const done = await execFileAsync(
      program,
      [...args,],
      {
        encoding: 'utf8',
        env: environment,
        maxBuffer: captureLimitBytes,
        timeout: deadlineMilliseconds,
        killSignal: stopSignal,
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
      timedOut: false,
    };
  }
  catch (caught) {
    // A status, a deadline and a refused start all arrive here, and the route's own output is what its check names.
    return failureOf(caught,);
  }
}

/**
 What one route answered, as a refusal quotes it: why it never ran, then what it printed on each stream.

 @param outcome - how the route ended

 @returns the answer's text, never empty

 @example
 ```ts
 answerTextOf({ outcome });
 ```
 */
export function answerTextOf({ outcome, }: { readonly outcome: GateCommandOutcome; },): string {
  /**
   The parts of the answer that say something: a refused start's reason, then what it printed on each stream.
   */
  const parts: readonly string[] = [
    outcome.problem ?? '',
    outcome.stdout
      .trim(),
    outcome.stderr
      .trim(),
  ].filter(function hasText(part,) {
    return part !== '';
  },);
  if (parts.length === 0) return 'it printed nothing';
  return parts.join(' | ',);
}
