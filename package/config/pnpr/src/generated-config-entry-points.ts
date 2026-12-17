import { readFile, } from 'node:fs/promises';
import { stripTypeScriptTypes, } from 'node:module';
import { resolve, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isJsonRecord, } from './json-shape.ts';
import { isTypeScriptSourcePath, } from './publish-plan.ts';

//region Reading what stands behind each manifest entry

/**
 Logger root for manifest entry-point analysis.
 */
const moduleLogger = tagged({ tag: 'pnpr-entry-points', },);

/**
 One publishable export subpath whose targets name only TypeScript source, kept only for a diagnostic.
 */
export type SourceOnlyExportEntry = {
  /**
   Export subpath key, or `.` for a root condition map.
   */
  readonly entry: string;
  /**
   Target paths the entry names, in manifest order.
   */
  readonly targets: readonly string[];
};

/**
 What an entry-point analysis found: whether a consumer could import or run something, and which
 export entries were left out because they name only TypeScript source.
 */
export type ManifestEntryPointAnalysis = {
  /**
   Whether at least one export, main, module, or bin entry survives publishing.
   */
  readonly hasEntryPoint: boolean;
  /**
   Export entries whose targets name only TypeScript source and whose files carry runtime code.
   */
  readonly sourceOnlyEntries: readonly SourceOnlyExportEntry[];
};

/**
 Collects every string leaf under one manifest value, including condition maps and fallback arrays.

 @param value - Value from `exports`, `main`, `module`, or `bin`.

 @returns Target strings in encounter order.

 @example
 ```ts
 exportTargetStrings('./dist/index.mjs');
 // => ['./dist/index.mjs']
 ```
 */
function exportTargetStrings(value: unknown,): readonly string[] {
  if ((typeof value) === 'string')
    return value === '' ? [] : [value,];
  if (Array.isArray(value,))
    return value.flatMap(function each(item,) {
      return exportTargetStrings(item,);
    },);
  if (isJsonRecord(value,))
    return Object.values(value,)
      .flatMap(function each(item,) {
        return exportTargetStrings(item,);
      },);
  return [];
}

/**
 Reports whether a stripped TypeScript module still holds code outside comments and whitespace.

 @param stripped - Module text after Node removed its TypeScript syntax.

 @returns Whether any runtime code remains.

 @example
 ```ts
 hasRuntimeCode('// type only\n');
 // => false
 ```
 */
function hasRuntimeCode(stripped: string,): boolean {
  return (function scanText(): boolean {
    /**
     Cursor over the stripped module text.
     */
    let index = 0;
    while (index < stripped.length) {
      /**
       Current character of the stripped module.
       */
      const character = stripped[index];
      if (
        (character === ' ')
          || (character === '\t')
          || (character === '\n')
          || (character === '\r')
      ) {
        index += 1;
        continue;
      }
      if ((character === '/') && (stripped[index + 1] === '/')) {
        index += 2;
        while ((index < stripped.length) && (stripped[index] !== '\n'))
          index += 1;
        continue;
      }
      if ((character === '/') && (stripped[index + 1] === '*')) {
        index += 2;
        while (
          (index < stripped.length)
            && (!((stripped[index] === '*') && (stripped[index + 1] === '/')))
        )
          index += 1;
        index += 2;
        continue;
      }
      return true;
    }
    return false;
  })();
}

/**
 Reports whether a TypeScript source file holds runtime code Node would refuse to load from `node_modules`.

 Unreadable or unparsable targets count as runtime code, so a missing or invalid source file
 never keeps a package selected.

 @param filePath - Absolute path of the TypeScript source target.

 @returns Whether the file has runtime code; type-only declarations answer false.

 @example
 ```ts
 await typescriptSourceHasRuntimeCode({ filePath: '/repo/package/type-only/src/index.ts' });
 // => false
 ```
 */
async function typescriptSourceHasRuntimeCode({ filePath, }: {
  readonly filePath: string;
},): Promise<boolean> {
  try {
    /**
     Source text read from the target path.
     */
    const source = await readFile(
      filePath,
      'utf8',
    );
    /**
     Text Node leaves after stripping TypeScript syntax.
     */
    const stripped = stripTypeScriptTypes(
      source,
      { mode: 'strip', },
    );
    return hasRuntimeCode(stripped,);
  }
  catch (error) {
    moduleLogger.debug(`Cannot prove ${filePath} is type-only: ${caughtValueText(error,)}`,);
    return true;
  }
}

