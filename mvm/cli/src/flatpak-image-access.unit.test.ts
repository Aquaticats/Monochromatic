/**
 Tests for what a Flatpak running libvirt and QEMU can see of mvm's images folder.

 A sandbox sees only the folders its permissions name, and the images folder moved
 into the account's cache folder, which is not one of them by default. Every case
 hands in a printer or a path of its own, so nothing here reads this machine's
 Flatpak installation.

 @module
 */

import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  flatpakFilesystemGrants,
  flatpakGrantReaches,
  sayWhenTheFlatpakCannotSeeTheImages,
} from '../dist/final/node/index.mjs';

/**
 The fixture home this test builds under the harness scratch root.
 */
await using homeDirectory = await mkdtempDisposable(join(scratchRoot(), 'mvm-flatpak-home-',),);

/**
 The fixture home path.
 */
const HOME = homeDirectory.path;

/**
 The images folder under the fixture home.
 */
const IMAGES_FOLDER = join(HOME, '.cache/mvm/images',);

await describe({
  name: '',
  children: [
    describe({
      name: flatpakFilesystemGrants.name,
      children: [
        it({
          name: 'reads the filesystems key of the printed metadata',
          fn: async () => {
            expect(flatpakFilesystemGrants({
              printed: [
                '[Application]',
                'name=org.virt_manager.virt-manager',
                '[Context]',
                'sockets=session-bus;',
                'filesystems=home;/mnt/disks;',
              ].join('\n',),
            },),).toEqual(['home', '/mnt/disks',],);
          },
        },),
        it({
          name: 'drops the access suffix each grant may carry',
          fn: async () => {
            expect(flatpakFilesystemGrants({
              printed: '[Context]\nfilesystems=/mnt/disks:ro;~/.cache/mvm:create;',
            },),).toEqual(['/mnt/disks', '~/.cache/mvm',],);
          },
        },),
        it({
          name: 'answers with nothing when the metadata names no filesystem',
          fn: async () => {
            expect(flatpakFilesystemGrants({ printed: '[Context]\nsockets=x11;', },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: flatpakGrantReaches.name,
      children: [
        it({
          name: 'holds the folder when the whole home directory was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'home',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'holds the folder when a path above it was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: '~/.cache/mvm',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not hold a folder whose name only starts the same',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: '~/.cache/mvmmaker',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reads a grant ending in a separator as the same folder',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: `${HOME}/.cache/mvm/`,
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not hold the folder when only the sandbox own cache was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'xdg-cache',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not hold the folder when only the host libraries were granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'host-os',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'holds every path of the host when the whole host was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'host',
              home: HOME,
              path: IMAGES_FOLDER,
            },),).toBe(true,);
          },
        },),
      ],
    },),

    describe({
      name: sayWhenTheFlatpakCannotSeeTheImages.name,
      children: [
        it({
          name: 'says nothing when a grant holds the images folder',
          fn: async () => {
            expect(await sayWhenTheFlatpakCannotSeeTheImages({
              home: HOME,
              imagesFolder: IMAGES_FOLDER,
              readPermissions: async function granted() {
                return '[Context]\nfilesystems=~/.cache/mvm;';
              },
            },),).toEqual([],);
          },
        },),
        it({
          name: 'names the folder and the command that grants it when no grant holds it',
          fn: async () => {
            /**
             What it said.
             */
            const said = await sayWhenTheFlatpakCannotSeeTheImages({
              home: HOME,
              imagesFolder: IMAGES_FOLDER,
              readPermissions: async function granted() {
                return '[Context]\nfilesystems=xdg-cache;';
              },
            },);
            expect(said,).toHaveLength(1,);
            expect(said[0],).toContain(IMAGES_FOLDER,);
            expect(said[0],).toContain(
              `flatpak override --user --filesystem=${IMAGES_FOLDER} org.virt_manager.virt-manager`,
            );
            expect(said[0],).toContain('`--filesystem=xdg-cache` does not do this',);
          },
        },),
        it({
          name: 'says nothing when the permissions could not be read',
          fn: async () => {
            expect(await sayWhenTheFlatpakCannotSeeTheImages({
              home: HOME,
              imagesFolder: IMAGES_FOLDER,
              readPermissions: async function refused() {
                throw new Error('flatpak is not installed',);
              },
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
