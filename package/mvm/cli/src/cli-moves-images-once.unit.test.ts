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

//region Fixtures

/**
 A name the registry downloads, so the move reads it as mvm's own file.
 */
const DOWNLOADED_NAME = 'noble-server-cloudimg-amd64.img';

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
            expect(printed,).toContain(`moved ${written.downloaded} to ${join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            )}`,);
            expect(printed,).toContain('as a link to it',);
            expect(printed,).toContain(written.persons,);

            expect(await contentOf(join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            ),),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.downloaded,),).toContain('unreadable',);
            expect(await contentOf(join(
              cacheImages(sandbox,),
              BAKED_TEMPLATE_NAME,
            ),),).toBe(TEMPLATE_CONTENT,);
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
            expect(`${result.stdout}${result.stderr}`,).not.toContain('moved ',);
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
            expect(await contentOf(join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            ),),).toContain('unreadable',);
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

            // The listing fails for the token it was not given, which is before
            // any request: what this case reads is the folders.
            const result = await runCli({
              args: ['list',],
              backendWords: [
                '--backend',
                'hetzner',
              ],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);

            /**
             Everything the run printed, whichever stream it used.
             */
            const printed = `${result.stdout}${result.stderr}`;
            expect(printed,).not.toContain('moved ');
            expect(printed,).not.toContain(written.downloaded,);
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
            expect(await contentOf(join(
              cacheImages(sandbox,),
              DOWNLOADED_NAME,
            ),),).toContain('unreadable',);
            expect(await contentOf(join(
              cacheImages(sandbox,),
              BAKED_TEMPLATE_NAME,
            ),),).toContain('unreadable',);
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

            expect(`${result.stdout}${result.stderr}`,).not.toContain('moved ');
            expect(await contentOf(written.downloaded,),).toBe(DOWNLOADED_CONTENT,);
            expect(await contentOf(written.baked,),).toBe(TEMPLATE_CONTENT,);
          },
        },),
      ],
    },),
  ],
},);
