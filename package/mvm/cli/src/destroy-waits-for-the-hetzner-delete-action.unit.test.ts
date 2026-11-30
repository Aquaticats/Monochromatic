/**
 A Hetzner destroy returns only when the action its delete was answered with has
 reported the server gone, and `destroy --all` sends every delete before it reads
 any of those actions.

 The server is a stand-in in every case: the built `mvm` runs with a disposable
 `HOME`, and the provider is answered by `fixture.cloud-api-stand-in.ts` inside the
 child process. The stand-in's `DELETE` leaves the server in its listing and
 answers the action that deletes it, and only a read of that action that answers
 `success` drops the server from the listing, which is what the Hetzner Cloud
 OpenAPI document describes (`https://docs.hetzner.cloud/cloud.spec.json`,
 `delete_server` and `get_action`). So a case that finds the listing empty at the
 end has seen the destroy read the action until it finished.

 No libvirt domain, no cloud server and no provider request exists anywhere in
 this file.

 Each case is a control beside the behaviour it holds:

 - the action reads recorded in the `calls` file are the control for a destroy
   that returns at the delete's acceptance: such a destroy makes none of them;
 - the folder still standing after a failed action is the control for the wait
   coming before the folder's removal.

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
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';

//region Paths and fixtures

/**
 Stand-in for the two cloud APIs, loaded into the child process the built CLI runs
 in so a destroy there asks answers this file wrote.
 */
const CLOUD_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.cloud-api-stand-in.ts',
);

/**
 The Hetzner value the backend requires, made up.

 @param state - directory the cloud stand-in reads its world from

 @returns the variables a destroy of a Hetzner machine needs

 @example
 ```ts
 const env = hetznerEnv({ state: '/somewhere' });
 ```
 */
function hetznerEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    HCLOUD_TOKEN: 'standin-token-not-a-real-token',
    MVM_FAKE_CLOUD_API_DIR: state,
    NODE_OPTIONS: `--import=${CLOUD_STAND_IN}`,
  };
}

/**
 One Hetzner server the world holds, with the action its delete answers.

 @param id - server id

 @param name - full server name, with the `mvm-` prefix

 @param actionId - action id the delete answers

 @returns the server entry for `world.json`

 @example
 ```ts
 const server = deletedServer({ actionId: 70, id: 7, name: 'mvm-hz-1' });
 ```
 */
function deletedServer({
  actionId,
  id,
  name,
}: {
  readonly actionId: number;
  readonly id: number;
  readonly name: string;
},): Record<string, unknown> {
  return {
    deleteActionId: actionId,
    id,
    name,
  };
}

/**
 Writes the world the cloud stand-in answers from.

 @param world - the provider's servers and the statuses their actions answer

 @param sandbox - sandbox whose home and stand-in directory are used

 @returns the state directory the stand-in's world and calls land in

 @example
 ```ts
 const state = await prepareCloud({ sandbox, world: { deleteActions: {}, servers: [] } });
 ```
 */
async function prepareCloud({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: Readonly<Record<string, unknown>>;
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
    JSON.stringify(world,),
  );
  return state;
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
    if (Error.isError(error))
      return [];
    throw error;
  }
}

/**
 The action ids the stand-in has recorded a `success` for, which are the deletes
 that finished.

 @param state - the state directory the stand-in writes its record to

 @returns every finished action id, in the order they finished

 @example
 ```ts
 expect(await finishedActionIds({ state })).toStrictEqual(['70']);
 ```
 */
async function finishedActionIds({ state, }: {
  readonly state: string;
},): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(
        state,
        'finished-actions',
      ),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // No record yet and a record this test may not read are the same answer: no
    // delete has finished.
    if (Error.isError(error))
      return [];
    throw error;
  }
}

/**
 One server a case wrote into its world.
 */
type StandingServer = {
  /**
   Identifier of the action the server's delete answers, when the case named one.
   */
  readonly deleteActionId?: number;
  /**
   Server id the delete renames.
   */
  readonly id: number;
};

/**
 The servers a case wrote into its world file, read through one guard.

 @param world - the parsed world file

 @returns the servers it holds, each with the id its delete names

 @example
 ```ts
 serversOf({ world: { servers: [] } }); // []
 ```
 */
