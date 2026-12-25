/**
 Whether a build's checksum file is due to be written again, asked of a throwaway Git repository.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { CHECKSUM_FILE, } from './checksum-file.ts';
import { declarationsMoved, } from './declarations-moved.ts';

/**
 Runs Git in the throwaway repository, with an identity of its own.

 @param cwd - the repository

 @param args - Git's arguments

 @throws {@link Error} When Git fails

 @example
 ```ts
 git({ repository: '/tmp/a', args: ['init'], });
 ```
 */
function git({
  repository,
  args,
}: {
  readonly repository: string;
  readonly args: readonly string[];
},): void {
  /**
   How Git ended.
   */
  const ended = spawnSync(
    'git',
    [
      '-C',
      repository,
      '-c',
      'user.name=stand-in',
      '-c',
      'user.email=stand-in@example.invalid',
      ...args,
    ],
    { encoding: 'utf8', },
  );
  if (ended.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${ended.stderr}`,);
}

await describe({
  name: '',
  children: [
    describe({
      name: declarationsMoved.name,
      children: [
        it({
          name: 'is due without a committed file, not after committing it, and again once a declaration changes',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'declarations-moved-', },);
            /**
             The build inside the repository.
             */
            const build = join(
              directory.path,
              'build',
            );
            await mkdir(
              join(
                build,
                'gradle',
              ),
              { recursive: true, },
            );
            git({
              repository: directory.path,
              args: ['init', '--quiet',],
            },);
            await writeFile(
              join(
                build,
                'settings.gradle.kts',
              ),
              'rootProject.name = "a"\n',
            );
            git({
              repository: directory.path,
              args: ['add', 'build/settings.gradle.kts',],
            },);
            git({
              repository: directory.path,
              args: ['commit', '--quiet', '--message', 'declarations', '--', 'build/settings.gradle.kts',],
            },);
            /**
             The question, as each step asks it.
             */
            async function due(): Promise<boolean> {
              return await declarationsMoved({
                repository: directory.path,
                build: 'build',
                declarations: ['settings.gradle.kts',],
              },);
            }
            expect(await due(),).toBe(true,);
            await writeFile(
              join(
                build,
                CHECKSUM_FILE,
              ),
              '<verification-metadata/>\n',
            );
            git({
              repository: directory.path,
              args: ['add', 'build/gradle/verification-metadata.xml',],
            },);
            git({
              repository: directory.path,
              args: ['commit', '--quiet', '--message', 'checksums', '--', 'build/gradle/verification-metadata.xml',],
            },);
            expect(await due(),).toBe(false,);
            await writeFile(
              join(
                build,
                'settings.gradle.kts',
              ),
              'rootProject.name = "b"\n',
            );
            expect(await due(),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
