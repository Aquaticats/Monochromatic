/**
 What a person meets when a create or a clone names a machine the project's
 listing already holds, measured through the built `mvm` rather than through the
 backend's functions.

 The provider is `fixture.cloud-api-stand-in.ts`, loaded into the child process,
 so the project's machines are a `world.json` this file writes and every request
 the child sends is a line of a `calls` file it can read. No request leaves this
 process, and no machine of a provider exists anywhere in this file.

 The three cases are the two sides of the refusal and its absence: a create under
 a held name prints one sentence and asks for nothing, a clone under a held name
 does the same, and a create under a free name is let past the check into the walk
 that follows it.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Stand-in for the two cloud APIs, loaded into the child process the built CLI runs
 in so its listing asks a world this file wrote.

 It answers every request itself, so no call this file makes reaches OVHcloud or
 Hetzner Cloud.
 */
const CLOUD_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.cloud-api-stand-in.ts',
);

/**
 One machine the project's listing holds.

 @param id - provider's identifier of the machine

 @param name - the full name the provider lists, prefix included

 @param status - status the listing gives it, `ACTIVE` when omitted

 @returns the entry the stand-in's `world.json` holds

 @example
 ```ts
 const held = standing({ id: 'i-1', name: 'mvm-held' });
 ```
 */
function standing({
  id,
  name,
  status = 'ACTIVE',
}: {
  readonly id: string;
  readonly name: string;
  readonly status?: string;
},): { readonly id: string; readonly name: string; readonly status: string; } {
  return {
    id,
    name,
    status,
  };
}

/**
 Writes the project's machines where the stand-in reads them.

 @param instances - the OVHcloud instances the project holds

 @param sandbox - sandbox whose state directory is used

 @returns the state directory the stand-in's world and calls land in

 @example
 ```ts
 const state = await writeWorld({ instances: [], sandbox });
 ```
 */
async function writeWorld({
  instances,
  sandbox,
}: {
  readonly instances: readonly { readonly id: string; readonly name: string; readonly status: string; }[];
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Directory the stand-in reads and writes.
   */
  const state = join(
    sandbox.state,
    'cloud',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'world.json',
    ),
    JSON.stringify({
      instances,
      servers: [],
    },),
  );
  return state;
}

/**
 The OVHcloud values the backend requires, each made up, and the stand-in that
 answers the child's requests.

 @param state - directory the cloud stand-in reads its world from

 @returns the variables the child's OVHcloud commands need

 @example
 ```ts
 const env = ovhChildEnv({ state });
 ```
 */
function ovhChildEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_CLOUD_API_DIR: state,
    MVM_OVH_APPLICATION_KEY: 'standin-ak-not-a-real-key',
    MVM_OVH_APPLICATION_SECRET: 'standin-as-not-a-real-secret',
    MVM_OVH_CONSUMER_KEY: 'standin-ck-not-a-real-key',
    MVM_OVH_PROJECT_ID: 'mvm-stand-in-project',
    NODE_OPTIONS: `--import=${CLOUD_STAND_IN}`,
    OVH_APPLICATION_KEY: 'standin-ak-not-a-real-key',
    OVH_APPLICATION_SECRET: 'standin-as-not-a-real-secret',
    OVH_CONSUMER_KEY: 'standin-ck-not-a-real-key',
    OVH_ENDPOINT: 'ovh-ca',
  };
}

/**
 Every request the cloud stand-in answered, oldest first.

 @param state - the state directory the world was written in

 @returns the recorded lines, each `METHOD path`

 @example
 ```ts
 const calls = await cloudCalls({ state });
 ```
 */
async function cloudCalls({ state, }: { readonly state: string; },): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(
        state,
        'calls',
      ),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // A stand-in that wrote no call and a world the stand-in never read are the
    // same answer to a case asking what the child did: nothing recorded yet.
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 The lines a child wrote to standard error, without the empty one a closing
 newline leaves.

 @param stderr - what the child wrote

 @returns the lines, in order

 @example
 ```ts
 const said = linesOf({ stderr: result.stderr }); // ['mvm: ...']
 ```
 */
