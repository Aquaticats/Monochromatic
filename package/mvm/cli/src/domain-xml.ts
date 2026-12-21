import { hXml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  REACTOS_MEMORY_MIB,
  VM_PREFIX,
} from './config.ts';
import {
  clockElement,
  commonDevices,
  hypervFeatures,
  ideCdromDevices,
  sharedMemoryBacking,
  virtiofsShare,
} from './domain-xml-builders.ts';
import {
  DEFAULT_NETWORK_MODE,
  type NetworkMode,
} from './network-mode.ts';
import type { OsFamily, } from './registry.ts';
import {
  defaultScreenOf,
  type ScreenMode,
} from './screen-mode.ts';

//region CDROM type

/**
 Path to a CDROM ISO to attach as an IDE device.
 
 @example
 ```ts
 const cdroms: ReadonlyArray<CdromSpec> = [
 
   { path: '/path/to/windows.iso' },
   { path: '/path/to/virtio-win.iso' },
 ];
 ```
 */
export type CdromSpec = {
  /**
   Absolute path to the ISO file.
   */
  readonly path: string;
};

//endregion CDROM type

//region Disk bus

/**
 Bus the guest's disk sits on.

 @example
 ```ts
 const bus: DiskBus = 'sata';
 ```
 */
export type DiskBus = 'ide' | 'sata' | 'virtio';

/**
 A device the firmware may boot from. Several, in order, are tried in order: the
 ReactOS install boots from its disk once setup has written it and from the CD
 while the disk is still empty.

 @example
 ```ts
 const order: readonly BootDevice[] = ['hd', 'cdrom'];
 ```
 */
export type BootDevice = 'cdrom' | 'hd';

/**
 An extra file disk a domain carries beside its boot disk.

 @example
 ```ts
 const extra: ExtraDiskSpec = { diskBus: 'virtio', path: '/vms/template-setup/virtio-bind.qcow2' };
 ```
 */
export type ExtraDiskSpec = {
  /**
   Bus the disk sits on.
   */
  readonly diskBus: DiskBus;
  /**
   Absolute path to the disk image.
   */
  readonly path: string;
};

/**
 Device-name prefix libvirt gives disks of each bus: `hd` for IDE, `sd` for SATA
 and `vd` for VirtIO. The first disk on a bus takes `a`, the second `b`, and so on.
 */
const DISK_DEVICE_PREFIXES: Readonly<Record<DiskBus, string>> = {
  ide: 'hd',
  sata: 'sd',
  virtio: 'vd',
};

/**
 Letters libvirt appends to the bus prefix: the first disk on a bus takes the first
 letter, the second the second, and so on.
 */
const DISK_DEVICE_LETTERS = 'abcdefghijklmnopqrstuvwxyz';

/**
 Generates the device name libvirt gives a disk at one position on a bus.

 @param diskBus - bus the disk sits on

 @param index - zero-based position among the disks on that bus

 @returns device name such as `sda` or `vda`

 @throws Error when the position lies past the letters libvirt names disks with

 @example
 ```ts
 diskDeviceName({ diskBus: 'virtio', index: 0 }); // 'vda'
 ```
 */
function diskDeviceName({
  diskBus,
  index,
}: {
  readonly diskBus: DiskBus;
  readonly index: number;
},): string {
  /**
   Letter the bus's position takes, absent past the last letter.
   */
  const letter = DISK_DEVICE_LETTERS[index];
  if (letter === undefined) {
    throw new Error(
      `disk position ${String(index,)} on bus ${diskBus} has no letter; a domain names at most ${String(DISK_DEVICE_LETTERS.length,)} disks per bus`,
    );
  }
  return `${DISK_DEVICE_PREFIXES[diskBus]}${letter}`;
}

/**
 Generates the `<disk>` element for one file-backed disk.

 @param dev - device name libvirt assigns the disk inside the guest

 @param diskBus - bus the disk sits on

 @param path - absolute path to the disk image

 @returns complete `<disk>` element

 @example
 ```ts
 fileDiskElement({ dev: 'sda', diskBus: 'sata', path: '/vms/dev/disk.qcow2' });
 ```
 */
function fileDiskElement({
  dev,
  diskBus,
  path,
}: {
  readonly dev: string;
  readonly diskBus: DiskBus;
  readonly path: string;
},): string {
  return h({
    tag: 'disk',
    attrs: {
      type: 'file',
      device: 'disk',
    },
    children: [
      h({
        tag: 'driver',
        attrs: {
          name: 'qemu',
          type: 'qcow2',
        },
      },),
      h({
        tag: 'source',
        attrs: { file: path, },
      },),
      h({
        tag: 'target',
        attrs: {
          dev,
          bus: diskBus,
        },
      },),
    ],
  },);
}

//endregion Disk bus

//region Domain XML generator

