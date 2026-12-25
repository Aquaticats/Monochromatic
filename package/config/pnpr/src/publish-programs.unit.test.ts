/**
 Starts the plan and publish programs of the pnpr publish workflow as its jobs do, on this repository's own packages,
 against a registry that stands in on this machine and with no credential: the publish program only as a dry run.

 @module
 */

import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { SubprocessError, } from 'nano-spawn';

//region Fixtures

/**
 Repository root, five levels above this file.
 */
const ROOT = join(
  import.meta.dirname,
  '../../../..',
);

/**
 Version a package of this repository declares now.

 @param folder - Package folder.

 @returns Its manifest version.

 @example
 ```ts
 await versionOf('package/const/core');
 ```
 */
async function versionOf(folder: string,): Promise<string> {
  const manifest: unknown = JSON.parse(await readFile(
    join(
      ROOT,
      folder,
      'package.json',
    ),
    'utf8',
  ),);
  return (manifest as { readonly version: string; }).version;
}

/**
 A scratch folder removed on scope exit.

 @returns Handle to use with `await using`.

 @example
 ```ts
 await using folder = await scratchFolder();
 ```
 */
async function scratchFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const path = await mkdtemp(join(
    scratchRoot(),
    'pnpr-programs-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Runs one program of this package from the package folder, with these variables beside the inherited ones.

 @param args - Script path and its arguments.

 @param env - Variables to set.

 @returns Exit status and everything it printed.

 @example
 ```ts
 await runProgramHere({ args: ['src/plan-publish.ts'], env: {} });
 ```
 */
async function runProgramHere(
  {
    args,
    env,
  }: {
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  try {
    const { output, } = await spawn(
      process.execPath,
      args,
      {
        cwd: join(
          import.meta.dirname,
          '..',
        ),
        env,
      },
    );
    return {
      status: 0,
      output,
    };
  }
  catch (error) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      status: error.exitCode ?? 1,
      output: error.output,
    };
  }
}

/**
 A registry on this machine that knows one published version of one package and nothing else.

 @param name - Package it knows.

 @param version - Version it holds of it.

 @returns Its origin, and a way to stop it.

 @example
 ```ts
 await using registry = await standInRegistry({ name: '@monochromatic-dev/x', version: '1.0.0' });
 ```
 */
async function standInRegistry(
  {
    name,
    version,
  }: {
    readonly name: string;
    readonly version: string;
  },
): Promise<{
  readonly origin: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const server: Server = createServer(function answer(
    request,
    response,
  ) {
    if (request.url === `/npm/${name.replace('/', '%2f',)}`) {
      response.writeHead(
        200,
        { 'content-type': 'application/json', },
      );
      response.end(JSON.stringify({ versions: { [version]: {}, }, },),);
      return;
    }
    response.writeHead(404,);
    response.end('{}',);
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the stand-in registry has no port',);
  return {
    origin: `http://127.0.0.1:${address.port}`,
    async [Symbol.asyncDispose](): Promise<void> {
      server.close();
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'src/plan-publish.ts',
      children: [
        it({
          name: 'plans the named packages the registry lacks, as folders for the test shards and versions to publish',
          fn: async () => {
            const version = await versionOf('package/or-throw/core',);
            await using registry = await standInRegistry({
              name: '@monochromatic-dev/const-core',
              version: await versionOf('package/const/core',),
            },);
            await using folder = await scratchFolder();
            const output = join(
              folder.path,
              'output',
            );
            await writeFile(
              output,
              '',
            );
            const run = await runProgramHere({
              args: ['src/plan-publish.ts',],
              env: {
                PNPR_REGISTRY_ORIGIN: registry.origin,
                PNPR_PUBLISH_ONLY: '@monochromatic-dev/const-core,@monochromatic-dev/or-throw-core',
                GITHUB_OUTPUT: output,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(await readFile(
              output,
              'utf8',
            ),).toBe(`packages=package/or-throw/core\nplan=[{"name":"@monochromatic-dev/or-throw-core","folder":"package/or-throw/core","version":"${version}"}]\n`,);
          },
        },),
      ],
    },),
    describe({
      name: 'src/publish-tested-versions.ts',
      children: [
        it({
          name: 'on a dry run would publish the green tarball, names the red package and its failing line, and ends red',
          fn: async () => {
            const green = await versionOf('package/const/core',);
            const red = await versionOf('package/or-throw/core',);
            await using folder = await scratchFolder();
            const tested = join(
              folder.path,
              'tested',
            );
            const packed = join(
              folder.path,
              'packed/package',
            );
            await Promise.all([
              mkdir(
                tested,
                { recursive: true, },
              ),
              mkdir(
                packed,
                { recursive: true, },
              ),
            ],);
            await writeFile(
              join(
                packed,
                'package.json',
              ),
              JSON.stringify({
                name: '@monochromatic-dev/const-core',
                version: green,
              },),
            );
            await spawn(
              'tar',
              [
                '--create',
                '--gzip',
                '--file',
                join(
                  tested,
                  'const--core.tgz',
                ),
                '--directory',
                join(
                  folder.path,
                  'packed',
                ),
                'package',
              ],
            );
            const shared = {
              failingLines: [],
              untested: '',
            };
            await writeFile(
              join(
                tested,
                'results-1.json',
              ),
              JSON.stringify([
                {
                  ...shared,
                  folder: 'package/const/core',
                  verdict: 'green',
                  reason: '',
                  tarball: 'const--core.tgz',
                },
                {
                  ...shared,
                  folder: 'package/or-throw/core',
                  verdict: 'red',
                  reason: 'its test task ended with exit status 1',
                  failingLines: ['stand-in failing line',],
                  tarball: '',
                },
              ],),
            );
            const run = await runProgramHere({
              args: [
                'src/publish-tested-versions.ts',
                '--dry-run',
              ],
              env: {
                PNPR_TESTED_DIRECTORY: tested,
                PNPR_PLAN: JSON.stringify([
                  {
                    name: '@monochromatic-dev/const-core',
                    folder: 'package/const/core',
                    version: green,
                  },
                  {
                    name: '@monochromatic-dev/or-throw-core',
                    folder: 'package/or-throw/core',
                    version: red,
                  },
                ],),
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.output,).toContain(`dry run: would publish @monochromatic-dev/const-core@${green} from const--core.tgz`,);
            expect(run.output,).toContain('- @monochromatic-dev/or-throw-core: NotTestedGreenError: held back: its test task ended with exit status 1',);
            expect(run.output,).toContain('stand-in failing line',);
          },
        },),
      ],
    },),
  ],
},);
