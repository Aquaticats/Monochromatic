/**
 The ending of a guest step command, its output and its environment.
 */

import type { spawn, } from 'node:child_process';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type CommandDeadline,
  stopAtDeadline,
} from '@monochromatic-dev/test-container-core/ts/command-deadline.ts';
import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import {
  GuestDriverError,
  refusalOf,
} from './mvm-guest-error.ts';
import { holdTheLiveStep, } from './mvm-guest-live-steps.ts';
import type { TheEnvironmentAGuestDriversChildIsGiven, } from './the-home-a-check-gives-its-children-for-tests.ts';
import { lastLines, } from './native-release-host-control-requirements.ts';

/**
 The status a command that ended without exiting reports: minus one, the value the gate commands use for the same case.
 */
const NO_EXIT_STATUS = -1;

/**
 The value the deadline's release carries, which no exit status pair can be, so a stopped command is told from an ended
 one without reading which promise won.
 */
const STOPPED_BY_THE_DEADLINE: unique symbol = Symbol(
  'its bound elapsed before the command exited',
);

/**
 What a failed step's output is kept under, beside the log the step wrote.

 The step's own log holds one call's output and every call of a task opens it again, so it cannot be the place a reason
 outlives the call that met it. A failure's whole output is copied here, one file per log name, and a later call
 replaces it only by failing at the same step: a call that succeeds leaves it as it stands.
 */
const FAILED_STEP_LOG_SUFFIX = '.failed';

/**
 One command's own end: its exit status, or minus one when a signal ended it, and that signal's name.
 */
type StepCommandEnding = readonly [
  number,
  string,
];

/**
 How waiting for one step command ended, before the caller reads the status it exited with.
 */
type StepCommandEnd =
  | {
    readonly kind: 'exited';
    readonly status: number;
  }
    | { readonly kind: 'stopped'; }
    | {
      readonly kind: 'refused';
      readonly cause: unknown
    };

/**
 The command as a refusal names it: the program and every argument, spelled as a person would type them.

 @param program - the program the step starts

 @param argumentWords - its arguments, each kept whole

 @returns the program and its arguments, separated by spaces

 @example
 ```ts
 stepTextOf({ program: 'mvm', argumentWords: ['list'] }); // 'mvm list'
 ```
 */
export function stepTextOf({
  program,
  argumentWords,
}: {
  readonly program: string;
  readonly argumentWords: readonly string[];
},): string {
  return `${program} ${argumentWords.join(' ',)}`;
}

/**
 The deadline's own release, told apart from an exit status by being this module's one symbol.

 @param deadline - the stop this command's bound makes

 @returns the sentinel, once the grace after the stop has passed

 @example
 ```ts
 await releasedAsSentinel({ deadline });
 ```
 */
async function releasedAsSentinel({
  deadline,
}: {
  readonly deadline: CommandDeadline;
},): Promise<typeof STOPPED_BY_THE_DEADLINE> {
  await deadline.released();
  return STOPPED_BY_THE_DEADLINE;
}

/**
 The race between one command's own end and the release after its bound stopped it.

 The race is kept whole rather than raising straight out of it: a command that could not be started rejects its own
 promise, and the caller has to end the deadline's timer whichever way the race went, or a command named on a path that
 does not exist would leave this process alive until the bound passed.

 @param end - the command's own end, as its exit status and the signal that ended it

 @param deadline - the stop this command's bound makes

 @returns how the race ended, with a command that could not start reported as a refusal

 @example
 ```ts
 const outcome = await endedOrRefused({ end, deadline });
 ```
 */
async function endedOrRefused({
  end,
  deadline,
}: {
  readonly end: Promise<StepCommandEnding>;
  readonly deadline: CommandDeadline;
},): Promise<StepCommandEnd> {
  try {
    /**
     Whichever came first: the command's own end, or the release after its bound stopped it.
     */
    const winner = await Promise.race([
      end,
      releasedAsSentinel({ deadline, },),
    ],);
    if ((typeof winner) === 'symbol')
      return { kind: 'stopped', };
    return {
      kind: 'exited',
      status: winner[0],
    };
  }
  catch (caught) {
    return {
      kind: 'refused',
      cause: caught,
    };
  }
}

/**
 The status one started command exited with, once it ended inside its bound.

 A command its bound stopped refuses with the deadline's own sentence, and one that never started refuses with the
 reason the start gave.

 @param child - the started command, opened so its own bound can reach what it started

 @param step - the command as a refusal names it

 @param timeoutMilliseconds - how long the command may run before it and everything it started are stopped

 @returns the status the command exited with, or minus one when a signal ended it

 @throws GuestDriverError when the command never started, or when its bound stopped it

 @example
 ```ts
 const status = await awaitStepCommand({ child, step: 'mvm list', timeoutMilliseconds: 120_000 });
 ```
 */
