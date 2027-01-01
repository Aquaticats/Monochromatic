/**
 The package and tarball half of preparing the Ubuntu guest for the OpenZFS module.

 The guest's own archive may have no `linux-headers-<release>` package for the kernel it boots, as Beam's Ubuntu 24.04.5
 image measured on 2026-12-18 had none for `6.18.64`: the package is optional, the fallback is a kernel source tree
 built in the next phase, and this phase records which of the two the guest has. It also records whether the booted
 kernel exposes BTF, before any synthetic BTF file can hide that answer on a repeat preparation, and checks the
 OpenZFS release tarball against the digest this recipe pins. The record of the run that measured the missing package
 is `doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`.
 */

import {
  DEV_TOOLS_ROOT,
  devToolsLogLine,
  devToolsMarkerLines,
} from './dev-tools-marker-for-the-guest.ts';

/**
 The Debian packages the guest needs: the build tools, `pahole`, `strace`, Git, and the kernel header build's own
 tools.

 `bc`, `kmod` and `xz-utils` were missing from the package list the first Beam run used: `make modules_prepare`
 stopped at `/bin/sh: 1: bc: not found`, `depmod` and `insmod` were absent until `kmod` was installed, and the
 kernel.org tarball is an `xz` archive.
 */
export const UBUNTU_GUEST_PACKAGES: readonly string[] = [
  'acl',
  'apparmor-utils',
  'autoconf',
  'automake',
  'bc',
  'bison',
  'build-essential',
  'curl',
  'dwarves',
  'flex',
  'gawk',
  'git',
  'kmod',
  'libaio-dev',
  'libattr1-dev',
  'libblkid-dev',
  'libelf-dev',
  'libssl-dev',
  'libtirpc-dev',
  'libtool',
  'libudev-dev',
  'libzstd-dev',
  'pkg-config',
  'python3-packaging',
  'strace',
  'uuid-dev',
  'xz-utils',
  'zlib1g-dev',
];

/**
 Every option the Ubuntu guest's package and tarball phase takes.

 All directories and files are literal shell words, passed as fixed guest paths or temp paths of a stand-in check.
 */
export type UbuntuGuestInstallOptions = {
  /**
   The packages every Ubuntu guest preparation installs.
   */
  readonly packages: readonly string[];
  /**
   The address of the OpenZFS release tarball.
   */
  readonly openZfsTarballUrl: string;
  /**
   The sha256 this recipe pins for that tarball.
   */
  readonly openZfsTarballSha256: string;
  /**
   Where the tarball is written inside the guest.
   */
  readonly openZfsTarballPath: string;
  /**
   The kernel release the guest must still answer before anything is built for it, or absent when the script runs on
   the machine whose own release it prepares and takes.
   */
  readonly expectedKernelRelease?: string;
  /**
   The fixture root the later arms use, made by this phase.
   */
  readonly fixtureRoot: string;
  /**
   Where this phase's own messages and `apt-get` output are written.
   */
  readonly prepareLog: string;
  /**
   Where the guest's root holds the markdown files this recipe keeps between the two phases.
   */
  readonly rootDirectory: string;
  /**
   Where the running kernel's modules and their `build` links stand.
   */
  readonly modulesDirectory: string;
  /**
   Where the kernel exposes its BTF files.
   */
  readonly sysDirectory: string;
  /**
   How often the OpenZFS download retries.
   */
  readonly downloadRetries: number;
  /**
   Seconds the OpenZFS download may take.
   */
  readonly downloadTimeoutSeconds: number;
  /**
   Folder the mvm dev-tools image keeps its tools in.
   */
  readonly devToolsRoot?: string;
};

/**
 The shell lines that install the guest's packages, choose the kernel header source and fetch the OpenZFS tarball.

 The headers package is installed only where the guest's archive carries it, and the `headers-source` marker records
 whether the guest now has that build link. The `btf-mode` marker records whether the booted kernel exposes
 `/sys/kernel/btf/vmlinux`, unless a previous run already recorded the synthetic files this recipe mounts over it.

 @param packages - packages every guest preparation installs

 @param openZfsTarballUrl - address of the OpenZFS release tarball

 @param openZfsTarballSha256 - digest this recipe pins for that tarball

 @param openZfsTarballPath - where the tarball is written inside the guest

 @param expectedKernelRelease - release the guest must still answer for

 @param fixtureRoot - fixture root the later arms use

 @param prepareLog - file this phase's messages and apt-get output go to

 @param rootDirectory - guest root holding the markers between phases

 @param modulesDirectory - modules tree and its build links

 @param sysDirectory - kernel BTF tree

 @param downloadRetries - how often the OpenZFS download retries

 @param downloadTimeoutSeconds - seconds the OpenZFS download may take

 @param devToolsRoot - folder holding the image's shared tools

 @returns shell lines for one guest script

 @example
 ```ts
 const lines = ubuntuGuestInstallLines({
   packages: UBUNTU_GUEST_PACKAGES,
   openZfsTarballUrl: 'https://example.invalid/zfs.tar.gz',
   openZfsTarballSha256: 'a'.repeat(64),
   openZfsTarballPath: '/root/zfs-2.4.4.tar.gz',
   expectedKernelRelease: '6.18.64',
   fixtureRoot: '/home/zfs-step-2-fixture',
   prepareLog: '/root/zfs-prepare.log',
   rootDirectory: '/root',
   modulesDirectory: '/lib/modules',
   sysDirectory: '/sys',
   downloadRetries: 2,
   downloadTimeoutSeconds: 300,
 });
 ```
 */
