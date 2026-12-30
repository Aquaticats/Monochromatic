// The claims about the prebuilt ZFS add test build module's own command shapes.
//
// What:
//  checks the container arguments, the nextest runner command and the guest install lines the module builds,
//  and checks that a path without `cargo-nextest` is refused by name.

import {
  cargoNextestOnPath,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsBuildContainerArguments,
  zfsAddTestsBuildFiles,
  zfsAddTestsGuestInstallLines,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  diskWeightArguments,
  BUILD_DIRECTORY,
  FAKE_RUST_SYSROOT,
} from './the-zfs-add-tests-build-check-stands.ts';
import { hold, } from './the-claims-a-check-holds.ts';

//region Constants

/**
 How many files the build folder holds: the archive, the nextest runner, the remapped manifest and the nextest config.
 */
const BUILD_FOLDER_FILE_COUNT = 4;

//endregion Constants

//region The claims

/**
 Whether a path without cargo-nextest is refused by name.

 @returns whether the refusal names `cargo-nextest`

 @example
 ```ts
 refusesMissingNextest(); // true
 ```
 */
async function refusesMissingNextest(): Promise<boolean> {
  try {
    await cargoNextestOnPath('',);
    return false;
  }
  catch (caught) {
    return String(caught,)
      .includes('cargo-nextest',);
  }
}

/**
 Hold the claims about the build module's own command shapes.

 @example
 ```ts
 holdTheModuleCommandShapeClaims();
 ```
 */
export async function holdTheModuleCommandShapeClaims(): Promise<void> {
  hold({
    claim: 'the prebuilt build runs in an Ubuntu 24.04 container with the guest\'s glibc floor',
    holds: zfsAddTestsBuildContainerArguments({
      buildDirectory: BUILD_DIRECTORY,
      repositoryRoot: '/repo',
      rustSysroot: FAKE_RUST_SYSROOT,
    },)
      .includes(ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,),
  },);
  /**
   Every argument the container build is given.
   */
  const containerArguments = zfsAddTestsBuildContainerArguments({
    buildDirectory: BUILD_DIRECTORY,
    repositoryRoot: '/repo',
    rustSysroot: FAKE_RUST_SYSROOT,
  },);
  /**
   The shell script the container runs as its last argument.
   */
  const containerScript = containerArguments.at(-1,) ?? '';
  hold({
    claim: 'the container builds the wrapper, its library tests and the native_binary test program with the test-only switches',
    holds: containerScript.includes('cargo nextest archive --release --locked --features test-only-switches --lib --test native_binary --archive-file /add-tests-build/add-tests.tar.zst'),
  },);
  hold({
    claim: 'the container is held to the 6 GiB memory cap and the 4 CPU cap the build needs',
    holds: containerArguments.includes('--memory',)
      && containerArguments.includes('6g',)
      && containerArguments.includes('--cpus',)
      && containerArguments.includes('4',),
  },);
  // Every option the shared helper answers on this machine, because podman's `--blkio-weight` alone leaves the cgroup file
  // `io.weight` at its default. A machine with no disk weight answers none, and this claim then holds by itself.
  hold({
    claim: 'the container takes the shared lowest disk weight in both of its forms',
    holds: diskWeightArguments()
      .every(function isAmongTheArguments(option: string,): boolean {
        return containerArguments.includes(option,);
      },),
  },);
  /**
   The direct nextest command each prebuilt arm runs.
   */
  const prebuiltRunner = zfsAddTestsNextestRunCommand({},);
  /**
   The direct nextest command with a filterset, which the extracted archive run adds.
   */
  const prebuiltRunnerWithFilter = zfsAddTestsNextestRunCommand({ filterset: 'test(zfs_add_guest::)', },);
  hold({
    claim: 'the prebuilt runner extracts the nextest archive and remaps the workspace without any cargo build',
    holds: prebuiltRunnerWithFilter.includes(`nextest run --archive-file ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_ARCHIVE_NAME}`)
      && prebuiltRunnerWithFilter.includes(`--workspace-remap ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`)
      && prebuiltRunnerWithFilter.includes(`--extract-to ${ZFS_ADD_TESTS_GUEST_FOLDER}/extract`)
      && prebuiltRunnerWithFilter.includes('--extract-overwrite')
      && prebuiltRunnerWithFilter.includes('--filterset "test(zfs_add_guest::)"')
      && (!prebuiltRunnerWithFilter.includes('cargo build'))
      && (!prebuiltRunnerWithFilter.includes('--features'))
      && (!prebuiltRunnerWithFilter.includes('--release')),
  },);
  /**
   The shell lines the guest installs the pushed files with.
   */
  const installLines = zfsAddTestsGuestInstallLines({
    pushedFolder: '/mnt/shared',
    digest: 'test-digest',
  },);
  hold({
    claim: 'the guest install copies the pushed files, checks the archive digest and publishes its marker last',
    holds: installLines.join('\n',)
      .includes(`printf '%s  %s\\n' 'test-digest' ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_ARCHIVE_NAME} | sha256sum --check --strict -`)
      && installLines.some(function publishesMarker(line: string,): boolean {
        return line.includes(`> ${ZFS_ADD_TESTS_GUEST_FOLDER}/archive.sha256`);
      },),
  },);
  hold({
    claim: 'the build folder lists the archive, the nextest runner and the remapped Cargo manifest and config',
    holds: zfsAddTestsBuildFiles({ buildDirectory: BUILD_DIRECTORY, },)
      .length
      === BUILD_FOLDER_FILE_COUNT,
  },);
  hold({
    claim: 'a path without cargo-nextest is refused by name',
    holds: await refusesMissingNextest(),
  },);
}

//endregion The claims
