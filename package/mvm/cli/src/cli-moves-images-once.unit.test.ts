/**
 The move of an earlier mvm's images happens on a command that needs a local
 image, and on no other command.

 The rule this holds is the one the change was briefed with: a command on a
 backend that keeps no local image, or a command that only lists a guest, must
 move nothing, wait for nothing and print nothing about a move, because dozens of
 agent rounds hold rented machines while several gigabytes take minutes to copy.

 Every case runs the built `mvm` with a disposable home and a stand-in `virsh`, so
 no libvirt domain, cloud instance or account directory is touched.

 Each arm has its control:

 - the cloud backend's listing is the control for the local listing, and the
   libvirt create is the control for both: it is the command that must move them.

 @module
 */

import {
  mkdir,
  readFile,
  readlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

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
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Stand-in for the two cloud APIs, loaded into the child process the built CLI runs
 in so a listing there asks a world this test wrote.

 It answers every request itself, so no call this file makes reaches OVHcloud or
 Hetzner Cloud.
 */
const CLOUD_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.cloud-api-stand-in.ts',
);

/**
 A name the registry downloads, so the move reads it as mvm's own file.
 */
const DOWNLOADED_NAME = 'resolute-server-cloudimg-amd64.img';

/**
 A name mvm bakes, whose old copy a guest's disk may record.
 */
const BAKED_TEMPLATE_NAME = 'template-ubuntu.qcow2';

/**
 A name mvm never writes, standing for a template a person built by hand.
 */
const A_PERSONS_TEMPLATE_NAME = 'cachyos-by-hand.qcow2';

/**
 The bytes of the downloaded image in every case.
 */
const DOWNLOADED_CONTENT = 'the bytes of a cloud image\n';

/**
 The bytes of the baked template in every case.
 */
const TEMPLATE_CONTENT = 'the bytes of a baked template\n';

/**
 Fills the data folder's images folder with one file of each kind, so a case says
 which of them the command it runs moves.

 @param sandbox - sandbox whose disposable home receives the files

 @returns the paths of the three files, in the order they were written

 @example
 ```ts
 const written = await writeAnEarlierMvmsImages(sandbox);
 ```
 */
async function writeAnEarlierMvmsImages(sandbox: Sandbox,): Promise<{
  readonly baked: string;
  readonly downloaded: string;
  readonly persons: string;
}> {
  /**
   The folder an earlier mvm kept every image in.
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
  /**
   Path of the downloaded file.
   */
  const downloaded = join(
    images,
    DOWNLOADED_NAME,
  );
  /**
   Path of the baked template.
   */
  const baked = join(
    images,
    BAKED_TEMPLATE_NAME,
  );
  /**
   Path of the person's template.
   */
  const persons = join(
    images,
    A_PERSONS_TEMPLATE_NAME,
  );
  await writeFile(
    downloaded,
    DOWNLOADED_CONTENT,
  );
  await writeFile(
    baked,
    TEMPLATE_CONTENT,
  );
  await writeFile(
    persons,
    'a template only a person can make again\n',
  );
  return {
    baked,
    downloaded,
    persons,
  };
}

/**
 Writes the world the cloud stand-in answers from.

 @param machines - the provider's machines, keyed by backend kind

 @param sandbox - sandbox whose state directory receives the world

 @returns the state directory the stand-in reads

 @example
 ```ts
 const state = await prepareCloud({ machines: { servers: [{ id: 1, name: 'mvm-dev' }] }, sandbox });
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
  return state;
}

/**
 The cache folder's images folder inside a sandbox's disposable home.

 @param sandbox - sandbox whose home is read

 @returns the absolute path mvm reads its images from now

 @example
 ```ts
 const images = cacheImages(sandbox);
 ```
 */
function cacheImages(sandbox: Sandbox,): string {
  return join(
    sandbox.home,
    '.cache',
    'mvm',
    'images',
  );
}

/**
 What a path holds when the link is followed, or why it could not be read.

 @param path - absolute path to read

 @returns the bytes as text, or the failure's message

 @example
 ```ts
 const read = await contentOf('/a/path');
 ```
 */
async function contentOf(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return `unreadable: ${error.message}`;
    throw error;
  }
}

/**
 What a link points at, or why it could not be read.

 @param path - absolute path of the link

 @returns the path the link names, or the failure's message

 @example
 ```ts
 const target = await targetOf('/a/old/template-ubuntu.qcow2');
 ```
 */
