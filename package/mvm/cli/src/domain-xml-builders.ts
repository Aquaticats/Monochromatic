/**
 Internal helper functions for building libvirt domain XML fragments.
 Provides Hyper-V enlightenments, clock configuration, IDE CDROM
 device generation, and common device elements used by the main
 {@link domainXml} generator.
 */

import { hXml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  DEFAULT_NETWORK_MODE,
  type NetworkMode,
} from './network-mode.ts';
import type { OsFamily, } from './registry.ts';

//region Hyper-V enlightenments

/**
 Generates libvirt XML elements for Hyper-V enlightenments.
 These are performance optimizations recognized by the Windows kernel
 that reduce virtualization overhead for timer handling, interrupt
 processing, and spinlock contention.
 
 @returns Array of XML element strings for the `<features>` block
 
 @example
 ```ts
 hypervFeatures(); // => h({ tag: 'hyperv', children: [...] })
 ```
 */
export function hypervFeatures(): string {
  return h({
    tag: 'hyperv',
    attrs: { mode: 'custom', },
    children: [
      h({
        tag: 'relaxed',
        attrs: { state: 'on', },
      },),
      h({
        tag: 'vapic',
        attrs: { state: 'on', },
      },),
      h({
        tag: 'spinlocks',
        attrs: {
          state: 'on',
          retries: '8191',
        },
      },),
    ],
  },);
}

//endregion Hyper-V enlightenments

//region Clock configuration

/**
 Generates the clock XML element appropriate for the guest OS.
 Linux uses UTC offset; Windows expects localtime with a Hyper-V
 reference clock for accurate timekeeping.
 
 @param osFamily - Guest OS family
 
 @returns XML string for the `<clock>` element
 
 @example
 ```ts
 clockElement('windows'); // => '<clock offset="localtime">...'
 clockElement('linux');   // => '<clock offset="utc"/>'
 ```
 */
export function clockElement(osFamily: OsFamily,): string {
  if (osFamily === 'windows') {
    return h({
      tag: 'clock',
      attrs: { offset: 'localtime', },
      children: [
        h({
          tag: 'timer',
          attrs: {
            name: 'hypervclock',
            present: 'yes',
          },
        },),
        h({
          tag: 'timer',
          attrs: {
            name: 'hpet',
            present: 'no',
          },
        },),
      ],
    },);
  }
  return h({
    tag: 'clock',
    attrs: { offset: 'utc', },
  },);
}

//endregion Clock configuration

//region CDROM devices

/**
 Generates IDE CDROM device elements for the given ISO paths.
 Assigns sequential IDE device names (hda, hdb, hdc, hdd).
 
 @param cdroms - Array of objects with ISO paths
 
 @returns Array of XML strings for disk elements
 
 @example
 ```ts
 ideCdromDevices([{ path: '/tmp/win.iso' }]); // => ['<disk type="file" device="cdrom">...']
 ```
 */
export function ideCdromDevices(
  cdroms: readonly { readonly path: string; }[],
): readonly string[] {
  /**
   IDE device name sequence: hda through hdd.
   */
  const ideDevNames = [
    'hda',
    'hdb',
    'hdc',
    'hdd',
  ];
  return cdroms.map(function buildCdromElement(
    cdrom,
    index,
  ) {
    /**
     Sequential IDE slot for this CDROM, undefined past the bus's four-slot limit.
     */
    const devName = ideDevNames[index];
    if (devName === undefined) {
      throw new Error(
        `Too many CDROMs: maximum ${String(ideDevNames.length,)} supported`,
      );
    }
    return h({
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
          attrs: { file: cdrom.path, },
        },),
        h({
          tag: 'target',
          attrs: {
            dev: devName,
            bus: 'ide',
          },
        },),
        h({ tag: 'readonly', },),
      ],
    },);
  },);
}

//endregion CDROM devices

//region Free page reporting

/**
 Generates the virtio memory balloon that tells the host which guest pages the
 guest has freed, so the host can drop them instead of holding them for the
 guest's whole life.

 libvirt writes a plain virtio balloon when the domain names none, and QEMU
 then leaves free page reporting at its default, off. The attribute is what
 turns it on; see `doc/decision/mvm-guests-report-free-pages.md` in the
 repository root for the measured saving and its limits.

 @returns XML string for the `<memballoon>` element

 @example
 ```ts
 memoryBalloon(); // => '<memballoon model="virtio" freePageReporting="on" />'
 ```
 */
export function memoryBalloon(): string {
  return h({
    tag: 'memballoon',
    attrs: {
      model: 'virtio',
      freePageReporting: 'on',
    },
  },);
}

//endregion Free page reporting

//region Common devices

/**
 Generates common VM device elements shared across all domain configurations:
 the guest's network device when it is given one, the QEMU guest agent channel,
 the serial console, the reporting memory balloon, and Windows-specific VGA/tablet
 devices.
 
 The agent channel, the console and the balloon stay whatever the network mode is:
 none of them uses the guest's network, so a guest with no network device still
 runs commands, shows a console and gives memory back.
 
 @param osFamily - Guest OS family for platform-specific devices
 
 @param network - the guest's network device, or `none` for a guest with no network
 at all; a create that names no mode gets the user-mode interface every guest got
 before the switch existed
 
 @returns Array of XML strings for common device elements
 
 @example
 ```ts
 commonDevices({ osFamily: 'linux', }); // => [network, channel, serial, console, memballoon]
 commonDevices({ network: 'none', osFamily: 'linux', }); // => [channel, serial, console, memballoon]
 commonDevices({ osFamily: 'windows', }); // => [network, channel, serial, console, memballoon, video, tablet]
 ```
 */
