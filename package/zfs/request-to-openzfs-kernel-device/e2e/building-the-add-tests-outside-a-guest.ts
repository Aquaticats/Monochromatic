// Building the wrapper and its add test program outside the guest, in an Ubuntu 24.04 container.
//
// What:  writes the nextest runner and the remapped workspace files into the build folder the run named, asks the
//        container to build the archive, and refuses a build folder without its archive.

import {
  chmod,
  copyFile,
  mkdir,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  ADD_TESTS_CRATE_FOLDER,
} from './the-step-10-arm-paths.ts';
import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  host,
  hostCapture,
} from './host-commands.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  cargoNextestOnPath,
  requireCompleteZfsAddTestsBuild,
  ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
  ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsBuildContainerArguments,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';

//region The add tests build

/**
 The mode the copied nextest runner is made executable with.
 */
const NEXTEST_RUNNER_FILE_MODE = 0o755;

/**
 Build the wrapper and its add test program once outside the guest, in an Ubuntu 24.04 container, and write the
 nextest archive, the nextest runner and the remapped workspace files into `--add-tests-build-dir`.

 @param options - host, container image and build folder chosen by the driver

 @throws Error when no build folder was named, no host toolchain or nextest was found, or the container wrote no archive

 @example
 ```ts
 await buildZfsAddTestsOutsideTheGuest(options,);
 ```
 */
export async function buildZfsAddTestsOutsideTheGuest(options: Options,): Promise<void> {
  if (options.addTestsBuildDir === undefined)
    throw new Error(`step 'zfs-add-build' needs --add-tests-build-dir <directory> to write the wrapper and its add tests into`);
  /**
   The host folder the archive, nextest runner and remapped workspace files are written into.
   */
  const buildDirectory = options.addTestsBuildDir;
  /**
   The repository root mounted read-only into the container at `/source`.
   */
  const repositoryRoot = resolve(options.wrapperCrate,);
  /**
   The wrapper crate folder the container builds in.
   */
  const crateDirectory = join(
    repositoryRoot,
    ADD_TESTS_CRATE_FOLDER,
  );
  /**
   The workspace remap folder nextest reads its manifest and config from on the guest.
   */
  const workspaceDirectory = join(
    buildDirectory,
    ZFS_ADD_TESTS_WORKSPACE_NAME,
  );
  await mkdir(
    join(
      workspaceDirectory,
      '.config',
    ),
    { recursive: true, },
  );
  await copyFile(
    await cargoNextestOnPath(process.env
      .PATH,),
    join(
      buildDirectory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),
  );
  await chmod(
    join(
      buildDirectory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),
    NEXTEST_RUNNER_FILE_MODE,
  );
  await copyFile(
    join(
      crateDirectory,
      'Cargo.toml',
    ),
    join(
      workspaceDirectory,
      'Cargo.toml',
    ),
  );
  await copyFile(
    join(
      crateDirectory,
      '.config',
      'nextest.toml',
    ),
    join(
      workspaceDirectory,
      '.config',
      'nextest.toml',
    ),
  );
  /**
   The host Rust toolchain mounted into the container, so the build compiles with this machine's compiler.
   */
  const rustSysroot = (await hostCapture({
    options,
    command: 'rustc',
    args: [
      '--print',
      'sysroot',
    ],
    log: 'zfs-add-build-sysroot.log',
    timeoutMs: RECORD_TIMEOUT_MS,
  },))
    .trim();
  if (rustSysroot.length === 0)
    throw new Error('rustc --print sysroot answered no toolchain path, so the add tests cannot be built in a container',);
  await host({
    options,
    command: 'podman',
    // The container's memory, CPU, process and disk-weight limits are in the argument list the sibling fixture builds.
    args: zfsAddTestsBuildContainerArguments({
      buildDirectory,
      repositoryRoot,
      rustSysroot,
    },),
    log: 'zfs-add-build.log',
    timeoutMs: ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
  },);
  await requireCompleteZfsAddTestsBuild(buildDirectory,);
  console.log(`zfs add tests: built the wrapper and its native_binary test program in ${ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE} into ${buildDirectory}`,);
}

//endregion The add tests build
