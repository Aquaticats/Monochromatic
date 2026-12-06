/**
 One command a guest driver's step runs, under its own bound, with the command's whole output kept in one named log.

 Every step of every guest driver is this shape: a program started from a complete argument array, its standard output
 and error written to a file in the log directory, and a bound after which the program and everything it started are
 stopped. The programs are `mvm`, the guest recipe's own driver and `tar`; none of them is read by a shell, so an argument
 is passed whole however it is spelled.

 A driver's child is given the home a check handed the driver, when a run named one
 (`bin/the-home-a-check-gives-its-children-for-tests.ts`), so a `mvm` started here keeps its machines under that home
 rather than the account's; a run that named none gives its children this process's own environment, as every driver did
 before.

 A driver names its logs and its bounds. A command whose status is the step's own answer is started through
 {@link runStepCommand}, and one whose failure is a refusal with nothing to judge is started through
 {@link runRequiredStepCommand}. A command that prints nothing a run reads is started through
 {@link runQuietStepCommand}, one whose output belongs on the driver's own terminal through
 {@link runVisibleStepCommand}, and one whose status is a question the driver asks rather than a refusal it reports
 through {@link statusOf}. A command whose whole answer a driver judges is started through
 {@link answerOfHostCommand}, which hands back both streams and the status; {@link captureHostCommand} is the older
 answer-only shape, and it reads a command that failed as one that printed nothing.

 The command runs in a process group of its own, and its bound stops that group and everything it started, which is the
 answer of the three sets of guest helpers that survived: `mvm` starts a guest's command on the far side of a connection,
 so a bound that reached only the client would leave the guest working with nobody reading it. A group of its own is also
 what a person's interrupt key does not reach, so a step this process is still waiting for is recorded in
 `mvm-guest-live-steps.ts`, and a signal that ends the driver stops it and says so.
 */
