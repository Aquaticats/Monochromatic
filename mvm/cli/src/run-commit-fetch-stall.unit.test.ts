/**
 Controls for a checkout fetch that stalls before the caller's command starts:
 a local smart HTTP Git server that sends the first bytes of an answer and then
 nothing, the generated guest scripts run by this computer's shell and Git, and
 the retry lines they print on standard error.

 @module
 */

import {
  execFileSync,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import type { Socket, } from 'node:net';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  createHyperVRunCommitPort,
  RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,
  RUN_COMMIT_FETCH_BOUNDS,
  RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV,
  runCommitScriptOf,
  runCommitSetupScriptOf,
  setupScriptForPortOf,
} from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';
import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 Attempts one fetch makes on the same machine.
 */
const EXPECTED_FETCH_ATTEMPTS = RUN_COMMIT_FETCH_BOUNDS.attempts;

/**
 Short low-speed time a test gives Git, in seconds.
 */
const TEST_LOW_SPEED_TIME_SECONDS = 1;

/**
 Longest a case waits for a guest script before ending it, long enough for
 every short fetch attempt on a loaded computer and far below no bound at all.
 */
const GUEST_SCRIPT_BOUND_MS = 25_000;

/**
 Bytes of the backend's answer the stalled server writes before it stops.
 */
const STALLED_ANSWER_PREFIX_BYTES = 16;

/**
 Milliseconds a trickling server waits between one further byte of its answer.
 */
const TRICKLE_INTERVAL_MS = 100;

/**
 Line prefix of the guest script's one line per fetch attempt.
 */
const FETCH_ATTEMPT_LINE_PREFIX = 'mvm run-commit: fetch attempt ';

//endregion Constants

//region Git HTTP backend

/**
 Program Git ships for serving a repository over smart HTTP.
 */
const GIT_HTTP_BACKEND_PROGRAM = join(
  execFileSync(
    standingGitProgram,
    ['--exec-path',],
    { encoding: 'utf8', },
  ).trim(),
  'git-http-backend',
);

/**
 One answer the Git HTTP backend wrote.
 */
type BackendAnswer = {
  readonly body: Buffer;
  readonly headers: Record<string, string>;
  readonly status: number;
};

/**
 Reads what `git http-backend` answered one request of a bare repository.

 @param request - request received from Git

 @param url - parsed request URL

 @param repositoryRoot - folder holding the bare repository

 @returns status, headers and body
 */
