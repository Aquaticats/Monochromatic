/**
 For libvirt, Podman, Hetzner and OVHcloud, `destroy --all` goes on past the
 first of three machines whose end fails, ends the other two, and fails naming
 the first with the provider's reason.

 Every case runs the built `mvm` against that provider's existing stand-in with
 a disposable `HOME`: the fake `virsh` for libvirt, the fake `podman` for
 Podman, and the cloud stand-in for Hetzner and OVHcloud inside the child
 process. No domain, container, server or provider request exists anywhere.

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
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  cloudCalls,
  entriesUnder,
  hetznerEnv,
  ovhEnv,
  prepareCloud,
} from './fixture.cloud-cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Machine names the three cases share, all starting `da-`.
 */
const MACHINE_NAMES: readonly string[] = [
  'da-01',
  'da-02',
  'da-03',
];

/**
 What the fake virsh answers when libvirt refuses to stop the first domain,
 made up for this stand-in.
 */
const STOP_REFUSED = [
  'error: Failed to destroy domain \'mvm-da-01\'',
  'error: the stand-in says da-01 will not stop',
].join('\n',);

/**
 What the cloud stand-in answers when Hetzner refuses the first delete,
 made up for this stand-in.
 */
const HETZNER_DELETE_REFUSED = 'the stand-in says Hetzner refused the delete of da-01';

/**
 What the cloud stand-in answers when OVHcloud refuses the first delete,
 made up for this stand-in.
 */
const OVH_DELETE_REFUSED = 'the stand-in says OVHcloud refused the delete of da-01';

/**
 Makes the folder this host keeps under one machine's name.

 @param name - machine name without the mvm- prefix

 @param sandbox - sandbox whose `vms` directory receives it

 @example
 ```ts
 await machineFolder({ name: 'da-01', sandbox });
 ```
 */
async function machineFolder({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Machine folder path.
   */
  const folder = join(
    sandbox.vms,
    name,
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
      'marker.txt',
    ),
    'kept while the machine stands\n',
  );
}

//endregion Fixtures

await describe({
  name: 'destroy --all goes on past a machine that does not end',
  concurrency: 1,
  children: [
    //region libvirt

    it({
      name: 'libvirt ends the other two domains, fails, and names da-01 with libvirt\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-da-01',
              state: 'running',
            },
            {
              name: 'mvm-da-02',
              state: 'shut off',
            },
            {
              name: 'mvm-da-03',
              state: 'shut off',
            },
          ],
          stopFailures: { 'mvm-da-01': STOP_REFUSED, },
        },);
        for (const name of MACHINE_NAMES) {
          // oxlint-disable-next-line no-await-in-loop -- one short folder, each named
          await machineFolder({ name, sandbox, },);
        }

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-01',);
        expect(destroyed.stderr,).toContain('the stand-in says da-01 will not stop',);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-02',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-03',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-01',
        ), },),).toContain('marker.txt',);
      },
    },),

    //endregion libvirt

    //region Podman

    it({
      name: 'Podman ends the other two containers, fails, and names da-01 with Podman\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         File holding the fake Podman's container table.
         */
        const podmanState = join(
          sandbox.home,
          '.fake-podman',
          'state.json',
        );
        await writeFile(
          podmanState,
          JSON.stringify({
            builds: [],
            containers: MACHINE_NAMES.map(function container(name,) {
              return {
                Image: 'stand-in-image',
                Labels: { mvm: 'true', },
                Names: [`mvm-${name}`,],
                State: 'running',
              };
            },),
            images: [],
            refusedRemovalsOf: ['mvm-da-01',],
          },),
        );

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'podman',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-01',);
        expect(destroyed.stderr,).toContain('the stand-in refuses to remove mvm-da-01',);
        /**
         Container table after the sweep.
         */
        const left: unknown = JSON.parse(await readFile(podmanState, 'utf8',),);
        expect(left,).toHaveProperty('containers', [{ Image: 'stand-in-image', Labels: { mvm: 'true', }, Names: ['mvm-da-01',], State: 'running', },],);
      },
    },),

    //endregion Podman

    //region Hetzner

    it({
      name: 'Hetzner ends the other two servers, fails, and names da-01 with Hetzner\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: {
            servers: [
              {
                deleteFailure: HETZNER_DELETE_REFUSED,
                id: 1,
                name: 'mvm-da-01',
              },
              {
                id: 2,
                name: 'mvm-da-02',
              },
              {
                id: 3,
                name: 'mvm-da-03',
              },
            ],
          },
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'hetzner',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-01',);
        expect(destroyed.stderr,).toContain(HETZNER_DELETE_REFUSED,);
        expect(
          (await cloudCalls({ state, },))
            .filter(function isDelete(call,) {
              return call.startsWith('DELETE ',);
            },),
        ).toStrictEqual([
          'DELETE /v1/servers/1',
          'DELETE /v1/servers/2',
          'DELETE /v1/servers/3',
        ],);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'hetzner',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...hetznerEnv({ state, },),
          },
          sandbox,
        },);
        expect(listed.stdout,).toContain('da-01',);
        expect(listed.stdout,).not.toContain('da-02',);
        expect(listed.stdout,).not.toContain('da-03',);
      },
    },),

    //endregion Hetzner

    //region OVHcloud

    it({
      name: 'OVHcloud ends the other two instances, fails, and names da-01 with OVHcloud\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: {
            instances: [
              {
                deleteFailure: OVH_DELETE_REFUSED,
                id: 'i-1',
                name: 'mvm-da-01',
              },
              {
                id: 'i-2',
                name: 'mvm-da-02',
              },
              {
                id: 'i-3',
                name: 'mvm-da-03',
              },
            ],
          },
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'ovh',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...ovhEnv({ state, },),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-01',);
        expect(destroyed.stderr,).toContain(OVH_DELETE_REFUSED,);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'ovh',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...ovhEnv({ state, },),
          },
          sandbox,
        },);
        expect(listed.stdout,).toContain('da-01',);
        expect(listed.stdout,).not.toContain('da-02',);
        expect(listed.stdout,).not.toContain('da-03',);
      },
    },),

    //endregion OVHcloud
  ],
},);