/**
 Generates a libvirt domain XML definition for a KVM virtual machine.
 Supports both Linux and Windows guests with OS-specific optimizations,
 assembled from {@link commonDevices} plus the builders below.
 
 For Linux guests: configures virtio disk and NIC, serial console,
 and an optional cloud-init seed CDROM.
 
 For Windows guests: adds Hyper-V enlightenments via {@link hypervFeatures},
 a localtime clock via {@link clockElement}, and optional IDE CDROMs via
 {@link ideCdromDevices} for installation media (Windows ISO, autounattend,
 virtio-win ISO).
 
 @param bootDev - Boot device, `hd` or `cdrom`, or several tried in order
 
 @param cdroms - Additional IDE CDROMs
 
 @param diskBus - Bus type for the primary disk (`virtio` or `sata`)
 
 @param diskPath - Absolute path to the VM disk image

 @param extraDisks - Additional file disks beside the boot disk, each on its bus
 after the boot disk when that bus matches
 
 @param memoryMiB - Memory the guest gets, in mebibytes
 
 @param name - VM name without the mvm- prefix
 
 @param network - the guest's network device, or `none` for a guest with no network
 at all; a create that names no mode gets the user-mode interface every guest got
 before the switch existed
 
 @param osFamily - Guest OS family
 
 @param seedIsoPath - Absolute path to the cloud-init seed ISO
 
 @param sharedDir - Absolute path to a host directory shared via virtiofs
 
 @param vcpus - Virtual CPUs the guest gets
 
 @returns Complete libvirt domain XML string
 
 @example
 ```ts
 // Linux VM with cloud-init seed
 domainXml({ name: 'dev', diskPath: '/path/disk.qcow2', seedIsoPath: '/path/seed.iso' });
 
 // Windows VM (normal boot)
 domainXml({ name: 'win', diskPath: '/path/disk.qcow2', osFamily: 'windows' });
 
 // Linux VM with no network device at all
 domainXml({ name: 'quiet', diskPath: '/path/disk.qcow2', network: 'none' });
 
 // Windows template creation (boot from ISO)
 domainXml({
 
   name: 'template',
   diskPath: '/path/disk.qcow2',
 
   osFamily: 'windows',
   bootDev: 'cdrom',
 
   cdroms: [{ path: '/path/win.iso' }, { path: '/path/autounattend.iso' }, { path: '/path/virtio.iso' }],
 });
 ```
 */