async function backendAnswerOf({
  repositoryRoot,
  request,
  url,
}: {
  readonly repositoryRoot: string;
  readonly request: IncomingMessage;
  readonly url: URL;
}): Promise<BackendAnswer> {
  /**
   Request body chunks.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of request)
    chunks.push(Buffer.isBuffer(chunk,) ? chunk : Buffer.from(chunk as Uint8Array,),);
  /**
   Whole request body.
   */
  const body = Buffer.concat(chunks,);
  /**
   Header naming the Git protocol the client offers, when one is present.
   */
  const gitProtocol = request.headers['git-protocol'];
  /**
   Backend process answering this request.
   */
  const child = spawn(
    GIT_HTTP_BACKEND_PROGRAM,
    [],
    {
      env: {
        ...fixtureGitEnvironment(),
        CONTENT_LENGTH: String(body.length,),
        CONTENT_TYPE: ((typeof request.headers['content-type']) === 'string') ? request.headers['content-type'] : '',
        GIT_HTTP_EXPORT_ALL: '1',
        GIT_PROJECT_ROOT: repositoryRoot,
        ...(((typeof gitProtocol) === 'string') ? { HTTP_GIT_PROTOCOL: gitProtocol, } : {}),
        PATH_INFO: url.pathname,
        QUERY_STRING: url.search.startsWith('?',) ? url.search.slice(1,) : url.search,
        REMOTE_ADDR: '127.0.0.1',
        REQUEST_METHOD: request.method ?? 'GET',
      },
    },
  );
  /**
   Standard output chunks of the backend.
   */
  const outputChunks: Buffer[] = [];
  /**
   Standard error chunks of the backend.
   */
  const errorChunks: Buffer[] = [];
  child.stdout.on(
    'data',
    function collect(chunk: Buffer,): void {
      outputChunks.push(chunk,);
    },
  );
  child.stderr.on(
    'data',
    function collectError(chunk: Buffer,): void {
      errorChunks.push(chunk,);
    },
  );
  // The backend reads no body of a GET, so it may have ended before the empty body is written. The write then fails
  // with EPIPE, which says nothing about the answer: its exit status and its output do.
  child.stdin.on(
    'error',
    function collectWriteError(error: Error,): void {
      errorChunks.push(Buffer.from(`writing the request body: ${error.message}\n`,),);
    },
  );
  child.stdin.end(body,);
  const [exitCode] = await once(
    child,
    'close',
  ) as [unknown,];
  if (((typeof exitCode) !== 'number') || (exitCode !== 0))
    throw new Error(`git http-backend exited ${String(exitCode,)}: ${Buffer.concat(errorChunks,).toString('utf8',)}`,);
  /**
   Whole CGI answer of the backend.
   */
  const raw = Buffer.concat(outputChunks,);
  /**
   Where the CGI headers end.
   */
  const crlfEnd = raw.indexOf(Buffer.from('\r\n\r\n',),);
  /**
   Where a line-feed-only CGI header block ends.
   */
  const lfEnd = raw.indexOf(Buffer.from('\n\n',),);
  /**
   Offset of the chosen separator, or minus one when neither stands.
   */
  const headerEnd = ((crlfEnd !== (-1)) && ((lfEnd === (-1)) || (crlfEnd < lfEnd))) ? crlfEnd : lfEnd;
  /**
   Length of the chosen separator.
   */
  const separatorLength = (headerEnd === crlfEnd) ? 4 : 2;
  if (headerEnd === (-1))
    throw new Error(`git http-backend wrote no CGI header block: ${raw.toString('utf8',)}`,);
  /**
   CGI headers before the blank line.
   */
  const headerText = raw
    .subarray(
    0,
    headerEnd,
    )
    .toString('utf8',);
  /**
   Response headers the backend wrote.
   */
  const headers: Record<string, string> = {};
  /**
   Status the backend named, or the CGI default when it named none.
   */
  const result = { status: 200, };
  for (const rawLine of headerText.split('\n',)) {
    const line = rawLine.endsWith('\r',) ? rawLine.slice(0, -1,) : rawLine;
    /**
     Where the header name ends.
     */
    const colon = line.indexOf(':',);
    if (colon <= 0)
      continue;
    /**
     Header name.
     */
    const name = line
      .slice(
      0,
      colon,
      )
      .trim();
    /**
     Header value.
     */
    const value = line
      .slice(colon + 1,)
      .trim();
    if (name.toLowerCase() === 'status')
      result.status = Math.trunc(Number(value,),);
    else
      headers[name] = value;
  }
  return {
    body: raw.subarray(headerEnd + separatorLength,),
    headers,
    status: result.status,
  };
}

//endregion Git HTTP backend

//region Server

/**
 One local smart HTTP Git server and how many requests it saw.
 */
type GitServer = AsyncDisposable & {
  readonly requestCount: () => number;
  readonly url: string;
};

/**
 Starts a smart HTTP Git server on 127.0.0.1 over one bare repository.

 @param repositoryRoot - folder holding the bare repository named `origin.git`

 @param stallEveryRequest - answer every request with only the first bytes and no end

 @param stallFirstRequest - answer only the first request that way

 @param trickleEveryRequest - answer every request with its first bytes and then one byte at a time

 @param onStall - work done when a request stalls or trickles

 @returns the server and its repository URL
 */
