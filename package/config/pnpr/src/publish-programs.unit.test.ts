/**
 Starts the plan, pack and publish programs of the pnpr publish workflow as its jobs do, on this repository's own
 packages, against a registry that stands in on this machine and with no credential: the publish program only as a dry
 run.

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

/**
 Runs the publish program as a dry run over two planned packages: `const-core`, packed, and `or-throw-core`, held as
 given.

 @param folder - Scratch folder for its files.

 @param second - How the plan holds the second package.

 @returns Status and output.

 @example
 ```ts
 await runDryPublish({ folder, second: 'red' });
 ```
 */
async function runDryPublish(
  {
    folder,
    second,
  }: {
    readonly folder: string;
    readonly second: 'red' | 'waiting';
  },
): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  const version = await versionOf('package/const/core',);
  const packedFolder = join(
    folder,
    'packed',
  );
  const source = join(
    folder,
    'source/package',
  );
  await Promise.all([
    mkdir(
      packedFolder,
      { recursive: true, },
    ),
    mkdir(
      source,
      { recursive: true, },
    ),
  ],);
  await writeFile(
    join(
      source,
      'package.json',
    ),
    JSON.stringify({
      name: '@monochromatic-dev/const-core',
      version,
    },),
  );
  await spawn(
    'tar',
    [
      '--create',
      '--gzip',
      '--file',
      join(
        packedFolder,
        'const--core.tgz',
      ),
      '--directory',
      join(
        folder,
        'source',
      ),
      'package',
    ],
  );
  await writeFile(
    join(
      packedFolder,
      'results.json',
    ),
    JSON.stringify([{
      folder: 'package/const/core',
      tarball: 'const--core.tgz',
      reason: '',
    },],),
  );
  return await runProgramHere({
    args: [
      'src/publish-packed-versions.ts',
      '--dry-run',
    ],
    env: {
      PNPR_PACKED_DIRECTORY: packedFolder,
      PNPR_PLAN: JSON.stringify([
        {
          name: '@monochromatic-dev/const-core',
          folder: 'package/const/core',
          version,
          hold: 'none',
          reason: '',
          untested: '',
        },
        {
          name: '@monochromatic-dev/or-throw-core',
          folder: 'package/or-throw/core',
          version: await versionOf('package/or-throw/core',),
          hold: second,
          reason: `stand-in ${second} reason`,
          untested: '',
        },
      ],),
    },
  },);
}

/**
 A results entry as the step before the plan writes it.

 @param folder - Package folder.

 @param verdict - Verdict of the push checks.

 @returns The entry.

 @example
 ```ts
 resultOf({ folder: 'package/const/core', verdict: 'passed' });
 ```
 */
function resultOf(
  {
    folder,
    verdict,
  }: {
    readonly folder: string;
    readonly verdict: 'passed' | 'red' | 'unproven';
  },
): Readonly<Record<string, string>> {
  return {
    folder,
    verdict,
    reason: verdict === 'passed' ? '' : `stand-in ${verdict} reason`,
    untested: '',
  };
}

/**
 Runs the plan program on some configured names against a registry that holds only one version of one of them.

 @param folder - Scratch folder for its files.

 @param only - Names the run is limited to.

 @param results - What the push checks passed.

 @param held - The one release the registry holds.

 @param extra - More variables.

 @returns Its status and its two outputs.

 @example
 ```ts
 await runPlan({ folder, only: [], results: [], held: { name: '@monochromatic-dev/x', version: '1.0.0' } });
 ```
 */
