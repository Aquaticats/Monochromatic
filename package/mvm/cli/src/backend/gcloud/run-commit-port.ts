/**
 The Google Cloud port of the provider-neutral `run-commit` core: worktree
 template disks, a create that attaches the kept disk or prepares a fresh one,
 a root-started disk-weight scope for the guest command, a file pull that reads
 as root (`./gcloud-guest-file-transfer.ts`), and a destroy that keeps the
 template disk.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import { runCommitCommandWasLost, } from '../run-commit/command-was-lost.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from '../run-commit/port.ts';
import type { CreatedMachine, } from '../types.ts';
import { validateGcloudName, } from './config.ts';
import { pullFileFromGcloudMachine, } from './gcloud-guest-file-transfer.ts';
import {
  GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
} from './run-commit-disk-weight.ts';
import {
  MACHINE_STILL_STANDS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import {
  GcloudRunCommitFailureError,
  kindOfGcloudRunCommitFailure,
} from './run-commit-failure.ts';
import {
  createGcloudRunCommitMachine,
} from './run-commit-machine.ts';
import {
  destroyGcloudRunCommitMachine,
} from './run-commit-machine-destroy.ts';
import {
  waitUntilGcloudDiskGone,
  type GcloudRunCommitMachineState,
} from './run-commit-machine-state.ts';
import {
  deleteGcloudRunCommitDisk,
  listGcloudRunCommitTemplates,
  markGcloudRunCommitTemplateDisk,
  removeOtherGcloudRunCommitTemplateDisks,
} from './run-commit-templates.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import { endExpiredKeptDisksInBackground, } from './run-commit-kept-disk-expiry.ts';
import {
  isGcloudRegionDiskQuotaNear,
  readGcloudRegionDiskQuota,
} from './run-commit-disk-quota.ts';
import {
  guestCommandOutcomeOf,
  type GuestCommandOutcome,
} from '../run-commit/connection-lost.ts';
import {
  streamGcloudCommand,
} from './run-commit-stream.ts';
import { listGcloudDisks, } from './machine-presence.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import {
  gcloudMachineGoneAfterPull,
  gcloudMachineGoneReasonOf,
  targetOfGcloudCommandStream,
} from './target-of-a-gcloud-command-stream.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Port

/**
 Builds one Google Cloud `run-commit` port with its own machine state map.

 @param ioWeightAvailable - whether a fresh guest offers `io.weight`, defaulting to the probe's answer

 @returns the port

 @example
 ```ts
 const port = createGcloudRunCommitPort();
 ```
 */