async function startGitServer({
  onStall,
  repositoryRoot,
  stallEveryRequest = false,
  stallFirstRequest = false,
  trickleEveryRequest = false,
}: {
  readonly onStall?: () => Promise<void>;
  readonly repositoryRoot: string;
  readonly stallEveryRequest?: boolean;
  readonly stallFirstRequest?: boolean;
  readonly trickleEveryRequest?: boolean;
},): Promise<GitServer> {
  /**
   Requests received so far.
   */
  const requestCount = { value: 0, };
  /**
   Open connection sockets, ended when the server closes.
   */
  const sockets = new Set<Socket>();
  const server = createServer(function onRequest(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    requestCount.value += 1;
    const requestNumber = requestCount.value;
    void (async function answerRequest(): Promise<void> {
      try {
        /**
         Parsed request URL.
         */
        const url = new URL(
          request.url ?? '/',
          'http://127.0.0.1',
        );
        /**
         Whether this request is the stalled one.
         */
        const stalled = stallEveryRequest || (stallFirstRequest && (requestNumber === 1));
        /**
         Whether this request trickles instead of stalling.
         */
        const trickling = trickleEveryRequest;
        /**
         Answer of Git's HTTP backend for this request.
         */
        const answer = await backendAnswerOf({
          repositoryRoot,
          request,
          url,
        },);
        if (stalled || trickling) {
          if (onStall !== undefined)
            await onStall();
          response.writeHead(
            answer.status,
            answer.headers,
          );
          /**
           First bytes of the answer, fewer than the whole body so Git waits for more.
           */
          const prefix = answer.body.subarray(
            0,
            Math.min(
              STALLED_ANSWER_PREFIX_BYTES,
              Math.max(
                0,
                answer.body.length - 1,
              ),
            ),
          );
          response.write(prefix,);
          if (trickling) {
            let next = prefix.length;
            /**
             Timer writing one further byte of the answer at the trickle rate.
             */
            const trickle = setInterval(
              function writeOneByte(): void {
                if (next >= answer.body.length) {
                  clearInterval(trickle,);
                  return;
                }
                response.write(answer.body.subarray(next, next + 1,),);
                next += 1;
              },
              TRICKLE_INTERVAL_MS,
            );
            response.on(
              'close',
              function stopTrickle(): void {
                clearInterval(trickle,);
              },
            );
          }
          return;
        }
        response.writeHead(
          answer.status,
          answer.headers,
        );
        response.end(answer.body,);
      }
      catch (error: unknown) {
        if (!response.headersSent)
          response.writeHead(500,);
        response.end(String(error),);
      }
    }());
  },);
  server.on(
    'connection',
    function track(socket: Socket,): void {
      sockets.add(socket,);
      socket.on(
        'close',
        function untrack(): void {
          sockets.delete(socket,);
        },
      );
    },
  );
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Address the server bound.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the test Git HTTP server has no TCP address',);
  return {
    requestCount(): number {
      return requestCount.value;
    },
    url: `http://127.0.0.1:${String(address.port,)}/origin.git`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      await new Promise<void>(function closing(resolve, reject,) {
        server.close(function closed(error?: Error,) {
          if (error === undefined)
            resolve();
          else
            reject(error);
        },);
      },);
    },
  };
}

//endregion Server

//region Guest script

/**
 What one guest script run answered.
 */
type ScriptRun = {
  readonly stderr: string;
  readonly status: number;
  readonly stdout: string;
  readonly timedOut: boolean;
};

/**
 Runs one guest script with this computer's shell, ending it at the bound.

 @param script - guest script text

 @param env - environment the script runs with

 @param boundMs - longest the script may take

 @returns what it printed and its status
 */
