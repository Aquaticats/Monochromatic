/**
 One run's staging directory and the promotion of what it built, checked against real fixture directories so the
 commit of the rename and the removal of the staging directory are both exercised.
 */

import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createStagingDirectory,
  discardFailedBuild,
  promoteBuiltImage,
  StagedImageMissingError,
} from '../dist/final/node/build-staging.mjs';
import type { CommandRunner, } from '../dist/final/node/exec.mjs';

//region Fixtures

/**
 One command a step ran, as the recording runner saw it.
 */
type RecordedCommand = {
  readonly cmd: string;
  readonly args: readonly string[];
};

/**
 Builds a runner that records every command and can refuse one.

 @param failOn - Predicate naming the command that must fail; none means every command succeeds

 @returns The recorded calls, filled as the step runs, and the runner to pass it
 */
function recordCommands(
  {
    failOn,
  }: {
    readonly failOn?: (command: RecordedCommand,) => boolean;
  } = {},
): {
  readonly commands: RecordedCommand[];
  readonly runner: CommandRunner;
} {
  const commands: RecordedCommand[] = [];
  const runner: CommandRunner = async ({ cmd, args = [], },) => {
    const command = {
      cmd,
      args: [...args,],
    };
    commands.push(command,);
    if (failOn?.(command,) === true) {
      throw new Error(`${cmd} refused by the recording runner`,);
    }
    return '';
  };
  return {
    commands,
    runner,
  };
}

/**
 Fills a staging directory the way a converter leaves one.

 @param options - the case's own fixture folder, and what the fake converter wrote

 @returns Absolute path of the staging directory, inside the case's fixture folder
 */
async function stagedBuild(
  {
    fixtureDirectory,
    qcow2 = 'disk image',
    manifest,
  }: {
    readonly fixtureDirectory: string;
    readonly qcow2?: string;
    readonly manifest?: string;
  },
): Promise<string> {
  /**
   Staging directory the converter is told to write into.
   */
  const stagingDirectory = join(
    fixtureDirectory,
    'building',
    '9f0c1a2e-0000-4000-8000-000000000000',
  );
  await mkdir(
    join(
      stagingDirectory,
      'qcow2',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      stagingDirectory,
      'qcow2',
      'disk.qcow2',
    ),
    qcow2,
  );
  if (manifest !== undefined) {
    await writeFile(
      join(
        stagingDirectory,
        'manifest-qcow2.json',
      ),
      manifest,
    );
  }
  return stagingDirectory;
}

/**
 Reports whether anything stands at a path.

 @param path - path to probe

 @returns Whether the path resolved
 */
function pathIsThere(path: string,): boolean {
  return existsSync(path,);
}

/**
 Reads a promoted file.

 @param options - directory the promotion wrote into, and the path of the file below it

 @returns The file's text
 */
async function promotedText(
  {
    outputDirectory,
    segments,
  }: {
    readonly outputDirectory: string;
    readonly segments: readonly string[];
  },
): Promise<string> {
  return await readFile(
    join(
      outputDirectory,
      ...segments,
    ),
    'utf8',
  );
}

/**
 Changes a directory's mode for the enclosing `await using` scope and puts the earlier mode back after it.

 @param options - directory whose mode the case changes, and the mode it needs

 @returns Disposable that restores the mode the directory had
 */
