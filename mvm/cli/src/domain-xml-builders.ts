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
import {
  pciAddress,
  REACTOS_PCI_SLOTS,
  reactosPinnedControllers,
} from './reactos-device-slots.ts';
import type { OsFamily, } from './registry.ts';
import type { ScreenMode, } from './screen-mode.ts';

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
 IDE device names, two to a channel: the master and the slave of the primary
 channel, then of the secondary one.
 */
const IDE_DEVICE_NAMES: readonly string[] = [
  'hda',
  'hdb',
  'hdc',
  'hdd',
];

/**
 Devices on one IDE channel: its master and its slave.
 */
const IDE_DEVICES_PER_CHANNEL = 2;

/**
 Generates IDE CDROM device elements for the given ISO paths.
 Assigns sequential IDE device names (hda, hdb, hdc, hdd), starting on the
 secondary channel when the guest's disk is on the primary one.

 @param cdroms - Array of objects with ISO paths

 @param diskOnIde - whether the guest's disk takes the primary IDE channel's master;
 the ReactOS install puts it there and its CDs on the secondary channel, the layout
 its unattended setup was tried on

 @returns Array of XML strings for disk elements

 @throws Error when there are more CDROMs than free IDE devices

 @example
 ```ts
 ideCdromDevices({ cdroms: [{ path: '/tmp/win.iso' }], diskOnIde: false }); // => ['<disk type="file" device="cdrom">...hda...']
 ```
 */
