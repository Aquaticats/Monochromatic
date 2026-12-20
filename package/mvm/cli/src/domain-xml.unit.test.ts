/**
 Unit tests for the libvirt domain definition `mvm` writes: every guest family
 gets one virtio memory balloon that reports the pages the guest frees to the
 host, inside the domain's device list, and a guest gets a network device only
 when the create asks for one, the user-mode device being what a create that
 asks for nothing gets.
 No virtual machine is started.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  domainXml,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The balloon element every domain carries, as
 `package/mvm/cli/src/domain-xml-builders.ts` renders it.
 */
const REPORTING_BALLOON = '<memballoon model="virtio" freePageReporting="on" />';

/**
 The user-mode interface every guest carries unless the create asks for none, as
 `package/mvm/cli/src/domain-xml-builders.ts` renders it: a capture of the
 built `domainXml` on 2026-11-30, for a Linux and for a Windows guest.
 */
const USER_MODE_INTERFACE =
  '<interface type="user"><model type="virtio" /></interface>';

/**
 Text that begins every network interface element, whatever its type and model.
 */
const INTERFACE_ELEMENT = '<interface';

/**
 Elements the guest's own devices are built from: the agent channel, the serial
 console, the virtiofs share, and the balloon. None of them uses the guest's
 network, so a guest with no network device keeps them.
 */
const DEVICES_THAT_DO_NOT_NEED_THE_GUEST_NETWORK = [
  '<channel type="unix">',
  '<serial type="pty">',
  '<console type="pty">',
  '<filesystem type="mount" accessmode="passthrough">',
  REPORTING_BALLOON,
] as const;

/**
 The shared memory backing a virtiofs share needs, which stands beside the device
 list rather than inside it.
 */
const SHARED_MEMORY_BACKING = '<memoryBacking>';

/**
 Guest families the libvirt backend creates, each with the arguments that
 decide its domain: a Linux guest gets the cloud-init seed, a Windows guest
 none.
 */
const GUEST_FAMILIES = [
  {
    osFamily: 'linux',
    seedIsoPath: '/vms/dev/seed.iso',
  },
  {
    osFamily: 'windows',
  },
] as const;

/**
 Text of the failure a definition without a device list earns in these tests.
 */
const NO_DEVICE_LIST = 'the domain definition has no device list';

/**
 Virtual CPUs the size tests ask a guest for; deliberately different from the
 default so a definition that ignored the ask would fail them.
 */
const ASKED_VCPUS = 2;

/**
 Memory the size tests ask a guest for, in mebibytes; deliberately different
 from the default so a definition that ignored the ask would fail them.
 */
const ASKED_MEMORY_MIB = 4_096;

/**
 Reads the text one element carries from a domain definition.
 
 @param xml - domain definition to read
 
 @param tag - element name whose text is wanted, such as `vcpu`
 
 @returns the element's own text
 
 @throws Error when the definition carries no such element
 
 @example
 ```ts
 textOf({ xml, tag: 'vcpu' }); // '4'
 ```
 */
function textOf({
  tag,
  xml,
}: {
  readonly tag: string;
  readonly xml: string;
},): string {
  /**
   Opening tag, or -1 when the definition carries none.
   */
  const open = xml.indexOf(`<${tag}`,);
  if (open === (-1))
    throw new Error(`the domain definition has no ${tag} element`,);
  /**
   End of the opening tag's own attributes and start of its text.
   */
  const textStart = xml.indexOf('>', open,) + 1;
  /**
   Closing tag, which ends the element's text.
   */
  const close = xml.indexOf(`</${tag}>`, textStart,);
  if (close === (-1))
    throw new Error(`the ${tag} element is not closed`,);
  return xml.slice(
    textStart,
    close,
  );
}

/**
 Counts the non-overlapping occurrences of one text inside another.
 
 @param haystack - text to search
 
 @param needle - text to count
 
 @returns number of occurrences
 */
