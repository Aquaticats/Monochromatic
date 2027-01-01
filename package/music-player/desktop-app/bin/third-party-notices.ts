// The `notices` tasks of desktop-app and android-app run it.
//
// It supplies Music Player's own texts and sections and calls the shared generator in
// `package/third-party-notices/core`, which runs cargo-about, checks every target's crates, adds the Slint
// section and writes target/THIRD-PARTY-LICENSES.txt. Decision: doc/decision/music-player-third-party-licenses.md.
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
  type NoticeSection,
} from '../../../third-party-notices/core/src/index.ts';

//region Arguments and paths
/**
 Parsed command-line options of the notices task.
 */
const { values: options, } = parseArgs({
  options: {
    product: { type: 'string', },
    output: { type: 'string', },
    crate: {
      type: 'string',
      default: '.',
    },
    features: {
      type: 'string',
      default: '',
    },
    'android-libraries': { type: 'string', },
    'android-library-notices': { type: 'string', },
    'skip-fetch': {
      type: 'boolean',
      default: false,
    },
  },
},);
if ((options.product !== 'desktop') && (options.product !== 'android')) {
  throw new Error(`--product must be desktop or android, got ${JSON.stringify(options.product,)}`,);
}
if (!options.output) throw new Error('--output names the notice file to write',);
/**
 Path to licensee's artifacts report, when one was given.
 */
const androidLibrariesPath = options['android-libraries'] ?? '';
/**
 Path to the collected Android library NOTICE file, when one was given.
 */
const androidLibraryNoticesPath = options['android-library-notices'] ?? '';
if ((options.product === 'android')
  && (!(androidLibrariesPath && androidLibraryNoticesPath))) {
  throw new Error('--product android needs --android-libraries and --android-library-notices (the Gradle outputs)',);
}
if ((options.product !== 'android')
  && (androidLibrariesPath || androidLibraryNoticesPath)) {
  throw new Error('--android-libraries and --android-library-notices apply only to --product android',);
}
/**
 Folder holding the crate's Cargo.toml and about.toml.
 */
const crateDirectory = resolve(options.crate,);
/**
 Folder of this script, from which the package and repository paths are resolved.
 */
const scriptDirectory = import.meta.dirname;
/**
 Folder of the desktop player package.
 */
const musicPlayer = resolve(
  scriptDirectory,
  '..',
  '..',
);
/**
 Repository root holding LICENSE and LICENSES.
 */
const repository = resolve(
  musicPlayer,
  '..',
  '..',
);
/**
 Notice file to write.
 */
const outputPath = resolve(options.output,);
//endregion

//region Texts
/**
 Version of the desktop program, which the Android notice also names.
 */