function linesOf({ stderr, }: { readonly stderr: string; },): readonly string[] {
  return stderr.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },);
}

//endregion Fixtures

await describe({
  name: 'a create or a clone refuses a name a machine holds',
  concurrency: 1,
  children: [
    it({
      name: 'a create under a held name prints one mvm sentence, names the machine and the command that ends it, and asks for no machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeWorld({
          instances: [
            standing({
              id: 'i-held',
              name: 'mvm-held',
            },),
          ],
          sandbox,
        },);
        const made = await runCli({
          args: [
            'create',
            'held',
          ],
          backendWords: ['--backend', 'ovh',],
          env: ovhChildEnv({ state, },),
          sandbox,
        },);
        expect(made.exitCode,).toBe(1,);
        /**
         What the child wrote to standard error: the one sentence, behind the
         prefix the command's failure report puts on it.
         */
        const said = linesOf({ stderr: made.stderr, },);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('mvm: OVHcloud already lists mvm-held as ACTIVE',);
        expect(said[0],).toContain('end that machine with mvm --backend ovh destroy held.',);
        /**
         Everything the stand-in answered, which a create that went ahead would
         grow with the region read and the create request itself.
         */
        const calls = await cloudCalls({ state, },);
        expect(
          calls.filter(function makesAMachine(line,) {
            return line.startsWith('POST ',);
          },),
        ).toStrictEqual([],);
        expect(
          calls.filter(function readsTheWalk(line,) {
            return line.includes('/region',);
          },),
        ).toStrictEqual([],);
      },
    },),

    it({
      name: 'a clone into a held name prints one mvm sentence and snapshots nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeWorld({
          instances: [
            standing({
              id: 'i-source',
              name: 'mvm-source',
            },),
            standing({
              id: 'i-taken',
              name: 'mvm-taken',
            },),
          ],
          sandbox,
        },);
        const made = await runCli({
          args: [
            'create',
            'taken',
            '--from',
            'source',
          ],
          backendWords: ['--backend', 'ovh',],
          env: ovhChildEnv({ state, },),
          sandbox,
        },);
        expect(made.exitCode,).toBe(1,);
        /**
         What the child wrote to standard error: one sentence naming the
         destination the listing already holds.
         */
        const said = linesOf({ stderr: made.stderr, },);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('mvm: OVHcloud already lists mvm-taken as ACTIVE',);
        expect(said[0],).toContain('end that machine with mvm --backend ovh destroy taken.',);
        /**
         Everything the stand-in answered, which a clone that went ahead would
         grow with its snapshot of the source.
         */
        const calls = await cloudCalls({ state, },);
        expect(
          calls.filter(function makesAMachine(line,) {
            return line.startsWith('POST ',);
          },),
        ).toStrictEqual([],);
        expect(
          calls.filter(function readsTheWalk(line,) {
            return line.includes('/region',);
          },),
        ).toStrictEqual([],);
      },
    },),

    it({
      name: 'a create under a free name is let past the check into the region walk',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeWorld({
          instances: [
            standing({
              id: 'i-other',
              name: 'mvm-other',
            },),
          ],
          sandbox,
        },);
        const made = await runCli({
          args: [
            'create',
            'free',
          ],
          backendWords: ['--backend', 'ovh',],
          env: ovhChildEnv({ state, },),
          sandbox,
        },);
        expect(made.stderr,).not.toContain('already lists',);
        /**
         Everything the stand-in answered: the walk's own first read stands in
         it, which only a create the check let past ever sends.
         */
        const calls = await cloudCalls({ state, },);
        expect(
          calls.some(function readsARegion(line,) {
            return line.endsWith('/region',);
          },),
        ).toBe(true,);
      },
    },),
  ],
},);
