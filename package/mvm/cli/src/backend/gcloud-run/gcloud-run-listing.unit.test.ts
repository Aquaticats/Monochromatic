/**
 Controls for the Cloud Run jobs listing when a region cannot be read, and for
 what an executed command's caller sees of its output and exit code.

 Every case uses a disposable route folder and an inert stand-in command that
 answers from a disposable world JSON file: no provider is reached and no real
 credential or `gcloud` login is read. The cases check readable rows kept beside
 an unreadable region, the safe summary, preserved route records and the real
 built CLI's behavior on a disposable home.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  CONTAINER_ROUTE_RECORD_VERSION,
  CONTAINER_ROUTES_DIR_ENV,
  CLOUDRUN_LOG_WAIT_ENV,
  gcloudRunBackend,
  gcloudRunDestroy,
  gcloudRunJobName,
  gcloudRunList,
  GCLOUD_COMMAND_ENV,
  IncompleteListingError,
  listContainerRouteRecords,
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
  writeContainerRouteRecord,
  type ContainerRouteRecord,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  MVM_UNDER_TEST,
} from '../../fixture.cli-harness.ts';
import type { FakeGcloudRunWorld, } from './fixture.gcloud-run-cli-stand-in.ts';
import { it, } from '../../fixture.test-limits.ts';
import { finishedInTime, } from '../../fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Fixtures

/**
 Stand-in executable every case points `MVM_GCLOUD_COMMAND` at.
 */
const STAND_IN_PATH: string = join(
  import.meta.dirname,
  'fixture.gcloud-run-cli-stand-in.ts',
);

/**
 Environment variable naming the stand-in's state directory.
 */
const FAKE_STATE_ENV: string = 'MVM_FAKE_GCLOUD_RUN_DIR';

/**
 Backend words a Cloud Run CLI case passes before its command.
 */
const GCLOUD_RUN_WORDS: readonly string[] = [
  '--backend',
  'gcloud-run',
];

/**
 One case's disposable route folder, stand-in world and restored environment.
 */
type Fixture = AsyncDisposable & {
  readonly home: string;
  readonly root: string;
  readonly routes: string;
  readonly state: string;
};

/**
 Sets environment variables for one scope and restores them after.

 @param values - variables to set

 @returns a disposable restoring each variable's prior value
 */
function withEnvironment(values: Readonly<Record<string, string>>,): Disposable {
  /**
   Prior values of the variables this scope sets.
   */
  const prior = Object.entries(values,)
    .map(function remember([name,],) {
      return [name, process.env[name],] as const;
    },);
  for (const [name, value,] of Object.entries(values,)) {
    process.env[name] = value;
  }
  return {
    [Symbol.dispose]() {
      for (const [name, previous,] of prior) {
        if (previous === undefined) {
          Reflect.deleteProperty(process.env, name,);
        }
        else {
          process.env[name] = previous;
        }
      }
    },
  };
}

/**
 Creates a disposable route folder and world for one case, pointing the backend
 at the inert stand-in.

 @param world - region answers the stand-in gives

 @returns the disposable fixture
 */