export function ubuntuGuestInstallLines({
  packages,
  openZfsTarballUrl,
  openZfsTarballSha256,
  openZfsTarballPath,
  expectedKernelRelease,
  fixtureRoot,
  prepareLog,
  rootDirectory,
  modulesDirectory,
  sysDirectory,
  downloadRetries,
  downloadTimeoutSeconds,
  devToolsRoot = DEV_TOOLS_ROOT,
}: UbuntuGuestInstallOptions,): readonly string[] {
  /**
   Packages listed as space-separated words for the shell loop.
   */
  const packageWords = packages.join(' ',);
  /**
   Marker file naming where the guest's kernel headers came from.
   */
  const headersSourceMarker = `${rootDirectory}/zfs-kernel-headers-source`;
  /**
   Marker file naming whether the guest uses real or synthetic BTF.
   */
  const btfModeMarker = `${rootDirectory}/zfs-kernel-btf-mode`;
  return [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    ...devToolsMarkerLines({ root: devToolsRoot, }),
    // The image's own unattended upgrade starts at first boot and holds the dpkg lock for minutes; a guest created
    // minutes ago then fails every install with `Could not get lock /var/lib/dpkg/lock-frontend`.
    // The timers are masked as well as the services stopped: a timer that fires later would put a newer kernel on the
    // disk, which a restart would boot against the kernel this recipe pins and checks only here.
    'systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer 2>/dev/null || true',
    'timeout 600 sh -c \'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done\'',
    `apt-get --option Acquire::Retries=2 update > ${prepareLog} 2>&1`,
    "missing_packages=''",
    `for package in ${packageWords}; do`,
    '  if ! dpkg-query --list "$package" 2>/dev/null | grep --quiet \'^ii\'; then',
    '    missing_packages="$missing_packages $package"',
    '  fi',
    'done',
    'if test "$missing_packages" = \'\'; then',
    '  dev_tools_record_used packages',
    'else',
    '  echo "zfs prepare: installing Ubuntu packages$missing_packages"',
    '  dev_tools_record_installed "packages=$missing_packages"',
    'fi',
    'KERNEL_RELEASE=$(uname --kernel-release)',
    'headers_package="linux-headers-$KERNEL_RELEASE"',
    'headers_installed=no',
    'if dpkg-query --list "$headers_package" 2>/dev/null | grep --quiet \'^ii\'; then',
    '  headers_installed=yes',
    'fi',
    'if test "$headers_installed" = no && apt-cache show "$headers_package" > /dev/null 2>&1; then',
    `  if apt-get --option Acquire::Retries=2 --yes install $missing_packages "$headers_package" >> ${prepareLog} 2>&1; then`,
    '    headers_installed=yes',
    "    missing_packages=''",
    '    echo "zfs prepare: installed the Ubuntu headers package $headers_package"',
    '  else',
    '    echo "zfs prepare: installing $headers_package failed, so this run falls back to kernel.org source for $KERNEL_RELEASE"',
    '  fi',
    'fi',
    'if test "$missing_packages" != \'\'; then',
    `  apt-get --option Acquire::Retries=2 --yes install $missing_packages >> ${prepareLog} 2>&1`,
    'fi',
    `if test -d ${modulesDirectory}/$KERNEL_RELEASE/build; then`,
    `  printf '%s\\n' ubuntu > ${headersSourceMarker}`,
    '  echo "zfs prepare: the guest has Ubuntu kernel headers for $KERNEL_RELEASE"',
    'else',
    `  printf '%s\\n' kernel.org > ${headersSourceMarker}`,
    '  echo "zfs prepare: the guest has no Ubuntu kernel headers for $KERNEL_RELEASE, so prepare will build them from kernel.org source for that release"',
    'fi',
    `if test -f ${btfModeMarker} && test "$(cat ${btfModeMarker})" = synthetic; then`,
    '  echo "zfs prepare: this guest keeps the synthetic BTF files this recipe mounts over /sys/kernel/btf"',
    `elif test -f ${sysDirectory}/kernel/btf/vmlinux; then`,
    `  printf '%s\\n' real > ${btfModeMarker}`,
    'else',
    `  printf '%s\\n' synthetic > ${btfModeMarker}`,
    'fi',
    ...((expectedKernelRelease === undefined) ? [] : [`test "$(uname --kernel-release)" = ${expectedKernelRelease}`]),
    `curl --fail --location --retry ${String(downloadRetries,)} --max-time ${String(downloadTimeoutSeconds,)} --output ${openZfsTarballPath} ${openZfsTarballUrl} >> ${prepareLog} 2>&1`,
    `printf '%s  %s\\n' ${openZfsTarballSha256} ${openZfsTarballPath} | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${openZfsTarballPath} --directory ${rootDirectory}`,
    `mkdir --parents ${fixtureRoot}`,
    `chmod 0755 ${fixtureRoot}`,
    devToolsLogLine('zfs prepare',),
    `tail --lines=30 ${prepareLog}`,
  ];
}
