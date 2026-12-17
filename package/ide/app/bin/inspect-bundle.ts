#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Check one single application executable: the `bundle` task's output, or any copy of it.
// The checked file is only read. It is compared with the runtime directory it was built from, and its startup
// checks run copies of it, each alone in a folder below the private agent scratch root, hosted in the repository's
// nested compositor, on a one-file project whose language configures no server.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  chmod,
  copyFile,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  stat,
  utimes,
  writeFile
} from 'node:fs/promises';
import { createConnection } from 'node:net';
import { inflate as inflateCallback } from 'node:zlib';
import { promisify } from 'node:util';
import { homedir } from 'node:os';
import {
  join,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { namesApplicationVersion } from './application-version-line.ts';
import {
  compositor,
  demandCurrentCompositor,
  quietReply,
  silentFor,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import {
  hasProjectAuthorsCopyrightLine,
  mentionsCopyright
} from './copyright-lines.ts';
import { crateLicenseSections } from './crate-license-sections.ts';
import {
  whitespaceSeparatedTokens,
  withoutUsedByPrefix
} from './crate-license-listing.ts';
import { isGrammarLibraryName } from './grammar-library-name.ts';
import { isHexadecimalText } from './hexadecimal-text.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { loggedElapsedMicroseconds } from './logged-elapsed-time.ts';
import { preparedSyntaxSpanCount } from './prepared-syntax-record.ts';
import { registryCratesNamedIn } from './registry-crate-paths.ts';
import {
  isRuntimeCacheKeyFolderName,
  isRuntimeCacheLastUsedMarker
} from './runtime-cache-key.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_MINUS_3 value used by this script.
 */
const VALUE_MINUS_3 = -3;
/**
 The OWNER_EXECUTE_BIT value used by this script.
 */
const OWNER_EXECUTE_BIT = 0o100;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The ASCII_DELETE value used by this script.
 */
const ASCII_DELETE = 0x7F;
/**
 The ASCII_E value used by this script.
 */
const ASCII_E = 0x45;
/**
 The ASCII_L value used by this script.
 */
const ASCII_L = 0x4C;
/**
 The ASCII_F value used by this script.
 */
const ASCII_F = 0x46;
/**
 The VALUE_8 value used by this script.
 */
const VALUE_8 = 8;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_600 value used by this script.
 */
const VALUE_600 = 600;
/**
 The VALUE_78 value used by this script.
 */
const VALUE_78 = 78;
/**
 The VALUE_12 value used by this script.
 */
const VALUE_12 = 12;
/**
 The VALUE_61 value used by this script.
 */
const VALUE_61 = 61;
/**
 The VALUE_120_000 value used by this script.
 */
const VALUE_120_000 = 120_000;
/**
 The VALUE_60_000 value used by this script.
 */
const VALUE_60_000 = 60_000;
/**
 The VALUE_50 value used by this script.
 */
const VALUE_50 = 50;
/**
 The VALUE_240 value used by this script.
 */
const VALUE_240 = 240;
/**
 The VALUE_250 value used by this script.
 */
const VALUE_250 = 250;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;
/**
 The VALUE_2_000 value used by this script.
 */
const VALUE_2_000 = 2_000;
/**
 The VALUE_5_000 value used by this script.
 */
const VALUE_5_000 = 5_000;
/**
 The EXECUTABLE_FILE_MODE value used by this script.
 */
const EXECUTABLE_FILE_MODE = 0o755;
/**
 The VALUE_400 value used by this script.
 */
const VALUE_400 = 400;
/**
 The MILLISECONDS_PER_DAY value used by this script.
 */
const MILLISECONDS_PER_DAY = 86_400_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The names value.
 */
const names = [
  'inventory',
  'license-texts',
  'lone-copy-highlights',
  'later-start-reuses-cache',
  'damaged-cache-rebuilt',
  'shadowing-query-ignored',
  'concurrent-first-starts',
  'damaged-embedded-part-reported',
  'old-cache-folders-removed',
  'crate-licenses'
];
/**
 The only value.
 */
const only = process.env
  .usage_only ? new Set(process.env
    .usage_only
    .split(',')) : undefined;
for (const name of only ?? []) if (!names.includes(name)) throw new Error(`Unknown check name ${  name
   }; the checks are ${
   names.join(', ')}`);
/**
 The executable value.
 */
const executable = (await realpath(resolve(process.env
  .usage_file
  || 'dist/monochromatic-ide')));
/**
 The runtime value.
 */
const runtime = (await realpath(resolve(process.env
  .usage_runtime
  || 'target/release/runtime')));
/**
 The source value.
 */
const source = (await realpath(process.cwd()));
/**
 The notices task writes the crate license list and the linked-crates task the linked crate list beside the
 profile folders, so both sit two levels above the runtime directory.
 */
const targetDirectory = resolve(
  runtime,
  '..',
  '..'
);
/**
 The crate licenses file value.
 */
const crateLicensesFile = join(
  targetDirectory,
  'crate-licenses.json'
);
/**
 The linked crates file value.
 */
const linkedCratesFile = join(
  targetDirectory,
  'linked-crates.txt'
);
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The artifact value.
 */
const artifact = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-bundle-check-'
  ))),
));
console.log(`BUNDLE_CHECK_ARTIFACT=${  artifact}`);
console.log(`BUNDLE_CHECK_FILE=${  executable}`);
console.log(`BUNDLE_CHECK_RUNTIME=${  runtime}`);

/**
 A git commit id is 40 lowercase hexadecimal characters, which is the only shape a Helix revision takes.
 */
const helixRevisionLength = 40;
/**
 The demand function.
 */
function demand({
  condition,
  message
}: {
  readonly condition: unknown;
  readonly message: string | undefined
}): void { if (!condition) throw new Error(message); }
/**
 The isFile function.

 @param path - The path argument.

 @returns The isFile result.
 */
async function isFile(path: string): Promise< boolean > {
  try {
    return (await lstat(path))
      .isFile();
  } catch (error) { return false; }
}
/**
 The isDirectory function.

 @param path - The path argument.

 @returns The isDirectory result.
 */
async function isDirectory(path: string): Promise< boolean > {
  try {
    return (await lstat(path))
      .isDirectory();
  } catch (error) { return false; }
}
/**
 Every regular file below a directory, as paths relative to it, sorted.
 
@param directory - The directory argument.
 
 @returns The filesBelow result.
 */