async function runGuestScript({
  boundMs,
  env,
  script,
}: {
  readonly boundMs: number;
  readonly env: NodeJS.ProcessEnv;
  readonly script: string;
}): Promise<ScriptRun> {
  /**
   Child shell running the guest script in a group of its own.
   */
  const child = spawn(
    'sh',
    ['-c', script,],
    {
      detached: true,
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the child printed and whether the bound ended it.
   */
  const collected = {
    stderr: '',
    stdout: '',
    timedOut: false,
  };
  child.stdout.on(
    'data',
    function collect(chunk: Buffer,): void {
      collected.stdout += chunk.toString('utf8',);
    },
  );
  child.stderr.on(
    'data',
    function collectError(chunk: Buffer,): void {
      collected.stderr += chunk.toString('utf8',);
    },
  );
  /**
   Timer that ends a script that never ends.
   */
  const timer = setTimeout(
    function endStuckScript(): void {
      collected.timedOut = true;
      if (child.pid !== undefined) {
        try {
          process.kill(
            -child.pid,
            'SIGKILL',
          );
        }
        catch (error: unknown) {
          if (Error.isError(error,))
            child.kill('SIGKILL',);
        }
      }
      else
        child.kill('SIGKILL',);
    },
    boundMs,
  );
  const [status] = await once(
    child,
    'close',
  ) as [unknown,];
  clearTimeout(timer,);
  return {
    status: ((typeof status) === 'number') ? status : 1,
    stderr: collected.stderr,
    stdout: collected.stdout,
    timedOut: collected.timedOut,
  };
}

/**
 Which generated guest script a case runs.
 */
type ScriptMaker = (inputs: {
  readonly commit: string;
  readonly home: string;
  readonly remoteUrl: string;
  readonly repository: string;
},) => string;

/**
 Makes the two guest scripts that fetch the pushed commit, each in its own way.

 @returns the script makers by name
 */
function scriptMakers(): readonly { readonly make: ScriptMaker; readonly name: string; }[] {
  return [
    {
      name: runCommitScriptOf.name,
      make: ({ commit, home, remoteUrl, repository, },) => runCommitScriptOf({
        home,
        repositoryDir: repository,
        source: { commit, remoteUrl, },
        words: ['true',],
      },),
    },
    {
      name: runCommitSetupScriptOf.name,
      make: ({ commit, home, remoteUrl, repository, },) => runCommitSetupScriptOf({
        gitConfigPath: join(
          home,
          'machine',
          'gitconfig',
        ),
        home,
        repositoryDir: repository,
        source: { commit, remoteUrl, },
      },),
    },
  ];
}

/**
 Lines of the guest script's own fetch-attempt messages.

 @param stderr - standard error one run printed

 @returns those lines, in order
 */
function fetchAttemptLinesOf(stderr: string,): readonly string[] {
  return stderr
    .split('\n',)
    .filter(function isFetchAttemptLine(line: string,): boolean {
      return line.startsWith(FETCH_ATTEMPT_LINE_PREFIX,);
    },);
}

/**
 The environment one guest script runs with, with the short test low-speed
 time and without any low-speed value of this computer's own.

 @param home - disposable test home

 @param syncDirectory - folder holding the stand-in `sync`

 @returns the environment
 */
function guestEnvironmentOf({
  home,
  syncDirectory,
}: {
  readonly home: string;
  readonly syncDirectory: string;
},): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment({ leadingSearchDirectories: [syncDirectory,], },),
    GIT_HTTP_LOW_SPEED_LIMIT: undefined,
    GIT_HTTP_LOW_SPEED_TIME: undefined,
    HOME: home,
    [RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV]: String(TEST_LOW_SPEED_TIME_SECONDS,),
  };
}

//endregion Guest script

//region Cases

