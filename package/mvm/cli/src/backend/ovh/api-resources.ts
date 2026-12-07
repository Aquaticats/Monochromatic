/**
 Typed OVHcloud cloud API calls for instances, flavors, images, SSH keys, snapshots and regions.

 Thin wrappers over {@link ovhRequest}. Every path is scoped to the one project
 {@link PROJECT_ID_ENV} names, and the project identifier is taken from the
 environment per call rather than captured at module load, so one process can
 never carry another project's identifier into a request.

 The schema shows no label on an instance, so listing returns everything the
 project holds and the lifecycle filters by mvm's name prefix.

 @module
 */

import { requireCredentials, } from './config.ts';
import {
  maskProjectId,
  OvhUnreadableAnswerError,
  ovhRequest,
} from './api.ts';
import type {
  OvhFlavor,
  OvhImage,
  OvhInstance,
  OvhInstanceSnapshot,
  OvhQuotas,
  OvhRegion,
  OvhSshKey,
  OvhSshKeyDetail,
} from './types.ts';

//region Paths

/**
 Version and resource prefix every cloud path starts with, from the schema's
 `basePath` (`https://ca.api.ovh.com/v1`) and `resourcePath` (`/cloud`).
 */
const CLOUD_PREFIX = '/v1/cloud/project';

/**
 Builds one project-scoped path.
 
 @param suffix - resource path below the project, beginning with `/`
 
 @returns path from the API root
 
 @example
 ```ts
 projectPath('/instance'); // '/v1/cloud/project/<the project>/instance'
 ```
 */
function projectPath(suffix: string,): string {
  return `${CLOUD_PREFIX}/${encodeURIComponent(requireCredentials()
    .projectId,)}${suffix}`;
}

/**
 Masks the project identifier inside a path, the only form a message or a log
 line may carry.
 
 @param path - API path holding the project identifier
 
 @returns the path with the project identifier masked
 
 @example
 ```ts
 maskedProjectPath(projectPath('/instance')); // '/v1/cloud/project/<project>/instance'
 ```
 */
function maskedProjectPath(path: string,): string {
  return maskProjectId({
    path,
    projectId: requireCredentials()
      .projectId,
  },);
}

//endregion Paths

//region Answers

/**
 Describes a body that is not the shape the backend reads, so a message says what
 came back without printing an answer that may hold another project's data.
 
 @param value - decoded body, as the API sent it
 
 @returns a word or two naming what the body is
 
 @example
 ```ts
 describeBody({ value: { message: 'Internal server error' } }); // 'an object whose keys are message'
 ```
 */
function describeBody({ value }: {
  readonly value: unknown;
},): string {
  if (value === null) {
    return 'null';
  }
  if (Array.isArray(value,)) {
    return 'a list';
  }
  if ((typeof value) === 'object') {
    /**
     Keys the body carries, joined for the message; none when it carries none.
     */
    const keys = Object.keys(value,)
      .join(', ',);
    return `an object whose keys are ${keys === '' ? 'none' : keys}`;
  }
  return `a ${typeof value}`;
}

/**
 Whether a body carries what this backend reads from one instance: the status a
 wait follows, and the address list the caller reads once it answers running.

 A body that is an object of another shape is refused in the same breath as one
 that is not an object at all: a wait that read a status out of a body which does
 not hold one would follow nothing, and its deadline would end a machine the
 provider had answered for.
 
 @param value - decoded body, as the API sent it
 
 @returns whether the body is the instance this backend reads
 
 @example
 ```ts
 isInstanceBody({ value: { status: 'ACTIVE', ipAddresses: [] } }); // true
 ```
 */
function isInstanceBody({ value }: {
  readonly value: unknown;
},): boolean {
  if (!isObjectBody(value,)) {
    return false;
  }
  if (!('status' in value)) {
    return false;
  }
  if ((typeof value.status) !== 'string') {
    return false;
  }
  if (!('ipAddresses' in value)) {
    return false;
  }
  return Array.isArray(value.ipAddresses,);
}

/**
 Whether a body carries the status a wait for an image follows. The rest of an
 image is read elsewhere and nowhere by a wait.
 
 @param value - decoded body, as the API sent it
 
 @returns whether the body is the image this backend reads
 
 @example
 ```ts
 isImageBody({ value: { status: 'active' } }); // true
 ```
 */
function isImageBody({ value }: {
  readonly value: unknown;
},): boolean {
  if (!isObjectBody(value,)) {
    return false;
  }
  if (!('status' in value)) {
    return false;
  }
  return (typeof value.status) === 'string';
}

/**
 Whether a body is an object this backend may read fields from, which a list is
 not: a list belongs to a read that expects a listing.

 The value arrives positionally rather than in an object because a type predicate
 cannot name a binding a destructuring pattern introduced, and this one has to
 narrow what its caller reads.
 
 @param value - decoded body, as the API sent it
 
 @returns whether the body is an object and not a list
 
 @example
 ```ts
 isObjectBody({ status: 'ACTIVE' }); // true
 isObjectBody([]); // false
 ```
 */
