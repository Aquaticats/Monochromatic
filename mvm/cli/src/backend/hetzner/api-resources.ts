/**
 Typed Hetzner Cloud resource helpers for servers, SSH keys, and images.
 
 Thin wrappers over the {@link hcloud} request core and {@link fetchAllPages}
 pagination helper. Listing and bulk operations filter by the mvm ownership
 label so they can never touch unrelated resources.
 
 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import {
  fetchAllPages,
  hcloud,
} from './api.ts';
import { MVM_LABEL_SELECTOR, } from './config.ts';
import { readLabelledServers, } from './labelled-server-listing.ts';
import type {
  HetznerAction,
  HetznerPricing,
  HetznerImage,
  HetznerServer,
  HetznerServerType,
  HetznerSshKey,
} from './types.ts';

//region Servers

/**
 Creates a server in a single location.
 
 @param image - image slug or id to boot from
 
 @param labels - labels to attach (must include the mvm ownership label)
 
 @param location - location code to provision in
 
 @param name - full server name including the mvm- prefix
 
 @param serverType - server type slug
 
 @param sshKeyId - numeric id of the SSH key to inject
 
 @returns created server and the boot action to poll
 
 @throws {@link HetznerApiError} with code `resource_unavailable` when out of stock
 
 @example
 ```ts
 const { server, action } = await createServer({ name: 'mvm-dev', serverType: 'cx22', location: 'fsn1', image: 'ubuntu-24.04', sshKeyId: 42, labels: { mvm: 'true' } });
 ```
 */
export function createServer(
  {
    image,
    labels,
    location,
    name,
    serverType,
    sshKeyId,
  }: {
    readonly image: number | string;
    readonly labels: Readonly<Record<string, string>>;
    readonly location: string;
    readonly name: string;
    readonly serverType: string;
    readonly sshKeyId: number;
  },
): Promise<{
  readonly server: HetznerServer;
  readonly action: HetznerAction
}> {
  return hcloud<{
    readonly server: HetznerServer;
    readonly action: HetznerAction
  }>({
    method: 'POST',
    path: '/servers',
    body: {
      image,
      labels,
      location,
      name,
      server_type: serverType,
      ssh_keys: [sshKeyId,],
      start_after_create: true,
    },
  },);
}

/**
 Lists every mvm-managed server (filtered by the ownership label selector).
 
 @returns all mvm-labelled servers

 @throws {@link IncompleteListingError} when a labelled record or later page
 cannot be read
 
 @example
 ```ts
 const servers = await listMvmServers();
 ```
 */
export async function listMvmServers(): Promise<readonly HetznerServer[]> {
  /**
   Read of every labelled server, keeping only verified records.
   */
  const listing = await readLabelledServers({ use: 'lifecycle', },);
  if (listing.incomplete) {
    throw new IncompleteListingError({
      machines: [],
      unavailable: listing.unavailable,
    },);
  }
  return listing.servers;
}

/**
 The mvm-labelled servers whose unprefixed name is exactly `name`.

 Filters by the ownership label and exact full name, so it can never operate on an
 unrelated server that merely shares the `mvm-<name>` name. A destroy reads this
 rather than one server, because a server that is already gone is not a failure of
 the destroy: what this host kept under that name is what the destroy came to end.

 @param name - VM name without the mvm- prefix

 @returns the matching servers, empty when the project holds no server of that name

 @throws Error when more than one mvm-labelled server has that name

 @example
 ```ts
 const matches = await mvmServersNamed({ name: 'dev-01' });
 ```
 */
export async function mvmServersNamed(
  { name, }: { readonly name: string; },
): Promise<readonly HetznerServer[]> {
  /**
   Full server name including the mvm- prefix; the exact match target.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Read of the labelled servers the API name filter answered, verified before
   any name is matched.
   */
  const listing = await readLabelledServers({
    name,
    use: 'lifecycle',
  },);
  if (listing.incomplete) {
    throw new IncompleteListingError({
      machines: [],
      unavailable: listing.unavailable,
    },);
  }
  /**
   mvm-labelled servers whose name exactly matches; the API name filter plus a
   defensive exact compare guard against substring or unrelated matches.
   */
  const matches = listing.servers
    .filter(function exactName(server,) {
      return server.name === fullName;
    },);
  if (matches.length > 1) {
    throw new Error(
      `ambiguous: ${String(matches.length,)} mvm-managed Hetzner servers named ${name}`,
    );
  }
  return matches;
}

