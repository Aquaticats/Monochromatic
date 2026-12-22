/**
 The provider-neutral `run-commit` core: one local preflight, the worktree
 template lock, the provider attempt order, the shared teardown object and
 signal handling, result pull, and the exit status rules.

 A provider port supplies the template store, machine create, command stream,
 file pull and destroy, so every backend that implements the port runs the same
 checks and cleanup.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import { acquireRunCommitLock, } from './run-commit-lock.ts';
import {
  prepareRunCommitPlan,
  type RunCommitArguments,
} from './run-commit-plan.ts';
import {
  runCommitExhaustedMessage,
  runCommitNoOfferMessage,
} from './run-commit-refusal-message.ts';
import { bringBackRunCommitResults, } from './run-commit-results.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from './port.ts';
import type { CreatedMachine, } from '../types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 What one `run-commit` call answers.
 */
export type RunCommitOutcome = {
  /**
   Exit status of the guest command, or 1 when a named file did not come back,
   or the port's failure status written by the caller.
   */
  readonly exitCode: number;
  /**
   Whether the ephemeral machine is confirmed gone.
   */
  readonly machineGone: boolean;
  /**
   Provider that took the machine, when the port named one.
   */
  readonly provider: string;
  /**
   What the port said it made, when it said.
   */
  readonly created?: CreatedMachine;
};

/**
 Inputs that produce the ordered provider attempts for one preflight.
 */
export type RunCommitAttemptsInput = {
  /**
   Records one offer that cannot run the job, with why it was passed over.
   */
  readonly notePassover: (reason: string,) => void;
  readonly plan: {
    readonly machineName: string;
    readonly templateName: string;
    readonly root: string;
  };
  readonly args: RunCommitArguments;
};

//endregion Shapes

//region Core

/**
 Runs one command line on a fresh machine through the first provider attempt
 that takes it, sharing one preflight, lock, teardown and exit status rules.

 @param args - parsed run-commit arguments

 @param root - worktree folder the run starts in

 @param validateName - validates the derived names across every provider the run may reach

 @param attemptsFor - builds the provider attempts in the order they are tried

 @param logName - function name the logger tags this run with

 @returns the command's exit status, whether the machine is gone, and the provider that ran it

 @throws Error when the preflight refuses, no provider attempt exists, every attempt refuses, or a create, command or destroy fails as the existing rules state

 @example
 ```ts
 const outcome = await runCommitWithPorts({ args: { words: ['uname'] }, attemptsFor, root: process.cwd(), validateName: validateBeamName });
 ```
 */
export async function runCommitWithPorts({
  args,
  attemptsFor,
  logName = 'runCommit',
  root = process.cwd(),
  validateName,
}: {
  readonly args: RunCommitArguments;
  readonly attemptsFor: (
    input: RunCommitAttemptsInput,
  ) => readonly RunCommitAttempt[] | Promise<readonly RunCommitAttempt[]>;
  readonly logName?: string;
  readonly root?: string;
  readonly validateName: (name: string,) => void;
},): Promise<RunCommitOutcome> {
  // The command's own standard output belongs to the command; mvm's progress goes to standard error.
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   Logger scoped to this run.
   */
  const rl = tagged({
    tag: logName,
    l,
  },);
  /**
   Local preflight, names, result targets and guest script.
   */
  const plan = await prepareRunCommitPlan({
    args,
    root,
    validateName,
  },);
  /**
   Lock held for this worktree's template, so two callers do not update one template at once.
   */
  await using _machineLock = await acquireRunCommitLock({
    name: plan.templateName,
  },);
  /**
   Offers passed over before any create, with why each could not run the job.
   */
  const passovers: string[] = [];
  /**
   Provider attempts in the order they are tried.
   */
  const attempts = await attemptsFor({
    args,
    notePassover: (reason: string,) => { passovers.push(reason,); },
    plan: {
      machineName: plan.machineName,
      root: plan.root,
      templateName: plan.templateName,
    },
  },);
  if (attempts.length === 0)
    throw new Error(runCommitNoOfferMessage({ machineName: plan.machineName, passovers, },),);
  /**
   The provider attempt that took the machine, with what the core learned.
   */
  const chosen = await chooseAttempt({
    attempts,
    machineName: plan.machineName,
    passovers,
    rl,
    templateName: plan.templateName,
  },);
  /**
   Folder of the worktree the run started in, kept for the answer's records.
   */
  const fullName = chosen.attempt
    .port
    .fullNameOf(plan.machineName,);
  if (chosen.attempt
    .answerLine
    !== undefined)
    rl.info(chosen.attempt
      .answerLine,);
  rl.info(`mvm: ran ${fullName} on the ${chosen.attempt
    .provider} provider`,);
  return await runOnChosenPort({
    chosen,
    machineName: plan.machineName,
    results: plan.results,
    rl,
    script: plan.script,
    templateName: plan.templateName,
  },);
}

