/**
 Shell commands the Mac runs when it builds the UTM base: the build script that
 checks Canonical's image, builds both helper programs once, converts the disk
 and makes the seed; and the guest command that strips netplan's hardware-address
 match so every copy gets an address of its own.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';

//region Tunables

/**
 Image file name Canonical publishes for Ubuntu 26.04 arm64.
 */
export const UTM_BASE_IMAGE_NAME = 'resolute-server-cloudimg-arm64.img';

/**
 Framework folder inside UTM's app bundle that holds the `qemu-img` framework and
 the dylibs its rpath names. Without this rpath the compiled helper dies in
 `dlopen` with `@rpath/zstd.1.framework` not found, so it is linked in.
 */
export const UTM_QEMU_IMG_HELPER_RPATH = '/Applications/UTM.app/Contents/Frameworks';

/**
 Bytes in one gibibyte, turning the shared default disk size into bytes for
 `truncate`.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Arguments `sed` needs to remove netplan's `match:`, `macaddress:` and
 `set-name:` lines from the cloud image's netplan file, so a copy does not keep
 the base's hardware address.
 */
export const NETPLAN_HARDWARE_ADDRESS_SED_ARGS: readonly string[] = [
  '-e',
  '/match:/d',
  '-e',
  '/macaddress:/d',
  '-e',
  '/set-name:/d',
];

//endregion Tunables

//region Build script

/**
 Builds the shell script that prepares the base's folder on the Mac: checks the
 image against Canonical's checksum, builds the `qemu-img` helper linked to
 UTM's frameworks, builds and signs the EFI variable store tool, converts the
 disk, makes the seed ISO and writes the EFI variable store. It prints the
 image's checksum as its last line.

 @param bundle - bundle path of the base

 @param folder - base folder holding the image, helpers and seed

 @param imageName - image file name Canonical publishes

 @param efiSourceSha256 - checksum of the EFI helper source, so a changed source rebuilds it

 @param qemuImgSourceSha256 - checksum of the qemu-img helper source, so a changed source rebuilds it

 @returns shell script text

 @example
 ```ts
 utmBaseBuildScript({ bundle: '/Volumes/MacData/mvm/base/mvm-base.utm', efiSourceSha256, folder: '/Volumes/MacData/mvm/base', imageName: 'resolute-server-cloudimg-arm64.img', qemuImgSourceSha256 });
 ```
 */
export function utmBaseBuildScript({
  bundle,
  efiSourceSha256,
  folder,
  imageName,
  qemuImgSourceSha256,
}: {
  readonly bundle: string;
  readonly efiSourceSha256: string;
  readonly folder: string;
  readonly imageName: string;
  readonly qemuImgSourceSha256: string;
},): string {
  return `set -e
mkdir -p ${shellQuote(`${bundle}/Data`,)}
cd ${shellQuote(folder,)}
printf '%s\\t%s\\n' "$$" "$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')" > ${shellQuote(`${folder}/maker-process`,)}
if [ ! -f ${imageName} ]; then
  curl -fL -o ${imageName} https://cloud-images.ubuntu.com/resolute/current/${imageName}
  curl -fL -o SHA256SUMS https://cloud-images.ubuntu.com/resolute/current/SHA256SUMS
fi
expected="$(awk -v name=${imageName} '$2 == name || $2 == "*" name { print $1 }' SHA256SUMS)"
actual="$(shasum -a 256 ${imageName} | awk '{ print $1 }')"
if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
  echo "checksum mismatch for ${imageName}" >&2
  exit 1
fi
if [ ! -x qimg ] || [ "$(cat qimg.source.sha256 2>/dev/null)" != "${qemuImgSourceSha256}" ]; then
  clang -o qimg qemu-img-helper.c -Wl,-rpath,${UTM_QEMU_IMG_HELPER_RPATH}
  printf %s ${qemuImgSourceSha256} > qimg.source.sha256
fi
if [ ! -x efi-store ] || [ "$(cat efi-store.source.sha256 2>/dev/null)" != "${efiSourceSha256}" ]; then
  swiftc -o efi-store efi-store.swift
  codesign -s - --entitlements efi-entitlements.plist efi-store
  printf %s ${efiSourceSha256} > efi-store.source.sha256
fi
if [ ! -f ${bundle}/Data/disk.raw ]; then
  ./qimg convert -f qcow2 -O raw -S 4k ${imageName} ${bundle}/Data/disk.raw
fi
disk=${shellQuote(`${bundle}/Data/disk.raw`,)}
wanted_bytes=${String(DEFAULT_LINUX_DISK_GIB * BYTES_PER_GIBIBYTE,)}
current_bytes="$(stat -f %z "$disk")"
if [ "$current_bytes" -lt "$wanted_bytes" ]; then
  truncate -s "$wanted_bytes" "$disk"
fi
if [ ! -f ${bundle}/Data/seed.iso ]; then
  hdiutil makehybrid -iso -joliet -default-volume-name cidata -o ${bundle}/Data/seed.iso seed
fi
if [ ! -f ${bundle}/Data/efi_vars.fd ]; then
  ./efi-store ${bundle}/Data/efi_vars.fd
fi
printf %s "$actual"`;
}

//endregion Build script

//region Guest preparation command

/**
 Guest command that removes netplan's hardware-address match, `macaddress:` and
 set-name lines so a copy gets an address of its own, then applies netplan.

 @returns shell line the base's guest runs once

 @example
 ```ts
 const prepare = basePrepareCommand();
 ```
 */
export function basePrepareCommand(): string {
  return `sudo sed -i ${NETPLAN_HARDWARE_ADDRESS_SED_ARGS.join(' ',)} /etc/netplan/50-cloud-init.yaml && sudo netplan apply && echo PREPARED`;
}

//endregion Guest preparation command
