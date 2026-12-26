/**
 Tests for the complete notice file writer against stand-in cargo tools.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import { writeThirdPartyNotices, } from '../dist/final/neutral/index.mjs';

/**
 Real vendored Slint license text.
 */
const SLINT_TEXT = await readFile(new URL('../../../music-player/desktop-app/notices/slint-royalty-free-2.0.md', import.meta.url,), 'utf8',);

/**
 Writes a fixture file, making parents as needed.
 
 @param path - file to write
 
 @param contents - file text
 */
async function writeFixture(path: string, contents: string,): Promise<void> {
  const { dirname, } = await import('node:path',);
  await mkdir(dirname(path,), { recursive: true, },);
  await writeFile(path, contents,);
}

/**
 Writes an executable stand-in script.
 
 @param path - file to write
 
 @param contents - script text
 */
async function writeScript(path: string, contents: string,): Promise<void> {
  const { chmod, } = await import('node:fs/promises',);
  await writeFixture(path, contents,);
  await chmod(path, 0o755,);
}

/**
 Builds a fixture crate folder with stand-in cargo-about, cargo and rustc.
 
 @param root - temporary folder to build under
 
 @param treeLine - one crate line the stand-in cargo tree prints
 
 @param withStdNotice - whether the fixture sysroot ships COPYRIGHT-library.html
 
 @param withSlint - whether cargo-about lists an uncovered Slint crate
 
 @returns paths used by the test
 */
async function makeFixture(
  root: string,
  {
    treeLine = 'fake-crate v1.0.0',
    withStdNotice = true,
    withSlint = true,
  }: {
    readonly treeLine?: string;
    readonly withStdNotice?: boolean;
    readonly withSlint?: boolean;
  } = {},
): Promise<{
  readonly crateDirectory: string;
  readonly slintPath: string;
  readonly binDirectory: string;
  readonly outputPath: string;
}> {
  /**
   Crate folder holding Cargo.toml and about.toml.
   */
  const crateDirectory = join(root, 'crate',);
  await writeFixture(join(crateDirectory, 'Cargo.toml',), '[package]\nname = "fixture"\nversion = "1.2.3"\n',);
  await writeFixture(join(crateDirectory, 'about.toml',), 'targets = ["x86_64-unknown-linux-gnu"]\naccepted = ["MIT"]\n',);
  /**
   Stand-in Slint crate license file path.
   */
  const slintLicenseFile = join(root, 'slint', 'LICENSES', 'LicenseRef-Slint-Royalty-free-2.0.md',);
  await writeFixture(slintLicenseFile, SLINT_TEXT,);
  /**
   Slint manifest path cargo-about names.
   */
  const slintManifest = join(root, 'slint', 'Cargo.toml',);
  /**
   Folder holding the fake programs.
   */
  const binDirectory = join(root, 'bin',);
  /**
   Fake cargo-about output JSON.
   */
  const aboutJson = JSON.stringify({
    licenses: [{
      id: 'MIT',
      name: 'MIT License',
      text: 'MIT license text',
      used_by: [{ crate: { name: 'fake-crate', version: '1.0.0', }, },],
    },],
    crates: [
      { package: { name: 'fake-crate', version: '1.0.0', }, license: 'MIT', },
      ...(withSlint ? [{
        package: { name: 'slint', version: '1.19.1', manifest_path: slintManifest, },
        license: 'LicenseRef-Slint-Royalty-free-2.0',
      },] : []),
    ],
  },);
  await writeScript(
    join(binDirectory, 'cargo-about',),
    `#!/usr/bin/env node\nconst fs = require('node:fs');\nconst args = process.argv.slice(2);\nif (args.includes('--version')) { console.log('cargo-about 0.0.0'); process.exit(0); }\nconst out = args[args.indexOf('--output-file') + 1];\nfs.writeFileSync(out, ${JSON.stringify(aboutJson,)});\n`,
  );
  await writeScript(
    join(binDirectory, 'cargo',),
    `#!/usr/bin/env node\nconsole.log(${JSON.stringify(treeLine,)});\n`,
  );
  /**
   Sysroot folder holding the standard-library notice.
   */
  const sysroot = join(root, 'sysroot',);
  if (withStdNotice) {
    await writeFixture(join(sysroot, 'share', 'doc', 'rust', 'COPYRIGHT-library.html',), '<p>Rust notice.</p>\n',);
  }
  await writeScript(
    join(binDirectory, 'rustc',),
    `#!/usr/bin/env node\nconsole.log(process.argv[2] === '--print' ? ${JSON.stringify(sysroot,)} : 'rustc 1.90.0');\n`,
  );
  return {
    crateDirectory,
    slintPath: join(root, 'notices', 'slint.md',),
    binDirectory,
    outputPath: join(root, 'out', 'THIRD-PARTY-LICENSES.txt',),
  };
}

/**
 Environment with a fixture bin folder first on PATH.
 
 @param binDirectory - folder holding stand-in commands
 
 @returns disposable restoring PATH
 */
function pathWithFixture(binDirectory: string,): Disposable {
  return withEnvironmentVariables({
    changes: [{ name: 'PATH', value: `${binDirectory}:${process.env.PATH ?? ''}`, },],
  },);
}

