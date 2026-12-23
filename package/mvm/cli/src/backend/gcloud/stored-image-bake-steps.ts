/**
 The Google Cloud calls one dev-tools image bake makes on its small spot
 machine: choosing its zone, creating it from the plain Ubuntu family, waiting
 for SSH, stopping it, and making the image from its stopped boot disk.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  DELETE_TIMEOUT_MS,
} from './config.ts';
import {
  GCLOUD_CREATE_TIMEOUT_MS,
} from './create-limits.ts';
import type { GcloudIapNatGate, } from './iap-nat-gate.ts';
import { passesIapNatGate, } from './iap-nat-gate-pass.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { regionOfZone, } from './record-fields.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import { waitForGcloudRunCommitSsh, } from './run-commit-ssh-ready.ts';
import {
  bakeImageCreateArgs,
  bakeInstanceCreateArgs,
  bakeInstanceStopArgs,
} from './stored-image-bake-arguments.ts';
import {
  bakeCommandFailure,
  throwIfAborted,
} from './stored-image-bake-failure.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

//region Zone

/**
 Chooses the zone one bake starts in, checking the IAP network gate when the
 backend takes the IAP route.

 @param gate - per-create network gate

 @param project - project the commands run in

 @param zones - ordered zones the bake may use

 @returns the first zone the gate allows

 @throws Error when no selected zone may hold a machine

 @example
 ```ts
 const zone = await chooseBakeZone({ gate, project, zones });
 ```
 */
export async function chooseBakeZone({
  gate,
  project,
  zones,
}: {
  readonly gate: GcloudIapNatGate;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<string> {
  /**
   Refusals the gate recorded for regions that may not hold a machine.
   */
  const refusals: string[] = [];
  for (const zone of zones) {
    /**
     Whether this zone's region runs the IAP router and NAT pair.
     */
    // oxlint-disable-next-line no-await-in-loop -- one zone checked at a time, stopping at the first that answers
    const allowed = await passesIapNatGate({
      gate,
      refusals,
      region: regionOfZone(zone,),
    },);
    if (allowed)
      return zone;
  }
  throw new Error(
    `no Google Cloud zone could hold the dev-tools image bake for project ${project.shortForm}: ${refusals.join('; ',)}`,
  );
}

//endregion Zone

//region Machine calls

/**
 Starts the small spot bake machine from the plain Ubuntu family and checks the
 create's answer.

 @param fullName - full bake machine name under mvm's prefix

 @param project - project the commands run in

 @param publicKey - trimmed host public key line the guest accepts

 @param route - network route the backend uses

 @param signal - abort signal that stops the command

 @param zone - zone the bake machine stands in

 @throws Error when the create fails or the bake is interrupted

 @example
 ```ts
 await createBakeMachine({ fullName, project, publicKey, route: 'iap-nat', signal, zone });
 ```
 */
export async function createBakeMachine({
  fullName,
  project,
  publicKey,
  route,
  signal,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly route: 'external-ip' | 'iap-nat';
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<void> {
  /**
   What `gcloud compute instances create` answered.
   */
  const answer = await runGcloud({
    args: bakeInstanceCreateArgs({
      fullName,
      project,
      publicKey,
      route,
      zone,
    },),
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'starting the bake machine',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer,
      project,
      what: 'starting the bake machine',
    },),);
  }
}

/**
 Waits until the bake machine answers SSH and answers the resolved machine.

 @param fullName - full bake machine name

 @param rl - logger the wait reports through

 @param signal - abort signal that stops the wait

 @returns the target the guest commands use

 @throws Error when SSH is not ready or the bake is interrupted

 @example
 ```ts
 const target = await waitForBakeMachine({ fullName, rl, signal });
 ```
 */
export async function waitForBakeMachine({
  fullName,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
},): Promise<GcloudTarget> {
  /**
   Machine name without mvm's prefix.
   */
  const name = fullName.slice(VM_PREFIX.length,);
  await waitForGcloudRunCommitSsh({
    name,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'waiting for SSH',
  },);
  return await resolveGcloudTarget({ name, },);
}

/**
 Stops the bake machine before an image is made from its boot disk.

 @param fullName - full bake machine name

 @param project - project the commands run in

 @param rl - logger

 @param signal - abort signal that stops the command

 @param zone - zone the bake machine stands in

 @throws Error when the stop fails or the bake is interrupted

 @example
 ```ts
 await stopBakeMachine({ fullName, project, rl, signal, zone });
 ```
 */
export async function stopBakeMachine({
  fullName,
  project,
  rl,
  signal,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<void> {
  rl.info(`stopping the bake machine ${fullName} before making its image`,);
  /**
   What `gcloud compute instances stop` answered.
   */
  const answer = await runGcloud({
    args: bakeInstanceStopArgs({
      fullName,
      project,
      zone,
    },),
    deadlineMs: DELETE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'stopping the bake machine',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer,
      project,
      what: 'stopping the bake machine',
    },),);
  }
}

/**
 Makes the dev-tools image from the bake machine's stopped boot disk.

 @param fullName - full bake machine name, which is also its boot disk name

 @param imageName - image name to create

 @param labels - comma-separated image labels carrying mvm's label, time and digest

 @param project - project the commands run in

 @param rl - logger

 @param signal - abort signal that stops the command

 @param zone - zone the source disk stands in

 @throws Error when the image create fails or the bake is interrupted

 @example
 ```ts
 await createBakeImage({ fullName, imageName, labels, project, rl, signal, zone });
 ```
 */
export async function createBakeImage({
  fullName,
  imageName,
  labels,
  project,
  rl,
  signal,
  zone,
}: {
  readonly fullName: string;
  readonly imageName: string;
  readonly labels: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<void> {
  rl.info(`making the dev-tools image ${imageName} from ${fullName}'s stopped boot disk`,);
  /**
   What `gcloud compute images create` answered.
   */
  const answer = await runGcloud({
    args: bakeImageCreateArgs({
      imageName,
      labels,
      project,
      sourceDiskName: fullName,
      zone,
    },),
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'making the image',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer,
      project,
      what: 'making the dev-tools image',
    },),);
  }
}

//endregion Machine calls
