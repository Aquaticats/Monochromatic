/**
 Guards that two builds of one package can run at once, in one checkout: two tasks of one run, a person building while a
 test run builds, or a command that rebuilds what it is about to load.

 Each case runs the real Rolldown command twice over one throwaway package.
 The first build is held at `writeBundle`, its files staged and not yet moved, while the second runs.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildOnce,
  filesOf,
  type Flavor,
  FLAVORS,
  startHeldBuild,
  writeSources,
} from './a-package-built-again-fixture.ts';

/**
 Files of an earlier build planted in the output folder, enough that two builds removing them at once meet on some.
 */
const STALE_FILES_PLANTED = 300;

/**
 Exit code of a build that succeeded.
 */
const SUCCEEDED = 0;

/**
 Staging folders that are still beside an output folder.

 @param output - output folder

 @returns their names
 */
async function stagingLeftBeside(output: string,): Promise<readonly string[]> {
  return (await readdir(dirname(output,),)).filter(function isStaging(name,) {
    return name.includes('.building',);
  },);
}

/**
 Run one case in a fixture package that has been built once.

 @param flavor - flavor

 @param check - the case, given the package and its output folder
 */
async function inABuiltPackage({
  flavor,
  check,
}: {
  readonly flavor: Flavor;
  readonly check: (built: {
    readonly root: string;
    readonly output: string;
  },) => Promise<void>;
},): Promise<void> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'two-builds-at-once-',),);
  /**
   The package.
   */
  const root = join(directory.path, 'package',);
  await writeSources({ root, flavor, build: 'the build', },);
  await buildOnce(root,);
  await check({ root, output: join(root, flavor.outputFolder,), },);
}

await describe({
  name: 'two builds of one package in one checkout',
  children: FLAVORS.flatMap(function casesOf(flavor,) {
    return [
      it({
        name: `let a second ${flavor.name} build run while the first has its files staged, and both succeed`,
        fn: async function bothSucceed(): Promise<void> {
          await inABuiltPackage({
            flavor,
            check: async function runTheSecondWhileTheFirstWaits({ root, output, },) {
              /**
               What one build of these sources leaves.
               */
              const built = await filesOf(output,);
              /**
               The first build, waiting with its files staged.
               */
              const first = startHeldBuild({ root, hook: 'writeBundle', },);
              await first.reached;
              await buildOnce(root,);
              first.release();
              expect(await first.ended,).toBe(SUCCEEDED,);
              expect(await filesOf(output,),).toStrictEqual(built,);
              expect(await stagingLeftBeside(output,),).toStrictEqual([],);
            },
          },);
        },
      },),
      it({
        name: `let two ${flavor.name} builds remove the same files of an earlier build at once`,
        fn: async function bothRemoveTheSameStaleFiles(): Promise<void> {
          await inABuiltPackage({
            flavor,
            check: async function releaseBothTogether({ root, output, },) {
              /**
               What one build of these sources leaves.
               */
              const built = await filesOf(output,);
              await Promise.all(Array.from({ length: STALE_FILES_PLANTED, }, async function plant(_unused, index,) {
                // Each file in the output folder itself and one in a folder of its own, so the two builds also
                // meet on a folder one of them has just removed.
                await writeFile(join(output, `earlier-${String(index,)}.txt`,), '',);
                await mkdir(join(output, 'earlier', String(index,),), { recursive: true, },);
                await writeFile(join(output, 'earlier', String(index,), 'chunk.txt',), '',);
              },),);
              /**
               Both builds, waiting with their files staged.
               */
              const both = [
                startHeldBuild({ root, hook: 'writeBundle', },),
                startHeldBuild({ root, hook: 'writeBundle', },),
              ];
              await Promise.all(both.map(async function awaitReached(build,) {
                await build.reached;
              },),);
              for (const build of both) build.release();
              expect(
                await Promise.all(both.map(async function awaitEnded(build,) {
                  return await build.ended;
                },),),
              ).toStrictEqual([SUCCEEDED, SUCCEEDED,],);
              expect(await filesOf(output,),).toStrictEqual(built,);
              expect(await stagingLeftBeside(output,),).toStrictEqual([],);
            },
          },);
        },
      },),
      it({
        name: `clear what a killed ${flavor.name} build left staged when the next one runs`,
        fn: async function clearsWhatAKilledBuildLeft(): Promise<void> {
          await inABuiltPackage({
            flavor,
            check: async function killThenBuild({ root, output, },) {
              /**
               A build stopped for good with its files staged.
               */
              const killed = startHeldBuild({ root, hook: 'writeBundle', },);
              await killed.reached;
              killed.kill();
              expect(await killed.ended,).toBe(null,);
              // The kill did leave something, so the check after the next build can tell it was taken away.
              expect((await stagingLeftBeside(output,)).length,).toBeGreaterThan(0,);
              await buildOnce(root,);
              expect(await stagingLeftBeside(output,),).toStrictEqual([],);
            },
          },);
        },
      },),
    ];
  },),
},);
