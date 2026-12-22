/**
 What a machine's preparation needs when its running kernel has no distribution headers or modules for it.

 The btrfs preparation and the real-ZFS guest recipe both prepare a kernel source tree from kernel.org's tarball of
 the running release, check that tarball against the release's digest in kernel.org's `sha256sums.asc`, read the
 running configuration from `/proc/config.gz` or `/boot/config-<release>`, refuse a kernel that cannot load unsigned
 modules or carries `CONFIG_MODVERSIONS`, and run `make olddefconfig` and `make modules_prepare`. This module is that
 one set of shell lines, so a change to the download, the digest check, the configuration probe or the preparation
 reaches both callers and neither copies the other.
 */

/**
 The site kernel.org publishes Linux release tarballs and each series' `sha256sums.asc` under.

 The series is read from the running kernel's release, so no kernel version is written here as a fixed number.
 */
export const KERNEL_SOURCE_SITE: string = 'https://cdn.kernel.org/pub/linux/kernel';

/**
 Every option one running-release kernel source preparation takes.

 All paths are literal shell words: the caller passes a fixed path, or a path holding the shell variable
 {@link releaseVariable} where the running release belongs in it. The function writes them into the script as given,
 so a caller that passes a path holding a shell variable must quote it wherever shell syntax needs that.

 @example
 ```ts
 runningReleaseKernelSourceLines({
   label: 'zfs prepare',
   hintReference: '$ZFS_PREPARE_HINT',
   sourceDirectory: '/usr/src/linux-zfs-headers',
   tarballPath: '/root/linux-zfs.tar.xz',
   sumsPath: '/root/kernel-sha256sums.asc',
   configEdits: ['scripts/config --enable DEBUG_INFO_DWARF4'],
   subject: 'OpenZFS kernel headers',
   defineRelease: false,
 });
 ```
 */
export type RunningReleaseKernelSourceOptions = {
  /**
   The prefix every message this script prints starts with, such as `RENTED-MACHINE` or `zfs prepare`.
   */
  readonly label: string;
  /**
   The shell expression naming the sentence appended to every refusal, such as `$BTRFS_TESTS_HINT`.
   The caller defines that shell variable beside the lines this function returns.
   */
  readonly hintReference: string;
  /**
   Where the extracted and prepared source tree stands.
   */
  readonly sourceDirectory: string;
  /**
   Where the release tarball is downloaded and read from.
   */
  readonly tarballPath: string;
  /**
   Where kernel.org's `sha256sums.asc` for the release's series is downloaded.
   */
  readonly sumsPath: string;
  /**
   The shell lines that adjust the copied configuration before `make olddefconfig`, such as btrfs's two
   `scripts/config` lines or OpenZFS's debug-information choices.
   */
  readonly configEdits: readonly string[];
  /**
   What the source is for, named in the refusals, such as `btrfs modules` or `OpenZFS kernel headers`.
   */
  readonly subject: string;
  /**
   The kernel.org site to download from, or {@link KERNEL_SOURCE_SITE}.
   */
  readonly site?: string;
  /**
   Whether this function emits `KERNEL_RELEASE=$(uname -r)` first, which is the default: a caller that already
   assigned `KERNEL_RELEASE` from the same command and used it before these lines pass false.
   */
  readonly defineRelease?: boolean;
  /**
   Where a machine keeps the running kernel's configuration compressed as `config.gz`, or `/proc`.
   */
  readonly procDirectory?: string;
  /**
   Where a machine keeps a kernel's configuration when `/proc/config.gz` is absent, or `/boot`.
   */
  readonly bootDirectory?: string;
  /**
   Seconds one kernel.org download may take before `curl` gives up.
   */
  readonly downloadTimeoutSeconds?: number;
  /**
   Seconds the `sha256sums.asc` download may take before `curl` gives up.
   */
  readonly sumsTimeoutSeconds?: number;
  /**
   How often `curl` retries a download that failed mid-transfer.
   */
  readonly downloadRetries?: number;
};

/**
 The shell lines that download, check, extract and prepare one running kernel's source tree.

 The returned lines continue with the caller's shell after `make modules_prepare`, in the extracted source directory,
 with an empty `Module.symvers` in place. A missing tarball, a missing or unreadable digest list, a digest with no
 matching line, a mismatching tarball or a configuration this kernel cannot build the subject from stop the script
 nonzero with a sentence naming the release, the source site and the caller's hint.

 @param options - the paths, messages and configuration edits of one caller

 @returns shell lines, each without a trailing newline

 @example
 ```ts
 const lines = runningReleaseKernelSourceLines({
   label: 'RENTED-MACHINE',
   hintReference: '$BTRFS_TESTS_HINT',
   sourceDirectory: '/root/linux-btrfs-tree',
   tarballPath: '/root/linux-btrfs.tar.xz',
   sumsPath: '/root/kernel-sha256sums.asc',
   configEdits: ['scripts/config --module BTRFS_FS'],
   subject: 'btrfs modules',
 });
 ```
 */
