/**
 Exercises `ci-push-checks-rust-tests-btrfs-image.ts` through subprocesses, as the Rust tests job starts it, with
 stand-in `sudo` and `mountpoint` programs. The image is a real sparse file in the disposable runner's temporary
 folder; only the formatting and mounting that need root are stand-ins.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  stat,
} from 'node:fs/promises';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures

/**
 The step program under test.
 */
const PROGRAM = 'ci-push-checks-rust-tests-btrfs-image.ts';

/**
 The crate folder whose tests need the Btrfs folder.
 */
const CRATE = 'package/git-policy/cli';

/**
 Another crate folder, whose tests use the ordinary test root.
 */
const OTHER_CRATE = 'package/or-throw/core-rust';

/**
 Bytes in one gibibyte.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Bytes the image's sparse file holds, the 16 GiB the rented machine's preparation gives its own image
 (`package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs:47`).
 */
const IMAGE_BYTES = 16 * BYTES_PER_GIBIBYTE;

/**
 Name of the mount folder and of the image file beside it, under the runner's temporary folder.
 */
const FIXTURE_NAME = 'git-policy-btrfs-fixture';

/**
 The stand-in `mountpoint` that says the folder is not mounted yet, the answer of a fresh runner's folder.
 */
const NOT_MOUNTED = 'process.exit(1);';

/**
 The refusal a stand-in `sudo` prints for a formatting that fails.
 */
const FORMAT_REFUSAL = 'no such device';

/**
 Runs the program with one leg's `PACKAGES` and `SHARD`.

 @param fixture - Disposable runner

 @param packages - The leg's crate folders, space-separated

 @param shard - The leg's `SHARD`

 @returns What the program left

 @example
 ```ts
 await runFixture({ fixture, packages: CRATE, shard: '1/1' });
 ```
 */
async function runFixture({
  fixture,
  packages,
  shard,
}: {
  readonly fixture: StepFixture;
  readonly packages: string;
  readonly shard: string;
}): Promise<StepRun> {
  return await runStepProgram({
    fixture,
    program: PROGRAM,
    env: {
      PACKAGES: packages,
      SHARD: shard,
    },
  },);
}

//endregion Fixtures

await describe({
  name: 'ci-push-checks-rust-tests-btrfs-image',
  children: [
    it({
      name: 'makes a sparse 16 GiB image, mounts it and hands the folder to the other steps',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'mountpoint',
          body: NOT_MOUNTED,
        },);
        await writeRecorder({ fixture, name: 'sudo', },);
        const run = await runFixture({
          fixture,
          packages: CRATE,
          shard: '1/1',
        },);
        const root = join(
          fixture.runnerTemp,
          FIXTURE_NAME,
        );
        const image = `${root}.image`;
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(run.stdout,).toContain(root,);
        expect(run.githubEnv,).toBe(`CLI_GIT_BTRFS_TEST_ROOT=${root}\n`,);
        const imageFacts = await stat(image,);
        expect(imageFacts.size,).toBe(IMAGE_BYTES,);
        expect(imageFacts.blocks * 512,).toBeLessThan(BYTES_PER_GIBIBYTE,);
        expect(await callsOf({ fixture, name: 'mountpoint', },),).toStrictEqual([[`--quiet`, root,],],);
        expect(await callsOf({ fixture, name: 'sudo', },),).toStrictEqual([
          ['mkfs.btrfs', '--quiet', image,],
          ['mount', '--options=loop,user_subvol_rm_allowed', image, root,],
          ['chown', `${String(userInfo().uid,)}:${String(userInfo().gid,)}`, root,],
          ['chmod', '1777', root,],
        ],);
      },
    },),
    it({
      name: 'formats nothing over a folder that is already a mountpoint',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({ fixture, name: 'mountpoint', },);
        await writeRecorder({ fixture, name: 'sudo', },);
        const run = await runFixture({
          fixture,
          packages: CRATE,
          shard: '1/1',
        },);
        const root = join(
          fixture.runnerTemp,
          FIXTURE_NAME,
        );
        expect(run.status,).toBe(0,);
        expect(run.githubEnv,).toBe(`CLI_GIT_BTRFS_TEST_ROOT=${root}\n`,);
        expect(await callsOf({ fixture, name: 'mountpoint', },),).toStrictEqual([[`--quiet`, root,],],);
        expect(await callsOf({ fixture, name: 'sudo', },),).toStrictEqual([
          ['chown', `${String(userInfo().uid,)}:${String(userInfo().gid,)}`, root,],
          ['chmod', '1777', root,],
        ],);
      },
    },),
    it({
      name: 'ends red with the reason when the image cannot be formatted',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'mountpoint',
          body: NOT_MOUNTED,
        },);
        await writeRecorder({
          fixture,
          name: 'sudo',
          body: `process.stderr.write(${JSON.stringify(`${FORMAT_REFUSAL}\n`,)}); process.exit(1);`,
        },);
        const run = await runFixture({
          fixture,
          packages: CRATE,
          shard: '1/1',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`mkfs.btrfs ended with exit status 1: ${FORMAT_REFUSAL}`,);
        expect(run.githubEnv,).toBe('',);
      },
    },),
    it({
      name: 'makes nothing for a leg whose crates do not include the Git wrapper',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'mountpoint',
          body: NOT_MOUNTED,
        },);
        await writeRecorder({ fixture, name: 'sudo', },);
        const run = await runFixture({
          fixture,
          packages: OTHER_CRATE,
          shard: '1/1',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('',);
        expect(run.githubEnv,).toBe('',);
        expect(await callsOf({ fixture, name: 'mountpoint', },),).toStrictEqual([],);
        expect(await callsOf({ fixture, name: 'sudo', },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'makes nothing in a shard that does not hold the Git wrapper\'s crate',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'mountpoint',
          body: NOT_MOUNTED,
        },);
        await writeRecorder({ fixture, name: 'sudo', },);
        const run = await runFixture({
          fixture,
          packages: `${CRATE} ${OTHER_CRATE}`,
          shard: '2/2',
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubEnv,).toBe('',);
        expect(await callsOf({ fixture, name: 'sudo', },),).toStrictEqual([],);
      },
    },),
  ],
},);
