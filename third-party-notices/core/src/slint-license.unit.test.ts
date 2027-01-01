/**
 Tests for the Slint crate discovery and license checks.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  findSlintCrates,
  SLINT_LICENSE_CHECKSUM,
} from '../dist/final/neutral/index.mjs';

/**
 Real vendored Slint license text, read from the music player's notices.
 */
const SLINT_PATH = new URL('../../../music-player/desktop-app/notices/slint-royalty-free-2.0.md', import.meta.url,);
/**
 Real text of that file.
 */
const SLINT_TEXT = await (await import('node:fs/promises',)).readFile(SLINT_PATH, 'utf8',);

/**
 Cargo-about output with one uncovered crate.
 */
const ABOUT_UNCOVERED = {
  licenses: [],
  crates: [{
    package: { name: 'slint', version: '1.19.1', manifest_path: '/crate/Cargo.toml', },
    license: 'LicenseRef-Slint-Royalty-free-2.0',
  },],
};

await describe({
  name: findSlintCrates.name,
  children: [
    it({
      name: 'finds the Slint crates cargo-about left without text',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-slint-',),);
        /**
         Folder of a stand-in Slint crate.
         */
        const crateFolder = join(directory.path, 'slint',);
        await writeFile(join(directory.path, 'placeholder',), '',);
        /**
         License file path inside the stand-in crate.
         */
        const licenseFile = join(crateFolder, 'LICENSES', 'LicenseRef-Slint-Royalty-free-2.0.md',);
        const { mkdir, } = await import('node:fs/promises',);
        await mkdir(join(crateFolder, 'LICENSES',), { recursive: true, },);
        await writeFile(licenseFile, SLINT_TEXT,);
        /**
         Found crate map.
         */
        const found = await findSlintCrates({
          about: {
            licenses: [],
            crates: [{
              package: { name: 'slint', version: '1.19.1', manifest_path: join(crateFolder, 'Cargo.toml',), },
              license: 'LicenseRef-Slint-Royalty-free-2.0',
            },],
          },
          coveredByAbout: new Set(),
          slintLicense: {
            id: 'LicenseRef-Slint-Royalty-free-2.0',
            name: 'Slint License',
            description: '',
            text: SLINT_TEXT,
            textPath: String(SLINT_PATH,),
          },
        },);
        expect(found.get('slint 1.19.1',),).toBe(licenseFile,);
        expect(SLINT_LICENSE_CHECKSUM,).toHaveLength(64,);
        expect(SLINT_LICENSE_CHECKSUM.split('',).every(function isHex(character: string,): boolean {
          return '0123456789abcdef'.includes(character,);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'rejects a crate cargo-about left uncovered that is not Slint',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await findSlintCrates({
            about: ABOUT_UNCOVERED,
            coveredByAbout: new Set(),
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('not a Slint crate; check about.toml',);
      },
    },),
    it({
      name: 'rejects a program with no Slint crate when it asks for one',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await findSlintCrates({
            about: { licenses: [], crates: [], },
            coveredByAbout: new Set(),
            slintLicense: {
              id: 'LicenseRef-Slint-Royalty-free-2.0',
              name: 'Slint License',
              description: '',
              text: SLINT_TEXT,
              textPath: String(SLINT_PATH,),
            },
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('No Slint crate found',);
      },
    },),
    it({
      name: 'rejects a vendored text that differs from the pinned checksum',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await findSlintCrates({
            about: ABOUT_UNCOVERED,
            coveredByAbout: new Set(),
            slintLicense: {
              id: 'LicenseRef-Slint-Royalty-free-2.0',
              name: 'Slint License',
              description: '',
              text: 'changed text',
              textPath: 'notices/slint.md',
            },
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('does not match the checksum recorded in this script',);
      },
    },),
    it({
      name: 'rejects a Slint crate whose own license file differs',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-slint-bad-',),);
        /**
         Folder of a stand-in Slint crate with a changed license.
         */
        const crateFolder = join(directory.path, 'slint',);
        const { mkdir, } = await import('node:fs/promises',);
        await mkdir(join(crateFolder, 'LICENSES',), { recursive: true, },);
        await writeFile(join(crateFolder, 'LICENSES', 'LicenseRef-Slint-Royalty-free-2.0.md',), 'changed',);
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await findSlintCrates({
            about: {
              licenses: [],
              crates: [{
                package: { name: 'slint', version: '1.19.1', manifest_path: join(crateFolder, 'Cargo.toml',), },
                license: '(GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0)',
              },],
            },
            coveredByAbout: new Set(),
            slintLicense: {
              id: 'LicenseRef-Slint-Royalty-free-2.0',
              name: 'Slint License',
              description: '',
              text: SLINT_TEXT,
              textPath: String(SLINT_PATH,),
            },
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('does not ship',);
      },
    },),
  ],
},);
