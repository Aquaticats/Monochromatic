/**
 Runs the command on the chosen provider's machine, pulls what it left,
 destroys the machine once and records the end of a rented spot machine.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { recordSpotMachineEnd, } from '../run-report/spot-machine-log.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
  runCommitMachineGoneSentence,
} from './machine-gone.ts';
import { keepCleaningUpThroughSignals, } from './keep-cleaning-up-through-signals.ts';
import {
  removeMachineNameFile,
  writeMachineNameFile,
} from './machine-name-file.ts';
import type { RunCommitOutcome, } from './run-commit-outcome.ts';
import type { RunOnChosenPortArguments, } from './run-commit-on-chosen-port-arguments.ts';
import type { RunCommitPort, } from './port.ts';
import {
  exitStatusWithWhatCameBack,
  readWhatTheCommandLeft,
} from './read-what-the-command-left.ts';
import { removeRunCommitPushedFiles, } from './run-commit-pushes.ts';
import { reportRunCommit, } from './run-commit-report.ts';
import {
  runChosenPortCommand,
} from './run-commit-guest-phases.ts';
import { saveRunCommitTemplateAfterCommand, } from './run-commit-template-save.ts';
import {
  runCommitEndLine,
  type RunCommitTemplateState,
} from './run-commit-kept-template-line.ts';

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

 @example
 ```ts
 const outcome = await runOnChosenPort({ chosen, commandScript, job, machineCreateMilliseconds: 1, machineName: 'wt-1', quietReport: false, results: [], rl, script, setupScript, templateName: 'wt-0123456789ab', worktree: 'wt' });
 ```
 */
export async function runOnChosenPort({
  asNormalUser,
  chosen,
  commandScript,
  job,
  machineCreateMilliseconds,
  machineName,
  machineNameFile,
  pushes,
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
   Provider word the run names.
   */
  const { provider, } = chosen.attempt;
  /**
   How the provider rented the machine, when its create says so.
   */
  const { rental, } = chosen.created;
  /**
   Full name the chosen provider knows the machine by.
   */
  const fullName = port.fullNameOf(machineName,);
  /**
   Moment the machine was ready for this run.
   */
  const readyAt = new Date().toISOString();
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
  const templateState: RunCommitTemplateState = { saved: false, };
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
    machineTakenAway?: boolean;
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
      rl.info(runCommitEndLine({
        port,
        templateName,
        templateState,
      },),);
      return;
    }
    await removeMachineNameFile(machineNameFile,);
    rl.info(runCommitEndLine({
      port,
      templateName,
      templateState,
    },),);
    await recordSpotMachineEnd({
      ...((commandEnd.exitCode === undefined) ? {} : { exitCode: commandEnd.exitCode, }),
      ...((commandEnd.goneReason === undefined) ? {} : { goneReason: commandEnd.goneReason, }),
      ...((commandEnd.machineTakenAway === undefined) ? {} : { machineTakenAway: commandEnd.machineTakenAway, }),
      machineName: fullName,
      provider,
      readyAt,
      spot: rental === 'spot',
    },);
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
      if (!templateState.saved)
        templateState.noKeepReason ??= 'a signal ended the run';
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
  await writeMachineNameFile({
    ...(machineNameFile === undefined ? {} : { file: machineNameFile, }),
    name: machineName,
  },);
  /**
   The command result, including any reason the provider gave for a gone machine.
   */
  const command = await runChosenPortCommand({
    asNormalUser,
    commandScript,
    interrupted,
    machineName,
    port,
    pushes,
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
   Whether the template was staged before the command started.
   */
  const earlyTemplateCreated = command.earlyTemplateCreated === true;
  /**
   The command's own exit code.
   */
  const commandExitCode = command.code;
  commandEnd.exitCode = commandExitCode;
  /**
   Why the provider said its machine is gone when the command stream ended.
   */
  const {
    goneReason: commandGoneReason,
    lost: commandLost,
  } = command;
  if (commandGoneReason !== undefined)
    commandEnd.goneReason = commandGoneReason;
  /**
   What the finished command left on its machine, read while that still stands.
   */
  const left = await readWhatTheCommandLeft({
    commandWasLost: commandLost,
    interrupted: interrupted.flag,
    machineName,
    port,
    quietReport,
    results,
  },);
  /**
   Why the provider says the machine is gone after a named file failed to come
   back, or nothing when the command was lost before that or the machine stands.
   */
  const goneAfterPull = commandLost
    ? undefined
    : left.machineGoneReason;
  /**
   Whether the command did not finish cleanly because its machine or its
   connection was lost, so nothing is left to pull or save.
   */
  const commandWasLost = commandLost || (goneAfterPull !== undefined);
  if (goneAfterPull !== undefined) {
    commandEnd.goneReason = goneAfterPull;
    if (commandExitCode !== 0)
      rl.error(`mvm: the command ended with status ${String(commandExitCode,)}`,);
    process.stderr
      .write(`${runCommitMachineGoneSentence({
      fullName,
      provider,
      reason: goneAfterPull,
    })}\n`,);
  }
  /**
   Why the provider said the machine is gone, when it said.
   */
  const reasonGone = goneAfterPull ?? commandGoneReason;
  commandEnd.machineTakenAway = ((goneAfterPull !== undefined)
    || (commandWasLost && (commandExitCode === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS)))
    // Google Cloud's operation names a deleted machine; a machine gone without a known reason counts against Google too.
    && ((provider !== 'gcloud') || (reasonGone?.kind !== 'because'));
  if (interrupted.flag) {
    templateState.saved = false;
    templateState.noKeepReason ??= 'a signal ended the run';
  }
  else if (commandWasLost) {
    templateState.saved = false;
    templateState.noKeepReason ??= (goneAfterPull === undefined)
      ? 'the connection to the machine was lost before the command ended'
      : 'the machine went away before the files named with --pull came back';
  }
  else {
    /**
     Whether pushed files were removed before the template is kept.
     */
    let removedPushed = true;
    if (pushes.length > 0) {
      try {
        await removeRunCommitPushedFiles({
          machineName,
          port,
          pushes,
          signal: abort.signal,
        },);
      }
      catch (error: unknown) {
        removedPushed = false;
        rl.info(`could not remove the pushed files from ${machineName}: ${caughtValueText(error,)}`,);
      }
    }
    if (!removedPushed) {
      templateState.saved = false;
      templateState.noKeepReason = 'the pushed files could not be removed before the template was saved';
    }
    else {
      await saveRunCommitTemplateAfterCommand({
        commandExitCode,
        earlyTemplateCreated,
        machineName,
        port,
        rl,
        savingLate: pushes.length > 0,
        signal: abort.signal,
        templateName,
        templatePresent: chosen.templatePresent,
        templateState,
        worktree,
      },);
    }
  }
  if (templateState.saved) {
    /**
     Why the provider did not keep this run's template, when it said so.
     */
    const { reason: noKeepReason, } = port.templateNotKeptReason?.(machineName,) ?? {};
    if (noKeepReason !== undefined) {
      templateState.saved = false;
      templateState.noKeepReason = noKeepReason;
    }
  }
  /**
   The command's status, or 1 when it succeeded but a named file did not come back.
   */
  const exitCode = (goneAfterPull === undefined)
    ? exitStatusWithWhatCameBack({
      commandExitCode,
      failures: left.failures,
      rl,
    },)
    : RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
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
    ...((reasonGone === undefined) ? {} : { goneReason: reasonGone, }),
    provider: chosen.attempt
      .provider,
  };
}

//endregion Teardown and results
