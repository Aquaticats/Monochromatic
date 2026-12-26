/**
 A small HTTP server on 127.0.0.1, a disposable gcloud configuration folder and
 a stand-in `gcloud` on `PATH`, for the tests of the HTTPS read path.

 Every project id, account name and token here is made up for the test and
 never a real one.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import { join, } from 'node:path';
import { DatabaseSync, } from 'node:sqlite';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Types

/**
 How the HTTP server answers one request.
 */
export type GcloudHttpsHandler = (
  request: IncomingMessage,
  response: ServerResponse,
  url: URL,
) => unknown;

/**
 A running server and its address.
 */
export type RunningServer = AsyncDisposable & {
  /**
   Root URL ending at the compute v1 path.
   */
  readonly apiUrl: string;
  /**
   Requests received so far, method, path, query and parsed JSON body.
   */
  readonly requests: readonly {
    readonly authorization: string;
    readonly body?: unknown;
    readonly method: string;
    readonly query: string;
    readonly path: string;
  }[];
};

/**
 A test's gcloud configuration folder, stand-in command and state.
 */
export type GcloudHttpsFixture = AsyncDisposable & {
  readonly account: string;
  readonly bin: string;
  readonly callsFile: string;
  readonly configDir: string;
  readonly dir: string;
  readonly project: string;
  readonly cachedToken: string;
  readonly freshToken: string;
  /**
   Partial token written into the token database, or absent for missing.
   */
  setCachedToken: (state: {
    readonly account?: string;
    readonly expiryMs?: number;
    readonly token?: string;
  } | 'missing',) => Promise<void>;
  /**
   Every command line the stand-in `gcloud` was started with.
   */
  readonly calls: () => Promise<readonly string[]>;
};

//endregion Types

//region Server

/**
 Starts a server on a free 127.0.0.1 port and stops it when the scope ends.

 @param handler - what the server answers

 @returns the running server

 @example
 ```ts
 await using server = await startGcloudHttpsServer(handler);
 ```
 */
export async function startGcloudHttpsServer(handler: GcloudHttpsHandler,): Promise<RunningServer> {
  /**
   Requests the server received.
   */
  const requests: {
    authorization: string;
    body?: unknown;
    method: string;
    query: string;
    path: string;
  }[] = [];
  /**
   The HTTP server under test.
   */
  const server = createServer(function onRequest(
    request,
    response,
  ) {
    /**
     Parsed request URL.
     */
    const url = new URL(
      request.url ?? '/',
      'http://127.0.0.1',
    );
    /**
     Entry recorded for this request, with its body filled in once read.
     */
    const entry: {
      authorization: string;
      body?: unknown;
      method: string;
      query: string;
      path: string;
    } = {
      authorization: ((typeof request.headers
        .authorization) === 'string') ? request.headers
          .authorization : '',
      method: request.method ?? '',
      path: url.pathname,
      query: url.search,
    };
    requests.push(entry,);
    /**
     Raw request body chunks.
     */
    const chunks: Buffer[] = [];
    request.on(
      'data',
      function chunk(data: Buffer,) {
        chunks.push(data,);
      },
    );
    request.on(
      'end',
      function ended() {
        /**
         Raw body text.
         */
        const raw = Buffer.concat(chunks,)
          .toString('utf8',);
        if (raw !== '') {
          try {
            entry.body = JSON.parse(raw,);
          }
          catch {
            // A body that is not JSON stays recorded as its raw text.
            entry.body = raw;
          }
        }
        (request as IncomingMessage & { parsedJsonBody?: unknown; }).parsedJsonBody = entry.body;
        void Promise.resolve(handler(
          request,
          response,
          url,
        ),);
      },
    );
  },);
  /**
   Promise that settles when the server listens or falls to start.
   */
  const listening = Promise.withResolvers<undefined>();
  server.once(
    'error',
    listening.reject,
  );
  server.listen(
    0,
    '127.0.0.1',
    function listeningOn() {
      listening.resolve(undefined,);
    },
  );
  await listening.promise;
  /**
   Port the server listens on.
   */
  const address = server.address();
  /**
   Port number, or 0 when the address is not a TCP one.
   */
  const port = ((address !== null) && ((typeof address) === 'object')) ? address.port : 0;
  return {
    apiUrl: `http://127.0.0.1:${String(port,)}/compute/v1`,
    requests,
    async [Symbol.asyncDispose](): Promise<void> {
      server.closeAllConnections();
      /**
       Promise that settles when the server closes.
       */
      const closed = Promise.withResolvers<undefined>();
      server.close(function closedNow() {
        closed.resolve(undefined,);
      },);
      await closed.promise;
    },
  };
}

