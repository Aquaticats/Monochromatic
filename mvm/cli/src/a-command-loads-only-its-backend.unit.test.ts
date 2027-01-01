/**
 Which provider backend folders the command and the MCP server load, read from
 the module URLs a child process resolves through a loader hook.

 The checkout command runs `src/cli.ts` through the shared launcher, so its
 loaded URLs name source files under each backend folder. The MCP server entry
 loads every backend before it answers, as it must to keep one served process on
 one source tree (issue 7214), so its run names every provider folder.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GCLOUD_ZONES_ENV,
} from '../dist/final/node/index.mjs';
import {
  gcloudEnv,
} from './backend/gcloud/fixture.gcloud-world.ts';
import {
  commandStartEnvironment,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { HANG_LIMIT_MS, } from './fixture.test-limits.ts';

//region Paths and names

/**
 Every provider backend folder the command may load, each provider's own.

 The auto provider's folder is included because it loads the providers it asks, which a command
 naming one concrete backend never asks.
 `auto` itself loads them all on purpose: on 2026-12-25 that took about 0.15 s longer than loading
 Google Cloud's alone, and a command under `auto` takes seconds.
 */
const PROVIDER_BACKEND_FOLDERS: ReadonlySet<string> = new Set([
  'asks-each-place-in-turn',
  'aws',
  'beam',
  'beam-container',
  'gcloud',
  'gcloud-run',
  'hosts',
  'hetzner',
  'libvirt',
  'ovh',
  'podman',
],);

/**
 Shared launcher that runs the checkout's `src/cli.ts`, the command a person and an agent start.
 */
const CLI_SOURCE_LAUNCHER = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'cli.mjs',
);

/**
 The MCP server source entry, which runs the server whose process loads every backend at its start.
 */
const MCP_SERVER_SOURCE = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'mcp',
  'mvm',
  'src',
  'index.ts',
);

/**
 Hook registration file the child imports before its program.
 */
const MODULE_RECORDER = join(
  import.meta.dirname,
  'fixture.register-loaded-module-recorder.ts',
);

/**
 Prefix every loaded source file under the backend folder starts with.
 */
const BACKEND_SOURCE_URL_PREFIX = pathToFileURL(`${join(import.meta.dirname, 'backend',)}/`,).href;

/**
 Name of the world file the gcloud stand-in reads, as its fixture writes it.
 */
const WORLD_FILE = 'world.json';

/**
 Marker the loader hook writes on standard error before each loaded file URL.
 */
const LOADED_MODULE_MARKER = 'MVM-LOADED-MODULE ';

/**
 Most files of this package's source a command that only prints help or refuses
 an option may load. Measured 2026-12-26 before a lazy load: 161 files; after: 43.
 */
const MOST_MODULES_A_HELP_ANSWER_LOADS = 60;

/**
 Module paths a command line that only answers help or a refusal must not load.
 */
const MODULES_NO_HELP_ANSWER_LOADS: readonly string[] = [
  '/windows-dev-tools-template-background-bake.ts',
  '/branch-scan.ts',
  '/run-command.ts',
  '/leftover-removal.ts',
  '/destroy-command.ts',
  '/run-commit-command.ts',
];

/**
 Files of this package's own source whose loaded URLs a child wrote.

 @param stderr - standard error the child wrote, marker lines and all

 @returns count of loaded files under this package's `src`
 */
function modulesLoadedFromPackageSource(stderr: string,): number {
  return stderr.split('\n',)
    .filter(function isOwnSource(line,) {
      return line.startsWith(LOADED_MODULE_MARKER,)
        && line.includes('/package/mvm/cli/src/',);
    },).length;
}

/**
 Status of a child that ended without an exit status.
 */
const NO_EXIT_STATUS: unique symbol = Symbol('the child ended without an exit status');

//endregion Paths and names

//region Reading what a child loaded

/**
 Provider backend folders whose source module URLs the child wrote to its standard error.

 @param stderr - standard error the child wrote, marker lines and all

 @returns sorted provider folder names
 */
function providerFoldersLoaded(stderr: string,): readonly string[] {
  /**
   Provider folders seen so far.
   */
  const folders = new Set<string>();
  for (const line of stderr.split('\n',)) {
    if (!line.startsWith(LOADED_MODULE_MARKER,))
      continue;
    /**
     Module URL the marker line carries.
     */
    const url = line.slice(LOADED_MODULE_MARKER.length,);
    if (!url.startsWith(BACKEND_SOURCE_URL_PREFIX,))
      continue;
    /**
     First path segment under the backend folder.
     */
    const [folder = '',] = decodeURIComponent(url.slice(BACKEND_SOURCE_URL_PREFIX.length,))
      .split('/',);
    if (PROVIDER_BACKEND_FOLDERS.has(folder,))
      folders.add(folder,);
  }
  return [...folders,].toSorted();
}