function countOf(haystack: string, needle: string,): number {
  return haystack.split(needle,).length - 1;
}

/**
 Reads the domain's device list, the only place libvirt accepts a balloon.
 
 @param xml - complete domain definition
 
 @returns the text between the `<devices>` open and close tags
 
 @throws Error when the definition has no device list
 */
function devicesOf(xml: string,): string {
  /**
   Index of the opening tag, or -1 when the domain carries no device list.
   */
  const start = xml.indexOf('<devices>',);
  /**
   Index of the closing tag after the opening one, or -1 when it is missing.
   */
  const end = xml.indexOf('</devices>',);
  if (start === (-1))
    throw new Error(NO_DEVICE_LIST,);
  if (end === (-1))
    throw new Error(NO_DEVICE_LIST,);
  return xml.slice(
    start,
    end,
  );
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: domainXml.name,
      children: GUEST_FAMILIES.map(function mapFamily(family,) {
        return it({
          name: `gives a ${family.osFamily} guest one reporting memory balloon`,
          fn: async () => {
            /**
             The definition under test, built the way `create` builds one.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              name: 'dev',
              ...family,
            },);
            /**
             The domain's devices, where libvirt reads the balloon from.
             */
            const devices = devicesOf(xml,);

            expect(countOf(devices, REPORTING_BALLOON,),).toBe(1,);
          },
        },);
      },),
    },),

    //region The network device a create asks for

    describe({
      name: 'the network device',
      children: [
        ...GUEST_FAMILIES.map(function mapFamily(family,) {
          return it({
            name: `gives a ${family.osFamily} guest no network device when the create asks for none`,
            fn: async () => {
              /**
               The definition under test, built the way a create with the switch builds one.
               */
              const xml = domainXml({
                diskPath: '/vms/dev/disk.qcow2',
                name: 'dev',
                network: 'none',
                ...family,
              },);
              /**
               The domain's devices, where libvirt would read a network device from.
               */
              const devices = devicesOf(xml,);

              expect(countOf(devices, INTERFACE_ELEMENT,),).toBe(0,);
            },
          },);
        },),
        ...GUEST_FAMILIES.map(function mapFamily(family,) {
          return it({
            name: `gives a ${family.osFamily} guest the user-mode interface when the create asks for nothing`,
            fn: async () => {
              /**
               The definition under test, built with no network choice at all.
               */
              const xml = domainXml({
                diskPath: '/vms/dev/disk.qcow2',
                name: 'dev',
                ...family,
              },);
              /**
               The domain's devices, where libvirt reads the interface from.
               */
              const devices = devicesOf(xml,);

              expect(countOf(devices, USER_MODE_INTERFACE,),).toBe(1,);
              expect(countOf(devices, INTERFACE_ELEMENT,),).toBe(1,);
            },
          },);
        },),
        ...GUEST_FAMILIES.map(function mapFamily(family,) {
          return it({
            name: `builds a ${family.osFamily} guest the same definition when the create names the user mode as when it names nothing`,
            fn: async () => {
              /**
               The definition a create that names nothing builds.
               */
              const nothing = domainXml({
                diskPath: '/vms/dev/disk.qcow2',
                name: 'dev',
                ...family,
              },);
              /**
               The definition a create that writes the default's own word builds.
               */
              const namedUser = domainXml({
                diskPath: '/vms/dev/disk.qcow2',
                name: 'dev',
                network: 'user',
                ...family,
              },);

              expect(nothing,).toBe(namedUser,);
              expect(countOf(devicesOf(nothing,), USER_MODE_INTERFACE,),).toBe(1,);
            },
          },);
        },),
        it({
          name: 'gives the guest the same interface when the create names the user mode itself',
          fn: async () => {
            /**
             The definition under test, carrying the mode that is the default.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              name: 'dev',
              network: 'user',
            },);
            /**
             The domain's devices, where libvirt reads the interface from.
             */
            const devices = devicesOf(xml,);

            expect(countOf(devices, USER_MODE_INTERFACE,),).toBe(1,);
          },
        },),
        it({
          name: 'keeps the agent channel, the serial console and the share when the create asks for no network device',
          fn: async () => {
            /**
             The definition under test, carrying the switch and a shared directory.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              name: 'dev',
              network: 'none',
              sharedDir: '/vms/dev/shared',
            },);
            /**
             The domain's devices, where each of these elements stands.
             */
            const devices = devicesOf(xml,);

            for (const element of DEVICES_THAT_DO_NOT_NEED_THE_GUEST_NETWORK) {
              expect(devices,).toContain(element,);
            }
            expect(xml,).toContain(SHARED_MEMORY_BACKING,);
            expect(countOf(devices, INTERFACE_ELEMENT,),).toBe(0,);
          },
        },),
      ],
    },),

    //endregion The network device a create asks for

    //region The size a create asks for

    describe({
      name: 'the guest size',
      children: [
        it({
          name: 'gives a guest the default numbers when the create asked for none',
          fn: async () => {
            /**
             The definition under test, built the way `create` builds one.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              name: 'dev',
            },);
            expect(textOf({
              tag: 'vcpu',
              xml,
            },),).toBe(String(DEFAULT_VCPUS,),);
            expect(textOf({
              tag: 'memory',
              xml,
            },),).toBe(String(DEFAULT_MEMORY_MIB,),);
            expect(xml,).toContain('unit="MiB"',);
          },
        },),
        it({
          name: 'gives a guest exactly the numbers the create asked for',
          fn: async () => {
            /**
             The definition under test, carrying the asked numbers.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              memoryMiB: ASKED_MEMORY_MIB,
              name: 'dev',
              vcpus: ASKED_VCPUS,
            },);
            expect(textOf({
              tag: 'vcpu',
              xml,
            },),).toBe(String(ASKED_VCPUS,),);
            expect(textOf({
              tag: 'memory',
              xml,
            },),).toBe(String(ASKED_MEMORY_MIB,),);
          },
        },),
      ],
    },),

    //endregion The size a create asks for

    //region The extra disks

    describe({
      name: 'the extra disks',
      children: [
        it({
          name: 'gives a VirtIO extra disk the first VirtIO name beside a SATA boot disk',
          fn: async () => {
            /**
             Definition under test, carrying a throwaway VirtIO disk beside its SATA boot disk.
             */
            const xml = domainXml({
              diskBus: 'sata',
              diskPath: '/vms/template-setup/disk.qcow2',
              extraDisks: [{ diskBus: 'virtio', path: '/vms/template-setup/virtio-bind.qcow2', },],
              name: 'template-setup',
              osFamily: 'windows',
            },);

            expect(xml,).toContain('<target dev="sda" bus="sata" />',);
            expect(xml,).toContain('<target dev="vda" bus="virtio" />',);
            expect(xml,).toContain('<source file="/vms/template-setup/disk.qcow2" />',);
            expect(xml,).toContain('<source file="/vms/template-setup/virtio-bind.qcow2" />',);
          },
        },),
        it({
          name: 'numbers extra disks after the boot disk on its own bus and from the first name on another',
          fn: async () => {
            /**
             Definition under test with a VirtIO boot disk and two extra disks.
             */
            const xml = domainXml({
              diskPath: '/vms/dev/disk.qcow2',
              extraDisks: [
                { diskBus: 'virtio', path: '/vms/dev/extra-virtio.qcow2', },
                { diskBus: 'sata', path: '/vms/dev/extra-sata.qcow2', },
              ],
              name: 'dev',
            },);

            expect(xml,).toContain('<target dev="vda" bus="virtio" />',);
            expect(xml,).toContain('<target dev="vdb" bus="virtio" />',);
            expect(xml,).toContain('<target dev="sda" bus="sata" />',);
          },
        },),
      ],
    },),

    //endregion The extra disks
  ],
},);
