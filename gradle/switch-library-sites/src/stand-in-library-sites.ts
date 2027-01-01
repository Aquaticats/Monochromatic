/**
 Stand-in Maven repositories on this machine, each behaving as a test tells it to.

 @module
 */

import { once, } from 'node:events';
import {
  createServer,
  type IncomingMessage,
  type Server,
  type ServerResponse,
} from 'node:http';

/**
 How a stand-in site treats the requests it gets.

 - `serves`: answers with the file, or 404 when it has none.
 - `refuses 429` and `refuses 500`: answers every request with that status.
 - `refuses files`: serves a library's descriptors and answers 429 for every `.jar`.
 - `refuses after two`: serves its first two requests and answers 429 from then on.
 - `closes`: closes the connection without an answer.
 - `hangs`: never answers.
 - `breaks off`: sends half a file under the file's full length and closes the connection.
 */
export type SiteBehaviour =
  | 'serves'
    | 'refuses 429'
    | 'refuses 500'
    | 'refuses files'
    | 'refuses after two'
    | 'closes'
    | 'hangs'
    | 'breaks off';

/**
 One stand-in repository that is listening.
 */
export type StandInSite = {
  /**
   Its address, ending in a slash.
   */
  readonly address: string;
  /**
   Makes the site behave this way and forget the requests it has had.
   */
  readonly behave: (behaviour: SiteBehaviour,) => void;
  /**
   The paths asked for since the last change of behaviour.
   */
  readonly requests: () => readonly string[];
  /**
   When each request arrived on the site's own monotonic clock, in milliseconds, in the order of `requests`.
   */
  readonly requestTimes: () => readonly number[];
  /**
   Stops the site, cutting the connections it still holds.
   */
  readonly close: () => Promise<void>;
};

/**
 The status of a file that is served.
 */
const SERVED = 200;

/**
 The status of an answer that sends the asker to another address.
 */
const SEE_OTHER = 303;

/**
 The status a site that refuses for having been asked too much answers.
 */
const TOO_MANY_REQUESTS = 429;

/**
 The status a site that fails answers.
 */
const SERVER_ERROR = 500;

/**
 The status of a file a site does not have.
 */
const NOT_FOUND = 404;

/**
 How many requests a site that starts refusing later serves first.
 */
const SERVED_BEFORE_REFUSING = 2;

/**
 What a site answers one request with, apart from the file.

 @param behaviour - how the site behaves

 @param path - path asked for

 @param earlier - requests the site has had before this one

 @returns the refusing status, or what else to do with the request

 @example
 ```ts
 treatmentOf({ behaviour: 'refuses files', path: '/a.jar', earlier: 0, }); // 429
 ```
 */
function treatmentOf({
  behaviour,
  path,
  earlier,
}: {
  readonly behaviour: SiteBehaviour;
  readonly path: string;
  readonly earlier: number;
},): number | 'serve' | 'close' | 'hang' | 'break off' {
  if (behaviour === 'refuses 429') return TOO_MANY_REQUESTS;
  if (behaviour === 'refuses 500') return SERVER_ERROR;
  if (behaviour === 'refuses files') return path.endsWith('.jar',) ? TOO_MANY_REQUESTS : 'serve';
  if (behaviour === 'refuses after two') return earlier < SERVED_BEFORE_REFUSING ? 'serve' : TOO_MANY_REQUESTS;
  if (behaviour === 'closes') return 'close';
  if (behaviour === 'hangs') return 'hang';
  if (behaviour === 'breaks off') return 'break off';
  return 'serve';
}

/**
 Answers one request the way the site behaves.

 @param request - the request

 @param response - its answer

 @param treatment - what the behaviour makes of this request

 @param files - what the site holds, by path

 @example
 ```ts
 answer({ request, response, treatment: 'serve', files, });
 ```
 */
