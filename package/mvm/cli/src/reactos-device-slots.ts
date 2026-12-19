/**
 The PCI slot each device of a ReactOS guest stands in, written into its
 definition so that a guest made without a screen or without a network device
 keeps every other device where the template last saw it.

 ReactOS names a device by where it stands on the bus, so a VirtIO serial
 controller that moves to another slot is new hardware to it, and the guest
 agent behind it never answered: a create with `--screen off` moved the
 controller from slot 5 to slot 4, and one with `--network none` waited the
 same way, both measured on 2026-12-19
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`). The slots
 are the ones libvirt gave a guest that has every device, the layout each
 template is proven on, so a template baked before the slots were written down
 still matches.

 @module
 */

import { hXml as h, } from '@monochromatic-dev/hyperscript-core/ts';

/**
 The PCI slot of each device, as libvirt placed them on a ReactOS guest with a
 screen, a network device and the memory balloon on 2026-12-19.
 */
export const REACTOS_PCI_SLOTS: Readonly<Record<'balloon' | 'network' | 'sata' | 'video' | 'virtioSerial', number>> = {
  balloon: 6,
  network: 3,
  sata: 4,
  video: 2,
  virtioSerial: 5,
};

/**
 Base of the hexadecimal numbers libvirt writes a PCI address in.
 */
const HEX = 16;

/**
 A device's address on the first PCI bus.

 @param slot - the slot the device stands in

 @returns the `<address>` element

 @example
 ```ts
 pciAddress(5); // => '<address type="pci" domain="0x0000" bus="0x00" slot="0x05" function="0x0" />'
 ```
 */
export function pciAddress(slot: number,): string {
  return h({
    tag: 'address',
    attrs: {
      type: 'pci',
      domain: '0x0000',
      bus: '0x00',
      slot: `0x${slot.toString(HEX,)
        .padStart(
          2,
          '0',
        )}`,
      function: '0x0',
    },
  },);
}

/**
 The controllers a ReactOS guest's SATA disk and agent channel stand on, each in
 its own slot; libvirt would otherwise add them where the next free slot is.

 @returns the two `<controller>` elements

 @example
 ```ts
 reactosPinnedControllers(); // => ['<controller type="sata" index="0">...', '<controller type="virtio-serial" index="0">...']
 ```
 */
export function reactosPinnedControllers(): readonly string[] {
  return [
    h({
      tag: 'controller',
      attrs: {
        type: 'sata',
        index: '0',
      },
      children: [pciAddress(REACTOS_PCI_SLOTS.sata,),],
    },),
    h({
      tag: 'controller',
      attrs: {
        type: 'virtio-serial',
        index: '0',
      },
      children: [pciAddress(REACTOS_PCI_SLOTS.virtioSerial,),],
    },),
  ];
}