async function runPlan(
  {
    folder,
    only,
    results,
    held,
    extra = {},
  }: {
    readonly folder: string;
    readonly only: readonly string[];
    readonly results: readonly Readonly<Record<string, string>>[];
    readonly held: {
      readonly name: string;
      readonly version: string;
    };
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<{
  readonly status: number;
  readonly planned: readonly Readonly<Record<string, string>>[];
  readonly pack: string;
}> {
  await using registry = await standInRegistry(held,);
  const output = join(
    folder,
    'output',
  );
  const resultsFile = join(
    folder,
    'results.json',
  );
  await Promise.all([
    writeFile(
      output,
      '',
    ),
    writeFile(
      resultsFile,
      JSON.stringify(results,),
    ),
  ],);
  const run = await runProgramHere({
    args: ['src/plan-publish.ts',],
    env: {
      PNPR_REGISTRY_ORIGIN: registry.origin,
      PNPR_PUBLISH_ONLY: only.join(',',),
      PNPR_RESULTS_FILE: resultsFile,
      GITHUB_OUTPUT: output,
      ...extra,
    },
  },);
  const lines = (await readFile(
    output,
    'utf8',
  )).split('\n',);
  const valueOf = (name: string,): string => lines.find(function starts(line,) {
    return line.startsWith(`${name}=`,);
  },)
    ?.slice(name.length + 1,)
    ?? '';
  return {
    status: run.status,
    planned: JSON.parse(valueOf('plan',) || '[]',) as readonly Readonly<Record<string, string>>[],
    pack: valueOf('pack',),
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
          name: 'plans every version the registry lacks, not only what the last push changed, so what a replaced run never published comes with the next one',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runPlan({
              folder: folder.path,
              only: [
                '@monochromatic-dev/const-core',
                '@monochromatic-dev/or-throw-core',
                '@monochromatic-dev/caught-value-core',
              ],
              // The registry holds an older version of one package: its bump was in a push whose run was replaced.
              held: {
                name: '@monochromatic-dev/or-throw-core',
                version: '0.0.0',
              },
              results: [
                resultOf({ folder: 'package/const/core', verdict: 'passed', },),
                resultOf({ folder: 'package/or-throw/core', verdict: 'passed', },),
                resultOf({ folder: 'package/caught-value/core', verdict: 'passed', },),
              ],
            },);
            expect(run.status,).toBe(0,);
            expect(run.planned
              .map(function toName(item,) {
                return item.name;
              },)
              .toSorted(function byName(
                left,
                right,
              ) {
                return String(left,).localeCompare(String(right,),);
              },),).toEqual([
                '@monochromatic-dev/caught-value-core',
                '@monochromatic-dev/const-core',
                '@monochromatic-dev/or-throw-core',
              ],);
            expect(run.planned
              .find(function isBumped(item,) {
                return item.name === '@monochromatic-dev/or-throw-core';
              },)
              ?.version,).toBe(await versionOf('package/or-throw/core',),);
          },
        },),
        it({
          name: 'builds only what the push checks passed with its missing dependencies, and says why each other waits or is held',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runPlan({
              folder: folder.path,
              only: [
                '@monochromatic-dev/const-core',
                '@monochromatic-dev/or-throw-core',
                '@monochromatic-dev/numeric-format-core',
                '@monochromatic-dev/caught-value-core',
                '@monochromatic-dev/null-record-core',
              ],
              held: {
                name: '@monochromatic-dev/null-record-core',
                version: await versionOf('package/null-record/core',),
              },
              results: [
                resultOf({ folder: 'package/const/core', verdict: 'passed', },),
                resultOf({ folder: 'package/or-throw/core', verdict: 'red', },),
                resultOf({ folder: 'package/numeric-format/core', verdict: 'passed', },),
                resultOf({ folder: 'package/caught-value/core', verdict: 'unproven', },),
              ],
            },);
            expect(
              Object.fromEntries(run.planned
                .map(function toPair(item,) {
                  return [
                    item.folder,
                    `${item.hold} ${item.reason}`.trim(),
                  ];
                },),),
            ).toEqual({
              'package/const/core': 'none',
              'package/or-throw/core': 'red stand-in red reason',
              'package/numeric-format/core': 'none',
              'package/caught-value/core': 'waiting stand-in unproven reason',
            },);
            // numeric-format needs or-throw, which is held, so only const is built.
            expect(run.pack,).toBe('package/const/core',);
          },
        },),
        it({
          name: 'waits for a package the push checks say nothing of, and builds everything in a rebuild check',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runPlan({
              folder: folder.path,
              only: ['@monochromatic-dev/const-core',],
              held: {
                name: '@monochromatic-dev/null-record-core',
                version: '0.0.0',
              },
              results: [],
              extra: { PNPR_REBUILD_CHECK: 'true', },
            },);
            expect(run.planned[0]?.hold,).toBe('waiting',);
            expect(run.pack,).toBe('package/const/core',);
          },
        },),
      ],
    },),
    describe({
      name: 'src/pack-planned-versions.ts',
      children: [
        it({
          name: 'leaves an empty result list when the plan names nothing to build',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runProgramHere({
              args: ['src/pack-planned-versions.ts',],
              env: {
                PNPR_PACK: '',
                PNPR_PACKED_DIRECTORY: folder.path,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(await readFile(
              join(
                folder.path,
                'results.json',
              ),
              'utf8',
            ),).toBe('[]\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'src/publish-packed-versions.ts',
      children: [
        it({
          name: 'on a dry run would publish the packed tarball, names the failed package and why, and ends red',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runDryPublish({
              folder: folder.path,
              second: 'red',
            },);
            expect(run.status,).toBe(1,);
            expect(run.output,).toContain(`dry run: would publish @monochromatic-dev/const-core@${await versionOf('package/const/core',)} from const--core.tgz`,);
            expect(run.output,).toContain('- @monochromatic-dev/or-throw-core: HeldBackError: held back: stand-in red reason',);
          },
        },),
        it({
          name: 'ends green when the only package left out waits for the push checks, and names it',
          fn: async () => {
            await using folder = await scratchFolder();
            const run = await runDryPublish({
              folder: folder.path,
              second: 'waiting',
            },);
            expect(run.status,).toBe(0,);
            expect(run.output,).toContain('1 version(s) wait for the push checks and publish from a later run: @monochromatic-dev/or-throw-core',);
          },
        },),
      ],
    },),
  ],
},);
