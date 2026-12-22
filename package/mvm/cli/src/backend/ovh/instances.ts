/**
 Reading and waiting on the instances of the one project.

 Every read here is scoped twice: to the project the credentials name, and to
 the instances whose name carries mvm's prefix. The schema gives an instance no
 label, so the prefix is the only ownership mark available, and it is applied
 before anything is listed, connected to, or deleted.

 The wait that ends an accepted delete lives in `./delete-wait.ts`: it reads the
 same listing, and a read the provider cannot answer it repeats rather than
 passing on, and it answers the listing that let the machines go, which is what
 says whether another machine still holds a deleted machine's name. The two waits
 here, over one machine and over one image, read a failure the same way, through
 `./repeatable-reads.ts`: a read that failed for a moment is read again inside
 their own bound, and only a refusal ends them.

 A command that resolves a machine by this listing makes one read of it, not a
 wait, and `./resolving-reads.ts` states what that read does: it is sent again by
 the same statuses, three reads at most, and only a refusal ends the command at
 once. Every resolving read of the listing goes through
 {@link listInstancesForResolution}, so a command that resolves a machine, reports
 the listing, or asks whether a name is free reads it the same way.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import {
  getImage,
  listInstances,
  namesNoImage,
} from './api-resources.ts';
import {
  baseVmInfo,
  incompleteInstanceListingError,
  isReadableInstanceNameAndStatus,
  partitionInstanceRows,
} from './instance-rows.ts';
import {
  readForResolution,
  RESOLVING_READ_ATTEMPTS,
} from './resolving-reads.ts';
import {
  type OvhInstance,
  IPV4_VERSION,
  INSTANCE_DELETED_STATUS,
  INSTANCE_DELETING_STATUS,
  PUBLIC_IP_TYPE,
} from './types.ts';

export {
  runningTimeoutMessage,
  snapshotTimeoutMessage,
  waitForSnapshotReady,
  waitUntilRunning,
} from './instance-waits.ts';

//region Reading the listing for a command

/**
 Reads the project's instance listing once for a command that resolves a machine
 by it, sending the read again inside `./resolving-reads.ts`'s bound when the
 provider gave no answer, and ending with that module's sentence when the bound
 passes.

 Every command that finds a machine by name reads the listing here: `exec`,
 `push`, `pull` and `shell` through {@link findMvmInstance}, `create` and `clone`
 through {@link assertNameIsFree}, `list` and `destroy --all` through
 {@link listMvmInstances}, and `destroy` through its own read in
 `./destroy-and-list.ts`. The read changes nothing at the provider, which is what
 makes sending it again safe: only {@link RESOLVING_READ_ATTEMPTS} reads of one
 listing can ever be sent, and no request that creates, deletes or copies anything
 is made from this module at all.

 @returns every instance of the project, as the first read that answered found it

 @throws Error from `./resolving-reads.ts`'s sentence when no read answered named
 every failed read

 @throws {@link OvhApiError} when the provider refused the read as a wrong
 request, which is never sent again

 @example
 ```ts
 const instances = await listInstancesForResolution();
 ```
 */
export function listInstancesForResolution(): Promise<readonly OvhInstance[]> {
  return readForResolution({
    read: listInstances,
    subject: "the project's listing",
  },);
}

/**
 Reads the project's instance listing once and splits its raw rows into readable
 instances and a count of rows this backend cannot read.

 Display callers build their verified rows from this and throw
 {@link IncompleteListingError} when any row was unreadable, so one broken row
 never discards its neighbours. Evidence callers refuse the listing instead.

 @returns readable rows in OVHcloud's order and how many raw rows were dropped

 @throws Error from {@link readForResolution} when no read answered

 @throws {@link OvhApiError} when the provider refused the read as a wrong request

 @example
 ```ts
 const listing = await readVerifiedInstanceListing();
 ```
 */
export async function readVerifiedInstanceListing(): Promise<{
  readonly readable: readonly OvhInstance[];
  readonly unreadableCount: number;
}> {
  return partitionInstanceRows({
    instances: await listInstancesForResolution(),
  },);
}

//endregion Reading the listing for a command

//region Ownership

