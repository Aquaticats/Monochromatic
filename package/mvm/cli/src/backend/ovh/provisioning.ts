/**
 Getting an instance up and reachable: the size and image choice, the region
 fallback, and the wait until SSH answers as the account the image itself names.

 A create makes nothing until a whole region has answered: its quota, its flavor
 list, the hourly prices and the image are read, and the size is chosen, all
 before the key is ensured and the instance requested. So a region that can give
 nothing, or whose quota cannot hold the size, is walked past before any request
 that would create something or leave a key behind.

 A region whose quota was taken by another run between that read and the create
 is one OVHcloud refuses; the walk carries on to the next region, and a walk that
 makes no machine at all deletes the key it uploaded, so a refused create leaves
 the project as it found it. Everything after a create runs under one guard: if it
 fails, the instance is deleted before the failure is reported.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { SizeRequest, } from '../size-request.ts';
import { NO_PRICE, } from './catalog-prices.ts';
import {
  describePlannedMachine,
  makePlannedMachine,
  noRegionCanGiveMessage,
  planOfStep,
  walkCreateRegions,
  type OvhCreateResolution,
  type OvhRegionStep,
} from './create-plan.ts';
import {
  failedProvisionError,
  safeDeleteUploadedKey,
} from './discarding.ts';
import {
  assertNameIsFree,
  instanceImageUser,
  instanceLoginUser,
  publicIpv4,
  waitUntilRunning,
} from './instances.ts';
import { openKvmForTheLoginAccount, } from './kvm-for-the-login-account.ts';
import { quotaRefusal, } from './quota-refusal.ts';
import {
  ensureSshKeyId,
  type EnsuredSshKey,
} from './ssh-key.ts';
import { waitForSsh, } from './ssh.ts';
import type {
  OvhImage,
  OvhInstance,
} from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 Where an SSH client reaches an instance, and as whom.
 */
export type SshTarget = {
  readonly ip: string;
  readonly user: string;
};

//endregion Shapes

//region Provisioning

/**
 Creates an instance in the first region of the fallback list that can give the
 size asked for, which without a number is the smallest in-stock size of a family
 mvm picks without being told one.
 
 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series, or omitted
 
 @param name - VM name without the mvm- prefix
 
 @param overrideFlag - the option the calling command parses to name a size
 outright, or omitted when it parses none
 
 @param request - the floors the caller set
 
 @param rl - logger for progress, the price read and skipped regions
 
 @param serverType - per-invocation flavor name or identifier, or omitted
 
 @returns the instance as OVHcloud answers the create, the region it stands in,
 the image it asked OVHcloud to boot, and the line naming the size it was made
 with
 
 @throws Error when a size is named beside a floor, when no region has room for what was asked, a flavor in stock or a size that fits, or when the image matches nothing
 
 @example
 ```ts
 const { instance, sizeLine } = await provisionInstance({ name: 'dev-01', request: {}, rl });
 ```
 */
