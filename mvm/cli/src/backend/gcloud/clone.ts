/**
 Cloning a Google Cloud machine by snapshotting the source disk, creating a new
 instance from that snapshot in the source's zone, and deleting the temporary
 snapshot on the way out, including when the clone fails.

 The clone keeps the source machine's zone and, unless `MVM_GCLOUD_MACHINE_TYPE`
 names another type, its machine type and disk size. A source outside the
 configured zone list refuses plainly through the selected zones' listing.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { refuseNamedSizeOnClone, } from '../size-request.ts';
import {
  GCLOUD_CACHYOS_ACCOUNT_LABEL,
  GCLOUD_CACHYOS_GUEST_ACCOUNT,
  gcloudGuestAccountOf,
} from './cachyos-guest.ts';
import {
  GCLOUD_MACHINE_TYPE_ENV,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  validateGcloudName,
} from './config.ts';
import {
  gcloudCreateArgs,
  gcloudLabelsOf,
} from './create-arguments.ts';
import { readCreateAnswer, } from './create-answer.ts';
import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
} from './create-cleanup.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import {
  assertCreateSucceeded,
  cloneAttempt,
  deleteSnapshotQuietly,
  isCapacityAnswer,
  maskedCreateWords,
  snapshotLabels,
  snapshotNameOf,
} from './clone-parts.ts';
import { findGcloudMachine, } from './find-machine.ts';
import { gcloudOneCommandDeleteAfter, } from './one-command-end.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import { readyLine, } from '../../ready-line.ts';
import {
  resolveGcloudProject,
  runGcloud,
  type GcloudAnswer,
} from './runner.ts';
import { readGcloudPublicKey, } from './ssh-key.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Clone

/**
 Clones a Google Cloud machine by snapshotting the source disk and creating a
 new instance from the snapshot in the source's zone.

 @param destination - destination VM name without the mvm- prefix

 @param network - whether the guest gets a network device; a cloud instance has
 the provider's network interface, so `none` is refused here

 @param serverType - size named outright for the clone, which a clone refuses

 @param forOneCommand - whether the clone is made for one command, which then gets an end Google Cloud holds

 @param source - source VM name without the mvm- prefix

 @throws Error on an invalid name, a named size, a missing or ambiguous source,
 or a snapshot or instance creation that failed

 @example
 ```ts
 await gcloudClone({ destination: 'dev-02', source: 'dev-01' });
 ```
 */