/**
 Reports whether one export target path gives a consumer something to import at runtime or for types.

 Non-TypeScript paths stay usable as before. A TypeScript source target is usable only when its
 file holds type declarations alone, which TypeScript consumes from `node_modules`.

 @param target - Target path from the manifest entry.

 @param packageDirectory - Absolute package directory, absent in manifest-only analysis.

 @returns Whether the target survives publishing.

 @example
 ```ts
 await exportTargetIsUsable({ target: './dist/index.mjs' });
 // => true
 ```
 */
async function exportTargetIsUsable({
  target,
  packageDirectory,
}: {
  readonly target: string;
  readonly packageDirectory?: string;
},): Promise<boolean> {
  if (target === '')
    return false;
  if (!isTypeScriptSourcePath(target,))
    return true;
  if (packageDirectory === undefined)
    return false;
  return !(await typescriptSourceHasRuntimeCode({
    filePath: resolve(
      packageDirectory,
      target,
    ),
  },));
}

/**
 Reports whether an export entry names at least one target that survives publishing.

 @param targets - Target paths of the entry.

 @param packageDirectory - Absolute package directory, absent in manifest-only analysis.

 @returns Whether the entry is usable; true when any target is non-TypeScript or all targets are type-only source.

 @example
 ```ts
 await entryHasUsableTarget({ targets: ['./dist/index.mjs'] });
 // => true
 ```
 */
async function entryHasUsableTarget({
  targets,
  packageDirectory,
}: {
  readonly targets: readonly string[];
  readonly packageDirectory?: string;
},): Promise<boolean> {
  if (targets.length === 0)
    return false;
  if (targets.some(function isNonTypeScript(target,) {
    return !isTypeScriptSourcePath(target,);
  },))
    return true;
  if (packageDirectory === undefined)
    return false;
  /**
   Whether each target file holds only type declarations.
   */
  const usable = await Promise.all(targets.map(function targetIsTypeOnly(target,) {
    return exportTargetIsUsable({
      target,
      packageDirectory,
    },);
  },),);
  return usable.every(Boolean,);
}

/**
 Reads one manifest field as pnpm packs it, preferring its `publishConfig` override when present.

 @param manifest - Parsed workspace manifest.

 @param field - Entry-point field pnpm hoists from `publishConfig`.

 @returns Effective packed field value, or undefined when the manifest has none.

 @example
 ```ts
 publishedFieldOf({ manifest: { publishConfig: { bin: { cli: 'dist/cli.mjs' } } }, field: 'bin' });
 // => { cli: 'dist/cli.mjs' }
 ```
 */
function publishedFieldOf({
  manifest,
  field,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly field: 'exports' | 'main' | 'module' | 'bin';
},): unknown {
  /**
   Publish-time overrides, when the manifest carries an object.
   */
  const { publishConfig, } = manifest;
  if (isJsonRecord(publishConfig,) && Object.hasOwn(
    publishConfig,
    field,
  ))
    return publishConfig[field];
  return manifest[field];
}

/**
 Reads the exports map pnpm publishes, preferring `publishConfig.exports` when present.

 @param manifest - Parsed workspace manifest.

 @returns The effective exports field, or undefined when the manifest has none.

 @example
 ```ts
 publishedExportsOf({ publishConfig: { exports: { '.': './dist/index.mjs' } } });
 // => { '.': './dist/index.mjs' }
 ```
 */
export function publishedExportsOf(manifest: Readonly<Record<string, unknown>>,): unknown {
  return publishedFieldOf({
    manifest,
    field: 'exports',
  },);
}

/**
 Reports whether one manifest entry path names a file Node can load from `node_modules`.

 @param entry - Value of `main`, `module`, or one `bin` target.

 @returns Whether the value is a non-empty path that is not TypeScript source.

 @example
 ```ts
 isPnprLoadableEntryPath('src/index.ts');
 // => false
 ```
 */
function isPnprLoadableEntryPath(entry: unknown,): boolean {
  return ((typeof entry) === 'string')
    && (entry !== '')
    && (!isTypeScriptSourcePath(entry,));
}

/**
 Analyzes a manifest's published entry points, inspecting the targets behind each `exports` entry.

 @param manifest - Parsed workspace package.json.

 @param packageDirectory - Absolute package directory used to read TypeScript source targets; absent
 leaves source targets unusable because their files cannot be inspected.

 @returns Whether any entry survives and which export entries named only TypeScript source.

 @example
 ```ts
 await analyzeManifestEntryPoints({ manifest: { exports: { '.': './src/index.ts' } } });
 // => { hasEntryPoint: false, sourceOnlyEntries: [{ entry: '.', targets: ['./src/index.ts'] }] }
 ```
 */
