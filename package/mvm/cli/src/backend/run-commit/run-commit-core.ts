/**
 The provider-neutral `run-commit` core: one local preflight, the worktree
 template lock, the provider attempt order, the shared teardown object and
 signal handling, result pull, and the exit status rules.

 A provider port supplies the template store, machine create, command stream,
 file pull and destroy, so every backend that implements the port runs the same
 checks and cleanup.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

import {
  commandScriptForPortOf,
  passoverReasonOf,
  prepareRunCommitPlan,
  scriptForPortOf,
  setupScriptForPortOf,
  type Passover,
} from './run-commit-plan.ts';
import type { RunCommitOutcome, } from './run-commit-outcome.ts';
import type { LostMachine, } from './starting-again-after-a-machine-was-lost.ts';
import type { WhatARunCommitCallIsGiven, } from './what-a-run-commit-call-is-given.ts';
import { prepareMachineNameFile, } from './machine-name-file.ts';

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
   Absolute path of the machine-name file, checked and cleared before anything is rented.
   */
  const machineNameFile: { path?: string; } = {};
  if (args.writeMachineName !== undefined) {
    machineNameFile.path = await prepareMachineNameFile({
      file: args.writeMachineName,
      root,
    },);
  }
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
   Work after the preflight plan, loaded only once the plan printed its first line.
   */
  const [
    { isRecordProviderName, },
    { ownedRunRecordPort, },
    { startRunCommitLocks, },
    { chooseAttempt, },
    { keepingNoNewDisk, },
    { runCommitNoOfferMessage, },
    { attemptsThatCanTakeJob, },
    { runOnChosenPort, },
    { RUN_COMMIT_MACHINE_GONE_EXIT_STATUS, },
    { RunCommitNoMachineError, },
    {
      LOSSES_BEFORE_NO_SPOT,
      providerTookTheMachine,
      startsAgainAfterALoss,
    },
    { runCommitStartLine, },
    { runCommitJobAndArgs, },
  ] = await Promise.all([
    import('../provider-records.ts'),
    import('../run-owned-machines.ts'),
    import('./run-commit-locks.ts'),
    import('./run-commit-choose-attempt.ts'),
    import('./port-that-keeps-no-disk.ts'),
    import('./run-commit-refusal-message.ts'),
    import('./run-commit-attempts.ts'),
    import('./run-commit-on-chosen-port.ts'),
    import('./machine-gone.ts'),
    import('./no-machine-error.ts'),
    import('./starting-again-after-a-machine-was-lost.ts'),
    import('./run-commit-kept-template-line.ts'),
    import('./run-commit-recorded-size.ts'),
  ],);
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
   Whether a machine taken away starts the command again elsewhere.
   */
  const retryTakenAway = effectiveArgs.againWhenTakenAway === true;
  /**
   Machines the providers of this run took away, oldest first.
   */
  const lostMachines: LostMachine[] = [];
  for (;;) {
    /**
     Machine taken away before this start, absent at the first.
     */
    const previousLoss = lostMachines.at(-1,);
    /**
     Arguments this start reads: after enough lost machines one that is not
     spot, unless the caller asked for spot.
     */
    const attemptArgs = ((lostMachines.length >= LOSSES_BEFORE_NO_SPOT) && (effectiveArgs.rental !== 'spot'))
      ? {
        ...effectiveArgs,
        rental: 'on-demand' as const,
      }
      : effectiveArgs;
    /**
     Offers passed over before any create, with why each could not run the job.
     */
    const passovers: string[] = [];
    /**
     Whether a provider's listing could not be read, so nobody knows whether it
     had a machine for the job.
     */
    const listings = { oneFailed: false, };
    /**
     Provider attempts in the order they are tried.
     */
    // oxlint-disable-next-line no-await-in-loop -- one start is asked before the next follows a loss
    const attempts = await attemptsFor({
      args: attemptArgs,
      lockHolder,
      ...((previousLoss?.place === undefined) ? {} : { lostPlace: previousLoss.place, }),
      notePassover: function notePassover(passover: Passover,): void {
        if ((typeof passover) !== 'string')
          listings.oneFailed = true;
        passovers.push(passoverReasonOf(passover,),);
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
      /**
       Sentence naming every passed-over offer.
       */
      const message = runCommitNoOfferMessage({
        machineName: plan.machineName,
        passovers,
      },);
      if (listings.oneFailed)
        throw new RunCommitNoMachineError({ message, },);
      throw new Error(message,);
    }
    /**
     Pushed files this run names.
     */
    const { pushes, } = plan;
    /**
     Attempts that can receive the pushed files and run a command as the normal
     account, refusing the others.
     */
    const allowedAttempts = attemptsThatCanTakeJob({
      asNormalUser: args.asNormalUser === true,
      attempts,
      passovers,
      pushesRequested: pushes.length > 0,
      rl,
    },);
    /**
     Start of the host's machine-create measurement.
     */
    const createStartedAt = performance.now();
    /**
     Attempts whose ports record the machine a run makes for itself before making
     it, unless the port already writes that record.
     */
    const recordedAttempts = allowedAttempts.map(function withRunOwnedRecord(attempt,) {
      /**
       Port of one attempt, which may already write its own run-owned record.
       */
      const { port, } = attempt;
      if ((port.recordsOwnMachine === true) || (port.removesLeftMachinesItself === true)
        || (!isRecordProviderName(attempt.provider,))) {
        if (effectiveArgs.keepNoDisk === true) {
          return {
            ...attempt,
            port: keepingNoNewDisk(port,),
          };
        }
        return attempt;
      }
      /**
       Port with the run-owned record wrapper the core adds.
       */
      const recordedPort = ownedRunRecordPort({
        port: attempt.port,
        provider: attempt.provider,
        ...((records === undefined) ? {} : { records, }),
      },);
      return {
        ...attempt,
        port: (effectiveArgs.keepNoDisk === true) ? keepingNoNewDisk(recordedPort,) : recordedPort,
      };
    },);
    /**
     The provider attempt that took the machine, with what the core learned.
     */
    // oxlint-disable-next-line no-await-in-loop -- one start is chosen before it runs and the next follows a loss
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
    rl.info(runCommitStartLine({
      port,
      templateName: chosen.templateName,
      templatePresent: chosen.templatePresent,
    },),);
    if (previousLoss !== undefined) {
      /**
       Zone the lost machine stood in, when the provider named it.
       */
      const { place: lostZone, } = previousLoss;
      /**
       Zone the lost machine clause, empty when no zone is known.
       */
      const lostPlace = (lostZone === undefined) ? '' : ` in zone ${lostZone}`;
      /**
       Zone the new machine stands in, when the provider named it.
       */
      const { created: { zone: newZone, }, } = chosen;
      /**
       Zone the new machine clause, empty when no zone is known.
       */
      const newPlace = ((newZone === undefined) || (newZone === ''))
        ? ''
        : ` in zone ${newZone}`;
      rl.info(
        `mvm: the machine ${previousLoss.fullName} on the ${previousLoss.provider} provider was taken away after ${previousLoss.durationSeconds} seconds${lostPlace}; running the command again on ${fullName} on the ${provider} provider${newPlace}`,
      );
    }
    if (answerLine !== undefined) rl.info(answerLine,);
    rl.info(`mvm: ran ${chosen.machineName} on the ${provider} provider`,);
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
    /**
     Guest metrics wrapper module, loaded after the first line when a start reaches its run.
     */
    // oxlint-disable-next-line no-await-in-loop -- the guest metrics module loads after the first line, when a start reaches its run
    const { runCommitGuestScript, } = await import('../run-report/guest-metrics.ts');
    /**
     Command phase script, wrapped with the guest metric markers only when this run reports them.
     */
    const script = ((args.quietReport === true) || (ownScripts !== undefined))
      ? oneShotScript
      : runCommitGuestScript({ script: oneShotScript, },);
    /**
     Outcome of this start.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine runs a command at a time, the next starting only after it ends
    const outcome = await runOnChosenPort({
      asNormalUser: plan.asNormalUser === true,
      chosen,
      ...(job === undefined ? {} : { job, }),
      commandScript,
      machineCreateMilliseconds: performance.now() - createStartedAt,
      machineName: chosen.machineName,
      ...(machineNameFile.path === undefined ? {} : { machineNameFile: machineNameFile.path, }),
      pushes: plan.pushes,
      quietReport: args.quietReport === true,
      results: plan.results,
      rl,
      script,
      setupScript,
      templateName: chosen.templateName,
      worktree: plan.words,
    },);
    /**
     Whether the provider took this machine away rather than the command ending
     with a status of its own; a port that answers only a status cannot tell a
     command's 121 from a gone machine, so its 121 counts as gone.
     */
    const machineTakenAway = (outcome.exitCode === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS)
      && outcome.machineGone
      && ((port.streamCommandOutcome === undefined)
        || providerTookTheMachine(outcome.goneReason,));
    if (!(retryTakenAway && machineTakenAway))
      return outcome;
    if (!startsAgainAfterALoss({
      earlierLosses: lostMachines,
      onlySpot: effectiveArgs.rental === 'spot',
      provider,
    },)) {
      rl.info(`mvm: the machine ${fullName} on the ${provider} provider was taken away too, so the command is not started again`,);
      return outcome;
    }
    /**
     Zone the lost machine stood in, when the provider named it.
     */
    const { created: { zone: lostPlace, }, } = chosen;
    lostMachines.push({
      durationSeconds: ((performance.now() - createStartedAt) / MS_PER_SECOND).toFixed(1,),
      fullName,
      ...((lostPlace === undefined) || (lostPlace === '') ? {} : { place: lostPlace, }),
      provider,
    },);
  }
}

//endregion Core