import { spawn, } from 'node:child_process';
import {
  open,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  type CommandDeadline,
  stopAtDeadline,
} from './command-deadline.ts';
import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import {
  GuestDriverError,
  refusalOf,
} from './mvm-guest-error.ts';
import {
  holdTheLiveStep,
  keepTheWatchWhileAStepStarts,
} from './mvm-guest-live-steps.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';
import {
  environmentAGuestDriversChildIsGiven,
  type TheEnvironmentAGuestDriversChildIsGiven,
} from './the-home-a-check-gives-its-children-for-tests.ts';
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
function stepTextOf({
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
async function awaitStepCommand({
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
function theEnvironmentOfOneChild(given: TheEnvironmentAGuestDriversChildIsGiven,): Readonly<NodeJS.ProcessEnv> {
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
function theEnvironmentOptionOfOneChild(given: TheEnvironmentAGuestDriversChildIsGiven,): { readonly environment?: Readonly<NodeJS.ProcessEnv> } {
  return (given.kind === 'this-run-named-a-home') ? { environment: given.variables, } : {};
}

/**
 Run one step command with its whole output kept in one named log, and answer the status it exited with.

 Both streams go to the one file, which is truncated first: a step's standard error has always been kept beside its
 standard output in that step's own log, so a failure is read from the same place as a success.

 The file is this call's alone: every call opens it again at its start, and a task's log folder is the same folder
 every later call of that task writes to. A call that has to keep what a failed command said therefore copies it out
 of here; {@link runRequiredStepCommand} does, and nothing else reads this file after its own call.

 @param logDirectory - the directory the step's logs live in

 @param program - the program to run, found on `PATH`

 @param argumentWords - its arguments, each passed whole

 @param log - the log's name inside the log directory

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns the status the command exited with, or minus one when a signal ended it

 @throws GuestDriverError when it never started, or when its bound stopped it

 @example
 ```ts
 const status = await runStepCommand({
   logDirectory: '/logs',
   program: 'mvm',
   argumentWords: ['list'],
   log: 'mvm-list.log',
   timeoutMilliseconds: 120_000,
 });
 ```
 */
export async function runStepCommand({
  logDirectory,
  program,
  argumentWords,
  log,
  timeoutMilliseconds,
}: {
  readonly logDirectory: string;
  readonly program: string;
  readonly argumentWords: readonly string[];
  readonly log: string;
  readonly timeoutMilliseconds: number;
},): Promise<number> {
  /**
   The one log this step's streams are written to, closed however the wait ends.
   */
  await using output = await open(
    join(
      logDirectory,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   The watch a signal that ends the driver is answered by, kept from before the command is started: the kernel lists the
   command before `spawn` answers, so a watch installed afterwards would miss a signal that arrived in that stretch.
   */
  using _watching = keepTheWatchWhileAStepStarts();
  /**
   The started command, leading a process group of its own so its bound reaches everything it starts.
   */
  const child = spawn(
    program,
    [...argumentWords,],
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
      detached: true,
      // The home a run named, when it named one: a driver's children are handed it here rather than inheriting whatever
      // home the driver was started with.
      env: theEnvironmentOfOneChild(await environmentAGuestDriversChildIsGiven()),
    },
  );
  return await awaitStepCommand({
    child,
    step: stepTextOf({
      program,
      argumentWords,
    },),
    timeoutMilliseconds,
  },);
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
async function keepTheFailedStepsOutput({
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
function failedStepRefusal({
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

/**
 Run one step command that has to succeed, and refuse with the command, its status and what it said when it did not.

 The refusal repeats the last lines the failed command wrote, because that is what a person needs and the step's own log
 is written over by the next call of the same task; the failed call's whole output is kept beside that log as well, for
 a person who reads the run's logs afterwards.

 @param logDirectory - the directory the step's logs live in

 @param program - the program to run, found on `PATH`

 @param argumentWords - its arguments, each passed whole

 @param log - the log's name inside the log directory

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @throws GuestDriverError when it never started, when its bound stopped it, or when it exited nonzero

 @example
 ```ts
 await runRequiredStepCommand({
   logDirectory: '/logs',
   program: 'mvm',
   argumentWords: ['push', 'guest-a', '/logs/subject.tar.gz', '/root/subject.tar.gz'],
   log: 'guest-push.log',
   timeoutMilliseconds: 120_000,
 });
 ```
 */
export async function runRequiredStepCommand({
  logDirectory,
  program,
  argumentWords,
  log,
  timeoutMilliseconds,
}: {
  readonly logDirectory: string;
  readonly program: string;
  readonly argumentWords: readonly string[];
  readonly log: string;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /**
   The status the command exited with.
   */
  const status = await runStepCommand({
    logDirectory,
    program,
    argumentWords,
    log,
    timeoutMilliseconds,
  },);
  if (status !== 0) {
    throw new GuestDriverError(failedStepRefusal({
      step: stepTextOf({
        program,
        argumentWords,
      },),
      status,
      log,
      failed: await keepTheFailedStepsOutput({
        logDirectory,
        log,
      },),
    },),);
  }
}

/**
 Run one step command that prints nothing a run reads, and answer the status it exited with.

 A detached guest script is started this way: the launcher's own text ends with `exit 0`, and everything the script it
 starts prints goes to the guest's shared folder rather than to this command, so the command's output is discarded
 instead of kept in a log nothing would read.

 @param program - the program to run, found on `PATH`

 @param argumentWords - its arguments, each passed whole

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns the status the command exited with, or minus one when a signal ended it

 @throws GuestDriverError when it never started, or when its bound stopped it

 @example
 ```ts
 const status = await runQuietStepCommand({
   program: 'mvm',
   argumentWords: ['exec', 'guest-a', '--', 'sh', '/mnt/shared/build.log.launch.sh'],
   timeoutMilliseconds: 120_000,
 });
 ```
 */
export async function runQuietStepCommand({
  program,
  argumentWords,
  timeoutMilliseconds,
}: {
  readonly program: string;
  readonly argumentWords: readonly string[];
  readonly timeoutMilliseconds: number;
},): Promise<number> {
  /**
   The watch a signal that ends the driver is answered by, kept from before the command is started, which the kernel lists
   before `spawn` answers.
   */
  using _watching = keepTheWatchWhileAStepStarts();
  /**
   The started command, leading a process group of its own so its bound reaches everything it starts.
   */
  const child = spawn(
    program,
    [...argumentWords,],
    {
      stdio: 'ignore',
      detached: true,
      // The home a run named, when it named one.
      env: theEnvironmentOfOneChild(await environmentAGuestDriversChildIsGiven()),
    },
  );
  return await awaitStepCommand({
    child,
    step: stepTextOf({
      program,
      argumentWords,
    },),
    timeoutMilliseconds,
  },);
}

/**
 Run one step command whose output belongs on the driver's own terminal, and answer the status it exited with.

 The guest recipe's steps print as they work and take minutes each, so their output is the run's own rather than a file
 the driver would then have to read back.

 @param program - the program to run, found on `PATH`

 @param argumentWords - its arguments, each passed whole

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns the status the command exited with, or minus one when a signal ended it

 @throws GuestDriverError when it never started, or when its bound stopped it

 @example
 ```ts
 const status = await runVisibleStepCommand({
   program: 'node',
   argumentWords: ['run-fixture.ts', 'create'],
   timeoutMilliseconds: 7_200_000,
 });
 ```
 */
export async function runVisibleStepCommand({
  program,
  argumentWords,
  timeoutMilliseconds,
}: {
  readonly program: string;
  readonly argumentWords: readonly string[];
  readonly timeoutMilliseconds: number;
},): Promise<number> {
  /**
   The watch a signal that ends the driver is answered by, kept from before the command is started, which the kernel lists
   before `spawn` answers.
   */
  using _watching = keepTheWatchWhileAStepStarts();
  /**
   The started command, leading a process group of its own so its bound reaches everything it starts.
   */
  const child = spawn(
    program,
    [...argumentWords,],
    {
      stdio: 'inherit',
      detached: true,
      // The home a run named, when it named one.
      env: theEnvironmentOfOneChild(await environmentAGuestDriversChildIsGiven()),
    },
  );
  return await awaitStepCommand({
    child,
    step: stepTextOf({
      program,
      argumentWords,
    },),
    timeoutMilliseconds,
  },);
}

/**
 Read one log back, by its own path.

 A step keeps one log per command in the run's log folder, and a driver reads the log it judges by the name it gave it;
 the path is the driver's own `join` because a run also reads a log a pull or a copy put there.

 @param path - the log's path on this host

 @returns the log's whole text

 @example
 ```ts
 const printed = await readLog({ path: '/logs/lock-arm.log' });
 ```
 */
export async function readLog({ path, }: { readonly path: string; },): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 The status one command exited with, for a driver asking a question rather than reporting a refusal.

 A command whose failure is the answer, such as a guest that has not come back from a reboot yet, is asked for its
 status rather than refused: the caller is waiting for a yes, and every other answer is a no.

 @param command - the program to run, found on `PATH`

 @param args - its arguments, each passed whole

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns the status it exited with, or minus one when a signal ended it or it never ran

 @example
 ```ts
 await statusOf({ command: 'mvm', args: ['exec', 'guest-one', '--', 'true'], timeoutMilliseconds: 10_000 });
 ```
 */
export async function statusOf({
  command,
  args,
  timeoutMilliseconds,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly timeoutMilliseconds: number;
},): Promise<number> {
  /**
   How the command ended, which a command that never ran answers with minus one.
   */
  /**
   How the command ended, which a command that never ran answers with minus one.
   */
  const outcome = await runGateCommand({
    program: command,
    args,
    deadlineMilliseconds: timeoutMilliseconds,
    ...theEnvironmentOptionOfOneChild(await environmentAGuestDriversChildIsGiven()),
  },);
  return outcome.status;
}

/**
 Everything one command on this host printed, both streams, and how it ended.

 A caller that has to tell an answer from a failure cannot read the standard output alone: a command that never ran and
 one that ran and printed nothing both answer empty text. `mvm list` is such a question, and the record of issue 6829
 is what the answer-only shape cost there, where a listing the provider answered 500 read as a listing that names no
 machine.

 @param command - the program to run, found on `PATH`

 @param args - its arguments, each passed whole

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns its status, both streams, whether its bound stopped it, and why it never ran when it did not

 @example
 ```ts
 const answer = await answerOfHostCommand({ command: 'mvm', args: ['list'], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
 if (answer.status !== 0) throw new GuestDriverError(`mvm list said: ${answer.stderr}`);
 ```
 */
export async function answerOfHostCommand({
  command,
  args,
  timeoutMilliseconds,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly timeoutMilliseconds: number;
},): Promise<GateCommandOutcome> {
  return await runGateCommand({
    program: command,
    args,
    deadlineMilliseconds: timeoutMilliseconds,
    ...theEnvironmentOptionOfOneChild(await environmentAGuestDriversChildIsGiven()),
  },);
}

/**
 Everything one command on this host wrote to its standard output, and no log of it.

 The doctor driver asks `mvm list` which guest names are held before it creates one. That question is answered by
 whatever the listing printed, and by nothing else: a listing that could not run answers empty text, as the capture the
 drivers used to make did, because it never read the status either. A caller that has to tell the two apart takes
 {@link answerOfHostCommand} instead, which is what the rented-machine driver does.

 @param command - the program to run, found on `PATH`

 @param args - its arguments, each passed whole

 @param timeoutMilliseconds - how long it may run before it and everything it started are stopped

 @returns everything the command wrote to its standard output, empty when it could not run

 @example
 ```ts
 const listed = await captureHostCommand({ command: 'mvm', args: ['list'], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
 ```
 */
export async function captureHostCommand({
  command,
  args,
  timeoutMilliseconds,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly timeoutMilliseconds: number;
},): Promise<string> {
  /**
   How the command ended, whose standard output is the answer.
   */
  const outcome = await answerOfHostCommand({
    command,
    args,
    timeoutMilliseconds,
  },);
  return outcome.stdout;
}
