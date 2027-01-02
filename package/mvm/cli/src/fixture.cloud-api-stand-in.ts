/**
 Stand-in for the two cloud APIs, loaded into the child process the built `mvm`
 runs in.

 A cloud backend's destroy is what the cases beside this file are about, and its
 answer depends on what the provider's listing says, on what the provider answers
 to a delete, and on what stands under the account's `vms` directory. The listing
 and the delete's answer are this module's; the directory is the child's own
 `HOME`. So a case starts the built CLI with `NODE_OPTIONS=--import=<this file>`,
 `HOME` under its sandbox, and `MVM_FAKE_CLOUD_API_DIR` naming a state directory,
 and this module answers every request the two backends make for a list, a delete,
 or the report of what a delete's action did. No request leaves the process.

 Nothing here is a recording or a capture. Every body is written by hand from the
 shape the two backends read: OVHcloud's Public Cloud schema
 (`https://ca.api.ovh.com/v1/cloud.json`, as `backend/ovh/fixture.ovh-api-stand-in.ts`
 also records), Hetzner Cloud's `/v1/servers` answer with its `meta.pagination`
 envelope, and Hetzner Cloud's own OpenAPI document
 (`https://docs.hetzner.cloud/cloud.spec.json`) for the delete and for the action
 that delete answers. No claim about what either provider really answers rests on
 these shapes.

 The state directory holds `world.json`, which the case writes before the run:

 - `instances`: the OVHcloud instances the project holds, each `{ id, name }`, and
   optionally the `region` the project says it stands in, which `bhs5` stands for
   when a case names none; a `GET .../flavor?region=...` answers an empty list, so
   a listing prints no size and a case reads the row without one.
 - `servers`: the Hetzner servers the project holds, each `{ id, name }`, and
   optionally the `deleteActionId` its delete answers.
 - `deleteFailure`: optional text on an instance or server whose `DELETE` answers
   HTTP 500 with this message instead of deleting it.
 - `imageListingFailure`: optional text a listing of images answers with as
   HTTP 500.
 - `deleteActions`: the statuses one action answers, keyed by action id, each a
   list of `running`, `success` or `error`; an action a case says nothing about
   answers `success` at its first read.
 - `calls`: written by this module, one `METHOD path` per line, so a case can show
   which requests the child made.
 - `finished-actions`: written by this module, one action id per line for every
   read that answered `success`, which is what takes a server out of the listing
   a later read gives.

 A `DELETE` removes the named entry from the OVHcloud listing, so a destroy that
 waits for the listing to let its machine go reads the listing it asked for. A
 Hetzner `DELETE` answers the action that reports the server gone, each read of
 that action answers the next status its list holds (the last one repeating), and
 a read that answers `success` is the one that takes the server out of the
 listing.

 @module
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  appendFile,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pauseStandIn, } from './fixture.stand-in-pause.ts';

//region The state a case writes

/**
 Directory the case's state lives in.
 */
const stateDirectory = (function stateOf(): string {
  /**
   Value the variable holds, or none.
   */
  const claim = process.env
    .MVM_FAKE_CLOUD_API_DIR;
  return claim ?? '';
})();

/**
 File holding the project's machines.
 */
const worldPath = join(
  stateDirectory,
  'world.json',
);

/**
 File holding one line per answered request.
 */
const callsPath = join(
  stateDirectory,
  'calls',
);

/**
 File holding one action id per answered `success`, in the order they finished.
 */
const finishedPath = join(
  stateDirectory,
  'finished-actions',
);

/**
 One machine the stand-in says the project holds.
 */
type Standing = {
  readonly id: string | number;
  readonly name: string;
  /**
   Region the project says this machine stands in, read only for an OVHcloud
   instance, which prints it as the place the machine stands in. A case that names
   none gets the one region every case has answered since the stand-in was written.
   */
  readonly region?: string;
  readonly status?: string;
  /**
   Text a delete of this machine answers with as HTTP 500 instead of deleting.
   */
  readonly deleteFailure?: string;
  /**
   Identifier of the action a delete of this machine answers, read only for a
   Hetzner server; a server that names none answers an action with its own id.
   */
  readonly deleteActionId?: number;
};