/**
 Starts a program with the module recorder and waits for it to end.

 @param scriptPath - program to start

 @param args - its command line words

 @param env - whole environment of the child

 @param cwd - folder the child works in

 @returns what the child answered
 */
function runRecorded({
  scriptPath,
  args,
  env,
  cwd,
}: {
  readonly scriptPath: string;
  readonly args: readonly string[];
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly cwd: string;
}): {
  readonly status: number | typeof NO_EXIT_STATUS;
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Finished child run.
   */
  const result = spawnSync(
    process.execPath,
    [
      '--import',
      MODULE_RECORDER,
      scriptPath,
      ...args,
    ],
    {
      cwd,
      encoding: 'utf8',
      env: { ...env, },
      input: '',
      timeout: HANG_LIMIT_MS,
    },
  );
  return {
    status: result.status ?? NO_EXIT_STATUS,
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

//endregion Reading what a child loaded

await describe({
  name: 'the mvm command loads only the backend it uses',
  concurrency: 1,
  children: [
    ...(['--version', '--help', '--no-such-option',] as const)
      .map(function makeCase(option,) {
        return it({
          name: `${option} loads no provider backend folder`,
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'mvm-loads-no-backend-', },);
            /**
             Finished child run.
             */
            const result = runRecorded({
              args: [option,],
              cwd: folder.path,
              env: await commandStartEnvironment({ folder: folder.path, },),
              scriptPath: CLI_SOURCE_LAUNCHER,
            },);
            expect(providerFoldersLoaded(result.stderr,),).toEqual([],);
            expect(modulesLoadedFromPackageSource(result.stderr,),).toBeLessThanOrEqual(
              MOST_MODULES_A_HELP_ANSWER_LOADS,
            );
            for (const modulePath of MODULES_NO_HELP_ANSWER_LOADS) {
              expect(result.stderr,).not.toContain(modulePath,);
            }
            expect(result.stderr,).not.toContain('/@sindresorhus/is/',);
          },
        },);
      },),
    it({
      name: 'a gcloud list command loads only the gcloud backend folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-loads-one-backend-', },);
        /**
         State folder the gcloud stand-in reads its world from.
         */
        const state = join(
          folder.path,
          'gcloud',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await writeFile(
          join(
            state,
            WORLD_FILE,
          ),
          JSON.stringify({
            disks: [],
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'us-central1-a',
            },],
            machineTypes: [{
              guestCpus: 4,
              memoryMb: 8_192,
              name: 'n4-highcpu-4',
              zone: 'us-central1-a',
            },],
            project: 'stand-in-project',
            zones: [{
              name: 'us-central1-a',
              region: 'us-central1',
            },],
          },),
        );
        /**
         Finished child run.
         */
        const result = runRecorded({
          args: ['--backend', 'gcloud', 'list',],
          cwd: folder.path,
          env: {
            ...await commandStartEnvironment({ folder: folder.path, },),
            ...gcloudEnv({ state, }),
            [GCLOUD_ZONES_ENV]: 'us-central1-a',
          },
          scriptPath: CLI_SOURCE_LAUNCHER,
        },);
        expect(result.status,).toBe(0,);
        expect(providerFoldersLoaded(result.stderr,),).toEqual(['gcloud',],);
        expect(result.stderr,).not.toContain('/backend/gcloud/gcloud-https-reads.ts',);
        expect(result.stderr,).not.toContain('/backend/gcloud/gcloud-configuration.ts',);
      },
    },),
    it({
      name: 'the MCP server entry loads every provider backend folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-server-loads-all-', },);
        /**
         Finished child run.
         */
        const result = runRecorded({
          args: [],
          cwd: folder.path,
          env: await commandStartEnvironment({ folder: folder.path, },),
          scriptPath: MCP_SERVER_SOURCE,
        },);
        expect(result.status,).toBe(0,);
        const loaded = providerFoldersLoaded(result.stderr,);
        for (const folderName of PROVIDER_BACKEND_FOLDERS)
          expect(loaded,).toContain(folderName,);
        expect(result.stderr,).toContain('/backend/gcloud/gcloud-https-reads.ts',);
        expect(result.stderr,).toContain('/backend/gcloud/gcloud-configuration.ts',);
      },
    },),
  ],
},);
