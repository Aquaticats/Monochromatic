/**
 Getting an instance up and reachable: the size and image choice, the region
 fallback, and the wait until SSH answers as the account the image itself names.

 A create makes nothing until the whole resolution has answered: the region
 fallback, the flavor list and the hourly prices are read, the size and the image
 are chosen, and only then is the key ensured and the instance created. So a
 region that can give nothing is walked past before any request that would create
 something or leave a key behind, and a refusal leaves the project as it was.
 Everything after the create runs under one guard: if it fails, the instance is
 deleted before the failure is reported.

 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { SizeRequest, } from '../size-request.ts';
import {
  describePlannedMachine,
  makePlannedMachine,
  planOvhCreate,
} from './create-plan.ts';
import { failedProvisionError, } from './discarding.ts';
import {
  assertNameIsNotDeleting,
  instanceImageUser,
  instanceLoginUser,
  publicIpv4,
  waitUntilRunning,
} from './instances.ts';
import { ensureSshKeyId, } from './ssh-key.ts';
import { waitForSsh, } from './ssh.ts';
import type {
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
 
 @returns the instance as OVHcloud answers the create, and the line naming the size it was made with
 
 @throws Error when a size is named beside a floor, when no region has a flavor in stock or a size that fits, or when the image matches nothing
 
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
  readonly overrideFlag: string | undefined;
  readonly rl: Logger;
  readonly request: SizeRequest;
  readonly serverType?: string;
},): Promise<{
  readonly instance: OvhInstance;
  readonly sizeLine: string;
}> {
  /**
   Full instance name including the mvm- prefix.
   */
  const fullName = `${VM_PREFIX}${name}`;
  await assertNameIsNotDeleting({ name, },);
  /**
   Everything this create would make, read before anything exists: the region, the
   size, its price and the image it boots.
   */
  const plan = await planOvhCreate({
    overrideFlag,
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },);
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
  rl.info(sizeLine,);
  rl.info(
    `creating ${fullName} (flavor ${taken.flavor
      .name}, image ${taken.image
        .name}) in ${plan.region}`,
  );
  /**
   Key identifier injected into the instance so SSH can connect afterwards,
   ensured only once a size and an image have been chosen.
   */
  const sshKeyId = await ensureSshKeyId();
  /**
   Instance OVHcloud created; from here on a failure has to delete it.
   */
  const instance = await makePlannedMachine({
    candidate: taken,
    name: fullName,
    region: plan.region,
    sshKeyId,
  },);
  return {
    instance,
    sizeLine,
  };
}

//endregion Provisioning



//region Reaching

/**
 Waits until an instance runs, then until SSH answers on it.
 
 @param instance - instance just created
 
 @param name - VM name without the mvm- prefix, for messages
 
 @param rl - logger for progress
 
 @returns where the instance answers and as whom
 
 @throws Error when the instance fails, never runs, or never answers SSH
 
 @example
 ```ts
 const target = await awaitReachable({ instance, name: 'dev-01', rl });
 ```
 */
async function awaitReachable({
  instance,
  name,
  rl,
}: {
  readonly instance: OvhInstance;
  readonly name: string;
  readonly rl: Logger;
},): Promise<SshTarget> {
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
  /**
   Account the image itself names, never assumed to be `root`.
   */
  const user = await instanceLoginUser({ instance: running, },);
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
 Reaches a freshly created instance, deleting it when that fails.
 
 @param instance - instance just created
 
 @param name - VM name without the mvm- prefix
 
 @param rl - logger for progress
 
 @returns where the instance answers and as whom
 
 @throws Error from {@link failedProvisionError} when the instance cannot be reached
 
 @example
 ```ts
 const target = await reachOrDiscard({ instance, name: 'dev-01', rl });
 ```
 */
export async function reachOrDiscard({
  instance,
  name,
  rl,
}: {
  readonly instance: OvhInstance;
  readonly name: string;
  readonly rl: Logger;
},): Promise<SshTarget> {
  try {
    return await awaitReachable({
      instance,
      name,
      rl,
    },);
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
