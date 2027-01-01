// Preparing the guest for the arm a run asked for.
//
// What:  asserts or builds the template guest's own module and tools, installs the Ubuntu guest's packages, kernel
//        headers and OpenZFS 2.4.4, installs the Rust toolchain the arm needs, and reads the kernel release the run
//        prepares against.

import {
  ACCOUNT,
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  EXPECTED_KERNEL_RELEASE,
  FIXTURE_ROOT,
  KERNEL_BTF,
  MODULE_BTF,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  OPENZFS_RELEASE,
  OPENZFS_SOURCE,
  OPENZFS_TARBALL_SHA256,
  PREPARE_BUILD_TIMEOUT_MS,
  PREPARE_FOR_PREBUILT_TESTS,
  PREPARE_PACKAGES_TIMEOUT_MS,
  PREPARE_TOOLCHAIN_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  type GuestCaptureRunner,
  type GuestRunner,
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  guestRustInstallScript,
  templateRustChecks
} from './fixture.rust-tools-for-guest-builds.ts';
import { ubuntuGuestZfsDeviceLines, } from './expose-the-zfs-device-to-the-delegated-account.ts';
import { DEV_TOOLS_ROOT, } from './dev-tools-marker-for-the-guest.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import { loadTheBuiltModuleStep, } from './load-the-built-module-step.ts';
import { loadTheTemplateModuleStep, } from './load-the-template-module-step.ts';
import { host, } from './host-commands.ts';
import {
  ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  moduleCacheDirectoryOf,
} from './preparing-the-module-cache-on-this-machine.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  type StoredModuleArchive,
  type StoredModuleChoice,
  chooseStoredModule,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';
import {
  storedModuleAttemptLines,
} from './using-a-stored-openzfs-module-in-a-guest.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Preparing the guest

/**
 Where the image of `mvm` keeps git-lfs, which no usual search path names
 (`DEV_TOOLS_GIT_LFS_PREFIX` in `package/mvm/cli/src/dev-tools-recipe-paths.ts`).
 */
const GIT_LFS_OF_THE_IMAGE: string = `${DEV_TOOLS_ROOT}/git-lfs/git-lfs`;

/**
 Where a machine of GitHub has git-lfs, and so where the tests of large files find it.
 */
const GIT_LFS_OF_A_GITHUB_MACHINE = '/usr/bin/git-lfs';

/**
 Assert what a custom template must already carry, instead of installing it.

 Step 23's CachyOS template is made by its own build recipe
 (`doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md`)
 and carries OpenZFS 2.4.4 userspace and module,
 the unpacked OpenZFS release tree the request numbers come from,
 the Rust toolchain,
 `cargo-nextest`,
 `pahole`,
 `strace` and Git as packages.
 So the recipe neither installs Debian packages
 nor builds the module;
 it loads that module through the template's own package route,
 says which one the guest now runs,
 and checks each other fact the arms below rely on
 and prints what it found,
 so a template that lost one is refused here
 rather than measured.

 The load is the step in `load-the-template-module-step.ts`,
 which keeps `modprobe`'s own words
 and refuses in words when the module the template was built with
 is not the one running
 (issue 6644).

 @param options - the run's options, naming the expected kernel release

 @param guest - the guest runner the checks script is sent through

 @throws Error when the guest boots another release or lacks one of those parts

 @example
 ```ts
 await prepareFromTemplate({ options, guest, });
 ```
 */
