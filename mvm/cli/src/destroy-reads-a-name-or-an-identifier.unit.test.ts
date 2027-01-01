/**
 What `mvm destroy` ends, from the one word it is given, on each backend: a name
 ends every machine the project's listing holds under it on OVHcloud and the one
 machine of that name elsewhere, an identifier ends the one machine OVHcloud
 numbers that way, a word that is both is refused with the two commands that
 settle it, and a backend with no identifier refuses the identifier reading
 instead of ending a machine whose name looks like one.

 Every case runs the built `mvm` against the cloud stand-in of
 `fixture.cloud-api-stand-in.ts` inside the child process, or against
 `fixture.fake-virsh.ts` for the local backend, with a disposable `HOME`. No
 provider request leaves this machine, no instance or server exists anywhere, and a
 pair of one name is written into the stand-in's world because the provider is what
 allows one.

 @module
 */

import {
  mkdir,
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
 The words that name the OVHcloud backend in a run's argument list.
 */
const OVH_BACKEND: readonly string[] = [
  '--backend',
  'ovh',
];

/**
 The words that name the Hetzner backend in a run's argument list.
 */
const HETZNER_BACKEND: readonly string[] = [
  '--backend',
  'hetzner',
];

/**
 Makes the folder this host keeps under one machine's name, holding one file, so a
 case can show whether a destroy removed it.

 @param sandbox - sandbox whose `vms` directory the folder stands under

 @param name - VM name without the mvm- prefix

 @returns the folder's path

 @example
 ```ts
 const folder = await machineFolderWithAFile({ sandbox, name: 'dev' });
 ```
 */
async function machineFolderWithAFile({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder this host keeps under that name.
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
      'shared',
      'subject.tar.gz',
    ),
    'the archive a round pushed\n',
  );
  return folder;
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
  name: 'mvm destroy reads a name or an identifier',
  concurrency: 1,
  children: [
    //region A name

    describe({
      name: 'on the ovh backend',
      children: [
        it({
          name: 'ends the one machine a name is held by, and takes the folder it left',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'dev',
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'dev',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-dev',
            ],);
            expect(destroyed.stdout,).toContain('destroying dev (id i-dev)',);
            expect(destroyed.stdout,).toContain('VM dev destroyed: the project\'s listing has let it go and its own record answers no machine',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'ends every machine a name two machines hold, and takes the folder once none holds it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-dev-one',
                  name: 'mvm-dev',
                },
                {
                  id: 'i-dev-two',
                  name: 'mvm-dev',
                },
              ], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'dev',
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'dev',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-dev-one',
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-dev-two',
            ],);
            expect(destroyed.stdout,).toContain('destroying dev (id i-dev-one)',);
            expect(destroyed.stdout,).toContain('destroying dev (id i-dev-two)',);
            expect(destroyed.stdout,).toContain('every VM named dev destroyed: the project\'s listing has let them go and their own records answer no machine',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'ends every machine of a name the caller named with --by name, prints nothing about ambiguity, and leaves no folder',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-dev-one',
                  name: 'mvm-dev',
                },
                {
                  id: 'i-dev-two',
                  name: 'mvm-dev',
                },
              ], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'dev',
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'name',
                'dev',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toHaveLength(2,);
            expect(destroyed.stderr,).not.toContain('ambiguous',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'takes the folder a name no machine holds any more left behind, and says so',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'already-gone',
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'already-gone',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain('no OVHcloud instance is named already-gone any more',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),

        //endregion A name

        //region An identifier

        it({
          name: 'ends the one machine of an identifier and keeps the folder while another machine holds the name',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-dev-one',
                  name: 'mvm-dev',
                },
                {
                  id: 'i-dev-two',
                  name: 'mvm-dev',
                },
              ], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'dev',
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'id',
                'i-dev-two',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            // The one machine of that identifier went, and the machine of the same name did not.
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-dev-two',
            ],);
            expect(destroyed.stdout,).toContain('destroying dev (id i-dev-two)',);
            // The folder belongs to the name, which a machine still holds.
            expect(destroyed.stdout,).toContain('because the project\'s listing still holds 1 machine(s) named dev',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual(['shared', 'shared/subject.tar.gz',],);
          },
        },),
        it({
          name: 'ends the last machine of a name by its identifier, and takes the folder once no machine holds the name',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-dev',
                  name: 'mvm-dev',
                },
                {
                  id: 'i-build',
                  name: 'mvm-build',
                },
              ], },
              sandbox,
            },);
            const folder = await machineFolderWithAFile({
              name: 'build',
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'id',
                'i-build',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            // Only the identified machine went, and its name now belongs to no machine.
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-build',
            ],);
            expect(destroyed.stdout,).not.toContain('this host keeps',);
            expect(destroyed.stdout,).toContain('nothing this host kept for build is left',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads a word that is one machine\'s identifier and no machine\'s name as that identifier, and ends that one machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-dev-one',
                  name: 'mvm-dev',
                },
                {
                  id: 'i-dev-two',
                  name: 'mvm-dev',
                },
              ], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'i-dev-two',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([
              'DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-dev-two',
            ],);
          },
        },),
        it({
          name: 'refuses an identifier of an instance whose name carries no mvm prefix, and deletes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-web',
                name: 'web-1',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'id',
                'i-web',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('no mvm-managed OVHcloud instance has the identifier i-web',);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),

        //endregion An identifier

        //region A word that is neither, and one that is both

        it({
          name: 'refuses a word that is neither a name a machine holds nor an identifier of one, and deletes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'ghost',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('no mvm-managed OVHcloud instance named ghost, and this host keeps no folder for it either',);
            expect(destroyed.stderr,).toContain(join(
              sandbox.vms,
              'ghost',
            ),);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a word that is both a machine\'s name and another machine\'s identifier, printing both commands',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'dev',
                  name: 'mvm-build',
                },
                {
                  id: 'i-dev',
                  name: 'mvm-dev',
                },
              ], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'dev',],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('--by name dev',);
            expect(destroyed.stderr,).toContain('--by id dev',);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),

        //endregion A word that is neither, and one that is both
      ],
    },),

    //region A backend with no identifier reading

    describe({
      name: 'on the libvirt backend',
      children: [
        it({
          name: 'refuses --by id, saying the backend has no identifier, and touches no domain',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-dev',
                state: 'running',
              },],
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'id',
                'i-dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('the libvirt backend has no provider identifier for its machines',);
            expect(destroyed.stderr,).toContain('mvm --backend libvirt destroy <name>',);
            // Nothing was asked of libvirt at all, so no force-stop ran for the domain.
            expect(await entriesUnder({ path: sandbox.state, },),).not.toContain('calls.jsonl',);
          },
        },),
        it({
          name: 'ends the machine of a name with --by name, as it does with no --by',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-dev',
                state: 'running',
              },],
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'name',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain('destroying VM dev',);
            expect(destroyed.stdout,).toContain('VM dev destroyed',);
          },
        },),
      ],
    },),

    describe({
      name: 'on the hetzner backend',
      children: [
        it({
          name: 'refuses --by id, saying only the OVHcloud backend reads an identifier, and deletes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [{
                id: 7,
                name: 'mvm-hz-1',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'id',
                '7',
              ],
              backendWords: HETZNER_BACKEND,
              env: hetznerEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('the Hetzner backend looks no server up by its identifier',);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'still refuses a name two servers hold, which no Hetzner trial was run for',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [
                {
                  id: 7,
                  name: 'mvm-hz-1',
                },
                {
                  id: 8,
                  name: 'mvm-hz-1',
                },
              ], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'name',
                'hz-1',
              ],
              backendWords: HETZNER_BACKEND,
              env: hetznerEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('ambiguous: 2 mvm-managed Hetzner servers named hz-1',);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a word that is neither a server nor a folder, naming the folder, and deletes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', 'ghost',],
              backendWords: HETZNER_BACKEND,
              env: hetznerEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('no mvm-managed Hetzner server named ghost, and this host keeps no folder for it either',);
            expect(destroyed.stderr,).toContain(join(
              sandbox.vms,
              'ghost',
            ),);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
      ],
    },),

    //endregion A backend with no identifier reading

    //region The grammar

    describe({
      name: 'the destroy grammar',
      children: [
        it({
          name: 'refuses --by beside --all, naming both commands a caller may write instead',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--all',
                '--by',
                'name',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('it cannot stand beside --all',);
            expect(destroyed.stderr,).toContain('mvm destroy --all',);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses --all beside a word and --by, which is no form the grammar has',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--all',
                '--by',
                'name',
                'dev',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a reading that is neither id nor name, before any backend is asked anything',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'machine',
                'dev',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(await cloudCalls({ state, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses --by given twice',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                '--by',
                'name',
                '--by',
                'id',
                'dev',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(await cloudCalls({ state, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads the word before --by as readily as after it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [{
                id: 'i-dev',
                name: 'mvm-dev',
              },], },
              sandbox,
            },);
            const destroyed = await runCli({
              args: [
                'destroy',
                'dev',
                '--by',
                'name',
              ],
              backendWords: OVH_BACKEND,
              env: ovhEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(deletesIn({ calls: await cloudCalls({ state, },), },),).toHaveLength(1,);
          },
        },),
      ],
    },),

    //endregion The grammar
  ],
},);
