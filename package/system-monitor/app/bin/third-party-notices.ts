// The `notices` task of the system monitor runs it.
//
// It supplies Monochromatic System Monitor's own texts and calls the shared generator in
// `package/third-party-notices/core`, which runs cargo-about, checks every target's crates, adds the Slint
// section and writes target/THIRD-PARTY-LICENSES.txt. Decision: doc/decision/system-monitor-releases.md.
import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { parseArgs, } from 'node:util';

import {
  readTextFile,
  versionFromCargoToml,
  writeThirdPartyNotices,
} from '../../../third-party-notices/core/src/index.ts';

//region Arguments and paths
/**
 Parsed command-line options of the notices task.
 */
const { values: options, } = parseArgs({
  options: {
    output: { type: 'string', },
    crate: {
      type: 'string',
      default: '.',
    },
    features: {
      type: 'string',
      default: '',
    },
    'skip-fetch': {
      type: 'boolean',
      default: false,
    },
  },
},);
if (!options.output) throw new Error('--output names the notice file to write',);
/**
 Folder holding the app's Cargo.toml and about.toml.
 */
const crateDirectory = resolve(options.crate,);
/**
 Folder of this script, from which the app and repository paths are resolved.
 */
const scriptDirectory = import.meta.dirname;
/**
 Folder of the system monitor app package.
 */
const appDirectory = resolve(
  scriptDirectory,
  '..',
);
/**
 Repository root holding LICENSE and LICENSES.
 */
const repository = resolve(
  appDirectory,
  '..',
  '..',
  '..',
);
/**
 Notice file to write.
 */
const outputPath = resolve(options.output,);
//endregion

/**
 Version of the system monitor program.
 */
const programVersion = versionFromCargoToml(await readFile(
  join(
    appDirectory,
    'Cargo.toml',
  ),
  'utf8',
),);
/**
 Program license text shipped as the repository LICENSE.
 */
const projectLicense = await readTextFile({ path: join(
  repository,
  'LICENSE',
), },);
/**
 GPL text that supplements the LGPL.
 */
const gplText = await readTextFile({ path: join(
  repository,
  'LICENSES',
  'GPL-3.0-or-later.txt',
), },);
/**
 Slint license text vendored with the music player, shared by both Slint programs.
 */
const slintPath = join(
  repository,
  'package',
  'music-player',
  'desktop-app',
  'notices',
  'slint-royalty-free-2.0.md',
);
/**
 Raw text of the vendored Slint license, hashed by the shared generator.
 */
const slintText = await readFile(
  slintPath,
  'utf8',
);

/**
 License text that travels with Roboto Flex.
 */
const robotoFlexLicense = await readTextFile({ path: join(
  repository,
  'package',
  'font',
  'roboto-flex',
  'roboto-flex-license.txt',
), },);
/**
 License text that travels with Roboto Mono.
 */
const robotoMonoLicense = await readTextFile({ path: join(
  appDirectory,
  'font',
  'roboto-mono-license.txt',
), },);

await writeThirdPartyNotices({
  programName: 'Monochromatic System Monitor',
  programVersion,
  platforms: 'Linux',
  intro: [
    "This file lists the licenses of Monochromatic System Monitor and of every third-party component built into the program: the program's own license, the two typefaces it draws with, the Rust standard library, and every Rust crate (library) compiled into it.",
    '',
    `Monochromatic System Monitor is licensed under the GNU Lesser General Public License, version 3 or later. The program is built with the Slint user interface toolkit, which this project uses under the Slint Royalty-free Desktop, Mobile, and Web Applications License, version 2.0, one of the three licenses Slint offers. Its text, and the crates it covers, are in the Slint section below. The complete source code of each release is the repository tree at its tag (https://github.com/Aquaticats/Monochromatic, tag system-monitor-v${programVersion}), and the source of every crate below is published on crates.io under the name and version given.`,
    '',
    'One notice file covers the programs for both architectures, so it also names crates that only the other architecture contains.',
  ],
  projectLicenses: {
    heading: 'Monochromatic System Monitor: GNU Lesser General Public License, version 3 or later',
    entries: [
      {
        lines: [
          'Copyright (C) the Monochromatic authors.',
          '',
        ],
        text: projectLicense,
      },
      {
        heading: 'The GNU General Public License, version 3, which the license above supplements',
        text: gplText,
      },
    ],
  },
  extraNotices: [
    {
      heading: 'Typefaces built into the program',
      entries: [
        {
          heading: 'Roboto Flex (package/font/roboto-flex/android-res/font/roboto_flex.ttf), SIL Open Font License 1.1',
          text: robotoFlexLicense,
        },
        {
          heading: 'Roboto Mono (font/roboto-mono-variable.ttf), SIL Open Font License 1.1',
          text: robotoMonoLicense,
        },
      ],
    },
  ],
  slintLicense: {
    id: 'LicenseRef-Slint-Royalty-free-2.0',
    name: 'Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0',
    description: 'The program uses Slint under the license below (SPDX identifier LicenseRef-Slint-Royalty-free-2.0), one of the three licenses its crates offer. The release notes show the Slint attribution badge on the page where the program can be downloaded. The crates it covers, each of which ships this exact text as LICENSES/LicenseRef-Slint-Royalty-free-2.0.md:',
    text: slintText,
    textPath: slintPath,
  },
  crateDirectory,
  outputPath,
  ...(options.features ? { features: options.features, } : {}),
  skipFetch: options['skip-fetch'],
},);
