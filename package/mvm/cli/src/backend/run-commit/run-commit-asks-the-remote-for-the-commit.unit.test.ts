/**
 Controls for the question whether a remote can fetch a commit: a local smart
 HTTP Git server over a bare repository serves commits by their hash, as GitHub
 does, and a stand-in `git` records every call that Git makes through the built
 code.

 @module
 */

import {
  execFile,
  execFileSync,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import type { Socket, } from 'node:net';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { commitSourceOf, } from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 A promisified `execFile` typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Starts one program and answers with what it printed once it ended.
 */
const execute = promisifyExecFile(execFile,);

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
 The Git environment a fixture's own commands run with, isolated from this computer.
 */
function fixtureEnvOf(root: string,): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: root,
  };
}

/**
 Runs one Git command with the standing Git and answers what it printed.

 @param root - folder the command runs in

 @param env - isolated environment

 @param words - words after `git`

 @returns standard output without its line end
 */
async function gitIn({
  env,
  words,
}: {
  readonly env: NodeJS.ProcessEnv;
  readonly words: readonly string[];
},): Promise<string> {
  const { stdout, } = await execute(
    standingGitProgram,
    [...words,],
    { env, },
  );
  return stdout.trim();
}

/**
 One answer of `git http-backend`.
 */
type BackendAnswer = {
  readonly body: Buffer;
  readonly headers: Record<string, string>;
  readonly status: number;
};

/**
 Reads what `git http-backend` answered one request of a bare repository.

 @param request - request received from Git

 @param repositoryRoot - folder holding the bare repository

 @param url - parsed request URL

 @param refusesFetchOf - commit whose upload-pack request the server refuses, as a remote that cannot finish fetching that tip does

 @returns status, headers and body
 */
