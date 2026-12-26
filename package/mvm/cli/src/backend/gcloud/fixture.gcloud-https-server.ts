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
          catch (error: unknown) {
            // A body that is not JSON stays recorded as its raw text.
            entry.body = Error.isError(error,) ? raw : raw;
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

export {
  createGcloudHttpsWriteStandIn,
  type GcloudHttpsStandInFailure,
  type GcloudHttpsStandInOperation,
  type GcloudHttpsStandInRequest,
  type GcloudHttpsStandInResource,
  type GcloudHttpsWriteStandIn,
} from './fixture.gcloud-https-write-stand-in.ts';