export function createGcloudRunCommitPort({
  ioWeightAvailable = GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
}: {
  readonly ioWeightAvailable?: boolean;
} = {},): RunCommitPort {
  /**
   Logger scoped to this port's operations.
   */
  const rl = tagged({
    tag: 'gcloudRunCommit',
    l,
  },);
  /**
   Machines this port created, by unprefixed machine name.
   */
  const machines = new Map<string, GcloudRunCommitMachineState>();
  return {
    async createMachine(request,): Promise<CreatedMachine> {
      return await createGcloudRunCommitMachine({
        machines,
        request,
        rl,
      },);
    },
    async createTemplate({
      machineName,
      templateName,
      templatePresent,
    },): Promise<void> {
      /**
       Machine state recorded by this run's create.
       */
      const state = machines.get(machineName,);
      if (state === undefined) {
        throw new GcloudRunCommitFailureError({
          kind: 'outage',
          message: `no Google Cloud run-commit machine named ${machineName} was recorded, so its disk cannot be kept as the template ${templateName}`,
        },);
      }
      state.saving = (async function saveTheDiskAsTemplate(): Promise<void> {
        if ((!templatePresent) || state.diskWasCreatedThisRun) {
          /**
           This region's disk quota numbers, when they could be read.
           */
          const { quota, } = await readGcloudRegionDiskQuota({
            diskType: state.bootDiskType,
            project: state.project,
            region: state.region,
            rl,
          },);
          if ((quota !== undefined)
            && isGcloudRegionDiskQuotaNear({
              diskSizeGb: state.diskSizeGb,
              quota,
            },)) {
            state.templateDropped = true;
            rl.info(
              `not keeping the new run-commit disk ${state.diskName} in ${state.zone}: region ${state.region} has ${String(quota.limit - quota.usage,)} GB of its ${String(quota.limit,)} GB disk limit left, less than one ${String(state.diskSizeGb,)} GB disk's room, so this run goes on without keeping one and its disk is removed with its machine`,
            );
            return;
          }
          await markGcloudRunCommitTemplateDisk({
            disk: {
              name: state.diskName,
              zone: state.zone,
            },
            project: state.project,
            templateName,
          },);
          state.templateSaved = true;
        }
      })();
      await state.saving;
    },
    async destroyMachine({
      name,
      templateSaved,
    },): Promise<void> {
      /**
       Recorded state of the machine this run made, when its create succeeded.
       */
      const state = machines.get(name,);
      await destroyGcloudRunCommitMachine({
        machines,
        name,
        rl,
        templateSaved,
      },);
      if (templateSaved
        && (state !== undefined)
        && (state.keepNoDisk !== true)
        && (state.templateDropped !== true)) {
        await removeOtherGcloudRunCommitTemplateDisks({
          keepZone: state.zone,
          project: state.project,
          rl,
          templateName: state.templateName,
          zones: state.zones,
        },);
      }
    },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    isRecoverableCreateFailure(error: unknown,): boolean {
      /**
       Kind of refusal this Google Cloud create ended with.
       */
      const kind = kindOfGcloudRunCommitFailure(error,);
      return (kind === 'capacity') || (kind === 'outage')
        || (kind === 'machine-did-not-answer');
    },
    kind: 'gcloud',
    nameIsTaken(error: unknown,): boolean {
      return kindOfGcloudRunCommitFailure(error,) === 'name-taken';
    },
    removesLeftMachinesItself: true,
    runsCommandsAsRoot: true,
    async listTemplates(): Promise<readonly string[]> {
      /**
       Project the listing runs in.
       */
      const project = await resolveGcloudProject();
      /**
       Zones searched for template disks.
       */
      const zones = await resolveGcloudZones({ project, },);
      return await listGcloudRunCommitTemplates({
        project,
        zones,
      },);
    },
    mayStillStandSentence(name: string,): string {
      return machineMayStillStandSentence({
        kind: 'gcloud',
        name,
      },);
    },
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await pullFileFromGcloudMachine({
        guestPath,
        name,
        project: machines.get(name,)
          ?.project
          .id
          ?? '',
      },);
    },
    async machineGoneAfterPull(name,): Promise<Awaited<ReturnType<typeof gcloudMachineGoneAfterPull>>> {
      /**
       Zone the machine stood in, when its create recorded it.
       */
      const zone = machines.get(name,)?.zone;
      return await gcloudMachineGoneAfterPull({
        name,
        rl,
        ...(zone === undefined ? {} : { zone, }),
      },);
    },
    async removeTemplate({ templateName, },): Promise<void> {
      /**
       Project the listing runs in.
       */
      const project: GcloudProject = await resolveGcloudProject();
      /**
       Zones searched for template disks.
       */
      const zones = await resolveGcloudZones({ project, },);
      /**
       Every disk the listing holds now.
       */
      const listed = await listGcloudDisks({
        project,
        zones,
      },);
      /**
       Template disks of this name.
       */
      const disks = listed.filter(function sameTemplate(disk,) {
        return (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] === templateName)
          && (disk.labels
            .mvm
            === 'true');
      },);
      await endExpiredKeptDisksInBackground({
        disks: listed,
        exceptTemplateNames: [templateName,],
        project,
        rl,
      },);
      await endExpiredKeptDisksInBackground({
        disks,
        exceptTemplateNames: [templateName,],
        project,
        rl,
      },);
      for (const disk of disks) {
        // oxlint-disable-next-line no-await-in-loop -- one template disk at a time
        await deleteGcloudRunCommitDisk({
          diskName: disk.name,
          project,
          zone: disk.zone,
        },);
        // oxlint-disable-next-line no-await-in-loop -- confirm this disk gone before the next
        await waitUntilGcloudDiskGone({
          diskName: disk.name,
          project,
          zone: disk.zone,
          zones,
        },);
      }
    },
    async streamCommand({
      name,
      signal,
      words,
    },): Promise<number> {
      /**
       Resolved machine and connection facts, or absent when the machine is gone.
       */
      const resolved = await targetOfGcloudCommandStream(
        name,
        machines.get(name,)?.zone,
      );
      if (resolved.kind === 'gone')
        return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
      return await streamGcloudCommand({
        ioWeightAvailable,
        name,
        ...(signal === undefined ? {} : { signal, }),
        target: resolved.target,
        words,
      },);
    },
    async streamCommandOutcome({
      name,
      signal,
      words,
    },): Promise<GuestCommandOutcome> {
      /**
       Resolved machine and connection facts, or absent when the machine is gone.
       */
      const resolved = await targetOfGcloudCommandStream(
        name,
        machines.get(name,)?.zone,
      );
      if (resolved.kind === 'gone') {
        return {
          code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
          detail: 'the machine is gone',
          goneReason: resolved.reason ?? { kind: 'unknown', },
          kind: 'connection-lost',
        };
      }
      /**
       Exit status the streamed command reported.
       */
      const code = await streamGcloudCommand({
        ioWeightAvailable,
        name,
        ...(signal === undefined ? {} : { signal, }),
        target: resolved.target,
        words,
      },);
      // The detached stream gave up or its machine went away: the command may still be writing there, so the run is
      // a lost one and keeps no template, with the status that says which loss it was.
      if (runCommitCommandWasLost(code,)) {
        /**
         Why Google Cloud's operation says the machine is gone, when the stream ended with its gone status.
         */
        let goneReason: RunCommitMachineGoneReason | undefined;
        if (code === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS) {
          try {
            /**
             Reason the listing and operations answer.
             */
            const reason = await gcloudMachineGoneReasonOf(
              name,
              machines.get(name,)?.zone,
            );
            goneReason = (reason === MACHINE_STILL_STANDS) ? { kind: 'unknown', } : reason;
          }
          catch (error: unknown) {
            rl.debug(`could not ask Google Cloud why ${name} is gone after its command stream: ${caughtValueText(error,)}`,);
            goneReason = { kind: 'unknown', };
          }
        }
        return {
          code,
          detail: `the command stream ended with status ${String(code,)}`,
          kind: 'connection-lost',
          ...((goneReason === undefined) ? {} : { goneReason, }),
        };
      }
      return guestCommandOutcomeOf({
        code,
        detail: `gcloud compute ssh exited ${String(code,)}`,
      },);
    },
    guestFlushesDiskBeforeTemplateSave: true,
    templateBeforeCommand: true,
    templateIsStaged: true,
    validateName(name: string,): void {
      validateGcloudName(name,);
    },
  };
}

/**
 The process's Google Cloud `run-commit` port, with the probe's disk-weight
 answer.

 @example
 ```ts
 const port = gcloudRunCommitPort;
 ```
 */
export const gcloudRunCommitPort: RunCommitPort = createGcloudRunCommitPort();

/**
 One ordered Google Cloud attempt of the core for a direct `--backend gcloud`
 run, with the caller's floors and quota wait.

 @param create - create arguments from the run-commit command

 @returns the single Google Cloud attempt

 @example
 ```ts
 const attempt = gcloudRunCommitAttempt({ vcpus: 4 });
 ```
 */
export function gcloudRunCommitAttempt(create: RunCommitAttempt['create'],): RunCommitAttempt {
  return {
    create,
    port: createGcloudRunCommitPort(),
    provider: 'gcloud',
  };
}

//endregion Port
