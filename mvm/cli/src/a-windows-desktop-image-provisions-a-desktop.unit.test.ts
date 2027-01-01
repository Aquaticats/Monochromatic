/**
 The Windows Server 2025 Desktop Experience image sits beside the Server Core
 image, shares its evaluation ISO, names its own template and disk size, and
 adds the unattended settings a desktop guest needs: no Server Manager at logon,
 the built-in Administrator with the filtered token, an ordinary local user, no
 lock screen or screen saver, and no display sleep.

 Every case reads the built package only; no machine, ISO or disk is created.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createAutounattendIso,
  generateAutounattend,
  guestAllocation,
  guestOfImage,
  IMAGES,
  sizes,
  type WindowsImageSpec,
  WINDOWS_DESKTOP_AUTOLOGON_COUNT,
  WINDOWS_DESKTOP_USER_NAME,
  WINDOWS_PLAIN_IMAGES,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The Server Core Windows image the desktop image stands beside.

 @returns the Server Core spec

 @throws Error when the registry no longer holds the Core Windows image
 */
function coreWindows(): WindowsImageSpec {
  /**
   Registry entry as a possibly absent lookup returned it.
   */
  const spec = IMAGES.windows;
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the registry holds no Windows Server Core image any more',);
  return spec;
}

/**
 The Desktop Experience Windows image.

 @returns the desktop spec

 @throws Error when the registry no longer holds the desktop Windows image
 */
function desktopWindows(): WindowsImageSpec {
  /**
   Registry entry as a possibly absent lookup returned it.
   */
  const spec = IMAGES['windows-desktop'];
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the registry holds no Windows desktop image any more',);
  return spec;
}

/**
 Texts that belong only to the desktop answer file, so the Core case can show
 they are absent from the Server Core one and the desktop case can show they are
 present in the desktop one.
 */
