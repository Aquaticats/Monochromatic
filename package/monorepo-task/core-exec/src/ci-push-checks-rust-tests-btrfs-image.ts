#!/usr/bin/env node

/**
 Mounts a Btrfs image for a leg of the Rust tests check whose crates include `package/git-policy/cli`, and gives the
 folder to the later steps of the job as `CLI_GIT_BTRFS_TEST_ROOT`.

 The image is a 16 GiB sparse file under the runner's temporary folder, formatted and mounted with the options a rented
 machine's preparation uses (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs:279`, `:283`
 and `:285`), and the mount folder is given to this account so the controls that need Btrfs make their fixtures below
 it. Every other control keeps the ordinary test root.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @example
 ```bash
 PACKAGES='package/git-policy/cli' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-btrfs-image.ts
 ```
 */

import {
  mkdir,
  truncate,
  writeFile,
} from 'node:fs/promises';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

//region Constants

/**
 The crate folder whose controls need a Btrfs fixture root.
 */
const CRATE_FOLDER = 'package/git-policy/cli';

/**
 Bytes in one gibibyte.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Bytes of the sparse image the rented machine's preparation makes: its `RENTED_BTRFS_IMAGE_SIZE` is `16G`
 (`package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs:47`).
 */
const IMAGE_BYTES = 16 * BYTES_PER_GIBIBYTE;

/**
 The mount options the rented machine's preparation gives the image
 (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs:285`).
 */
const MOUNT_OPTIONS = 'loop,user_subvol_rm_allowed';

/**
 Name of the mount folder under the runner's temporary folder, and of the image file beside it.
 */
const FIXTURE_NAME = 'git-policy-btrfs-fixture';

//endregion Constants

//region The step

/**
 Mounts the image for a leg whose crates include the Git wrapper and writes `CLI_GIT_BTRFS_TEST_ROOT` to the runner's
 environment for the later steps of the job. A leg without that crate mounts nothing. A program that fails ends the step
 with its own status and message, so the job is red with the reason the image could not be made.

 @example
 ```ts
 await handOverBtrfsFolder();
 ```
 */
async function handOverBtrfsFolder(): Promise<void> {
  /**
   The crate folders this leg tests.
   */
  const folders = rustTestsShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard: parsePackageShard({ text: process.env
      .SHARD
      ?? '', },),
  },);
  if (!folders.includes(CRATE_FOLDER,)) return;
  /**
   The mount folder, under the runner's temporary folder.
   */
  const root = join(
    requiredEnvironment('RUNNER_TEMP',),
    FIXTURE_NAME,
  );
  /**
   The sparse image file mounted at that folder.
   */
  const image = `${root}.image`;
  await mkdir(
    root,
    { recursive: true, },
  );
  await writeFile(
    image,
    '',
  );
  await truncate(
    image,
    IMAGE_BYTES,
  );
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'mkfs.btrfs',
      '--quiet',
      image,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'mount',
      `--options=${MOUNT_OPTIONS}`,
      image,
      root,
    ],
    cwd: process.cwd(),
  },);
  /**
   This account, which owns the fixture folders the controls make below the folder.
   */
  const account = userInfo();
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'chown',
      `${String(account.uid,)}:${String(account.gid,)}`,
      root,
    ],
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `CLI_GIT_BTRFS_TEST_ROOT=${root}\n`,
  },);
  say(`The controls that need Btrfs run in ${root}`,);
}

await runStep(handOverBtrfsFolder,);

//endregion The step