function serversOf({ world, }: { readonly world: unknown; },): readonly StandingServer[] {
  if ((typeof world) !== 'object')
    return [];
  if (world === null)
    return [];
  if (!('servers' in world))
    return [];
  /**
   The world's servers, each checked by the filter below.
   */
  const { servers, } = world;
  if (!Array.isArray(servers,))
    return [];
  return servers.filter(function named(entry: unknown,): entry is StandingServer {
    return ((typeof entry) === 'object')
      && (entry !== null)
      && ('id' in entry);
  },);
}

/**
 The servers the stand-in's listing holds now: the world's servers, less every
 server whose delete action has answered `success`.

 @param state - the state directory the world was written in

 @returns the servers the provider's own listing holds now

 @example
 ```ts
 expect(await listedNow({ state })).toStrictEqual([]);
 ```
 */
async function listedNow({ state, }: { readonly state: string; },): Promise<readonly StandingServer[]> {
  /**
   The action ids a read has answered `success` for, which are the deletes that
   finished.
   */
  const finished = new Set(await finishedActionIds({ state, },),);
  return serversOf({
    world: JSON.parse(await readFile(
      join(
        state,
        'world.json',
      ),
      'utf8',
    ),),
  },).filter(function standing(server,) {
    return !finished.has(String(server.deleteActionId ?? server.id,),);
  },);
}

/**
 The lines of a command's output that hold a phrase, in order.

 @param output - what the child wrote to one stream

 @param phrase - text each named line holds

 @returns the matching lines, oldest first

 @example
 ```ts
 saidLines({ output: stdout, phrase: 'still deleting' });
 ```
 */
function saidLines({ output, phrase, }: {
  readonly output: string;
  readonly phrase: string;
},): readonly string[] {
  return output
    .split('\n',)
    .filter(function holds(line,) {
      return line.includes(phrase,);
    },);
}

/**
 Every request the child made that names an action, in the order it made them.

 @param calls - the stand-in's recorded lines

 @returns the action reads, oldest first

 @example
 ```ts
 actionReads({ calls: await cloudCalls({ state }) });
 ```
 */
function actionReads({ calls, }: { readonly calls: readonly string[]; },): readonly string[] {
  return calls.filter(function readsAction(line,) {
    return line.startsWith('GET /v1/actions/',);
  },);
}

/**
 The index of the first line starting with a phrase, or -1 when no line does.

 @param calls - the stand-in's recorded lines

 @param phrase - text the line starts with

 @returns the index of the first matching line

 @example
 ```ts
 firstLineStartingWith({ calls, phrase: 'DELETE ' });
 ```
 */
function firstLineStartingWith({ calls, phrase, }: {
  readonly calls: readonly string[];
  readonly phrase: string;
},): number {
  return calls.findIndex(function starts(line,) {
    return line.startsWith(phrase,);
  },);
}

//endregion Paths and fixtures

