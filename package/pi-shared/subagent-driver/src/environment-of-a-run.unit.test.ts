/**
 What one run's Pi is handed: the stand-ins for the two service-manager tools first on its `PATH`, the variables that hand each
 stand-in the real tool, and the file a refused call is noted in, all beside the folders the main-checkout guard holds.

 The repository, its worktree and the run folder are a test's own under the harness's scratch root, and the "real tools" are files this
 test writes, so no test asks any service manager for anything.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE,
  cargoShadowPrivateCargoStateOfARun,
  ENDED_COMMAND_FILE_NAME,
  ENDED_COMMAND_NOTICE_ENTRY_NAME,
  ENDED_COMMAND_NOTICE_VARIABLE,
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
   The words added to Pi's command line, which load the guard's and the notice's extensions.
   */
  readonly piArguments: readonly string[];

  /**
   The `PATH` this run's own commands get without the guard.
   */
  readonly pathOfTheRun: string;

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
  await Promise.all(['systemctl', 'systemd-run',].map(async function makeOneTool(program,) {
    /**
     One real tool, which no test runs: the guard only reads that it can be run.
     */
    const tool = join(toolFolder, program,);
    await writeFile(tool, '#!/bin/sh\nexit 0\n',);
    await chmod(tool, 0o700,);
  },),);
  /**
   Every line the run's feed was given.
   */
  const noted: PiRecord[] = [];
  /**
   The `PATH` this run's own commands get without the guard: the tools this test wrote, and the interpreter a stand-in's shebang
   asks for, which a run's own `PATH` holds too.
   */
  const pathOfTheRun = `${toolFolder}:${dirname(process.execPath,)}`;
  /**
   What Pi is handed for this run.
   */
  const environment = await environmentOfARun({
    environment: {
      HOME: repository.home,
      PATH: pathOfTheRun,
    },
    temporaryFolder: join(repository.home, 'temporary-folder-links', 'ab',),
    workingFolder: repository.worktree,
    runFolder,
    // The built entries, which is where a driver that runs from this package's build finds the stand-in's entry beside its own.
    folder: join(import.meta.dirname, '..', 'dist', 'final', 'node',),
    note: function note(entry: PiRecord,) {
      noted.push(entry,);
    },
  },);
  return {
    environment: environment.environment,
    runFolder,
    toolFolder,
    piArguments: environment.piArguments,
    pathOfTheRun,
    noted,
  };
}

/**
 Runs one program of the run's own, with the environment Pi hands its commands, so the guard is reached the way a script of a run
 reaches it: the program resolves `systemd-run` on the `PATH` it was given and says what the call ended with.

 @param environment - the environment Pi hands each command of the run

 @param wordsOfTheCall - the words the program hands `systemd-run`, after its own name

 @returns what the program printed, and the status it ended with

 @example
 ```ts
 const run = runAProgramOfTheRun({ environment, wordsOfTheCall: ['--scope', '--', 'true'] });
 ```
 */
function runAProgramOfTheRun({ environment, wordsOfTheCall, }: {
  readonly environment: EnvironmentOfARun['environment'];
  readonly wordsOfTheCall: readonly string[];
},): { readonly printed: string; readonly status: number } {
  /**
   The program the run wrote, which asks for a call the way a script of a round did on 2026-11-29: by name, on its own `PATH`.
   */
  const program = `
    import { spawnSync } from 'node:child_process';
    const run = spawnSync('systemd-run', ${JSON.stringify(wordsOfTheCall,)}, { encoding: 'utf8' });
    process.stdout.write(\`status \${String(run.status)}\n\${run.stdout}\${run.stderr}\`);
  `;
  /**
   What that program printed and ended with.
   */
  const run = spawnSync(
    process.execPath,
    ['--input-type=module-typescript', '--eval', program,],
    {
      encoding: 'utf8',
      env: environment,
    },
  );
  return {
    printed: `${run.stdout}${run.stderr}`,
    // A program this test started was started, so it has a status; a null here is a bug in the test, not an answer.
    status: run.status ?? Number.NaN,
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
            expect(built.environment.PATH,).toBe(`${join(built.runFolder, STAND_IN_FOLDER_NAME,)}:${built.pathOfTheRun}`,);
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
          name: 'names this run\'s folder for a private Cargo package-cache lock',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            expect(built.environment[CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE],)
              .toBe(cargoShadowPrivateCargoStateOfARun({ runFolder: built.runFolder, },),);
          },
        },),
        it({
          name: 'names the file of ended commands and loads the notice extension beside the guard',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            expect(built.environment[ENDED_COMMAND_NOTICE_VARIABLE],)
              .toBe(join(built.runFolder, ENDED_COMMAND_FILE_NAME,),);
            expect(built.piArguments.some((word,) => word.includes(ENDED_COMMAND_NOTICE_ENTRY_NAME,)),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a call a program of the run made, which no typed command named',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            /**
             What the run's own program printed.
             */
            const run = runAProgramOfTheRun({
              environment: built.environment,
              wordsOfTheCall: ['systemd-run', '--user', '--scope', '--expand-environment=no', '--', 'true',],
            },);
            expect(run.printed,).toContain('status 77',);
            expect(run.printed,).toContain('is refused',);
            expect(run.printed,).toContain('The program name is written once',);
            expect(run.printed,).toContain('not from the service manager',);
          },
        },),
        it({
          name: 'lets a program of the run run its own --user call, with the tool\'s own status',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What Pi is handed for the run.
             */
            const built = await buildTheEnvironment({ repository, },);
            /**
             What the run's own program printed.
             */
            const run = runAProgramOfTheRun({
              environment: built.environment,
              wordsOfTheCall: ['--user', '--scope', '--', 'true',],
            },);
            // The tool this test writes ends with 0, which is the status the stand-in hands back untouched.
            expect(run.printed,).toContain('status 0',);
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