async function filesBelow(directory: string): Promise< string[] > {
  return (await readdir(
    directory,
    {
      withFileTypes: true,
      recursive: true
    }
  ))
    .filter(function filterEntry(entry) { return entry.isFile(); })
    .map(function mapEntry(entry) { return join(
      entry.parentPath,
      entry.name
    )
      .slice(directory.length + 1); })
    .toSorted();
}
/**
 The grammar library names the manifest lists, validated the way the build script reads them.
 
 @returns The listedGrammars result.
 */
async function listedGrammars(): Promise< {
  readonly revision: unknown;
  readonly libraries: readonly string[]
} > {
  /**
   The manifest value.
   */
  const manifest = JSON.parse((await readFile(
    join(
      runtime,
      'manifest.json'
    ),
    'utf8'
  )));
  demand({
    condition: Array.isArray(manifest.grammars) && (manifest.grammars
      .length
      > 0),
    message: 'runtime/manifest.json lists no grammar'
  });
  for (const library of manifest.grammars) demand({
    condition: ((typeof library) === 'string') && isGrammarLibraryName(library),
    message: `runtime/manifest.json entry is not a grammar library name: ${  library}`
  });
  return {
    revision: manifest.helixRevision,
    libraries: manifest.grammars
  };
}
/**
 Every file the build script embeds, as [path in the embedded layout, file on disk]: the same list as build.rs.
 
 @returns The expectedFiles result.
 */
async function expectedFiles(): Promise<[
  string,
  string
][]> {
  /**
   The anonymous value.
   */
  const { libraries } = (await listedGrammars());
  /**
   The files value.
   */
  const files: [
    string,
    string
  ][] = [
    [
      'runtime/manifest.json',
      join(
        runtime,
        'manifest.json'
      )
    ],
    [
      'runtime/Helix-LICENSE',
      join(
        runtime,
        'Helix-LICENSE'
      )
    ]
  ];
  for (const relative of (await filesBelow(join(
    runtime,
    'queries'
  )))) files.push([
    `runtime/queries/${  relative}`,
    join(
      runtime,
      'queries',
      relative
    )
  ]);
  for (const library of libraries) {
    /**
     The name value.
     */
    const name = library.slice(
      0,
      VALUE_MINUS_3
    );
    files.push([
      `runtime/grammars/${  library}`,
      join(
        runtime,
        'grammars',
        library
      )
    ]);
    for (const relative of (await filesBelow(join(
      runtime,
      'licenses',
      name
    )))) files.push([
      `runtime/licenses/${  name
         }/${
         relative}`,
      join(
        runtime,
        'licenses',
        name,
        relative
      )
    ]);
  }
  for (const relative of (await filesBelow(join(
    source,
    'LICENSES'
  )))) files.push([
    `LICENSES/${  relative}`,
    join(
      source,
      'LICENSES',
      relative
    )
  ]);
  for (const notice of [
    'Inter-LICENSE.txt',
    'JetBrainsMono-OFL.txt'
  ]) files.push([
    `LICENSES/font/${  notice}`,
    join(
      source,
      'asset',
      'font',
      notice
    )
  ]);
  files.push([
    'LICENSES/crates.json',
    crateLicensesFile
  ]);
  return files;
}
/**
 The binary bytes value.
 */
let binaryBytes: Buffer | undefined;
/**
 The binary function.

 @returns The binary result.
 */
async function binary(): Promise< Buffer > {
  binaryBytes ??= (await readFile(executable));
  return binaryBytes;
}
/**
 The embedded paths whose bytes do not occur in the executable exactly as in the runtime directory.
 
@param paths - The paths argument.
 
 @returns The notEmbedded result.
 */
async function notEmbedded(paths: string[]): Promise<string[]> {
  /**
   The expected value.
   */
  const expected = new Map((await expectedFiles()));
  /**
   The missing flags value.
   */
  const missingFlags = await Promise.all(paths.map(async function isNotEmbedded(path) {
    /**
     The file value.
     */
    const file = expected.get(path);
    if (file === undefined) throw new Error(`No build input is expected for the embedded path ${  path}`);
    /**
     The bytes value.
     */
    const bytes = (await readFile(file));
    return (bytes.length > 0) && ((await binary()).indexOf(bytes) < 0);
  }));
  return paths.filter(function keepMissing(
    _path,
    index
  ) { return missingFlags[index] === true; });
}

/**
 One check returns the numbers it measured, or throws what was wrong.
 */
type Check = () => Promise<Record<string, unknown>>;
/**
 The checks value.
 */
const checks: Record<string, Check> = {
  // A regular ELF executable that carries every runtime file and license text byte for byte.
  inventory: async function inventoryValue() {
    demand({
      condition: (await isFile(executable)),
      message: `${executable  } is missing or not a regular file`
    });
    demand({
      condition: ((await lstat(executable))
        .mode
        & OWNER_EXECUTE_BIT) !== 0,
      message: `${executable  } is not executable`
    });
    demand({
      condition: (await binary())
        .subarray(
        0,
        VALUE_4
        )
        .equals(Buffer.from([
          ASCII_DELETE,
          ASCII_E,
          ASCII_L,
          ASCII_F
        ])),
      message: `${executable  } is not an ELF executable`
    });
    /**
     The anonymous value.
     */
    const {
      revision,
      libraries
    } = (await listedGrammars());
    demand({
      condition: ((typeof revision) === 'string') && isHexadecimalText({
        text: revision,
        length: helixRevisionLength
      }),
      message: 'runtime/manifest.json does not name the Helix revision'
    });
    /**
     The files value.
     */
    const files = (await expectedFiles());
    /**
     The missing value.
     */
    const missing = (await notEmbedded(files.map(function mapPath([path]) {
      return path; 
    })));
    demand({
      condition: missing.length === 0,
      message: `the executable does not embed ${
         missing.length
         } of ${
         files.length
         } runtime files byte for byte: ${
         missing.slice(
          0,
          VALUE_8
        )
           .join(', ')}`
    });
    /**
     The embedded bytes value.
     */
    const sizes = await Promise.all(files.map(async function sizeOf([, path]) {
      return (await stat(path)).size; 
    }));
    /**
     The embedded bytes value.
     */
    const embeddedBytes = sizes.reduce(
      function sumSizes(
        sum,
        size
      ) { return sum + size; },
      0
    );
    /**
     The highlight rules value.
     */
    const highlightRules = files.filter(function filterPath([path]) {
      return path.endsWith('/highlights.scm'); 
    })
      .length;
    return {
      size: (await stat(executable))
        .size,
      embeddedFiles: files.length,
      embeddedBytes,
      grammars: libraries.length,
      highlightRules,
      helixRevision: revision
    };
  },
  // The application's licenses, the font notices, Helix's license, and one notice per grammar, each embedded.
  'license-texts': async function valueCallback() {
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
  },
};

