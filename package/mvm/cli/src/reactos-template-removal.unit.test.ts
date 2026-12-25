/**
 Unit tests for the removal of old ReactOS files after a bake: the two newest
 templates stay, an older one stays while a disk under the machines folder names
 it, every older one stays when a disk cannot be read, and the records of failed
 builds no longer among the newest go. Each case runs
 `fixture.reactos-template-removal.ts` with a throwaway home and cache. No machine
 is started.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { qcow2Header, } from './fixture.qcow2-header.ts';
import { it, } from './fixture.test-limits.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

/**
 Builds of master, newest first.
 */
const [NEWEST, BEFORE, OLDER, OLDEST,] = [
  '0.4.17-dev-1443-ga9f9b6b',
  '0.4.17-dev-1442-gb68e5b8',
  '0.4.17-dev-1400-g1111111',
  '0.4.17-dev-1300-g2222222',
] as const;

/**
 A template's file name.
 */
function templateOf(id: string,): string {
  return `template-reactos-${id}.qcow2`;
}

/**
 What a case starts with: templates, failed records, and one disk under the
 machines folder that names a template or is not a disk at all.
 */
type Case = {
  readonly disk: { readonly backing: string; } | 'unreadable';
  readonly records: readonly string[];
  readonly templates: readonly string[];
};

/**
 Runs the removal for one case and returns the images folder's files after.
 */
async function filesAfterRemoval({ disk, records, templates, }: Case,): Promise<readonly string[]> {
  const home = await mkdtemp(join(await scratchRoot(), 'reactos-removal-',),);
  await using _home = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(home, { force: true, recursive: true, },);
    },
  };
  const images = join(home, 'cache', 'mvm', 'images',);
  const machine = join(home, '.local', 'share', 'mvm', 'vms', 'ros-a',);
  await Promise.all([mkdir(images, { recursive: true, },), mkdir(machine, { recursive: true, },),],);
  await Promise.all([
    ...templates.map(async (id,) => await writeFile(join(images, templateOf(id,),), 'template',),),
    ...records.map(async (name,) => await writeFile(join(images, name,), 'did not install',),),
    writeFile(join(machine, 'disk.qcow2',), (disk === 'unreadable') ? 'not a disk' : qcow2Header(join(images, templateOf(disk.backing,),),),),
  ],);
  // execFile is a callback API, bridged once
  const stdout = await new Promise<string>((resolve, reject,) => {
    // Ends the program should it never close.
    endAtTheLastResort({
      child: execFile(
        process.execPath,
        [join(import.meta.dirname, 'fixture.reactos-template-removal.ts',), NEWEST, BEFORE,],
        { env: { ...process.env, HOME: home, XDG_CACHE_HOME: join(home, 'cache',), }, },
        (error, out,) => {
          if (error === null)
            resolve(out,);
          else
            reject(new Error('the fixture failed', { cause: error, },),);
        },
      ),
    },);
  },);
  const answer = stdout.split('\n',).find((line,) => line.startsWith('FILES ',),) ?? 'FILES []';
  return JSON.parse(answer.slice('FILES '.length,),) as readonly string[];
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the removal of old ReactOS files',
      children: [
        it({
          name: 'keeps the two newest templates and one a disk names, and removes the rest with stale records',
          fn: async () => {
            const files = await filesAfterRemoval({
              disk: { backing: OLDER, },
              records: [`reactos-build-failed-${BEFORE}.txt`, `reactos-build-failed-${OLDEST}.txt`, `reactos-build-failed-${OLDEST}.png`,],
              templates: [NEWEST, BEFORE, OLDER, OLDEST,],
            },);
            expect(files,).toEqual([
              `reactos-build-failed-${BEFORE}.txt`,
              templateOf(OLDER,),
              templateOf(BEFORE,),
              templateOf(NEWEST,),
            ].toSorted(),);
          },
        },),
        it({
          name: 'keeps every template when a disk under the machines folder cannot be read',
          fn: async () => {
            const files = await filesAfterRemoval({ disk: 'unreadable', records: [], templates: [NEWEST, BEFORE, OLDER, OLDEST,], },);
            expect(files,).toEqual([NEWEST, BEFORE, OLDER, OLDEST,].map(templateOf,).toSorted(),);
          },
        },),
      ],
    },),
  ],
},);
