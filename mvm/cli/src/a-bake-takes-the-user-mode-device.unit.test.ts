/**
 What a template bake defines its own machine with: the user-mode network device, whichever
 bake it is, because no `--network` word reaches a bake.

 `--network` is `create`'s and `run`'s option (`src/index-parsers-cmds.ts`), a bake is
 entered from the image's spec alone (`src/template.ts`), and `src/template-definition.ts`
 builds each bake's definition with the bake's own arguments and no network mode. So the
 device a bake's machine gets is `DEFAULT_NETWORK_MODE`'s, and this file holds that:
 each definition carries exactly one `<interface type="user">` element, and the builders
 take no network word at all.

 The last case is the control: the same reader and the same counter see the element go when
 a definition is built with `none`, which is what says a case here can fail.

 No virtual machine is started.

 @module
 */

import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  domainXml,
  linuxTemplateDefinition,
  update,
  windowsDevToolsTemplateDefinition,
  windowsInstallTemplateDefinition,
  windowsVirtioBindTemplateDefinition,
  windowsVirtioVerifyTemplateDefinition,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The user-mode interface every guest carries unless the create asks for none, as
 `src/domain-xml-builders.ts` renders it: a capture of the built `domainXml` on 2026-11-30,
 for a Linux and for a Windows guest.
 */
const USER_MODE_INTERFACE =
  '<interface type="user"><model type="virtio" /></interface>';

/**
 Text that begins every network interface element, whatever its type and model.
 */
const INTERFACE_ELEMENT = '<interface';

/**
 Paths standing where a bake's own files stand, of the shape `src/config.ts` gives them:
 the template machine's folder under the vms directory, and the images folder.
 */
const DISK_PATH = '/vms/template-setup/disk.qcow2';
const BIND_DISK_PATH = '/vms/template-setup/virtio-bind.qcow2';
const SEED_ISO_PATH = '/vms/template-setup/seed.iso';
const AUTOUNATTEND_ISO_PATH = '/vms/template-setup/autounattend.iso';
const WINDOWS_ISO_PATH = '/images/windows.iso';
const VIRTIO_WIN_ISO_PATH = '/images/virtio-win.iso';

/**
 Name of a bake's machine, of the shape a bake gives it.
 */
const BAKE_NAME = 'template-bake-windows-pid4321-1f2e3d4c';

/**
 Each bake's definition, built the way that bake builds one, with the arguments it has.

 `build` takes no argument of its own: a bake's definition cannot be told a network mode,
 which is the property these cases rest on.
 */
const BAKE_DEFINITIONS = [
  {
    build: function buildLinuxTemplateDefinition() {
      return linuxTemplateDefinition({
        diskPath: DISK_PATH,
        name: BAKE_NAME,
        seedIsoPath: SEED_ISO_PATH,
      },);
    },
    name: 'the Linux bake',
  },
  {
    build: function buildWindowsInstallTemplateDefinition() {
      return windowsInstallTemplateDefinition({
        autounattendIsoPath: AUTOUNATTEND_ISO_PATH,
        diskPath: DISK_PATH,
        name: BAKE_NAME,
        virtioWinIsoPath: VIRTIO_WIN_ISO_PATH,
        windowsIsoPath: WINDOWS_ISO_PATH,
      },);
    },
    name: 'the Windows install bake',
  },
  {
    build: function buildWindowsDevToolsTemplateDefinition() {
      return windowsDevToolsTemplateDefinition({ diskPath: DISK_PATH, name: BAKE_NAME, },);
    },
    name: 'the Windows dev tools layer bake',
  },
  {
    build: function buildWindowsVirtioBindTemplateDefinition() {
      return windowsVirtioBindTemplateDefinition({
        bindDiskPath: BIND_DISK_PATH,
        diskPath: DISK_PATH,
        name: BAKE_NAME,
      },);
    },
    name: 'the Windows VirtIO driver-binding pass',
  },
  {
    build: function buildWindowsVirtioVerifyTemplateDefinition() {
      return windowsVirtioVerifyTemplateDefinition({ diskPath: DISK_PATH, name: BAKE_NAME, },);
    },
    name: 'the Windows VirtIO verification pass',
  },
] as const;

/**
 Parameters a function declares, when it takes none: the count `Function.length` reads for a
 function whose declaration asks for nothing.
 */
const NO_PARAMETERS = 0;

/**
 Counts the non-overlapping occurrences of one text inside another.
 
 @param haystack - text to search
 
 @param needle - text to count
 
 @returns number of occurrences
 */
function countOf(haystack: string, needle: string,): number {
  return haystack.split(needle,).length - 1;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the definition a bake writes',
      children: [
        ...BAKE_DEFINITIONS.map(function mapDefinition(definition,) {
          return it({
            name: `${definition.name} gives its machine the user-mode network device`,
            fn: async () => {
              /**
               The definition under test, built the way that bake builds it.
               */
              const xml = definition.build();

              expect(countOf(xml, INTERFACE_ELEMENT,),).toBe(1,);
              expect(xml,).toContain(USER_MODE_INTERFACE,);
            },
          },);
        },),

        //region The control the cases above rest on

        it({
          name: 'loses the device when a definition is built with the mode only a create or a run can name',
          fn: async () => {
            /**
             The same kind of definition, built with the mode `--network none` names: what a
             guest a create or a run defines gets, and never a bake.
             */
            const xml = domainXml({
              diskPath: DISK_PATH,
              name: 'dev',
              network: 'none',
            },);

            expect(countOf(xml, INTERFACE_ELEMENT,),).toBe(0,);
          },
        },),

        //endregion The control the cases above rest on
      ],
    },),

    describe({
      name: 'the network mode that cannot reach a bake',
      children: [
        it({
          name: 'is no argument of any bake definition, so no word can leave the device out',
          fn: async () => {
            expectTypeOf<Parameters<typeof linuxTemplateDefinition>[0]>().not.toHaveProperty('network',);
            expectTypeOf<Parameters<typeof windowsInstallTemplateDefinition>[0]>()
              .not.toHaveProperty('network',);
            expectTypeOf<Parameters<typeof windowsVirtioBindTemplateDefinition>[0]>()
              .not.toHaveProperty('network',);
            expectTypeOf<Parameters<typeof windowsVirtioVerifyTemplateDefinition>[0]>()
              .not.toHaveProperty('network',);
          },
        },),
        it({
          name: 'is no argument of the command that bakes the templates, which takes only the renewal option',
          fn: async () => {
            // `update` takes its template list from the registry alone, so the number of
            // parameters it declares is the count of words a caller can give a bake.
            expect(update.length,).toBe(NO_PARAMETERS,);
            // The number above counts a required parameter only, so the declaration is read
            // too: an update taking a network mode optionally would show it here.
            expectTypeOf<NonNullable<Parameters<typeof update>[0]>>().not.toHaveProperty('network',);
            expectTypeOf<NonNullable<Parameters<typeof update>[0]>>().toHaveProperty('onlyWhatChanged',);
          },
        },),
      ],
    },),
  ],
},);
