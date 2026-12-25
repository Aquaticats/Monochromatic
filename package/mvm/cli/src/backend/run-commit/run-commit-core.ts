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
import { keepCleaningUpThroughSignals, } from './keep-cleaning-up-through-signals.ts';
import { acquireRunCommitLock, } from './run-commit-lock.ts';
import { chooseAttempt, } from './run-commit-choose-attempt.ts';
import {
  prepareRunCommitPlan,
  type RunCommitArguments,
} from './run-commit-plan.ts';
import { runCommitNoOfferMessage, } from './run-commit-refusal-message.ts';
import { bringBackRunCommitResults, } from './run-commit-results.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from './port.ts';
import type { RunCommitOutcome, } from './run-commit-outcome.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  RUN_COMMIT_METRICS_PATH,
  runCommitGuestScript,
} from '../run-report/guest-metrics.ts';
import { jobOfRun, type RunJob, } from '../run-report/job.ts';
import {
  buildRunReportFromUsage,
  emitRunReport,
} from '../run-report/run-report.ts';
import {
  parseGuestMetrics,
  runUsageFromGuestMetrics,
  type RunUsage,
} from '../run-report/run-usage.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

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
    notePassover: function notePassover(reason: string,): void {
      passovers.push(reason,);
    },
    plan: {
      machineName: plan.machineName,
      root: plan.root,
      templateName: plan.templateName,
    },
  },);
  if (attempts.length === 0) {
    throw new Error(
      runCommitNoOfferMessage({
        machineName: plan.machineName,
        passovers,
      },),
    );
  }
  /**
   Start of the host's machine-create measurement.
   */
  const createStartedAt = performance.now();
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
  /**
   Milliseconds the host spent making the machine.
   */
  const machineCreateMilliseconds = performance.now() - createStartedAt;
  /**
   Job identity the run's record belongs to, or undefined when it cannot be
   derived without failing the run.
   */
  let job: RunJob | undefined;
  try {
    job = await jobOfRun({
      commit: plan.source.commit,
      cwd: root,
      knownRemoteUrl: plan.source.remoteUrl,
      temporaryNames: [plan.machineName,],
      words: args.words,
    },);
  }
  catch (error: unknown) {
    tagged({
      tag: 'runCommitJob',
      l,
    },)
      .debug(`could not name the job of this run: ${caughtValueText(error,)}`,);
  }
  return await runOnChosenPort({
    chosen,
    ...(job === undefined ? {} : { job, }),
    machineCreateMilliseconds,
    machineName: plan.machineName,
    quietReport: args.quietReport === true,
    results: plan.results,
    rl,
    script: (args.quietReport === true)
      ? plan.script
      : runCommitGuestScript(plan.script,),
    templateName: plan.templateName,
  },);
}

//endregion Core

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
  job,
  machineCreateMilliseconds,
  machineName,
  quietReport,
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
  readonly job?: RunJob;
  readonly machineCreateMilliseconds: number;
  readonly machineName: string;
  readonly quietReport: boolean;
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
   Listening for the signals that end this run, kept until its machine is gone.
   */
  const watching = keepCleaningUpThroughSignals({
    onFirst: function stopAndCleanUp(signal,): void {
      rl.info(`received ${signal}, cleaning up...`,);
      interrupted.flag = true;
      abort.abort();
      void (async function cleanUpThenReraise(): Promise<void> {
        await teardownOnce();
        watching[Symbol.dispose]();
        process.kill(
          process.pid,
          signal,
        );
      })();
    },
    onLater: function sayStillCleaningUp(signal,): void {
      rl.info(
        `received ${signal} again: still removing what this run made, so it does not stop yet. ${
          port.mayStillStandSentence(machineName,)
        }`,
      );
    },
  },);
  /**
   Guard that destroys the ephemeral machine on scope exit, then stops listening.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      await teardownOnce();
      watching[Symbol.dispose]();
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
   Metrics text the guest wrapper left, when it could be pulled out.
   */
  let metricsText: string | undefined;
  if (!quietReport) {
    try {
      metricsText = (await port.pullFile({
        guestPath: RUN_COMMIT_METRICS_PATH,
        name: machineName,
      },)).toString('utf8',);
    }
    catch (error: unknown) {
      tagged({
        tag: 'runCommitMetricsPull',
        l,
      },)
        .debug(`could not pull the guest metrics of ${machineName}: ${caughtValueText(error,)}`,);
    }
  }
  /**
   Guest metrics the pulled text stated.
   */
  const reading = (metricsText === undefined)
    ? undefined
    : parseGuestMetrics(metricsText,);
  /**
   Measured usage of this run, absent when no readable metrics came back.
   */
  const usage: RunUsage | undefined = reading === undefined
    ? undefined
    : runUsageFromGuestMetrics({
      machineCreateSeconds: machineCreateMilliseconds / 1_000,
      reading,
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
        signal: abort.signal,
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
  if ((!quietReport) && (job !== undefined) && (usage !== undefined)) {
    await emitRunReport(
      buildRunReportFromUsage({
        created: chosen.created,
        job,
        provider: chosen.attempt
          .provider,
        status: exitCode,
        usage,
      },),
      { quiet: quietReport, },
    );
  }
  return {
    exitCode,
    machineGone: teardown.failure === undefined,
    provider: chosen.attempt
      .provider,
  };
}

//endregion Teardown and results