function answer({
  request,
  response,
  treatment,
  files,
}: {
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
  readonly treatment: ReturnType<typeof treatmentOf>;
  readonly files: ReadonlyMap<string, Buffer>;
},): void {
  if (treatment === 'hang') return;
  if (treatment === 'close') {
    request.socket
      .destroy();
    return;
  }
  if ((typeof treatment) === 'number') {
    response.writeHead(treatment,);
    response.end();
    return;
  }
  /**
   Content of the file asked for, when the site has it.
   */
  const file = files.get(request.url ?? '/',);
  if (file === undefined) {
    response.writeHead(NOT_FOUND,);
    response.end();
    return;
  }
  response.writeHead(
    SERVED,
    { 'content-length': file.length, },
  );
  if (request.method === 'HEAD') {
    response.end();
    return;
  }
  if (treatment === 'break off') {
    response.write(
      file.subarray(
        0,
        Math.floor(file.length / 2,),
      ),
      function cut(): void {
        request.socket
          .destroy();
      },
    );
    return;
  }
  response.end(file,);
}

/**
 Where a listening server is reached.

 @param server - the server

 @returns its address, ending in a slash

 @throws {@link Error} When it listens on no port

 @example
 ```ts
 addressOf(server,); // 'http://127.0.0.1:41234/'
 ```
 */
function addressOf(server: Server,): string {
  /**
   Where the server came to listen.
   */
  const bound = server.address();
  if ((bound === null) || ((typeof bound) === 'string'))
    throw new Error(`a stand-in library site listens on no port: ${String(bound,)}`,);
  return `http://127.0.0.1:${String(bound.port,)}/`;
}

/**
 Starts a stand-in repository on a free port of this machine's own network.

 @param files - content by path, the leading slash included

 @returns the listening site, which serves until told otherwise

 @example
 ```ts
 const site = await startStandInSite({ files: new Map(), });
 site.behave('refuses 429',);
 ```
 */
export async function startStandInSite({
  files,
}: {
  readonly files: ReadonlyMap<string, Buffer>;
},): Promise<StandInSite> {
  /**
   How the site behaves, and what it has been asked since it was told so.
   */
  const state: {
    behaviour: SiteBehaviour;
    requests: string[];
    requestTimes: number[];
  } = {
    behaviour: 'serves',
    requests: [],
    requestTimes: [],
  };
  /**
   The listening server.
   */
  const server = createServer(function handle(
    request: IncomingMessage,
    response: ServerResponse,
  ): void {
    /**
     Path asked for.
     */
    const path = request.url ?? '/';
    /**
     What this request is in for, judged before it is counted.
     */
    const treatment = treatmentOf({
      behaviour: state.behaviour,
      path,
      earlier: state.requests
        .length,
    },);
    state.requests
      .push(path,);
    state.requestTimes
      .push(performance.now(),);
    answer({
      request,
      response,
      treatment,
      files,
    },);
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  return {
    address: addressOf(server,),
    behave(behaviour: SiteBehaviour,): void {
      state.behaviour = behaviour;
      state.requests = [];
      state.requestTimes = [];
    },
    requests(): readonly string[] {
      return state.requests;
    },
    requestTimes(): readonly number[] {
      return state.requestTimes;
    },
    async close(): Promise<void> {
      server.closeAllConnections();
      server.close();
      await once(
        server,
        'close',
      );
    },
  };
}

/**
 Starts a stand-in for a repository that holds nothing itself and sends every request on, as the Gradle plugin portal
 does with a file Maven Central holds.

 @param target - address of the site every request is sent to, ending in a slash

 @returns the site's address and the way to stop it

 @example
 ```ts
 const portal = await startRedirectingSite({ target: site.address, });
 ```
 */
export async function startRedirectingSite({
  target,
}: {
  readonly target: string;
},): Promise<Pick<StandInSite, 'address' | 'close'>> {
  /**
   The listening server.
   */
  const server = createServer(function sendOn(
    request: IncomingMessage,
    response: ServerResponse,
  ): void {
    response.writeHead(
      SEE_OTHER,
      {
        location: new URL(
          `.${request.url ?? '/'}`,
          target,
        ).href,
      },
    );
    response.end();
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  return {
    address: addressOf(server,),
    async close(): Promise<void> {
      server.closeAllConnections();
      server.close();
      await once(
        server,
        'close',
      );
    },
  };
}