/**
 Keeps the instances mvm owns: those whose name carries {@link VM_PREFIX} and
 that the project has not deleted.
 Everything else in the project belongs to someone else and is never listed,
 connected to, or deleted.
 An instance the project lists as {@link INSTANCE_DELETED_STATUS} is gone:
 counting it would report a machine that runs nowhere, and matching it would
 make a name ambiguous as soon as a new machine takes it.
 An instance the project lists as {@link INSTANCE_DELETING_STATUS} is not gone:
 it is still billed, so it stays one of mvm's machines, it counts against any
 limit on how many run at once, and a lookup by its name matches it.
 
 @param instances - every instance of the project
 
 @returns the instances whose name starts with the prefix and that still exist
 
 @example
 ```ts
 mvmInstances({ instances }); // drops 'web-1' from a project that also holds it
 ```
 */
export function mvmInstances({
  instances,
}: {
  readonly instances: readonly OvhInstance[];
},): readonly OvhInstance[] {
  return instances.filter(function ownedAndNotDeleted(instance,) {
    return isReadableInstanceNameAndStatus(instance,)
      && (instance.status !== INSTANCE_DELETED_STATUS)
      && instance.name
        .startsWith(VM_PREFIX,);
  },);
}

/**
 The display rows of the verified instances mvm owns, without their sizes.
 
 @param instances - verified instances from one listing read
 
 @returns owned rows in listing order
 
 @example
 ```ts
 ownedVmInfos({ instances });
 ```
 */
function ownedVmInfos({
  instances,
}: {
  readonly instances: readonly OvhInstance[];
},): readonly VmInfo[] {
  return mvmInstances({ instances, },)
    .map(function toBaseRow(instance,) {
      return baseVmInfo({ instance, },);
    },);
}

/**
 Reads a complete listing for a caller that needs evidence rather than display
 rows, refusing a partial inventory so a missing row cannot change a name, create,
 cleanup or delete decision.
 
 @returns every readable instance of the project, in OVHcloud's order

 @throws {@link IncompleteListingError} when the listing held an unreadable row

 @throws Error from {@link listInstancesForResolution} when no read answered

 @example
 ```ts
 const instances = await readCompleteInstanceListing();
 ```
 */
export async function readCompleteInstanceListing(): Promise<readonly OvhInstance[]> {
  /**
   Readable rows and how many raw rows were unreadable.
   */
  const listing = await readVerifiedInstanceListing();
  if (listing.unreadableCount > 0) {
    throw incompleteInstanceListingError({
      failedFlavorRegionCount: 0,
      machines: ownedVmInfos({ instances: listing.readable, },),
      unreadableRowCount: listing.unreadableCount,
    },);
  }
  return listing.readable;
}

/**
 The mvm-owned instances a project's listing holds under one name.

 The name is matched against the prefixed full name exactly, and the listing is
 scoped the way every read of this module scopes it: an instance whose name does
 not carry {@link VM_PREFIX} is not mvm's, and one the project lists as
 {@link INSTANCE_DELETED_STATUS} is gone, so neither holds this name.

 @param instances - every instance of the project

 @param name - VM name without the mvm- prefix

 @returns the machines of that name, in the listing's order

 @example
 ```ts
 mvmNamedIn({ instances, name: 'dev-01' }); // the project's machines named mvm-dev-01
 ```
 */
export function mvmNamedIn({
  instances,
  name,
}: {
  readonly instances: readonly OvhInstance[];
  readonly name: string;
},): readonly OvhInstance[] {
  /**
   Full instance name; the exact match target.
   */
  const fullName = `${VM_PREFIX}${name}`;
  return mvmInstances({ instances, },)
    .filter(function exactName(instance,) {
      return instance.name === fullName;
    },);
}

/**
 The mvm-owned instances whose unprefixed name is exactly `name`.

 The filter is applied twice: the listing is scoped to the tool's prefix, and the
 name must match the prefixed form exactly, so an instance another project owns
 is never resolved. A destroy reads this rather than one instance, because an
 instance that is already gone is not a failure of the destroy: what this host
 kept under that name is what the destroy came to end.

 A name more than one machine holds is refused with each machine's identifier and
 the status the listing gave it, because a person who meets that refusal needs both
 to tell the machines apart and to name one of them to a destroy.

 @param name - VM name without the mvm- prefix

 @returns the matching instances, empty when the project holds no instance of that
 name

 @throws Error when more than one instance has that name

 @example
 ```ts
 const matches = await mvmInstancesNamed({ name: 'dev-01' });
 ```
 */