const DESKTOP_ONLY_TEXTS = [
  'Microsoft-Windows-Deployment',
  '<RunSynchronous>',
  'DoNotOpenServerManagerAtLogon',
  'FilterAdministratorToken',
  'InactivityTimeoutSecs',
  'NoLockScreen',
  'ScreenSaveActive',
  'ScreenSaveTimeOut',
  'ScreenSaverIsSecure',
  'monitor-timeout-ac 0',
  'standby-timeout-ac 0',
  'hibernate-timeout-ac 0',
  'powercfg /h off',
  '<LocalAccounts>',
  `<Name>${WINDOWS_DESKTOP_USER_NAME}</Name>`,
  '<Group>Users</Group>',
  '<Description>Ordinary desktop user</Description>',
  `<LogonCount>${String(WINDOWS_DESKTOP_AUTOLOGON_COUNT,)}</LogonCount>`,
] as const;

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the windows-desktop registry entry',
      children: [
        it({
          name: 'sits beside windows with WIM image 2, its own dev-tools template and the same evaluation ISO',
          fn: async () => {
            /**
             The desktop registry entry.
             */
            const desktop = desktopWindows();
            /**
             The Server Core registry entry it stands beside.
             */
            const core = coreWindows();

            expect(desktop.imageIndex,).toBe(2,);
            expect(desktop.desktopExperience,).toBe(true,);
            expect(desktop.templateFileName,).toBe('template-windows-desktop-dev-tools.qcow2',);
            expect(desktop.plainImageName,).toBe('windows-desktop-plain',);
            expect(desktop.devToolsLayer,).toBe(true,);
            expect(desktop.templateNameCarriesDigest,).toBe(true,);
            expect(desktop.diskSize,).toBe('64G',);
            expect(desktop.fileName,).toBe(core.fileName,);
            expect(desktop.url,).toBe(core.url,);
            expect(desktop.integrity,).toEqual(core.integrity,);
            expect(desktop.osFamily,).toBe('windows',);
            expect(desktop.defaultUser,).toBe('Administrator',);
            expect(desktop.shell,).toBe('powershell.exe',);
            /**
             The plain desktop entry whose template the layer stands on.
             */
            const plain = WINDOWS_PLAIN_IMAGES['windows-desktop-plain'];
            expect(plain,).toBeDefined();
            if ((plain !== undefined) && (plain.osFamily === 'windows')) {
              expect(plain.templateFileName,).toBe('template-windows-desktop.qcow2',);
              expect(plain.desktopExperience,).toBe(true,);
              expect(plain.diskSize,).toBe('64G',);
              expect(plain.devToolsLayer,).toBeUndefined();
            }
          },
        },),
        it({
          name: 'leaves the Server Core image on WIM image 1 with its own dev-tools template and 40G disk',
          fn: async () => {
            /**
             The Server Core registry entry.
             */
            const core = coreWindows();

            expect(core.imageIndex,).toBe(1,);
            expect(core.templateFileName,).toBe('template-windows-dev-tools.qcow2',);
            expect(core.plainImageName,).toBe('windows-plain',);
            expect(core.devToolsLayer,).toBe(true,);
            expect(core.desktopExperience,).toBeUndefined();
            expect(core.diskSize,).toBeUndefined();
            /**
             The plain Server Core entry whose template the layer stands on.
             */
            const plain = WINDOWS_PLAIN_IMAGES['windows-plain'];
            expect(plain,).toBeDefined();
            if ((plain !== undefined) && (plain.osFamily === 'windows')) {
              expect(plain.templateFileName,).toBe('template-windows.qcow2',);
              expect(plain.devToolsLayer,).toBeUndefined();
            }
            expect(guestAllocation({
              guest: guestOfImage({
                resolved: {
                  kind: 'registry',
                  spec: core,
                },
              },),
            },).diskSize,).toBe('40G',);
          },
        },),
      ],
    },),

    describe({
      name: 'the desktop guest allocation',
      children: [
        it({
          name: 'gives the desktop image a 64G disk and the same 8 GiB memory as a Windows guest',
          fn: async () => {
            /**
             What a create from the desktop image is allocated.
             */
            const allocation = guestAllocation({
              guest: guestOfImage({
                resolved: {
                  kind: 'registry',
                  spec: desktopWindows(),
                },
              },),
            },);

            expect(allocation,).toEqual({
              diskSize: '64G',
              memoryMiB: 8_192,
              vcpus: 4,
            },);
          },
        },),
        it({
          name: 'says the larger disk in the local size listing',
          fn: async () => {
            /**
             What a create of the desktop image would allocate.
             */
            const listing = await sizes({ image: 'windows-desktop', },);

            expect(listing.lines[1],).toContain('a 64G disk',);
          },
        },),
      ],
    },),

    describe({
      name: 'the Autounattend answer file',
      children: [
        it({
          name: 'leaves the Server Core answer file without any desktop-only setting',
          fn: async () => {
            /**
             Answer file for the Server Core edition.
             */
            const xml = generateAutounattend({
              hostname: 'template-setup',
              imageIndex: 1,
            },);

            for (const text of DESKTOP_ONLY_TEXTS) {
              expect(xml,).not.toContain(text,);
            }
            expect(xml,).toContain('<Value>1</Value>',);
            expect(xml,).toContain('<LogonCount>5</LogonCount>',);
          },
        },),
        it({
          name: 'adds the desktop settings and the ordinary user to the desktop answer file',
          fn: async () => {
            /**
             Answer file for the Desktop Experience edition.
             */
            const xml = generateAutounattend({
              desktopExperience: true,
              hostname: 'template-setup',
              imageIndex: 2,
            },);

            for (const text of DESKTOP_ONLY_TEXTS) {
              expect(xml,).toContain(text,);
            }
            expect(xml,).toContain('<Value>2</Value>',);
            expect(xml,).toContain('<Order>12</Order>',);
            expect(xml,).toContain('<Username>Administrator</Username>',);
          },
        },),
        it({
          name: 'writes a different ISO for the desktop image',
          fn: async () => {
            /**
             ISO for the Server Core edition.
             */
            const core = createAutounattendIso({
              hostname: 'template-setup',
              imageIndex: 1,
            },);
            /**
             ISO for the Desktop Experience edition.
             */
            const desktop = createAutounattendIso({
              desktopExperience: true,
              hostname: 'template-setup',
              imageIndex: 2,
            },);

            expect(core.length,).toBeGreaterThan(0,);
            expect(desktop.length,).toBeGreaterThan(0,);
            expect(desktop,).not.toEqual(core,);
          },
        },),
      ],
    },),
  ],
},);
