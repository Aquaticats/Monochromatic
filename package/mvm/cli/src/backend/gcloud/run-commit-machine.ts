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
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudQuotaWaitState, } from './quota-wait.ts';
import { runGcloudRunCommitAttempts, } from './run-commit-machine-attempts.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
} from './run-commit-machine-option-types.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import { orderGcloudOptionsByStandingNatPairs, } from './create-size.ts';
import {
  removeRunCommitCandidateDisk,
  removeRunCommitInstance,
  type GcloudRunCommitMachineState,
} from './run-commit-machine-state.ts';
import {
  resolveGcloudRunCommitSetup,
} from './run-commit-machine-setup.ts';
import {
  waitForGcloudRunCommitSsh,
} from './run-commit-ssh-ready.ts';
import {
  GcloudRunCommitFailureError,
} from './run-commit-failure.ts';
import {
  NO_RUN_COMMIT_TEMPLATE_DISK,
} from './run-commit-templates.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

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
    created: false,
    diskName: setup.templateDiskName,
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
   Records an interruption signal and aborts the running command.

   @param signal - signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (state.interrupted !== undefined)
      return;
    state.interrupted = signal;
    abort.abort();
  }
  /**
   Removes the two signal listeners this create registered.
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
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Deletes this run's candidate disk and confirms it gone.
   */
  async function dropCandidate(): Promise<void> {
    if (!candidate.created)
      return;
    candidate.created = false;
    await removeRunCommitCandidateDisk({
      project: setup.project,
      rl,
      state: {
        diskName: candidate.diskName,
        diskWasCreatedThisRun: true,
        fullName: setup.fullName,
        name: request.name,
        project: setup.project,
        templateName: request.templateName,
        templateSaved: false,
        zone: candidate.zone,
        zones: setup.zones,
      },
      templateSaved: false,
      zones: setup.zones,
    },);
  }
  /**
   Gate that checks each region's router and public NAT before a machine is made there.
   */
  const iapNatGate = await createGcloudIapNatGate({
    project: setup.project,
    rl,
    route: setup.route,
  },);
  /**
   Kept template disk, or its sentinel when this run has none.
   */
  const { keptDisk, } = setup;
  /**
   Options ordered by effective hourly cost, keeping the kept template disk's
   zone first when one exists and ordering the rest with standing NAT pairs.
   */
  const ordered = (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    ? orderGcloudOptionsByStandingNatPairs({
      options: setup.ordered,
      ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
    },)
    : [
      ...orderGcloudOptionsByStandingNatPairs({
        options: setup.ordered
          .filter(function inKeptZone(option,) {
            return option.attempt
              .zone
              === keptDisk.zone;
          },),
        ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
      },),
      ...orderGcloudOptionsByStandingNatPairs({
        options: setup.ordered
          .filter(function outsideKeptZone(option,) {
            return option.attempt
              .zone
              !== keptDisk.zone;
          },),
        ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
      },),
    ];
  await runGcloudRunCommitAttempts({
    abort,
    candidate,
    detachSignals,
    dropCandidate,
    iapNatGate,
    quotaWait,
    request,
    rl,
    setup: {
      ...setup,
      ordered,
    },
    state,
  },);
  /**
   What the SSH readiness wait failed with, when it did without an interruption.
   */
  const readiness: { failure?: unknown; } = {};
  if ((state.made !== undefined) && (state.interrupted === undefined)) {
    try {
      await waitForGcloudRunCommitSsh({
        name: request.name,
        rl,
        signal: abort.signal,
      },);
    }
    catch (error: unknown) {
      readiness.failure = error;
    }
  }
  detachSignals();
  if ((readiness.failure !== undefined) && (state.interrupted === undefined)) {
    try {
      await removeRunCommitInstance({
        fullName: setup.fullName,
        name: request.name,
        project: setup.project,
        rl,
        zones: setup.zones,
      },);
    }
    catch (error: unknown) {
      rl.info(`could not remove the unready run-commit instance: ${String(error)}`,);
    }
    try {
      await dropCandidate();
    }
    catch (error: unknown) {
      rl.info(`could not remove the unready run-commit disk: ${String(error)}`,);
    }
    throw new GcloudRunCommitFailureError({
      cause: readiness.failure,
      kind: 'outage',
      message: `Google Cloud machine ${setup.fullName} did not answer SSH: ${caughtValueText(readiness.failure,)}`,
    },);
  }
  if ((state.made === undefined) || (state.interrupted !== undefined)) {
    try {
      await removeRunCommitInstance({
        fullName: setup.fullName,
        name: request.name,
        project: setup.project,
        rl,
        zones: setup.zones,
      },);
    }
    catch (error: unknown) {
      rl.info(`could not remove the interrupted run-commit instance: ${String(error)}`,);
    }
    try {
      await dropCandidate();
    }
    catch (error: unknown) {
      rl.info(`could not remove the interrupted run-commit disk: ${String(error)}`,);
    }
    throw new GcloudRunCommitFailureError({
      ...(state.interrupted === undefined ? {} : { cause: new Error(`interrupted by ${state.interrupted}`), }),
      // A type or zone Google Cloud does not know says nothing about room, so it never counts toward every place full.
      kind: ((state.interrupted === undefined) && (state.unknownRefused !== true)) ? 'capacity' : 'outage',
      message: (state.interrupted === undefined)
        ? `no Google Cloud zone could take a machine for ${setup.fullName}: ${state.refusals
          .join('; ',)}`
        : `the Google Cloud create of ${setup.fullName} was interrupted by ${state.interrupted} and its machine removed`,
    },);
  }
  /**
   The successful option.
   */
  const madeOption = state.made
    .option;
  machines.set(
    request.name,
    {
      diskName: ((setup.keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
        && (madeOption.attempt
          .zone
          === setup.keptDisk
            .zone)) ? setup.keptDisk
              .name : setup.templateDiskName,
      diskWasCreatedThisRun: (setup.keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
        || (madeOption.attempt
          .zone
          !== setup.keptDisk
            .zone),
      fullName: setup.fullName,
      name: request.name,
      project: setup.project,
      templateName: request.templateName,
      templateSaved: false,
      zone: madeOption.attempt
        .zone,
      zones: setup.zones,
    },
  );
  return {
    project: setup.project
      .id,
    provider: 'gcloud',
    providerName: setup.fullName,
    sizeLine: state.made
      .line,
    zone: madeOption.attempt
      .zone,
  };
}

//endregion Create