async function backendAnswerOf({
  refusesFetchOf,
  repositoryRoot,
  request,
  url,
}: {
  readonly refusesFetchOf?: string;
  readonly repositoryRoot: string;
  readonly request: IncomingMessage;
  readonly url: URL;
},): Promise<BackendAnswer> {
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
  if ((refusesFetchOf !== undefined) && body.toString('utf8',).includes(refusesFetchOf,))
    return {
      body: Buffer.from('the server refuses this fetch\n',),
      headers: { 'Content-Type': 'text/plain', },
      status: 500,
    };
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
   Response headers the backend wrote.
   */
  const headers: Record<string, string> = {};
  /**
   Status the backend named, or the CGI default when it named none.
   */
  const result = { status: 200, };
  for (const rawLine of raw.subarray(
    0,
    headerEnd,
  ).toString('utf8',).split('\n',)) {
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
    const name = line.slice(
      0,
      colon,
    ).trim();
    /**
     Header value.
     */
    const value = line.slice(colon + 1,).trim();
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

/**
 One local smart HTTP Git server over one folder of bare repositories.
 */
type GitServer = AsyncDisposable & {
  /**
   Serves this many more requests, then answers no more.
   */
  readonly stopAfterRequests: (count: number) => void;
  /**
   URL of the bare repository named `origin.git`.
   */
  readonly url: string;
};

/**
 Starts a smart HTTP Git server on 127.0.0.1 over one folder holding `origin.git`.

 @param repositoryRoot - folder holding the bare repository

 @param refusesFetchOf - commit whose upload-pack request the server refuses

 @returns the server and its repository URL
 */
async function startGitServer({
  refusesFetchOf,
  repositoryRoot,
}: {
  readonly refusesFetchOf?: string;
  readonly repositoryRoot: string;
},): Promise<GitServer> {
  /**
   Requests received so far.
   */
  const requestCount = { value: 0, };
  /**
   Request number after which no more requests are answered; absent until asked to stop.
   */
  const stopping = { at: Number.POSITIVE_INFINITY, };
  /**
   Open connection sockets, ended when the server closes.
   */
  const sockets = new Set<Socket>();
  const server = createServer(function onRequest(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    requestCount.value += 1;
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
         Answer of Git's HTTP backend for this request.
         */
        const answer = await backendAnswerOf({
          ...((refusesFetchOf === undefined) ? {} : { refusesFetchOf, }),
          repositoryRoot,
          request,
          url,
        },);
        response.writeHead(
          answer.status,
          answer.headers,
        );
        response.end(answer.body,);
        if (requestCount.value >= stopping.at) {
          for (const socket of sockets)
            socket.destroy();
          server.close();
        }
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
    stopAfterRequests(count: number,): void {
      stopping.at = requestCount.value + count;
    },
    url: `http://127.0.0.1:${String(address.port,)}/origin.git`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      if (!server.listening)
        return;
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

/**
 Sets the process environment a built query runs Git in: a stand-in `git`
 that records every call before running the standing Git, no user
 configuration, and the fixture's home.

 @param root - fixture folder holding the stand-in and the log

 @returns disposable restoring the environment
 */
async function useLoggedGit({ root, }: { readonly root: string; },): Promise<{ readonly callsFile: string; } & Disposable> {
  /**
   Folder holding the stand-in executable.
   */
  const bin = join(
    root,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   File the stand-in appends one line per Git call to.
   */
  const callsFile = join(
    root,
    'git-calls.jsonl',
  );
  /**
   Stand-in program answering Git's own name.
   */
  const program = join(
    bin,
    'git',
  );
  await writeFile(
    program,
    `#!${process.execPath}\nconst fs = require('node:fs');\nconst cp = require('node:child_process');\nconst args = process.argv.slice(2);\nfs.appendFileSync(${JSON.stringify(callsFile,)}, String(args[2] ?? '') + '\\n');\nconst run = cp.spawnSync(${JSON.stringify(standingGitProgram,)}, args, { stdio: 'inherit' });\nprocess.exitCode = run.status ?? 1;\n`,
  );
  await chmod(
    program,
    0o700,
  );
  /**
   Environment before this scope.
   */
  const prior = {
    GIT_CONFIG_GLOBAL: process.env.GIT_CONFIG_GLOBAL,
    HOME: process.env.HOME,
    PATH: process.env.PATH,
  };
  process.env.PATH = `${bin}:/usr/bin:/bin`;
  process.env.HOME = root;
  process.env.GIT_CONFIG_GLOBAL = '/dev/null';
  return {
    callsFile,
    [Symbol.dispose](): void {
      if (prior.GIT_CONFIG_GLOBAL === undefined)
        delete process.env.GIT_CONFIG_GLOBAL;
      else
        process.env.GIT_CONFIG_GLOBAL = prior.GIT_CONFIG_GLOBAL;
      if (prior.HOME === undefined)
        delete process.env.HOME;
      else
        process.env.HOME = prior.HOME;
      if (prior.PATH === undefined)
        delete process.env.PATH;
      else
        process.env.PATH = prior.PATH;
    },
  };
}

/**
 Creates one bare repository that serves commits by hash, as GitHub does, and a
 checkout of it holding one pushed commit.

 @param root - fixture folder

 @param url - URL the checkout's `origin` names

 @returns the fixture's paths and pushed commit
 */
async function makePublishedFixture({
  root,
  url,
}: {
  readonly root: string;
  readonly url: (bare: string, work: string,) => string;
},): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly env: NodeJS.ProcessEnv;
  readonly work: string;
}> {
  /**
   Repository the checkout pushes to.
   */
  const bare = join(
    root,
    'origin.git',
  );
  /**
   Checkout the commit is made in.
   */
  const work = join(
    root,
    'work',
  );
  /**
   Environment in which Git reads no configuration of this computer.
   */
  const env = fixtureEnvOf(root,);
  for (const words of [
    ['init', '--bare', '--quiet', '--initial-branch=main', bare,],
    ['-C', bare, 'config', 'uploadpack.allowReachableSHA1InWant', 'true',],
    ['-C', bare, 'config', 'uploadpack.allowFilter', 'true',],
    ['init', '--quiet', '--initial-branch=main', work,],
    ['-C', work, 'config', 'user.email', 'test@example.invalid',],
    ['-C', work, 'config', 'user.name', 'Test',],
    ['-C', work, 'remote', 'add', 'origin', url(bare, work,),],
  ] as const) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command builds on the one before it
    await gitIn({
      env,
      words,
    },);
  }
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  for (const words of [
    ['-C', work, 'add', 'file.txt',],
    ['-C', work, 'commit', '--quiet', '--message', 'first', '--', 'file.txt',],
  ] as const) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command builds on the one before it
    await gitIn({
      env,
      words,
    },);
  }
  /**
   The pushed commit hash.
   */
  const commit = await gitIn({
    env,
    words: ['-C', work, 'rev-parse', 'HEAD',],
  },);
  await gitIn({
    env,
    words: ['-C', work, 'push', '--quiet', bare, 'main',],
  },);
  return {
    bare,
    commit,
    env,
    work,
  };
}

/**
 Commits one further change in a checkout and returns its hash.

 @param env - isolated Git environment

 @param work - checkout to commit in

 @param message - commit message

 @param content - new contents of `file.txt`

 @returns the new commit's full hash
 */
async function commitIn({
  content,
  env,
  message,
  work,
}: {
  readonly content: string;
  readonly env: NodeJS.ProcessEnv;
  readonly message: string;
  readonly work: string;
},): Promise<string> {
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    content,
  );
  for (const words of [
    ['-C', work, 'add', 'file.txt',],
    ['-C', work, 'commit', '--quiet', '--message', message, '--', 'file.txt',],
  ] as const) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command builds on the one before it
    await gitIn({
      env,
      words,
    },);
  }
  return await gitIn({
    env,
    words: ['-C', work, 'rev-parse', 'HEAD',],
  },);
}

/**
 Pushes the checkout's current commit to the bare repository's `main`.

 @param bare - bare repository

 @param env - isolated Git environment

 @param work - checkout to push from
 */
async function pushMainTo({
  bare,
  env,
  work,
}: {
  readonly bare: string;
  readonly env: NodeJS.ProcessEnv;
  readonly work: string;
},): Promise<void> {
  await gitIn({
    env,
    words: ['-C', work, 'push', '--quiet', bare, 'HEAD:refs/heads/main',],
  },);
}

/**
 The remote-touching calls the stand-in recorded, as words naming each call's
 Git subcommand.

 @param callsFile - file the stand-in wrote

 @returns one entry per Git call, holding the subcommand's name

 @example
 ```ts
 await gitCallsIn({ callsFile }); // ['ls-remote', 'fetch']
 ```
 */
async function gitCallsIn({ callsFile, }: { readonly callsFile: string; },): Promise<readonly string[]> {
  /**
   Whole log.
   */
  const text = await readFile(
    callsFile,
    'utf8',
  );
  return text
    .split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line.length > 0;
    },);
}

