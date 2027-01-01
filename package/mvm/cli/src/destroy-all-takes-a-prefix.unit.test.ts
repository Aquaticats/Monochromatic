/**
 What `mvm destroy --all` does when one account holds several rounds' machines:
 `--all --prefix` ends only the machines whose names begin that prefix,
 a bare `--all` ends nothing and names every machine that stands with both ways on,
 a bare `--all` with nothing standing says so and succeeds,
 `--no-enforce-one-round` ends every machine, and a name that only contains the
 prefix stays.

 The Hetzner cloud stand-in answers every listing and delete inside the child
 process, so no provider request leaves this machine and no server exists anywhere.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  cloudCalls,
  hetznerEnv,
  prepareCloud,
} from './fixture.cloud-cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 The words that name the Hetzner backend in a run's argument list.
 */
const HETZNER_BACKEND: readonly string[] = [
  '--backend',
  'hetzner',
];

/**
 The machine names the two rounds hold: this round's `yd-` pair, the other
 round's `yz-` server, and a name that only contains `yd-` after its start.
 */
const TWO_ROUNDS = [
  {
    id: 1,
    name: 'mvm-yd-01',
  },
  {
    id: 2,
    name: 'mvm-yd-02',
  },
  {
    id: 3,
    name: 'mvm-yz-03',
  },
  {
    id: 4,
    name: 'mvm-ayd-04',
  },
] as const;

/**
 Writes the servers one case's world holds into the cloud stand-in.

 @param sandbox - sandbox whose state directory receives the world

 @param servers - servers the stand-in lists

 @returns the state directory the stand-in reads and records calls in

 @example
 ```ts
 const state = await writeServers({ sandbox });
 ```
 */
async function writeServers({
  sandbox,
  servers,
}: {
  readonly sandbox: Sandbox;
  readonly servers: readonly {
    readonly id: number;
    readonly name: string;
  }[];
},): Promise<string> {
  return await prepareCloud({
    machines: { servers, },
    sandbox,
  },);
}

/**
 The deletes a case's runs recorded, in order.

 @param calls - the stand-in's recorded requests

 @returns every delete line, as `DELETE path`

 @example
 ```ts
 const deletes = deletesIn({ calls: await cloudCalls({ state }) });
 ```
 */
function deletesIn({ calls, }: { readonly calls: readonly string[]; },): readonly string[] {
  return calls.filter(function isADelete(call,) {
    return call.startsWith('DELETE ',);
  },);
}

//endregion Fixtures

await describe({
  name: 'destroy --all ends only the machines of a named round',
  concurrency: 1,
  children: [
    it({
      name: 'ends only the machines whose name begins the prefix, and leaves one that only contains it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: TWO_ROUNDS,
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--prefix',
            'yd-',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
          'DELETE /v1/servers/1',
          'DELETE /v1/servers/2',
        ],);
      },
    },),

    it({
      name: 'takes the same prefix with mvm- in front',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: TWO_ROUNDS,
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--prefix',
            'mvm-yd-',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
          'DELETE /v1/servers/1',
          'DELETE /v1/servers/2',
        ],);
      },
    },),

    it({
      name: 'a bare --all ends nothing, names every machine that stands and gives both ways on',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: TWO_ROUNDS,
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stdout,).toContain('yd-01',);
        expect(destroyed.stdout,).toContain('yd-02',);
        expect(destroyed.stdout,).toContain('yz-03',);
        expect(destroyed.stdout,).toContain('ayd-04',);
        expect(destroyed.stderr,).toContain('--prefix',);
        expect(destroyed.stderr,).toContain('--no-enforce-one-round',);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
      },
    },),

    it({
      name: 'a bare --all with nothing standing says so and ends with 0',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: [],
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(destroyed.stderr,).toContain('no VMs found',);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
      },
    },),

    it({
      name: '--no-enforce-one-round ends every machine that stands',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: TWO_ROUNDS,
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
          'DELETE /v1/servers/1',
          'DELETE /v1/servers/2',
          'DELETE /v1/servers/3',
          'DELETE /v1/servers/4',
        ],);
      },
    },),

    it({
      name: 'ends the other machines when one delete action fails, then names the machine that may still stand and what Hetzner said',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          deleteActions: { '70': ['error',], },
          machines: {
            servers: [
              {
                deleteActionId: 70,
                id: 1,
                name: 'mvm-yd-01',
              },
              {
                id: 2,
                name: 'mvm-yd-02',
              },
            ],
          },
          sandbox,
        },);
        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--prefix',
            'yd-',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
          'DELETE /v1/servers/1',
          'DELETE /v1/servers/2',
        ],);
        expect(destroyed.stderr,).toContain('these may still stand: yd-01: ',);
        expect(destroyed.stderr,).toContain('the stand-in says the delete action failed',);
      },
    },),

    it({
      name: 'says what to write when --prefix stands beside a machine name but without --all',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await writeServers({
          sandbox,
          servers: [],
        },);
        const refused = await runCli({
          args: [
            'destroy',
            '--prefix',
            'yd-',
            'x',
          ],
          backendWords: HETZNER_BACKEND,
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(refused.exitCode,).toBe(1,);
        expect(refused.stderr,).toContain('mvm destroy --all --prefix',);
        expect(refused.stderr,).toContain('mvm destroy --all --no-enforce-one-round',);
      },
    },),
  ],
},);
