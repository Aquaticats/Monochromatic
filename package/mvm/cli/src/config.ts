import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
} from './backend/size-request.ts';
import { userCacheHome, } from './user-cache-home.ts';

/**
 Prefix applied to all VM names in libvirt to avoid collisions.
 */
export const VM_PREFIX = 'mvm-';

/**
 Root data directory for the files mvm must not lose: a machine's disk, and the
 key that reaches a rented machine.

 Not a cache: a guest's disk is its data, and a keypair cannot be fetched again,
 so neither goes where a cache wipe reaches. Images do not live here any more
 ({@link IMAGES_DIR}); `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Where mvm's images and the VM builder's output live", decides the split.
 */
export const DATA_DIR: string = join(
  homedir(),
  '.local',
  'share',
  'mvm',
);

/**
 The account's cache folder for this program: `$XDG_CACHE_HOME/mvm`, which is
 `~/.cache/mvm` when that variable holds no absolute path.

 A relative `XDG_CACHE_HOME` is ignored, as the XDG base directory rules say
 ({@link userCacheHome}).
 */
export const CACHE_DIR: string = join(
  userCacheHome({
    home: homedir(),
    xdgCacheHome: process.env
      .XDG_CACHE_HOME
      ?? '',
  },),
  'mvm',
);

/**
 Directory for the images mvm downloads and the templates it bakes: cloud
 images, installer ISOs, the WinFsp installer, mise for Windows guests, and one
 `template-*.qcow2` per baked image.

 Everything here can be made again by mvm, so it sits where a cache wipe
 reaches and costs a download and a bake, never a file only a person can make.
 A hand-built template is such a file and stays in {@link DATA_IMAGES_DIR}.
 */
export const IMAGES_DIR: string = join(
  CACHE_DIR,
  'images',
);

/**
 `images` under {@link DATA_DIR}: where mvm kept every image before the move into
 {@link IMAGES_DIR}, and where a template a person built by hand stays.

 mvm finds its own images here once and copies them to {@link IMAGES_DIR}
 (`move-images-into-the-cache-folder.ts`), and it keeps looking here for a custom
 template name, which the README's "Custom templates" section tells people to
 place here.
 */
export const DATA_IMAGES_DIR: string = join(
  DATA_DIR,
  'images',
);

/**
 Directory containing per-VM subdirectories with disks and metadata.

 Under {@link DATA_DIR} and not the cache folder: a running guest's disk is the
 guest's own state.
 */
export const VMS_DIR: string = join(
  DATA_DIR,
  'vms',
);

/**
 Mebibytes in one gibibyte.

 A create states memory in gibibytes, the unit the owner's sentence and every
 provider's own size list use, and libvirt's domain XML states it in mebibytes.
 */
export const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Default VM memory allocation in MiB. Making it large for builds.

 The number is the floor every backend gives a create that wrote no `--memory`
 ({@link DEFAULT_FLOOR_MEMORY_GIB}), stated in the unit a domain takes. The local
 backend keeps its own constant rather than reading the shared floors at call
 time because a domain must be defined with both numbers: a create that wrote
 only `--vcpus` still needs a memory figure, and it takes this one.
 */
export const DEFAULT_MEMORY_MIB: number = DEFAULT_FLOOR_MEMORY_GIB * MEBIBYTES_PER_GIBIBYTE;

/**
 Default number of virtual CPUs, which is the floor every backend gives a create
 that wrote no `--vcpus` ({@link DEFAULT_FLOOR_VCPUS}).
 */
export const DEFAULT_VCPUS: number = DEFAULT_FLOOR_VCPUS;

/**
 Default root disk size for new Linux VMs.
 */
export const DEFAULT_DISK_SIZE = '20G';

/**
 Default root disk size for Windows VMs (Server 2025 requires 32 GB minimum).
 */
export const WINDOWS_DISK_SIZE = '40G';

/**
 Disk size of a ReactOS template and of every guest made from it.

 The unattended install makes one partition over the whole disk it is given, so a
 guest's overlay cannot give it more room than the template's disk; both use the
 Linux size, the size mvm already gives a guest that names none.
 */
export const REACTOS_DISK_SIZE: string = DEFAULT_DISK_SIZE;

/**
 Gibibytes a ReactOS guest gets when its create names no memory. With 8 GiB, the
 default every other guest gets, ReactOS hands its network, IDE and USB devices
 buffers above 4 GiB that they cannot reach, and a guest's network did not work;
 with 3 GiB it did, measured on 2026-12-19
 (`doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md`). The
 owner chose this default on 2026-12-19
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).
 */
const REACTOS_MEMORY_GIB = 3;

/**
 Mebibytes a ReactOS guest gets when its create names no memory, and the most at
 which its network and USB devices work (`REACTOS_MEMORY_GIB`).
 */