/**
 Resolves a single mvm-managed server by its unprefixed name.
 Filters by the ownership label and exact full name, so it can never operate
 on an unrelated server that merely shares the `mvm-<name>` name.
 
 @param name - VM name without the mvm- prefix
 
 @returns the matching server
 
 @throws Error when zero or more than one mvm-labelled server matches
 
 @example
 ```ts
 const server = await getMvmServerByName({ name: 'dev-01' });
 ```
 */
export async function getMvmServerByName(
  { name, }: { readonly name: string; },
): Promise<HetznerServer> {
  /**
   The single labelled server of that name, which the guard below proves is there.
   */
  const [match,] = await mvmServersNamed({ name, },);
  if (match === undefined) {
    throw new Error(`no mvm-managed Hetzner server named ${name}`,);
  }
  return match;
}

/**
 Deletes a server by id, and hands back the action that reports it gone.

 Hetzner's `delete_server` operation answers a 200 body holding `action`
 (`https://docs.hetzner.cloud/cloud.spec.json`), which is what says when the
 server has left the account: `GET /actions/{id}` reports `success` once it has.
 A delete that returned at the acceptance alone left the caller unable to tell a
 machine that was still deleting from one that was gone.
 
 @param id - numeric server id
 
 @returns the action the provider answered the delete with
 
 @throws Error when the provider answered no action, which is a delete whose end
 this backend then cannot read
 
 @example
 ```ts
 const action = await deleteServer({ id: 576675 });
 await waitForDeleteActions({ deletes: [{ actionId: action.id, name: 'dev-01' }] });
 ```
 */
export async function deleteServer({ id, }: { readonly id: number; },): Promise<HetznerAction> {
  /**
   The answer as the provider sent it, which a 200 carries and a no-content answer
   does not; read only through the guard below.
   */
  const answer: unknown = await hcloud<unknown>({
    method: 'DELETE',
    path: `/servers/${String(id,)}`,
  },);
  if (!carriesAction(answer,)) {
    throw new Error(
      `Hetzner answered the delete of server ${String(id,)} with no action, so when that server is gone was never read; check what the project holds with mvm --backend hetzner list`,
    );
  }
  return answer.action;
}

/**
 Whether a delete's answer carries the action that reports its server gone.

 Hetzner's `delete_server` operation answers a 200 body holding `action`
 (`https://docs.hetzner.cloud/cloud.spec.json`, `paths./servers/{id}.delete`), and
 that action holds `id`, `command`, `status`, `started`, `finished`, `progress`,
 `resources` and `error`. This checks the three fields this backend reads
 (`HetznerAction`), so a body of another shape is an answer it cannot read the end
 of.
 
 @param answer - the delete's answer, as the provider sent it
 
 @returns whether it carries an action this backend can read
 
 @example
 ```ts
 carriesAction({ action: { id: 42, status: 'running' } }); // true
 ```
 */
function carriesAction(answer: unknown,): answer is { readonly action: HetznerAction } {
  if ((typeof answer) !== 'object')
    return false;
  if (answer === null)
    return false;
  if (!('action' in answer))
    return false;
  /**
   The action the answer holds, which is read through the same checks.
   */
  const { action, } = answer;
  if ((typeof action) !== 'object')
    return false;
  if (action === null)
    return false;
  if (!('id' in action))
    return false;
  return 'status' in action;
}

/**
 Lists every server type (plan), including deprecated ones.
 
 @returns all server types
 
 @example
 ```ts
 const types = await listServerTypes();
 ```
 */
export function listServerTypes(): Promise<readonly HetznerServerType[]> {
  return fetchAllPages<HetznerServerType>({
    key: 'server_types',
    path: '/server_types',
  },);
}

//endregion Servers

//region Pricing

