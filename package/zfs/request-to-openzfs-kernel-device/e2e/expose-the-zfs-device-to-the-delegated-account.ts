/**
 The shell lines that let the guest's delegated account open the ZFS device after the module is loaded.

 OpenZFS's udev rule sets `/dev/zfs` to mode `0666`, which is the mode the template guest's device carries and the
 crate's account suite needs. Beam's Ubuntu 24.04.5 image measured on 2026-12-18 runs no `systemd-udevd` while the
 module is loaded, so the device keeps the kernel's `0600` and every delegated arm failed at its first open with
 `Permission denied`. The preparation sets the same mode the udev rule sets and refuses a missing device instead of
 leaving the account suite to fail later.
 */

/**
 Where the running OpenZFS module exposes its device.
 */
export const GUEST_ZFS_DEVICE_PATH: string = '/dev/zfs';

/**
 Every option the device-mode lines take.
 */
export type UbuntuGuestZfsDeviceOptions = {
  /**
   The character device the running module exposes, or {@link GUEST_ZFS_DEVICE_PATH}.
   */
  readonly devicePath?: string;
};

/**
 The shell lines that check the ZFS device exists and give it the mode the OpenZFS udev rule gives it.

 @param devicePath - the device path, defaulting to {@link GUEST_ZFS_DEVICE_PATH}

 @returns shell lines for the guest script after the modules are loaded

 @example
 ```ts
 const lines = ubuntuGuestZfsDeviceLines({ devicePath: '/dev/zfs' });
 ```
 */
export function ubuntuGuestZfsDeviceLines({
  devicePath = GUEST_ZFS_DEVICE_PATH,
}: UbuntuGuestZfsDeviceOptions,): readonly string[] {
  return [
    `if test ! -e ${devicePath}; then`,
    `  echo "zfs prepare: ${devicePath} is not there after loading the module, so the delegated account cannot open the device" >&2`,
    '  exit 1',
    'fi',
    `chmod 0666 ${devicePath}`,
    `echo "zfs prepare: ${devicePath} has mode 0666 for the delegated account"`,
  ];
}
