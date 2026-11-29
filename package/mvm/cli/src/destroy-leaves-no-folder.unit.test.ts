/**
 A destroy leaves nothing of the machine under the account's `vms` directory, on
 every backend and on each way a destroy can end early.

 The machine is a stand-in in every case: the built `mvm` runs with a disposable
 `HOME` and a stand-in `virsh`, and a cloud backend's provider is answered by
 `fixture.cloud-api-stand-in.ts` inside the child process. No libvirt domain, no
 cloud instance and no provider request exists anywhere in this file.

 Each case that removes a folder has its control here:
 the case beside it that takes the removal out and shows the folder stays, so a
 green below proves something.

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
  writeExecutable,
} from './fixture.cli-harness.ts';

//region Paths and fixtures

/**
 Stand-in for the two cloud APIs, loaded into the child process the built CLI runs
 in so a destroy there asks a listing this test wrote.
 */
const CLOUD_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.cloud-api-stand-in.ts',
);

/**
 An `ssh` that writes the public key `ssh-keygen` would and then answers as the
 backend expects: no output, status 0.

 The OVHcloud and Hetzner backends make their own keypair on the first run, so the
 stand-in also has to write one when `ssh-keygen` is what was asked.
 */
const FAKE_SSH_BODY = [
  "const { writeFileSync } = require('node:fs');",
  "const args = process.argv.slice(2);",
  "const target = args.at(-1) ?? '';",
  "if (process.argv[1].endsWith('ssh') && args.includes('-o') && target.includes('id_ed25519')) {",
  String.raw`  writeFileSync(target, 'stand-in private key; no ssh ever reads it\n', { mode: 0o600 });`,
  String.raw`  writeFileSync(target + '.pub', 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey stand-in\n');`,
  '}',
].join('\n',);

/**
 The OVHcloud values the backend requires, each made up.

 @returns the variables a destroy of an OVHcloud machine needs

 @example
 ```ts
 const env = ovhEnv({ state: '/somewhere' });
 ```
 */
function ovhEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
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
 Writes the world the cloud stand-in answers from, and the stand-in `ssh` both
 cloud backends run.

 @param machines - the provider's machines, keyed by backend kind

 @param sandbox - sandbox whose home and stand-in directory are used

 @returns the state directory the stand-in's world and calls land in

 @example
 ```ts
 const state = await prepareCloud({ machines: { instances: [{ id: 'i-1', name: 'mvm-dev' }] }, sandbox });
 ```
 */