/**
 Reads the account's pricing header, from `GET /pricing`.
 
 Hetzner states every price the API returns in this currency and includes this
 VAT rate in the gross figures. mvm reads it only to name the currency beside a
 figure it prints; no price is computed from it.
 
 @returns the currency and the VAT rate the account's prices are quoted in
 
 @example
 ```ts
 const pricing = await getPricing();
 ```
 */
export async function getPricing(): Promise<HetznerPricing> {
  /**
   The answer's own pricing block, which is the whole body of a `pricing` key.
   */
  const answer = await hcloud<{ readonly pricing: HetznerPricing; }>({
    method: 'GET',
    path: '/pricing',
  },);
  return answer.pricing;
}

//endregion Pricing

//region SSH keys

/**
 Lists every SSH key in the project.
 
 @returns all SSH keys
 
 @example
 ```ts
 const keys = await listSshKeys();
 ```
 */
export function listSshKeys(): Promise<readonly HetznerSshKey[]> {
  return fetchAllPages<HetznerSshKey>({
    key: 'ssh_keys',
    path: '/ssh_keys',
  },);
}

/**
 Uploads an SSH public key.
 
 @param name - key name within the project
 
 @param publicKey - full public key line
 
 @returns the created key
 
 @example
 ```ts
 const key = await createSshKey({ name: 'mvm-abc', publicKey: 'ssh-ed25519 AAAA...' });
 ```
 */
export async function createSshKey(
  {
    name,
    publicKey,
  }: {
    readonly name: string;
    readonly publicKey: string;
  },
): Promise<HetznerSshKey> {
  return (await hcloud<{ readonly ssh_key: HetznerSshKey; }>({
    method: 'POST',
    path: '/ssh_keys',
    body: {
      name,
      public_key: publicKey,
    },
  },)).ssh_key;
}

//endregion SSH keys

//region Images

/**
 Lists images, optionally filtered by type and ownership label.
 
 @param labelSelector - optional label selector
 
 @param type - optional image type (e.g. `system`, `snapshot`)
 
 @returns matching images
 
 @example
 ```ts
 const systemImages = await listImages({ type: 'system' });
 ```
 */
export function listImages(
  {
    labelSelector,
    type,
  }: {
    readonly labelSelector?: string;
    readonly type?: string;
  } = {},
): Promise<readonly HetznerImage[]> {
  /**
   Query parameters assembled from the optional filters.
   */
  const params = new URLSearchParams();
  if (type !== undefined) {
    params.set(
      'type',
      type,
    );
  }
  if (labelSelector !== undefined) {
    params.set(
      'label_selector',
      labelSelector,
    );
  }
  /**
   Query string with a leading `?` only when filters are present.
   */
  const query = (params.toString() === '') ? '' : `?${params.toString()}`;
  return fetchAllPages<HetznerImage>({
    key: 'images',
    path: `/images${query}`,
  },);
}

/**
 Snapshots a server into an independent image.
 
 @param description - human-readable snapshot description
 
 @param labels - labels to attach (must include the mvm ownership label)
 
 @param serverId - source server id
 
 @returns the snapshot action to poll and the created image
 
 @example
 ```ts
 const { action, image } = await createImage({ serverId: 1, description: 'clone of dev-01', labels: { mvm: 'true' } });
 ```
 */
export function createImage(
  {
    description,
    labels,
    serverId,
  }: {
    readonly description: string;
    readonly labels: Readonly<Record<string, string>>;
    readonly serverId: number;
  },
): Promise<{
  readonly action: HetznerAction;
  readonly image: HetznerImage
}> {
  return hcloud<{
    readonly action: HetznerAction;
    readonly image: HetznerImage
  }>({
    method: 'POST',
    path: `/servers/${String(serverId,)}/actions/create_image`,
    body: {
      description,
      labels,
      type: 'snapshot',
    },
  },);
}

/**
 Deletes an image (snapshot) by id.
 
 @param id - numeric image id
 
 @example
 ```ts
 await deleteImage({ id: 12345 });
 ```
 */
export async function deleteImage({ id, }: { readonly id: number; },): Promise<void> {
  await hcloud<unknown>({
    method: 'DELETE',
    path: `/images/${String(id,)}`,
  },);
}

//endregion Images