export function ideCdromDevices({
  cdroms,
  diskOnIde,
}: {
  readonly cdroms: readonly { readonly path: string; }[];
  readonly diskOnIde: boolean;
},): readonly string[] {
  /**
   IDE device names the CDROMs may take: all four, or the secondary channel's two
   when the disk holds the primary channel.
   */
  const ideDevNames = IDE_DEVICE_NAMES.slice(diskOnIde ? IDE_DEVICES_PER_CHANNEL : 0,);
  return cdroms.map(function buildCdromElement(
    cdrom,
    index,
  ) {
    /**
     Sequential IDE slot for this CDROM, undefined past the free slots.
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
 the serial console, the reporting memory balloon, and the screen devices when the
 guest has a screen.

 The agent channel, the console and the balloon stay whatever the network mode is:
 none of them uses the guest's network, so a guest with no network device still
 runs commands, shows a console and gives memory back.

 @param memoryBalloon - whether the reporting balloon is defined; only the ReactOS
 install machine leaves it out

 @param pinnedSlots - whether each device carries the PCI slot of
 `REACTOS_PCI_SLOTS`; a ReactOS guest's does, so dropping its screen or network
 device moves nothing its template knows

 @param network - the guest's network device, or `none` for a guest with no network
 at all; a create that names no mode gets the user-mode interface every guest got
 before the switch existed

 @param tablet - whether a screen brings the USB tablet; every guest's does but a
 ReactOS guest's with more than `REACTOS_MEMORY_MIB`

 @param screen - whether the guest gets a video card

 @param serialConsole - whether the serial port and console are defined; only the
 ReactOS install machine leaves them out

 @returns Array of XML strings for common device elements

 @example
 ```ts
 commonDevices({ screen: 'off' }); // => [network, channel, serial, console, memballoon]
 commonDevices({ network: 'none', screen: 'off' }); // => [channel, serial, console, memballoon]
 commonDevices({ screen: 'on' }); // => [network, channel, serial, console, memballoon, video, tablet]
 ```
 */
export function commonDevices(
  {
    memoryBalloon: withBalloon = true,
    network = DEFAULT_NETWORK_MODE,
    pinnedSlots = false,
    screen,
    serialConsole = true,
    tablet = true,
  }: {
    readonly memoryBalloon?: boolean;
    readonly network?: NetworkMode;
    readonly pinnedSlots?: boolean;
    readonly screen: ScreenMode;
    readonly serialConsole?: boolean;
    readonly tablet?: boolean;
  },
): readonly string[] {
  return [
    // A ReactOS guest's controllers in the slots its template saw them in
    ...(pinnedSlots ? reactosPinnedControllers() : []),
    // SLIRP user-mode networking for outbound internet without bridge setup, or
    // nothing at all for a guest the create asked to keep off the network
    ...((network === 'none') ? [] : [userModeInterface(pinnedSlots,),]),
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
    ...(serialConsole ? serialConsoleDevices() : []),
    // The host holds a guest's freed pages until the guest reports them
    ...(withBalloon ? [pinnedSlots ? memoryBalloonInItsSlot() : memoryBalloon(),] : [noMemoryBalloon(),]),
    ...((screen === 'on')
      ? screenDevices({
        pinnedSlots,
        tablet,
      },)
      : []),
  ];
}

/**
 Generates the serial port and the console on it that `mvm shell` attaches to.

 @returns Array of XML strings for the `<serial>` and `<console>` elements

 @example
 ```ts
 serialConsoleDevices(); // => ['<serial type="pty">...', '<console type="pty">...']
 ```
 */
function serialConsoleDevices(): readonly string[] {
  return [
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
  ];
}

/**
 Generates the element that keeps libvirt from adding the balloon it adds to every
 domain that names none.

 @returns XML string for `<memballoon model="none">`

 @example
 ```ts
 noMemoryBalloon(); // => '<memballoon model="none" />'
 ```
 */
function noMemoryBalloon(): string {
  return h({
    tag: 'memballoon',
    attrs: { model: 'none', },
  },);
}

/**
 Generates the QEMU user-mode network interface (SLIRP) that gives a guest
 outbound access without a bridge on the host.

 @param pinnedSlots - whether the interface carries its ReactOS slot

 @returns XML string for the `<interface>` element

 @example
 ```ts
 userModeInterface(false); // => '<interface type="user"><model type="virtio" /></interface>'
 ```
 */
function userModeInterface(pinnedSlots: boolean,): string {
  return h({
    tag: 'interface',
    attrs: { type: 'user', },
    children: [
      h({
        tag: 'model',
        attrs: { type: 'virtio', },
      },),
      ...(pinnedSlots ? [pciAddress(REACTOS_PCI_SLOTS.network,),] : []),
    ],
  },);
}

/**
 The reporting memory balloon in the PCI slot a ReactOS template saw it in.

 @returns XML string for the `<memballoon>` element with its address

 @example
 ```ts
 memoryBalloonInItsSlot(); // => '<memballoon model="virtio" freePageReporting="on"><address ... slot="0x06" ... /></memballoon>'
 ```
 */
function memoryBalloonInItsSlot(): string {
  return h({
    tag: 'memballoon',
    attrs: {
      model: 'virtio',
      freePageReporting: 'on',
    },
    children: [pciAddress(REACTOS_PCI_SLOTS.balloon,),],
  },);
}

/**
 Generates the devices a screen brings: a VGA card, which the Windows installer
 and OOBE need and `virsh screenshot` reads, and a USB tablet so the mouse
 pointer is not offset.

 A ReactOS guest with more than `REACTOS_MEMORY_MIB` gets no tablet: ReactOS then
 hands the USB controller buffers above 4 GiB, so every USB device reads as
 `USB\Vid_0000&Pid_0000` and asks for a driver on the screen; a 3 GiB guest
 recognised the tablet (`doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md`).

 @param pinnedSlots - whether the video card carries its ReactOS slot

 @param tablet - whether the guest gets the USB tablet as its pointer

 @returns Array of XML strings for the screen devices

 @example
 ```ts
 screenDevices({ pinnedSlots: false, tablet: true }); // => ['<video><model type="vga" vram="16384" /></video>', '<input type="tablet" bus="usb" />']
 ```
 */
function screenDevices({
  pinnedSlots,
  tablet,
}: {
  readonly pinnedSlots: boolean;
  readonly tablet: boolean;
},): readonly string[] {
  /**
   The VGA card every screen has, in its own slot on a guest whose slots are written down.
   */
  const video = h({
    tag: 'video',
    children: [
      h({
        tag: 'model',
        attrs: {
          type: 'vga',
          vram: '16384',
        },
      },),
      ...(pinnedSlots ? [pciAddress(REACTOS_PCI_SLOTS.video,),] : []),
    ],
  },);
  if (!tablet)
    return [video,];
  return [
    video,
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
