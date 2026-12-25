/**
 Starts the built `search-fetch-mcp` command as an MCP client does: a process with a home and work folder of its own,
 a request on standard input, the answer on standard output, and the end of its input.

 The child is given no provider key and no tool is called, so no search provider is reached.

 @module
 */

import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { createInterface, } from 'node:readline';
import { fileURLToPath, } from 'node:url';

import {
  META_SERVER_INFO,
  protocolVersionRequest,
} from '@monochromatic-dev/mcp-stdio/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

//region Constants

/**
 Built command a client starts.
 */
const SERVER_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 Name the server gives itself.
 */
const SERVER_NAME = 'search-fetch-mcp';

/**
 One `server/discover` request as the line a client writes.
 */
const DISCOVER_LINE = `${JSON.stringify(protocolVersionRequest({ id: 1, method: 'server/discover', },),)}\n`;

/**
 Bound of one server run, so a server that never answers or never exits fails its case.
 */
const SERVER_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Environment of a server that has `folder` as its home and none of this process's credentials.

 @param folder - disposable home and work folder

 @returns variables of the child

 @example
 ```ts
 environmentWithHome('/a/disposable/folder');
 ```
 */
function environmentWithHome(folder: string,): NodeJS.ProcessEnv {
  return {
    ...environmentACheckChildIsGiven({
      folder,
      home: folder,
      runtime: folder,
      temporary: folder,
    },),
    DEEPSEEK_API_KEY: '',
    EXA_API_KEY: '',
    LINKUP_API_KEY: '',
    ENV_LOCAL_JSON_PATH: join(folder, 'absent-env-local.json',),
    PI_CODING_AGENT_DIR: undefined,
  };
}

/**
 Fail as soon as the server ends while its answer is still awaited.

 @param server - running server

 @returns never; rejects when the server ends

 @throws Error when the server exits 0 without the awaited answer, or the subprocess failure when it fails

 @example
 ```ts
 await Promise.race([answer, endedBeforeAnswering(server)]);
 ```
 */
async function endedBeforeAnswering(server: Promise<unknown>,): Promise<never> {
  await server;
  throw new Error('the server exited before it answered',);
}

//endregion Helpers

await describe({
  name: 'the started search-fetch-mcp command',
  children: [
    it({
      name: 'answers server/discover with its name and manifest version, then exits 0 when its input ends',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'search-fetch-mcp-started-', },);
        /**
         Running server with piped input and output.
         */
        const server = spawn(process.execPath, [SERVER_PATH,], {
          cwd: folder.path,
          env: environmentWithHome(folder.path,),
          timeout: SERVER_DEADLINE_MS,
        },);
        /**
         Process whose input this case writes.
         */
        const { stdin, stdout, } = await server.nodeChildProcess;
        if ((stdin === null) || (stdout === null))
          throw new Error('the server was started without pipes',);
        /**
         Lines the server writes to standard output.
         */
        const lines = createInterface({ input: stdout, },);
        /**
         First line, awaited while the input stays open as a client keeps it.
         */
        const firstLine = once(lines, 'line',) as Promise<[string,]>;
        stdin.write(DISCOVER_LINE,);
        const [answer,] = await Promise.race([
          firstLine,
          endedBeforeAnswering(server,),
        ],);
        stdin.end();
        /**
         Finished run, which rejects on any exit status but 0.
         */
        const finished = await server;
        // Standard output belongs to the protocol, so the answer is all of it.
        expect(finished.stdout,).toBe(answer,);

        /**
         Identity the answer carries.
         */
        const { result, } = JSON.parse(answer,) as {
          readonly result: {
            readonly _meta: Readonly<Record<string, { readonly name: string; readonly version: string; }>>;
          };
        };
        /**
         Manifest whose version the server reports.
         */
        const manifest = JSON.parse(
          await readFile(new URL('../package.json', import.meta.url,), 'utf8',),
        ) as { readonly version: string; };
        expect(result._meta[META_SERVER_INFO]?.name,).toBe(SERVER_NAME,);
        expect(result._meta[META_SERVER_INFO]?.version,).toBe(manifest.version,);
      },
      timeout: SERVER_DEADLINE_MS,
    },),
    it({
      name: 'reads the configuration under its home, and answers nothing when that file is not JSON',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'search-fetch-mcp-started-', },);
        /**
         Configuration file the server looks for under its home.
         */
        const configPath = join(folder.path, '.pi', 'agent', 'extensions', 'pi-search-fetch.json',);
        await mkdir(dirname(configPath,), { recursive: true, },);
        await writeFile(configPath, 'not JSON\n', 'utf8',);
        /**
         How the run ended; only an exit status other than 0 rejects it.
         */
        const [ending,] = await Promise.allSettled([
          spawn(process.execPath, [SERVER_PATH,], {
            cwd: folder.path,
            env: environmentWithHome(folder.path,),
            input: DISCOVER_LINE,
            timeout: SERVER_DEADLINE_MS,
          },),
        ],);
        expect(ending.status,).toBe('rejected',);
        /**
         Failed run with what it printed.
         */
        const failure = (ending as PromiseRejectedResult).reason as SubprocessError;
        expect(failure.exitCode,).toBe(1,);
        expect(failure.stdout,).toBe('',);
        expect(failure.stderr,).toContain(configPath,);
      },
      timeout: SERVER_DEADLINE_MS,
    },),
  ],
},);