//endregion Server

//region Fixture

/**
 Arguments of one token database row.
 */
type TokenDatabaseRow = {
  /**
   Account the token belongs to.
   */
  readonly account: string;
  /**
   Expiry of the token, in milliseconds since the Unix epoch.
   */
  readonly expiryMs: number;
  /**
   Token text.
   */
  readonly token: string;
};

/**
 Writes a token database with one account row, or removes it.

 @param path - database path

 @param row - row to write, absent to remove the database

 @example
 ```ts
 await writeTokenDatabase({ path, row: { account, expiryMs, token } });
 ```
 */
async function writeTokenDatabase({
  path,
  row,
}: {
  readonly path: string;
  readonly row?: TokenDatabaseRow;
},): Promise<void> {
  await rm(
    path,
    { force: true, },
  );
  if (row === undefined)
    return;
  /**
   Database being filled.
   */
  using database = new DatabaseSync(path,);
  database.exec('CREATE TABLE access_tokens (account_id TEXT PRIMARY KEY, access_token TEXT, token_expiry TIMESTAMP, rapt_token TEXT, id_token TEXT)',);
  /**
   Expiry in the UTC text form gcloud writes.
   */
  const expiry = new Date(row.expiryMs,)
    .toISOString()
    .replace(
    'T',
    ' ',
    )
    .replace(
    'Z',
    '',
    );
  database.prepare('INSERT INTO access_tokens (account_id, access_token, token_expiry) VALUES (?, ?, ?)',)
    .run(
    row.account,
    row.token,
    expiry,
    );
}

/**
 Creates a disposable gcloud configuration folder, a token database with a
 still-valid token and stand-in `gcloud` on a PATH folder of its own.

 @param account - fake account name

 @param cachedToken - fake token in the token database

 @param freshToken - fake token gcloud prints when renewing

 @param project - fake project id

 @param tokenExpiryMs - expiry the cached token gets

 @returns the fixture

 @example
 ```ts
 await using made = await prepareGcloudHttpsFixture({});
 ```
 */