async function createFixture({ world, }: { readonly world: FakeGcloudRunWorld; },): Promise<Fixture> {
  /**
   Disposable root of this case.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'gcloud-run-listing-',
  ),);
  /**
   Disposable home holding the route records folder.
   */
  const home = join(
    root,
    'home',
  );
  /**
   Route records folder the backend reads.
   */
  const routes = join(
    home,
    '.local',
    'share',
    'mvm',
    'container-routes',
  );
  /**
   Stand-in state folder holding its world and call log.
   */
  const state = join(
    root,
    'state',
  );
  await Promise.all([
    mkdir(
      home,
      { recursive: true, },
    ),
    mkdir(
      state,
      { recursive: true, },
    ),
  ],);
  await writeFile(
    join(
      state,
      'world.json',
    ),
    JSON.stringify(world,),
  );
  /**
   Environment this case restores on disposal.
   */
  const environment = withEnvironment({
    [CONTAINER_ROUTES_DIR_ENV]: routes,
    [FAKE_STATE_ENV]: state,
    [GCLOUD_COMMAND_ENV]: JSON.stringify([
      STAND_IN_RUNTIME,
      STAND_IN_PATH,
    ],),
  },);
  return {
    home,
    root,
    routes,
    state,
    async [Symbol.asyncDispose](): Promise<void> {
      environment[Symbol.dispose]();
      await rm(
        root,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 The route record one case writes for a job.

 @param name - machine name without mvm's prefix

 @param region - region the job stands in

 @returns the route record
 */
function recordFor({
  name,
  region,
}: {
  readonly name: string;
  readonly region: string;
},): ContainerRouteRecord {
  return {
    createdAt: '2026-12-22T02:00:00-05:00',
    name,
    providerName: gcloudRunJobName(name,),
    region,
    route: 'gcloud-run',
    version: CONTAINER_ROUTE_RECORD_VERSION,
  };
}

/**
 One `gcloud run jobs list` row for a named job.

 @param name - machine name without mvm's prefix

 @returns one listing row
 */
function listedJobRow(name: string,) {
  return {
    metadata: {
      name: gcloudRunJobName(name,),
    },
  };
}

/**
 Reads the stand-in's call log.

 @param state - stand-in state directory

 @returns each invocation's argument vector
 */
async function standInCalls({ state, }: { readonly state: string; },): Promise<readonly (readonly string[])[]> {
  /**
   Text of the call log.
   */
  const text = await readFile(
    join(
      state,
      'calls.jsonl',
    ),
    'utf8',
  );
  return text
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function argsOf(line,) {
      /**
       Parsed call line.
       */
      const parsed = JSON.parse(line,) as { readonly args: readonly string[]; };
      return parsed.args;
    },);
}

/**
 Caught value of one operation, or undefined when it answered.

 @param run - operation to call

 @returns the thrown value, or undefined
 */
async function caughtFrom(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

/**
 Runs the built CLI on one fixture's disposable home.

 @param fixture - fixture supplying the home, route folder and stand-in state

 @param args - command arguments after the backend words

 @returns exit status and both output streams
 */
async function runBuiltCliOnFixture({
  args,
  fixture,
}: {
  readonly args: readonly string[];
  readonly fixture: Fixture;
},): Promise<{ readonly exitCode: number; readonly stderr: string; readonly stdout: string; }> {
  try {
    /**
     Completed CLI run.
     */
    const result = await finishedInTime({
      running: spawn(
        MVM_UNDER_TEST.program,
        [
          ...MVM_UNDER_TEST.words,
          ...GCLOUD_RUN_WORDS,
          ...args,
        ],
        {
          env: checkedSandboxEnvironment({
            env: {
              [CONTAINER_ROUTES_DIR_ENV]: fixture.routes,
              [FAKE_STATE_ENV]: fixture.state,
              [GCLOUD_COMMAND_ENV]: JSON.stringify([
                STAND_IN_RUNTIME,
                STAND_IN_PATH,
              ],),
              PATH: '',
            },
            home: fixture.home,
          },),
        },
      ),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? 1,
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

/**
 Name of the job every executed command runs in.
 */
const EXEC_NAME = 'runs-01';

/**
 Creates a disposable fixture that holds one job to execute commands in.

 @param world - what the execution and the log reads answer

 @returns the disposable fixture
 */
async function createExecFixture(world: FakeGcloudRunWorld,): Promise<Fixture> {
  /**
   The fixture the job's record goes into.
   */
  const fixture = await createFixture({ world, },);
  await writeContainerRouteRecord({
    dir: fixture.routes,
    record: recordFor({
      name: EXEC_NAME,
      region: 'us-central1',
    },),
  },);
  return fixture;
}

/**
 One Cloud Logging entry, in the fields a real one of 2026-12-22 held.

 @param log - last part of the log's name

 @param text - the printed line

 @returns the entry
 */
function logEntry({
  log,
  text,
}: {
  readonly log: 'stderr' | 'stdout' | 'varlog%2Fsystem';
  readonly text: string;
},) {
  return {
    logName: `projects/stand-in-project/logs/run.googleapis.com%2F${log}`,
    textPayload: text,
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: gcloudRunList.name,
      children: [
        it({
          name: 'keeps readable rows, names the unavailable region safely and preserves records of unreadable regions',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'europe-west1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: could not list mvm-broken-02 in projects/secret-project with secret-token-123\n',
                    },
                  },
                  'us-central1': {
                    rows: [listedJobRow('readable-01',),],
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-01',
                region: 'us-central1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-02',
                region: 'europe-west1',
              },),
            },);
            /**
             Failure the listing answered.
             */
            const caught = await caughtFrom(function list() {
              return gcloudRunList();
            },);
            expect(caught,).toBeInstanceOf(IncompleteListingError,);
            if (!(caught instanceof IncompleteListingError))
              throw caught;
            expect(caught.machines,).toEqual([
              {
                identifier: gcloudRunJobName('readable-01',),
                name: 'readable-01',
                region: 'us-central1',
                state: 'deployed',
              },
            ],);
            expect(caught.summary,).toContain('1 region',);
            expect(caught.summary,).toContain('europe-west1',);
            expect(caught.summary,).not.toContain('readable-01',);
            expect(caught.summary,).not.toContain('broken-02',);
            expect(caught.summary,).not.toContain('secret-token-123',);
            expect(caught.summary,).not.toContain('projects/secret-project',);
            expect(caught.message,).not.toContain('secret-token-123',);
            expect(caught.message,).not.toContain('broken-02',);
            /**
             Every invocation made by the two-region listing.
             */
            const calls = await standInCalls({ state: fixture.state, },);
            expect(
              calls.some(function listedRegion(args,) {
                return args.includes('--region=us-central1',);
              },),
            ).toBe(true,);
            expect(
              calls.some(function listedRegion(args,) {
                return args.includes('--region=europe-west1',);
              },),
            ).toBe(true,);
            expect(
              await readContainerRouteRecord({
                dir: fixture.routes,
                name: 'broken-02',
                route: 'gcloud-run',
              },),
            ).not.toBe(NO_CONTAINER_ROUTE_RECORD,);
            /**
             Route record names still standing after the incomplete listing.
             */
            const recordNames = (await listContainerRouteRecords({
              dir: fixture.routes,
              route: 'gcloud-run',
            },)).map(function nameOf(record,) {
              return record.name;
            },);
            expect(recordNames,).toContain('broken-02',);
            expect(recordNames,).toContain('readable-01',);
          },
        },),
        it({
          name: 'names every unavailable region by count when more than one cannot be read',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'asia-east1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: nothing readable here\n',
                    },
                  },
                  'europe-west1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: nothing readable here\n',
                    },
                  },
                  'us-central1': {
                    rows: [listedJobRow('readable-01',),],
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-01',
                region: 'us-central1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-02',
                region: 'europe-west1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-03',
                region: 'asia-east1',
              },),
            },);
            /**
             Failure the listing answered.
             */
            const caught = await caughtFrom(function list() {
              return gcloudRunList();
            },);
            expect(caught,).toBeInstanceOf(IncompleteListingError,);
            if (!(caught instanceof IncompleteListingError))
              throw caught;
            expect(caught.machines,).toEqual([
              {
                identifier: gcloudRunJobName('readable-01',),
                name: 'readable-01',
                region: 'us-central1',
                state: 'deployed',
              },
            ],);
            expect(caught.summary,).toContain('2 regions',);
            expect(caught.summary,).toContain('europe-west1',);
            expect(caught.summary,).toContain('asia-east1',);
            expect(caught.summary,).not.toContain('broken-02',);
            expect(caught.summary,).not.toContain('broken-03',);
          },
        },),
        it({
          name: 'keeps the existing failure when no region can be read',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'us-central1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: provider refused the listing\n',
                    },
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-02',
                region: 'us-central1',
              },),
            },);
            /**
             Failure the listing answered.
             */
            const caught = await caughtFrom(function list() {
              return gcloudRunList();
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect(caught,).not.toBeInstanceOf(IncompleteListingError,);
            if (!Error.isError(caught,))
              throw caught;
            expect(caught.message,).toContain('gcloud run jobs list in us-central1 failed:',);
            expect(caught.message,).toContain('provider refused the listing',);
            expect(
              await readContainerRouteRecord({
                dir: fixture.routes,
                name: 'broken-02',
                route: 'gcloud-run',
              },),
            ).not.toBe(NO_CONTAINER_ROUTE_RECORD,);
          },
        },),
        it({
          name: 'lists every recorded job when every region answers',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'us-central1': {
                    rows: [listedJobRow('readable-01',),],
                  },
                  'us-east1': {
                    rows: [listedJobRow('readable-03',),],
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-01',
                region: 'us-central1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'gone-02',
                region: 'us-central1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-03',
                region: 'us-east1',
              },),
            },);
            expect(await gcloudRunList(),).toEqual([
              {
                identifier: gcloudRunJobName('readable-01',),
                name: 'readable-01',
                region: 'us-central1',
                state: 'deployed',
              },
              {
                identifier: gcloudRunJobName('readable-03',),
                name: 'readable-03',
                region: 'us-east1',
                state: 'deployed',
              },
            ],);
          },
        },),
        it({
          name: 'refuses a destroy whose region cannot be listed and keeps its record',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'europe-west1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: provider refused the listing\n',
                    },
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-02',
                region: 'europe-west1',
              },),
            },);
            /**
             Failure the destroy answered.
             */
            const caught = await caughtFrom(function destroy() {
              return gcloudRunDestroy({ word: 'broken-02', },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            if (!Error.isError(caught,))
              throw caught;
            expect(caught.message,).toContain('gcloud run jobs list in europe-west1 failed:',);
            expect(
              await readContainerRouteRecord({
                dir: fixture.routes,
                name: 'broken-02',
                route: 'gcloud-run',
              },),
            ).not.toBe(NO_CONTAINER_ROUTE_RECORD,);
            /**
             Every invocation made during the refused destroy.
             */
            const calls = await standInCalls({ state: fixture.state, },);
            expect(
              calls.some(function deleteCalled(args,) {
                return args.includes('delete',);
              },),
            ).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'built CLI listing on a disposable home',
      children: [
        it({
          name: 'shows the safe failure and leaks no provider text when a region cannot be read',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'europe-west1': {
                    failure: {
                      status: 1,
                      stderr: 'ERROR: could not list mvm-broken-02 with secret-token-123\n',
                    },
                  },
                  'us-central1': {
                    rows: [listedJobRow('readable-01',),],
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-01',
                region: 'us-central1',
              },),
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'broken-02',
                region: 'europe-west1',
              },),
            },);
            /**
             CLI answer for the incomplete listing.
             */
            const result = await runBuiltCliOnFixture({
              args: ['list',],
              fixture,
            },);
            /**
             Both CLI streams joined for safety checks.
             */
            const output = `${result.stdout}${result.stderr}`;
            expect(result.exitCode,).not.toBe(0,);
            expect(output,).toContain('listing incomplete',);
            expect(output,).not.toContain('secret-token-123',);
            expect(output,).not.toContain('broken-02',);
          },
        },),
        it({
          name: 'lists the readable job when every region answers',
          fn: async () => {
            await using fixture = await createFixture({
              world: {
                regions: {
                  'us-central1': {
                    rows: [listedJobRow('readable-01',),],
                  },
                },
              },
            },);
            await writeContainerRouteRecord({
              dir: fixture.routes,
              record: recordFor({
                name: 'readable-01',
                region: 'us-central1',
              },),
            },);
            /**
             CLI answer for the complete listing.
             */
            const result = await runBuiltCliOnFixture({
              args: ['list',],
              fixture,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('readable-01',);
          },
        },),
      ],
    },),
    describe({
      name: gcloudRunBackend.exec.name,
      children: [
        it({
          name: 'shows what a failed command printed and ends with its own exit code, once the log holds both',
          fn: async () => {
            await using fixture = await createExecFixture({
              execution: {
                status: 1,
                stderr: 'Running execution...failed\nERROR: (gcloud.run.jobs.execute) The execution failed.\n',
              },
              logReads: [
                [],
                [
                  logEntry({ log: 'varlog%2Fsystem', text: 'Container called exit(101).', },),
                  logEntry({ log: 'stderr', text: 'error: broken', },),
                ],
                [
                  logEntry({ log: 'varlog%2Fsystem', text: 'Container called exit(101).', },),
                  logEntry({ log: 'stderr', text: 'error: broken', },),
                  logEntry({ log: 'stdout', text: 'second', },),
                  logEntry({ log: 'stdout', text: 'first', },),
                ],
              ],
            },);
            /**
             CLI answer for the failed command.
             */
            const result = await runBuiltCliOnFixture({
              args: ['exec', EXEC_NAME, 'false',],
              fixture,
            },);
            expect(result.exitCode,).toBe(101,);
            expect(result.stdout,).toBe('first\nsecond',);
            expect(result.stderr,).toContain('error: broken',);
            expect(result.stderr,).not.toContain('Running execution',);
          },
        },),
        it({
          name: 'shows the output of a command that succeeded, each stream apart',
          fn: async () => {
            await using fixture = await createExecFixture({
              logReads: [[
                logEntry({ log: 'varlog%2Fsystem', text: 'Container called exit(0).', },),
                logEntry({ log: 'stdout', text: 'done', },),
                logEntry({ log: 'stderr', text: 'a warning', },),
              ],],
            },);
            /**
             CLI answer for the command.
             */
            const result = await runBuiltCliOnFixture({
              args: ['exec', EXEC_NAME, 'true',],
              fixture,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toBe('done',);
            expect(result.stderr,).toContain('a warning',);
            expect(result.stderr,).not.toContain('Container called exit',);
          },
        },),
        it({
          name: 'keeps gcloud\'s words and Cloud Run\'s when the container was stopped without an exit code',
          fn: async () => {
            using _noWait = withEnvironment({ [CLOUDRUN_LOG_WAIT_ENV]: '0', },);
            await using fixture = await createExecFixture({
              execution: {
                status: 1,
                stderr: 'ERROR: (gcloud.run.jobs.execute) The execution failed.\n',
              },
              logReads: [[logEntry({ log: 'varlog%2Fsystem', text: 'Memory limit exceeded.', },),],],
            },);
            /**
             CLI answer for the stopped container.
             */
            const result = await runBuiltCliOnFixture({
              args: ['exec', EXEC_NAME, 'true',],
              fixture,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('Memory limit exceeded.',);
            expect(result.stderr,).toContain('may be incomplete',);
            expect(result.stderr,).toContain('The execution failed',);
          },
        },),
        it({
          name: 'asks for no log and masks gcloud\'s words when the execution never started',
          fn: async () => {
            await using fixture = await createExecFixture({
              execution: {
                status: 1,
                stderr: 'ERROR: permission denied on projects/secret-project\n',
              },
            },);
            /**
             CLI answer for the refused execution.
             */
            const result = await runBuiltCliOnFixture({
              args: ['exec', EXEC_NAME, 'true',],
              fixture,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('permission denied',);
            expect(result.stderr,).not.toContain('secret-project',);
            expect(
              (await standInCalls({ state: fixture.state, },)).some(function isLogRead(args,) {
                return args[0] === 'logging';
              },),
            ).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