//endregion Core

//region Choosing a provider

/**
 Tries provider attempts in order, logging the template choice, and returns the
 first that creates its machine.

 @param attempts - ordered provider attempts

 @param machineName - ephemeral machine name without mvm's prefix

 @param passovers - offers passed over before any create, with why each could not run

 @param rl - logger

 @param templateName - worktree template name

 @returns the attempt that created the machine and whether its template existed

 @throws Error when every attempt refuses, or the first non-recoverable refusal ends the chain
 */
async function chooseAttempt({
  attempts,
  machineName,
  passovers,
  rl,
  templateName,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly machineName: string;
  readonly passovers: readonly string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly templateName: string;
},): Promise<{
  readonly attempt: RunCommitAttempt;
  readonly templatePresent: boolean;
  readonly created: CreatedMachine;
}> {
  /**
   Refusals collected so far, naming each provider tried.
   */
  const refusals: string[] = [];
  for (const attempt of attempts) {
    /**
     Whether this provider already holds the worktree template.
     */
    // oxlint-disable-next-line no-await-in-loop -- attempts are tried one provider at a time, stopping at the first that answers
    const templatePresent = (await attempt.port
      .listTemplates()).includes(templateName,);
    /**
     Full provider machine name.
     */
    const fullName = attempt.port
      .fullNameOf(machineName,);
    rl.info(
      (templatePresent)
        ? `making ${fullName} from the prepared template ${templateName}`
        : `making ${fullName} without a prepared template`,
    );
    try {
      /**
       What the provider create answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one create attempt at a time
      const created = await attempt.port
        .createMachine({
          ...attempt.create,
          name: machineName,
          templateName,
          templatePresent,
        },);
      return {
        attempt,
        created,
        templatePresent,
      };
    }
    catch (error: unknown) {
      /**
       What this refusal said, in words a person reads.
       */
      const reason = caughtValueText(error,);
      /**
       Whether another priced attempt follows this one.
       */
      const hasNext = attempts.indexOf(attempt,) < (attempts.length - 1);
      if (hasNext
        && attempt.port
          .isRecoverableCreateFailure(error,)) {
        refusals.push(`${attempt.provider}: ${reason}`,);
        rl.info(
          `the ${attempt.provider} create did not take ${fullName}: ${reason}; trying the next offer`,
        );
        continue;
      }
      if ((refusals.length === 0) && (passovers.length === 0))
        throw error;
      throw new Error(
        runCommitExhaustedMessage({
          fullName,
          passovers,
          refusals: [...refusals, `${attempt.provider}: ${reason}`,],
        },),
        { cause: error, },
      );
    }
  }
  throw new Error('mvm run-commit: every provider attempt refused',);
}

//endregion Choosing a provider

//region Teardown and results

/**
 Runs the guest command on the chosen provider, updates the template, pulls
 named results, destroys the machine on success, failure or signal, and answers
 the run's exit status.

 @param chosen - chosen provider attempt and template state

 @param machineName - ephemeral machine name without mvm's prefix

 @param results - named result targets

 @param rl - logger

 @param script - guest script

 @param templateName - worktree template name

 @returns exit code, machine-gone flag and provider

 @throws Error when the command cannot start, or a signal re-raises after cleanup
 */