export async function mvmInstancesNamed({
  name,
}: {
  readonly name: string;
},): Promise<readonly OvhInstance[]> {
  /**
   Owned instances whose name is exactly the full name.
   */
  const matches = mvmNamedIn({
    instances: await readCompleteInstanceListing(),
    name,
  },);
  if (matches.length > 1) {
    throw new Error(
      `ambiguous: ${String(matches.length,)} mvm-managed OVHcloud instances named ${name} (${
        matches.map(function identifierAndStatus(instance,) {
          return `${instance.id} as ${instance.status}`;
        },)
          .join(', ',)
      }): end one by its identifier with mvm --backend ovh destroy --by id <identifier>, or end every machine of that name with mvm --backend ovh destroy --by name ${name}.`,
    );
  }
  return matches;
}

/**
 Resolves one mvm-owned instance by its unprefixed name.
 
 @param name - VM name without the mvm- prefix
 
 @returns the single matching instance
 
 @throws Error when no instance, or more than one, has that name
 
 @example
 ```ts
 const instance = await findMvmInstance({ name: 'dev-01' });
 ```
 */
export async function findMvmInstance({
  name,
}: {
  readonly name: string;
},): Promise<OvhInstance> {
  /**
   The single owned instance of that name, which the guard below proves is there.
   */
  const [match,] = await mvmInstancesNamed({ name, },);
  if (match === undefined) {
    throw new Error(`no mvm-managed OVHcloud instance named ${name}`,);
  }
  return match;
}

/**
 Lists the instances mvm owns.
 
 @returns the owned instances, in OVHcloud's order
 
 @example
 ```ts
 const owned = await listMvmInstances();
 ```
 */
export async function listMvmInstances(): Promise<readonly OvhInstance[]> {
  return mvmInstances({ instances: await readCompleteInstanceListing(), },);
}

/**
 Refuses an instance the project is still deleting.

 A machine under {@link INSTANCE_DELETING_STATUS} still bills and still answers
 this backend's listing, so every lookup by name matches it; reaching it over
 SSH cannot work, so the operations that would reach it say why instead.
 
 @param instance - instance the lookup resolved
 
 @param name - VM name without the mvm- prefix, named in the message
 
 @throws Error when the project lists the instance as deleting
 
 @example
 ```ts
 assertNotDeleting({ instance, name: 'dev-01' });
 ```
 */
export function assertNotDeleting({
  instance,
  name,
}: {
  readonly instance: OvhInstance;
  readonly name: string;
},): void {
  if (instance.status !== INSTANCE_DELETING_STATUS) {
    return;
  }
  throw new Error(
    `instance ${name} is being deleted: OVHcloud lists it as ${instance.status}, so there is nothing to connect to and nothing to run a command in. Check the listing with mvm --backend ovh list, and mvm --backend ovh destroy ${name} waits until the project stops listing it.`,
  );
}

/**
 Refuses a name a listed machine holds.

 OVHcloud does not make an instance name unique, so a create or a clone under a
 name the project already lists would leave two machines whose names mvm cannot
 tell apart, and every later lookup by that name would refuse as ambiguous. The
 two settings that create a machine, create and clone, ask this first, before
 anything is read that could make a machine bill.

 A machine under {@link INSTANCE_DELETING_STATUS} is refused because it still
 bills and still answers the listing; a machine under any other status the schema
 names is refused because it is a machine of that name just the same. Only an
 instance the project lists as {@link INSTANCE_DELETED_STATUS} holds nothing, so
 a name it carries is free again.

 @param name - VM name without the mvm- prefix

 @throws Error from {@link nameHeldMessage} when the project lists a machine of
 that name

 @example
 ```ts
 await assertNameIsFree({ name: 'dev-01' });
 ```
 */
