/**
 Starts the built `deps-cube` command as a user does: in a folder with a `pnpm-workspace.yaml` of one catalog entry,
 with its cache already holding what the command would otherwise ask npm and GitHub for.

 The command writes its report inside its own package folder, so it is run from an installed copy of the package's
 published files in a disposable folder, and nothing is written into this checkout.

 No network is asked: the child's `fetch` refuses, and its `PATH` holds no `gh`.

 @module
 */

import {
  cp,
  mkdir,
  readdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn from 'nano-spawn';

//region Constants

/**
 Folder of this package.
 */
const PACKAGE_DIRECTORY = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Dependencies linked at the root of this checkout, where an install puts what the package's own folder does not hold.
 */
const ROOT_DEPENDENCIES = join(PACKAGE_DIRECTORY, '../../../node_modules',);

/**
 Cache entries the recorded README run also reads, each with the place the command looks it up.
 */
const CACHE_FIXTURES = {
  registry: {
    from: 'cache-example-tiny-json-package.json',
    to: 'example-tiny-json/_pkg.json',
  },
  transitive: {
    from: 'cache-example-tiny-json-transitive.json',
    to: 'example-tiny-json/1.2.0.json',
  },
  repository: {
    from: 'cache-example-tiny-json-repo.json',
    to: 'invented-org/example-tiny-json/_repo.json',
  },
} as const;

/**
 Name of the one catalog entry, which the cache entries describe.
 */
const DEPENDENCY = 'example-tiny-json';

/**
 Version the catalog range resolves to among the cached versions.
 */
const VERSION = '1.2.0';

/**
 Catalog of the workspace the command is started in.
 */
const WORKSPACE_TEXT = `catalog:\n  '${DEPENDENCY}': '^${VERSION}'\n`;

/**
 Preloaded into the child so that asking the network fails the case instead of leaving this machine.
 */
const REFUSE_NETWORK = `data:text/javascript,${
  encodeURIComponent(
    'globalThis.fetch = async (url) => { throw new Error("this test asks no network, the command asked for " + url); };',
  )
}`;

/**
 Words before the report's path on the one line the command prints.
 */
const SAVED_PREFIX = 'Saved to ';

/**
 Assignment in the report that carries the probed values.
 */
const PROBES_OPENING = '<script>globalThis.__PROBES__ = ';

/**
 Closing of a script element in the report.
 */
const SCRIPT_CLOSING = ';</script>';

/**
 Milliseconds in one day, the unit of the report's ages.
 */
const MILLISECONDS_PER_DAY = 86_400_000;

/**
 Bound of the command run, which bundles the page's script before it writes.
 */
const COMMAND_DEADLINE_MS = 120_000;

//endregion Constants

//region Helpers

/**
 Put the files the package publishes into a folder, with its dependencies reachable, as an install does.

 @param folder - disposable folder receiving the installed copy

 @returns folder of the installed package

 @example
 ```ts
 await installPublishedFiles('/a/disposable/folder');
 ```
 */
async function installPublishedFiles(folder: string,): Promise<string> {
  /**
   Manifest naming the published files.
   */
  const manifest = JSON.parse(await readFile(join(PACKAGE_DIRECTORY, 'package.json',), 'utf8',),) as {
    readonly files: readonly string[];
  };
  /**
   Installed package folder.
   */
  const installed = join(folder, 'installed', 'package',);
  await mkdir(installed, { recursive: true, },);
  await Promise.all([
    ...['package.json', ...manifest.files,].map(async function copyPublished(published,): Promise<void> {
      await cp(join(PACKAGE_DIRECTORY, published,), join(installed, published,), { recursive: true, },);
    },),
    symlink(join(PACKAGE_DIRECTORY, 'node_modules',), join(installed, 'node_modules',),),
    symlink(ROOT_DEPENDENCIES, join(installed, '..', 'node_modules',),),
  ],);
  return installed;
}

/**
 Read one of the cache fixtures.

 @param name - fixture file under `asset/readme/files`

 @returns parsed fixture

 @example
 ```ts
 await readFixture('cache-example-tiny-json-repo.json');
 ```
 */
async function readFixture(name: string,): Promise<unknown> {
  return JSON.parse(await readFile(join(PACKAGE_DIRECTORY, 'asset/readme/files', name,), 'utf8',),) as unknown;
}

/**
 Whole days from a moment until now.

 @param moment - ISO 8601 moment

 @returns days, rounded down

 @example
 ```ts
 wholeDaysSince('2020-01-01T00:00:00.000Z');
 ```
 */
function wholeDaysSince(moment: string,): number {
  return Math.floor((Date.now() - Date.parse(moment,)) / MILLISECONDS_PER_DAY,);
}

//endregion Helpers

await describe({
  name: 'the started deps-cube command',
  children: [
    it({
      name: 'writes a report of the one catalog entry, prints where it is and exits 0, without asking the network',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'deps-cube-started-', },);
        /**
         Installed copy of the package.
         */
        const installed = await installPublishedFiles(folder.path,);
        /**
         Folder the command is started in.
         */
        const workspace = join(folder.path, 'workspace',);
        /**
         Folder holding no program, so no `gh` is found.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        /**
         Environment with a home and cache of the case's own.
         */
        const env: NodeJS.ProcessEnv = {
          ...environmentACheckChildIsGiven({
            folder: folder.path,
            home: folder.path,
            runtime: folder.path,
            temporary: folder.path,
          },),
          PATH: noPrograms,
        };
        await Promise.all([
          mkdir(workspace,),
          mkdir(noPrograms,),
        ],);
        await writeFile(join(workspace, 'pnpm-workspace.yaml',), WORKSPACE_TEXT, 'utf8',);
        await Promise.all(Object.values(CACHE_FIXTURES,)
          .map(async function fillCache({ from, to, },): Promise<void> {
            /**
             Cache entry under the case's own cache folder.
             */
            const entry = join(env.XDG_CACHE_HOME ?? folder.path, 'monochromatic', 'deps-cube', to,);
            await mkdir(dirname(entry,), { recursive: true, },);
            await cp(join(PACKAGE_DIRECTORY, 'asset/readme/files', from,), entry,);
          },),);

        /**
         Values the cached answers hold.
         */
        const [registry, repository,] = await Promise.all([
          readFixture(CACHE_FIXTURES.registry.from,),
          readFixture(CACHE_FIXTURES.repository.from,),
        ],) as [
          {
            readonly downloads: { readonly value: { readonly downloads: number; }; };
            readonly registry: {
              readonly value: {
                readonly time: { readonly created: string; };
                readonly versions: Readonly<Record<string, {
                  readonly dist: { readonly unpackedSize: number; };
                  readonly repository: { readonly url: string; };
                }>>;
              };
            };
          },
          {
            readonly languages: { readonly value: { readonly TypeScript: number; readonly JavaScript: number; }; };
            readonly pushed_at: { readonly value: string; };
          },
        ];
        /**
         Ages before the run; the run may cross into the next day.
         */
        const agesBefore = [
          wholeDaysSince(registry.registry.value.time.created,),
          wholeDaysSince(repository.pushed_at.value,),
        ] as const;

        /**
         Finished run, which rejects on any exit status but 0.
         */
        const result = await spawn(
          process.execPath,
          [
            '--import',
            REFUSE_NETWORK,
            join(installed, 'dist/final/node/cli.mjs',),
          ],
          {
            cwd: workspace,
            env,
            stdin: 'ignore',
            timeout: COMMAND_DEADLINE_MS,
          },
        );

        /**
         Report the command wrote, the only file of its output folder that is not the build.
         */
        const reports = (await readdir(join(installed, 'dist',),))
          .filter(function isReport(name,): boolean {
            return name.endsWith('.html',);
          },);
        expect(reports,).toHaveLength(1,);
        /**
         Path of that report.
         */
        const reportPath = join(installed, 'dist', reports[0] ?? '',);
        expect(result.stdout,).toBe(`${SAVED_PREFIX}${reportPath}`,);
        // Every value came from the cache: a miss prints a warning or a failed probe here.
        expect(result.stderr,).toBe(`[probe 1/1] ${DEPENDENCY}`,);

        /**
         Text of the report.
         */
        const report = await readFile(reportPath, 'utf8',);
        /**
         Start of the probed values in the report.
         */
        const probesStart = report.indexOf(PROBES_OPENING,) + PROBES_OPENING.length;
        /**
         End of the probed values, which is the end of their script element.
         */
        const probesEnd = report.indexOf(SCRIPT_CLOSING, probesStart,);
        /**
         Probed values the page draws.
         */
        const probes = JSON.parse(report.slice(probesStart, probesEnd,),) as readonly {
          readonly packageAgeDays: number;
          readonly daysSinceLastCommitOrNull: number;
        }[];
        /**
         Size of the version the catalog range resolves to.
         */
        const version = registry.registry.value.versions[VERSION];
        /**
         Bytes of each language of the repository.
         */
        const { TypeScript, JavaScript, } = repository.languages.value;
        expect(probes,).toHaveLength(1,);
        expect([agesBefore[0], wholeDaysSince(registry.registry.value.time.created,),],)
          .toContain(probes[0]?.packageAgeDays,);
        expect([agesBefore[1], wholeDaysSince(repository.pushed_at.value,),],)
          .toContain(probes[0]?.daysSinceLastCommitOrNull,);
        expect(probes[0],).toEqual({
          catalogKey: DEPENDENCY,
          npmName: DEPENDENCY,
          resolvedVersion: VERSION,
          isLeaf: true,
          weeklyDownloads: registry.downloads.value.downloads,
          installSizeBytes: version?.dist.unpackedSize,
          packageAgeDays: probes[0]?.packageAgeDays,
          licenseClass: 'permissive',
          runtimeDepCount: 0,
          transitiveDepCount: 0,
          isMonorepoHoused: false,
          tsRatioOrNull: TypeScript / (TypeScript + JavaScript),
          sourceBytesOrNull: TypeScript + JavaScript,
          daysSinceLastCommitOrNull: probes[0]?.daysSinceLastCommitOrNull,
          repositoryUrlOrNull: 'https://github.com/invented-org/example-tiny-json',
        },);
        // The page's own script is bundled while the command runs, from the published sources.
        expect(report.slice(probesEnd + SCRIPT_CLOSING.length,),).toContain('deck-canvas',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