async function runOnChosenPort({
  chosen,
  machineName,
  results,
  rl,
  script,
  templateName,
}: {
  readonly chosen: {
    readonly attempt: RunCommitAttempt;
    readonly created: CreatedMachine;
    readonly templatePresent: boolean;
  };
  readonly machineName: string;
  readonly results: readonly {
    readonly guestPath: string;
    readonly hostPath: string;
  }[];
  readonly rl: {
    readonly info: (message: string,) => void;
    readonly error: (message: string,) => void
  };
  readonly script: string;
  readonly templateName: string;
},): Promise<RunCommitOutcome> {
  /**
   Chosen provider port.
   */
  const port: RunCommitPort = chosen.attempt
    .port;
  /**
   Full name the chosen provider knows the machine by.
   */
  const fullName = port.fullNameOf(machineName,);
  /**
   Abort signal that stops the streaming command when the run is interrupted.
   */
  const abort = new AbortController();
  /**
   The one teardown of this run, shared by the guard, the signal handler and
   the run's own answer.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
  /**
   Whether the template was saved from this run, so a first run's disk is kept only once claimed.
   */
  const templateState = { saved: false, };
  /**
   Whether a signal interrupted this run, which skips the template update.
   */
  const interrupted = { flag: false, };
  /**
   Destroys the ephemeral machine, reporting a failure that leaves it standing.
   */
  async function cleanup(): Promise<void> {
    rl.info(`destroying ${fullName}`,);
    try {
      await port.destroyMachine({
        name: machineName,
        templatePresent: chosen.templatePresent,
        templateSaved: templateState.saved,
      },);
    }
    catch (error: unknown) {
      rl.info(`cleanup failed for ${machineName}: ${caughtValueText(error,)}`,);
      process.stderr
        .write(`${port.mayStillStandSentence(machineName,)}\n`,);
      teardown.failure = error;
    }
  }
  /**
   Starts this run's one teardown, or answers the one already running.
   */
  function teardownOnce(): Promise<void> {
    teardown.started ??= cleanup();
    return teardown.started;
  }
  /**
   Removes the listeners this run registered for both interruption signals.
   */
  function detachSignals(): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  /**
   Handler that stops the command, destroys the machine and re-raises the signal.

   @param signal - signal that ended the run
   */
  function onSignal(signal: NodeJS.Signals,): void {
    rl.info(`received ${signal}, cleaning up...`,);
    interrupted.flag = true;
    detachSignals();
    abort.abort();
    void (async function cleanUpThenReraise(): Promise<void> {
      await teardownOnce();
      process.kill(
        process.pid,
        signal,
      );
    })();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Guard that detaches signal handlers and destroys the ephemeral machine on scope exit.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      detachSignals();
      await teardownOnce();
    },
  };
  /**
   The command's own exit code.
   */
  const commandExitCode = await port.streamCommand({
    name: machineName,
    signal: abort.signal,
    words: [
      'sh',
      '-c',
      script,
    ],
  },);
  /**
   Result files that could not be copied out of the machine.
   */
  const failures = await bringBackRunCommitResults({
    machineName,
    pullFile: port.pullFile,
    targets: results,
  },);
  for (const failure of failures) {
    rl.error(`could not bring back ${failure.guestPath}: ${failure.reason}`,);
  }
  /**
   Saves this run's prepared root as the worktree's template, replacing the one
   it booted from; a failure leaves the command's own status and output alone.
   A run whose guest ended before its command started keeps no template.
   */
  if ((!interrupted.flag)
    && (commandExitCode !== RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS)) {
    try {
      /**
       Whether this provider removes the old template before saving the new one.
       */
      const removesOldFirst = (port.templateIsTheMachineDisk !== true)
        && (port.templateIsReplacedAtomically !== true)
        && chosen.templatePresent;
      if (removesOldFirst)
        await port.removeTemplate({ templateName, },);
      await port.createTemplate({
        machineName,
        templateName,
        templatePresent: chosen.templatePresent,
      },);
      templateState.saved = true;
    }
    catch (error: unknown) {
      rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
    }
  }
  /**
   The command's status, or 1 when it succeeded but a named file did not come back.
   */
  const exitCode = ((failures.length > 0) && (commandExitCode === 0))
    ? 1
    : commandExitCode;
  await teardownOnce();
  return {
    exitCode,
    machineGone: teardown.failure === undefined,
    provider: chosen.attempt
      .provider,
  };
}

//endregion Teardown and results