export async function prepareGcloudHttpsFixture({
  account = 'test-account@example.invalid',
  cachedToken = 'made-up-cached-token',
  freshToken = 'made-up-fresh-token',
  project = 'blue-example-project',
  tokenExpiryMs = Date.now() + (60 * 60
    * 1_000),
}: {
  readonly account?: string;
  readonly cachedToken?: string;
  readonly freshToken?: string;
  readonly project?: string;
  readonly tokenExpiryMs?: number;
} = {},): Promise<GcloudHttpsFixture> {
  /**
   Root folder of this test's files.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-gcloud-https-',
  ),);
  /**
   gcloud configuration folder named through CLOUDSDK_CONFIG.
   */
  const configDir = join(
    dir,
    'gcloud',
  );
  /**
   Folder first on PATH holding the stand-in command.
   */
  const bin = join(
    dir,
    'bin',
  );
  await mkdir(
    join(
      configDir,
      'configurations',
    ),
    { recursive: true, },
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  await writeFile(
    join(
      configDir,
      'active_config',
    ),
    'work\n',
  );
  await writeFile(
    join(
      configDir,
      'configurations',
      'config_work',
    ),
    `[core]\nproject = ${project}\naccount = ${account}\n`,
  );
  /**
   Path of the token database.
   */
  const tokenDatabase = join(
    configDir,
    'access_tokens.db',
  );
  await writeTokenDatabase({
    path: tokenDatabase,
    row: {
      account,
      expiryMs: tokenExpiryMs,
      token: cachedToken,
    },
  },);
  /**
   File the stand-in logs its calls to.
   */
  const callsFile = join(
    dir,
    'gcloud-calls.txt',
  );
  /**
   Stand-in `gcloud`, a Node script so no shell is needed.
   */
  const standInPath = join(
    bin,
    'gcloud',
  );
  /**
   Lines of the stand-in gcloud script.
   */
  const standInLines: readonly string[] = [
    `#!${process.execPath}`,
    "import { appendFileSync, } from 'node:fs';",
    'const args = process.argv.slice(2);',
    String.raw`appendFileSync(process.env.MVM_TEST_GCLOUD_CALLS, args.join(' ') + '\n');`,
    "if (args[0] === 'auth' && args[1] === 'print-access-token') {",
    "  if (process.env.MVM_TEST_GCLOUD_TOKEN_FAIL === '1') process.exit(1);",
    String.raw`  process.stdout.write(process.env.MVM_TEST_GCLOUD_TOKEN + '\n');`,
    '  process.exit(0);',
    '}',
    "if (args[0] === 'compute') {",
    "  process.stdout.write(process.env.MVM_TEST_GCLOUD_ANSWER ?? '[]');",
    '  process.exit(0);',
    '}',
    'process.exit(1);',
  ];
  await writeFile(
    standInPath,
    standInLines.join('\n',),
  );
  await chmod(
    standInPath,
    0o700,
  );
  return {
    account,
    bin,
    cachedToken,
    callsFile,
    configDir,
    dir,
    freshToken,
    project,
    async calls(): Promise<readonly string[]> {
      try {
        return (await readFile(
          callsFile,
          'utf8',
        )).split('\n',)
          .filter(function nonEmpty(line,) {
            return line !== '';
          },);
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT'))
          return [];
        throw error;
      }
    },
    async setCachedToken(state,): Promise<void> {
      if (state === 'missing') {
        await writeTokenDatabase({
          path: tokenDatabase,
        },);
        return;
      }
      await writeTokenDatabase({
        path: tokenDatabase,
        row: {
          account: state.account ?? account,
          expiryMs: state.expiryMs ?? (Date.now() + (60 * 60
            * 1_000)),
          token: state.token ?? cachedToken,
        },
      },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 One environment variable value to set, or absence to remove.
 */
type EnvironmentChange = {
  /**
   Variable name.
   */
  readonly name: string;
  /**
   Value to set, absent to remove the variable.
   */
  readonly value?: string;
};

/**
 Sets or removes one environment variable.

 @param change - name and value, value absent to remove
 */
function applyEnvironmentChange(change: EnvironmentChange,): void {
  if (change.value === undefined) {
    Reflect.deleteProperty(
      process.env,
      change.name,
    );
    return;
  }
  process.env[change.name] = change.value;
}

/**
 Runs work with this fixture's environment in place, restoring every variable
 afterwards.

 @param apiUrl - URL of the local compute server

 @param extra - extra variables for this case

 @param fixture - fixture whose configuration the child should read

 @param redirectFetch - whether global fetch is redirected to the local server instead of setting the local API URL

 @param work - work to run

 @returns what the work returns

 @example
 ```ts
 await withGcloudHttpsEnvironment({ apiUrl, fixture, work: async () => {} });
 ```
 */
export async function withGcloudHttpsEnvironment<Result,>({
  apiUrl,
  extra = {},
  fixture,
  redirectFetch = false,
  work,
}: {
  readonly apiUrl: string;
  readonly extra?: Readonly<Record<string, string>>;
  readonly fixture: GcloudHttpsFixture;
  readonly redirectFetch?: boolean;
  readonly work: () => Promise<Result>;
},): Promise<Result> {
  /**
   Variables this scope sets or removes.
   */
  const changes: EnvironmentChange[] = [
    {
      name: 'CLOUDSDK_CONFIG',
      value: fixture.configDir,
    },
    {
      name: 'MVM_GCLOUD_ANSWER_PAUSE_MS',
      value: '1',
    },
    {
      name: 'MVM_GCLOUD_ANSWER_WAIT_MS',
      value: '3000',
    },
    {
      name: 'MVM_GCLOUD_COMMAND',
    },
    {
      name: 'CLOUDSDK_ACTIVE_CONFIG_NAME',
    },
    {
      name: 'CLOUDSDK_CORE_ACCOUNT',
    },
    {
      name: 'CLOUDSDK_CORE_PROJECT',
    },
    {
      name: 'MVM_GCLOUD_COMPUTE_API_URL',
      ...(redirectFetch ? {} : { value: apiUrl, }),
    },
    {
      name: 'MVM_GCLOUD_PROJECT',
    },
    {
      name: 'MVM_TEST_GCLOUD_ANSWER',
      value: '[]',
    },
    {
      name: 'MVM_TEST_GCLOUD_CALLS',
      value: fixture.callsFile,
    },
    {
      name: 'MVM_TEST_GCLOUD_TOKEN',
      value: fixture.freshToken,
    },
    {
      name: 'MVM_TEST_GCLOUD_TOKEN_FAIL',
      value: '0',
    },
    {
      name: 'PATH',
      value: `${fixture.bin}:${process.env
        .PATH
        ?? '/usr/bin:/bin'}`,
    },
    {
      name: 'XDG_CACHE_HOME',
      value: join(
        fixture.dir,
        'cache',
      ),
    },
  ];
  for (const name of Object.keys(extra,)) {
    /**
     Value of this extra variable.
     */
    const value = extra[name];
    if (value !== undefined)
      changes.push({
        name,
        value,
      },);
  }
  /**
   Previous values of the variables touched here.
   */
  const previous: EnvironmentChange[] = changes.map(function previousOf(change,) {
    /**
     Value the variable held before this scope.
     */
    const value = process.env[change.name];
    return (value === undefined) ? { name: change.name, } : {
      name: change.name,
      value,
    };
  },);
  for (const change of changes)
    applyEnvironmentChange(change,);
  /**
   Original global fetch, restored when this scope ends.
   */
  const originalFetch = globalThis.fetch;
  if (redirectFetch) {
    globalThis.fetch = async function redirectedFetch(
      input,
      init,
    ): Promise<Response> {
      /**
       Request address before rewriting.
       */
      const raw = (input instanceof Request) ? input.url : String(input,);
      /**
       Parsed request address.
       */
      const url = new URL(raw,);
      /**
       Address of the local server with the same path and query.
       */
      const target = new URL(
        `${url.pathname}${url.search}`,
        apiUrl,
      );
      return await originalFetch(
        target,
        init,
      );
    };
  }
  /**
   Restores every touched variable and global fetch when this scope ends.
   */
  const restore = {
    [Symbol.dispose](): void {
      if (redirectFetch)
        globalThis.fetch = originalFetch;
      for (const change of previous)
        applyEnvironmentChange(change,);
    },
  };
  /**
   Disposable that restores every touched variable when this scope ends.
   */
  using _restore = restore;
  return await work();
}

//endregion Fixture

//region Write stand-in

/**
 One Compute Engine resource the write stand-in holds.
 */
export type GcloudHttpsStandInResource = {
  readonly name: string;
  readonly zone: string;
  labels: Record<string, string>;
  readonly status: string;
  readonly [field: string]: unknown;
};

/**
 One operation the write stand-in answers.
 */
export type GcloudHttpsStandInOperation = {
  readonly name: string;
  readonly zone: string;
  status: string;
  readonly error?: Record<string, unknown>;
  waitPolls: number;
};

/**
 What a refusal injected by a case asks the server to answer.
 */
export type GcloudHttpsStandInFailure =
  | {
    readonly kind: 'http';
    readonly status: number;
    readonly body: unknown
  }
    | {
      readonly kind: 'operation';
      readonly error: Record<string, unknown>
    };

/**
 State and handler of the Compute Engine write stand-in, extended from the same
 HTTP server fixture the read tests use.

 Every project, account and token is made up for the test.
 */
export type GcloudHttpsWriteStandIn = {
  readonly handler: GcloudHttpsHandler;
  readonly state: {
    readonly disks: Map<string, GcloudHttpsStandInResource>;
    readonly instances: Map<string, GcloudHttpsStandInResource>;
    readonly operations: Map<string, GcloudHttpsStandInOperation>;
    readonly requestIds: Map<string, { readonly operationName: string }>;
    /**
     Requests the stand-in received, with their parsed bodies.
     */
    readonly requests: {
      readonly body?: unknown;
      readonly method: string;
      readonly path: string;
      readonly query: string
    }[];
    /**
     Called for every request before the stand-in answers; returning a failure
     makes the server answer that refusal instead of acting.
     */
    failFor?: (request: {
      readonly body?: unknown;
      readonly method: string;
      readonly path: string;
      readonly query: string
    },) => GcloudHttpsStandInFailure | undefined;
    /**
     Mutating requests whose next success loses its answer by closing the
     connection; keyed by `METHOD path`.
     */
    readonly dropAnswerOnce: Set<string>;
    /**
     Wait polls an operation runs as RUNNING before it turns DONE.
     */
    waitPolls: number;
  };
};

/**
 Builds the stateful Compute Engine write stand-in over the same HTTP server
 fixture the reads use.

 @param options - wait polls each operation runs before it turns DONE

 @returns handler and state

 @example
 ```ts
 const standIn = createGcloudHttpsWriteStandIn();
 await using server = await startGcloudHttpsServer(standIn.handler);
 ```
 */
export function createGcloudHttpsWriteStandIn({
  waitPolls = 0,
}: {
  readonly waitPolls?: number;
} = {},): GcloudHttpsWriteStandIn {
  /**
   Operations made so far, numbered.
   */
  const counter = { next: 0, };
  const state: GcloudHttpsWriteStandIn['state'] = {
    disks: new Map(),
    dropAnswerOnce: new Set(),
    instances: new Map(),
    operations: new Map(),
    requestIds: new Map(),
    requests: [],
    waitPolls,
  };
  /**
   Answers one request with JSON.
   */
  function json(
    response: ServerResponse,
    status: number,
    body: unknown,
  ): void {
    response.writeHead(
      status,
      { 'content-type': 'application/json', },
    );
    response.end(JSON.stringify(body,),);
  }
  /**
   Starts one operation answer for a resource change.
   */
  function operationFor(
    zone: string,
    error?: Record<string, unknown>,
  ): GcloudHttpsStandInOperation {
    nextOperation += 1;
    /**
     Name of the new operation.
     */
    const name = `operation-${String(nextOperation,)}`;
    /**
     Operation record the stand-in holds.
     */
    const operation: GcloudHttpsStandInOperation = {
      error,
      name,
      status: (state.waitPolls === 0) ? 'DONE' : 'RUNNING',
      waitPolls: state.waitPolls,
      zone,
    };
    state.operations
      .set(
      name,
      operation,
    );
    return operation;
  }
  /**
   The operation body Google Cloud answers.
   */
  function operationBody(operation: GcloudHttpsStandInOperation,): Record<string, unknown> {
    return {
      ...((operation.error === undefined) ? {} : { error: operation.error, }),
      kind: 'compute#operation',
      name: operation.name,
      operationType: 'insert',
      status: operation.status,
      zone: `https://example.invalid/compute/v1/projects/stand-in/zones/${operation.zone}`,
    };
  }
  /**
   Resource record with zone and labels in the API's JSON shape.
   */
  function resourceRecord(resource: GcloudHttpsStandInResource,): Record<string, unknown> {
    return {
      ...resource,
      labels: resource.labels,
      zone: `https://example.invalid/compute/v1/projects/stand-in/zones/${resource.zone}`,
    };
  }
  /**
   Resource not-found body.
   */
  function notFoundBody(
    zone: string,
    kind: string,
    name: string,
  ): Record<string, unknown> {
    return {
      error: {
        code: 404,
        errors: [{
          code: 'notFound',
          message: `The resource 'projects/stand-in/zones/${zone}/${kind}/${name}' was not found`,
          reason: 'notFound',
        },],
        message: `The resource 'projects/stand-in/zones/${zone}/${kind}/${name}' was not found`,
      },
    };
  }
  /**
   Answers one out-of-band failure, or undefined when none applies.
   */
  function injectedFailure(
    request: {
      readonly body?: unknown;
      readonly method: string;
      readonly path: string;
      readonly query: string
    },
    response: ServerResponse,
  ): boolean {
    if (state.failFor === undefined)
      return false;
    /**
     Injected failure for this request.
     */
    const failure = state.failFor(request,);
    if (failure === undefined)
      return false;
    if (failure.kind === 'http') {
      json(
        response,
        failure.status,
        failure.body,
      );
      return true;
    }
    /**
     Zone the operation names.
     */
    const zone = request.path
      .split('/zones/',)[1]
      ?.split('/',)[0]
      ?? 'us-central1-a';
    /**
     Operation carrying the injected error.
     */
    const failed = operationFor(
      zone,
      failure.error,
    );
    failed.status = 'DONE';
    json(
      response,
      200,
      operationBody(failed,),
    );
    return true;
  }
  const handler: GcloudHttpsHandler = function handle(
    request,
    response,
    url,
  ) {
    /**
     Method of the request.
     */
    const method = request.method ?? 'GET';
    /**
     Path of the request below the API root.
     */
    const path = url.pathname
      .replace(
      /^\/compute\/v1/u,
      '',
    );
    /**
     Parsed body of this request, when it carried one.
     */
    const body = (request as IncomingMessage & { readonly parsedJsonBody?: unknown; }).parsedJsonBody;
    /**
     Request facts the failure hook and the state read.
     */
    const facts = {
      ...((body === undefined) ? {} : { body, }),
      method,
      path,
      query: url.search,
    };
    state.requests
      .push(facts,);
    if (injectedFailure(
      facts,
      response,
    )) return;
    /**
     Request id query value.
     */
    const requestId = url.searchParams
      .get('requestId',)
      ?? '';
    /**
     Mutating request key for the lost-answer option.
     */
    const mutationKey = `${method} ${path}`;
    /**
     Whether this request is a mutating call a repeat may repeat.
     */
    const mutating = ((method === 'POST') || (method === 'DELETE')
      || (method === 'PATCH'))
      && (!path.includes('/operations/',));
    if (mutating && (requestId !== '')) {
      /**
       Earlier answer of the same request id.
       */
      const earlier = state.requestIds
        .get(requestId,);
      if (earlier !== undefined) {
        /**
         Operation the earlier answer named.
         */
        const operation = state.operations
          .get(earlier.operationName,);
        json(
          response,
          200,
          operation === undefined ? {} : operationBody(operation,),
        );
        return;
      }
    }
    if ((method === 'POST') && path.endsWith('/wait',)) {
      /**
       Operation name the wait call names.
       */
      const operationName = path.split('/operations/',)[1]
        ?.replace(
        /\/wait$/u,
        '',
      )
        ?? '';
      /**
       Operation waited for.
       */
      const operation = state.operations
        .get(operationName,);
      if (operation === undefined) {
        json(
          response,
          404,
          notFoundBody(
            operationName,
            'operations',
            operationName,
          ),
        );
        return;
      }
      if (operation.status !== 'DONE') {
        if (operation.waitPolls <= 0)
          operation.status = 'DONE';
        else
          operation.waitPolls -= 1;
      }
      json(
        response,
        200,
        operationBody(operation,),
      );
      return;
    }
    if ((method === 'GET') && (path.endsWith('/zones') || path.endsWith('/machineTypes'))) {
      json(
        response,
        200,
        { items: path.endsWith('/zones')
          ? [{
            name: 'us-central1-a',
            status: 'UP',
          },]
          : [], },
      );
      return;
    }
    /**
     Match of a resource collection path.
     */
    const collection = /^\/projects\/[^/]+\/zones\/([^/]+)\/(disks|instances)(?:\/([^/]+))?$/u.exec(path,);
    if (collection === null) {
      json(
        response,
        404,
        notFoundBody(
          '',
          'paths',
          path,
        ),
      );
      return;
    }
    /**
     Zone of the path.
     */
    const zone = decodeURIComponent(collection[1] ?? '',);
    /**
     Resource kind of the path.
     */
    const kind = collection[2] ?? '';
    /**
     Name from the path, empty for the collection.
     */
    const name = decodeURIComponent(collection[3] ?? '',);
    /**
     Key of one resource in the store.
     */
    const key = `${zone}/${name}`;
    if ((method === 'GET') && (name === '')) {
      /**
       Store holding this kind.
       */
      const listStore = (kind === 'disks') ? state.disks : state.instances;
      json(
        response,
        200,
        { items: [...listStore.values()]
          .filter(function inZone(resource,) {
            return resource.zone === zone;
          },)
          .map(resourceRecord,), },
      );
      return;
    }
    if ((method === 'GET') && (name !== '')) {
      /**
       Store holding this kind.
       */
      const store = (kind === 'disks') ? state.disks : state.instances;
      /**
       Resource read.
       */
      const resource = store.get(key,);
      if (resource === undefined) {
        json(
          response,
          404,
          notFoundBody(
            zone,
            kind,
            name,
          ),
        );
        return;
      }
      json(
        response,
        200,
        resourceRecord(resource,),
      );
      return;
    }
    if ((method === 'POST') && (name === '')) {
      /**
       Store holding this kind.
       */
      const store = (kind === 'disks') ? state.disks : state.instances;
      /**
       Recorded body of the create.
       */
      const created = (body ?? {}) as Record<string, unknown>;
      /**
       Name the create asks for.
       */
      const createdName = ((typeof created.name) === 'string') ? created.name : '';
      /**
       Key of the resource to create.
       */
      const createdKey = `${zone}/${createdName}`;
      if (store.has(createdKey,)) {
        json(
          response,
          409,
          { error: {
            code: 409,
            errors: [{
              code: 'alreadyExists',
              message: `The resource 'projects/stand-in/zones/${zone}/${kind}/${createdName}' already exists`,
              reason: 'alreadyExists',
            },],
            message: `The resource 'projects/stand-in/zones/${zone}/${kind}/${createdName}' already exists`,
          }, },
        );
        return;
      }
      /**
       New resource the stand-in holds.
       */
      const resource: GcloudHttpsStandInResource = {
        ...created,
        labels: (created.labels ?? {}) as Record<string, string>,
        name: createdName,
        status: (kind === 'disks') ? 'READY' : 'RUNNING',
        zone,
      };
      store.set(
        createdKey,
        resource,
      );
      /**
       Operation of this create.
       */
      const operation = operationFor(zone,);
      if (requestId !== '')
        state.requestIds
          .set(
          requestId,
          { operationName: operation.name, },
        );
      if (state.dropAnswerOnce
        .delete(mutationKey,)) {
        response.socket
          ?.destroy();
        return;
      }
      json(
        response,
        200,
        operationBody(operation,),
      );
      return;
    }
    if ((method === 'DELETE') && (name !== '')) {
      /**
       Store holding this kind.
       */
      const store = (kind === 'disks') ? state.disks : state.instances;
      if (!store.has(key,)) {
        json(
          response,
          404,
          notFoundBody(
            zone,
            kind,
            name,
          ),
        );
        return;
      }
      store.delete(key,);
      /**
       Operation of this delete.
       */
      const operation = operationFor(zone,);
      if (requestId !== '')
        state.requestIds
          .set(
          requestId,
          { operationName: operation.name, },
        );
      if (state.dropAnswerOnce
        .delete(mutationKey,)) {
        response.socket
          ?.destroy();
        return;
      }
      json(
        response,
        200,
        operationBody(operation,),
      );
      return;
    }
    if ((method === 'PATCH') && (name !== '')
      && (kind === 'disks')) {
      /**
       Disk whose labels change.
       */
      const disk = state.disks
        .get(key,);
      if (disk === undefined) {
        json(
          response,
          404,
          notFoundBody(
            zone,
            kind,
            name,
          ),
        );
        return;
      }
      /**
       Patch body.
       */
      const patch = (body ?? {}) as Record<string, unknown>;
      disk.labels = {
        ...disk.labels,
        ...((patch.labels ?? {}) as Record<string, string>),
      };
      /**
       Operation of this patch.
       */
      const operation = operationFor(zone,);
      if (requestId !== '')
        state.requestIds
          .set(
          requestId,
          { operationName: operation.name, },
        );
      if (state.dropAnswerOnce
        .delete(mutationKey,)) {
        response.socket
          ?.destroy();
        return;
      }
      json(
        response,
        200,
        operationBody(operation,),
      );
      return;
    }
    json(
      response,
      400,
      { error: {
        code: 400,
        errors: [{
          code: 'invalid',
          message: 'stand-in did not understand this request',
          reason: 'invalid',
        },],
        message: 'stand-in did not understand this request',
      }, },
    );
  };
  return {
    handler,
    state,
  };
}

//endregion Write stand-in