/**
 One nested-compositor session of an application copy on the disposable project.
 Returns the combined compositor and application output once `settled` accepts it, a screenshot, the time from
 start to the settled output, and what was wrong with the way the session ended, if anything: the caller judges
 the output first, so a damaged file is reported by its damage and not by a slow exit.
 Distinct colors among every 61st pixel of the compositor's RGBA PNG: a window not yet drawn is one flat color.
 
@param png - The png argument.
 
 @returns The sampledColors result.
 */
async function sampledColors(png: Buffer): Promise<number> {
  /**
   The chunks value.
   */
  const chunks: Buffer[] = [];
  for (let offset = VALUE_8; offset < png.length;) {
    /**
     The length value.
     */
    const length = png.readUInt32BE(offset);
    if (png.toString(
      'latin1',
      offset + VALUE_4,
      offset + VALUE_8
    ) === 'IDAT') chunks.push(png.subarray(
      offset + VALUE_8,
      offset + VALUE_8
        + length
    ));
    offset += VALUE_12 + length;
  }
  /**
   The width value.
   */
  const width = png.readUInt32BE(16);
  /**
   The rows value.
   */
  const rows = await promisify(inflateCallback)(Buffer.concat(chunks));
  /**
   The stride value.
   */
  const stride = 1 + (width
    * VALUE_4);
  /**
   The colors value.
   */
  const colors = new Set<number>();
  for (let row = 0; (row * stride)
    < rows.length; row++) {
    for (let column = row % VALUE_61; column < width; column += VALUE_61) colors.add(rows.readUInt32BE((row * stride)
      + 1
      + (column
        * VALUE_4)));
  }
  return colors.size;
}
/**
 The sweep function.

 @returns The sweep result.
 */
async function sweep({
  compositorProcess,
  application,
  project
}: {
  readonly compositorProcess: number | undefined;
  readonly application: string;
  readonly project: string
}): Promise<string[]> { return await sweepSessionLeftovers({
  compositorProcess,
  application,
  project
}); }
/**
 The unavailable value.
 */
const unavailable = 'highlighting unavailable; retaining readable source';
/**
 The settledOnSyntax function.

 @param text - The text argument.

 @returns The settledOnSyntax result.
 */
function settledOnSyntax(text: string): boolean {
  return (preparedSyntaxSpanCount(text) !== undefined) || text.includes(unavailable); 
}
/**
 `cache` and `config` may be shared between sessions; each session gets its own project and data folders.
 */
type SessionResult = {
  readonly output: string;
  readonly frame: string;
  readonly settledAfter: number;
  readonly ending: string | undefined
};
/**
 The session function.

 @returns The session result.
 */
async function session({
  name,
  application,
  cache,
  config,
  settled = settledOnSyntax
}: {
  readonly name: string;
  readonly application: string;
  readonly cache: string;
  readonly config: string;
  readonly settled?: (text: string) => boolean;
}): Promise<SessionResult> {
  demand({
    condition: process.env
      .WAYLAND_DISPLAY,
    message: 'a Wayland session is needed to host the nested compositor'
  });
  await demandCurrentCompositor();
  /**
   The directory value.
   */
  const directory = join(
    artifact,
    name
  );
  /**
   The project value.
   */
  const project = join(
    directory,
    'project'
  );
  for (const part of [
    'data',
    'project'
  ]) (await mkdir(
    join(
      directory,
      part
    ),
    { recursive: true }
  ));
  (await mkdir(
    cache,
    { recursive: true }
  ));
  (await mkdir(
    config,
    { recursive: true }
  ));
  // SQL has a bundled grammar and no configured language server, so nothing but the application starts.
  (await writeFile(
    join(
      project,
      'fixture.sql'
    ),
    [
      '-- A comment, a keyword, a string, and a number.',
      "select 'cat' as name, 42 as answer from pets where name = 'cat';",
      ''
    ].join('\n')
  ));
/**
   Nothing may point at the source tree: no runtime variable, no Cargo variable, private XDG homes.
   */
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    XDG_CONFIG_HOME: config,
    XDG_CACHE_HOME: cache,
    XDG_DATA_HOME: join(
      directory,
      'data'
    )
  };
  for (const key of [
    'HELIX_RUNTIME',
    'CARGO_MANIFEST_DIR',
    'SLINT_BACKEND',
    'SLINT_SCALE_FACTOR',
    'RUST_LOG'
  ]) {
    Reflect.deleteProperty(
      env,
      key
    );
  }
  /**
   The socket value.
   */
  const socket = join(
    directory,
    'control.sock'
  );
  /**
   The started value.
   */
  const started = performance.now();
