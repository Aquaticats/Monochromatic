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
} from 'node:fs/promises';
import { join, } from 'node:path';

import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import { GuestDriverError, } from './mvm-guest-error.ts';
import { keepTheWatchWhileAStepStarts, } from './mvm-guest-live-steps.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';
import { environmentAGuestDriversChildIsGiven, } from './the-home-a-check-gives-its-children-for-tests.ts';

import {
  stepTextOf,
  awaitStepCommand,
  theEnvironmentOfOneChild,
  theEnvironmentOptionOfOneChild,
  keepTheFailedStepsOutput,
  failedStepRefusal,
} from './mvm-guest-step-command-the-step-ending.ts';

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
      // The pipe's writing end stays open in this driver, so a stand-in reading its end exits when this driver dies.
      stdio: [
        'pipe',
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
      // The pipe's writing end stays open in this driver, so a stand-in reading its end exits when this driver dies.
      stdio: [
        'pipe',
        'ignore',
        'ignore',
      ],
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
