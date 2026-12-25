/**
 What the tests of the pnpr publish workflow's step programs stand on: a scratch folder, a stand-in `docker` that only records, a
 program of this package run from its source with the variables of a step alone, and a server of the test's own on this machine.

 Stand-ins claim nothing about the real Docker or a real registry.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { createServer, } from 'node:http';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Seconds one program may take before the test ends it.
 */
const PROGRAM_SECONDS = 60;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The status of a program a signal ended, which has none of its own.
 */
const NO_STATUS = -1;

/**
 The mode of a stand-in program.
 */
const PROGRAM_MODE = 0o700;

/**
 A scratch folder removed on scope exit.

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = await scratchFolder();
 ```
 */
export async function scratchFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const path = await mkdtemp(join(scratchRoot(), 'pnpr-step-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes a `docker` that records its words, one a line, and ends with the given status.

 @param folder - the folder it is written in, which a test puts first on `PATH`

 @param status - what it ends with

 @returns the file that holds the words of every call

 @example
 ```ts
 const words = await writeStandInDocker({ folder, status: 0, });
 ```
 */
export async function writeStandInDocker({
  folder,
  status,
}: {
  readonly folder: string;
  readonly status: number;
},): Promise<string> {
  const record = join(folder, 'docker-words',);
  const program = join(folder, 'docker',);
  await writeFile(program, `#!/bin/sh\nprintf '%s\\n' "$@" >> '${record}'\nexit ${String(status,)}\n`,);
  await chmod(program, PROGRAM_MODE,);
  return record;
}

/**
 The words the stand-in `docker` was given, none when it was never started.

 @param record - the file it appends to

 @returns each word

 @example
 ```ts
 const words = await recordedWords(record,);
 ```
 */
export async function recordedWords(record: string,): Promise<readonly string[]> {
  try {
    return (await readFile(record, 'utf8',)).split('\n',).filter(function isAWord(word,) {
      return word !== '';
    },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT')) return [];
    throw error;
  }
}

/**
 How a program ended and what it printed.
 */
export type EndedProgram = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs one program of this package from its source, with only these variables and a `PATH` that finds the stand-ins first.

 @param program - the file name in `src/`

 @param cwd - the folder the step runs in

 @param standIns - the folder put first on `PATH`

 @param env - the step's variables

 @returns how it ended

 @example
 ```ts
 const ran = await runStepProgram({ program: 'start-image-check-registry.ts', cwd, standIns, env: {}, });
 ```
 */
export async function runStepProgram({
  program,
  cwd,
  standIns,
  env,
}: {
  readonly program: string;
  readonly cwd: string;
  readonly standIns: string;
  readonly env: Readonly<Record<string, string>>;
},): Promise<EndedProgram> {
  /**
   The stand-ins, this Node and the system's folders.
   */
  const searchPath = [
    standIns,
    dirname(process.execPath,),
    '/usr/bin',
    '/bin',
  ].join(delimiter,);
  /**
   The program as it runs, with nothing on its input.
   */
  const child = spawn(
    process.execPath,
    [join(import.meta.dirname, program,),],
    {
      cwd,
      env: {
        PATH: searchPath,
        ...env,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout: PROGRAM_SECONDS * MILLISECONDS_PER_SECOND,
      killSignal: 'SIGKILL',
    },
  );
  /**
   What standard output held, piece by piece.
   */
  const stdout: string[] = [];
  /**
   What standard error held, piece by piece.
   */
  const stderr: string[] = [];
  child.stdout
    .setEncoding('utf8',);
  child.stderr
    .setEncoding('utf8',);
  child.stdout
    .on(
      'data',
      function keepOutput(piece: string,) {
        stdout.push(piece,);
      },
    );
  child.stderr
    .on(
      'data',
      function keepError(piece: string,) {
        stderr.push(piece,);
      },
    );
  /**
   The status the program ended with, which a signal has none of.
   */
  const [status,] = (await once(
    child,
    'close',
  )) as [number | null,];
  return {
    status: status ?? NO_STATUS,
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
}

/**
 One request a server of the test's own got, as data.
 */
export type ServedRequest = {
  readonly method: string;
  readonly url: string;
  readonly host: string;
  readonly authorization: string;
  readonly body: string;
};

/**
 What the server answers a request with.
 */
export type ServedAnswer = {
  readonly status: number;
  readonly body?: string;
};

/**
 A server of the test's own on this machine, whose every request the handler answers.

 @param handle - answers one request, its whole body read

 @returns the server's origin and its disposer

 @example
 ```ts
 await using server = await serve(function ready() { return { status: 200, }; },);
 ```
 */
export async function serve(
  handle: (request: ServedRequest,) => ServedAnswer,
): Promise<{
  readonly origin: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The server, which reads a request's body whole before it asks the handler.
   */
  const server = createServer(async function answer(request, response,) {
    /**
     The body, piece by piece.
     */
    const pieces: string[] = [];
    request.setEncoding('utf8',);
    for await (const piece of request) pieces.push(String(piece,),);
    /**
     The handler's answer.
     */
    const answered = handle({
      method: request.method ?? '',
      url: request.url ?? '',
      host: request.headers
        .host
        ?? '',
      authorization: request.headers
        .authorization
        ?? '',
      body: pieces.join('',),
    },);
    response.writeHead(
      answered.status,
      { 'content-type': 'application/json', },
    );
    response.end(answered.body ?? '',);
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  /**
   Where the server listens.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string')) throw new Error('the test server has no port',);
  return {
    origin: `http://127.0.0.1:${String(address.port,)}`,
    async [Symbol.asyncDispose](): Promise<void> {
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
 Makes a folder shaped as the repository is for these programs: the configuration and the image recipe of the registry.

 @param folder - the folder to write in

 @param containerfile - the recipe's text

 @param config - the configuration's text

 @example
 ```ts
 await writeRegistryFiles({ folder, containerfile: 'FROM …', config: 'refs/heads/main', });
 ```
 */
export async function writeRegistryFiles({
  folder,
  containerfile,
  config,
}: {
  readonly folder: string;
  readonly containerfile: string;
  readonly config: string;
},): Promise<void> {
  const registry = join(folder, 'package', 'config', 'pnpr',);
  await mkdir(registry, { recursive: true, },);
  await Promise.all([
    writeFile(join(registry, 'Containerfile',), containerfile,),
    writeFile(join(registry, 'config.yaml',), config,),
  ],);
}