//endregion Fixtures

//region Cases

await describe({
  name: commitSourceOf.name,
  concurrency: 1,
  children: [
    it({
      name: 'accepts a commit a shallow clone holds although the branch moved on, with one listing and one fetch',
      fn: async () => {
        /**
         Fixture folder.
         */
        const root = await mkdtemp(join(
          scratchRoot(),
          'mvm-commit-published-',
        ),);
        /**
         Server placeholder once the fixture exists, since the checkout's URL is the server's.
         */
        const server = { url: '', };
        /**
         Published repository and checkout.
         */
        const fixture = await makePublishedFixture({
          root,
          url: () => server.url,
        },);
        const gitScope = await useLoggedGit({ root, },);
        using _git = gitScope;
        /**
         The commit the branch moved on to, not pushed yet.
         */
        const moved = await commitIn({
          content: 'two\n',
          env: fixture.env,
          message: 'second',
          work: fixture.work,
        },);
        /**
         Server refusing to fetch that moved tip, as a remote that cannot finish that fetch does.
         */
        await using started = await startGitServer({
          refusesFetchOf: moved,
          repositoryRoot: root,
        },);
        server.url = started.url;
        /**
         Shallow clone standing on the first commit.
         */
        const shallow = join(
          root,
          'shallow',
        );
        await gitIn({
          env: fixture.env,
          words: ['clone', '--quiet', '--depth=1', started.url, shallow,],
        },);
        await pushMainTo({
          bare: fixture.bare,
          env: fixture.env,
          work: fixture.work,
        },);
        expect(await gitIn({
          env: fixture.env,
          words: ['-C', shallow, 'rev-parse', 'HEAD',],
        },),).toBe(fixture.commit,);
        /**
         What the preflight answered.
         */
        const source = await commitSourceOf({ root: shallow, },);
        expect(source.commit,).toBe(fixture.commit,);
        expect(source.remoteUrl,).toBe(started.url,);
        /**
         Every Git call that reached the remote.
         */
        const remoteCalls = (await gitCallsIn({ callsFile: gitScope.callsFile, },))
          .filter(function reachesRemote(subcommand: string,): boolean {
            return (subcommand === 'ls-remote') || (subcommand === 'fetch');
          },);
        expect(remoteCalls,).toEqual(['ls-remote', 'fetch',],);
      },
    },),
    it({
      name: 'refuses an unpushed commit in a full clone',
      fn: async () => {
        /**
         Fixture folder.
         */
        const root = await mkdtemp(join(
          scratchRoot(),
          'mvm-commit-published-',
        ),);
        /**
         Server placeholder once the fixture exists.
         */
        const server = { url: '', };
        /**
         Published repository and checkout.
         */
        const fixture = await makePublishedFixture({
          root,
          url: () => server.url,
        },);
        const gitScope = await useLoggedGit({ root, },);
        using _git = gitScope;
        await using started = await startGitServer({ repositoryRoot: root, },);
        server.url = started.url;
        await gitIn({
          env: fixture.env,
          words: ['-C', fixture.work, 'remote', 'set-url', 'origin', started.url,],
        },);
        await pushMainTo({
          bare: fixture.bare,
          env: fixture.env,
          work: fixture.work,
        },);
        /**
         Full clone of the published commit.
         */
        const full = join(
          root,
          'full',
        );
        await gitIn({
          env: fixture.env,
          words: ['clone', '--quiet', started.url, full,],
        },);
        await gitIn({
          env: fixture.env,
          words: ['-C', full, 'config', 'user.email', 'test@example.invalid',],
        },);
        await gitIn({
          env: fixture.env,
          words: ['-C', full, 'config', 'user.name', 'Test',],
        },);
        /**
         Commit this clone made and never pushed.
         */
        const unpushed = await commitIn({
          content: 'unpushed\n',
          env: fixture.env,
          message: 'unpushed',
          work: full,
        },);
        /**
         Words of the refusal, empty when there was none.
         */
        const refusal = { words: '', };
        try {
          await commitSourceOf({ root: full, },);
        }
        catch (error: unknown) {
          refusal.words = String(error,);
        }
        expect(refusal.words,).toContain(`the commit ${unpushed} is not pushed to 'origin'`,);
        expect(refusal.words,).toContain('git push origin main',);
        expect(refusal.words,).not.toContain('did not answer',);
      },
    },),
    it({
      name: 'refuses an unpushed commit in a shallow clone',
      fn: async () => {
        /**
         Fixture folder.
         */
        const root = await mkdtemp(join(
          scratchRoot(),
          'mvm-commit-published-',
        ),);
        /**
         Server placeholder once the fixture exists.
         */
        const server = { url: '', };
        /**
         Published repository and checkout.
         */
        const fixture = await makePublishedFixture({
          root,
          url: () => server.url,
        },);
        const gitScope = await useLoggedGit({ root, },);
        using _git = gitScope;
        await using started = await startGitServer({ repositoryRoot: root, },);
        server.url = started.url;
        await gitIn({
          env: fixture.env,
          words: ['-C', fixture.work, 'remote', 'set-url', 'origin', started.url,],
        },);
        await pushMainTo({
          bare: fixture.bare,
          env: fixture.env,
          work: fixture.work,
        },);
        /**
         Shallow clone standing on the published commit.
         */
        const shallow = join(
          root,
          'shallow',
        );
        await gitIn({
          env: fixture.env,
          words: ['clone', '--quiet', '--depth=1', started.url, shallow,],
        },);
        await gitIn({
          env: fixture.env,
          words: ['-C', shallow, 'config', 'user.email', 'test@example.invalid',],
        },);
        await gitIn({
          env: fixture.env,
          words: ['-C', shallow, 'config', 'user.name', 'Test',],
        },);
        /**
         Commit this shallow clone made and never pushed.
         */
        const unpushed = await commitIn({
          content: 'unpushed\n',
          env: fixture.env,
          message: 'unpushed',
          work: shallow,
        },);
        /**
         Words of the refusal, empty when there was none.
         */
        const refusal = { words: '', };
        try {
          await commitSourceOf({ root: shallow, },);
        }
        catch (error: unknown) {
          refusal.words = String(error,);
        }
        expect(refusal.words,).toContain(`the commit ${unpushed} is not pushed to 'origin'`,);
        expect(refusal.words,).not.toContain('did not answer',);
      },
    },),
    it({
      name: 'says the remote did not answer when no server answers the listing',
      fn: async () => {
        /**
         Fixture folder.
         */
        const root = await mkdtemp(join(
          scratchRoot(),
          'mvm-commit-published-',
        ),);
        /**
         Server bound and closed again, so its port answers nobody.
         */
        const closed = createServer();
        await new Promise<void>(function listening(resolve,) {
          closed.listen(
            0,
            '127.0.0.1',
            resolve,
          );
        },);
        /**
         Address the closed server bound.
         */
        const address = closed.address();
        if ((address === null) || ((typeof address) === 'string'))
          throw new Error('the closed test server has no TCP address',);
        /**
         URL nobody answers.
         */
        const deadUrl = `http://127.0.0.1:${String(address.port,)}/origin.git`;
        await new Promise<void>(function closing(resolve, reject,) {
          closed.close(function closedIt(error?: Error,) {
            if (error === undefined)
              resolve();
            else
              reject(error);
          },);
        },);
        /**
         Published repository with a checkout naming the dead remote.
         */
        const fixture = await makePublishedFixture({
          root,
          url: () => deadUrl,
        },);
        const gitScope = await useLoggedGit({ root, },);
        using _git = gitScope;
        /**
         Words of the refusal, empty when there was none.
         */
        const refusal = { words: '', };
        try {
          await commitSourceOf({ root: fixture.work, },);
        }
        catch (error: unknown) {
          refusal.words = String(error,);
        }
        expect(refusal.words,).toContain('did not answer',);
        expect(refusal.words,).not.toContain('is not pushed',);
      },
    },),
    it({
      name: 'says the remote did not answer when it stops before the fetch',
      fn: async () => {
        /**
         Fixture folder.
         */
        const root = await mkdtemp(join(
          scratchRoot(),
          'mvm-commit-published-',
        ),);
        /**
         Server placeholder once the fixture exists.
         */
        const server = { url: '', };
        /**
         Published repository and checkout.
         */
        const fixture = await makePublishedFixture({
          root,
          url: () => server.url,
        },);
        const gitScope = await useLoggedGit({ root, },);
        using _git = gitScope;
        await using started = await startGitServer({ repositoryRoot: root, },);
        server.url = started.url;
        await gitIn({
          env: fixture.env,
          words: ['-C', fixture.work, 'remote', 'set-url', 'origin', started.url,],
        },);
        await pushMainTo({
          bare: fixture.bare,
          env: fixture.env,
          work: fixture.work,
        },);
        /**
         Shallow clone standing on the first commit.
         */
        const shallow = join(
          root,
          'shallow',
        );
        await gitIn({
          env: fixture.env,
          words: ['clone', '--quiet', '--depth=1', started.url, shallow,],
        },);
        await commitIn({
          content: 'two\n',
          env: fixture.env,
          message: 'second',
          work: fixture.work,
        },);
        await pushMainTo({
          bare: fixture.bare,
          env: fixture.env,
          work: fixture.work,
        },);
        started.stopAfterRequests(1,);
        /**
         Words of the refusal, empty when there was none.
         */
        const refusal = { words: '', };
        try {
          await commitSourceOf({ root: shallow, },);
        }
        catch (error: unknown) {
          refusal.words = String(error,);
        }
        expect(refusal.words,).toContain('did not answer',);
        expect(refusal.words,).not.toContain('is not pushed',);
      },
    },),
  ],
},);

//endregion Cases
