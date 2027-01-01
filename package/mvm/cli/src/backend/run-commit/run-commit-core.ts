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

import { isRecordProviderName, } from '../provider-records.ts';
import { ownedRunRecordPort, } from '../run-owned-machines.ts';
import { runCommitCommandWasLost, } from './command-was-lost.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from './machine-gone.ts';
import { keepCleaningUpThroughSignals, } from './keep-cleaning-up-through-signals.ts';
import {
  runChosenPortCommand,
  saveRunCommitTemplateAfterCommand,
} from './run-commit-guest-phases.ts';
import { startRunCommitLocks, } from './run-commit-locks.ts';
import { chooseAttempt, } from './run-commit-choose-attempt.ts';
import {
  commandScriptForPortOf,
  prepareRunCommitPlan,
  scriptForPortOf,
  setupScriptForPortOf,
} from './run-commit-plan.ts';
import { runCommitNoOfferMessage, } from './run-commit-refusal-message.ts';
import {
  exitStatusWithWhatCameBack,
  readWhatTheCommandLeft,
} from './read-what-the-command-left.ts';
import type { RunCommitPort, } from './port.ts';
import type { RunCommitOutcome, } from './run-commit-outcome.ts';
import {
  runCommitGuestScript,
} from '../run-report/guest-metrics.ts';
import { reportRunCommit, } from './run-commit-report.ts';
import { appendSpotMachineEnd, } from '../run-report/spot-machine-log.ts';
import type { RunOnChosenPortArguments, } from './run-commit-on-chosen-port-arguments.ts';
import { runCommitJobAndArgs, } from './run-commit-recorded-size.ts';
import type { WhatARunCommitCallIsGiven, } from './what-a-run-commit-call-is-given.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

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
  architecture,
  args,
  attemptsFor,
  guestOs,
  logName = 'runCommit',
  records,
  recordedSize,
  root = process.cwd(),
  validateName,
}: WhatARunCommitCallIsGiven,): Promise<RunCommitOutcome> {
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
  if ((typeof validateName) !== 'function') throw new TypeError('run-commit needs a name validator',);
  /**
   Local preflight, names, result targets and guest script.
   */
  const plan = await prepareRunCommitPlan({
    ...(architecture === undefined ? {} : { architecture, }),
    args,
    ...(guestOs === undefined ? {} : { guestOs, }),
    root,
  },);
  /**
   Lock holder moved to the chosen place's template name and released when this run ends.
   */
  await using lockHolder = await startRunCommitLocks(plan,);
  /**
   Job identity the run's record belongs to and arguments every attempt reads:
   the recorded choice's numbers when the caller named neither and this provider
   rents a virtual machine, else the caller's own.
   */
  const {
    args: effectiveArgs,
    job,
  } = await runCommitJobAndArgs({
    args,
    commit: plan.source
      .commit,
    cwd: root,
    knownRemoteUrl: plan.source
      .remoteUrl,
    ...((recordedSize === undefined) ? {} : { recordedSize, }),
    temporaryNames: [plan.machineName,],
    words: args.words,
  },);
  /**
   Offers passed over before any create, with why each could not run the job.
   */
  const passovers: string[] = [];
  /**
   Provider attempts in the order they are tried.
   */
  const attempts = await attemptsFor({
    args: effectiveArgs,
    lockHolder,
    notePassover: function notePassover(reason: string,): void {
      passovers.push(reason,);
    },
    plan: {
      digest: plan.digest,
      ...((plan.explicitTemplateName === undefined) ? {} : { explicitTemplateName: plan.explicitTemplateName, }),
      ...((plan.legacyTemplateName === undefined) ? {} : { legacyTemplateName: plan.legacyTemplateName, }),
      machineName: plan.machineName,
      root: plan.root,
      words: plan.words,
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
   Attempts whose ports record the machine a run makes for itself before making
   it, unless the port already writes that record.
   */
  const recordedAttempts = attempts.map(function withRunOwnedRecord(attempt,) {
    /**
     Port of one attempt, which may already write its own run-owned record.
     */
    const { port, } = attempt;
    if ((port.recordsOwnMachine === true) || (port.removesLeftMachinesItself === true)
      || (!isRecordProviderName(attempt.provider,))) {
      return attempt;
    }
    return {
      ...attempt,
      port: ownedRunRecordPort({
        port: attempt.port,
        provider: attempt.provider,
        ...((records === undefined) ? {} : { records, }),
      },),
    };
  },);
  /**
   The provider attempt that took the machine, with what the core learned.
   */
  const chosen = await chooseAttempt({
    attempts: recordedAttempts,
    digest: plan.digest,
    ...((plan.explicitTemplateName === undefined) ? {} : { explicitTemplateName: plan.explicitTemplateName, }),
    ...((plan.legacyTemplateName === undefined) ? {} : { legacyTemplateName: plan.legacyTemplateName, }),
    lockHolder,
    passovers,
    rl,
    words: plan.words,
  },);
  /**
   Chosen provider port.
   */
  const { port, } = chosen.attempt;
  /**
   Full name the chosen provider knows the machine by.
   */
  const fullName = port.fullNameOf(chosen.machineName,);
  /**
   Line naming the offer the answer prints, and provider that ran the machine.
   */
  const {
    answerLine,
    provider,
  } = chosen.attempt;
  if (answerLine !== undefined) rl.info(answerLine,);
  rl.info(`mvm: ran ${fullName} on the ${provider} provider`,);
  /**
   Scripts this port builds itself, when it does not use the shared POSIX ones.
   */
  const ownScripts = port.guestScriptsOf?.({
    source: plan.source,
    words: plan.commandWords,
  },);
  /**
   Command phase script of this run.
   */
  const commandScript = ownScripts?.commandScript ?? commandScriptForPortOf({
    plan,
    port,
    templatePresent: chosen.templatePresent,
  },);
  /**
   Setup phase script of this run.
   */
  const setupScript = ownScripts?.setupScript ?? setupScriptForPortOf({
    plan,
    port,
    templatePresent: chosen.templatePresent,
  },);
  /**
   One-script guest script of this run.
   */
  const oneShotScript = ownScripts?.script ?? scriptForPortOf({
    plan,
    port,
  },);
  return await runOnChosenPort({
    chosen,
    ...(job === undefined ? {} : { job, }),
    commandScript,
    machineCreateMilliseconds: performance.now() - createStartedAt,
    machineName: chosen.machineName,
    quietReport: args.quietReport === true,
    results: plan.results,
    rl,
    script: ((args.quietReport === true) || (ownScripts !== undefined))
      ? oneShotScript
      : runCommitGuestScript({ script: oneShotScript, },),
    setupScript,
    templateName: chosen.templateName,
    worktree: plan.words,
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
  commandScript,
  job,
  machineCreateMilliseconds,
  machineName,
  quietReport,
  results,
  rl,
  script,
  setupScript,
  templateName,
  worktree,
}: RunOnChosenPortArguments,): Promise<RunCommitOutcome> {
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
   Moment the machine was ready for this run.
   */
  const readyAt = new Date()
    .toISOString();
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
   What the run knows about its command's end, filled when the command returns.
   */
  const commandEnd: {
    exitCode?: number;
    goneReason?: RunCommitMachineGoneReason;
  } = {};
  /**
   Destroys the ephemeral machine, reporting a failure that leaves it standing,
   and writes the spot-machine log line once it is confirmed gone.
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
      return;
    }
    if (chosen.created.spot === true) {
      /**
       Moment the machine was confirmed ended.
       */
      const endedAt = new Date()
        .toISOString();
      /**
       Whether the provider took the machine away before the run's end.
       */
      const takenAway = commandEnd.exitCode === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
      /**
       Reason the provider gave, or unknown.
       */
      const reason = commandEnd.goneReason ?? { kind: 'unknown', };
      await appendSpotMachineEnd({
        line: takenAway
          ? {
            provider: chosen.attempt.provider,
            readyAt,
            endedAt,
            end: 'taken-away',
            reason: (reason.kind === 'because') ? reason.words : reason.kind,
          }
          : {
            provider: chosen.attempt.provider,
            readyAt,
            endedAt,
            end: 'kept',
          },
      },);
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
   The command result, including any reason the provider gave for a gone machine.
   */
  const command = await runChosenPortCommand({
    commandScript,
    interrupted,
    machineName,
    port,
    quietReport,
    rl,
    script,
    setupScript,
    signal: abort.signal,
    templateName,
    templatePresent: chosen.templatePresent,
    templateState,
    worktree,
  },);
  /**
   The command's own exit code.
   */
  const commandExitCode = command.code;
  commandEnd.exitCode = commandExitCode;
  if (command.goneReason !== undefined)
    commandEnd.goneReason = command.goneReason;
  /**
   Whether the command did not finish cleanly because its machine or its
   connection was lost, so nothing is left to pull or save.
   */
  const commandWasLost = runCommitCommandWasLost(commandExitCode,);
  /**
   What the finished command left on its machine, read while that still stands.
   */
  const left = await readWhatTheCommandLeft({
    commandWasLost,
    interrupted: interrupted.flag,
    machineName,
    port,
    quietReport,
    results,
  },);
  if ((!interrupted.flag) && (!commandWasLost)) {
    await saveRunCommitTemplateAfterCommand({
      commandExitCode,
      machineName,
      port,
      rl,
      signal: abort.signal,
      templateName,
      templatePresent: chosen.templatePresent,
      templateState,
      worktree,
    },);
  }
  /**
   The command's status, or 1 when it succeeded but a named file did not come back.
   */
  const exitCode = exitStatusWithWhatCameBack({
    commandExitCode,
    failures: left.failures,
    rl,
  },);
  await teardownOnce();
  await reportRunCommit({
    created: chosen.created,
    ...(job === undefined ? {} : { job, }),
    machineCreateMilliseconds,
    ...((left.metricsText === undefined) ? {} : { metricsText: left.metricsText, }),
    provider: chosen.attempt
      .provider,
    status: exitCode,
  },);
  return {
    exitCode,
    machineGone: teardown.failure === undefined,
    provider: chosen.attempt
      .provider,
  };
}

//endregion Teardown and results