const programVersion = versionFromCargoToml(await readFile(
  join(
    musicPlayer,
    'desktop-app',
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
 Apache License 2.0 text shared by the icons and the Android libraries.
 */
const apacheText = await readTextFile({ path: join(
  repository,
  'LICENSES',
  'Apache-2.0.txt',
), },);
/**
 Program license section printed before any bundled assets.
 */
const projectLicenses: NoticeSection = {
  heading: 'Music Player: GNU Lesser General Public License, version 3 or later',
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
};
//endregion

//region Product sections
/**
 Sections that come before the Slint section, shared by both products.
 */
const extraNotices: NoticeSection[] = [];

/**
 Local FFmpeg and AAC sources need explicit attribution.
 Cargo-about groups matching BSD texts and can omit the Opus authors.
 */
const decoderDirectory = join(repository, 'package', 'audio-decode', 'core-rust',);
/**
 File details retains a small set of MPL-licensed types and name tables under the release tag.
 */
const metadataDirectory = join(repository, 'package', 'audio-file-facts', 'core-rust',);
/**
 Both platforms need the license even after the upstream crates leave the dependency graph.
 */
const metadataEntries = await Promise.all([
  readTextFile({ path: join(metadataDirectory, 'NOTICE.md',), },),
  readTextFile({ path: join(metadataDirectory, 'LICENSES', 'MPL-2.0.txt',), },),
],);
extraNotices.push({
  heading: 'File details',
  entries: metadataEntries.map(function entry(text,) {
    return { text, };
  },),
},);
/**
 Source license texts for local adaptations and upstream notices that Cargo can group away.
 */
const decoderGrants = [
  ['Ogg bitstream support', 'oggdec-MIT.txt',],
  ['Opus decoder and original authors', 'opus1-BSD-3-Clause.txt',],
  ['Mata Network AAC, MP3 and Vorbis decoders', 'mata-network-Apache-2.0.txt',],
  ['MP3 math functions', 'rusty-mp3-libm.txt',],
  ['Vorbis setup data', 'rusty-vorbis-NOTICE.txt',],
] as const;
/**
 Both product notices carry the same complete decoder attribution.
 */
const decoderEntries = await Promise.all(decoderGrants.map(async function readGrant([heading, filename,],) {
  const path = join(decoderDirectory, 'LICENSES', filename,);
  return { heading, text: await readTextFile({ path, },), };
},),);
extraNotices.push({
  heading: 'Audio decoding',
  entries: [
    { text: await readTextFile({ path: join(decoderDirectory, 'NOTICE.md',), },), },
    ...decoderEntries,
  ],
},);
if (options.product === 'desktop') {
  /**
   Roboto Flex license text, shared with the Android app and the system monitor.
   */
  const robotoFlexLicense = await readTextFile({ path: join(
    repository,
    'package',
    'font',
    'roboto-flex',
    'roboto-flex-license.txt',
  ), },);
  /**
   Slint license text vendored beside the desktop player.
   */
  const slintPath = join(
    musicPlayer,
    'desktop-app',
    'notices',
    'slint-royalty-free-2.0.md',
  );
  /**
   Raw text of that vendored Slint license, hashed by the shared generator.
   */
  const slintText = await readFile(
    slintPath,
    'utf8',
  );
  /**
   MinGW runtime license text.
   */
  const mingwText = await readTextFile({ path: join(
    musicPlayer,
    'desktop-app',
    'notices',
    'mingw-w64-runtime.txt',
  ), },);
  /**
   winpthreads license text.
   */
  const winpthreadsText = await readTextFile({ path: join(
    musicPlayer,
    'desktop-app',
    'notices',
    'winpthreads.txt',
  ), },);
  extraNotices.push(
    {
      heading: 'Assets drawn by the program',
      entries: [
        {
          heading: 'Roboto Flex (package/font/roboto-flex/android-res/font/roboto_flex.ttf), SIL Open Font License 1.1',
          text: robotoFlexLicense,
        },
        {
          heading: 'Material Symbols icons, Apache License 2.0',
          lines: [
            'The icons queue_music, play_circle, autoplay, check, close and license (Outlined style, weight 400, grade 0, optical size 24) come from https://github.com/google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4, published by Google under the Apache License, Version 2.0. The program embeds their outlines as vector path data, with each outline moved onto a 24 by 24 grid.',
            '',
          ],
          text: apacheText,
        },
      ],
    },
    {
      heading: 'MinGW-w64 runtime (in the Windows x64 program built with MinGW-w64 only)',
      afterRustStandardLibrary: true,
      entries: [
        {
          lines: [
            'The windows-x64-gnu program is linked with the MinGW-w64 C runtime startup code and libraries, which are linked into it statically. The GCC support library (libgcc) linked with it is covered by the GCC Runtime Library Exception, which asks for no notice.',
            '',
          ],
        },
        {
          heading: 'MinGW-w64 runtime (mingw-w64 13.0.0, file COPYING)',
          text: mingwText,
        },
        {
          heading: 'winpthreads (mingw-w64-libraries/winpthreads/COPYING)',
          text: winpthreadsText,
        },
      ],
    },
  );
  await writeThirdPartyNotices({
    programName: 'Music Player',
    programVersion,
    platforms: 'Windows, macOS and Linux',
    intro: [
      "This file lists the licenses of Music Player and of every third-party component built into the program: the program's own license, the typeface and icons it draws with, the Rust standard library, and every Rust crate (library) compiled into it. `music-player --licenses` prints the same text.",
      '',
      `Music Player is licensed under the GNU Lesser General Public License, version 3 or later. The program is built with the Slint user interface toolkit, which this project uses under the Slint Royalty-free Desktop, Mobile, and Web Applications License, version 2.0, one of the three licenses Slint offers. Its text, and the crates it covers, are in the Slint section below; the Licenses page in Settings shows the "Made with Slint" widget that license asks for. The complete source code of each release is the repository tree at its tag (https://github.com/Aquaticats/Monochromatic, tag music-player-v${programVersion}), including the locally adapted audio crates. The desktop player takes its Slint crates from the fork https://github.com/Aquaticat/slint (D218), its AccessKit crates from https://github.com/Aquaticat/accesskit (D218), and the glutin crates its OpenGL backend uses from https://github.com/slint-ui/glutin, all at the revisions its Cargo.lock names. The File details notice identifies the files adapted from https://github.com/Aquaticat/Symphonia (D195). The remaining registry crates are published on crates.io under the names and versions listed.`,
      '',
      "One notice file covers the programs for every platform, so it also names crates that only another platform's program contains.",
    ],
    projectLicenses,
    extraNotices,
    slintLicense: {
      id: 'LicenseRef-Slint-Royalty-free-2.0',
      name: 'Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0',
      description: 'The desktop programs use Slint under the license below (SPDX identifier LicenseRef-Slint-Royalty-free-2.0), one of the three licenses its crates offer. Section 2 asks the Application to display the AboutSlint widget in an About screen or dialog; the Licenses page of Settings does that. The crates it covers, each of which ships this exact text as LICENSES/LicenseRef-Slint-Royalty-free-2.0.md:',
      text: slintText,
      textPath: slintPath,
    },
    crateDirectory,
    outputPath,
    ...(options.features ? { features: options.features, } : {}),
    skipFetch: options['skip-fetch'],
  },);
}
else {
  /**
   SIL Open Font License 1.1 text that travels with the shared Roboto Flex file the Android app draws with (D218).
   */
  const robotoFlexLicense = await readTextFile({ path: join(
    repository,
    'package',
    'font',
    'roboto-flex',
    'roboto-flex-license.txt',
  ), },);
  extraNotices.push({
    heading: 'Assets drawn by the program',
    entries: [{
      heading: 'Roboto Flex (package/font/roboto-flex/android-res/font/roboto_flex.ttf), SIL Open Font License 1.1',
      text: robotoFlexLicense,
    }, {
      heading: 'Material Symbols icons, Apache License 2.0',
      lines: [
        'The icons queue_music, play_circle, autoplay, license, check and close (Outlined style, weight 400, grade 0, optical size 24) come from https://github.com/google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4, published by Google under the Apache License, Version 2.0. The program embeds their outlines as vector path data, with each outline moved onto a 24 by 24 grid.',
        '',
      ],
      text: apacheText,
    },],
  },);
  await writeThirdPartyNotices({
    programName: 'Music Player',
    programVersion,
    platforms: 'Android',
    intro: [
      "This file lists the licenses of Music Player for Android and of every third-party component built into the app: the app's own license, the typeface and icons it draws, the Android libraries it includes, the Rust standard library and every Rust crate (library) compiled into its native library (libmusicplayer_native.so). The app carries the same text as assets/THIRD-PARTY-LICENSES.txt inside the APK.",
      '',
      `Music Player is licensed under the GNU Lesser General Public License, version 3 or later. The complete source code of each release is the repository tree at its tag (https://github.com/Aquaticats/Monochromatic, tag music-player-v${programVersion}), including the locally adapted audio crates. The File details notice identifies the files adapted from https://github.com/Aquaticat/Symphonia (D195). UniFFI comes from https://github.com/mozilla/uniffi-rs. The remaining registry crates are published on crates.io. Android libraries are available from Google's Maven repository and Maven Central under the coordinates given.`,
    ],
    projectLicenses,
    extraNotices,
    androidLibraries: {
      artifactsPath: resolve(androidLibrariesPath,),
      noticesPath: resolve(androidLibraryNoticesPath,),
      licenseTexts: { 'Apache-2.0': apacheText, },
    },
    crateDirectory,
    outputPath,
    ...(options.features ? { features: options.features, } : {}),
    skipFetch: options['skip-fetch'],
  },);
}
//endregion