/**
   RUST_LOG asks the application for the debug records these checks read (a build whose default level is lower
   shows them only through it); it is set for the application alone, because the compositor reads it too.
   */
  const hosted = [
    '/usr/bin/env',
    'RUST_LOG=ide_app=debug,monochromatic_ide=debug',
    application,
    project,
    '--file',
    'fixture.sql'
  ];
  /**
   The child value.
   */
  const child = spawn(
    compositor,
    [
      '--socket',
      socket,
      '--size',
      '1100x660',
      '--color-scheme',
      'dark',
      '--',
      ...hosted
    ],
    {
      cwd: '/',
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The chunks value.
   */
  const chunks: Buffer[] = [];
  child.stdout
    .on(
    'data',
    function chunkCallback(chunk) { chunks.push(chunk); }
    );
  child.stderr
    .on(
    'data',
    function chunkCallback(chunk) { chunks.push(chunk); }
    );
  /**
   The output value.
   
   @returns The output result.
   */
  function output() {
    return withoutColourSequences(Buffer.concat(chunks)
      .toString());
  }
  /**
   The exited value.
   */
  const exited = once(
    child,
    'exit'
  );
  /**
   The control value.
   
   @param line - The line argument.
   @returns The control result.
   */
  function control(line: string): Promise<string> {
    return new Promise(function resolveReplyCallback(
      _resolve,
      reject
    ) {
    /**
     The connection value.
     */
      const connection = createConnection(socket);
    /**
     The reply value.
     */
      let reply = '';
      connection.on(
        'error',
        reject
      );
    // A compositor that is going away may close the connection without a reply; that must not hang the check.
      connection.on(
        'close',
        function valueCallback() {  reject(new Error(`the compositor closed the control connection without replying to ${  line}`)); }
      );
      connection.on(
        'data',
        function chunkCallback(chunk) {
          reply += chunk.toString();
          if (reply.includes('\n')) {
            connection.end();
            _resolve(reply.trim());
          }
        }
      );
      connection.write(`${line  }\n`);
    });
  }
  /**
   The log value.
   */
  const log = join(
    directory,
    'session.log'
  );
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {

    // A failed session is asked to quit first and stopped by a signal only when that does not end it.
        if ((child.exitCode === null) && (child.signalCode === null)) {
/**
       A compositor already going away may close its socket instead of replying, so the reply is bounded too.
       */
          const asked = await Promise.race([
            quietReply(function valueCallback() { return control('quit'); }),
            silentFor(VALUE_2_000)
          ]);
      /**
       The force value.
       */
          const force = setTimeout(
            function valueCallback() { child.kill('SIGKILL'); },
            asked === 'ok' ? VALUE_5_000 : 0
          );
          await exited;
          clearTimeout(force);
        }
        (await writeFile(
          log,
          output()
        ));
    /**
     The left value.
     */
        const left = await sweep({
          compositorProcess: child.pid,
          application,
          project
        });
        if (left.length > 0) console.error(`Removed what the session left behind: ${  left.join('; ')}`);
  
      }
    };

/**
     The compositor's own start (its EGL setup) took 37 s at a host load of 77 on 2026-10-06, and it starts the
     application only after that; the application's 60 s count from the compositor's first control reply.
     */
    const compositorDeadline = performance.now() + VALUE_120_000;
    /**
     The failure value.
     */
    let failure: string | undefined;
    while (true) {
      try {
        if ((await control('ping')).startsWith('ok')) break;
        failure = 'the compositor answered its ping without ok';
      } catch (error) {
        // A compositor killed while it starts closes its socket instead of answering; the deadline names the wait.
        failure = Error.isError(error,) ? error.message : String(error);
      }
      demand({
        condition: (child.exitCode === null) && (child.signalCode === null),
        message: `the session ended early with status ${  child.exitCode
           }; see ${
           log}`
      });
      demand({
        condition: performance.now() < compositorDeadline,
        message: `the compositor did not answer its control socket within 120 s; see ${  log
           }${failure === undefined ? '' : `: ${  failure}`}`
      });
      await wait(100);
    }
    /**
     The deadline value.
     */
    const deadline = performance.now() + VALUE_60_000;
    while (!settled(output())) {
      demand({
        condition: (child.exitCode === null) && (child.signalCode === null),
        message: `the session ended early with status ${  child.exitCode
           }; see ${
           log}`
      });
      demand({
        condition: performance.now() < deadline,
        message: `the expected application output did not appear within 60 s of the compositor answering; see ${  log}`
      });
      await wait(VALUE_50);
    }
    /**
     The settled after value.
     */
    const settledAfter = Math.round(performance.now() - started);
/**
     A frame counts once the window is drawn (more than eight sampled colors) and two screenshots 250 ms apart
     are identical. The rows are filtered per line, but these screenshots use no filter, so pixels read directly.
     */
    const frame = join(
      directory,
      'frame.png'
    );
    /**
     The previous value.
     */
    let previous: Buffer | undefined;
    /**
     The colors value.
     */
    let colors = 0;
    for (let attempt = 0; attempt < VALUE_240; attempt++) {
      demand({
        condition: await control(`screenshot ${  frame}`) === 'ok',
        message: 'the compositor refused a screenshot'
      });
      /**
       The bytes value.
       */
      const bytes = (await readFile(frame));
      colors = await sampledColors(bytes);
      if ((colors > VALUE_8) && previous?.equals(bytes)) break;
      previous = bytes;
      await wait(VALUE_250);
    }
    demand({
      condition: colors > VALUE_8,
      message: `the window was not drawn within 60 s of the settled output; see ${  frame}`
    });
    demand({
      condition: await control('quit') === 'ok',
      message: 'the compositor refused quit'
    });
    /**
     The anonymous value.
     */
    const [code, signal] = await exited;
    /**
     The ending value.
     */
    let ending: string | undefined;
    // The compositor reports a client it had to kill as exit status 0, so the forced case is checked first.
    if (output()
      .includes('forcing shutdown')) ending = `the application did not exit within the compositor's 2 s after the close request and was stopped by force; see ${  log}`;
    else if ((code !== 0) || (signal !== null)) ending = `the session ended with status ${  code
       } and signal ${
       signal
       }; see ${
       log}`;
    else if (!output()
      .includes('hosted client exited with code 0')) ending = `the application did not exit with status 0; see ${  log}`;
    // The application's process may outlive the compositor's report by a moment; a real leftover outlives this wait.
    await wait(VALUE_300);
    /**
     The left value.
     */
    const left = await sweep({
      compositorProcess: child.pid,
      application,
      project
    });
    if ((ending === undefined) && (left.length > 0)) ending = `the session left behind: ${  left.join('; ')
       }; see ${
       log}`;
    return {
      output: output(),
      frame,
      settledAfter,
      ending
    };
  
  }
}
/**
 A copy of the executable alone in its own folder below the scratch root, so nothing can lie beside it.
 
@param name - The name argument.
 
 @returns The loneCopy result.
 */
async function loneCopy(name: string): Promise< string > {
  /**
   The directory value.
   */
  const directory = join(
    artifact,
    name
  );
  (await mkdir(directory));
  /**
   The copy value.
   */
  const copy = join(
    directory,
    'monochromatic-ide'
  );
  (await copyFile(
    executable,
    copy
  ));
  (await chmod(
    copy,
    EXECUTABLE_FILE_MODE
  ));
  demand({
    condition: !copy.startsWith(source + sep),
    message: 'the application copy must lie outside the source tree'
  });
  demand({
    condition: (await readdir(directory))
      .length
      === 1,
    message: 'the copy is not alone in its folder'
  });
  return copy;
}
/**
 The spansOf function.

 @returns The spansOf result.
 */