export async function assertNameIsFree({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   The listed machines holding that name, in the listing's order.
   */
  const held = mvmNamedIn({
    instances: await readCompleteInstanceListing(),
    name,
  },);
  if (held.length === 0) {
    return;
  }
  throw new Error(nameHeldMessage({
    held,
    name,
  },),);
}

/**
 Says why a name cannot be created under, in the words a person reads.

 One sentence, naming the machine's name as the person typed it and the name the
 listing gives it, the status the listing gave, and the command that ends it. A
 name the project still lists as {@link INSTANCE_DELETING_STATUS} is said the way
 the destroy's own refusal says it, so a person who meets either sentence
 recognises the other. A name more than one machine holds is said with the
 statuses of all of them and the commands that end them, because `destroy` reads a
 name as every machine the listing holds under it, while `destroy --by id` reads
 one identifier as the one machine OVHcloud numbers that way.

 @param held - the listed machines holding the name, in the listing's order

 @param name - VM name without the mvm- prefix

 @returns the sentence the refusal throws

 @throws Error when no machine holds the name, which is no refusal at all

 @example
 ```ts
 nameHeldMessage({ held, name: 'dev-01' });
 ```
 */
export function nameHeldMessage({
  held,
  name,
}: {
  readonly held: readonly OvhInstance[];
  readonly name: string;
},): string {
  /**
   Full instance name, the one the listing carries.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   The one machine holding the name, and every machine after it.
   */
  const [first, ...others] = held;
  if (first === undefined) {
    throw new Error('no machine holds this name, so there is no sentence to say about one',);
  }
  if (others.length > 0) {
    /**
     Statuses the listing gave those machines, each said once, in the listing's order.
     */
    const statuses = [...new Set(held.map(function statusOf(instance,) {
      return instance.status;
    },),),];
    return `OVHcloud lists ${String(held.length,)} instances named ${fullName} as ${statuses.join(', ',)}, and OVHcloud bills each until it is deleted, so end every machine of that name with mvm --backend ovh destroy --by name ${name}, or one of them by its identifier with mvm --backend ovh destroy --by id <identifier>: every other command that finds a machine by name refuses a name more than one machine holds.`;
  }
  if (first.status === INSTANCE_DELETING_STATUS) {
    return `OVHcloud is still deleting ${fullName}: the project lists it as ${first.status}, and OVHcloud bills an instance until it is deleted, so wait for it to leave the listing (mvm --backend ovh list) or delete it again with mvm --backend ovh destroy ${name} before creating another machine with that name.`;
  }
  return `OVHcloud already lists ${fullName} as ${first.status}, and OVHcloud bills an instance until it is deleted, so a second machine called ${name} would leave two machines of that name, and exec, push, pull, shell and a clone's source would refuse that name until one of them is gone: end that machine with mvm --backend ovh destroy ${name}.`;
}

//endregion Ownership

//region Addresses

/**
 The public IPv4 of an instance, the address an SSH client reaches it on.
 
 @param instance - instance whose addresses are read
 
 @returns the public IPv4 address
 
 @throws Error when the instance has no public IPv4, naming what it does have
 
 @example
 ```ts
 const ip = publicIpv4({ instance });
 ```
 */
export function publicIpv4({
  instance,
}: {
  readonly instance: OvhInstance;
},): string {
  /**
   Public IPv4 the instance holds, when the API reports one.
   */
  const address = instance.ipAddresses
    .find(function isPublicIpv4(candidate,) {
      return (candidate.version === IPV4_VERSION) && (candidate.type === PUBLIC_IP_TYPE);
    },);
  if (address === undefined) {
    throw new Error(
      `instance ${instance.name} has no public IPv4 address (it reports ${
        instance.ipAddresses
          .map(function describe(candidate,) {
            return `v${String(candidate.version,)} ${candidate.type} ${candidate.ip}`;
          },)
          .join(', ',)
          || 'none'
      })`,
    );
  }
  return address.ip;
}

/**
 The account an SSH client logs in as on an instance, read from its image.
 
 An instance whose body names no image and no identifier at all names no image:
 asking for that empty identifier would ask for the project's whole image list,
 so this answers `''` without a request, which is the same answer a carried image
 with no `user` gives.
 
 @param instance - instance whose image is read
 
 @returns the image's `user`, `''` when the image names none or the instance
 names no image
 
 @example
 ```ts
 const user = await instanceImageUser({ instance }); // 'ubuntu'
 ```
 */
export async function instanceImageUser({
  instance,
}: {
  readonly instance: OvhInstance;
},): Promise<string> {
  /**
   The image as the instance carries it, which a body naming no identifier does
   not have.
   */
  const { image } = instance;
  if (image !== undefined) {
    return image.user;
  }
  if (namesNoImage(instance.imageId,)) {
    return '';
  }
  /**
   The image as the project reports it for the identifier the body named.
   */
  const reported = await getImage({ imageId: instance.imageId, },);
  return reported.user;
}

/**
 The account an SSH client logs in as on an instance, read from its image.
 
 @param instance - instance whose image is read
 
 @returns the image's `user`
 
 @throws Error when the image names no account
 
 @example
 ```ts
 const user = await instanceLoginUser({ instance }); // 'ubuntu'
 ```
 */
export async function instanceLoginUser({
  instance,
}: {
  readonly instance: OvhInstance;
},): Promise<string> {
  /**
   Account the image names, `''` when it names none.
   */
  const user = await instanceImageUser({ instance, },);
  if (user === '') {
    throw new Error(
      `the image of instance ${instance.name} names no login account to connect with, so mvm cannot know who to connect as`,
    );
  }
  return user;
}

//endregion Addresses