async function prepareFromTemplate({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The checks script the template guest runs.
   */
  const checks = [
    'set -eu',
    'echo "== the release this guest boots"',
    'uname --kernel-release',
    `test "$(uname --kernel-release)" = ${options.kernelRelease ?? EXPECTED_KERNEL_RELEASE}`,
    'echo "== the module and userspace the design pins"',
    ...loadTheTemplateModuleStep({
      label: 'prepare',
      release: OPENZFS_RELEASE,
    }),
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version`,
    `test -f ${MODULE_BTF}`,
    'test -f /sys/kernel/btf/vmlinux',
    'echo "== the release tree the request numbers come from"',
    `test -d ${OPENZFS_SOURCE}`,
    `ls ${OPENZFS_SOURCE}/include/zfs_fletcher.h`,
    'echo "== the tools the arms start"',
    ...(options.step === PREPARE_FOR_PREBUILT_TESTS ? [] : templateRustChecks),
    'git --version',
    'pahole --version',
    'strace --version | head --lines=1',
    'echo "== the fixture root"',
    `mkdir --parents ${FIXTURE_ROOT}`,
    `chmod 0755 ${FIXTURE_ROOT}`,
  ].join('\n');
  await guest({
    options,
    script: checks,
    log: 'guest-prepare-template.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 The kernel release this run prepares against and checks.

 It is the release the guest answers with, read from the guest and printed before anything is built against it, so every
 run records the kernel it measured. No backend keeps one release: a provider moves its catalogue's image without
 asking, and mvm bakes its own Ubuntu image again whenever a pinned tool moves
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`).

 @param options - the run's options

 @param guestCapture - the guest capture the release is read with

 @returns the release every prepared-guest check and build uses

 @throws Error when the guest answers no release at all

 @example
 ```ts
 const release = await kernelReleaseOf({ options, guestCapture, });
 ```
 */
async function kernelReleaseOf({
  options,
  guestCapture,
}: {
  readonly options: Options;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<string> {
  if (options.kernelRelease !== undefined)
    return options.kernelRelease;
  /**
   What the guest answered to `uname --kernel-release`, trimmed.
   */
  const answered = (await guestCapture({
    options,
    script: 'uname --kernel-release',
    log: 'guest-kernel-release.log',
    timeout: RECORD_TIMEOUT_MS,
  },))
    .trim();
  if (answered.length === 0)
    throw new Error(`guest '${options.name}' answered no kernel release`,);
  console.log(`the guest '${options.name}' boots kernel ${answered}, which this run prepares against`,);
  return answered;
}

/**
 Prepare OpenZFS and the tools the requested suite needs.

 @param options - guest and kernel selection, including the step that uses a prebuilt binary

 @param guest - the guest runner the prepare scripts are sent through

 @param guestCapture - the guest capture the kernel release is read with

 @param storedModuleDirectories - folders to try for a stored OpenZFS module before compiling in the guest, or
   undefined to try only the folder named in `ZFS_MODULE_CACHE_DIR`

 @throws Error when preparing the guest or checking the installed components fails

 @example
 ```ts
 await prepare({ options, guest, guestCapture, });
 ```
 */
export async function prepare({
  options,
  guest,
  guestCapture,
  storedModuleDirectories,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
  readonly storedModuleDirectories?: readonly string[];
},): Promise<void> {
  if (options.image !== undefined) {
    await prepareFromTemplate({
      options,
      guest,
    },);
  }
  else {
    /**
     The release the guest boots, read before any stored module is chosen for it.
     */
    const kernelRelease = await kernelReleaseOf({
      options,
      guestCapture,
    },);
    /**
     The cache folder the caller named, or empty text when it named none.
     */
    const namedCache = moduleCacheDirectoryOf();
    /**
     The folders whose stored modules may serve this guest, in the order they are tried.
     */
    const folders = storedModuleDirectories
      ?? ((namedCache === '') ? [] : [namedCache,]);
    await prepareUbuntu({
      options,
      kernelRelease,
      guest,
      storedModule: await chooseStoredModule({
        folders,
        kernelRelease,
      },),
    },);
  }
  if (options.step === PREPARE_FOR_PREBUILT_TESTS)
    return;
  await guest({
    options,
    script: guestRustInstallScript({
      retries: DOWNLOAD_RETRIES,
      downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
    },),
    log: 'guest-toolchain.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
}

/**
 Install the guest's packages, kernel headers and OpenZFS 2.4.4 in the Ubuntu guest.

 @param options - guest, backend and the step the run named

 @param kernelRelease - the release the guest boots, which the headers must name

 @param guest - the guest runner the install and build scripts are sent through

 @param storedModule - the stored module chosen for this guest, or why none could serve it

 @throws Error when either script fails in the guest

 @example
 ```ts
 await prepareUbuntu({ options, kernelRelease: '6.8.0-147-generic', guest, });
 ```
 */
async function prepareUbuntu({
  options,
  kernelRelease,
  guest,
  storedModule,
}: {
  readonly options: Options;
  readonly kernelRelease: string;
  readonly guest: GuestRunner;
  readonly storedModule?: StoredModuleChoice;
},): Promise<void> {
  /**
   The script lines that install the guest's packages and OpenZFS 2.4.4.
   */
  const install = ubuntuGuestInstallLines({
    packages: UBUNTU_GUEST_PACKAGES,
    openZfsTarballUrl: 'https://github.com/openzfs/zfs/releases/download/zfs-2.4.4/zfs-2.4.4.tar.gz',
    openZfsTarballSha256: OPENZFS_TARBALL_SHA256,
    openZfsTarballPath: '/root/zfs-2.4.4.tar.gz',
    expectedKernelRelease: kernelRelease,
    fixtureRoot: FIXTURE_ROOT,
    prepareLog: '/root/zfs-prepare.log',
    rootDirectory: '/root',
    modulesDirectory: '/lib/modules',
    sysDirectory: '/sys',
    downloadRetries: DOWNLOAD_RETRIES,
    downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
  },);
  await guest({
    options,
    script: [
      ...install,
      `if ! test -e ${GIT_LFS_OF_A_GITHUB_MACHINE}; then`,
      `  if test -x ${GIT_LFS_OF_THE_IMAGE}; then`,
      `    ln --symbolic ${GIT_LFS_OF_THE_IMAGE} ${GIT_LFS_OF_A_GITHUB_MACHINE}`,
      '  else',
      '    apt-get --option Acquire::Retries=2 --yes install git-lfs >> /root/zfs-prepare.log 2>&1',
      '  fi',
      'fi',
      `${GIT_LFS_OF_A_GITHUB_MACHINE} version`,
    ].join('\n',),
    log: 'guest-prepare.log',
    timeout: PREPARE_PACKAGES_TIMEOUT_MS,
  },);
  /**
   The script lines that build and load the OpenZFS module and record its version.
   */
  const buildLines = [
    ...ubuntuGuestBuildLines({
      openZfsPrefix: OPENZFS_PREFIX,
      openZfsSource: OPENZFS_SOURCE,
      rootDirectory: '/root',
      sysDirectory: '/sys',
      procDirectory: '/proc',
      bootDirectory: '/boot',
      modulesDirectory: '/lib/modules',
      sourceDirectory: '/usr/src/linux-zfs-headers',
      kernelDownloadRetries: DOWNLOAD_RETRIES,
      kernelDownloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
      buildLog: '/root/zfs-build.log',
    },),
    ...loadTheBuiltModuleStep({ label: 'prepare', }),
    ...ubuntuGuestZfsDeviceLines({},),
    ...ubuntuGuestBtfLines({
      rootDirectory: '/root',
      sysDirectory: '/sys',
      modulesDirectory: '/lib/modules',
      buildLog: '/root/zfs-build.log',
    },),
    `test -f ${MODULE_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'tail --lines=20 /root/zfs-build.log',
  ];
  /**
   The stored module this guest may try, or undefined when none matched its kernel and OpenZFS release.
   */
  const storedArchive: StoredModuleArchive | undefined = storedModule?.archive;
  /**
   Why the chosen stored module could not be pushed, when the push failed.
   */
  let pushProblem = '';
  /**
   The tar path inside the guest when a stored module was chosen and pushed.
   */
  const storedArchivePath = (storedArchive === undefined)
    ? undefined
    : await (async function pushOrExplain(): Promise<string | undefined> {
      try {
        return await pushStoredModuleToGuest({
          options,
          archive: storedArchive,
        },);
      }
      catch (error: unknown) {
        pushProblem = `pushing the stored module failed: ${String(error,)}`;
        return undefined;
      }
    })();
  /**
   The script lines that build the module in the guest, after the stored attempt when one is tried.
   */
  const build = (storedArchivePath === undefined)
    ? [
      `echo ${shellQuote(`zfs prepare: building OpenZFS ${OPENZFS_RELEASE} in the guest for kernel ${kernelRelease} because ${(pushProblem === '') ? (storedModule?.reason ?? 'no stored module was named') : pushProblem}`,)}`,
      ...buildLines,
    ].join('\n',)
    : [
      ...storedModuleAttemptLines({
        archivePath: storedArchivePath,
        openZfsRelease: OPENZFS_RELEASE,
      },),
      'if test "$stored_module_used" = no; then',
      '  echo "zfs prepare: building OpenZFS 2.4.4 in the guest for kernel $KERNEL_RELEASE because $stored_module_problem"',
      ...buildLines,
      'fi',
    ].join('\n',);
  await guest({
    options,
    script: build,
    log: 'guest-build.log',
    timeout: PREPARE_BUILD_TIMEOUT_MS,
  },);
}

/**
 Push one stored module tar into a guest and answer the path the guest reads it at.

 @param options - guest options naming the backend and guest

 @param archive - stored module archive to push

 @returns the tar path inside the guest, or its host path on a local backend

 @throws Error when `mvm push` failed
 */
async function pushStoredModuleToGuest({
  options,
  archive,
}: {
  readonly options: Options;
  readonly archive: StoredModuleArchive;
},): Promise<string> {
  if (options.backend.local === true)
    return archive.tarPath;
  await host({
    options,
    command: 'mvm',
    args: [
      ...options.backend.mvmArgumentWords,
      'push',
      options.name,
      archive.tarPath,
      options.backend.pushDestinationOf(ZFS_MODULE_ARCHIVE_FILE_NAME,),
    ],
    log: 'guest-stored-module-push.log',
    timeoutMs: ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
  },);
  return `${options.backend.pushedFolder}/${ZFS_MODULE_ARCHIVE_FILE_NAME}`;
}

//endregion Preparing the guest
