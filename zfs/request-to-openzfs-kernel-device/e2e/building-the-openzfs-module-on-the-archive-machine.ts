// Building the one OpenZFS module the rented add suite's guests share, beside the add tests archive build.
//
// What:  the shell lines that start a background subshell on the archive machine which installs the Ubuntu packages,
//        prepares headers and BTF, builds and installs OpenZFS 2.4.4, packs its installed userspace and modules into
//        the stored module tar under the archive machine's own kernel release, and writes the stored module info file;
//        and the lines that wait for that subshell and record whether it worked.
// Why best effort: the archive build still has to produce the tests archive and list, so a failed module build writes
//        an info file saying so and the guests compile their own modules instead of turning the suite red.
// Why beside the tests: the archive machine stands anyway, has more processors than a guest and is not needed after
//        its archive is pulled, so one build there replaces every guest's own compilation.

import {
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  OPENZFS_PREFIX,
  OPENZFS_RELEASE,
  OPENZFS_SOURCE,
  OPENZFS_TARBALL_SHA256,
} from './the-guest-and-openzfs-paths.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  ZFS_MODULE_INFO_FILE_NAME,
  stagingOpenZfsModuleLines,
  writeModuleInfoLines,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';

//region Constants

/**
 Where the archive machine writes the stored module tar.
 */
export const ARCHIVE_MODULE_TAR_PATH: string = `/root/${ZFS_MODULE_ARCHIVE_FILE_NAME}`;

/**
 Where the archive machine writes the stored module info file.
 */
export const ARCHIVE_MODULE_INFO_PATH: string = `/root/${ZFS_MODULE_INFO_FILE_NAME}`;

/**
 The archive machine's own build log for the module build.
 */
const ARCHIVE_MODULE_LOG = '/root/zfs-add-module.log';

/**
 The log the OpenZFS build lines write configure and make output into.
 */
const ARCHIVE_MODULE_BUILD_LOG = '/root/zfs-add-module-build.log';

/**
 The shell variable holding the background module build's process number.
 */
const ARCHIVE_MODULE_JOB_VARIABLE = 'archive_module_job';

//endregion Constants

//region Starting the module build

/**
 The shell lines that start the module build in the background on the archive machine.

 @returns shell lines to place before the tests archive commands

 @example
 ```ts
 archiveMachineModuleStartLines();
 ```
 */
export function archiveMachineModuleStartLines(): readonly string[] {
  return [
    `: > ${ARCHIVE_MODULE_LOG}`,
    '(',
    '  set -eu',
    ...ubuntuGuestInstallLines({
      packages: UBUNTU_GUEST_PACKAGES,
      openZfsTarballUrl: 'https://github.com/openzfs/zfs/releases/download/zfs-2.4.4/zfs-2.4.4.tar.gz',
      openZfsTarballSha256: OPENZFS_TARBALL_SHA256,
      openZfsTarballPath: '/root/zfs-2.4.4.tar.gz',
      fixtureRoot: '/home/zfs-step-2-fixture',
      prepareLog: '/root/zfs-prepare.log',
      rootDirectory: '/root',
      modulesDirectory: '/lib/modules',
      sysDirectory: '/sys',
      downloadRetries: DOWNLOAD_RETRIES,
      downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
    },),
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
      buildLog: ARCHIVE_MODULE_BUILD_LOG,
    },),
    `tail --lines=20 ${ARCHIVE_MODULE_BUILD_LOG} 2>/dev/null || true`,
    ...stagingOpenZfsModuleLines({
      stagingParent: '/root/zfs-module-stage',
      tarPath: ARCHIVE_MODULE_TAR_PATH,
      openZfsRelease: OPENZFS_RELEASE,
    },),
    `echo "zfs add suite: built the OpenZFS ${OPENZFS_RELEASE} module for kernel $(uname --kernel-release) on the archive machine"`,
    `) >> ${ARCHIVE_MODULE_LOG} 2>&1 &`,
    `${ARCHIVE_MODULE_JOB_VARIABLE}=$!`,
  ];
}

//endregion Starting the module build

//region Waiting for the module build

/**
 The shell lines that wait for the archive machine's module build and record its outcome in the stored module info
 file, always leaving the tar and info files present for the pull.

 @returns shell lines to place after the tests archive commands

 @example
 ```ts
 archiveMachineModuleFinishLines();
 ```
 */
export function archiveMachineModuleFinishLines(): readonly string[] {
  return [
    'archive_module_ok=no',
    "archive_module_reason='the OpenZFS module build on the archive machine failed'",
    `if wait "$${ARCHIVE_MODULE_JOB_VARIABLE}"; then`,
    '  archive_module_ok=yes',
    "  archive_module_reason=''",
    'else',
    `  rm --force ${ARCHIVE_MODULE_TAR_PATH}`,
    `  : > ${ARCHIVE_MODULE_TAR_PATH}`,
    'fi',
    "archive_module_btf_mode=$(cat /root/zfs-kernel-btf-mode 2>/dev/null || echo unknown)",
    ...writeModuleInfoLines({
      infoPath: ARCHIVE_MODULE_INFO_PATH,
      okValueShell: '"$archive_module_ok"',
      kernelReleaseShell: '"$(uname --kernel-release)"',
      openZfsRelease: OPENZFS_RELEASE,
      btfModeShell: '"$archive_module_btf_mode"',
      reasonShell: '"$archive_module_reason"',
    },),
    `tail --lines=20 ${ARCHIVE_MODULE_LOG} 2>/dev/null || true`,
  ];
}

//endregion Waiting for the module build
