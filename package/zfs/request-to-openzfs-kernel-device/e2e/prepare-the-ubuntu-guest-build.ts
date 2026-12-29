/**
 The kernel header, OpenZFS and BTF half of preparing the Ubuntu guest for the module.

 The guest's own Ubuntu headers are used where the kernel has them and exposes BTF. Every other kernel, such as
 Beam's 6.18.64 image with no headers package and no `/sys/kernel/btf/vmlinux`, gets a source tree from kernel.org's
 tarball of the running release, checked against the release's `sha256sums.asc`, prepared with the running
 configuration. OpenZFS configure then needs an empty `Module.symvers` and a source path for `lookup_bdev`, which
 kernel 6.18 moved to `block/bdev.c`. The module is built with `KBUILD_MODPOST_WARN=1`, installed, and the kernel
 without BTF gets the empty 33-byte base BTF and a detached `pahole` encoding of the module's DWARF at the two paths
 the wrapper's start-time compatibility gate reads. Each step was measured in the record
 `doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`.
 */

import {
  KERNEL_SOURCE_SITE,
  runningReleaseKernelSourceLines,
} from './linux-kernel-source-modules-for-a-running-release.ts';

/**
 First magic byte of the 32-byte BTF header.
 */
const BTF_HEADER_MAGIC_FIRST = 0x9F;

/**
 Second magic byte of the 32-byte BTF header.
 */
const BTF_HEADER_MAGIC_SECOND = 0xEB;

/**
 Header length byte of the 32-byte BTF header.
 */
const BTF_HEADER_LENGTH = 0x20;

/**
 Radix used for a byte's octal shell escape.
 */
const OCTAL_RADIX = 8;

/**
 Digits every octal shell escape is padded to.
 */
const OCTAL_ESCAPE_DIGITS = 3;

/**
 The 33-byte empty base BTF the synthetic `/sys/kernel/btf/vmlinux` holds: the 32-byte header a current tool writes,
 an empty type section, and one NUL byte as the string section.

 The crate's header reader accepts a 32-byte header with two empty sections and one string byte, and the record's host
 probe answered `compatible base_bytes=33` for this file beside the module's encoded type information.
 */
export const EMPTY_BTF_BYTES: readonly number[] = [
  BTF_HEADER_MAGIC_FIRST,
  BTF_HEADER_MAGIC_SECOND,
  0x01,
  0x00,
  BTF_HEADER_LENGTH,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x01,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
  0x00,
];

/**
 One byte's octal escape as `sh`'s `printf` reads it.

 A shell string cannot hold a NUL byte, and `printf` interprets a three-digit octal escape in its format string, so
 the bytes travel as that format string.

 @param bytes - the byte values to write

 @returns one backslash-led octal escape per byte, in order

 @example
 ```ts
 octalEscapesOf([0x9f, 0x00]); // '\\237\\000'
 ```
 */
function octalEscapesOf(bytes: readonly number[],): string {
  return bytes
    .map(function octal(byte: number,): string {
      /**
       Octal digits of this byte, padded to the width a shell escape needs.
       */
      const octalDigits = byte.toString(OCTAL_RADIX,)
        .padStart(
          OCTAL_ESCAPE_DIGITS,
          '0',
        );
      return `\\${octalDigits}`;
    },)
    .join('',);
}

/**
 Every option the Ubuntu guest's build phase takes.

 All paths are literal shell words, passed as fixed guest paths or temp paths of a stand-in check.
 */
export type UbuntuGuestBuildOptions = {
  /**
   Where OpenZFS userspace and modules are installed inside the guest.
   */
  readonly openZfsPrefix: string;
  /**
   Where the OpenZFS release tarball was extracted inside the guest.
   */
  readonly openZfsSource: string;
  /**
   Where the guest's root holds the header-source and BTF-mode markers.
   */
  readonly rootDirectory: string;
  /**
   Where `/sys` and the kernel's BTF directory are.
   */
  readonly sysDirectory: string;
  /**
   Where `/proc` and `config.gz` are.
   */
  readonly procDirectory: string;
  /**
   Where `/boot` and `config-<release>` are.
   */
  readonly bootDirectory: string;
  /**
   Where the running kernel's module tree and its `build` link are.
   */
  readonly modulesDirectory: string;
  /**
   The fixed directory the running release's kernel source tree is extracted into when the guest has no Ubuntu
   headers, or its BTF is absent.
   */
  readonly sourceDirectory: string;
  /**
   The kernel.org site the release source and its digest list come from, or {@link KERNEL_SOURCE_SITE}.
   */
  readonly kernelSourceSite?: string;
  /**
   How often a kernel.org download retries.
   */
  readonly kernelDownloadRetries: number;
  /**
   Seconds a kernel.org download may take.
   */
  readonly kernelDownloadTimeoutSeconds: number;
  /**
   Where the preparation's build output is appended.
   */
  readonly buildLog: string;
};