async function targetOf(path: string,): Promise<string> {
  try {
    return await readlink(path,);
  }
  catch (error) {
    if (Error.isError(error,))
      return `not a link: ${error.message}`;
    throw error;
  }
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'a command that needs a local image',
      children: [
        it({
          name: 'moves what mvm downloaded and baked, and leaves a person\'s template in place',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             The three files an earlier mvm and a person left behind.
             */
            const written = await writeAnEarlierMvmsImages(sandbox,);

            // The create fails after the move, because no stand-in qemu-img is
            // installed: what this case reads is the folders, not the create.
            const result = await runCli({
              args: [
                'create',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);

            /**
             Everything the run printed, whichever stream it used.
             */
            const printed = `${result.stdout}${result.stderr}`;
            expect(printed,).toContain(`moved ${dirname(written.downloaded,)}`,);
            expect(printed,).toContain(`moved ${written.downloaded} to ${join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            )}`,);
            expect(printed,).toContain('as a link to it',);
            expect(printed,).toContain(written.persons,);

            /**
             Path of the downloaded image's copy in the cache folder.
             */
            const downloadedCopy = join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            );
            expect(await contentOf(downloadedCopy,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.downloaded,),).toContain('unreadable',);
            /**
             Path of the baked template's copy in the cache folder.
             */
            const templateCopy = join(
              cacheImages(sandbox,),
              BAKED_TEMPLATE_NAME,
            );
            expect(await contentOf(templateCopy,),).toBe(TEMPLATE_CONTENT,);
            expect(await targetOf(written.baked,),).toBe(join(
              cacheImages(sandbox,),
              BAKED_TEMPLATE_NAME,
            ),);
            expect(await contentOf(written.persons,),).toBe('a template only a person can make again\n',);
          },
        },),
      ],
    },),

    describe({
      name: 'a command that needs no local image',
      children: [
        it({
          name: 'moves nothing on the local backend listing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             The three files an earlier mvm and a person left behind.
             */
            const written = await writeAnEarlierMvmsImages(sandbox,);

            const result = await runCli({
              args: ['list',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);

            expect(result.exitCode,).toBe(0,);
            expect(`${result.stdout}${result.stderr}`,).not.toContain(`moved ${dirname(written.downloaded,)}`,);
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
            /**
             Path of the downloaded image's copy in the cache folder.
             */
            const downloadedCopy = join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            );
            expect(await contentOf(downloadedCopy,),).toContain('unreadable',);
          },
        },),
        it({
          name: 'moves nothing on a backend that keeps no local image',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             The three files an earlier mvm and a person left behind.
             */
            const written = await writeAnEarlierMvmsImages(sandbox,);
            /**
             The state directory the cloud stand-in reads its world from.
             */
            const state = await prepareCloud({
              machines: {
                servers: [
                  {
                    id: 1,
                    name: 'mvm-rented',
                  },
                ],
              },
              sandbox,
            },);

            const result = await runCli({
              args: ['list',],
              backendWords: [
                '--backend',
                'hetzner',
              ],
              env: {
                HCLOUD_TOKEN: 'standin-token-not-a-real-token',
                MVM_FAKE_CLOUD_API_DIR: state,
                NODE_OPTIONS: `--import=${CLOUD_STAND_IN}`,
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            // The listing itself worked, which is what makes this a control: a
            // command that reaches the provider and still moves nothing. The
            // line names the machine without the prefix mvm puts on it there.
            expect(result.stdout,).toContain('rented',);

            /**
             Everything the run printed, whichever stream it used.
             */
            const printed = `${result.stdout}${result.stderr}`;
            expect(printed,).not.toContain(`moved ${dirname(written.downloaded,)}`);
            expect(printed,).not.toContain(written.downloaded,);
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
            /**
             Path of the downloaded image's copy in the cache folder.
             */
            const downloadedCopy = join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            );
            expect(await contentOf(downloadedCopy,),).toContain('unreadable',);
            /**
             Path of the baked template's copy in the cache folder.
             */
            const templateCopy = join(
              cacheImages(sandbox,),
              BAKED_TEMPLATE_NAME,
            );
            expect(await contentOf(templateCopy,),).toContain('unreadable',);
          },
        },),
        it({
          name: 'moves nothing when a guest is destroyed',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [
              {
                name: 'mvm-dev',
                state: 'shut off',
              },
            ], },);
            /**
             The three files an earlier mvm and a person left behind.
             */
            const written = await writeAnEarlierMvmsImages(sandbox,);

            const result = await runCli({
              args: [
                'destroy',
                'dev',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);

            expect(`${result.stdout}${result.stderr}`,).not.toContain(`moved ${dirname(written.downloaded,)}`);
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
          },
        },),
      ],
    },),
  ],
},);
