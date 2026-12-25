/**
 The Google Cloud port of the provider-neutral `run-commit` core: worktree
 template disks, a create that attaches the kept disk or prepares a fresh one,
 a root-started disk-weight scope for the guest command, a file pull that reads
 as root (`./run-commit-pull-file.ts`), and a destroy that keeps the template
 disk.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from '../run-commit/port.ts';
import type { CreatedMachine, } from '../types.ts';
import { validateGcloudName, } from './config.ts';
import { gcloudPullRunCommitFile, } from './run-commit-pull-file.ts';
import {
  GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
} from './run-commit-disk-weight.ts';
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
  RUN_COMMIT_TEMPLATE_LABEL,
  templateDiskNameOf,
} from './run-commit-templates.ts';
import { deleteSnapshotQuietly, } from './clone-parts.ts';
import {
  publishGcloudRunCommitTemplate,
  snapshotGcloudRunCommitDisk,
} from './run-commit-stage-template.ts';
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
  resolveGcloudTarget,
} from './target.ts';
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
    },): Promise<void> {
      /**
       Machine state recorded by this run's create.
       */
      const state = machines.get(machineName,);
      if (state === undefined) {
        throw new GcloudRunCommitFailureError({
          kind: 'outage',
          message: `no Google Cloud run-commit machine named ${machineName} was recorded, so the disk holds no snapshot of its setup for template ${templateName}`,
        },);
      }
      state.saving = (async function snapshotTheDiskNow(): Promise<void> {
        /**
         Snapshot holding the disk's state at this save point.
         */
        const snapshotName = await snapshotGcloudRunCommitDisk({
          diskName: state.diskName,
          project: state.project,
          templateName,
          zone: state.zone,
        },);
        if (state.snapshotName !== undefined) {
          await deleteSnapshotQuietly({
            name: state.snapshotName,
            project: state.project,
            rl,
          },);
        }
        state.snapshotName = snapshotName;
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
      if ((state?.snapshotName !== undefined) && templateSaved) {
        try {
          await publishGcloudRunCommitTemplate({
            ...((state.diskType === undefined) ? {} : { diskType: state.diskType, }),
            oldDiskName: state.diskName,
            project: state.project,
            rl,
            snapshotName: state.snapshotName,
            templateDiskName: state.templateDiskName ?? templateDiskNameOf(state.templateName,),
            templateName: state.templateName,
            zone: state.zone,
            zones: state.zones,
          },);
        }
        catch (error: unknown) {
          rl.info(`could not publish the run-commit template ${state.templateName}: ${String(error)}`,);
        }
      }
      else if (state?.snapshotName !== undefined) {
        await deleteSnapshotQuietly({
          name: state.snapshotName,
          project: state.project,
          rl,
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
      return (kind === 'capacity') || (kind === 'outage');
    },
    kind: 'gcloud',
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
      return await gcloudPullRunCommitFile({
        guestPath,
        name,
        project: machines.get(name,)
          ?.project
          .id
          ?? '',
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
       Template disks of this name.
       */
      const disks = (await listGcloudDisks({
        project,
        zones,
      },)).filter(function sameTemplate(disk,) {
        return (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] === templateName)
          && (disk.labels
            .mvm
            === 'true');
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
       Resolved machine and connection facts.
       */
      const target = await resolveGcloudTarget({ name, },);
      return await streamGcloudCommand({
        ioWeightAvailable,
        name,
        ...(signal === undefined ? {} : { signal, }),
        target,
        words,
      },);
    },
    async streamCommandOutcome({
      name,
      signal,
      words,
    },): Promise<GuestCommandOutcome> {
      /**
       Resolved machine and connection facts.
       */
      const target = await resolveGcloudTarget({ name, },);
      /**
       Exit status the streamed command reported.
       */
      const code = await streamGcloudCommand({
        ioWeightAvailable,
        name,
        ...(signal === undefined ? {} : { signal, }),
        target,
        words,
      },);
      return guestCommandOutcomeOf({
        code,
        detail: `gcloud compute ssh exited ${String(code,)}`,
      },);
    },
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