/**
 The project's machines, and the statuses the actions their deletes answered give.
 */
type World = {
  readonly instances: readonly Standing[];
  readonly servers: readonly Standing[];
  readonly deleteActions: Readonly<Record<string, readonly string[]>>;
  readonly imageListingFailure?: string;
};

/**
 Whether a parsed value is a list of named machines.

 @param value - parsed JSON value

 @returns whether every entry carries an identifier and a name

 @example
 ```ts
 isStandingList([{ id: 'i-1', name: 'mvm-dev' }]); // true
 ```
 */
function isStandingList(value: unknown,): value is readonly Standing[] {
  return Array.isArray(value,)
    && value.every(function named(entry: unknown,): boolean {
      return ((typeof entry) === 'object')
        && (entry !== null)
        && ('id' in entry)
        && ('name' in entry)
        && ((typeof entry.name) === 'string');
    },);
}

/**
 Whether a parsed value is the map of action statuses a case scripted.

 @param value - parsed JSON value

 @returns whether every entry is a list of the statuses an action may answer

 @example
 ```ts
 isActionScripts({ '9': ['running', 'success'] }); // true
 ```
 */
function isActionScripts(value: unknown,): value is Readonly<Record<string, readonly string[]>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && Object.values(value,)
      .every(function statuses(entry: unknown,): boolean {
        return Array.isArray(entry,)
          && entry.every(function actionStatus(entryStatus: unknown,): boolean {
            return (entryStatus === 'error')
              || (entryStatus === 'running')
              || (entryStatus === 'success');
          },);
      },);
}

/**
 The world a case that wrote none stands for: no machine and no action.
 */
const NO_WORLD: World = {
  deleteActions: {},
  instances: [],
  servers: [],
};

/**
 Reads the world the case wrote.

 @returns the world, with an empty list and no action wherever the case wrote none

 @example
 ```ts
 const world = await readWorld(); // { instances: [{ id: 'i-1', name: 'mvm-dev' }], servers: [], deleteActions: {} }
 ```
 */
