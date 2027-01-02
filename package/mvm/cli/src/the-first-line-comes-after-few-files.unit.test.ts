/**
 The files a command loads before it prints its first line.

 A start opens every module of the chosen provider before that provider does any work, so the
 provider's own modules are counted through a loader hook rather than timed. The whole module
 count before the first line is bounded too.

 Linux and Node only: the loader hook is Node's.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { commandStartEnvironment, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';

import { copyGitRepository, } from './fixture.git-repository.ts';
import { HANG_LIMIT_MS, } from './fixture.test-limits.ts';

/**
 Built launcher that runs the source `src/cli.ts`, the command a person and an agent start.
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
 Loader hook writing each loaded module URL to standard error with a marker.
 */
const MODULE_RECORDER = join(
  import.meta.dirname,
  'fixture.register-loaded-module-recorder.ts',
);

/**
 Marker the loader hook writes before each loaded module URL.
 */
const LOADED_MODULE_MARKER = 'MVM-LOADED-MODULE ';

/**
 Source folder of this package, which the module URLs name.
 */
const PACKAGE_SOURCE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 Provider folders whose own modules one command may load before its first line.

 Measured on 2027-01-02 on the branch before the lazy operation loaders:
 `mvm --backend gcloud list` loaded 174 gcloud modules and `mvm --backend beam run-commit`
 loaded 49 beam modules before its first line. One third of each is the bound.
 */
const MOST_PROVIDER_MODULES_BEFORE_THE_FIRST_LINE = {
  beam: 16,
  gcloud: 58,
} as const;

/**
 Total modules a command may load before its first line.

 Measured on 2027-01-02 before the lazy operation loaders: 531 for gcloud list and 385 for
 beam run-commit; after: 227 and 264.
 */
const MOST_MODULES_BEFORE_THE_FIRST_LINE = {
  beam: 280,
  gcloud: 240,
} as const;

/**
 What a child wrote and the modules it loaded before its first line.

 @param stderr - standard error the child wrote, marker lines and all

 @returns the module URLs loaded before the first printed line
 */
function modulesBeforeFirstLine(stderr: string,): readonly string[] {
  /**
   Module URLs loaded so far.
   */
  const urls: string[] = [];
  for (const line of stderr.split('\n',)) {
    if (line.startsWith(LOADED_MODULE_MARKER,)) {
      urls.push(line.slice(LOADED_MODULE_MARKER.length,),);
      continue;
    }
    if (line !== '')
      break;
  }
  return urls;
}

/**
 Starts the built launcher with the module recorder and waits for it to end.

 @param options - child command, folder and environment

 @returns what the child wrote
 */
function runRecorded({
  args,
  cwd,
  env,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
}): {
  readonly status?: number;
  readonly stderr: string;
} {
  /**
   Finished child run.
   */
  const result = spawnSync(
    process.execPath,
    [
      '--import',
      MODULE_RECORDER,
      CLI_SOURCE_LAUNCHER,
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
    ...(result.status === null ? {} : { status: result.status, }),
    stderr: result.stderr,
  };
}

await describe({
  name: 'the first line comes after few files',
  concurrency: 1,
  children: [
    it({
      name: 'a gcloud listing loads one third of the gcloud provider modules before its first line',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-first-line-gcloud-', },);
        /**
         Empty hosts file, so no host is read and nothing is rented.
         */
        const hostsFile = join(
          folder.path,
          'hosts.jsonc',
        );
        await writeFile(
          hostsFile,
          '',
        );
        /**
         Finished child run.
         */
        const result = runRecorded({
          args: ['--backend', 'gcloud', 'list',],
          cwd: folder.path,
          env: {
            ...await commandStartEnvironment({ folder: folder.path, },),
            MVM_HOSTS_FILE: hostsFile,
          },
        });
        expect(result.status,).toBe(1,);
        /**
         Modules loaded before the first line.
         */
        const urls = modulesBeforeFirstLine(result.stderr,);
        /**
         Gcloud provider modules among them.
         */
        const providerModules = urls.filter(function inGcloudFolder(url: string,): boolean {
          return url.includes(`${PACKAGE_SOURCE_FOLDER}/src/backend/gcloud/`,);
        },);
        expect(urls.length,).toBeGreaterThan(0,);
        expect(providerModules.length,).toBeLessThanOrEqual(
          MOST_PROVIDER_MODULES_BEFORE_THE_FIRST_LINE.gcloud,
        );
        expect(urls.length,).toBeLessThanOrEqual(
          MOST_MODULES_BEFORE_THE_FIRST_LINE.gcloud,
        );
      },
    },),
    it({
      name: 'a beam run-commit loads one third of the beam provider modules before its first line',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-first-line-beam-', },);
        /**
         Pushed checkout with an HTTPS-shaped remote the fixture rewrites locally.
         */
        const fixture = await copyGitRepository({ root: join(
          folder.path,
          'git-fixture',
        ), },);
        /**
         Empty hosts file, so no host is read and nothing is rented.
         */
        const hostsFile = join(
          folder.path,
          'hosts.jsonc',
        );
        await writeFile(
          hostsFile,
          '',
        );
        /**
         Finished child run.
         */
        const result = runRecorded({
          args: ['--backend', 'beam', 'run-commit', '--prefix', 'test', '--', 'true',],
          cwd: fixture.work,
          env: {
            ...await commandStartEnvironment({ folder: folder.path, },),
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
            MVM_HOSTS_FILE: hostsFile,
          },
        });
        expect(result.status,).toBe(1,);
        /**
         Modules loaded before the first line.
         */
        const urls = modulesBeforeFirstLine(result.stderr,);
        /**
         Beam provider modules among them.
         */
        const providerModules = urls.filter(function inBeamFolder(url: string,): boolean {
          return url.includes(`${PACKAGE_SOURCE_FOLDER}/src/backend/beam/`,);
        },);
        expect(urls.length,).toBeGreaterThan(0,);
        expect(providerModules.length,).toBeLessThanOrEqual(
          MOST_PROVIDER_MODULES_BEFORE_THE_FIRST_LINE.beam,
        );
        expect(urls.length,).toBeLessThanOrEqual(
          MOST_MODULES_BEFORE_THE_FIRST_LINE.beam,
        );
      },
    },),
  ],
},);