export function commonDevices(
  {
    network = DEFAULT_NETWORK_MODE,
    osFamily,
  }: {
    readonly network?: NetworkMode;
    readonly osFamily: OsFamily;
  },
): readonly string[] {
  /**
   Mutable buffer because the network device is conditional and Windows appends VGA
   and tablet on top of the base list.
   */
  const devices: string[] = [];

  // SLIRP user-mode networking for outbound internet without bridge setup, or
  // nothing at all for a guest the create asked to keep off the network
  if (network !== 'none') {
    devices.push(userModeInterface(),);
  }

  devices.push(
    // Guest agent channel for command execution via `virsh qemu-agent-command`
    h({
      tag: 'channel',
      attrs: { type: 'unix', },
      children: [
        h({
          tag: 'target',
          attrs: {
            type: 'virtio',
            name: 'org.qemu.guest_agent.0',
          },
        },),
      ],
    },),
    // Serial console for interactive shell via `virsh console` (primarily for Linux)
    h({
      tag: 'serial',
      attrs: { type: 'pty', },
      children: [
        h({
          tag: 'target',
          attrs: { port: '0', },
        },),
      ],
    },),
    h({
      tag: 'console',
      attrs: { type: 'pty', },
      children: [
        h({
          tag: 'target',
          attrs: {
            type: 'serial',
            port: '0',
          },
        },),
      ],
    },),
    // The host holds a guest's freed pages until the guest reports them
    memoryBalloon(),
  );

  // Windows requires a VGA device for the WinPE installer and OOBE, and a tablet
  // input device so the mouse pointer is not offset
  if (osFamily === 'windows') {
    devices.push(...windowsDevices(),);
  }

  return devices;
}

/**
 Generates the QEMU user-mode network interface (SLIRP) that gives a guest
 outbound access without a bridge on the host.
 
 @returns XML string for the `<interface>` element
 
 @example
 ```ts
 userModeInterface(); // => '<interface type="user"><model type="virtio" /></interface>'
 ```
 */
function userModeInterface(): string {
  return h({
    tag: 'interface',
    attrs: { type: 'user', },
    children: [
      h({
        tag: 'model',
        attrs: { type: 'virtio', },
      },),
    ],
  },);
}

/**
 Generates the devices a Windows guest needs: a VGA model for the WinPE installer
 and OOBE, which is also useful for debugging via `virsh screenshot`, and a tablet
 input device so the mouse pointer is not offset.
 
 @returns Array of XML strings for the Windows-only devices
 
 @example
 ```ts
 windowsDevices(); // => ['<video><model type="vga" vram="16384" /></video>', '<input type="tablet" bus="usb" />']
 ```
 */
function windowsDevices(): readonly string[] {
  return [
    h({
      tag: 'video',
      children: [
        h({
          tag: 'model',
          attrs: {
            type: 'vga',
            vram: '16384',
          },
        },),
      ],
    },),
    h({
      tag: 'input',
      attrs: {
        type: 'tablet',
        bus: 'usb',
      },
    },),
  ];
}

//endregion Common devices

//region virtiofs share

/**
 Generates the virtiofs device that exposes a host directory to the guest
 under the mount tag `mvm-shared`. libvirt starts a `virtiofsd` for it, so a
 domain with this device only starts on a host where libvirt finds one.

 @param sharedDir - Absolute path to the host directory to share

 @returns XML string for the `<filesystem>` element

 @example
 ```ts
 virtiofsShare('/vms/dev/shared'); // => '<filesystem type="mount" accessmode="passthrough">...'
 ```
 */
export function virtiofsShare(sharedDir: string,): string {
  return h({
    tag: 'filesystem',
    attrs: {
      type: 'mount',
      accessmode: 'passthrough',
    },
    children: [
      h({
        tag: 'driver',
        attrs: { type: 'virtiofs', },
      },),
      h({
        tag: 'source',
        attrs: { dir: sharedDir, },
      },),
      h({
        tag: 'target',
        attrs: { dir: 'mvm-shared', },
      },),
    ],
  },);
}

/**
 Generates the shared memory backing a virtiofs device requires:
 guest memory in a memfd that `virtiofsd` can map.

 @returns XML string for the `<memoryBacking>` element

 @example
 ```ts
 sharedMemoryBacking(); // => '<memoryBacking><source type="memfd" /><access mode="shared" /></memoryBacking>'
 ```
 */
export function sharedMemoryBacking(): string {
  return h({
    tag: 'memoryBacking',
    children: [
      h({
        tag: 'source',
        attrs: { type: 'memfd', },
      },),
      h({
        tag: 'access',
        attrs: { mode: 'shared', },
      },),
    ],
  },);
}

//endregion virtiofs share