async function readWorld(): Promise<World> {
  try {
    /**
     The state file, as text.
     */
    const text = await readFile(
      worldPath,
      'utf8',
    );
    /**
     Parsed state, read only through the guards below.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return NO_WORLD;
    return {
      deleteActions: ('deleteActions' in parsed) && isActionScripts(parsed.deleteActions)
        ? parsed.deleteActions
        : {},
      ...(('imageListingFailure' in parsed) && ((typeof parsed.imageListingFailure) === 'string')
        ? { imageListingFailure: parsed.imageListingFailure, }
        : {}),
      instances: ('instances' in parsed) && isStandingList(parsed.instances)
        ? parsed.instances
        : [],
      servers: ('servers' in parsed) && isStandingList(parsed.servers)
        ? parsed.servers
        : [],
    };
  }
  catch (error) {
    // A case that wrote no world yet and a file this process may not read are the
    // same answer to a listing: the project holds no machine.
    if (Error.isError(error,))
      return NO_WORLD;
    throw error;
  }
}

/**
 Writes the world back after a delete.

 @param world - the project's machines as they now stand

 @example
 ```ts
 await writeWorld({ deleteActions: {}, instances: [], servers: [] });
 ```
 */
async function writeWorld(world: World,): Promise<void> {
  /**
   Temporary path beside the world file, renamed over it once whole.
   */
  const temporaryPath = `${worldPath}.${randomUUID()}.tmp`;
  await writeFile(
    temporaryPath,
    JSON.stringify(world,),
  );
  await rename(
    temporaryPath,
    worldPath,
  );
}

/**
 Records one answered request, which a case reads to show what the child asked.

 @param line - the request, as `METHOD path`

 @example
 ```ts
 await recordCall('GET /v1/cloud/project/p/instance');
 ```
 */
async function recordCall(line: string,): Promise<void> {
  await appendFile(
    callsPath,
    `${line}\n`,
  );
}

//endregion The state a case writes

//region Answers

/**
 One OVHcloud instance, in the fields this backend reads.

 @param instance - the instance as the state file holds it

 @returns the body of an entry in the project's instance list

 @example
 ```ts
 ovhInstance({ id: 'i-1', name: 'mvm-dev' });
 ```
 */
function ovhInstance(instance: Standing,): Record<string, unknown> {
  return {
    created: '2026-11-29T00:00:00Z',
    flavorId: 'b3-8',
    id: instance.id,
    imageId: 'ubuntu-24.04',
    name: instance.name,
    region: instance.region ?? 'bhs5',
    sshKeyId: 'key-1',
    status: instance.status ?? 'ACTIVE',
  };
}

/**
 One Hetzner server, in the fields this backend reads.

 @param server - the server as the state file holds it

 @returns the body of an entry in the servers list

 @example
 ```ts
 hetznerServer({ id: 7, name: 'mvm-dev' });
 ```
 */
function hetznerServer(server: Standing,): Record<string, unknown> {
  return {
    datacenter: { location: { name: 'fsn1', }, },
    id: server.id,
    labels: { mvm: 'true', },
    name: server.name,
    public_net: { ipv4: { ip: '203.0.113.7', }, },
    server_type: {
      cores: 2,
      memory: 8,
      name: 'cx22',
    },
    status: server.status ?? 'running',
  };
}

/**
 The JSON answer of one OVHcloud project read.

 @param path - the request's path and query, without the API root

 @returns the answer, or `undefined` when this module does not know the path

 @example
 ```ts
 await ovhAnswer('/v1/cloud/project/p/instance');
 ```
 */
async function ovhAnswer(path: string,): Promise<unknown> {
  if (path.endsWith('/instance',)) {
    return (await readWorld()).instances
      .map(ovhInstance,);
  }
  if (path.endsWith('/snapshot',))
    return [];
  // A region's flavor list is read by `mvm list` for every region an instance
  // stands in; an empty answer prints no size and names no flavor.
  if (path.includes('/flavor')) {
    return [];
  }
  return undefined;
}

//region Hetzner actions

/**
 How many reads each action has answered, so each read gives the next status a
 case scripted.
 */
const actionReads = new Map<string, number>();

/**
 The body of one action, in the fields Hetzner's OpenAPI document lists for
 `get_action` and `delete_server` (`https://docs.hetzner.cloud/cloud.spec.json`):
 `id`, `command`, `status`, `started`, `finished`, `progress`, `resources` and
 `error`, where `error` is an object only while the status is `error` and `null`
 otherwise, and `finished` is `null` until the action has finished.

 @param id - identifier the action endpoint is read by

 @param status - status this read answers

 @returns the `action` body, as both endpoints answer it

 @example
 ```ts
 actionBody({ id: 70, status: 'running' });
 ```
 */
function actionBody({
  id,
  status,
}: {
  readonly id: number;
  readonly status: string;
},): Record<string, unknown> {
  return {
    command: 'delete_server',
    // A fixed message, so a case can show the provider's own words reaching the
    // sentence a failed delete throws.
    error: (status === 'error')
      ? {
        code: 'action_failed',
        message: 'the stand-in says the delete action failed',
      }
      : null,
    finished: (status === 'running') ? null : '2026-11-30T00:00:03Z',
    id,
    progress: (status === 'running') ? 0 : 100,
    resources: [{
      id,
      type: 'server',
    },],
    started: '2026-11-30T00:00:00Z',
    status,
  };
}

/**
 The status one read of an action answers, and the count of reads that follow.

 @param id - identifier the action endpoint is read by

 @returns the status this read answers, the last the case scripted repeating

 @example
 ```ts
 await nextActionStatus('70');
 ```
 */
async function nextActionStatus(id: string,): Promise<string> {
  /**
   The statuses the case scripted for this action; one that answers nothing is a
   delete already finished.
   */
  const scripted = (await readWorld()).deleteActions[id] ?? ['success',];
  /**
   Reads of this action before this one.
   */
  const before = actionReads.get(id,) ?? 0;
  actionReads.set(
    id,
    before + 1,
  );
  return scripted.at(
    Math.min(
      before,
      scripted.length - 1,
    ),
  ) ?? 'success';
}

//endregion Hetzner actions

/**
 The action ids a read has reported `success`, read from a file so a listing read
 after a finished delete no longer names its server.

 Hetzner removes the server when the action deleting it finishes, and every
 request the child makes is answered from this directory, so the record has to
 outlive the request that wrote it. One short line per action, appended, so two
 answers that finish at once cannot lose each other's record.

 @returns every finished action id, in the order they finished

 @example
 ```ts
 await finishedActions(); // ['70']
 ```
 */
async function finishedActions(): Promise<readonly string[]> {
  try {
    return (await readFile(
      finishedPath,
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // No file yet and a file this process may not read are the same answer to a
    // case asking which deletes have finished: none have.
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 The JSON answer of one Hetzner Cloud read, with the `meta.pagination` envelope
 every list carries and no next page.

 @param path - the request's path and query, without the API root

 @returns the answer, or `undefined` when this module does not know the path

 @example
 ```ts
 await hetznerAnswer('/v1/servers?label_selector=mvm%3Dtrue');
 ```
 */
async function hetznerAnswer(path: string,): Promise<unknown> {
  if (path.startsWith('/v1/actions/',)) {
    /**
     Identifier of the action this read is about, its last path segment.
     */
    const id = decodeURIComponent(path.slice('/v1/actions/'.length,),);
    /**
     The status this read answers.
     */
    const status = await nextActionStatus(id,);
    if (status === 'success') {
      await appendFile(
        finishedPath,
        `${id}\n`,
      );
    }
    return {
      action: actionBody({
        id: Number(id,),
        status,
      },),
    };
  }
  if (path.startsWith('/v1/servers',)) {
    /**
     The actions whose success has already deleted their server.
     */
    const finished = await finishedActions();
    /**
     The project's servers as the stand-in holds them, less every server whose
     delete has finished.
     */
    const servers = (await readWorld()).servers
      .filter(function notDeleted(server,) {
        return !finished.includes(String(server.deleteActionId ?? server.id,),);
      },)
      .map(hetznerServer,);
    return {
      meta: {
        pagination: {
          page: 1,
          per_page: 50,
          total_entries: servers.length,
        },
      },
      servers,
    };
  }
  if (path.startsWith('/v1/images',)) {
    return {
      images: [],
      meta: {
        pagination: {
          page: 1,
          per_page: 50,
          total_entries: 0,
        },
      },
    };
  }
  return undefined;
}

//endregion Answers

//region Fetch

/**
 Answers one request with a JSON body.

 @param status - HTTP status, 200 when the case asks for none

 @param body - JSON body

 @returns the response

 @example
 ```ts
 json({ body: { instances: [] } });
 ```
 */
function json({
  body,
  status = 200,
}: {
  readonly body: unknown;
  readonly status?: number;
},): Response {
  return Response.json(
    body,
    { status, },
  );
}

// The stand-in `fetch`: answers the clock, the listings and the deletes the two
// backends ask for on a destroy, and records every one of them. The global holds
// a function, so this is a function expression assigned to it rather than a
// declaration, and its two arguments are the ones `fetch` passes.
globalThis.fetch = async function standInFetch(
  input,
  request?: { readonly method?: string },
): Promise<Response> {
  await pauseStandIn();
  /**
   Requested URL as text.
   */
  const url = (typeof input) === 'string'
    ? input
    : ((input instanceof URL)
      ? input.href
      : input.url);
  /**
   Everything after the host, which is what each answer is chosen by.
   */
  const address = new URL(url,);
  /**
   Path and query, which tell the two providers' reads apart.
   */
  const path = address.pathname + address.search;
  /**
   Method the backend used, in the upper case the answers below compare against.
   */
  const method = ((request?.method) ?? 'GET').toUpperCase();
  await recordCall(`${method} ${path}`,);

  // OVHcloud answers the clock endpoint with a bare Unix timestamp, which is the
  // shape both `ovh/python-ovh` (`ovh/client.py`: `time_delta` reads the answer as a
  // number) and `backend/ovh/api.ts` read, so the stand-in answers a number too.
  if (path === '/1.0/auth/time')
    return json({ body: 1_800_000_000, },);

  if (method === 'DELETE') {
    /**
     Segments of the path, whose last one names the machine both backends delete.
     */
    const segments = path.split('/',);
    /**
     That last segment, or none when the path ends at a separator.
     */
    const named = segments.at(-1,);
    /**
     Machine the delete names, by its identifier.
     */
    const id = decodeURIComponent((named ?? ''),);
    /**
     The project as it stands.
     */
    const world = await readWorld();
    if (path.startsWith('/v1/cloud/',)) {
      /**
       Instance the delete names, when the project still holds it.
       */
      const deletedInstance = world.instances
        .find(function namedInstance(instance,) {
          return String(instance.id,) === id;
        },);
      if (deletedInstance?.deleteFailure !== undefined) {
        return json({
          body: {
            errorCode: 'server_error',
            message: deletedInstance.deleteFailure,
          },
          status: 500,
        },);
      }
      /**
       The project's instances with the deleted one dropped: OVHcloud's delete
       leaves its listing at once, which is what `backend/ovh/delete-wait.ts`
       reads.
       */
      const instances = world.instances
        .filter(function kept(instance,) {
          return String(instance.id,) !== id;
        },);
      await writeWorld({
        deleteActions: world.deleteActions,
        instances,
        servers: world.servers,
      },);
      return new Response(
        null,
        { status: 204, },
      );
    }
    /**
     The server the delete names, when the project still holds it.
     */
    const deleted = world.servers
      .find(function namedServer(server,) {
        return String(server.id,) === id;
      },);
    if (deleted?.deleteFailure !== undefined) {
      return json({
        body: {
          error: {
            code: 'server_error',
            message: deleted.deleteFailure,
          },
        },
        status: 500,
      },);
    }
    if (!path.startsWith('/v1/servers/',)) {
      // Hetzner's `delete_image` answers 204 with no body, as its OpenAPI document's
      // `responses` for that operation say (`https://docs.hetzner.cloud/cloud.spec.json`).
      return new Response(
        null,
        { status: 204, },
      );
    }
    /**
     Identifier of the action this delete answers, the server's own recorded
     one, or its id when the case named none.
     */
    const actionId = deleted?.deleteActionId ?? Number(id,);
    // Hetzner's `delete_server` answers a 200 body holding the action
    // (`https://docs.hetzner.cloud/cloud.spec.json`), and the server leaves the
    // listing when a read of that action answers `success`, below.
    return json({
      body: {
        action: actionBody({
          id: actionId,
          status: 'running',
        },),
      },
    },);
  }

  if (path.startsWith('/v1/images',)) {
    /**
     Text the image listing answers with as HTTP 500, when the case asks for one.
     */
    const { imageListingFailure, } = await readWorld();
    if (imageListingFailure !== undefined) {
      return json({
        body: {
          error: {
            code: 'server_error',
            message: imageListingFailure,
          },
        },
        status: 500,
      },);
    }
  }

  /**
   The answer either provider's listing has for this path.
   */
  const answer = path.startsWith('/v1/cloud/',)
    ? await ovhAnswer(path,)
    : await hetznerAnswer(path,);
  if (answer === undefined) {
    return json({
      body: {
        errorCode: 'NOT_FOUND',
        message: `the stand-in knows no answer for ${method} ${path}`,
      },
      status: 404,
    },);
  }
  return json({ body: answer, },);
};

//endregion Fetch