function spansOf({
  output,
  what
}: {
  readonly output: string;
  readonly what: string
}): number {
  demand({
    condition: !output.includes(unavailable),
    message: `${what
       } could not highlight: ${
       output.split('\n')
         .find(function findLine(line) { return line.includes(unavailable); })}`
  });
  /**
   The spans value.
   */
  const spans = preparedSyntaxSpanCount(output);
  if (spans === undefined) throw new Error(`${what  } printed no record of prepared syntax for fixture.sql`);
  demand({
    condition: spans > 0,
    message: `${what  } prepared no highlighted span for fixture.sql`
  });
  return spans;
}
/**
 The one cache folder of this executable's embedded runtime, below a cache home.
 
@param cache - The cache argument.
 
 @returns The keyFolder result.
 */
async function keyFolder(cache: string): Promise< string > {
  /**
   The root value.
   */
  const root = join(
    cache,
    'monochromatic-ide',
    'runtime'
  );
  demand({
    condition: (await isDirectory(root)),
    message: `no unpacked runtime below ${  root}`
  });
  /**
   The keys value.
   */
  const keys = (await readdir(root));
  /**
   The key value.
   */
  const key = keys[0];
  if ((keys.length !== 1) || (key === undefined)
    || (!isRuntimeCacheKeyFolderName(key))) throw new Error(`expected one runtime key folder below ${  root
       }, found ${
       JSON.stringify(keys)}`);
  return join(
    root,
    key
  );
}
/**
 The cachedSql function.

 @param cache - The cache argument.

 @returns The cachedSql result.
 */
async function cachedSql(cache: string): Promise<string> {
  return join(
    (await keyFolder(cache)),
    'grammars',
    'sql.so'
  );
}
/**
 The sqlLibrary function.

 @returns The sqlLibrary result.
 */
async function sqlLibrary(): Promise< Buffer > {
  return (await readFile(join(
    runtime,
    'grammars',
    'sql.so'
  )));
}
/**
 The partials function.

 @param cache - The cache argument.

 @returns The partials result.
 */
async function partials(cache: string): Promise< string[] > {
  return (await readdir(join(
    (await keyFolder(cache)),
    'grammars'
  )))
    .filter(function filterName(name) { return !name.endsWith('.so'); });
}
/**
 The microseconds the first line naming `phrase` states, or NaN when no line names it or none states a count.
 
 @returns The elapsed result.
 */
function elapsed({
  output,
  phrase
}: {
  readonly output: string;
  readonly phrase: string
}): number {
  /**
   The line value.
   */
  const line = output.split('\n')
    .find(function findCandidate(candidate) { return candidate.includes(phrase); });
  /**
   The microseconds value.
   */
  const microseconds = line === undefined ? undefined : loggedElapsedMicroseconds(line);
  return microseconds ?? Number.NaN;
}
/**
 The unpacked phrase value.
 */
const unpackedPhrase = 'language parser unpacked into the private cache';
/**
 The reused phrase value.
 */
const reusedPhrase = 'cached language parser matches the embedded one';
/**
 The rewritten phrase value.
 */
const rewrittenPhrase = 'cached language parser differs from the embedded one; writing it again';