export function domainXml(
  {
    bootDev = 'hd',
    cdroms = [],
    diskBus = 'virtio',
    diskPath,
    extraDisks = [],
    memoryBalloon = true,
    memoryMiB = DEFAULT_MEMORY_MIB,
    name,
    network = DEFAULT_NETWORK_MODE,
    osFamily = 'linux',
    screen,
    seedIsoPath,
    serialConsole = true,
    sharedDir,
    vcpus = DEFAULT_VCPUS,
  }: {
    /**
     Boot device: `hd` for normal operation, `cdrom` for ISO-based installation, or
     several tried in order.
     */
    readonly bootDev?: BootDevice | readonly BootDevice[];
    /**
     Additional IDE CDROMs (Windows ISO, autounattend, virtio-win).
     */
    readonly cdroms?: readonly CdromSpec[];
    /**
     Bus type for the primary disk.
     Use `virtio` for production VMs (best performance).
     Use `sata` during Windows template creation to avoid the Server 2025
     SAN policy (policy 4: offline shared bus) which makes VirtIO disks
     appear offline in WinPE, blocking unattended installation.
     Use `ide` for the ReactOS install, the bus its unattended setup was tried on;
     its CDROMs then start on the second IDE channel.
     */
    readonly diskBus?: DiskBus;
    /**
     Absolute path to the VM disk image.
     */
    readonly diskPath: string;
    /**
     Additional file disks the domain carries beside the boot disk. A Windows bake
     gives one on the VirtIO bus beside a SATA boot disk so Plug and Play binds the
     viostor storage driver to a real device.
     */
    readonly extraDisks?: readonly ExtraDiskSpec[];
    /**
     Whether the domain gets the reporting memory balloon. The ReactOS install
     machine leaves it out, so its first logon meets no device it has no answer
     for yet.
     */
    readonly memoryBalloon?: boolean;
    /**
     Memory the guest gets, in mebibytes, which is the unit libvirt's domain XML
     states it in. A create that asked for a number of gibibytes converts once,
     where the request meets this builder.
     */
    readonly memoryMiB?: number;
    /**
     VM name without the mvm- prefix.
     */
    readonly name: string;
    /**
     The guest's network device: `user` for QEMU user-mode networking (SLIRP), or
     `none` to define the domain with no network device at all. A create that
     names no mode gets `user`, which is what every guest got before this option
     existed, so no call site changes meaning.
     */
    readonly network?: NetworkMode;
    /**
     Guest OS family for platform-specific optimizations.
     */
    readonly osFamily?: OsFamily;
    /**
     Whether the guest gets a video card; omitted, the family's own default
     (`defaultScreenOf`).
     */
    readonly screen?: ScreenMode;
    /**
     Absolute path to the cloud-init seed ISO (Linux only, omitted for Windows).
     */
    readonly seedIsoPath?: string;
    /**
     Whether the domain gets the serial port and console. The ReactOS install
     machine leaves them out: a debug build of ReactOS waits for a kernel
     debugger on the first serial port when one exists, and stops there.
     */
    readonly serialConsole?: boolean;
    /**
     Absolute path to a host directory shared via virtiofs.
     Omitted on a host where libvirt finds no `virtiofsd`: the domain then has
     neither the share nor the shared memory backing the share needs.
     */
    readonly sharedDir?: string;
    /**
     Virtual CPUs the guest gets.
     */
    readonly vcpus?: number;
  },
): string {
  /**
   Mutable buffer because Windows pushes Hyper-V enlightenments on top of ACPI.
   */
  const features = [h({ tag: 'acpi', },),];
  if (osFamily === 'windows')
    features.push(hypervFeatures(),);

  /**
   Mutable buffer because optional extra disks, seed, virtiofs, and CDROM blocks extend the base disk.
   */
  const devices: string[] = [
    fileDiskElement({
      dev: diskDeviceName({
        diskBus,
        index: 0,
      },),
      diskBus,
      path: diskPath,
    },),
    ...extraDisks.map(function buildExtraDisk(
      extraDisk,
      extraIndex,
    ) {
      /**
       Number of disks on this extra disk's bus before it, including the boot disk
       when the boot disk shares that bus.
       */
      const earlier = (diskBus === extraDisk.diskBus ? 1 : 0)
        + extraDisks
          .slice(
          0,
          extraIndex,
          )
          .filter(function sameBus(other,) {
            return other.diskBus === extraDisk.diskBus;
          },)
          .length;
      return fileDiskElement({
        dev: diskDeviceName({
          diskBus: extraDisk.diskBus,
          index: earlier,
        },),
        diskBus: extraDisk.diskBus,
        path: extraDisk.path,
      },);
    },),
  ];

  // Cloud-init NoCloud seed ISO for Linux VMs
  if (seedIsoPath !== undefined) {
    devices.push(
      h({
        tag: 'disk',
        attrs: {
          type: 'file',
          device: 'cdrom',
        },
        children: [
          h({
            tag: 'driver',
            attrs: {
              name: 'qemu',
              type: 'raw',
            },
          },),
          h({
            tag: 'source',
            attrs: { file: seedIsoPath, },
          },),
          h({
            tag: 'target',
            attrs: {
              dev: 'sdb',
              bus: 'sata',
            },
          },),
          h({ tag: 'readonly', },),
        ],
      },),
    );
  }

  // virtiofs shared directory for host-guest file transfer
  if (sharedDir !== undefined) {
    devices.push(virtiofsShare(sharedDir,),);
  }

  // IDE CDROMs for template creation (installer ISOs and the files they read)
  devices.push(
    ...ideCdromDevices({
      cdroms,
      diskOnIde: diskBus === 'ide',
    },),
    ...commonDevices({
      memoryBalloon,
      network,
      // A ReactOS guest on SATA keeps the slots its template was proven in; the
      // install machine on IDE is left as libvirt places it
      pinnedSlots: (osFamily === 'reactos') && (diskBus === 'sata'),
      screen: screen ?? defaultScreenOf(osFamily,),
      serialConsole,
      // ReactOS reaches no USB device above 4 GiB (`REACTOS_MEMORY_MIB`)
      tablet: (osFamily !== 'reactos') || (memoryMiB <= REACTOS_MEMORY_MIB),
    },)
  );

  /**
   Top-level domain children before devices.
   */
  const domainChildren: string[] = [
    h({
      tag: 'name',
      text: `${VM_PREFIX}${name}`,
    },),
    h({
      tag: 'memory',
      attrs: { unit: 'MiB', },
      text: String(memoryMiB,),
    },),
    h({
      tag: 'vcpu',
      text: String(vcpus,),
    },),
  ];

  // virtiofs requires shared memory backed by memfd
  if (sharedDir !== undefined) {
    domainChildren.push(sharedMemoryBacking(),);
  }

  return h({
    tag: 'domain',
    attrs: { type: 'kvm', },
    children: [
      ...domainChildren,
      h({
        tag: 'os',
        children: [
          h({
            tag: 'type',
            attrs: { arch: 'x86_64', },
            text: 'hvm',
          },),
          ...[bootDev,]
            .flat()
            .map(function bootElement(dev: BootDevice,) {
              return h({
                tag: 'boot',
                attrs: { dev, },
              },);
            },),
        ],
      },),
      // Bun requires AVX
      h({
        tag: 'cpu',
        attrs: { mode: 'host-passthrough', },
      },),
      // ACPI enables graceful shutdown during template baking (template.ts)
      h({
        tag: 'features',
        children: features,
      },),
      clockElement(osFamily,),
      h({
        tag: 'devices',
        children: devices,
      },),
    ],
  },);
}

//endregion Domain XML generator