/**
 The shell lines that build and install OpenZFS 2.4.4 for the running kernel and load its modules.

 The Ubuntu headers path is taken only where the install phase found an Ubuntu headers package and the kernel
 exposes BTF. The other path builds the kernel source tree in {@link UbuntuGuestBuildOptions.sourceDirectory}, makes
 the modules directory writable with a tmpfs when the image mounted it read-only, links its `build`, creates the
 `fs/block_dev.c` shim and builds OpenZFS with `KBUILD_MODPOST_WARN=1`.

 @param openZfsPrefix - where OpenZFS userspace and modules are installed

 @param openZfsSource - where the OpenZFS release tarball was extracted

 @param rootDirectory - guest root holding the header-source and BTF-mode markers

 @param sysDirectory - where `/sys` and the kernel BTF directory are

 @param procDirectory - where `/proc` and `config.gz` are

 @param bootDirectory - where `/boot` and `config-<release>` are

 @param modulesDirectory - running kernel's module tree and build link

 @param sourceDirectory - fixed folder the kernel source tree extracts into

 @param kernelSourceSite - site the release source and digest list come from

 @param kernelDownloadRetries - how often a kernel.org download retries

 @param kernelDownloadTimeoutSeconds - seconds a kernel.org download may take

 @param buildLog - file the preparation's build output is appended to

 @returns shell lines for one guest script

 @example
 ```ts
 const lines = ubuntuGuestBuildLines({
   openZfsPrefix: '/opt/openzfs-2.4.4',
   openZfsSource: '/root/zfs-2.4.4',
   rootDirectory: '/root',
   sysDirectory: '/sys',
   procDirectory: '/proc',
   bootDirectory: '/boot',
   modulesDirectory: '/lib/modules',
   sourceDirectory: '/usr/src/linux-zfs-headers',
   kernelSourceSite: 'https://cdn.kernel.org/pub/linux/kernel',
   kernelDownloadRetries: 2,
   kernelDownloadTimeoutSeconds: 300,
   buildLog: '/root/zfs-build.log',
 });
 ```
 */
export function ubuntuGuestBuildLines({
  openZfsPrefix,
  openZfsSource,
  rootDirectory,
  sysDirectory,
  procDirectory,
  bootDirectory,
  modulesDirectory,
  sourceDirectory,
  kernelSourceSite = KERNEL_SOURCE_SITE,
  kernelDownloadRetries,
  kernelDownloadTimeoutSeconds,
  buildLog,
}: UbuntuGuestBuildOptions,): readonly string[] {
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
    'KERNEL_RELEASE=$(uname --kernel-release)',
    `headers_source=$(cat ${headersSourceMarker})`,
    `btf_mode=$(cat ${btfModeMarker})`,
    'ZFS_PREPARE_HINT="the ZFS guest recipe cannot prepare its module for this kernel; use a guest whose kernel has headers and BTF, or check the kernel.org source and digest reported above"',
    'if test "$headers_source" = ubuntu && test "$btf_mode" = real; then',
    '  echo "zfs prepare: building OpenZFS against the Ubuntu kernel headers for $KERNEL_RELEASE"',
    `  mkdir --parents ${modulesDirectory}/$KERNEL_RELEASE/build`,
    `  if test ! -f ${modulesDirectory}/$KERNEL_RELEASE/build/vmlinux; then cp ${sysDirectory}/kernel/btf/vmlinux ${modulesDirectory}/$KERNEL_RELEASE/build/vmlinux; fi`,
    `  cd ${openZfsSource}`,
    `  ./configure --prefix=${openZfsPrefix} --with-linux=${modulesDirectory}/$KERNEL_RELEASE/build > ${buildLog} 2>&1`,
    `  make --jobs=4 >> ${buildLog} 2>&1`,
    `  make --jobs=4 install >> ${buildLog} 2>&1`,
    'else',
    '  echo "zfs prepare: building kernel headers and OpenZFS from kernel.org source for $KERNEL_RELEASE"',
    ...runningReleaseKernelSourceLines({
      label: 'zfs prepare',
      hintReference: '$ZFS_PREPARE_HINT',
      sourceDirectory,
      tarballPath: `${rootDirectory}/linux-zfs.tar.xz`,
      sumsPath: `${rootDirectory}/kernel-sha256sums.asc`,
      configEdits: [
        'if test "$btf_mode" = synthetic; then',
        '  scripts/config --disable DEBUG_INFO_NONE',
        '  scripts/config --disable DEBUG_INFO_DWARF_TOOLCHAIN_DEFAULT',
        '  scripts/config --disable DEBUG_INFO_DWARF5',
        '  scripts/config --enable DEBUG_INFO_DWARF4',
        '  scripts/config --disable DEBUG_INFO_REDUCED',
        '  scripts/config --disable DEBUG_INFO_BTF',
        '  scripts/config --disable DEBUG_INFO_BTF_MODULES',
        'fi',
      ],
      subject: 'OpenZFS kernel headers',
      site: kernelSourceSite,
      defineRelease: false,
      procDirectory,
      bootDirectory,
      downloadRetries: kernelDownloadRetries,
      downloadTimeoutSeconds: kernelDownloadTimeoutSeconds,
    },),
    'if test "$btf_mode" = real; then',
    `  if test ! -f vmlinux; then cp ${sysDirectory}/kernel/btf/vmlinux vmlinux; fi`,
    'fi',
    // OpenZFS 2.4.4's configure looks for `lookup_bdev` in `fs/block_dev.c`, which kernel 6.18.64 moved to
    // `block/bdev.c`; the symlink stands in for that moved source path and the empty `Module.symvers` the shared
    // preparation leaves lets configure finish.
    'ln --force --symbolic ../block/bdev.c fs/block_dev.c',
    `if test ! -w ${modulesDirectory}/$KERNEL_RELEASE; then`,
    `  if test -d ${rootDirectory}/zfs-modules-metadata; then rm --recursive --force ${rootDirectory}/zfs-modules-metadata; fi`,
    `  cp --archive ${modulesDirectory}/$KERNEL_RELEASE ${rootDirectory}/zfs-modules-metadata`,
    `  mount --types tmpfs tmpfs ${modulesDirectory}/$KERNEL_RELEASE`,
    `  cp --archive ${rootDirectory}/zfs-modules-metadata/. ${modulesDirectory}/$KERNEL_RELEASE/`,
    // `cp --archive` restores the directory's own read-only mode with its contents, so the mount is made writable again
    // for `ln`, `make install` and `depmod`.
    `  chmod u+w ${modulesDirectory}/$KERNEL_RELEASE`,
    'fi',
    `ln --force --symbolic ${sourceDirectory} ${modulesDirectory}/$KERNEL_RELEASE/build`,
    `cd ${openZfsSource}`,
    `./configure --prefix=${openZfsPrefix} --with-linux=${modulesDirectory}/$KERNEL_RELEASE/build > ${buildLog} 2>&1`,
    `make --jobs=4 KBUILD_MODPOST_WARN=1 >> ${buildLog} 2>&1`,
    `make --jobs=4 install >> ${buildLog} 2>&1`,
    'fi',
    'depmod --all',
    'systemctl stop zfs-zed.service zfs-mount.service zfs-load-module.service 2>/dev/null || true',
  ];
}