await describe({
  name: 'a checkout fetch that stalls ends, retries and fails as not started',
  concurrency: 1,
  children: [
    ...scriptMakers()
      .flatMap(function casesForMaker({ make, name, },) {
        return [
          it({
            name: `${name}: ends a trickling fetch, tries it again, and exits as the command did not start`,
            fn: async () => {
            /**
             One pushed commit and bare remote.
             */
              const fixture = await gitFixture();
            /**
             Stand-in `sync` under the fixture home.
             */
              const standIn = await installGuestSyncStandIn({ home: fixture.root, },);
            /**
             Server that trickles every request instead of answering it.
             */
              await using server = await startGitServer({
                repositoryRoot: fixture.root,
                trickleEveryRequest: true,
              },);
            /**
             Folder standing for the machine's checkout.
             */
              const repository = join(
                fixture.root,
                'machine',
                'repository',
              );
            /**
             Script running one fetch at a time.
             */
              const script = make({
                commit: fixture.commit,
                home: fixture.root,
                remoteUrl: server.url,
                repository,
              },);
            /**
             Result of running the script with the short low-speed time.
             */
              const ran = await runGuestScript({
                boundMs: GUEST_SCRIPT_BOUND_MS,
                env: guestEnvironmentOf({
                  home: fixture.root,
                  syncDirectory: standIn.directory,
                },),
                script,
              },);
              if (ran.timedOut)
                throw new Error(`the script did not end within ${String(GUEST_SCRIPT_BOUND_MS,)}ms; stderr was:\n${ran.stderr}`,);
              expect(ran.timedOut,).toBe(false,);
              expect(ran.status,).toBe(RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,);
            /**
             One line per fetch attempt the script printed.
             */
              const lines = fetchAttemptLinesOf(ran.stderr,);
              expect(lines,).toHaveLength(EXPECTED_FETCH_ATTEMPTS,);
              for (let attempt = 1; attempt <= EXPECTED_FETCH_ATTEMPTS; attempt += 1) {
                expect(lines[attempt - 1],).toContain(`fetch attempt ${String(attempt,)} of ${String(EXPECTED_FETCH_ATTEMPTS,)} failed`,);
              }
              expect(lines.at(-1),).toContain('giving up',);
              expect(server.requestCount(),).toBeGreaterThanOrEqual(EXPECTED_FETCH_ATTEMPTS,);
            },
          },),
          it({
            name: `${name}: removes a half-written shallow lock and checks out when the next try answers`,
            fn: async () => {
            /**
             One pushed commit and bare remote.
             */
              const fixture = await gitFixture();
            /**
             Stand-in `sync` under the fixture home.
             */
              const standIn = await installGuestSyncStandIn({ home: fixture.root, },);
            /**
             Folder standing for the machine's checkout.
             */
              const repository = join(
                fixture.root,
                'machine',
                'repository',
              );
            /**
             Server that stalls only its first request and answers later ones.
             */
              await using server = await startGitServer({
                onStall: async () => {
                  await mkdir(
                    join(
                      repository,
                      '.git',
                    ),
                    { recursive: true, },
                  );
                  await writeFile(
                    join(
                      repository,
                      '.git',
                      'shallow.lock',
                    ),
                    'half written by the ended fetch\n',
                  );
                },
                repositoryRoot: fixture.root,
                stallFirstRequest: true,
              },);
            /**
             Script checking out that commit.
             */
              const script = make({
                commit: fixture.commit,
                home: fixture.root,
                remoteUrl: server.url,
                repository,
              },);
            /**
             Result of running the script.
             */
              const ran = await runGuestScript({
                boundMs: GUEST_SCRIPT_BOUND_MS,
                env: guestEnvironmentOf({
                  home: fixture.root,
                  syncDirectory: standIn.directory,
                },),
                script,
              },);
              if (ran.timedOut)
                throw new Error(`the script did not end within ${String(GUEST_SCRIPT_BOUND_MS,)}ms; stderr was:\n${ran.stderr}`,);
              if (ran.status !== 0)
                throw new Error(`the script exited ${String(ran.status,)}; stderr was:\n${ran.stderr}`,);
              expect(ran.timedOut,).toBe(false,);
              expect(ran.status,).toBe(0,);
            /**
             One line per fetch attempt the script printed.
             */
              const lines = fetchAttemptLinesOf(ran.stderr,);
              expect(lines,).toHaveLength(2,);
              expect(lines[0],).toContain(`fetch attempt 1 of ${String(EXPECTED_FETCH_ATTEMPTS,)} failed`,);
              expect(lines[0],).toContain('trying again',);
              expect(lines[1],).toContain(`fetch attempt 2 of ${String(EXPECTED_FETCH_ATTEMPTS,)} succeeded`,);
              const shallowLockStands = existsSync(join(
                repository,
                '.git',
                'shallow.lock',
              ),);
              expect(shallowLockStands,).toBe(false,);
              expect(execFileSync(
                standingGitProgram,
                [
                  '-C',
                  repository,
                  'rev-parse',
                  'HEAD',
                ],
                { encoding: 'utf8', env: fixtureGitEnvironment(), },
              ).trim(),).toBe(fixture.commit,);
            },
          },),
          it({
            name: `${name}: leaves a healthy first fetch unchanged`,
            fn: async () => {
            /**
             One pushed commit and bare remote.
             */
              const fixture = await gitFixture();
            /**
             Stand-in `sync` under the fixture home.
             */
              const standIn = await installGuestSyncStandIn({ home: fixture.root, },);
            /**
             Server that answers every request healthily.
             */
              await using server = await startGitServer({ repositoryRoot: fixture.root, },);
            /**
             Folder standing for the machine's checkout.
             */
              const repository = join(
                fixture.root,
                'machine',
                'repository',
              );
            /**
             Script checking out that commit.
             */
              const script = make({
                commit: fixture.commit,
                home: fixture.root,
                remoteUrl: server.url,
                repository,
              },);
            /**
             Result of running the script.
             */
              const ran = await runGuestScript({
                boundMs: GUEST_SCRIPT_BOUND_MS,
                env: guestEnvironmentOf({
                  home: fixture.root,
                  syncDirectory: standIn.directory,
                },),
                script,
              },);
              if (ran.timedOut)
                throw new Error(`the script did not end within ${String(GUEST_SCRIPT_BOUND_MS,)}ms`,);
              expect(ran.timedOut,).toBe(false,);
              expect(ran.stderr,).toBe('',);
              expect(ran.status,).toBe(0,);
              expect(fetchAttemptLinesOf(ran.stderr,),).toEqual([],);
              expect(execFileSync(
                standingGitProgram,
                [
                  '-C',
                  repository,
                  'rev-parse',
                  'HEAD',
                ],
                { encoding: 'utf8', env: fixtureGitEnvironment(), },
              ).trim(),).toBe(fixture.commit,);
            },
          },),
        ];
      },),
    it({
      name: 'gives rented machines the GitHub-workflow low-speed limit and local-line machines the lower one',
      fn: async () => {
        /**
         One pushed commit source.
         */
        const source = {
          commit: 'a'.repeat(40,),
          remoteUrl: 'https://example.invalid/owner/repo.git',
        };
        /**
         Setup script of the rented default.
         */
        const rented = runCommitSetupScriptOf({ source, },);
        /**
         Setup script of a machine behind the owner's own line.
         */
        const local = setupScriptForPortOf({
          plan: {
            preparation: [],
            source,
          },
          port: createHyperVRunCommitPort(),
          templatePresent: false,
        },);
        expect(rented,).toContain(`if GIT_HTTP_LOW_SPEED_LIMIT=${String(RUN_COMMIT_FETCH_BOUNDS.rentedLowSpeedLimitBytesPerSecond,)} `,);
        expect(local,).toContain(`if GIT_HTTP_LOW_SPEED_LIMIT=${String(RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,)} `,);
        for (const script of [rented, local,]) expect(script,).not.toContain('export GIT_HTTP_LOW_SPEED',);
      },
    },),
  ],
},);

//endregion Cases