await describe({
  name: 'a Hetzner destroy waits for the action its delete was answered with',
  concurrency: 1,
  children: [
    //region One machine

    it({
      name: 'an action that succeeds after two polls is reported gone only after those polls',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          sandbox,
          world: {
            deleteActions: { '70': ['running', 'running', 'success',], },
            servers: [deletedServer({
              actionId: 70,
              id: 7,
              name: 'mvm-hz-1',
            },),],
          },
        },);
        const folder = join(
          sandbox.vms,
          'hz-1',
        );
        await mkdir(
          join(
            folder,
            'shared',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            folder,
            'shared',
            'subject.tar.gz',
          ),
          'the archive a round pushed\n',
        );

        const destroyed = await runCli({
          args: ['destroy', 'hz-1',],
          backendWords: ['--backend', 'hetzner',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(0,);
        /**
         The action reads the child made, which are the wait's own.
         */
        const reads = actionReads({ calls: await cloudCalls({ state, },), },);
        // Three reads: the two that answered `running` and the one that answered
        // `success`, which is the only one that takes the server out of the
        // stand-in's listing.
        expect(reads,).toHaveLength(3,);
        // The delete comes before the first read of the action it answered.
        const calls = await cloudCalls({ state, },);
        expect(firstLineStartingWith({ calls, phrase: 'DELETE /v1/servers/7', },),).toBeLessThan(
          firstLineStartingWith({ calls, phrase: 'GET /v1/actions/70', },),
        );
        // The server is gone from the provider's own listing, which only a read of
        // a `success` action takes it out of: the destroy ended after that read.
        expect(await listedNow({ state, },),).toStrictEqual([],);
        // A status met twice is said once.
        expect(saidLines({ output: destroyed.stdout, phrase: 'still deleting', },),).toHaveLength(1,);
        expect(destroyed.stdout,).toContain("Hetzner's action 70 reported success",);
        expect(destroyed.stdout,).toContain('held 1 file',);
      },
    },),

    it({
      name: 'an action that reports an error is a failure naming the action and what Hetzner said, and the folder stays',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          sandbox,
          world: {
            deleteActions: { '70': ['running', 'error',], },
            servers: [deletedServer({
              actionId: 70,
              id: 7,
              name: 'mvm-hz-1',
            },),],
          },
        },);
        const folder = join(
          sandbox.vms,
          'hz-1',
        );
        await mkdir(
          join(
            folder,
            'shared',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            folder,
            'shared',
            'kept-by-a-person.txt',
          ),
          'a file a person kept beside the machine\n',
        );

        const destroyed = await runCli({
          args: ['destroy', 'hz-1',],
          backendWords: ['--backend', 'hetzner',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('hz-1',);
        expect(destroyed.stderr,).toContain('action 70',);
        expect(destroyed.stderr,).toContain('the stand-in says the delete action failed',);
        expect(destroyed.stderr,).toContain('mvm --backend hetzner list',);
        expect(destroyed.stdout,).not.toContain('destroyed',);
        // The folder is what this host kept for the machine, and the wait comes
        // before its removal, so a delete that did not finish leaves it here.
        expect((await readFile(
          join(
            folder,
            'shared',
            'kept-by-a-person.txt',
          ),
          'utf8',
        )),).toBe('a file a person kept beside the machine\n',);
      },
    },),

    //endregion One machine

    //region Every machine

    it({
      name: 'destroy --all sends both deletes before it reads either action, and says each status once',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          sandbox,
          world: {
            deleteActions: {
              '70': ['running', 'success',],
              '71': ['running', 'success',],
            },
            servers: [
              deletedServer({
                actionId: 70,
                id: 7,
                name: 'mvm-one',
              },),
              deletedServer({
                actionId: 71,
                id: 8,
                name: 'mvm-two',
              },),
            ],
          },
        },);
        for (const name of ['one', 'two',]) {
          // oxlint-disable-next-line no-await-in-loop -- two short folders, each named
          await mkdir(
            join(
              sandbox.vms,
              name,
              'shared',
            ),
            { recursive: true, },
          );
        }

        const destroyed = await runCli({
          args: ['destroy', '--all',],
          backendWords: ['--backend', 'hetzner',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(0,);
        const calls = await cloudCalls({ state, },);
        /**
         Where the first read of any action stands in the request log.
         */
        const firstRead = firstLineStartingWith({ calls, phrase: 'GET /v1/actions/', },);
        // Both deletes went before the first read of either action, so the servers
        // delete in parallel and the wait spends one bound on the sweep.
        expect(firstRead,).toBeGreaterThan(-1,);
        expect(firstLineStartingWith({ calls, phrase: 'DELETE /v1/servers/7', },),).toBeLessThan(firstRead,);
        expect(firstLineStartingWith({ calls, phrase: 'DELETE /v1/servers/8', },),).toBeLessThan(firstRead,);
        // Each action was read twice: once while it ran, once when it finished.
        expect(
          actionReads({ calls, },)
            .filter(function ofAction70(line,) {
              return line.endsWith('/70',);
            },),
        ).toHaveLength(2,);
        expect(
          actionReads({ calls, },)
            .filter(function ofAction71(line,) {
              return line.endsWith('/71',);
            },),
        ).toHaveLength(2,);
        expect(await listedNow({ state, },),).toStrictEqual([],);
        expect(saidLines({ output: destroyed.stdout, phrase: 'is still deleting', },),).toHaveLength(2,);
        expect(destroyed.stdout,).toContain('Hetzner accepted every delete; waiting for every action to report its server gone',);
      },
    },),

    //endregion Every machine
  ],
},);
