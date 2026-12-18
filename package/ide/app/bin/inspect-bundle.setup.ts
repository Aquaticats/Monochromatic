/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// setup for inspect-bundle.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import {
  lstat,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  stat
} from 'node:fs/promises';
import {
  join,
  resolve
} from 'node:path';
import { homedir } from 'node:os';
import { isGrammarLibraryName } from './grammar-library-name.ts';

/**
 Assert the runtime manifest shape read by the bundle checks.

 @param value - The parsed manifest JSON.

 @returns Whether the value has a grammar list.

 @internal
 */
function assertRuntimeManifest(value: unknown): value is {
  readonly grammars: readonly string[];
  readonly helixRevision: unknown
} {
  return isJsonObject(value)
    && Array.isArray(value.grammars)
    && value.grammars
      .every(function isString(item) { return (typeof item) === 'string'; });
}
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_MINUS_3 value used by this script.
 */
export const VALUE_MINUS_3 = -3;
/**
 The OWNER_EXECUTE_BIT value used by this script.
 */
export const OWNER_EXECUTE_BIT = 0o100;
/**
 The VALUE_4 value used by this script.
 */
export const VALUE_4 = 4;
/**
 The ASCII_DELETE value used by this script.
 */
export const ASCII_DELETE = 0x7F;
/**
 The ASCII_E value used by this script.
 */
export const ASCII_E = 0x45;
/**
 The ASCII_L value used by this script.
 */
export const ASCII_L = 0x4C;
/**
 The ASCII_F value used by this script.
 */
export const ASCII_F = 0x46;
/**
 The VALUE_8 value used by this script.
 */
export const VALUE_8 = 8;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_600 value used by this script.
 */
export const VALUE_600 = 600;
/**
 The VALUE_78 value used by this script.
 */
export const VALUE_78 = 78;
/**
 The VALUE_12 value used by this script.
 */
export const VALUE_12 = 12;
/**
 The VALUE_120_000 value used by this script.
 */
export const VALUE_120_000 = 120_000;
/**
 The VALUE_60_000 value used by this script.
 */
export const VALUE_60_000 = 60_000;
/**
 The VALUE_50 value used by this script.
 */
export const VALUE_50 = 50;
/**
 The VALUE_240 value used by this script.
 */
export const VALUE_240 = 240;
/**
 The VALUE_250 value used by this script.
 */
export const VALUE_250 = 250;
/**
 The VALUE_300 value used by this script.
 */
export const VALUE_300 = 300;
/**
 The VALUE_2_000 value used by this script.
 */
export const VALUE_2_000 = 2_000;
/**
 The VALUE_5_000 value used by this script.
 */
export const VALUE_5_000 = 5_000;
/**
 The EXECUTABLE_FILE_MODE value used by this script.
 */
export const EXECUTABLE_FILE_MODE = 0o755;
/**
 The VALUE_400 value used by this script.
 */
export const VALUE_400 = 400;
/**
 The MILLISECONDS_PER_DAY value used by this script.
 */
export const MILLISECONDS_PER_DAY = 86_400_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 The names value.
 */
export const names: string[] = [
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
export const only: { readonly names?: Set<string> } = ((process.env
  .usage_only
  === undefined) || (process.env
    .usage_only
    === '')) ? {} : { names: new Set((process.env
      .usage_only
      ?? '')
      .split(',')) };
for (const name of only.names ?? []) if (!names.includes(name)) throw new Error(`Unknown check name ${  name
   }; the checks are ${
   names.join(', ')}`);
/**
 The executable value.
 */
export const executable: string = (await realpath(resolve(((process.env
  .usage_file
  === undefined) || (process.env
    .usage_file
    === '')) ? 'dist/monochromatic-ide' : process.env
      .usage_file)));
/**
 The runtime value.
 */
export const runtime: string = (await realpath(resolve(((process.env
  .usage_runtime
  === undefined) || (process.env
    .usage_runtime
    === '')) ? 'target/release/runtime' : process.env
      .usage_runtime)));
/**
 The source value.
 */
export const source: string = (await realpath(process.cwd()));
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
export const crateLicensesFile: string = join(
  targetDirectory,
  'crate-licenses.json'
);
/**
 The linked crates file value.
 */
export const linkedCratesFile: string = join(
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
export const artifact: string = (await realpath(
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
export const helixRevisionLength = 40;
/**
 The demand function.

 @internal
 */
export function demand({
  condition,
  message
}: {
  readonly condition: boolean;
  readonly message: string
}): void { if (!condition) throw new Error(message); }
/**
 The isFile function.

 @param path - The path argument.

 @returns The isFile result.

 @internal
 */
export async function isFile(path: string): Promise< boolean > {
  try {
    return (await lstat(path))
      .isFile();
  } catch (error) { return false; }
}
/**
 The isDirectory function.

 @param path - The path argument.

 @returns The isDirectory result.

 @internal
 */
export async function isDirectory(path: string): Promise< boolean > {
  try {
    return (await lstat(path))
      .isDirectory();
  } catch (error) { return false; }
}
/**
 Every regular file below a directory, as paths relative to it, sorted.
 
@param directory - The directory argument.
 
 @returns The filesBelow result.

 @internal
 */
export async function filesBelow(directory: string): Promise< string[] > {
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

 @internal
 */
export async function listedGrammars(): Promise< {
  readonly revision: unknown;
  readonly libraries: readonly string[]
} > {
  /**
   The manifest value.
   */
  /**
   The runtime manifest text.
   */
  const manifestText = (await readFile(
    join(
      runtime,
      'manifest.json'
    ),
    'utf8'
  ));
  /**
   The manifest value.
   */
  const manifest = parseJsonAs({
    text: manifestText,
    guard: assertRuntimeManifest
  });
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

 @internal
 */
export async function expectedFiles(): Promise<readonly (readonly [
  string,
  string
])[]> {
  /**
   The anonymous value.
   */
  const { libraries } = (await listedGrammars());
  /**
   The files value.
   */
  const files: (readonly [
    string,
    string
  ])[] = [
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
const binaryCache: { bytes?: Buffer } = {};
/**
 The binary function.

 @returns The binary result.

 @internal
 */
export async function binary(): Promise< Buffer > {
  /**
   The cached bytes value.
   */
  const cached = binaryCache.bytes;
  if (cached !== undefined) return cached;
  /**
   The loaded bytes value.
   */
  const loaded = (await readFile(executable));
  binaryCache.bytes = loaded;
  return loaded;
}
/**
 The embedded paths whose bytes do not occur in the executable exactly as in the runtime directory.
 
@param paths - The paths argument.
 
 @returns The notEmbedded result.

 @internal
 */
export async function notEmbedded(paths: readonly string[]): Promise<string[]> {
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
    return (bytes.length > 0) && (!(await binary()).includes(bytes));
  }));
  return paths.filter(function keepMissing(
    _path,
    index
  ) { return missingFlags[index] === true; });
}