export async function analyzeManifestEntryPoints({
  manifest,
  packageDirectory,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly packageDirectory?: string;
},): Promise<ManifestEntryPointAnalysis> {
  /**
   Effective published exports field.
   */
  const exportsField = publishedExportsOf(manifest,);
  /**
   Effective published main field.
   */
  const mainField = publishedFieldOf({
    manifest,
    field: 'main',
  },);
  /**
   Effective published module field.
   */
  const moduleField = publishedFieldOf({
    manifest,
    field: 'module',
  },);
  /**
   Effective published bin field.
   */
  const binField = publishedFieldOf({
    manifest,
    field: 'bin',
  },);
  /**
   Export entries whose targets name only unusable TypeScript source.
   */
  const sourceOnlyEntries: SourceOnlyExportEntry[] = [];
  if ((typeof exportsField) === 'string') {
    if (exportsField !== '') {
      /**
       Whether the string export target survives publishing.
       */
      const usable = await exportTargetIsUsable({
        target: exportsField,
        ...(packageDirectory === undefined ? {} : { packageDirectory, }),
      },);
      if (usable) {
        return {
          hasEntryPoint: true,
          sourceOnlyEntries: [],
        };
      }
      sourceOnlyEntries.push({
        entry: '.',
        targets: [exportsField,],
      },);
    }
  }
  else if (isJsonRecord(exportsField,)) {
    /**
     Subpath or root condition keys of the exports map.
     */
    const exportKeys = Object.keys(exportsField,);
    /**
     Whether keys are subpaths (`.`-prefixed) rather than root export conditions.
     */
    const isSubpathMap = exportKeys.some(function isSubpath(key,) {
      return key.startsWith('.',);
    },);
    /**
     Export entries that survive `./ts` stripping at publish time.
     */
    const publishedEntries: readonly (readonly [
      string,
      unknown,
    ])[] = isSubpathMap
      ? exportKeys
        .filter(function isNotTsSubpath(key,) {
          return (key !== './ts') && (!key.startsWith('./ts/',));
        },)
        .map(function toEntry(key,): readonly [
          string,
          unknown,
        ] {
          return [
            key,
            exportsField[key],
          ];
        },)
      : [[
        '.',
        exportsField,
      ],];
    for (const [entry, value,] of publishedEntries) {
      /**
       Target strings the entry exposes.
       */
      const targets = exportTargetStrings(value,);
      /* oxlint-disable eslint/no-await-in-loop -- one entry is inspected at a time so the first usable entry answers without reading later targets. */
      /**
       Whether the entry has a target that survives publishing.
       */
      const usable = await entryHasUsableTarget({
        targets,
        ...(packageDirectory === undefined ? {} : { packageDirectory, }),
      },);
      /* oxlint-enable eslint/no-await-in-loop */
      if (usable) {
        return {
          hasEntryPoint: true,
          sourceOnlyEntries: [],
        };
      }
      if (targets.length > 0) {
        sourceOnlyEntries.push({
          entry,
          targets,
        },);
      }
    }
  }

  // Node ignores `main` and `module` whenever `exports` exists, and cannot load TypeScript source from `node_modules` (#537).
  if ((exportsField === undefined) && [
    mainField,
    moduleField,
  ].some(isPnprLoadableEntryPath,)) {
    return {
      hasEntryPoint: true,
      sourceOnlyEntries: [],
    };
  }

  if ((typeof binField) === 'string') {
    if (isPnprLoadableEntryPath(binField,)) {
      return {
        hasEntryPoint: true,
        sourceOnlyEntries: [],
      };
    }
  }
  else if (isJsonRecord(binField,)
    && Object.values(binField,)
      .some(isPnprLoadableEntryPath,)) {
    return {
      hasEntryPoint: true,
      sourceOnlyEntries: [],
    };
  }

  return {
    hasEntryPoint: false,
    sourceOnlyEntries,
  };
}

/**
 Reports whether a manifest still declares an entry point once `./ts` export subpaths are stripped for publishing,
 inspecting the target path behind each entry instead of only its key.

 @param manifest - Parsed workspace package.json.

 @param packageDirectory - Absolute package directory used to read TypeScript source targets.

 @returns Whether consumers of the published tarball could import or execute anything.

 @example
 ```ts
 await pnprManifestHasEntryPoint({ manifest: { exports: { './ts': './src/index.ts' } } });
 // => false
 ```
 */
export async function pnprManifestHasEntryPoint({
  manifest,
  packageDirectory,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly packageDirectory?: string;
},): Promise<boolean> {
  return (await analyzeManifestEntryPoints({
    manifest,
    ...(packageDirectory === undefined ? {} : { packageDirectory, }),
  },)).hasEntryPoint;
}

//endregion Reading what stands behind each manifest entry