/**
 Every option the BTF lines of a kernel without BTF need.

 The lines read the `btf_mode` and `KERNEL_RELEASE` shell variables {@link ubuntuGuestBuildLines} leaves set, so the
 caller runs them in the same guest script after that function's lines and after the modules are installed.
 */
export type UbuntuGuestBtfOptions = {
  /**
   Where the empty base and the detached module BTF are written between steps.
   */
  readonly rootDirectory: string;
  /**
   Where `/sys/kernel/btf` exposes the two files to the wrapper's gate.
   */
  readonly sysDirectory: string;
  /**
   Where the installed `extra/zfs.ko` stands.
   */
  readonly modulesDirectory: string;
  /**
   Where the tool's own output is appended.
   */
  readonly buildLog: string;
};

/**
 The shell lines that put the two BTF files at `/sys/kernel/btf` on a kernel that exposes none itself.

 The module was built with DWARF because the kernel source configuration selected DWARF and left
 `CONFIG_DEBUG_INFO_BTF` unset. `pahole --btf_encode_detached` turns the installed module's DWARF into BTF with the
 empty base as its base, and a tmpfs over `/sys/kernel` makes the read-only sysfs directory writable so the crate's
 gate reads the two files the record measured compatible.

 @param rootDirectory - where the empty base and detached module BTF are written

 @param sysDirectory - where `/sys/kernel/btf` exposes the two files

 @param modulesDirectory - where the installed `extra/zfs.ko` stands

 @param buildLog - file the tool's own output is appended to

 @returns shell lines for the guest script after the modules are installed

 @example
 ```ts
 const lines = ubuntuGuestBtfLines({
   rootDirectory: '/root',
   sysDirectory: '/sys',
   modulesDirectory: '/lib/modules',
   buildLog: '/root/zfs-build.log',
 });
 ```
 */
export function ubuntuGuestBtfLines({
  rootDirectory,
  sysDirectory,
  modulesDirectory,
  buildLog,
}: UbuntuGuestBtfOptions,): readonly string[] {
  return [
    'if test "$btf_mode" = synthetic; then',
    `  printf '${octalEscapesOf(EMPTY_BTF_BYTES,)}' > ${rootDirectory}/zfs-empty.btf`,
    `  pahole --btf_base ${rootDirectory}/zfs-empty.btf --btf_encode_detached=${rootDirectory}/zfs.btf ${modulesDirectory}/$KERNEL_RELEASE/extra/zfs.ko >> ${buildLog} 2>&1`,
    `  if ! mountpoint --quiet ${sysDirectory}/kernel; then mount --types tmpfs tmpfs ${sysDirectory}/kernel; fi`,
    `  mkdir --parents ${sysDirectory}/kernel/btf`,
    `  cp ${rootDirectory}/zfs-empty.btf ${sysDirectory}/kernel/btf/vmlinux`,
    `  cp ${rootDirectory}/zfs.btf ${sysDirectory}/kernel/btf/zfs`,
    `  echo "zfs prepare: this kernel exposes no BTF, so ${sysDirectory}/kernel/btf/vmlinux holds the empty base and ${sysDirectory}/kernel/btf/zfs holds the module type information"`,
    'fi',
  ];
}
