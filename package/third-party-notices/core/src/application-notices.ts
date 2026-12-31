/**
 The command-line work a desktop package's `notices` task shares: reads its options, the repository license texts and
 the program version, and writes the notice file through
 {@link writeThirdPartyNotices}.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { parseArgs, } from 'node:util';

import { versionFromCargoToml, } from './about-config.ts';
import { readTextFile, } from './format.ts';
import { writeThirdPartyNotices, } from './generate.ts';
import type {
  NoticeSection,
  SlintLicense,
} from './types.ts';

/**
 Everything an application's `bin/third-party-notices.ts` supplies besides its command-line options.

 @example
 ```ts
 await writeApplicationNotices({ appDirectory: '/repo/package/app/app', programName: 'Program', intro: [], projectHeading: 'Program: license', });
 ```
 */
export type ApplicationNoticesOptions = {
  /**
   Folder holding the application's Cargo.toml and about.toml.
   */
  readonly appDirectory: string;
  /**
   Program name shown in the title and project license heading.
   */
  readonly programName: string;
  /**
   Paragraphs printed under the title before the program's own license, with `@VERSION@` where the program version goes.
   */
  readonly intro: readonly string[];
  /**
   Platforms named between the version and `: license notices`.
   */
  readonly platforms?: string;
  /**
   Heading of the program's own license section.
   */
  readonly projectHeading: string;
  /**
   Additional sections for bundled assets or runtimes.
   */
  readonly extraNotices?: readonly NoticeSection[];
  /**
   Vendored Slint license text when the program carries one separately from cargo-about's texts.
   */
  readonly slintLicense?: SlintLicense;
};

/**
 Parses the `notices` task options, reads the shared project texts and writes the notice file.

 @param appDirectory - Folder holding the application's Cargo.toml and about.toml

 @param programName - Program name shown in the title and project license heading

 @param intro - Paragraphs printed under the title, with `@VERSION@` where the program version goes

 @param platforms - Platforms named between the version and `: license notices`

 @param projectHeading - Heading of the program's own license section

 @param extraNotices - Additional sections for bundled assets or runtimes

 @param slintLicense - Vendored Slint license text when the program carries one separately from cargo-about's texts

 @throws When `--output` is missing or the generator, cargo-about or a license check fails

 @example
 ```ts
 await writeApplicationNotices({ appDirectory: resolve(import.meta.dirname, '..'), programName: 'Program', intro: [], projectHeading: 'Program: license', });
 ```
 */
export async function writeApplicationNotices({
  appDirectory: givenAppDirectory,
  programName,
  intro,
  platforms = 'Linux',
  projectHeading,
  extraNotices = [],
  slintLicense,
}: ApplicationNoticesOptions,): Promise<void> {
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
  if ((options.output === undefined) || (options.output === '')) {
    throw new Error('--output names the notice file to write',);
  }
  /**
   Folder holding the app's Cargo.toml and about.toml.
   */
  const appDirectory = resolve(givenAppDirectory,);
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
   Version of the program.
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
  await writeThirdPartyNotices({
    programName,
    programVersion,
    platforms,
    intro: intro.map(function withVersion(line: string,): string {
      return line
        .replaceAll(
        '@VERSION@',
        programVersion,
        );
    },),
    projectLicenses: {
      heading: projectHeading,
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
    extraNotices,
    ...(slintLicense === undefined ? {} : { slintLicense, }),
    crateDirectory: resolve(options.crate,),
    outputPath: resolve(options.output,),
    ...(options.features ? { features: options.features, } : {}),
    skipFetch: options['skip-fetch'],
  },);
}
