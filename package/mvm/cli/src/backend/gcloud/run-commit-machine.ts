/**
 Creating the ephemeral Google Cloud machine of one `run-commit` run: resolves
 the plan and kept disk, installs signal cleanup, runs the ordered attempts,
 removes what an interrupted or refused create left, and records the machine's
 disk state for the run's destroy.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import { machineTypeBootsFromDiskType, } from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudQuotaWaitState, } from './quota-wait.ts';
import { runGcloudRunCommitAttempts, } from './run-commit-machine-attempts.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
} from './run-commit-machine-option-types.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import { startGcloudDevToolsImageBake, } from './stored-image-bake-start.ts';
import { runCommitMachineStateOf, } from './gcloud-run-commit-machine-record.ts';
import { orderGcloudOptionsByStandingNatPairs, } from './create-size.ts';
import { optionsWithLostPlaceLast, } from './options-of-a-lost-place-last.ts';
import {
  removeRunCommitInstance,
  type GcloudRunCommitMachineState,
} from './run-commit-machine-state.ts';
import { keepCleaningUpThroughSignals, } from '../run-commit/keep-cleaning-up-through-signals.ts';
import {
  removeThisRunsCandidateDisks,
} from './run-commit-leftover-disks.ts';
import { runGcloudOutOfSignalReach, } from './runner.ts';
import {
  resolveGcloudRunCommitSetup,
} from './run-commit-machine-setup.ts';
import {
  waitForGcloudRunCommitSsh,
} from './run-commit-ssh-ready.ts';
import { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
import { NO_RUN_COMMIT_TEMPLATE_DISK, } from './run-commit-templates.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';
import { rentalOfGcloudModel, } from '../rental-kind.ts';

//region Create

/**
 Creates one Google Cloud `run-commit` machine from the worktree template disk
 when it exists, or a fresh Ubuntu boot disk it saves as the template.

 @param request - machine name, template state and offer arguments

 @param machines - per-port map where this run's state is recorded

 @param rl - logger

 @returns what the create made, naming Google Cloud, its zone and its line

 @throws {@link GcloudRunCommitFailureError} on every refusal, tagged with its kind

 @example
 ```ts
 const made = await createGcloudRunCommitMachine({ machines, request, rl });
 ```
 */