// A lone copy reports its version with no environment at all, then highlights from what it carries, unpacking only
// the parser it needs into an empty private cache.
checks['lone-copy-highlights'] = async function valueCallback() {
  /**
   The application value.
   */
  const application = (await loneCopy('lone'));
  /**
   The version value.
   */
  const version = (await spawnProcess(
    application,
    ['--version'],
    {
      cwd: '/',
      env: {},
      encoding: 'utf8'
    }
  ));
  demand({
    condition: (version.status === 0) && namesApplicationVersion(version.stdout),
    message: `the copy did not report its version: ${  JSON.stringify([
      version.status,
      version.stdout,
      version.stderr
    ])}`
  });
  /**
   The cache value.
   */
  const cache = join(
    artifact,
    'lone-home',
    'cache'
  );
  /**
   The anonymous value.
   */
  const {
    output,
    frame,
    settledAfter,
    ending
  } = await session({
    name: 'lone-session',
    application,
    cache,
    config: join(
      artifact,
      'lone-home',
      'config'
    )
  });
  /**
   The spans value.
   */
  const spans = spansOf({
    output,
    what: 'the lone copy'
  });
  demand({
    condition: (await isFile((await cachedSql(cache))))
      && (await readFile((await cachedSql(cache))))
        .equals((await sqlLibrary())),
    message: 'the unpacked sql.so differs from the runtime it was built from'
  });
  demand({
    condition: (await partials(cache))
      .length
      === 0,
    message: `partial files remain in the cache: ${
       (await partials(cache))
        .join(', ')}`
  });
  demand({
    condition: output.includes(unpackedPhrase),
    message: 'the first start did not report unpacking the parser'
  });
  demand({
    condition: ending === undefined,
    message: ending
  });
  return {
    version: version.stdout
      .trim(),
    spans,
    key: (await keyFolder(cache))
      .split(sep)
      .at(-1),
    unpackedUs: elapsed({
      output,
      phrase: unpackedPhrase
    }),
    settledAfterMs: settledAfter,
    frame
  };
};
// A second start with the same cache compares the cached parser and reuses it without writing.
checks['later-start-reuses-cache'] = async function valueCallback() {
  /**
   The application value.
   */
  const application = (await loneCopy('later'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'later-home'
  );
  /**
   The cache value.
   */
  const cache = join(
    home,
    'cache'
  );
  /**
   The first value.
   */
  const first = await session({
    name: 'later-first',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  spansOf({
    output: first.output,
    what: 'the first start'
  });
  /**
   The before value.
   */
  const before = (await stat((await cachedSql(cache))));
  /**
   The second value.
   */
  const second = await session({
    name: 'later-second',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  /**
   The spans value.
   */
  const spans = spansOf({
    output: second.output,
    what: 'the later start'
  });
  demand({
    condition: second.output
      .includes(reusedPhrase),
    message: 'the later start did not report reusing the cached parser'
  });
  demand({
    condition: !second.output
      .includes(unpackedPhrase),
    message: 'the later start unpacked the parser again'
  });
  /**
   The after value.
   */
  const after = (await stat((await cachedSql(cache))));
  demand({
    condition: (after.mtimeMs === before.mtimeMs) && (after.ino === before.ino),
    message: 'the later start rewrote the cached parser'
  });
  demand({
    condition: first.ending === undefined,
    message: first.ending
  });
  demand({
    condition: second.ending === undefined,
    message: second.ending
  });
  return {
    spans,
    firstUnpackedUs: elapsed({
      output: first.output,
      phrase: unpackedPhrase
    }),
    laterReusedUs: elapsed({
      output: second.output,
      phrase: reusedPhrase
    }),
    firstSettledAfterMs: first.settledAfter,
    laterSettledAfterMs: second.settledAfter,
    frame: second.frame
  };
};
// A cached parser with one changed byte is detected, written again from the embedded copy, and highlighting works.
checks['damaged-cache-rebuilt'] = async function valueCallback() {
  /**
   The application value.
   */
  const application = (await loneCopy('damaged-cache'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'damaged-cache-home'
  );
  /**
   The cache value.
   */
  const cache = join(
    home,
    'cache'
  );
  /**
   The first value.
   */
  const first = await session({
    name: 'damaged-cache-first',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  spansOf({
    output: first.output,
    what: 'the first start'
  });
  /**
   The damaged value.
   */
  const damaged = (await readFile((await cachedSql(cache))));
  /**
   The middle value.
   */
  const middle = Math.floor(damaged.length / 2);
  damaged[middle] = (damaged[middle] ?? 0) ^ 0x01;
  (await writeFile(
    (await cachedSql(cache)),
    damaged
  ));
  /**
   The second value.
   */
  const second = await session({
    name: 'damaged-cache-second',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  /**
   The spans value.
   */
  const spans = spansOf({
    output: second.output,
    what: 'the start after the damage'
  });
  demand({
    condition: second.output
      .includes(rewrittenPhrase),
    message: 'the damaged cached parser was not reported and written again'
  });
  demand({
    condition: (await readFile((await cachedSql(cache))))
      .equals((await sqlLibrary())),
    message: 'the cached parser was not restored'
  });
  demand({
    condition: (await partials(cache))
      .length
      === 0,
    message: `partial files remain in the cache: ${
       (await partials(cache))
        .join(', ')}`
  });
  demand({
    condition: second.ending === undefined,
    message: second.ending
  });
  return {
    spans,
    report: (second.output
      .split('\n')
      .find(function findLine(line) { return line.includes(rewrittenPhrase); })
      ?? '').slice(
      0,
      VALUE_300
      ),
    frame: second.frame
  };
};
// An empty highlights.scm below $XDG_CONFIG_HOME/helix/runtime, which Helix's own lookup prefers, changes nothing.
checks['shadowing-query-ignored'] = async function valueCallback() {
  /**
   The application value.
   */
  const application = (await loneCopy('shadowing'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'shadowing-home'
  );
  /**
   The plain run value.
   */
  const plainRun = await session({
    name: 'shadowing-without',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config-empty'
    )
  });
  /**
   The without value.
   */
  const without = spansOf({
    output: plainRun.output,
    what: 'the start without a user query'
  });
  /**
   The queries value.
   */
  const queries = join(
    home,
    'config-shadowing',
    'helix',
    'runtime',
    'queries',
    'sql'
  );
  (await mkdir(
    queries,
    { recursive: true }
  ));
  (await writeFile(
    join(
      queries,
      'highlights.scm'
    ),
    ''
  ));
  /**
   The shadowed value.
   */
  const shadowed = await session({
    name: 'shadowing-with',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config-shadowing'
    )
  });
  /**
   The with query value.
   */
  const withQuery = spansOf({
    output: shadowed.output,
    what: 'the start with an empty user query'
  });
  demand({
    condition: withQuery === without,
    message: `the user query changed the highlighting: ${  without
       } spans without it, ${
       withQuery
       } with it`
  });
  demand({
    condition: plainRun.ending === undefined,
    message: plainRun.ending
  });
  demand({
    condition: shadowed.ending === undefined,
    message: shadowed.ending
  });
  return {
    spansWithout: without,
    spansWithShadowingQuery: withQuery,
    frame: shadowed.frame
  };
};
// Two first starts at the same moment, sharing one empty cache, both highlight and leave one intact parser.
// Each runs its own identical copy, so the leftover sweep of one session cannot stop the other's application.
checks['concurrent-first-starts'] = async function valueCallback() {
  /**
   The home value.
   */
  const home = join(
    artifact,
    'concurrent-home'
  );
  /**
   The cache value.
   */
  const cache = join(
    home,
    'cache'
  );
  /**
   The start function.
  
   @param name - The name argument.
  
   @returns The start result.
   */
  async function start(name: string): Promise<SessionResult> {
    return (await session({
      name,
      application: (await loneCopy(`${name  }-copy`)),
      cache,
      config: join(
        home,
        'config'
      )
    }));
  }
  /**
   The anonymous value.
   */
  const [left, right] = await Promise.all([
    start('concurrent-left'),
    start('concurrent-right')
  ]);
  /**
   The spans value.
   */
  const spans = [
    spansOf({
      output: left.output,
      what: 'the first concurrent start'
    }),
    spansOf({
      output: right.output,
      what: 'the second concurrent start'
    })
  ];
  demand({
    condition: (await readFile((await cachedSql(cache))))
      .equals((await sqlLibrary())),
    message: 'the shared cached parser is not intact'
  });
  demand({
    condition: (await partials(cache))
      .length
      === 0,
    message: `partial files remain in the cache: ${
       (await partials(cache))
        .join(', ')}`
  });
  demand({
    condition: left.ending === undefined,
    message: left.ending
  });
  demand({
    condition: right.ending === undefined,
    message: right.ending
  });
  /**
   The writers value.
   */
  const writers = [
    left,
    right
  ].filter(function filterRun(run) { return run.output
    .includes(unpackedPhrase); })
    .length;
  return {
    spans,
    sessionsThatWrote: writers,
    frame: left.frame
  };
};
// One changed byte inside the embedded sql.so: the copy keeps the source readable and names the damaged part and
// the remedy, and unpacks nothing for it.
checks['damaged-embedded-part-reported'] = async function valueCallback() {
  /**
   The application value.
   */
  const application = (await loneCopy('damaged-embedded'));
  /**
   The bytes value.
   */
  const bytes = (await readFile(application));
  /**
   The library value.
   */
  const library = (await sqlLibrary());
  /**
   The at value.
   */
  const at = bytes.indexOf(library);
  demand({
    condition: at !== (-1),
    message: 'the executable does not embed sql.so; the inventory check names what is missing'
  });
  demand({
    condition: bytes.indexOf(
      library,
      at + 1
    ) < 0,
    message: 'sql.so occurs twice in the executable, so the damaged copy would be ambiguous'
  });
  /**
   The middle value.
   */
  const middle = at + Math.floor(library.length / 2);
  bytes[middle] = (bytes[middle] ?? 0) ^ 0x01;
  (await writeFile(
    application,
    bytes
  ));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'damaged-embedded-home'
  );
  /**
   The anonymous value.
   */
  const {
    output,
    frame,
    ending
  } = await session({
    name: 'damaged-embedded-session',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config'
    )
  });
  /**
   The report value.
   */
  const report = output.split('\n')
    .find(function findLine(line) { return line.includes(unavailable); });
  if (report === undefined) throw new Error('the damaged copy reported nothing; it would load or silently skip a damaged parser');
  demand({
    condition: report.includes(`runtime/grammars/sql.so embedded in ${  application
       } is damaged`),
    message: `the report does not name the damaged part and the executable: ${  report}`
  });
  demand({
    condition: report.includes('Replace the executable'),
    message: `the report does not give the remedy: ${  report}`
  });
  /**
   The unpacked root value.
   */
  const unpackedRoot = join(
    home,
    'cache',
    'monochromatic-ide',
    'runtime'
  );
/**
   Every start renews its key folder's `last-used` marker; anything else below the runtime cache was unpacked.
   */
  const unpacked = (await isDirectory(unpackedRoot)) ? (await filesBelow(unpackedRoot))
    .filter(function filterFile(file) { return !isRuntimeCacheLastUsedMarker(file); }) : [];
  demand({
    condition: unpacked.length === 0,
    message: `files were unpacked although the embedded part is damaged: ${  unpacked.join(', ')}`
  });
  demand({
    condition: ending === undefined,
    message: ending
  });
  return {
    report: report.slice(report.indexOf(unavailable))
      .slice(
      0,
      VALUE_400
      ),
    frame
  };
};

// A start removes the cache folders of other builds unused for more than 30 days and the rest of a removal cut
// short, keeps a folder used a day ago, and renews its own folder's marker, all before any window: the display
// connection of this start fails on purpose, so no compositor is needed.
checks['old-cache-folders-removed'] = async function valueCallback() {
  /**
   The base value.
   */
  const base = (await mkdtemp(join(
    artifact,
    'old-cache-'
  )));
  /**
   The project value.
   */
  const project = join(
    base,
    'project'
  );
  (await mkdir(project));
  (await writeFile(
    join(
      project,
      'fixture.sql'
    ),
    'select 1;\n'
  ));
  /**
   The runtime cache value.
   */
  const runtimeCache = join(
    base,
    'cache',
    'monochromatic-ide',
    'runtime'
  );
  /**
   The now value.
   */
  const now = Date.now();
  /**
   The seed function.
   */
  async function seed({
    name,
    daysAgo
  }: {
    readonly name: string;
    readonly daysAgo: number
  }): Promise< void > {
    (await mkdir(
      join(
        runtimeCache,
        name,
        'grammars'
      ),
      {
        recursive: true,
        mode: 0o700
      }
    ));
    (await writeFile(
      join(
        runtimeCache,
        name,
        'grammars',
        'sql.so'
      ),
      'an older build'
    ));
    (await writeFile(
      join(
        runtimeCache,
        name,
        'last-used'
      ),
      ''
    ));
    /**
     The time value.
     */
    const time = new Date(now - (daysAgo
      * MILLISECONDS_PER_DAY));
    (await utimes(
      join(
        runtimeCache,
        name,
        'last-used'
      ),
      time,
      time
    ));
  }
  (await seed({
    name: '0000000000000031',
    daysAgo: 31
  }));
  (await seed({
    name: '0000000000000001',
    daysAgo: 1
  }));
  (await mkdir(
    join(
      runtimeCache,
      '.00000000000000aa.removing-1-0',
      'grammars'
    ),
    { recursive: true }
  ));
  /**
   The started value.
   */
  const started = (await spawnProcess(
    executable,
    [project],
    {
      cwd: base,
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE,
      timeout: 60_000,
      env: {
        PATH: '/usr/bin',
        HOME: join(
          base,
          'home'
        ),
        XDG_CACHE_HOME: join(
          base,
          'cache'
        ),
        XDG_CONFIG_HOME: join(
          base,
          'config'
        ),
        XDG_DATA_HOME: join(
          base,
          'data'
        ),
        XDG_RUNTIME_DIR: base,
        WAYLAND_DISPLAY: join(
          base,
          'absent-wayland.socket'
        ),
        SLINT_BACKEND: 'winit',
        RUST_LOG: 'ide_app=debug,monochromatic_ide=debug'
      },
    }
  ));
  /**
   The output value.
   */
  const output = withoutColourSequences((started.stdout ?? '') + (started.stderr ?? ''));
  (await writeFile(
    join(
      base,
      'start.log'
    ),
    output
  ));
  demand({
    condition: !started.error,
    message: `could not start ${
       executable
       }: ${
       started.error
         ?.message}`
  });
  /**
   The left value.
   */
  const left = (await readdir(runtimeCache))
    .toSorted();
  demand({
    condition: !left.includes('0000000000000031'),
    message: `the folder unused for 31 days remains: ${  JSON.stringify(left)}`
  });
  demand({
    condition: !left.some(function someName(name) { return name.startsWith('.'); }),
    message: `the rest of a cut-short removal remains: ${  JSON.stringify(left)}`
  });
  demand({
    condition: (await isFile(join(
      runtimeCache,
      '0000000000000001',
      'grammars',
      'sql.so'
    ))),
    message: `the folder used a day ago was removed: ${  JSON.stringify(left)}`
  });
  /**
   The own value.
   */
  const own = left.filter(function filterName(name) {
    return name !== '0000000000000001'; 
  });
  /**
   The own folder value.
   */
  const ownFolder = own[0];
  if ((own.length !== 1) || (ownFolder === undefined)
    || (!isRuntimeCacheKeyFolderName(ownFolder))) throw new Error(`expected this build's key folder besides the kept one: ${  JSON.stringify(left)}`);
  /**
   The renewed value.
   */
  const renewed = (await lstat(join(
    runtimeCache,
    ownFolder,
    'last-used'
  )))
    .mtimeMs;
  demand({
    condition: renewed >= (now
      - MILLISECONDS_PER_SECOND),
    message: 'this build\'s marker was not renewed at start'
  });
  return {
    left,
    status: started.status,
    tidyElapsedUs: elapsed({
      output,
      phrase: 'runtime cache tidied'
    })
  };
};

// The Rust crate license list: `--licenses` prints one section per text of target/crate-licenses.json, with its
// heading, its crates, and the text in full; every crate `cargo tree --edges normal,no-proc-macro` lists as linked
// (the linked-crates task writes target/linked-crates.txt) and every registry crate whose source path the
// executable itself names is among the crates printed.
checks['crate-licenses'] = async function valueCallback() {
  demand({
    condition: (await isFile(crateLicensesFile)),
    message: `${crateLicensesFile  } is missing; run the notices task`
  });
  demand({
    condition: (await isFile(linkedCratesFile)),
    message: `${linkedCratesFile  } is missing; run the linked-crates task`
  });
  /**
   The list value.
   */
  const list: { licenses: {
    readonly name: string;
    readonly id: string;
    readonly text: string;
    readonly crates: {
      readonly name: string;
      readonly version: string
    }[]
  }[] } = JSON.parse((await readFile(
    crateLicensesFile,
    'utf8'
  )));
  demand({
    condition: Array.isArray(list.licenses) && (list.licenses
      .length
      > 0),
    message: `${crateLicensesFile  } lists no license text`
  });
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
  /**
   The printed value.
   */
  const printed = listing.stdout
    .toString('utf8');
  /**
   The rule value.
   */
  const rule = '='.repeat(VALUE_78);
  /**
   The sections value.
   */
  const sections = crateLicenseSections(printed);
  demand({
    condition: sections.length
      === list.licenses
        .length,
    message: `--licenses printed ${
       sections.length
       } crate license sections, the list holds ${
       list.licenses
         .length}`
  });
  /**
   The covered value.
   */
  const covered = new Set<string>();
  for (const [index, license] of list.licenses
    .entries()) {
    /**
     The found value.
     */
    const found = sections[index];
    if (found === undefined) throw new Error(`crate license section ${  index
       } was not printed`);
    /**
     The anonymous value.
     */
    const {
      whole,
      name,
      id,
      count,
      usedBy
    } = found;
    demand({
      condition: (name === license.name) && (id === license.id),
      message: `crate license section ${  index
         } names ${
         name
         } (${
         id
         }), the list ${
         license.name
         } (${
         license.id
         })`
    });
    /**
     The tokens value.
     */
    const tokens = whitespaceSeparatedTokens(withoutUsedByPrefix(usedBy)
      .replaceAll(
      ',',
      ' '
      ));
    /**
     The crates value.
     */
    const crates: string[] = [];
    for (let at = 0; (at + 1)
      < tokens.length; at += 2) crates.push(`${tokens[at]  } ${
         tokens[at + 1]}`);
    /**
     The expected value.
     */
    const expected = license.crates
      .map(function mapItem(item) { return `${item.name  } ${  item.version}`; });
    demand({
      condition: (Number(count) === expected.length) && (crates.join(',') === expected.join(',')),
      message: `crate license section ${  index
         } (${
         id
         }) lists ${
         crates.join(', ')
         } instead of ${
         expected.join(', ')}`
    });
    demand({
      condition: printed.includes(whole + license.text),
      message: `the ${  id
         } text for ${
         expected[0]
         } is not printed in full under its heading`
    });
    for (const item of crates) covered.add(item);
  }
  /**
   The linked value.
   */
  const linked = (await readFile(
    linkedCratesFile,
    'utf8'
  ))
    .split('\n')
    .filter(Boolean)
    .filter(function filterLine(line) { return !line.startsWith('ide '); });
  /**
   The uncovered value.
   */
  const uncovered = linked.filter(function filterItem(item) {
    return !covered.has(item); 
  });
  demand({
    condition: uncovered.length === 0,
    message: `${uncovered.length
       } of ${
       linked.length
       } linked crates have no license text: ${
       uncovered.slice(
        0,
        VALUE_12
      )
         .join(', ')}`
  });
  /**
   The named value.
   */
  const named = new Set<string>(registryCratesNamedIn((await binary()).toString('latin1'))
    .map(function mapCrate(crate) { return `${crate.name  } ${  crate.version}`; }));
  /**
   The unnamed value.
   */
  const unnamed = [...named].filter(function filterItem(item) {
    return !covered.has(item); 
  });
  demand({
    condition: unnamed.length === 0,
    message: `crates whose sources the executable names have no license text: ${  unnamed.join(', ')}`
  });
  return {
    texts: list.licenses
      .length,
    cratesCovered: covered.size,
    linkedCrates: linked.length,
    cratesNamedInTheExecutable: named.size
  };
};

/**
 The results value.
 */
const results: {
  readonly name: string;
  readonly passed: boolean;
  readonly detail: unknown
}[] = [];
for (const name of names) {
  if (only && (!only.has(name))) continue;
  try {
    /**
     The check value.
     */
    const check = checks[name];
    if (check === undefined) throw new Error(`No check is defined under the name ${  name}`);
    results.push({
      name,
      passed: true,
      detail: await check()
    });
  } catch (error) {
    results.push({
      name,
      passed: false,
      detail: Error.isError(error,) ? error.message : String(error)
    });
  }
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  ));
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
/**
 The failed value.
 */
const failed = results.filter(function filterResult(result) {
  return !result.passed; 
})
  .map(function mapResult(result) { return result.name; });
if (failed.length > 0) throw new Error(`Bundle checks failed for ${  executable
   }: ${
   failed.join(', ')
   }; inspect ${
   artifact}`);
console.log(`Bundle checks passed for ${  executable
   } (${
   results.length
   } of ${
   names.length
   } checks): ${
   artifact}`);
/* oxlint-enable eslint/no-await-in-loop */
