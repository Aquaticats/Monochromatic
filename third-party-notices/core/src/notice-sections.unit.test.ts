/**
 Tests for the shared notice section renderers.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  crateKey,
  newline,
  renderCratesSection,
  renderNoticeSection,
  renderRustStandardLibrarySection,
  renderSlintSection,
  renderTitleSection,
} from '../dist/final/neutral/index.mjs';

/**
 A small cargo-about output with two license texts.
 */
const ABOUT = {
  licenses: [
    {
      id: 'MIT',
      name: 'MIT License',
      text: 'MIT text',
      used_by: [{ crate: { name: 'b', version: '1.0.0', }, },],
    },
    {
      id: 'Apache-2.0',
      name: 'Apache License 2.0',
      text: 'Apache text',
      source_path: '/registry/src/example-1.0.0/LICENSE-APACHE',
      used_by: [{ crate: { name: 'a', version: '2.0.0', }, },],
    },
  ],
  crates: [],
};

await describe({
  name: renderTitleSection.name,
  children: [
    it({
      name: 'prints the title and intro paragraphs',
      fn: async () => {
        /**
         Rendered title section.
         */
        const text = renderTitleSection({
          title: 'Program 1.0 for Linux: license notices',
          intro: ['First.', '', 'Second.',],
        },);
        expect(text,).toBe(`${'='.repeat(40,)}${newline}Program 1.0 for Linux: license notices${newline}${'='.repeat(40,)}${newline}${newline}First.${newline}${newline}Second.${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: renderNoticeSection.name,
  children: [
    it({
      name: 'prints each heading, lines and license text in order',
      fn: async () => {
        /**
         Rendered section.
         */
        const text = renderNoticeSection({
          section: {
            heading: 'Assets',
            entries: [
              { heading: 'Font', lines: ['Made by someone.', ''], text: 'Font text', },
              { lines: ['Only a note.', ''], },
              { text: 'No heading text', },
            ],
          },
        },);
        expect(text,).toContain(`Assets${newline}${'='.repeat(40,)}`,);
        expect(text,).toContain(`Font${newline}${'-'.repeat(40,)}`,);
        expect(text,).toContain(`Made by someone.${newline}${newline}Font text${newline}${newline}`,);
        expect(text,).toContain(`Only a note.${newline}${newline}No heading text${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: renderSlintSection.name,
  children: [
    it({
      name: 'sorts the crates and prints the license text',
      fn: async () => {
        /**
         Rendered Slint section.
         */
        const text = renderSlintSection({
          slintLicense: {
            id: 'LicenseRef-Slint-Royalty-free-2.0',
            name: 'Slint License',
            description: 'Slint description.',
            text: 'Slint text\r\n',
            textPath: 'notices/slint.md',
          },
          crateKeys: ['slint 1.19.1', 'i-slint-core 1.19.1',],
        },);
        expect(text,).toContain('Slint (2 crates): Slint License',);
        expect(text.indexOf('i-slint-core 1.19.1',),).toBeLessThan(text.indexOf('slint 1.19.1',),);
        expect(text,).toContain('Text of LicenseRef-Slint-Royalty-free-2.0',);
        expect(text,).toContain(`Slint text${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: renderRustStandardLibrarySection.name,
  children: [
    it({
      name: 'names the toolchain and prints its notice',
      fn: async () => {
        /**
         Rendered standard-library section.
         */
        const text = renderRustStandardLibrarySection({
          rustcVersion: 'rustc 1.90.0',
          noticeText: 'Rust notice',
        },);
        expect(text,).toContain('Compiled into the program from rustc 1.90.0.',);
        expect(text,).toContain(`Rust notice${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: crateKey.name,
  children: [
    it({
      name: 'joins name and version with one space',
      fn: async () => {
        expect(crateKey({ name: 'serde', version: '1.0.0', },),).toBe('serde 1.0.0',);
      },
    },),
  ],
},);

await describe({
  name: renderCratesSection.name,
  children: [
    it({
      name: 'groups crates by license and names the accepted list',
      fn: async () => {
        /**
         Rendered crates section.
         */
        const text = renderCratesSection({
          about: {
            ...ABOUT,
            licenses: [
              ...ABOUT.licenses,
              {
                id: 'MIT',
                name: 'MIT License',
                text: 'MIT text two',
                used_by: [{ crate: { name: 'c', version: '3.0.0', }, },],
              },
            ],
          },
          accepted: ['MIT', 'Apache-2.0',],
          slintCrateKeys: [],
        },);
        expect(text,).toContain('Rust crates (3 crates, 3 license texts)',);
        expect(text,).toContain('first of these is the one listed: MIT, Apache-2.0.',);
        expect(text,).toContain('Text from the crate file example-1.0.0/LICENSE-APACHE',);
        expect(text,).toContain('Text: the standard text of this license (no crate file was recognized)',);
        expect(text.indexOf('Apache License 2.0',),).toBeLessThan(text.indexOf('MIT License (MIT): 1 crates',),);
      },
    },),
    it({
      name: 'names the Slint crates as covered above',
      fn: async () => {
        /**
         Rendered crates section with Slint crates.
         */
        const text = renderCratesSection({
          about: ABOUT,
          accepted: ['MIT',],
          slintCrateKeys: ['slint 1.19.1',],
        },);
        expect(text,).toContain('Rust crates (3 crates, 3 license texts)',);
        expect(text,).toContain('The 1 Slint crates are covered by the Slint section above',);
      },
    },),
  ],
},);
