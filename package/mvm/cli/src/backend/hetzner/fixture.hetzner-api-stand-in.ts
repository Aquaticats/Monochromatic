/**
 Stand-in for the Hetzner Cloud API, loaded into the child process the built
 `mvm` runs in.

 The listing, the delete's answer and the action read are answered from a
 `world.json` the case writes in its disposable state directory, and every
 request is appended to `calls` as one `METHOD path` line. Nothing here is a
 recording or a capture: the bodies are written by hand from the shapes the
 Hetzner backend reads, and no request leaves the process.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';

//region State

/**
 Directory the case's state lives in.
 */
const stateDirectory = process.env
  .MVM_FAKE_HETZNER_DIR
  ?? '';

/**
 File holding the servers the case wrote.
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
 The project's servers as the case wrote them.
 */
type World = {
  readonly servers: readonly unknown[];
};

/**
 Reads the world the case wrote.

 @returns the servers the listing answers, empty when none were written

 @example
 ```ts
 const world = await readWorld(); // { servers: [] }
 ```
 */
async function readWorld(): Promise<World> {
  try {
    /**
     Parsed state as the case wrote it.
     */
    const parsed: unknown = JSON.parse(
      await readFile(
        worldPath,
        'utf8',
      ),
    );
    if (((typeof parsed) === 'object')
      && (parsed !== null)
      && ('servers' in parsed)
      && Array.isArray(parsed.servers)) {
      return { servers: parsed.servers, };
    }
    return { servers: [], };
  }
  catch (error) {
    // A case that wrote no world yet stands for a project holding no server.
    if (Error.isError(error,))
      return { servers: [], };
    throw error;
  }
}

/**
 Records one answered request.

 @param line - the request as `METHOD path`

 @example
 ```ts
 await recordCall('GET /v1/servers');
 ```
 */
async function recordCall(line: string,): Promise<void> {
  await appendFile(
    callsPath,
    `${line}\n`,
  );
}

//endregion State

//region Answers

/**
 The JSON answer of one request.

 @param body - JSON body the answer carries

 @param status - HTTP status

 @returns the response

 @example
 ```ts
 json({ servers: [] });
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

// The global `fetch` is a function-valued property, so this assigns a function
// expression to it rather than declaring one.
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
   Path and query, which choose the answer below.
   */
  const address = new URL(url,);
  /**
   Request path and query, without the host.
   */
  const path = address.pathname + address.search;
  /**
   Method in the upper case the branches compare against.
   */
  const method = ((request?.method) ?? 'GET').toUpperCase();
  await recordCall(`${method} ${path}`,);

  if ((method === 'GET') && path.startsWith('/v1/servers',)) {
    /**
     The servers the case put in this world, malformed rows included: this
     stand-in answers whatever the case wrote so a control can carry one.
     */
    const { servers, } = await readWorld();
    return json({
      body: {
        meta: {
          pagination: {
            next_page: null,
          },
        },
        servers,
      },
    },);
  }
  if ((method === 'GET') && path.startsWith('/v1/images',)) {
    return json({
      body: {
        images: [],
        meta: {
          pagination: {
            next_page: null,
          },
        },
      },
    },);
  }
  if ((method === 'GET') && path.startsWith('/v1/actions/',)) {
    /**
     Action identifier text the path carries.
     */
    const idText = decodeURIComponent(path.slice('/v1/actions/'.length,),);
    /**
     Action id the path names, which the delete below answers first.
     */
    const id = Number(idText,);
    return json({
      body: {
        action: {
          id,
          status: 'success',
        },
      },
    },);
  }
  if ((method === 'DELETE') && path.startsWith('/v1/servers/',)) {
    /**
     Server identifier text the path carries.
     */
    const idText = decodeURIComponent(path.slice('/v1/servers/'.length,),);
    /**
     Server id the path names.
     */
    const id = Number(idText,);
    return json({
      body: {
        action: {
          id,
          status: 'running',
        },
      },
    },);
  }
  return json({
    body: {
      error: {
        code: 'unplanned',
        message: `the stand-in planned no answer for ${method} ${path}`,
      },
    },
    status: 404,
  },);
};

//endregion Answers
