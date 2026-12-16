import { isJsonRecord, } from './json-shape.ts';
import spawn from 'nano-spawn';

//region Packed tarball entry-point inspection

/**
 Manifest field and target path an archive lacks.
 */
export type MissingEntryTarget = {
  /**
   Manifest field that names the target: `exports`, `main`, `module`, `types`, `typings`, or `bin`.
   */
  readonly field: string;
  /**
   Target path exactly as the packed manifest wrote it.
   */
  readonly target: string;
};

/**
 Prefix of every package subpath that exposes TypeScript source.
 A published package must not offer these; the decision record promises the built artifact only
 (`doc/decision/npm-publishing.md`, "Published surface is the built artifact; `./ts` is stripped at publish").
 */
const TYPESCRIPT_SOURCE_SUBPATH_PREFIX = './ts';

/**
 Lists the `./ts` export subpaths a packed manifest still exposes.

 @param manifest - Packed manifest object.

 @returns Subpath keys in manifest order; empty when the manifest offers no TypeScript source subpath.

 @example
 ```ts
 typescriptSourceSubpathExports({ exports: { '.': './dist/index.mjs', './ts': './src/index.ts' } });
 // => ['./ts']
 ```
 */
export function typescriptSourceSubpathExports(manifest: Readonly<Record<string, unknown>>,): readonly string[] {
  /**
   Export map of the packed manifest.
   */
  const { exports, } = manifest;
  if (!isJsonRecord(exports,))
    return [];
  return Object.keys(exports,)
    .filter(function isSourceSubpath(key,) {
      return (key === TYPESCRIPT_SOURCE_SUBPATH_PREFIX)
        || key.startsWith(`${TYPESCRIPT_SOURCE_SUBPATH_PREFIX}/`,);
    },);
}

/**
 Error for a packed tarball whose manifest still exposes the TypeScript source subpath at publish.
 */
export class PackedTarballSourceSubpathError extends Error {
  /**
   Tarball that failed inspection.
   */
  readonly tarball: string;
  /**
   Package name from the packed manifest.
   */
  readonly packageName: string;
  /**
   Package version from the packed manifest.
   */
  readonly version: string;
  /**
   Export subpaths that expose TypeScript source.
   */
  readonly subpaths: readonly string[];

  /**
   Creates the error naming the tarball, its package version, and every source subpath it still exports.

   @param tarball - Path of the inspected tarball.

   @param name - Package name from the packed manifest.

   @param version - Package version from the packed manifest.

   @param subpaths - Export subpath keys exposing TypeScript source.
   */
  constructor(
    {
      tarball,
      name,
      version,
      subpaths,
    }: {
      readonly tarball: string;
      readonly name: string;
      readonly version: string;
      readonly subpaths: readonly string[];
    },
  ) {
    super([
      `Packed tarball ${tarball} for ${name}@${version} still exports TypeScript source subpaths:`,
      ...subpaths.map(function toLine(subpath,) {
        return `- ${subpath}`;
      },),
      'The package was not published. Add publishConfig.exports to the manifest without the ./ts subpaths so the packed manifest exposes only built artifacts.',
    ].join('\n',),);
    this.name = 'PackedTarballSourceSubpathError';
    this.tarball = tarball;
    this.packageName = name;
    this.version = version;
    this.subpaths = subpaths;
  }
}

/**
 Error for a packed tarball whose manifest names an entry file the archive does not hold.
 */
export class PackedTarballEntryError extends Error {
  /**
   Tarball that failed inspection.
   */
  readonly tarball: string;
  /**
   Entry targets the archive lacks, each with its manifest field.
   */
  readonly missing: readonly MissingEntryTarget[];

  /**
   Creates the error naming the tarball and every missing target.

   @param tarball - Path of the inspected tarball.

   @param name - Package name from the packed manifest.

   @param version - Package version from the packed manifest.

   @param missing - Entry targets absent from the archive.
   */
  constructor(
    {
      tarball,
      name,
      version,
      missing,
    }: {
      readonly tarball: string;
      readonly name: string;
      readonly version: string;
      readonly missing: readonly MissingEntryTarget[];
    },
  ) {
    /**
     One line per missing entry target.
     */
    const missingLines = missing.map(function toLine(entry,) {
      return `- ${entry.field}: ${entry.target}`;
    },)
      .join('\n',);
    super([
      `Packed tarball ${tarball} for ${name}@${version} is missing entry-point files its manifest names:`,
      missingLines,
      'The package was not published. Rebuild it so the build writes every file its manifest exports, main, module, types, or bin names.',
    ].join('\n',),);
    this.name = 'PackedTarballEntryError';
    this.tarball = tarball;
    this.missing = missing;
  }
}