function isObjectBody(value: unknown,): value is object {
  if ((typeof value) !== 'object') {
    return false;
  }
  if (value === null) {
    return false;
  }
  return !Array.isArray(value,);
}

//endregion Answers

//region Instances

/**
 Lists every instance of the project, from `GET /cloud/project/{serviceName}/instance`.
 
 @returns all instances, in OVHcloud's order
 
 @throws {@link OvhUnreadableAnswerError} when the answer is not the array of
 instances this backend reads, so a caller never walks a body of another shape
 
 @example
 ```ts
 const instances = await listInstances();
 ```
 */
export async function listInstances(): Promise<readonly OvhInstance[]> {
  /**
   Path of the project's instance listing, which every message about the listing names.
   */
  const path = projectPath('/instance',);
  /**
   Answer as the API sent it, before it is known to be the array of instances this
   backend reads.
   */
  const listed = await ovhRequest<unknown>({
    method: 'GET',
    path,
  },);
  if (!Array.isArray(listed,)) {
    throw new OvhUnreadableAnswerError({
      detail: `the listing's body is ${describeBody({ value: listed, },)}, not the array of instances this backend reads`,
      method: 'GET',
      path: maskedProjectPath(path,),
    },);
  }
  return listed as readonly OvhInstance[];
}

/**
 Reads one instance, from `GET /cloud/project/{serviceName}/instance/{instanceId}`.
 
 @param instanceId - instance identifier
 
 @returns the instance as it stands now
 
 @throws {@link OvhUnreadableAnswerError} when the answer is not the instance this
 backend reads, so a wait never follows a status out of a body that holds none
 
 @example
 ```ts
 const instance = await getInstance({ instanceId: 'abc' });
 ```
 */
export async function getInstance({
  instanceId,
}: {
  readonly instanceId: string;
},): Promise<OvhInstance> {
  /**
   Path of one instance of the project, which every message about it names.
   */
  const path = projectPath(`/instance/${encodeURIComponent(instanceId,)}`,);
  /**
   Answer as the API sent it, before it is known to be the instance this backend reads.
   */
  const read = await ovhRequest<OvhInstance>({
    method: 'GET',
    path,
  },);
  if (!isInstanceBody({ value: read, },)) {
    throw new OvhUnreadableAnswerError({
      detail: `the instance's body is ${describeBody({ value: read, },)}, not the instance this backend reads`,
      method: 'GET',
      path: maskedProjectPath(path,),
    },);
  }
  return read;
}

/**
 Reads one instance's answer exactly as OVHcloud sent it, from
 `GET /cloud/project/{serviceName}/instance/{instanceId}`: the same path
 {@link getInstance} reads, handed back before any narrowing, so a caller can see
 which fields an answer carries and which it lacks.

 Nothing in the backend acts on what this returns: {@link getInstance} is the read
 every caller of the backend uses, and it refuses an answer that is not the
 instance this backend reads. This one is for a check that has to keep one real
 answer, such as the state issue 6889 records, where a running body carries no
 `image` and an `imageId` that is the empty string.
 
 @param instanceId - instance identifier
 
 @returns the answer's body as it arrived and before any narrowing
 
 @throws {@link OvhApiError} when OVHcloud refuses the read
 
 @example
 ```ts
 const answer = await readInstanceAnswer({ instanceId: 'abc' });
 ```
 */
export function readInstanceAnswer({
  instanceId,
}: {
  readonly instanceId: string;
},): Promise<unknown> {
  return ovhRequest<unknown>({
    method: 'GET',
    path: projectPath(`/instance/${encodeURIComponent(instanceId,)}`,),
  },);
}

/**
 Creates one instance, from `POST /cloud/project/{serviceName}/instance`.
 
 The body carries `monthlyBilling: false`. The schema marks the field optional
 and nullable and states no default, so an absent field leaves the billing
 mode to OVHcloud; sending `false` states hourly billing outright, which is the
 mode billed by the second, and no other value is ever sent.
 
 @param flavorId - flavor identifier the instance runs
 
 @param imageId - image to boot from, a system image or a snapshot
 
 @param name - full instance name including the mvm- prefix
 
 @param region - region to create in
 
 @param sshKeyId - identifier of the uploaded public key to inject
 
 @returns the created instance, as the API reports it at creation time
 
 @example
 ```ts
 const instance = await createInstance({ flavorId: 'b3-8', imageId: 'img', name: 'mvm-dev', region: 'BHS5', sshKeyId: 'key' });
 ```
 */