export async function awaitStepCommand({
  child,
  step,
  timeoutMilliseconds,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly step: string;
  readonly timeoutMilliseconds: number;
},): Promise<number> {
  /**
   The command's own end: its exit status, or minus one when a signal ended it, and that signal's name.
   */
  const end = Promise.withResolvers<StepCommandEnding>();
  child.once(
    'close',
    function ended(
      status,
      signal,
    ) {
      end.resolve([
        status ?? NO_EXIT_STATUS,
        signal ?? '',
      ],);
    },
  );
  child.once(
    'error',
    function refused(cause: unknown) {
      end.reject(cause,);
    },
  );
  /**
   The stop this command's bound makes, which names the bound and the command it stopped.
   */
  const deadline = stopAtDeadline({
    child,
    deadlineMilliseconds: timeoutMilliseconds,
    refusal: `${step} was still running after ${String(timeoutMilliseconds,)} ms, the bound it is given, so it and everything it started were stopped.`,
  },);
  /**
   The command as a step this process has started, held so a signal that ends the driver stops it, and forgotten when this
   wait answers.
   */
  using _held = holdTheLiveStep({
    child,
    step,
  },);
  /**
   How the wait ended, with the deadline's timer ended before any of it is refused.
   */
  const outcome = await endedOrRefused({
    end: end.promise,
    deadline,
  },);
  deadline.end();
  if (outcome.kind === 'refused')
    throw refusalOf({ caught: outcome.cause, },);
  if (outcome.kind === 'stopped')
    throw new GuestDriverError(deadline.refusal,);
  return outcome.status;
}

/**
 The environment one child of a guest driver is handed, which a real run leaves as this process's own.

 @param given - what a guest driver gives each child it starts

 @returns the variables of the home a run named, or this process's own environment when it named none

 @example
 ```ts
 spawn('mvm', ['list',], { env: theEnvironmentOfOneChild(await environmentAGuestDriversChildIsGiven()) });
 ```
 */
export function theEnvironmentOfOneChild(given: TheEnvironmentAGuestDriversChildIsGiven,): Readonly<NodeJS.ProcessEnv> {
  return (given.kind === 'this-run-named-a-home') ? given.variables : process.env;
}

/**
 The environment option one command of a guest driver is handed, which a real run leaves as this process's own.

 @param given - what a guest driver gives each child it starts

 @returns the option naming that environment, or an option naming nothing when the run named no home

 @example
 ```ts
 await runGateCommand({ program: 'mvm', args: ['list',], deadlineMilliseconds: 60_000, ...theEnvironmentOptionOfOneChild(await environmentAGuestDriversChildIsGiven()) });
 ```
 */
export function theEnvironmentOptionOfOneChild(given: TheEnvironmentAGuestDriversChildIsGiven,): { readonly environment?: Readonly<NodeJS.ProcessEnv> } {
  return (given.kind === 'this-run-named-a-home') ? { environment: given.variables, } : {};
}

/**
 What a failed step's own log is kept as, and the last lines it wrote.
 */
type FailedStepRecord = {
  /**
   The path the failed call's whole output was kept under.
   */
  readonly kept: string;
  /**
   The last lines the failed command wrote, empty when it wrote none.
   */
  readonly tail: readonly string[];
};

/**
 Keep one failed step's whole output beside the log it wrote, and answer the last lines it holds.

 A person who has the refusal needs the reason in the refusal, and a person who reads the run's logs a day later needs
 it after the next call has opened the step's own log again. Both read the same copy: the copy is written once, here,
 and a call that succeeds never writes it.

 @param logDirectory - the directory the step's logs live in

 @param log - the log's name inside the log directory

 @returns the path the output was kept under, and the last lines the failed command wrote

 @example
 ```ts
 const record = await keepTheFailedStepsOutput({ logDirectory: '/logs', log: 'guest-push.log' });
 ```
 */
export async function keepTheFailedStepsOutput({
  logDirectory,
  log,
}: {
  readonly logDirectory: string;
  readonly log: string;
},): Promise<FailedStepRecord> {
  /**
   Everything the failed command wrote, which this call's log alone holds until the next call opens it again.
   */
  const written = await readFile(
    join(
      logDirectory,
      log,
    ),
    'utf8',
  );
  /**
   Where the failed call's output is kept, one file per log name.
   */
  const kept = join(
    logDirectory,
    `${log}${FAILED_STEP_LOG_SUFFIX}`,
  );
  await writeFile(
    kept,
    written,
    { mode: LOG_FILE_MODE, },
  );
  return {
    kept,
    tail: lastLines(written,),
  };
}

/**
 The refusal one failed step command is reported with: what ran, the status it ended with, and what it said.

 @param step - the command, as a person would type it

 @param status - the status it exited with, or minus one when a signal ended it

 @param log - the log's name inside the log directory, which the refusal names as replaced on every call

 @param failed - where the failed call's output was kept, and the last lines it wrote

 @returns the sentence a person reads

 @example
 ```ts
 failedStepRefusal({ step: 'mvm push', status: 1, log: 'guest-push.log', failed: { kept: '/logs/guest-push.log.failed', tail: ['answered 500'] } });
 ```
 */
export function failedStepRefusal({
  step,
  status,
  log,
  failed,
}: {
  readonly step: string;
  readonly status: number;
  readonly log: string;
  readonly failed: FailedStepRecord;
},): string {
  /**
   Where the failed call's output was kept, and the last lines it wrote, which are the reason a person reads.
   */
  const {
    kept,
    tail,
  } = failed;
  if (tail.length === 0)
    return `${step} exited ${String(status,)} and wrote nothing; what it wrote is kept in ${kept}`;
  return [
    `${step} exited ${String(status,)}, and the last lines it wrote are:`,
    ...tail,
    `its whole output is kept in ${kept}, which a later call cannot write over;`,
    `${log} holds this call's output alone, and the next call of this task opens it again`,
  ].join('\n',);
}
