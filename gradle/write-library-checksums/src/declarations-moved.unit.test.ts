/**
 Whether a build's checksum file is due to be written again, asked of a throwaway build folder.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CHECKSUM_FILE,
  EMPTY_CHECKSUM_FILE,
  withDeclarationsDigest,
} from './checksum-file.ts';
import {
  declarationsDigest,
  declarationsMoved,
  movedBuildsOf,
} from './declarations-moved.ts';

await describe({
  name: '',
  children: [
    describe({
      name: movedBuildsOf.name,
      children: [
        it({
          name: 'names only the builds whose file is not written from their declarations',
          fn: async () => {
            await using repository = await usingTempDirectory({ prefix: 'moved-builds-', },);
            /**
             Two builds with one declaring file each.
             */
            const builds = ['written', 'stale',].map(folder => ({ folder, declarations: ['build.gradle.kts',], }),);
            await Promise.all(builds.map(async function lay({ folder, },): Promise<void> {
              await mkdir(
                join(
                  repository.path,
                  folder,
                  'gradle',
                ),
                { recursive: true, },
              );
              await writeFile(
                join(
                  repository.path,
                  folder,
                  'build.gradle.kts',
                ),
                '// first\n',
              );
            },),);
            await writeFile(
              join(
                repository.path,
                'written',
                CHECKSUM_FILE,
              ),
              withDeclarationsDigest({
                text: EMPTY_CHECKSUM_FILE,
                digest: await declarationsDigest({
                  build: join(repository.path, 'written',),
                  declarations: ['build.gradle.kts',],
                },),
              },),
            );
            /**
             The builds that are due.
             */
            const due = await movedBuildsOf({
              repository: repository.path,
              builds,
            },);
            expect(due.map(build => build.folder),).toEqual(['stale',],);
          },
        },),
      ],
    },),
    describe({
      name: declarationsMoved.name,
      children: [
        it({
          name: 'is due without a file or without its digest, not once written, and again once a declaration changes',
          fn: async () => {
            await using build = await usingTempDirectory({ prefix: 'declarations-moved-', },);
            await mkdir(join(
              build.path,
              'gradle',
            ),);
            /**
             The declaring files.
             */
            const declarations = [
              'settings.gradle.kts',
              'build.gradle.kts',
            ];
            await Promise.all(declarations.map(async function declare(name: string,): Promise<void> {
              await writeFile(
                join(
                  build.path,
                  name,
                ),
                '// first\n',
              );
            },),);
            /**
             The question, as each step asks it.
             */
            async function due(): Promise<boolean> {
              return await declarationsMoved({
                build: build.path,
                declarations,
              },);
            }
            /**
             The checksum file.
             */
            const file = join(
              build.path,
              CHECKSUM_FILE,
            );
            expect(await due(),).toBe(true,);
            await writeFile(
              file,
              EMPTY_CHECKSUM_FILE,
            );
            expect(await due(),).toBe(true,);
            await writeFile(
              file,
              withDeclarationsDigest({
                text: EMPTY_CHECKSUM_FILE,
                digest: await declarationsDigest({
                  build: build.path,
                  declarations: declarations.toReversed(),
                },),
              },),
            );
            expect(await due(),).toBe(false,);
            await writeFile(
              join(
                build.path,
                'build.gradle.kts',
              ),
              '// second\n',
            );
            expect(await due(),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