export function createInstance({
  flavorId,
  imageId,
  name,
  region,
  sshKeyId,
}: {
  readonly flavorId: string;
  readonly imageId: string;
  readonly name: string;
  readonly region: string;
  readonly sshKeyId: string;
},): Promise<OvhInstance> {
  return ovhRequest<OvhInstance>({
    method: 'POST',
    path: projectPath('/instance',),
    body: {
      flavorId,
      imageId,
      monthlyBilling: false,
      name,
      region,
      sshKeyId,
    },
  },);
}

/**
 Deletes one instance, from `DELETE /cloud/project/{serviceName}/instance/{instanceId}`.
 This is the only call that stops an instance being billed.
 
 @param instanceId - instance identifier
 
 @example
 ```ts
 await deleteInstance({ instanceId: 'abc' });
 ```
 */
export function deleteInstance({
  instanceId,
}: {
  readonly instanceId: string;
},): Promise<void> {
  return ovhRequest<void>({
    method: 'DELETE',
    path: projectPath(`/instance/${encodeURIComponent(instanceId,)}`,),
  },);
}

//endregion Instances

//region Flavors and images

/**
 Lists the flavors offered in one region, from `GET /cloud/project/{serviceName}/flavor`.
 
 @param region - region to list for
 
 @returns every flavor the region offers, in OVHcloud's order
 
 @example
 ```ts
 const flavors = await listFlavors({ region: 'BHS5' });
 ```
 */
export function listFlavors({
  region,
}: {
  readonly region: string;
},): Promise<readonly OvhFlavor[]> {
  return ovhRequest<readonly OvhFlavor[]>({
    method: 'GET',
    path: `${projectPath('/flavor',)}?region=${encodeURIComponent(region,)}`,
  },);
}

/**
 Lists the images offered in one region, from `GET /cloud/project/{serviceName}/image`.
 
 @param region - region to list for
 
 @returns every image the region offers, in OVHcloud's order
 
 @example
 ```ts
 const images = await listImages({ region: 'BHS5' });
 ```
 */
export function listImages({
  region,
}: {
  readonly region: string;
},): Promise<readonly OvhImage[]> {
  return ovhRequest<readonly OvhImage[]>({
    method: 'GET',
    path: `${projectPath('/image',)}?region=${encodeURIComponent(region,)}`,
  },);
}

/**
 Whether an image identifier names no image.

 A body that names no image carries the empty string, which is the answer of
 2026-12-02, and a body that carries no identifier at all decodes to
 `undefined`. Either one builds the address of the project's whole image list,
 so both name no image here, and neither is asked for.
 
 @param imageId - identifier a body carries, absent from a body that names none
 
 @returns whether the identifier names no image
 
 @example
 ```ts
 namesNoImage(); // true
 ```
 */
export function namesNoImage(imageId?: string,): boolean {
  return (imageId === undefined) || (imageId === '');
}

/**
 Reads one image, from `GET /cloud/project/{serviceName}/image/{imageId}`.
 Used when an instance's own copy of its image carries no login user, and by the
 clone's wait for its snapshot.
 
 @param imageId - image identifier, a system image or a snapshot
 
 @returns the image
 
 @throws Error when the identifier is empty or absent, which names no image,
 before any request: the address it builds is the project's whole image list
 
 @throws {@link OvhUnreadableAnswerError} when the answer is not the image this
 backend reads, so a wait never follows a status out of a body that holds none
 
 @example
 ```ts
 const image = await getImage({ imageId: 'abc' });
 ```
 */
export async function getImage({
  imageId,
}: {
  readonly imageId: string;
},): Promise<OvhImage> {
  if (namesNoImage(imageId,)) {
    throw new Error(
      'mvm was given an empty image identifier, which names no image: the address such an identifier builds holds every image of the project, so mvm sent no request rather than read that list as one image',
    );
  }
  /**
   Path of one image of the project, which every message about it names.
   */
  const path = projectPath(`/image/${encodeURIComponent(imageId,)}`,);
  /**
   Answer as the API sent it, before it is known to be the image this backend reads.
   */
  const read = await ovhRequest<OvhImage>({
    method: 'GET',
    path,
  },);
  if (!isImageBody({ value: read, },)) {
    throw new OvhUnreadableAnswerError({
      detail: `the image's body is ${describeBody({ value: read, },)}, not the image this backend reads`,
      method: 'GET',
      path: maskedProjectPath(path,),
    },);
  }
  return read;
}

//endregion Flavors and images

//region Regions and quota

/**
 Lists the region names of the project, from `GET /cloud/project/{serviceName}/region`.
 The names are bare strings; the country and status come from {@link getRegion}.
 
 @returns region names, in OVHcloud's order
 
 @example
 ```ts
 const names = await listRegionNames();
 ```
 */
export function listRegionNames(): Promise<readonly string[]> {
  return ovhRequest<readonly string[]>({
    method: 'GET',
    path: projectPath('/region',),
  },);
}

