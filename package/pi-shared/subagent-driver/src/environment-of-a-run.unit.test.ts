/**
 What one run's Pi is handed: the stand-ins for the two service-manager tools first on its `PATH`, the variables that hand each
 stand-in the real tool, and the file a refused call is noted in, all beside the folders the main-checkout guard holds.

 The repository, its worktree and the run folder are a test's own under the harness's scratch root, and the "real tools" are files this
 test writes, so no test asks any service manager for anything.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  type EnvironmentOfARun,
  environmentOfARun,
  type PiRecord,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  STAND_IN_FOLDER_NAME,
} from '../dist/final/node/index.mjs';
import {
  makeThrowawayRepository,
  type ThrowawayRepository,
} from './throwaway-repository-fixture.ts';

/**
 What one run's environment came to.
 */
type BuiltEnvironment = {
  /**
   The environment Pi inherits.
   */
  readonly environment: EnvironmentOfARun['environment'];

  /**
   The folder this run writes.
   */
  readonly runFolder: string;

  /**
   The folder the "real tools" are written into, which the run's own `PATH` names.
   */
  readonly toolFolder: string;

  /**
   Every line the run's feed was given.
   */
  readonly noted: readonly PiRecord[];
};

/**
 Builds the environment of one run over a throwaway repository.

 @param repository - the home, main checkout and worktree this run's start reads, which a test's own fixture disposer removes

 @returns what Pi is handed, the run folder, the tools' folder, and every line the feed was given

 @example
 ```ts
 await using repository = await makeThrowawayRepository();
 const built = await buildTheEnvironment({ repository });
 ```
 */
async function buildTheEnvironment({ repository, }: {
  readonly repository: ThrowawayRepository;
}): Promise<BuiltEnvironment> {
  /**
   The run folder this run writes.
   */
  const runFolder = join(repository.home, 'runs', 'copy-route-4',);
  await mkdir(runFolder, { recursive: true, },);
  /**
   The folder the "real tools" are written into, which the run's own `PATH` names.
   */
  const toolFolder = join(repository.home, 'tools',);
  await mkdir(toolFolder, { recursive: true, },);
  for (const program of ['systemctl', 'systemd-run',]) {
    /**
     One real tool, which no test runs: the guard only reads that it can be run.
     */
    const tool = join(toolFolder, program,);
    await writeFile(tool, '#!/bin/sh\nexit 0\n',);
    await chmod(tool, 0o700,);
  }
  /**
   Every line the run's feed was given.
   */
  const noted: PiRecord[] = [];
  /**
   What Pi is handed for this run.
   */
  const environment = await environmentOfARun({
    environment: {
      HOME: repository.home,
      PATH: toolFolder,
    },
    temporaryFolder: join(repository.home, 'temporary-folder-links', 'ab',),
    workingFolder: repository.worktree,
    runFolder,
    folder: join(import.meta.dirname, '..', 'src',),
    note: function note(entry: PiRecord,) {
      noted.push(entry,);
    },
  },);
  return {
    environment: environment.environment,
    runFolder,
    toolFolder,
    noted,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: environmentOfARun.name,
      children: [
        it({
          name: 'puts the stand-ins\' folder first on the PATH Pi hands each of its commands',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            expect(built.environment.PATH,).toBe(`${join(built.runFolder, STAND_IN_FOLDER_NAME,)}:${built.toolFolder}`,);
          },
        },),
        it({
          name: 'names the real tools and the file a refused call is noted in',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            expect(built.environment[REAL_SYSTEMCTL_VARIABLE],).toBe(join(built.toolFolder, 'systemctl',),);
            expect(built.environment[REAL_SYSTEMD_RUN_VARIABLE],).toBe(join(built.toolFolder, 'systemd-run',),);
            expect(built.environment[CALLS_REFUSED_VARIABLE],).toBe(join(built.runFolder, CALLS_REFUSED_FILE_NAME,),);
          },
        },),
        it({
          name: 'says in the run\'s feed which folder the links are in',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            /**
             The feed's line about the guard.
             */
            const guardLine = built.noted.find(function aboutTheGuard(entry,) {
              return entry.kind === 'system-manager-guard';
            },);
            expect(guardLine,).toBeDefined();
            expect(guardLine,).toMatchObject({ folder: join(built.runFolder, STAND_IN_FOLDER_NAME,), },);
          },
        },),
      ],
    },),
  ],
},);