export async function provisionInstance({
  image,
  location,
  name,
  overrideFlag,
  request,
  rl,
  serverType,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly name: string;
  readonly overrideFlag?: string;
  readonly rl: Logger;
  readonly request: SizeRequest;
  readonly serverType?: string;
},): Promise<{
  readonly image: OvhImage;
  readonly instance: OvhInstance;
  readonly currency: string;
  readonly flavor: {
    readonly name: string;
    readonly ram: number;
    readonly vcpus: number;
    readonly price?: number
  };
  readonly region: string;
  readonly sizeLine: string;
}> {
  /**
   Full instance name including the mvm- prefix.
   */
  const fullName = `${VM_PREFIX}${name}`;
  await assertNameIsFree({ name, },);
  /**
   Regions the walk found no room in, and regions whose create OVHcloud refused
   for the quota, in the order the walk met them, for the refusal when no region
   gives the machine.
   */
  const refusals: Extract<OvhRegionStep, { readonly kind: 'refused'; }>[] = [];
  /**
   The keys this walk ensured, which is one once a region can hold a machine: one
   key serves every region, and a walk that creates no machine deletes the key it
   uploaded so the project is as it was found.
   */
  const keys: EnsuredSshKey[] = [];
  for await (const step of walkCreateRegions({
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },)) {
    if (step.kind === 'refused') {
      refusals.push(step,);
      continue;
    }
    /**
     Everything this region would make: the size, its price and the image it boots.
     */
    const plan = planOfStep({ step, },);
    /**
     The machine the plan takes, which is the first it would try.
     */
    const [taken,] = plan.candidates;
    /**
     The line naming the size, its numbers and what an hour of it costs, which the
     list command and the answer an MCP caller gets both carry.
     */
    const sizeLine = describePlannedMachine({
      candidate: taken,
      plan,
    },);
    // One line says what was chosen and where it will stand, so a create that
    // walked over other regions says which one took it without a reader joining
    // two lines.
    rl.info(
      `${sizeLine}; the first region whose quota holds it is ${plan.region}`,
    );
    rl.info(
      `creating ${fullName} (flavor ${taken.flavor
        .name}, image ${taken.image
          .name}) in ${plan.region}`,
    );
    /**
     The key an earlier region of this walk ensured, which is none until a region
     can hold the machine.
     */
    const [ensured,] = keys;
    /**
     The project's key, ensured only once a size with room and its image are
     known; one key serves every region, so it is uploaded once per walk.
     */
    const key = ensured ?? await ensureSshKeyId();
    if (ensured === undefined) {
      keys.push(key,);
    }
    try {
      /**
       Instance OVHcloud created; from here on a failure has to delete it.
       */
      const instance = await makePlannedMachine({
        candidate: taken,
        name: fullName,
        region: plan.region,
        sshKeyId: key.id,
      },);
      return {
        currency: plan.currency,
        flavor: {
          name: taken.flavor
            .name,
          ...((taken.price === NO_PRICE) ? {} : { price: taken.price, }),
          ram: taken.flavor
            .ram,
          vcpus: taken.flavor
            .vcpus,
        },
        image: taken.image,
        instance,
        region: plan.region,
        sizeLine,
      };
    }
    catch (error: unknown) {
      if (!quotaRefusal({ error, },)) {
        throw error;
      }
      rl.info(
        `OVHcloud refused the create in ${plan.region} for its quota (${caughtValueText(error,)}); trying the next region`,
      );
      refusals.push({
        kind: 'refused',
        line: caughtValueText(error,),
        region: plan.region,
        resolution: step.resolution,
        why: 'room',
      },);
    }
  }
  /**
   The first region the walk refused, which carries what every step of the walk
   shared; a walk over no region at all is one this build does not expect.
   */
  const [firstRefusal,] = refusals;
  if (firstRefusal === undefined) {
    throw new Error('the region walk yielded no region at all, which this build does not expect',);
  }
  /**
   The key this walk ensured, which is none when no region could hold a machine.
   */
  const [ensured,] = keys;
  if ((ensured !== undefined) && ensured.uploaded) {
    await safeDeleteUploadedKey({
      keyId: ensured.id,
      rl,
    },);
  }
  throw new Error(noRegionCanGiveMessage({
    resolution: firstRefusal.resolution,
    steps: refusals,
  },),);
}

//endregion Provisioning



//region Reaching

/**
 Waits until an instance runs, then until SSH answers on it.
 
 The account is the one the image mvm asked OVHcloud to boot names, which the
 create holds before it makes anything, and never the running body's own: an
 instance body that names no image sends a reader to the project's image list,
 which is the state issue 6889 records.
 
 @param image - image the create asked OVHcloud to boot, whose `user` is the account
 
 @param instance - instance just created
 
 @param name - VM name without the mvm- prefix, for messages
 
 @param rl - logger for progress
 
 @returns where the instance answers and as whom
 
 @throws Error when the image names no login account, before any wait, or when
 the instance fails, never runs, or never answers SSH
 
 @example
 ```ts
 const target = await awaitReachable({ image, instance, name: 'dev-01', rl });
 ```
 */
