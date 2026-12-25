/**
 What the tests of the pnpr publish workflow's step programs stand on: a scratch folder, a stand-in `docker` that only records, a
 program of this package run from its source with the variables of a step alone, and a server of the test's own on this machine.

 Stand-ins claim nothing about the real Docker or a real registry.

 @module
 */

import { execFile, } from 'node:child_process';
import { once, } from 'node:events';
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
  type Server,
  type ServerResponse,
} from 'node:http';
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
  /* oxlint-disable promise/avoid-new -- execFile answers through a callback, and its error argument is the status of a program
     that failed, which is an answer here and not a rejection. */
  return await new Promise<EndedProgram>(function run(resolve,) {
    execFile(
      process.execPath,
      [join(import.meta.dirname, program,),],
      {
        cwd,
        env: {
          PATH: [standIns, dirname(process.execPath,), '/usr/bin', '/bin',].join(delimiter,),
          ...env,
        },
        timeout: PROGRAM_SECONDS * MILLISECONDS_PER_SECOND,
        killSignal: 'SIGKILL',
      },
      function answer(error, stdout, stderr,) {
        resolve({
          status: error === null ? 0 : (((typeof error.code) === 'number') ? error.code : -1),
          stdout: String(stdout,),
          stderr: String(stderr,),
        },);
      },
    );
  },);
  /* oxlint-enable promise/avoid-new */
}

/**
 A server of the test's own on this machine, whose every request the handler answers.

 @param handle - answers one request with its whole body read

 @returns the server's origin and its disposer

 @example
 ```ts
 await using server = await serve(function ready(_request, response,) { response.end(); },);
 ```
 */
export async function serve(
  handle: (request: IncomingMessage, response: ServerResponse, body: string,) => void,
): Promise<{
  readonly origin: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const server: Server = createServer(function answer(request, response,) {
    const chunks: Buffer[] = [];
    request.on('data', function keep(chunk: Buffer,) {
      chunks.push(chunk,);
    },);
    request.on('end', function done() {
      handle(request, response, Buffer.concat(chunks,).toString('utf8',),);
    },);
  },);
  server.listen(0, '127.0.0.1',);
  await once(server, 'listening',);
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string')) throw new Error('the test server has no port',);
  return {
    origin: `http://127.0.0.1:${String(address.port,)}`,
    async [Symbol.asyncDispose](): Promise<void> {
      server.closeAllConnections();
      server.close();
      await once(server, 'close',);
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