/**
 Collects every string target under an `exports` value, including conditions and fallback arrays.

 @param value - Value of the `exports` field.

 @returns Target strings in encounter order.
 */
function exportTargets(value: unknown,): string[] {
  if ((typeof value) === 'string')
    return value === '' ? [] : [value,];
  if (Array.isArray(value,))
    return value.flatMap(function each(item,) {
      return exportTargets(item,);
    },);
  if ((value === null) || ((typeof value) !== 'object'))
    return [];
  return Object.values(value,)
    .flatMap(function each(item,) {
      return exportTargets(item,);
    },);
}

/**
 Lists every entry target a packed manifest names, paired with its field.

 @param manifest - Packed manifest object.

 @returns Entry targets in field order.
 */
function manifestEntryTargets(manifest: Readonly<Record<string, unknown>>,): readonly MissingEntryTarget[] {
  /**
   Single-path fields other than `bin`.
   */
  const singleFields = [
    'main',
    'module',
    'types',
    'typings',
  ] as const;
  /**
   Exports targets, when the field is present.
   */
  const {
    exports,
    bin,
  } = manifest;
  /**
   Bin target strings in encounter order.
   */
  const binTargets = (typeof bin) === 'string'
    ? [bin,]
    : (isJsonRecord(bin,) ? Object.values(bin,) : [])
      .filter(function isTarget(value,): value is string {
        return ((typeof value) === 'string') && (value !== '');
      },);
  return [
    ...exportTargets(exports,)
      .map(function toExportTarget(target,) {
        return {
          field: 'exports',
          target,
        };
      },),
    ...singleFields.flatMap(function toSingleTarget(field,) {
      /**
       Value of a single-string entry field.
       */
      const value = manifest[field];
      return ((typeof value) === 'string') && (value !== '')
        ? [{
          field,
          target: value,
        },]
        : [];
    },),
    ...binTargets.map(function toBinTarget(target,) {
      return {
        field: 'bin',
        target,
      };
    },),
  ];
}

/**
 Reports whether a file path matches an npm export target whose only wildcard is `*`.

 @param pattern - Normalized target pattern.

 @param file - Archive file path.

 @returns Whether the whole path matches the pattern.
 */
function wildcardMatches(
  {
    pattern,
    file,
  }: {
    readonly pattern: string;
    readonly file: string;
  },
): boolean {
  /**
   Literal segments between `*` wildcards.
   */
  const segments = pattern.split('*',);
  if (segments.length === 1)
    return file === pattern;
  /**
   First literal segment, which must prefix the path.
   */
  const first = segments[0] ?? '';
  if (!file.startsWith(first,))
    return false;
  /**
   Sentinel for a middle segment that did not occur in the file.
   */
  const NO_MATCH: unique symbol = Symbol('wildcard segment did not match',);
  /**
   Cursor after the last matched middle segment, or {@link NO_MATCH} when one did not match.
   */
  const cursor = segments.slice(
    1,
    -1,
  )
    .reduce<number | typeof NO_MATCH>(
    function advance(
      position,
      segment,
    ) {
      if (position === NO_MATCH)
        return NO_MATCH;
      /**
       Next occurrence of this literal segment at or after the cursor.
       */
      const found = file.indexOf(
        segment,
        position,
      );
      return found === (-1) ? NO_MATCH : found + segment.length;
    },
    first.length,
    );
  if ((typeof cursor) === 'symbol')
    return false;
  /**
   Last literal segment, which must suffix the path after every earlier segment.
   */
  const last = segments.at(-1,) ?? '';
  return (cursor <= ((file.length) - last.length)) && file.endsWith(last,);
}

/**
 Removes leading `./` segments from a manifest target path.

 @param value - Target as written in the packed manifest.

 @returns The package-relative path without leading `.` segments.
 */
function withoutLeadingDotSlash(value: string,): string {
  /**
   Slash-separated parts of the target.
   */
  const parts = value.split('/',);
  /**
   Index of the first part that is not a leading `.` segment.
   */
  const firstKept = parts.findIndex(function isContent(part,) {
    return part !== '.';
  },);
  return firstKept === (-1) ? '' : parts.slice(firstKept,)
    .join('/',);
}

/**
 Reports whether an archive file matches one manifest target, allowing npm export `*` patterns.

 @param target - Target as written in the packed manifest.

 @param files - Archive files with the leading `package/` removed.

 @returns Whether the target is present in the archive.
 */
function archiveHoldsTarget(
  {
    target,
    files,
  }: {
    readonly target: string;
    readonly files: ReadonlySet<string>;
  },
): boolean {
  /**
   Target with leading `./` segments removed.
   */
  const normalized = withoutLeadingDotSlash(target,);
  if (!normalized.includes('*',))
    return files.has(normalized,);
  return [...files,].some(function matches(file,) {
    return wildcardMatches({
      pattern: normalized,
      file,
    },);
  },);
}

