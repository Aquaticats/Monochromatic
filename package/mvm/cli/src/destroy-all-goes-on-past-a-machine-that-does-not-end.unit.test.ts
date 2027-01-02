/**
 For libvirt, Podman, Hetzner, OVHcloud, Beam container and Cloud Run, `destroy --all`
 goes on past the second of three machines whose end fails, ends the first and
 third, and fails naming the second with the provider's reason.

 Every case runs the built `mvm` against that provider's existing stand-in with
 a disposable `HOME`: the fake `virsh` for libvirt, the fake `podman` for
 Podman, the cloud stand-in for Hetzner and OVHcloud, the Beam stand-in for Beam
 container, and the Cloud Run stand-in for Cloud Run inside the child process.
 No domain, container, server, job or provider request exists anywhere.

 @module
 */

import {
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CONTAINER_ROUTE_RECORD_VERSION,
  CONTAINER_ROUTES_DIR_ENV,
  GCLOUD_COMMAND_ENV,
  gcloudRunJobName,
  writeContainerRouteRecord,
} from '../dist/final/node/index.mjs';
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
import {
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';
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
 What the fake virsh answers when libvirt refuses to stop the second domain,
 made up for this stand-in.
 */
const STOP_REFUSED = [
  'error: Failed to destroy domain \'mvm-da-02\'',
  'error: the stand-in says da-02 will not stop',
].join('\n',);

/**
 What the cloud stand-in answers when Hetzner refuses the second delete,
 made up for this stand-in.
 */
const HETZNER_DELETE_REFUSED = 'the stand-in says Hetzner refused the delete of da-02';

/**
 What the cloud stand-in answers when Hetzner refuses the image listing,
 made up for this stand-in.
 */
const HETZNER_IMAGE_LISTING_REFUSED = 'the stand-in says Hetzner refused the image listing';

/**
 What the cloud stand-in answers when OVHcloud refuses the second delete,
 made up for this stand-in.
 */
const OVH_DELETE_REFUSED = 'the stand-in says OVHcloud refused the delete of da-02';

/**
 Environment variable naming the Cloud Run stand-in's state folder.
 */
const GCLOUD_RUN_STATE_ENV = 'MVM_FAKE_GCLOUD_RUN_DIR';

/**
 Stand-in executable for the Cloud Run jobs command.
 */
const GCLOUD_RUN_STAND_IN = join(
  import.meta.dirname,
  'backend',
  'gcloud-run',
  'fixture.gcloud-run-cli-stand-in.ts',
);

/**
 Route records folder inside one sandbox's home.
 */
function routesFolder(sandbox: Sandbox,): string {
  return join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'container-routes',
  );
}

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
      name: 'libvirt ends the other two domains, fails, and names da-02 with libvirt\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-da-01',
              state: 'shut off',
            },
            {
              name: 'mvm-da-02',
              state: 'running',
            },
            {
              name: 'mvm-da-03',
              state: 'shut off',
            },
          ],
          stopFailures: { 'mvm-da-02': STOP_REFUSED, },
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
        expect(destroyed.stderr,).toContain('da-02',);
        expect(destroyed.stderr,).toContain('the stand-in says da-02 will not stop',);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-01',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-03',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-02',
        ), },),).toContain('marker.txt',);
      },
    },),

    //endregion libvirt

    //region Podman

    it({
      name: 'Podman ends the other two containers, fails, and names da-02 with Podman\'s reason',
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
            refusedRemovalsOf: ['mvm-da-02',],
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
        expect(destroyed.stderr,).toContain('da-02',);
        expect(destroyed.stderr,).toContain('the stand-in refuses to remove mvm-da-02',);
        /**
         Container table after the sweep.
         */
        const left = JSON.parse(await readFile(podmanState, 'utf8',),) as {
          readonly containers: readonly { readonly Names: readonly string[]; }[];
        };
        expect(left.containers.map(function namesOf(container,) {
          return container.Names;
        },),).toStrictEqual([['mvm-da-02',],],);
      },
    },),

    //endregion Podman

    //region Hetzner

    it({
      name: 'Hetzner ends the other two servers, fails, and names da-02 with Hetzner\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: {
            servers: [
              {
                id: 1,
                name: 'mvm-da-01',
              },
              {
                deleteFailure: HETZNER_DELETE_REFUSED,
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
        expect(destroyed.stderr,).toContain('da-02',);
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
        expect(listed.stdout,).not.toContain('da-01',);
        expect(listed.stdout,).toContain('da-02',);
        expect(listed.stdout,).not.toContain('da-03',);
      },
    },),

    it({
      name: 'Hetzner names a server that does not end and a snapshot listing that fails, and removes the folders it may remove',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          imageListingFailure: HETZNER_IMAGE_LISTING_REFUSED,
          machines: {
            servers: [
              {
                id: 1,
                name: 'mvm-da-01',
              },
              {
                deleteFailure: HETZNER_DELETE_REFUSED,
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
        for (const name of [
          ...MACHINE_NAMES,
          'da-left-over',
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- one short folder, each named
          await machineFolder({ name, sandbox, },);
        }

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
        expect(destroyed.stderr,).toContain('da-02',);
        expect(destroyed.stderr,).toContain(HETZNER_DELETE_REFUSED,);
        expect(destroyed.stderr,).toContain(HETZNER_IMAGE_LISTING_REFUSED,);
        expect(destroyed.stderr,).toContain('snapshot',);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-01',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-03',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-left-over',
        ), },),).toStrictEqual([],);
        expect(await entriesUnder({ path: join(
          sandbox.vms,
          'da-02',
        ), },),).toContain('marker.txt',);
      },
    },),

    //endregion Hetzner

    //region OVHcloud

    it({
      name: 'OVHcloud ends the other two instances, fails, and names da-02 with OVHcloud\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: {
            instances: [
              {
                id: 'i-1',
                name: 'mvm-da-01',
              },
              {
                deleteFailure: OVH_DELETE_REFUSED,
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
        expect(destroyed.stderr,).toContain('da-02',);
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
        expect(listed.stdout,).not.toContain('da-01',);
        expect(listed.stdout,).toContain('da-02',);
        expect(listed.stdout,).not.toContain('da-03',);
      },
    },),

    //endregion OVHcloud

    //region Beam container

    it({
      name: 'Beam container ends the other two sandboxes, fails, and names da-02 with Beam\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Route records folder for this case.
         */
        const routes = routesFolder(sandbox,);
        /**
         Sandboxes the stand-in world holds, keyed by container identifier.
         */
        const containers = Object.fromEntries(MACHINE_NAMES.map(function sandboxOf(name,) {
          /**
           Container identifier this machine's route record carries.
           */
          const id = `container-mvm-${name}`;
          return [id, {
            container_id: id,
            name: `mvm-${name}`,
            status: 'RUNNING',
          },];
        },),);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            containers,
            containerStopFailsFor: ['container-mvm-da-02',],
          },
        },);
        await Promise.all(MACHINE_NAMES.map(async function record(name,) {
          await writeContainerRouteRecord({
            dir: routes,
            record: {
              createdAt: '2026-12-25T20:00:00.000Z',
              name,
              providerName: `container-mvm-${name}`,
              route: 'beam-container',
              version: CONTAINER_ROUTE_RECORD_VERSION,
            },
          },);
        },),);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'beam-container',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...beamEnv({ state, },),
            [CONTAINER_ROUTES_DIR_ENV]: routes,
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-02',);
        expect(destroyed.stderr,).toContain('stopping the container was refused',);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.containers ?? {},),).toStrictEqual(['container-mvm-da-02',],);
        expect(
          await readdir(join(routes, 'beam-container',),),
        ).toStrictEqual(['da-02.json',],);
      },
    },),

    //endregion Beam container

    //region Cloud Run

    it({
      name: 'Cloud Run ends the other two jobs, fails, and names da-02 with Cloud Run\'s reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Route records folder for this case.
         */
        const routes = routesFolder(sandbox,);
        /**
         Stand-in state folder for this case.
         */
        const state = join(sandbox.state, 'gcloud-run',);
        await mkdir(state, { recursive: true, },);
        await writeFile(
          join(state, 'world.json',),
          JSON.stringify({
            deleteFailsFor: [gcloudRunJobName('da-02',),],
            regions: {
              'us-central1': {
                rows: MACHINE_NAMES.map(function row(name,) {
                  return { metadata: { name: gcloudRunJobName(name,), }, };
                },),
              },
            },
          },),
        );
        await Promise.all(MACHINE_NAMES.map(async function record(name,) {
          await writeContainerRouteRecord({
            dir: routes,
            record: {
              createdAt: '2026-12-25T20:00:00.000Z',
              name,
              providerName: gcloudRunJobName(name,),
              region: 'us-central1',
              route: 'gcloud-run',
              version: CONTAINER_ROUTE_RECORD_VERSION,
            },
          },);
        },),);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'gcloud-run',],
          env: {
            ...fakeVirshEnv(sandbox,),
            [CONTAINER_ROUTES_DIR_ENV]: routes,
            [GCLOUD_RUN_STATE_ENV]: state,
            [GCLOUD_COMMAND_ENV]: JSON.stringify([
              STAND_IN_RUNTIME,
              GCLOUD_RUN_STAND_IN,
            ],),
          },
          sandbox,
        },);

        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('da-02',);
        expect(destroyed.stderr,).toContain('the stand-in refuses the delete of mvm-da-02',);
        expect(
          await readdir(join(routes, 'gcloud-run',),),
        ).toStrictEqual(['da-02.json',],);
      },
    },),

    //endregion Cloud Run
  ],
},);