export function runningReleaseKernelSourceLines(options: RunningReleaseKernelSourceOptions,): readonly string[] {
  /**
   The options read here, with the defaults for the fields a caller may leave out.
   */
  const {
    label,
    hintReference,
    sourceDirectory,
    tarballPath,
    sumsPath,
    configEdits,
    subject,
    site = KERNEL_SOURCE_SITE,
    defineRelease = true,
    procDirectory = '/proc',
    bootDirectory = '/boot',
    downloadTimeoutSeconds = 900,
    sumsTimeoutSeconds = 120,
    downloadRetries = 2,
  } = options;
  return [
    ...(defineRelease ? ['KERNEL_RELEASE=$(uname -r)',] : []),
    'KERNEL_SERIES=$(uname -r | cut --delimiter=. --fields=1)',
    `if ! curl --fail --location --retry ${String(downloadRetries,)} --max-time ${String(downloadTimeoutSeconds,)} --output ${tarballPath} ${site}/v$KERNEL_SERIES.x/linux-$KERNEL_RELEASE.tar.xz; then`,
    `  echo "${label}: kernel.org has no source tarball linux-$KERNEL_RELEASE.tar.xz for this machine kernel; the ${subject} cannot be built. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `if ! curl --fail --location --retry ${String(downloadRetries,)} --max-time ${String(sumsTimeoutSeconds,)} --output ${sumsPath} ${site}/v$KERNEL_SERIES.x/sha256sums.asc; then`,
    `  echo "${label}: kernel.org has no sha256sums.asc for source series v$KERNEL_SERIES.x, so the ${subject} for kernel $KERNEL_RELEASE cannot be checked. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `KERNEL_SHA256=$(awk -v name="linux-$KERNEL_RELEASE.tar.xz" '$2 == name {print $1}' ${sumsPath})`,
    'if test -z "$KERNEL_SHA256"; then',
    `  echo "${label}: kernel.org sha256sums.asc names no linux-$KERNEL_RELEASE.tar.xz, so the ${subject} for kernel $KERNEL_RELEASE cannot be checked. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    String.raw`printf '%s  %s\n' "$KERNEL_SHA256" ${tarballPath} | sha256sum --check --strict -`,
    `if test -d ${sourceDirectory}; then`,
    `  rm --recursive --force ${sourceDirectory}`,
    'fi',
    `mkdir --parents ${sourceDirectory}`,
    `tar --extract --xz --file ${tarballPath} --directory ${sourceDirectory} --strip-components=1`,
    `if test -r ${procDirectory}/config.gz; then`,
    `  zcat ${procDirectory}/config.gz > ${sourceDirectory}/.config`,
    `elif test -r ${bootDirectory}/config-$KERNEL_RELEASE; then`,
    `  cp ${bootDirectory}/config-$KERNEL_RELEASE ${sourceDirectory}/.config`,
    'else',
    `  echo "${label}: kernel $KERNEL_RELEASE exposes no configuration at ${procDirectory}/config.gz or ${bootDirectory}/config-$KERNEL_RELEASE, so its ${subject} cannot be built from the running configuration. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `cp ${sourceDirectory}/.config ${sourceDirectory}/.config.running`,
    `if ! grep --quiet '^CONFIG_MODULES=y' ${sourceDirectory}/.config.running; then`,
    `  echo "${label}: kernel $KERNEL_RELEASE was built without CONFIG_MODULES, so its ${subject} cannot be loaded. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `if grep --quiet '^CONFIG_MODVERSIONS=y' ${sourceDirectory}/.config.running; then`,
    `  echo "${label}: kernel $KERNEL_RELEASE was built with CONFIG_MODVERSIONS=y, whose symbol versions are not in ${procDirectory}/config.gz or ${bootDirectory}/config-$KERNEL_RELEASE, so its ${subject} cannot be built safely. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `if grep --quiet '^CONFIG_MODULE_SIG_FORCE=y' ${sourceDirectory}/.config.running; then`,
    `  echo "${label}: kernel $KERNEL_RELEASE requires signed modules (CONFIG_MODULE_SIG_FORCE=y), so its unsigned ${subject} cannot be loaded. ${hintReference}" >&2`,
    '  exit 1',
    'fi',
    `cd ${sourceDirectory}`,
    ...configEdits,
    'make olddefconfig',
    ': > Module.symvers',
    'make --jobs="$(nproc)" modules_prepare',
  ];
}