/**
 Finds every entry target a packed manifest names that is absent from its archive files.

 @param manifest - Packed manifest object.

 @param files - Archive file paths with the leading `package/` removed.

 @returns Missing targets in field order; empty when every target is present.

 @example
 ```ts
 missingEntryTargets({ manifest: { exports: { '.': './dist/index.mjs' } }, files: [] });
 // => [{ field: 'exports', target: './dist/index.mjs' }]
 ```
 */
export function missingEntryTargets(
  {
    manifest,
    files,
  }: {
    readonly manifest: Readonly<Record<string, unknown>>;
    readonly files: readonly string[];
  },
): readonly MissingEntryTarget[] {
  /**
   Archive files as a set for exact target checks.
   */
  const fileSet: ReadonlySet<string> = new Set(files,);
  return manifestEntryTargets(manifest,)
    .filter(function isMissing(entry,) {
      return !archiveHoldsTarget({
        target: entry.target,
        files: fileSet,
      },);
    },);
}

/**
 Extracts an npm tarball's member paths, without the leading `package/` directory and without directory entries.

 @param tarball - Path of the tarball to list.

 @returns Package-relative file paths.

 @throws When tar cannot list the archive.
 */
async function archivedPackageFiles({ tarball, }: { readonly tarball: string; },): Promise<readonly string[]> {
  /**
   Tar listing output.
   */
  const listed = await spawn(
    'tar',
    [
      '--list',
      '--gzip',
      '--file',
      tarball,
    ],
  );
  return listed.stdout
    .split('\n',)
    .map(function trimLine(line,) {
      return line.trim();
    },)
    .filter(function isArchivedFile(line,) {
      return line.startsWith('package/',) && (!line.endsWith('/',));
    },)
    .map(function stripPackagePrefix(line,) {
      return line.slice('package/'.length,);
    },);
}

/**
 Reads the packed `package.json` out of a tarball.

 @param tarball - Path of the tarball to read.

 @returns Parsed packed manifest.

 @throws When tar cannot read the manifest or the manifest is not a JSON object.

 @example
 ```ts
 await packedManifestOf({ tarball: 'pack/package.tgz' });
 ```
 */
export async function packedManifestOf({ tarball, }: { readonly tarball: string; },): Promise<Readonly<Record<string, unknown>>> {
  /**
   Manifest text extracted from the archive.
   */
  const extracted = await spawn(
    'tar',
    [
      '--extract',
      '--gzip',
      '--file',
      tarball,
      '--to-stdout',
      'package/package.json',
    ],
  );
  /**
   Parsed manifest, untrusted until narrowed.
   */
  const manifest: unknown = JSON.parse(extracted.stdout,);
  if (!isJsonRecord(manifest,))
    throw new Error(`Packed tarball ${tarball} has no JSON object at package/package.json`,);
  return manifest;
}

/**
 Inspects a packed npm tarball and refuses it when its manifest names an entry file the archive lacks.

 @param tarball - Path of the packed tarball to inspect.

 @throws {@link PackedTarballEntryError} when an `exports`, `main`, `module`, `types`, `typings`, or `bin` target is absent.

 @throws Error when tar cannot read the archive or its packed manifest is not a JSON object.

 @example
 ```ts
 await inspectPackedTarball({ tarball: '/tmp/logger-core-0.4.6.tgz' });
 ```
 */
export async function inspectPackedTarball({ tarball, }: { readonly tarball: string; },): Promise<void> {
  /**
   Packed manifest from the archive.
   */
  const manifest = await packedManifestOf({ tarball, },);
  /**
   Package name for the diagnostic, or the tarball's own name when the manifest lacks one.
   */
  const name = (typeof manifest.name) === 'string' ? manifest.name : tarball;
  /**
   Package version for the diagnostic, or `unknown` when the manifest lacks one.
   */
  const version = (typeof manifest.version) === 'string' ? manifest.version : 'unknown';
  /**
   Source subpaths the packed manifest still exposes to consumers.
   */
  const sourceSubpaths = typescriptSourceSubpathExports(manifest,);
  if (sourceSubpaths.length > 0)
    throw new PackedTarballSourceSubpathError({
      tarball,
      name,
      version,
      subpaths: sourceSubpaths,
    },);
  /**
   Package-relative file paths the archive holds.
   */
  const files = await archivedPackageFiles({ tarball, },);
  /**
   Entry targets the archive lacks.
   */
  const missing = missingEntryTargets({
    manifest,
    files,
  },);
  if (missing.length === 0)
    return;
  throw new PackedTarballEntryError({
    tarball,
    name,
    version,
    missing,
  },);
}

//endregion Packed tarball entry-point inspection
