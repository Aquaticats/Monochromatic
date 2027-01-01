// The guest shell lines that try one stored OpenZFS module and fall back to building in the guest.
//
// What:  extracts the stored module tar pushed to this guest, checks its OpenZFS release marker, kernel module files,
//        built userspace and module version, installs it beside the guest's kernel modules, loads it through the same
//        load step as a module built here, checks `/sys/module/zfs/version` and the kernel BTF, and sets
//        `stored_module_used` to yes only when all of that worked. Otherwise it sets `stored_module_problem` so the
//        caller's build lines run and the guest log says why the stored module was not used.
// Why the same proof: a stored module must be proven exactly as today: it loads, and `/sys/module/zfs/version` answers
//        the pinned OpenZFS release.

import {
  ubuntuGuestZfsDeviceLines,
} from './expose-the-zfs-device-to-the-delegated-account.ts';
import {
  loadTheBuiltModuleStep,
} from './load-the-built-module-step.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  KERNEL_BTF,
  MODULE_BTF,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  OPENZFS_RELEASE,
} from './the-guest-and-openzfs-paths.ts';

//region Constants

/**
 The folder inside the guest the stored module tar extracts into.
 */
const STORED_MODULE_FOLDER = '/root/zfs-add-module';

/**
 The file the guest's install phase writes saying whether the kernel exposes its own BTF.
 */
const BTF_MODE_MARKER = '/root/zfs-kernel-btf-mode';

//endregion Constants

//region The attempt lines

/**
 The shell lines that try one stored module tar in the guest and leave `stored_module_used` saying whether it served.

 The lines leave `KERNEL_RELEASE` set, so the caller's build fallback and its log name the kernel the guest boots.

 @param archivePath - path inside the guest to the pushed stored module tar

 @param openZfsRelease - OpenZFS release the stored module must state

 @returns shell lines leaving `stored_module_used` as `yes` or `no` and `stored_module_problem` explaining a `no`

 @example
 ```ts
 storedModuleAttemptLines({ archivePath: '/guest-shared/zfs-add-module.tar', openZfsRelease: '2.4.4-1' });
 ```
 */
export function storedModuleAttemptLines({
  archivePath,
  openZfsRelease = OPENZFS_RELEASE,
}: {
  readonly archivePath: string;
  readonly openZfsRelease?: string;
},): readonly string[] {
  return [
    'set -eu',
    'KERNEL_RELEASE=$(uname --kernel-release)',
    `btf_mode=$(cat ${BTF_MODE_MARKER})`,
    'stored_module_used=no',
    "stored_module_problem=''",
    `stored_module_folder=${STORED_MODULE_FOLDER}`,
    `rm --recursive --force ${STORED_MODULE_FOLDER}`,
    `if ! tar --extract --file ${shellQuote(archivePath,)} --directory /root; then`,
    `  stored_module_problem="the stored module archive ${archivePath} could not be extracted"`,
    'fi',
    'if test -z "$stored_module_problem" && test "$btf_mode" != real; then',
    "  stored_module_problem=\"this guest's kernel exposes no BTF of its own, so the recipe encodes BTF from a module built in the guest\"",
    'fi',
    'if test -z "$stored_module_problem"; then',
    '  if test ! -f "$stored_module_folder/openzfs-release"; then',
    "    stored_module_problem='the stored module folder holds no openzfs-release marker'",
    `  elif test "$(cat "$stored_module_folder/openzfs-release")" != ${shellQuote(openZfsRelease,)}; then`,
    `    stored_module_problem="the stored module folder was built for OpenZFS $(cat "$stored_module_folder/openzfs-release"), not ${openZfsRelease}"`,
    '  elif test ! -f "$stored_module_folder/modules/$KERNEL_RELEASE/extra/spl.ko" || test ! -f "$stored_module_folder/modules/$KERNEL_RELEASE/extra/zfs.ko"; then',
    '    stored_module_problem="the stored module folder holds no module files for kernel $KERNEL_RELEASE"',
    '  elif test ! -f "$stored_module_folder/opt/openzfs-2.4.4/sbin/zfs"; then',
    "    stored_module_problem='the stored module folder holds no built OpenZFS userspace'",
    '  elif ! stored_module_version=$(modinfo --field version "$stored_module_folder/modules/$KERNEL_RELEASE/extra/zfs.ko" 2>&1); then',
    '    stored_module_problem="modinfo could not read the stored module: $stored_module_version"',
    `  elif test "$stored_module_version" != ${shellQuote(openZfsRelease,)}; then`,
    `    stored_module_problem="the stored module states OpenZFS $stored_module_version, not ${openZfsRelease}"`,
    '  fi',
    'fi',
    'if test -z "$stored_module_problem"; then',
    '  if (',
    '    set -eu',
    `    rm --recursive --force ${OPENZFS_PREFIX}`,
    `    cp --archive "$stored_module_folder${OPENZFS_PREFIX}" ${OPENZFS_PREFIX}`,
    '    mkdir --parents /sbin',
    '    cp --archive "$stored_module_folder/sbin/mount.zfs" /sbin/mount.zfs',
    '    if [ -f "$stored_module_folder/usr/lib/systemd/system/zfs-zed.service" ]; then',
    '      mkdir --parents /usr/lib/systemd/system',
    '      cp --archive "$stored_module_folder/usr/lib/systemd/system/zfs-zed.service" /usr/lib/systemd/system/zfs-zed.service',
    '    fi',
    '    if [ -f "$stored_module_folder/lib/systemd/system/zfs-zed.service" ]; then',
    '      mkdir --parents /lib/systemd/system',
    '      cp --archive "$stored_module_folder/lib/systemd/system/zfs-zed.service" /lib/systemd/system/zfs-zed.service',
    '    fi',
    '    mkdir --parents /lib/modules/$KERNEL_RELEASE/extra',
    '    cp --archive "$stored_module_folder/modules/$KERNEL_RELEASE/extra/." /lib/modules/$KERNEL_RELEASE/extra/',
    '    depmod --all',
    ...loadTheBuiltModuleStep({ label: 'prepare', },),
    ...ubuntuGuestZfsDeviceLines({},),
    `    test -f ${MODULE_BTF}`,
    `    test -f ${KERNEL_BTF}`,
    `    LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `    test "$(cat /sys/module/zfs/version)" = ${shellQuote(openZfsRelease,)}`,
    '  ); then',
    '    stored_module_used=yes',
    `    echo "zfs prepare: used the stored OpenZFS ${openZfsRelease} module for kernel $KERNEL_RELEASE from ${archivePath}; it loaded and /sys/module/zfs/version answers $(cat /sys/module/zfs/version)"`,
    '  else',
    "    stored_module_problem='installing or loading the stored module failed'",
    '  fi',
    'fi',
  ];
}

//endregion The attempt lines