async function prepareCloud({
  machines,
  sandbox,
}: {
  readonly machines: {
    readonly instances?: readonly { readonly id: string | number; readonly name: string; }[];
    readonly servers?: readonly { readonly id: string | number; readonly name: string; }[];
  };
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
      instances: machines.instances ?? [],
      servers: machines.servers ?? [],
    },),
  );
  for (const name of [
    'ssh',
    'ssh-keygen',
    'scp',
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- three short writes, each named
    await writeExecutable({
      body: FAKE_SSH_BODY,
      name,
      sandbox,
    },);
  }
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
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 The files under a directory, at any depth, or none when it is not there.

 @param path - directory to read

 @returns the relative paths of everything inside it

 @example
 ```ts
 await entriesUnder({ path: join(sandbox.vms, 'dev') });
 ```
 */
async function entriesUnder({ path, }: { readonly path: string; },): Promise<readonly string[]> {
  try {
    /**
     Everything under the directory, folders included.
     */
    const { readdir, } = await import('node:fs/promises');
    return (await readdir(
      path,
      { recursive: true, },
    )).toSorted();
  }
  catch (error) {
    // A stand-in that wrote no call and a world the stand-in never read are the
    // same answer to a case asking what the child did: nothing recorded yet.
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

//endregion Paths and fixtures

await describe({
  name: 'a destroy leaves nothing of the machine under the vms directory',
  concurrency: 1,
  children: [
    //region The libvirt backend

    describe({
      name: 'on the libvirt backend',
      children: [
        it({
          name: 'a create and then a destroy leave no folder for the machine',
          fn: async () => {
            await using sandbox = await createSandbox({ virtiofsd: true, },);
            await prepareCreate(sandbox,);
            const made = await runCli({
              args: [
                'create',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(made.exitCode,).toBe(0,);
            const folder = join(
              sandbox.vms,
              'dev',
            );
            expect(await entriesUnder({ path: folder, },),).toContain('shared',);
            await writeFile(
              join(
                folder,
                'shared',
                'kept-by-the-guest.txt',
              ),
              'a file a guest wrote into its shared folder\n',
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
            expect(destroyed.stdout,).toContain('held 1 file',);
          },
        },),

        it({
          name: 'a destroy of a folder libvirt never defined removes it, which is the machine a failed create left',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            const folder = join(
              sandbox.vms,
              'zfs-nested-checkout-probe',
            );
            await mkdir(
              join(
                folder,
                'shared',
              ),
              { recursive: true, },
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                'zfs-nested-checkout-probe',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain('libvirt defines no machine named zfs-nested-checkout-probe',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'a destroy of a name neither libvirt nor the disk has is still refused, naming the folder',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            const destroyed = await runCli({
              args: [
                'destroy',
                'nothing-of-this-name',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('no VM named nothing-of-this-name',);
            expect(destroyed.stderr,).toContain(join(
              sandbox.vms,
              'nothing-of-this-name',
            ),);
          },
        },),

        it({
          name: 'a create that fails before the domain is defined leaves no folder',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            // The template is there and no qemu-img is: the create makes its folder,
            // then fails on the disk, which is the failure a bounded round hits.
            await writeTemplate(sandbox,);
            const made = await runCli({
              args: [
                'create',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(made.exitCode,).toBe(1,);
            expect(made.stderr,).toContain('The executable `qemu-img` was not found',);
            // The vms directory itself is read: a folder this case's machine made and
            // left empty would read as nothing at all if the folder were the subject.
            expect(await entriesUnder({ path: sandbox.vms, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'a clone refused for a source with no disk leaves no folder for the clone',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const made = await runCli({
              args: [
                'create',
                'copy',
                '--from',
                'no-such-source',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(made.exitCode,).toBe(1,);
            expect(made.stderr,).toContain('not found',);
            expect(await entriesUnder({ path: sandbox.vms, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'destroy --all removes the folder of every machine it destroys and leaves one no domain accounts for',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [
                {
                  name: 'mvm-one',
                  state: 'running',
                },
                {
                  name: 'mvm-two',
                  state: 'shut off',
                },
              ],
            },);
            for (const name of [
              'one',
              'two',
              'left-over',
            ]) {
              // oxlint-disable-next-line no-await-in-loop -- three short folders, each named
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
              args: [
                'destroy',
                '--all',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'one',
            ), },),).toStrictEqual([],);
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'two',
            ), },),).toStrictEqual([],);
            // No domain accounts for this one, so --all neither names it nor removes it.
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'left-over',
            ), },),).toStrictEqual(['shared',]);
          },
        },),

        it({
          name: 'leftovers names the folders with no domain behind them and removes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [
                {
                  name: 'mvm-dev',
                  state: 'running',
                },
              ],
            },);
            for (const name of [
              'dev',
              'left-over',
            ]) {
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

            const listed = await runCli({
              args: ['leftovers',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('left-over',);
            expect(listed.stdout,).not.toContain('dev  ',);
            expect(listed.stdout,).toContain('nothing here was removed',);
            // The folder is still there, with the folder inside it.
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'left-over',
            ), },),).toStrictEqual(['shared',]);
          },
        },),
      ],
    },),

    //endregion The libvirt backend

    //region The cloud backends

    describe({
      name: 'on the ovh backend',
      children: [
        it({
          name: 'a destroy of a machine the project still holds leaves no folder for it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-1',
                  name: 'mvm-fm-s1',
                },
              ], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'fm-s1',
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
              args: [
                'destroy',
                'fm-s1',
              ],
              backendWords: ['--backend', 'ovh',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...ovhEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(await cloudCalls({ state, }),).toContain('DELETE /v1/cloud/project/mvm-stand-in-project/instance/i-1',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
            expect(destroyed.stdout,).toContain('held 1 file',);
          },
        },),

        it({
          name: 'a destroy of a machine the project no longer holds removes the folder it left',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'already-gone',
            );
            await mkdir(
              join(
                folder,
                'shared',
              ),
              { recursive: true, },
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                'already-gone',
              ],
              backendWords: ['--backend', 'ovh',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...ovhEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain('no OVHcloud instance is named already-gone any more',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'a destroy leaves a folder holding a local machine alone and names the command that ends it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-2',
                  name: 'mvm-shared-name',
                },
              ], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'shared-name',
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
                'meta.json',
              ),
              '{"fileTransfer":"virtiofs"}\n',
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                'shared-name',
              ],
              backendWords: ['--backend', 'ovh',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...ovhEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(1,);
            expect(destroyed.stderr,).toContain('mvm --backend libvirt destroy shared-name',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([
              'meta.json',
              'shared',
            ],);
          },
        },),

        it({
          name: 'destroy --all removes the folder of every instance it deletes and of every name no instance carries',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [
                {
                  id: 'i-1',
                  name: 'mvm-one',
                },
                {
                  id: 'i-2',
                  name: 'mvm-two',
                },
              ], },
              sandbox,
            },);
            for (const name of [
              'one',
              'two',
              'fm-s1',
              'a-local-machine',
            ]) {
              // oxlint-disable-next-line no-await-in-loop -- four short folders, each named
              await mkdir(
                join(
                  sandbox.vms,
                  name,
                  'shared',
                ),
                { recursive: true, },
              );
            }
            await writeFile(
              join(
                sandbox.vms,
                'a-local-machine',
                'meta.json',
              ),
              '{"fileTransfer":"virtiofs"}\n',
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                '--all',
              ],
              backendWords: ['--backend', 'ovh',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...ovhEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            for (const name of [
              'one',
              'two',
              'fm-s1',
            ]) {
              // oxlint-disable-next-line no-await-in-loop -- three answers, each named
              expect(await entriesUnder({ path: join(
                sandbox.vms,
                name,
              ), },),).toStrictEqual([],);
            }
            // A folder holding a local machine's records belongs to another backend.
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'a-local-machine',
            ), },),).toStrictEqual([
              'meta.json',
              'shared',
            ],);
          },
        },),

        it({
          name: 'leftovers names the folder a destroyed machine left and removes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { instances: [], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'fm-s1',
            );
            await mkdir(
              join(
                folder,
                'shared',
              ),
              { recursive: true, },
            );

            const listed = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'ovh',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...ovhEnv({ state, },),
              },
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('fm-s1',);
            expect(listed.stdout,).toContain('nothing here was removed',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual(['shared',]);
          },
        },),
      ],
    },),

    describe({
      name: 'on the hetzner backend',
      children: [
        it({
          name: 'a destroy of a server leaves no folder for it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [
                {
                  id: 7,
                  name: 'mvm-hz-1',
                },
              ], },
              sandbox,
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

            const destroyed = await runCli({
              args: [
                'destroy',
                'hz-1',
              ],
              backendWords: ['--backend', 'hetzner',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...hetznerEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(await cloudCalls({ state, }),).toContain('DELETE /v1/servers/7',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'a destroy of a server the project no longer holds removes the folder it left',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'hz-gone',
            );
            await mkdir(
              join(
                folder,
                'shared',
              ),
              { recursive: true, },
            );

            const destroyed = await runCli({
              args: [
                'destroy',
                'hz-gone',
              ],
              backendWords: ['--backend', 'hetzner',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...hetznerEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain('no Hetzner server is named hz-gone any more',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'destroy --all removes the folder of every server it deletes and of every name no server carries',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [
                {
                  id: 7,
                  name: 'mvm-one',
                },
              ], },
              sandbox,
            },);
            for (const name of [
              'one',
              'hz-left-over',
            ]) {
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
              args: [
                'destroy',
                '--all',
              ],
              backendWords: ['--backend', 'hetzner',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...hetznerEnv({ state, },),
              },
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'one',
            ), },),).toStrictEqual([],);
            expect(await entriesUnder({ path: join(
              sandbox.vms,
              'hz-left-over',
            ), },),).toStrictEqual([],);
          },
        },),

        it({
          name: 'leftovers names what no server is behind and removes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareCloud({
              machines: { servers: [], },
              sandbox,
            },);
            const folder = join(
              sandbox.vms,
              'hz-left-over',
            );
            await mkdir(
              join(
                folder,
                'shared',
              ),
              { recursive: true, },
            );

            const listed = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'hetzner',],
              env: {
                ...fakeVirshEnv(sandbox,),
                ...hetznerEnv({ state, },),
              },
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('hz-left-over',);
            expect(await entriesUnder({ path: folder, },),).toStrictEqual(['shared',]);
          },
        },),
      ],
    },),

    //endregion The cloud backends

    //region The push that made a cloud machine's folder here

    it({
      name: 'a push to a name this host has no machine for is refused and makes no folder',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const source = join(
          sandbox.home,
          'pushed.txt',
        );
        await writeFile(
          source,
          'a file a person pushed\n',
        );
        const pushed = await runCli({
          args: [
            'push',
            'fm-s1',
            source,
            '/mnt/shared/pushed.txt',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(1,);
        expect(pushed.stderr,).toContain('holds no machine record',);
        expect(await entriesUnder({ path: sandbox.vms, },),).toStrictEqual([],);
      },
    },),

    //endregion The push that made a cloud machine's folder here
  ],
},);

/**
 Writes the cached Ubuntu template the stand-in `create` boots from.

 @param sandbox - sandbox whose home receives the template

 @example
 ```ts
 await writeTemplate(sandbox);
 ```
 */
async function writeTemplate(sandbox: Sandbox,): Promise<void> {
  /**
   Directory cached template images live in.
   */
  const images = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'images',
  );
  await mkdir(
    images,
    { recursive: true, },
  );
  await writeFile(
    join(
      images,
      'template-ubuntu.qcow2',
    ),
    '',
  );
}

/**
 Writes the cached template and a stand-in `qemu-img` that accepts every call, so
 a create on the stand-in libvirt gets as far as being ready.

 @param sandbox - sandbox the create runs in

 @example
 ```ts
 await prepareCreate(sandbox);
 ```
 */
async function prepareCreate(sandbox: Sandbox,): Promise<void> {
  await writeTemplate(sandbox,);
  await writeExecutable({
    body: [
      'const { writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      'if (args[0] === \'create\') writeFileSync(args.at(-2), \'\');',
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
}
