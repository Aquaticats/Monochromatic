// Preparing a throwaway GitHub runner as the add suite's guest: packages, the built OpenZFS module and its cache.

import {
  execFile,
} from 'node:child_process';
import {
  promisify,
} from 'node:util';

import {
  access,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ubuntuGuestZfsDeviceLines,
} from './expose-the-zfs-device-to-the-delegated-account.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  loadTheBuiltModuleStep,
} from './load-the-built-module-step.ts';
import {
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  FIXTURE_ROOT,
  KERNEL_BTF,
  MODULE_BTF,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  OPENZFS_RELEASE,
  OPENZFS_SOURCE,
  OPENZFS_TARBALL_SHA256,
  PREPARE_BUILD_TIMEOUT_MS,
  PREPARE_PACKAGES_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 Specialised promisified execFile typed through Node's own adapter, because the generic promisify form trips strict-void-return.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
/**
 The awaited execFile used for uname and package probes on this runner.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Run the prepared pool recipe on this machine, including the zed profile and the pool of its own.

 @param options - run options

 @example
 ```ts
 await preparePoolOnThisMachine(options);
 ```
 */
export async function preparePoolOnThisMachine(options: Options,): Promise<void> {
  await step10Pool({
    options,
    guest,
  },);
  await guest({
    options,
    script: 'systemctl start zfs-zed || true',
    log: 'this-machine-zed.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

//region Preparing this GitHub runner as the guest

/**
 Install the packages and prepare the same fixtures the guest preparation makes on a throwaway GitHub runner.

 @param options - run options

 @example
 ```ts
 await prepareThisMachineAsGuest(options);
 ```
 */
export async function prepareThisMachineAsGuest(options: Options,): Promise<void> {
  await installThisMachineGuestPackages(options,);
  /**
   Where the workflow restored the module built once, so every share loads the same bytes.
   */
  const cacheDirectory = moduleCacheDirectoryOf();
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = await thisMachineKernelRelease();
  if ((cacheDirectory !== '') && await moduleCacheHolds({
    cacheDirectory,
    release,
  },))
    await useCachedModuleOnThisMachine({
      options,
      cacheDirectory,
      release,
    },);
  else {
    if (cacheDirectory !== '')
      console.log(`zfs add suite: no cached module for kernel ${release}, so this share builds OpenZFS ${OPENZFS_RELEASE}`,);
    await buildThisMachineModule(options,);
  }
}

/**
 Read this machine's kernel release.

 @returns the running kernel's release string

 @throws Error when `uname --kernel-release` failed or printed nothing
 */
async function thisMachineKernelRelease(): Promise<string> {
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = await execFileAsync(
    'uname',
    ['--kernel-release'],
    { encoding: 'utf8', },
  );
  /**
   The release with its trailing newline removed, because module paths are built from the bare string.
   */
  const trimmed = release.stdout
    .trim();
  if (trimmed === '')
    throw new Error('this machine’s kernel release could not be read: `uname --kernel-release` printed nothing',);
  return trimmed;
}

/**
 Where an earlier run's built module and userspace are cached, when the environment names one.

 @returns the cache folder, or undefined
 */
function moduleCacheDirectoryOf(): string {
  /**
   The environment word exactly as the workflow wrote it, trimmed before it is trusted as a path.
   */
  const value = (process.env
    .ZFS_MODULE_CACHE_DIR
    ?? '').trim();
  return value;
}

/**
 Whether a cached path can be read by this process.

 @param path - one cached file or folder

 @returns whether the path can be read

 @example
 ```ts
 await canReadCachedPath('/opt/openzfs-2.4.4');
 ```
 */
async function canReadCachedPath(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    console.log(`zfs add suite: cached module path ${path} is unreadable: ${String(error,)}`);
    return false;
  }
}

/**
 Whether a cache folder holds the built OpenZFS userspace and the two modules for a kernel release.

 @param cacheDirectory - cache folder the workflow restored
 
 @param release - the running kernel's release

 @returns whether the built userspace and both module files are there
 */
async function moduleCacheHolds({
  cacheDirectory,
  release,
}: {
  readonly cacheDirectory: string;
  readonly release: string;
},): Promise<boolean> {
  return await canReadCachedPath(join(
    cacheDirectory,
    'opt',
    'openzfs-2.4.4',
    'sbin',
    'zfs',
  ),)
    && await canReadCachedPath(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'zfs.ko',
    ),)
    && await canReadCachedPath(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'spl.ko',
    ),);
}

/**
 Install the guest packages and the delegated account on this runner.

 @param options - run options
 */
async function installThisMachineGuestPackages(options: Options,): Promise<void> {
  /**
   The booted kernel’s release, because headers and modules are laid out by this string.
   */
  const kernelRelease = await thisMachineKernelRelease();
  /**
   The package and tarball lines, run before the build so its tools and headers are present.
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
      'if ! id ubuntu >/dev/null 2>&1; then',
      '  if getent passwd 1000 >/dev/null 2>&1; then',
      '    useradd --non-unique --uid 1000 --create-home --shell /bin/bash ubuntu',
      '  else',
      '    useradd --uid 1000 --create-home --shell /bin/bash ubuntu',
      '  fi',
      'fi',
      'test "$(id -u ubuntu)" = 1000',
    ].join('\n',),
    log: 'this-machine-prepare.log',
    timeout: PREPARE_PACKAGES_TIMEOUT_MS,
  },);
}

/**
 Build and install OpenZFS 2.4.4 for this kernel and load its two modules.

 @param options - run options
 */
async function buildThisMachineModule(options: Options,): Promise<void> {
  /**
   The build lines, identical for a share that builds and for the job that builds once for the cache.
   */
  const build = [
    "echo \"zfs prepare: building OpenZFS for kernel $(uname --kernel-release)\"",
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
    ...loadTheBuiltModuleStep({ label: 'prepare', },),
    ...ubuntuGuestZfsDeviceLines({},),
    ...ubuntuGuestBtfLines({
      rootDirectory: '/root',
      sysDirectory: '/sys',
      modulesDirectory: '/lib/modules',
      buildLog: '/root/zfs-build.log',
    },),
    `test -f ${MODULE_BTF}`,
    `test -f ${KERNEL_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'tail --lines=20 /root/zfs-build.log',
    'systemctl start zfs-zed || true',
  ].join('\n',);
  await guest({
    options,
    script: build,
    log: 'this-machine-module.log',
    timeout: PREPARE_BUILD_TIMEOUT_MS,
  },);
}

/**
 Copy this machine's built userspace and modules into the workflow's cache folder.

 @param options - run options
 
 @param cacheDirectory - cache folder the workflow will save
 
 @param release - the running kernel's release
 */
async function stageModuleIntoCache({
  options,
  cacheDirectory,
  release,
}: {
  readonly options: Options;
  readonly cacheDirectory: string;
  readonly release: string;
},): Promise<void> {
  /**
   The cache folder as one shell word, so the guest script cannot split it on spaces.
   */
  const quoted = shellQuote(cacheDirectory,);
  await guest({
    options,
    script: [
      'set -eu',
      `KERNEL_RELEASE=${shellQuote(release,)}`,
      `rm --recursive --force ${quoted}`,
      `mkdir --parents ${quoted}/opt ${quoted}/sbin ${quoted}/modules/$KERNEL_RELEASE/extra`,
      `cp --archive /opt/openzfs-2.4.4 ${quoted}/opt/openzfs-2.4.4`,
      `test -f /sbin/mount.zfs`,
      `cp --archive /sbin/mount.zfs ${quoted}/sbin/mount.zfs`,
      `cp --archive /lib/modules/$KERNEL_RELEASE/extra/spl.ko /lib/modules/$KERNEL_RELEASE/extra/zfs.ko ${quoted}/modules/$KERNEL_RELEASE/extra/`,
      `if [ -f /usr/lib/systemd/system/zfs-zed.service ]; then mkdir --parents ${quoted}/usr/lib/systemd/system && cp --archive /usr/lib/systemd/system/zfs-zed.service ${quoted}/usr/lib/systemd/system/zfs-zed.service; fi`,
      `if [ -f /lib/systemd/system/zfs-zed.service ]; then mkdir --parents ${quoted}/lib/systemd/system && cp --archive /lib/systemd/system/zfs-zed.service ${quoted}/lib/systemd/system/zfs-zed.service; fi`,
      `echo "zfs prepare: staged the built OpenZFS userspace and $KERNEL_RELEASE modules in the cache folder"`,
    ].join('\n',),
    log: 'this-machine-module-cache.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Install the cached OpenZFS userspace and modules for this kernel and load them.

 @param options - run options
 
 @param cacheDirectory - cache folder the workflow restored
 
 @param release - the running kernel's release
 */
async function useCachedModuleOnThisMachine({
  options,
  cacheDirectory,
  release,
}: {
  readonly options: Options;
  readonly cacheDirectory: string;
  readonly release: string;
},): Promise<void> {
  /**
   The cache folder as one shell word, so the guest script cannot split it on spaces.
   */
  const quoted = shellQuote(cacheDirectory,);
  /**
   The shell whose steps build the archive from the crate folder, kept as one text so its log reads in order.
   */
  const script = [
    'set -eu',
    `KERNEL_RELEASE=${shellQuote(release,)}`,
    `echo "zfs prepare: using the cached OpenZFS userspace and modules for kernel $KERNEL_RELEASE"`,
    'rm --recursive --force /opt/openzfs-2.4.4',
    `cp --archive ${quoted}/opt/openzfs-2.4.4 /opt/openzfs-2.4.4`,
    'mkdir --parents /sbin',
    `cp --archive ${quoted}/sbin/mount.zfs /sbin/mount.zfs`,
    `if [ -f ${quoted}/usr/lib/systemd/system/zfs-zed.service ]; then mkdir --parents /usr/lib/systemd/system && cp --archive ${quoted}/usr/lib/systemd/system/zfs-zed.service /usr/lib/systemd/system/zfs-zed.service; fi`,
    `if [ -f ${quoted}/lib/systemd/system/zfs-zed.service ]; then mkdir --parents /lib/systemd/system && cp --archive ${quoted}/lib/systemd/system/zfs-zed.service /lib/systemd/system/zfs-zed.service; fi`,
    'mkdir --parents /lib/modules/$KERNEL_RELEASE/extra',
    `cp --archive ${quoted}/modules/$KERNEL_RELEASE/extra/. /lib/modules/$KERNEL_RELEASE/extra/`,
    'depmod --all',
    ...loadTheBuiltModuleStep({ label: 'prepare', },),
    ...ubuntuGuestZfsDeviceLines({},),
    `test -f ${MODULE_BTF}`,
    `test -f ${KERNEL_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'systemctl start zfs-zed || true',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'this-machine-module.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Build the guest OpenZFS module once in the workflow's build job and stage it for the cache.

 @param options - run options

 @example
 ```ts
 await runThisMachineAddSuiteModule(options);
 ```
 */
export async function runThisMachineAddSuiteModule(options: Options,): Promise<void> {
  await installThisMachineGuestPackages(options,);
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = await thisMachineKernelRelease();
  await buildThisMachineModule(options,);
  /**
   Where the workflow restored the module built once, so every share loads the same bytes.
   */
  const cacheDirectory = moduleCacheDirectoryOf();
  if (cacheDirectory !== '')
    await stageModuleIntoCache({
      options,
      cacheDirectory,
      release,
    },);
}

//endregion Preparing this GitHub runner as the guest
