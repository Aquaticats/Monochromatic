/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// licenseTextsCheck for inspect-bundle.
import {
  readFile,
  stat
} from 'node:fs/promises';
import {
  hasProjectAuthorsCopyrightLine,
  mentionsCopyright
} from './copyright-lines.ts';
import { join } from 'node:path';
import { spawnProcess } from './async-child-process.ts';
import {
  demand,
  isFile,
  executable,
  listedGrammars,
  expectedFiles,
  notEmbedded,
  VALUE_MINUS_3,
  runtime,
  isDirectory,
  filesBelow,
  artifact,
  VALUE_64,
  BYTES_PER_KIBIBYTE,
  VALUE_600,
  VALUE_78
} from './inspect-bundle.setup.ts';
import type { Check } from './inspect-bundle.check-type.ts';

/**
 The license text check callback.
 */
export const licenseTextsCheck: Check = // The application's licenses, the font notices, Helix's license, and one notice per grammar, each embedded.
  async function valueCallback() {
    /**
     The expected value.
     */
    const expected: [
      string,
      string
    ][] = [
      [
        'LICENSES/LGPL-3.0-or-later.txt',
        'GNU LESSER GENERAL PUBLIC LICENSE'
      ],
      [
        'LICENSES/GPL-3.0-or-later.txt',
        'GNU GENERAL PUBLIC LICENSE'
      ],
      [
        'LICENSES/font/Inter-LICENSE.txt',
        'SIL OPEN FONT LICENSE'
      ],
      [
        'LICENSES/font/JetBrainsMono-OFL.txt',
        'SIL OPEN FONT LICENSE'
      ],
      [
        'runtime/Helix-LICENSE',
        'Mozilla Public License Version 2.0'
      ],
    ];
    /**
     The files value.
     */
    const files = new Map((await expectedFiles()));
/**
     The build input file behind an embedded path; a path the build does not list is as good as a missing file.
 
@param relative - The relative argument.
 
 @returns The inputFile result.
 */
    function inputFile(relative: string): string {
      /**
       The file value.
       */
      const file = files.get(relative);
      if (file === undefined) throw new Error(`${relative  } is missing from the build inputs`);
      return file;
    }
    for (const [relative, phrase] of expected) {
      demand({
        condition: files.has(relative) && (await isFile(inputFile(relative))),
        message: `${relative  } is missing from the build inputs`
      });
      demand({
        condition: (await readFile(
          inputFile(relative),
          'utf8'
        ))
          .includes(phrase),
        message: `${relative  } does not contain "${
           phrase
           }"`
      });
    }
    for (const relative of [
      'LICENSES/font/Inter-LICENSE.txt',
      'LICENSES/font/JetBrainsMono-OFL.txt'
    ]) {
      demand({
        condition: hasProjectAuthorsCopyrightLine((await readFile(
          inputFile(relative),
          'utf8'
        ))),
        message: `${relative  } lacks its copyright line`
      });
    }
    /**
     The anonymous value.
     */
    const { libraries } = (await listedGrammars());
    /**
     The notices value.
     */
    const notices: string[] = [];
    for (const library of libraries) {
      /**
       The name value.
       */
      const name = library.slice(
        0,
        VALUE_MINUS_3
      );
      /**
       The directory value.
       */
      const directory = join(
        runtime,
        'licenses',
        name
      );
      demand({
        condition: (await isDirectory(directory)),
        message: `runtime/licenses/${  name
           } is missing`
      });
      /**
       The texts value.
       */
      const directoryFiles = await filesBelow(directory);
      /**
       The sizes value.
       */
      const sizes = await Promise.all(directoryFiles.map(async function sizeOf(file) {
        return (await stat(join(
          directory,
          file
        ))).size;
      }));
      /**
       The texts value.
       */
      const texts = directoryFiles.filter(function nonEmpty(
        _file,
        index
      ) { return (sizes[index] ?? 0) > 0; });
      demand({
        condition: texts.length > 0,
        message: `runtime/licenses/${  name
           } holds no notice`
      });
      /**
       The copyright flags value.
       */
      const copyrightFlags = await Promise.all(texts.map(async function hasCopyright(file) {
        return mentionsCopyright((await readFile(
          join(
            directory,
            file
          ),
          'utf8'
        )));
      }));
      demand({
        condition: copyrightFlags.some(function anyCopyright(flag) { return flag; }),
        message: `runtime/licenses/${  name
           } holds no copyright notice`
      });
      // A REUSE-layout source keeps its copyright line only in source headers, which the runtime task extracts.
      if ((await isDirectory(join(
        directory,
        'LICENSES'
      )))) {
        /**
         The headers value.
         */
        const headers = join(
          directory,
          'REUSE-headers.txt'
        );
        demand({
          condition: (await isFile(headers))
            && (await readFile(
              headers,
              'utf8'
            ))
              .includes('Copyright'),
          message: `runtime/licenses/${  name
             } ships license texts without REUSE-headers.txt copyright lines`
        });
      }
      notices.push(...texts.map(function mapFile(file) {
        return `runtime/licenses/${  name
         }/${
         file}`;
      }));
    }
/**
     `--licenses` with an empty environment (no display, no home) prints every license and notice text in full:
     the files below LICENSES/ and runtime/licenses/, and every other embedded file named like a license.
 
@param relative - The relative argument.
 
 @returns The licenseNamed result.
 */
    function licenseNamed(relative: string): boolean {
      /**
       The name value.
       */
      const name = (relative.split('/')
        .at(-1)
        ?? '').toUpperCase();
      return name.includes('LICENSE') || name.includes('LICENCE')
        || name.startsWith('COPYING')
        || name.startsWith('NOTICE');
    }
/**
     The crate license list is printed entry by entry; the crate-licenses check reads those entries.
     */
    const listed = (await expectedFiles())
      .filter(function filterRelative([relative]) { return relative !== 'LICENSES/crates.json'; })
      .filter(function filterRelative([relative]) { return relative.startsWith('LICENSES/') || relative.startsWith('runtime/licenses/')
        || licenseNamed(relative); });
    /**
     The listing value.
     */
    const listing = (await spawnProcess(
      executable,
      ['--licenses'],
      {
        env: {},
        cwd: artifact,
        maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
          * BYTES_PER_KIBIBYTE,
        timeout: 60_000
      }
    ));
    demand({
      condition: !listing.error,
      message: `could not run ${
         executable
         } --licenses: ${
         listing.error
           ?.message}`
    });
    demand({
      condition: listing.status === 0,
      message: `${executable
         } --licenses exited with status ${
         listing.status
         }: ${
         listing.stderr
           .toString('utf8')
           .slice(
          0,
          VALUE_600
          )}`
    });
    demand({
      condition: listing.stderr
        .length
        === 0,
      message: `${executable
         } --licenses wrote to standard error: ${
         listing.stderr
           .toString('utf8')
           .slice(
          0,
          VALUE_600
          )}`
    });
    /**
     The printed value.
     */
    const printed = listing.stdout
      .toString('utf8');
    /**
     The headings value.
     */
    const headings = printed.split('\n')
      .filter(function filterLine(line) { return line.startsWith('Embedded as '); })
      .length;
    demand({
      condition: headings === listed.length,
      message: `--licenses printed ${  headings
         } texts, expected ${
         listed.length}`
    });
    /**
     The rule value.
     */
    const rule = '='.repeat(VALUE_78);
    /**
     The unprinted value.
     */
    const printFlags = await Promise.all(listed.map(async function isUnprinted([relative, file]) {
      return !printed.includes(`\nEmbedded as ${  relative
         }\n${
         rule
         }\n\n${
         (await readFile(
          file,
          'utf8'
        ))}`);
    }));
    /**
     The unprinted value.
     */
    const unprinted = listed.filter(function keepUnprinted(
      _entry,
      index
    ) { return printFlags[index] === true; });
    demand({
      condition: unprinted.length === 0,
      message: `--licenses does not print in full: ${
         unprinted.map(function mapRelative([relative]) { return relative; })
           .join(', ')}`
    });
    /**
     The missing value.
     */
    const missing = (await notEmbedded([
      ...expected.map(function mapRelative([relative]) { return relative; }),
      ...notices
    ]));
    demand({
      condition: missing.length === 0,
      message: `license texts not embedded byte for byte: ${  missing.join(', ')}`
    });
    return {
      texts: expected.length,
      grammarNotices: notices.length,
      listedByLicensesFlag: headings,
      listingBytes: listing.stdout
        .length
    };
  };