await describe({
  name: writeThirdPartyNotices.name,
  concurrency: 1,
  children: [
    it({
      name: 'writes every section in order and removes temporary files',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-generate-',),);
        /**
         Fixture paths and stand-in programs.
         */
        const fixture = await makeFixture(directory.path,);
        await writeFixture(fixture.slintPath, SLINT_TEXT,);
        using _path = pathWithFixture(fixture.binDirectory,);
        await writeThirdPartyNotices({
          programName: 'Fixture Program',
          programVersion: '1.2.3',
          platforms: 'Linux',
          intro: ['Intro paragraph.',],
          projectLicenses: {
            heading: 'Fixture Program: license',
            entries: [{ lines: ['Copyright the authors.', '',], text: 'Own license text', },],
          },
          extraNotices: [
            {
              heading: 'Assets',
              entries: [{ heading: 'Font', text: 'Font text', },],
            },
            {
              heading: 'Runtime',
              afterRustStandardLibrary: true,
              entries: [{ text: 'Runtime text', },],
            },
          ],
          slintLicense: {
            id: 'LicenseRef-Slint-Royalty-free-2.0',
            name: 'Slint License',
            description: 'Slint description.',
            text: SLINT_TEXT,
            textPath: fixture.slintPath,
          },
          crateDirectory: fixture.crateDirectory,
          outputPath: fixture.outputPath,
          skipFetch: true,
        },);
        /**
         Written notice file text.
         */
        const text = await readFile(fixture.outputPath, 'utf8',);
        expect(text,).toContain('Fixture Program 1.2.3 for Linux: license notices',);
        expect(text,).toContain('Own license text',);
        expect(text,).toContain('Slint (1 crates): Slint License',);
        expect(text,).toContain('Compiled into the program from rustc 1.90.0.',);
        expect(text.indexOf('The Rust standard library',),).toBeLessThan(text.indexOf('Runtime',),);
        expect(text,).toContain('Rust crates (2 crates, 2 license texts)',);
        expect(text,).toContain('fake-crate 1.0.0',);
        expect(text,).toContain('slint 1.19.1',);
        expect(text,).toContain('MIT license text',);
        expect(text.endsWith('\n',),).toBe(true,);
        const { existsSync, } = await import('node:fs',);
        expect(existsSync(`${fixture.outputPath}.about.json`,),).toBe(false,);
        expect(existsSync(`${fixture.outputPath}.partial`,),).toBe(false,);
      },
    },),
    it({
      name: 'rejects a linked crate the notice does not cover',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-generate-tree-',),);
        /**
         Fixture whose cargo tree names an uncovered crate.
         */
        const fixture = await makeFixture(directory.path, { treeLine: 'uncovered v9.9.9', withSlint: false, },);
        using _path = pathWithFixture(fixture.binDirectory,);
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await writeThirdPartyNotices({
            programName: 'Fixture Program',
            programVersion: '1.2.3',
            platforms: 'Linux',
            intro: [],
            projectLicenses: { heading: 'License', entries: [], },
            extraNotices: [],
            crateDirectory: fixture.crateDirectory,
            outputPath: fixture.outputPath,
            skipFetch: true,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('links crates the notice does not cover: uncovered 9.9.9',);
      },
    },),
    it({
      name: 'rejects a toolchain without the standard-library notice',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-generate-std-',),);
        /**
         Fixture whose sysroot lacks COPYRIGHT-library.html.
         */
        const fixture = await makeFixture(directory.path, { withStdNotice: false, withSlint: false, },);
        using _path = pathWithFixture(fixture.binDirectory,);
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await writeThirdPartyNotices({
            programName: 'Fixture Program',
            programVersion: '1.2.3',
            platforms: 'Linux',
            intro: [],
            projectLicenses: { heading: 'License', entries: [], },
            extraNotices: [],
            crateDirectory: fixture.crateDirectory,
            outputPath: fixture.outputPath,
            skipFetch: true,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('has no',);
        expect(failure,).toContain('COPYRIGHT-library.html',);
      },
    },),
    it({
      name: 'rejects an empty Android artifact report',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-generate-android-',),);
        /**
         Fixture with an empty Android artifact report.
         */
        const fixture = await makeFixture(directory.path, { withSlint: false, },);
        /**
         Path to the empty report.
         */
        const artifactsPath = join(directory.path, 'artifacts.json',);
        await writeFixture(artifactsPath, '[]',);
        await writeFixture(join(directory.path, 'notices.txt',), '',);
        using _path = pathWithFixture(fixture.binDirectory,);
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await writeThirdPartyNotices({
            programName: 'Fixture Program',
            programVersion: '1.2.3',
            platforms: 'Android',
            intro: [],
            projectLicenses: { heading: 'License', entries: [], },
            extraNotices: [],
            androidLibraries: {
              artifactsPath,
              noticesPath: join(directory.path, 'notices.txt',),
              licenseTexts: { 'Apache-2.0': 'Apache text', },
            },
            crateDirectory: fixture.crateDirectory,
            outputPath: fixture.outputPath,
            skipFetch: true,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('No Android library in',);
      },
    },),
  ],
},);