async function directoryMode(
  {
    path,
    mode,
  }: {
    readonly path: string;
    readonly mode: number;
  },
): Promise<{ readonly [Symbol.asyncDispose]: () => Promise<void>; }> {
  /**
   Mode the directory had, which the scope puts back.
   */
  const earlier = (await stat(path,)).mode & 0o777;
  await chmod(
    path,
    mode,
  );
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await chmod(
        path,
        earlier,
      );
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: createStagingDirectory.name,
      children: [
        it({
          name: 'makes a directory of its own under the building folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-building-',
            ),);
            /**
             Folder a run makes its staging directories in.
             */
            const stagingParentDirectory = join(
              fixture.path,
              'building',
            );
            /**
             Directory the case asked for.
             */
            const stagingDirectory = await createStagingDirectory({ stagingParentDirectory, },);
            expect(pathIsThere(stagingDirectory,),).toBe(true,);
            expect(await readdir(stagingParentDirectory,),).toStrictEqual([stagingDirectory.split('/',)
              .at(-1,),],);
          },
        },),
        it({
          name: 'gives two runs two directories, so neither writes the other',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-building-unique-',
            ),);
            /**
             Folder both runs place their staging directories in, as two worktrees would.
             */
            const stagingParentDirectory = join(
              fixture.path,
              'building',
            );
            expect(await createStagingDirectory({ stagingParentDirectory, },),)
              .not.toBe(await createStagingDirectory({ stagingParentDirectory, },),);
            expect(await readdir(stagingParentDirectory,),).toHaveLength(2,);
          },
        },),
      ],
    },),
    describe({
      name: promoteBuiltImage.name,
      children: [
        it({
          name: 'renames the built image and its manifest into the output folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-promote-',
            ),);
            const stagingDirectory = await stagedBuild({
              fixtureDirectory: fixture.path,
              qcow2: 'promoted disk image',
              manifest: '{"name":"manifest-qcow2.json"}',
            },);
            /**
             Folder every run promotes into, the case's own here.
             */
            const outputDirectory = join(
              fixture.path,
              'output',
            );
            await promoteBuiltImage({
              stagingDirectory,
              outputDirectory,
            },);
            expect(await promotedText({
              outputDirectory,
              segments: [
                'qcow2',
                'disk.qcow2',
              ],
            },),).toBe('promoted disk image',);
            expect(await promotedText({
              outputDirectory,
              segments: ['manifest-qcow2.json',],
            },),)
              .toBe('{"name":"manifest-qcow2.json"}',);
          },
        },),
        it({
          name: 'leaves nothing behind under the staging folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-promote-clean-',
            ),);
            const stagingDirectory = await stagedBuild({
              fixtureDirectory: fixture.path,
              manifest: '{}',
            },);
            await promoteBuiltImage({
              stagingDirectory,
              outputDirectory: join(
                fixture.path,
                'output',
              ),
            },);
            expect(pathIsThere(stagingDirectory,),).toBe(false,);
            /**
             What the building folder holds once the staging directory has moved.
             */
            const leftOver = await readdir(join(
              fixture.path,
              'building',
            ),);
            expect(leftOver,).toStrictEqual([],);
          },
        },),
        it({
          name: 'replaces the image an earlier run promoted, so the later build is the one imported',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-promote-replace-',
            ),);
            /**
             Folder every run promotes into, the case's own here.
             */
            const outputDirectory = join(
              fixture.path,
              'output',
            );
            await promoteBuiltImage({
              stagingDirectory: await stagedBuild({
                fixtureDirectory: fixture.path,
                qcow2: 'earlier build',
              },),
              outputDirectory,
            },);
            await promoteBuiltImage({
              stagingDirectory: await stagedBuild({
                fixtureDirectory: fixture.path,
                qcow2: 'later build',
              },),
              outputDirectory,
            },);
            expect(await promotedText({
              outputDirectory,
              segments: [
                'qcow2',
                'disk.qcow2',
              ],
            },),).toBe('later build',);
          },
        },),
        it({
          name: 'promotes an image whose converter left no manifest',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-promote-no-manifest-',
            ),);
            /**
             Folder every run promotes into, the case's own here.
             */
            const outputDirectory = join(
              fixture.path,
              'output',
            );
            await promoteBuiltImage({
              stagingDirectory: await stagedBuild({ fixtureDirectory: fixture.path, },),
              outputDirectory,
            },);
            /**
             Whether the image and the manifest stand where the promotion puts them.
             */
            const imageIsThere = pathIsThere(join(
              outputDirectory,
              'qcow2',
              'disk.qcow2',
            ),);
            /**
             Whether a manifest a converter never wrote was invented by the promotion.
             */
            const manifestIsThere = pathIsThere(join(
              outputDirectory,
              'manifest-qcow2.json',
            ),);
            expect(imageIsThere,).toBe(true,);
            expect(manifestIsThere,).toBe(false,);
          },
        },),
        it({
          name: 'refuses to promote when the converter wrote no qcow2, naming the file it expected',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-promote-empty-',
            ),);
            /**
             Staging directory a converter claimed to have filled and did not.
             */
            const stagingDirectory = join(
              fixture.path,
              'building',
              '9f0c1a2e-0000-4000-8000-000000000000',
            );
            await mkdir(stagingDirectory, { recursive: true, },);
            /**
             Folder every run promotes into, the case's own here.
             */
            const outputDirectory = join(
              fixture.path,
              'output',
            );
            /**
             Why the promotion refused, so the case reads the class and the message.
             */
            let caught: unknown;
            try {
              await promoteBuiltImage({
                stagingDirectory,
                outputDirectory,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(StagedImageMissingError,);
            expect((caught as Error).message,).toContain(join(
              stagingDirectory,
              'qcow2',
              'disk.qcow2',
            ),);
            /**
             Whether a promotion that refused left an image at the output path.
             */
            const promotedImageIsThere = pathIsThere(join(
              outputDirectory,
              'qcow2',
              'disk.qcow2',
            ),);
            expect(promotedImageIsThere,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: discardFailedBuild.name,
      children: [
        it({
          name: 'hands the cache folder back and removes what the run staged',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-discard-',
            ),);
            /**
             Folder the failed run's rootful step may have written root-owned files into.
             */
            const cacheDirectory = join(
              fixture.path,
              'cache',
            );
            const { commands, runner, } = recordCommands();
            await discardFailedBuild({
              stagingDirectory: await stagedBuild({ fixtureDirectory: cacheDirectory, },),
              cacheDirectory,
              owner: 'fixture-user',
              runner,
            },);
            expect(commands,).toStrictEqual([
              {
                cmd: 'sudo',
                args: [
                  'chown',
                  '--recursive',
                  'fixture-user:fixture-user',
                  cacheDirectory,
                ],
              },
            ],);
            /**
             What the building folder holds once the failed build gave up its staging directory.
             */
            const leftOver = await readdir(join(
              cacheDirectory,
              'building',
            ),);
            expect(leftOver,).toStrictEqual([],);
          },
        },),
        it({
          name: 'names the repair command when the ownership change fails, and still removes the staging directory',
          fn: async (context,) => {
            const warn = context.sinon.spy(
              console,
              'warn',
            );
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-discard-chown-failed-',
            ),);
            /**
             Folder the failed run's rootful step may have written root-owned files into.
             */
            const cacheDirectory = join(
              fixture.path,
              'cache',
            );
            const { runner, } = recordCommands({ failOn: () => true, },);
            await discardFailedBuild({
              stagingDirectory: await stagedBuild({ fixtureDirectory: cacheDirectory, },),
              cacheDirectory,
              owner: 'fixture-user',
              runner,
            },);
            expect(warn.calledOnce,).toBe(true,);
            /**
             What the warning told the person to run.
             */
            const warning = String(warn.firstCall.args[0],);
            expect(warning,).toContain(`sudo chown --recursive fixture-user:fixture-user ${cacheDirectory}`,);
            expect(warning,).toContain('refused by the recording runner',);
            /**
             What the building folder holds once the failed build gave up its staging directory.
             */
            const leftOver = await readdir(join(
              cacheDirectory,
              'building',
            ),);
            expect(leftOver,).toStrictEqual([],);
          },
        },),
        it({
          name: 'names the removal command when the staging directory cannot be removed',
          skip: (process.getuid?.() ?? 0) === 0,
          fn: async (context,) => {
            const warn = context.sinon.spy(
              console,
              'warn',
            );
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-discard-rm-failed-',
            ),);
            /**
             Folder the failed run's rootful step may have written root-owned files into.
             */
            const cacheDirectory = join(
              fixture.path,
              'cache',
            );
            /**
             Staging directory the removal must fail on.
             */
            const stagingDirectory = await stagedBuild({ fixtureDirectory: cacheDirectory, },);
            /**
             Folder holding the staging directory, made unwritable so the removal fails the way a root-owned parent
             makes it fail.
             */
            const stagingParentDirectory = join(
              cacheDirectory,
              'building',
            );
            await using mode = await directoryMode({
              path: stagingParentDirectory,
              mode: 0o500,
            },);
            const { runner, } = recordCommands();
            await discardFailedBuild({
              stagingDirectory,
              cacheDirectory,
              owner: 'fixture-user',
              runner,
            },);
            expect(warn.calledOnce,).toBe(true,);
            expect(String(warn.firstCall.args[0],),).toContain(`rm --recursive --force ${stagingDirectory}`,);
          },
        },),
      ],
    },),
  ],
},);