export const REACTOS_MEMORY_MIB: number = REACTOS_MEMORY_GIB * MEBIBYTES_PER_GIBIBYTE;

/**
 Name of the shared directory inside each VM directory, exposed via virtiofs.
 */
export const SHARED_DIR_NAME = 'shared';

/**
 Mount point for the virtiofs share inside Linux guests.
 */
export const GUEST_MOUNT_POINT = '/mnt/shared';

/**
 Mount point for the virtiofs share inside Windows guests (WinFSP + virtiofs driver).
 */
export const WINDOWS_GUEST_MOUNT_POINT = 'Z:\\';

/**
 libvirt connection URI targeting the user session QEMU/KVM daemon.
 */
export const LIBVIRT_URI = 'qemu:///session';

/**
 Name of the user unit mvm runs libvirt's session daemon in, without `.service`.

 The name is what makes one daemon: a second `systemd-run` for the same name
 fails, and mvm then waits for the daemon the first starter began.
 */
export const SESSION_DAEMON_UNIT = 'mvm-libvirt-session';

/**
 Seconds the session daemon may stay idle before it exits.

 Basis: libvirt forks its own session daemon with `--timeout=120` (libvirt 12.9
 `src/rpc/virnetsocket.c`, `virNetSocketForkDaemon`), so a daemon mvm starts
 behaves like the one `virsh` used to start. The daemon does not count a
 running domain as idle (`virNetDaemonAddShutdownInhibition`,
 `src/rpc/virnetdaemon.c`), so guests keep it up.
 */
export const SESSION_DAEMON_IDLE_TIMEOUT_SECONDS = 120;

/**
 Timeout for guest agent during Windows template creation (40 minutes).
 Windows unattended install takes 15-30 minutes: OS installation,
 first boot, OOBE, and guest agent installation via FirstLogonCommands.
 */
export const WINDOWS_TEMPLATE_AGENT_TIMEOUT_MS = 2_400_000;

/**
 Timeout for guest agent during VirtIO disk bus verification (5 minutes).
 After switching from SATA to VirtIO, Windows needs to detect the new
 disk controller and load the viostor driver on boot.
 */
export const VIRTIO_VERIFY_AGENT_TIMEOUT_MS = 300_000;

/**
 Size of the throwaway VirtIO disk a Windows bake attaches beside the SATA boot
 disk, so Windows Plug and Play binds the viostor storage driver to a real device
 before the boot disk moves to VirtIO.

 One gibibyte is the size the published two-stage switch recipe gives the disk; the
 guest never writes to it.
 */
export const WINDOWS_VIRTIO_BIND_DISK_SIZE = '1G';

/**
 Checks whether `c` is an ASCII alphanumeric character.
 
 @param c - single-character string to inspect
 
 @returns whether `c` is `[A-Za-z0-9]`
 
 @example
 ```ts
 isAlphaNum('a'); // true
 isAlphaNum('-'); // false
 ```
 */
function isAlphaNum(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= 'A') && (c <= 'Z'))
    || ((c >= '0') && (c <= '9'));
}

/**
 Checks whether `c` is allowed in non-leading positions of a VM name.
 
 @param c - single-character string to inspect
 
 @returns whether `c` is alphanumeric, underscore, or hyphen
 
 @example
 ```ts
 isNameBodyChar('_'); // true
 isNameBodyChar('.'); // false
 ```
 */
function isNameBodyChar(c: string,): boolean {
  return isAlphaNum(c,)
    || (c === '_')
    || (c === '-');
}

/**
 Checks whether `name` matches the original regex
 `/^[A-Za-z0-9][A-Za-z0-9_-]*$/`.
 
 Empty input fails the leading-alphanumeric requirement; all subsequent
 characters must be alphanumeric, underscore, or hyphen.
 
 @param name - candidate VM name
 
 @returns whether name is a valid VM identifier
 
 @example
 ```ts
 isValidVmName('my-vm-01'); // true
 isValidVmName('-leading'); // false
 isValidVmName('');         // false
 ```
 */
function isValidVmName(name: string,): boolean {
  if (name.length
    === 0)
    return false;
  if (!isAlphaNum(name.charAt(0,),))
    return false;
  for (const c of name.slice(1,)) {
    if (!isNameBodyChar(c,))
      return false;
  }
  return true;
}

/**
 Validates a VM name contains only safe characters.
 
 @param name - VM name to validate
 
 @throws Error when name contains invalid characters
 
 @example
 ```ts
 validateName('my-vm-01'); // OK
 validateName('../evil');  // throws
 ```
 */
export function validateName(name: string,): void {
  if (!isValidVmName(name,)) {
    throw new Error(
      `invalid VM name: ${name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)`,
    );
  }
}