export async function gcloudClone({
  destination,
  forOneCommand,
  network,
  serverType,
  source,
}: {
  readonly destination: string;
  readonly forOneCommand?: boolean;
  readonly network?: NetworkMode;
  readonly serverType?: string;
  readonly source: string;
},): Promise<void> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'gcloud',
    ...(network === undefined ? {} : { network, }),
  },);
  refuseNamedSizeOnClone({
    ...((serverType === undefined) ? {} : { serverType, }),
    words: GCLOUD_MACHINE_TYPE_ENV,
  },);
  validateGcloudName(destination,);
  validateGcloudName(source,);
  /**
   Logger scoped to this clone so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudClone.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for the source.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Source machine, resolved across the selected zones.
   */
  const sourceMachine = await findGcloudMachine({
    name: source,
    project,
    zones,
  },);
  /**
   Machine type the clone asks for: the environment override when set, else the
   source machine's own type, keeping its size by default.
   */
  const namedType = gcloudMachineTypeOverride();
  /**
   The override is only read when it names a type, which keeps the source's type
   otherwise.
   */
  const machineType = (namedType === '') ? sourceMachine.machineType : namedType;
  /**
   The clone attempt in the source's zone.
   */
  const attempt = cloneAttempt({
    machineType,
    source: sourceMachine,
  },);
  /**
   Full source and destination names.
   */
  const fullSource = `${VM_PREFIX}${source}`;
  /**
   Full destination name.
   */
  const fullDestination = `${VM_PREFIX}${destination}`;
  /**
   Host's public key placed in the destination's metadata.
   */
  const publicKey = await readGcloudPublicKey();
  /**
   Network route chosen by the owner's answer of 2026-12-19.
   */
  const route = gcloudNetworkRoute();
  /**
   Labels carried by the destination.
   */
  // A clone of a CachyOS machine keeps the label that names its login account.
  const labels = (gcloudGuestAccountOf(sourceMachine.labels,) === GCLOUD_CACHYOS_GUEST_ACCOUNT)
    ? `${gcloudLabelsOf(destination,)},${GCLOUD_CACHYOS_ACCOUNT_LABEL}`
    : gcloudLabelsOf(destination,);
  /**
   Name of the temporary snapshot this clone creates and deletes.
   */
  const snapshotName = snapshotNameOf(destination,);
  /**
   Gate that checks the source region's router and public NAT before any machine is made.
   */
  const iapNatGate = await createGcloudIapNatGate({
    project,
    rl,
    route,
  },);
  /**
   Answer to whether the source region has a router and public NAT on mvm's network.
   */
  const sourceRegionNetwork = await iapNatGate.ensureRegion(sourceMachine.region,);
  if (!sourceRegionNetwork.ok) {
    throw new Error(
      `leaving out ${sourceMachine.region}: the project's Cloud Router quota is full (${String(sourceRegionNetwork.used,)} of ${String(sourceRegionNetwork.limit,)} routers in use; ask Google for a higher quota), and a clone boots only in its source machine's region`,
    );
  }
  rl.info(`snapshotting ${source} to clone into ${destination}`,);
  /**
   What the snapshot create command answered.
   */
  const snapshotAnswer = await runGcloud({
    args: [
      'compute',
      'snapshots',
      'create',
      snapshotName,
      `--source-disk=${fullSource}`,
      `--source-disk-zone=${sourceMachine.zone}`,
      `--labels=${snapshotLabels()}`,
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
  },);
  if ((snapshotAnswer.timedOut) || ((snapshotAnswer.status !== undefined) && (snapshotAnswer.status !== 0))) {
    await deleteSnapshotQuietly({
      name: snapshotName,
      project,
      rl,
    },);
    /**
     The snapshot command's masked words.
     */
    const said = maskedCreateWords({
      answer: snapshotAnswer,
      project,
    },);
    throw new Error(
      `cloning ${source} into ${destination} failed while snapshotting ${fullSource}: ${
        snapshotAnswer.timedOut
          ? `the gcloud command did not finish before its ${String(GCLOUD_CREATE_TIMEOUT_MS,)}ms deadline`
          : `gcloud compute snapshots create exited ${String(snapshotAnswer.status,)}`
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
  /**
   Guard deleting the snapshot when this scope exits, so it never outlives the
   clone, including when the instance create fails.
   */
  await using _snapshotCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await deleteSnapshotQuietly({
        name: snapshotName,
        project,
        rl,
      },);
    },
  };
  /**
   The models tried in the source's zone, spot first and standard on a capacity
   refusal.
   */
  const models = [
    'SPOT',
    'STANDARD',
  ] as const;
  /**
   Outcomes of the model attempts, collected so no function-root `let` is needed.
   */
  const outcomes: { readonly made: boolean }[] = [];
  for (const model of models) {
    /**
     What the destination create command answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- spot first, standard in the same zone on a capacity refusal
    const answer = await runGcloud({
      args: gcloudCreateArgs({
        attempt,
        ...((forOneCommand === true) ? { deleteAfter: gcloudOneCommandDeleteAfter(), } : {}),
        fullName: fullDestination,
        labels,
        model,
        projectArgs: project.projectArgs,
        publicKey,
        route,
        snapshot: snapshotName,
      },),
      deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    },);
    if ((!answer.timedOut) && (answer.status === 0)) {
      try {
        assertCreateSucceeded({
          answer,
          project,
          readMachine: function readMachineOf(answerToRead: GcloudAnswer,) {
            return readCreateAnswer({
              answer: answerToRead,
              project,
            },);
          },
          what: `cloning ${source} into ${destination}`,
        },);
        outcomes.push({ made: true, },);
        break;
      }
      catch (error: unknown) {
        /**
         What discarding the unreadable answer's machine came to.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup before reporting the failure
        const outcome = await discardFailedGcloudCreate({
          fullName: fullDestination,
          project,
          rl,
          zones: [sourceMachine.zone,],
        },);
        throw new Error(
          `${caughtValueText(error,)}.${discardFailedCreateSentence({
            fullName: fullDestination,
            name: destination,
            outcome,
          },)}`,
          { cause: error },
        );
      }
    }
    if ((!answer.timedOut) && isCapacityAnswer(answer,)) {
      rl.info(`capacity refused ${fullDestination} in ${sourceMachine.zone} on ${model}; trying the next model in the same zone`,);
      continue;
    }
    /**
     What discarding the failed create's machine came to.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup before reporting the failure
    const outcome = await discardFailedGcloudCreate({
      fullName: fullDestination,
      project,
      rl,
      zones: [sourceMachine.zone,],
    },);
    try {
      assertCreateSucceeded({
        answer,
        project,
        readMachine: function readMachineOf(answerToRead: GcloudAnswer,) {
          return readCreateAnswer({
            answer: answerToRead,
            project,
          },);
        },
        what: `cloning ${source} into ${destination}`,
      },);
    }
    catch (error: unknown) {
      throw new Error(
        `${caughtValueText(error,)}.${discardFailedCreateSentence({
          fullName: fullDestination,
          name: destination,
          outcome,
        },)}`,
        { cause: error },
      );
    }
  }
  if (outcomes.length === 0) {
    throw new Error(
      `cloning ${source} into ${destination} failed: no provisioning model could create ${fullDestination} in ${sourceMachine.zone}`,
    );
  }
  rl.info(readyLine({
    backend: 'gcloud',
    clonedFrom: source,
    cloud: 'Google Cloud',
    machineType: attempt.machineType,
    name: destination,
    zone: sourceMachine.zone,
  },),);
}

//endregion Clone