export async function createGcloudRunCommitMachine({
  machines,
  request,
  rl,
}: {
  readonly machines: Map<string, GcloudRunCommitMachineState>;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
},): Promise<CreatedMachine> {
  /**
   Everything this create resolves before its attempts.
   */
  const setup = await resolveGcloudRunCommitSetup({
    request,
    rl,
  },);
  /**
   State accumulated across the attempts.
   */
  const state: GcloudRunCommitAttemptState = { refusals: [], };
  /**
   Candidate disk this run created, when any.
   */
  const candidate: GcloudRunCommitCandidate = {
    asked: false,
    created: false,
    zone: '',
  };
  /**
   Quota wait state across the attempts.
   */
  const quotaWait: GcloudQuotaWaitState = { told: false, };
  /**
   Abort signal handed to a running command on interruption.
   */
  const abort = new AbortController();
  /**
   Listening for the signals that end this create, kept until what it made is removed.
   */
  using _watching = keepCleaningUpThroughSignals({
    onFirst: function stopTheCreate(signal,): void {
      rl.info(`received ${signal}, removing what this run made...`,);
      state.interrupted = signal;
      abort.abort();
    },
    onLater: function sayStillRemoving(signal,): void {
      rl.info(
        `received ${signal} again: still removing what this run made, so it does not stop yet. If it is ended harder, \`mvm --backend gcloud destroy ${request.name}\` ends a machine it left and \`mvm --backend gcloud remove-template ${request.templateName}\` removes a disk it left`,
      );
    },
  },);
  /**
   Deletes this run's candidate disks and confirms them gone.
   */
  async function dropCandidate(): Promise<void> {
    if (!candidate.asked)
      return;
    candidate.created = false;
    await runGcloudOutOfSignalReach(async function removeOwnDisks(): Promise<void> {
      await removeThisRunsCandidateDisks({
        hostMark: setup.hostMark,
        project: setup.project,
        rl,
        runName: request.templateName,
        zones: setup.zones,
      },);
    },);
  }
  /**
   Removes the machine and the disk this create made.

   @returns why each removal that failed did
   */
  async function removeWhatThisRunMade(): Promise<readonly string[]> {
    /**
     Words of each removal that failed.
     */
    const problems: string[] = [];
    try {
      await runGcloudOutOfSignalReach(async function removeOwnInstance(): Promise<void> {
        await removeRunCommitInstance({
          fullName: setup.fullName,
          name: request.name,
          project: setup.project,
          rl,
          zones: setup.zones,
        },);
      },);
    }
    catch (error: unknown) {
      problems.push(`the machine: ${caughtValueText(error,)}`,);
      rl.info(`could not remove the run-commit instance: ${caughtValueText(error,)}`,);
    }
    try {
      await dropCandidate();
    }
    catch (error: unknown) {
      problems.push(`the disk: ${caughtValueText(error,)}`,);
      rl.info(`could not remove the run-commit disk: ${caughtValueText(error,)}`,);
    }
    return problems;
  }
  /**
   What an attempt or the SSH readiness wait threw.
   */
  const thrown: {
    attempt?: { readonly error: unknown; };
    readiness?: { readonly error: unknown; };
  } = {};
  try {
    /**
     Zones in which another disk already has the name this run would create.
     */
    const { takenZones, } = setup;
    /**
     Every disk the zones held when the leftover takeover ended.
     */
    const { listedDisks, } = setup;
    /**
     Gate that checks each region's router and public NAT before a machine is made there.
     */
    const iapNatGate = await createGcloudIapNatGate({
      project: setup.project,
      rl,
      route: setup.route,
    },);
    /**
     Kept template disk when one stands, narrowed for the option orders below.
     */
    const bootKeptDisk = (setup.keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
      ? undefined
      : setup.keptDisk;
    /**
     Options whose zone can hold this run's disk, the kept disk's zone among them.
     */
    const open = setup.ordered
      .filter(function zoneIsOpen(option,) {
        return (!takenZones.has(option.attempt
          .zone,))
          || ((bootKeptDisk !== undefined)
            && (option.attempt
              .zone
              === bootKeptDisk.zone));
      },);
    if ((open.length === 0) && (setup.ordered
      .length
      > 0)) {
      throw new GcloudRunCommitFailureError({
        kind: 'name-taken',
        message: `a disk named ${setup.templateDiskName} stands in every zone this run could use, and none could be shown to be left over; the lines above name each and how it is removed`,
      },);
    }
    /**
     Options ordered by effective hourly cost, keeping the kept template disk's
     zone first when one exists and ordering the rest with standing NAT pairs.
     */
    const ordered = (bootKeptDisk === undefined)
      ? orderGcloudOptionsByStandingNatPairs({
        options: open,
        ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
      },)
      : [
        ...orderGcloudOptionsByStandingNatPairs({
          options: open.filter(function bootsFromTheKeptDisk({ attempt, },) {
            return (bootKeptDisk !== undefined)
              && (attempt.zone === bootKeptDisk.zone)
              && machineTypeBootsFromDiskType({
                diskType: bootKeptDisk.type,
                machineType: attempt.machineType,
              },);
          },),
          ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
        },),
        ...orderGcloudOptionsByStandingNatPairs({
          options: open.filter(function outsideKeptZone(option,) {
            return (bootKeptDisk !== undefined)
              && (option.attempt
                .zone
                !== bootKeptDisk.zone);
          },),
          ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
        },),
      ];
    setup.ordered = optionsWithLostPlaceLast({
      ...(request.lostPlace === undefined ? {} : { lostPlace: request.lostPlace, }),
      options: ordered,
    },);
    setup.orderedWithoutKeptDisk = optionsWithLostPlaceLast({
      ...(request.lostPlace === undefined ? {} : { lostPlace: request.lostPlace, }),
      options: orderGcloudOptionsByStandingNatPairs({
        options: open,
        ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
      },),
    },);
    setup.startImageBake = (bootKeptDisk === undefined)
      && setup.startImageBakeWithoutKeptDisk;
    if (state.interrupted === undefined) {
      await runGcloudRunCommitAttempts({
        abort,
        candidate,
        dropCandidate,
        iapNatGate,
        listedDisks,
        quotaWait,
        request,
        rl,
        setup,
        state,
      },);
    }
  }
  catch (error: unknown) {
    thrown.attempt = { error, };
  }
  if ((state.made !== undefined) && (state.interrupted === undefined)) {
    try {
      await waitForGcloudRunCommitSsh({
        name: request.name,
        rl,
        signal: abort.signal,
      },);
    }
    catch (error: unknown) {
      thrown.readiness = { error, };
    }
  }
  if (state.interrupted !== undefined) {
    /**
     Why each removal that failed did.
     */
    const problems = await removeWhatThisRunMade();
    throw new GcloudRunCommitFailureError({
      cause: new Error(`interrupted by ${state.interrupted}`,),
      kind: 'interrupted',
      message: (problems.length === 0)
        ? `the Google Cloud create of ${setup.fullName} was interrupted by ${state.interrupted} and its machine removed, with any disk this run made`
        : `the Google Cloud create of ${setup.fullName} was interrupted by ${state.interrupted}, and removing what it made failed (${
          problems.join('; ',)
        }). It may still stand and bill: \`mvm --backend gcloud destroy ${request.name}\` ends the machine and \`mvm --backend gcloud remove-template ${request.templateName}\` removes the disk`,
    },);
  }
  if (thrown.attempt !== undefined) {
    // The refusal paths removed their own machine; only a disk of this run can still stand.
    try {
      await dropCandidate();
    }
    catch (error: unknown) {
      rl.info(`could not remove the run-commit disk: ${caughtValueText(error,)}`,);
    }
    throw thrown.attempt
      .error;
  }
  if (thrown.readiness !== undefined) {
    await removeWhatThisRunMade();
    throw new GcloudRunCommitFailureError({
      cause: thrown.readiness
        .error,
      kind: 'machine-did-not-answer',
      message: `Google Cloud machine ${setup.fullName} did not answer SSH: ${caughtValueText(thrown.readiness
        .error,)}`,
    },);
  }
  if (state.made === undefined) {
    await removeWhatThisRunMade();
    throw new GcloudRunCommitFailureError({
      // A type or zone Google Cloud does not know says nothing about room, so it never counts toward every place full.
      kind: (state.unknownRefused === true) ? 'outage' : 'capacity',
      message: `no Google Cloud zone could take a machine for ${setup.fullName}: ${state.refusals
        .join('; ',)}`,
    },);
  }
  /**
   The successful option.
   */
  const madeOption = state.made
    .option;
  if (setup.startImageBake || (state.fellBackFromStoredImage === true)) {
    await startGcloudDevToolsImageBake({
      rl,
      zone: madeOption.attempt
        .zone,
    },);
  }
  machines.set(
    request.name,
    runCommitMachineStateOf({
      bootDisk: setup.keptDisk,
      madeOption,
      request,
      setup,
    },),
  );
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    project: setup.project
      .id,
    provider: 'gcloud',
    providerName: setup.fullName,
    rental: rentalOfGcloudModel(madeOption.model,),
    templatePresent: setup.keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK,
    size: {
      ...((madeOption.priceUsdPerHour === undefined)
        ? {}
        : { hourlyPrice: {
          amount: madeOption.priceUsdPerHour,
          currency: 'USD',
        }, }),
      memoryGiB: madeOption.attempt
        .memoryGiB,
      name: madeOption.attempt
        .machineType,
      vcpus: madeOption.attempt
        .vcpus,
    },
    sizeLine: state.made
      .line,
    zone: madeOption.attempt
      .zone,
  };
}

//endregion Create