/**
 Reads one region, from `GET /cloud/project/{serviceName}/region/{regionName}`.
 
 @param regionName - region name
 
 @returns the region's country, status and availability zones
 
 @example
 ```ts
 const region = await getRegion({ regionName: 'BHS5' });
 ```
 */
export function getRegion({
  regionName,
}: {
  readonly regionName: string;
},): Promise<OvhRegion> {
  return ovhRequest<OvhRegion>({
    method: 'GET',
    path: projectPath(`/region/${encodeURIComponent(regionName,)}`,),
  },);
}

/**
 Lists the quotas of every region, from `GET /cloud/project/{serviceName}/quota`.
 
 @returns one entry per region
 
 @example
 ```ts
 const quotas = await listQuotas();
 ```
 */
export function listQuotas(): Promise<readonly OvhQuotas[]> {
  return ovhRequest<readonly OvhQuotas[]>({
    method: 'GET',
    path: projectPath('/quota',),
  },);
}

//endregion Regions and quota

//region SSH keys

/**
 Lists the project's SSH keys, from `GET /cloud/project/{serviceName}/sshkey`.
 
 @returns every key in the project
 
 @example
 ```ts
 const keys = await listSshKeys();
 ```
 */
export function listSshKeys(): Promise<readonly OvhSshKey[]> {
  return ovhRequest<readonly OvhSshKey[]>({
    method: 'GET',
    path: projectPath('/sshkey',),
  },);
}

/**
 Deletes one public key, from `DELETE /cloud/project/{serviceName}/sshkey/{keyId}`.
 
 @param keyId - key identifier
 
 @example
 ```ts
 await deleteSshKey({ keyId: 'key-1' });
 ```
 */
export function deleteSshKey({
  keyId,
}: {
  readonly keyId: string;
},): Promise<void> {
  return ovhRequest<void>({
    method: 'DELETE',
    path: projectPath(`/sshkey/${encodeURIComponent(keyId,)}`,),
  },);
}

/**
 Uploads one public key, from `POST /cloud/project/{serviceName}/sshkey`.
 No region is sent, so OVHcloud places the key in every region of the project.
 
 @param name - key name within the project
 
 @param publicKey - the whole `"<type> <base64> <comment>"` line
 
 @returns the created key, with the identifier instance creation takes
 
 @example
 ```ts
 const key = await createSshKey({ name: 'mvm-abc', publicKey: 'ssh-ed25519 AAAA...' });
 ```
 */
export function createSshKey({
  name,
  publicKey,
}: {
  readonly name: string;
  readonly publicKey: string;
},): Promise<OvhSshKeyDetail> {
  return ovhRequest<OvhSshKeyDetail>({
    method: 'POST',
    path: projectPath('/sshkey',),
    body: {
      name,
      publicKey,
    },
  },);
}

//endregion SSH keys

//region Snapshots

/**
 Snapshots an instance, from `POST /cloud/project/{serviceName}/instance/{instanceId}/snapshot`.
 
 @param instanceId - instance to snapshot
 
 @param snapshotName - name for the image the snapshot becomes
 
 @returns the identifier of the image to boot a clone from
 
 @example
 ```ts
 const { snapshotId } = await createSnapshot({ instanceId: 'abc', snapshotName: 'mvm-clone' });
 ```
 */
export function createSnapshot({
  instanceId,
  snapshotName,
}: {
  readonly instanceId: string;
  readonly snapshotName: string;
},): Promise<OvhInstanceSnapshot> {
  return ovhRequest<OvhInstanceSnapshot>({
    method: 'POST',
    path: projectPath(`/instance/${encodeURIComponent(instanceId,)}/snapshot`,),
    body: { snapshotName, },
  },);
}

/**
 Lists the project's snapshots, from `GET /cloud/project/{serviceName}/snapshot`.
 
 @returns the snapshot images, with the names they were created under
 
 @example
 ```ts
 const snapshots = await listSnapshots();
 ```
 */
export function listSnapshots(): Promise<readonly OvhImage[]> {
  return ovhRequest<readonly OvhImage[]>({
    method: 'GET',
    path: projectPath('/snapshot',),
  },);
}

/**
 Deletes one snapshot, from `DELETE /cloud/project/{serviceName}/snapshot/{imageId}`.
 A snapshot left behind is billed per GB per month, so this runs on every clone.
 
 @param imageId - snapshot image identifier
 
 @example
 ```ts
 await deleteSnapshot({ imageId: 'abc' });
 ```
 */
export function deleteSnapshot({
  imageId,
}: {
  readonly imageId: string;
},): Promise<void> {
  return ovhRequest<void>({
    method: 'DELETE',
    path: projectPath(`/snapshot/${encodeURIComponent(imageId,)}`,),
  },);
}

//endregion Snapshots
