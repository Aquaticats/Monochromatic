/**
 Stand-in for the two cloud APIs, loaded into the child process the built `mvm`
 runs in.

 A cloud backend's destroy is what the cases beside this file are about, and its
 answer depends on what the provider's listing says and on what stands under the
 account's `vms` directory. The listing is this module's; the directory is the
 child's own `HOME`. So a case starts the built CLI with
 `NODE_OPTIONS=--import=<this file>`, `HOME` under its sandbox, and
 `MVM_FAKE_CLOUD_API_DIR` naming a state directory, and this module answers every
 request the two backends make for a list or a delete. No request leaves the
 process.

 Nothing here is a recording or a capture. Every body is written by hand from the
 shape the two backends read: OVHcloud's Public Cloud schema
 (`https://ca.api.ovh.com/v1/cloud.json`, as `backend/ovh/fixture.ovh-api-stand-in.ts`
 also records) and Hetzner Cloud's `/v1/servers` answer with its `meta.pagination`
 envelope. No claim about what either provider really answers rests on these
 shapes.

 The state directory holds `world.json`, which the case writes before the run:

 - `instances`: the OVHcloud instances the project holds, each `{ id, name }`.
 - `servers`: the Hetzner servers the project holds, each `{ id, name }`.
 - `calls`: written by this module, one `METHOD path` per line, so a case can show
   which requests the child made.

 A `DELETE` removes the named entry, so a destroy that waits for the listing to
 let its machine go reads the listing it asked for.

 @module
 */

import {
  appendFile,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
 One machine the stand-in says the project holds.
 */
type Standing = {
  readonly id: string | number;
  readonly name: string;
  readonly status?: string;
};

/**
 The project's machines.
 */
type World = {
  readonly instances: readonly Standing[];
  readonly servers: readonly Standing[];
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
 Reads the world the case wrote.

 @returns the world, with an empty list wherever the case wrote none

 @example
 ```ts
 const world = await readWorld(); // { instances: [{ id: 'i-1', name: 'mvm-dev' }], servers: [] }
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
      return {
        instances: [],
        servers: [],
      };
    return {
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
      return {
        instances: [],
        servers: [],
      };
    throw error;
  }
}

/**
 Writes the world back after a delete.

 @param world - the project's machines as they now stand

 @example
 ```ts
 await writeWorld({ instances: [], servers: [] });
 ```
 */
async function writeWorld(world: World,): Promise<void> {
  await writeFile(
    worldPath,
    JSON.stringify(world,),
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
    region: 'bhs5',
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
  return undefined;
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
  if (path.startsWith('/v1/servers',)) {
    /**
     The project's servers as the stand-in holds them.
     */
    const servers = (await readWorld()).servers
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
     The project as it stands, with the deleted machine dropped.
     */
    const world = await readWorld();
    /**
     The project's instances with the deleted one dropped.
     */
    const instances = world.instances
      .filter(function kept(instance,) {
        return String(instance.id,) !== id;
      },);
    /**
     The project's servers with the deleted one dropped.
     */
    const servers = world.servers
      .filter(function kept(server,) {
        return String(server.id,) !== id;
      },);
    await writeWorld({
      instances,
      servers,
    },);
    return new Response(
      null,
      { status: 204, },
    );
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