async function awaitReachable({
  image,
  instance,
  name,
  rl,
}: {
  readonly image: OvhImage;
  readonly instance: OvhInstance;
  readonly name: string;
  readonly rl: Logger;
},): Promise<SshTarget> {
  /**
   Account the image mvm asked for names, never assumed to be `root`.
   */
  const { user } = image;
  if (user === '') {
    throw new Error(
      `the image ${image.name} that mvm asked OVHcloud to boot on instance ${instance.name} names no login account to connect with, so mvm cannot know who to connect as; set --image to another image`,
    );
  }
  /**
   Instance as it stands once OVHcloud reports it running.
   */
  const running = await waitUntilRunning({
    instanceId: instance.id,
    name,
  },);
  /**
   Public IPv4 an SSH client reaches it on.
   */
  const ip = publicIpv4({ instance: running, },);
  rl.info(`instance ${name} is running at ${ip}; waiting for SSH as ${user}`,);
  await waitForSsh({
    ip,
    user,
  },);
  return {
    ip,
    user,
  };
}

/**
 Reaches a freshly created instance and makes it meet the job's needs, deleting it
 when either fails.
 
 @param image - image the create asked OVHcloud to boot, whose `user` is the account
 
 @param instance - instance just created
 
 @param name - VM name without the mvm- prefix
 
 @param needs - needs the job declared, or omitted
 
 @param rl - logger for progress
 
 @returns where the instance answers and as whom
 
 @throws Error from {@link failedProvisionError} when the instance cannot be
 reached or does not meet a need
 
 @example
 ```ts
 const target = await reachOrDiscard({ image, instance, name: 'dev-01', rl });
 ```
 */
export async function reachOrDiscard({
  image,
  instance,
  name,
  needs = [],
  rl,
}: {
  readonly image: OvhImage;
  readonly instance: OvhInstance;
  readonly name: string;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly rl: Logger;
},): Promise<SshTarget> {
  try {
    /**
     Where the instance answers and as whom.
     */
    const target = await awaitReachable({
      image,
      instance,
      name,
      rl,
    },);
    if (needs.includes('kvm',))
      await openKvmForTheLoginAccount(target,);
    return target;
  }
  catch (error: unknown) {
    throw await failedProvisionError({
      failure: error,
      instance,
      name,
      rl,
    },);
  }
}

/**
 The account to log in as on a clone: the new instance's own image when it names
 one, else the source's, since a snapshot boots the source's operating system.
 
 @param instance - the instance booted from the snapshot
 
 @param source - the instance that was snapshotted
 
 @returns the login account
 
 @throws Error when neither image names one
 
 @example
 ```ts
 const user = await cloneLoginUser({ instance: created, source });
 ```
 */
async function cloneLoginUser({
  instance,
  source,
}: {
  readonly instance: OvhInstance;
  readonly source: OvhInstance;
},): Promise<string> {
  /**
   Account the snapshot image names, when it names one.
   */
  const fromSnapshot = await instanceImageUser({ instance, },);
  if (fromSnapshot !== '') {
    return fromSnapshot;
  }
  return instanceLoginUser({ instance: source, },);
}

/**
 Reaches a freshly created clone, deleting the clone when that fails. The
 snapshot is removed by the scope guard in the clone, whatever happens here.
 
 @param created - instance booted from the snapshot
 
 @param destination - VM name without the mvm- prefix
 
 @param rl - logger for progress
 
 @param source - instance that was snapshotted
 
 @returns where the clone answers and as whom
 
 @throws Error from {@link failedProvisionError} when the clone cannot be reached
 
 @example
 ```ts
 const target = await reachClone({ created, destination: 'dev-02', rl, source });
 ```
 */
export async function reachClone({
  created,
  destination,
  rl,
  source,
}: {
  readonly created: OvhInstance;
  readonly destination: string;
  readonly rl: Logger;
  readonly source: OvhInstance;
},): Promise<SshTarget> {
  try {
    /**
     Clone as it stands once OVHcloud reports it running.
     */
    const running = await waitUntilRunning({
      instanceId: created.id,
      name: destination,
    },);
    /**
     Public IPv4 of the running clone.
     */
    const ip = publicIpv4({ instance: running, },);
    /**
     Account the clone's own image, or the source's, names.
     */
    const user = await cloneLoginUser({
      instance: running,
      source,
    },);
    await waitForSsh({
      ip,
      user,
    },);
    return {
      ip,
      user,
    };
  }
  catch (error: unknown) {
    throw await failedProvisionError({
      failure: error,
      instance: created,
      name: destination,
      rl,
    },);
  }
}

//endregion Reaching
