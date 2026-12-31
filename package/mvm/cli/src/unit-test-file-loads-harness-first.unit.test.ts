/**
 Controls that every unit test file of this package loads
 `@monochromatic-dev/test-harness-core` as its first runtime import, so the
 harness sets the empty home before any code of the package loads.

 A file that imports `node:` modules or only types first still passes; its
 first runtime import must be the harness.

 @module
 */

import {
  glob,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Package folder whose unit test files this check reads.
 */
const PACKAGE_ROOT = fileURLToPath(
  new URL(
    '..',
    import.meta.url,
  ),
);

/**
 Module specifiers of the harness entry that a test file may import first.
 */
const HARNESS_SPECIFIERS: ReadonlySet<string> = new Set([
  '@monochromatic-dev/test-harness-core',
  '@monochromatic-dev/test-harness-core/ts',
],);

/**
 Reads a quoted module specifier at the start of some text.

 @param text - text that may begin with a quote

 @returns the quoted text, or an empty string when no quoted text starts there
 */
function quotedSpecifierAtStartOf(text: string,): string {
  /**
   Quote character that opens the specifier.
   */
  const [quote,] = text;
  if ((quote !== '\'') && (quote !== '"'))
    return '';
  /**
   Text between the opening quote and the next quote.
   */
  const parts = text.split(quote,);
  return parts.length < 3 ? '' : (parts[1] ?? '');
}

/**
 Returns the module specifier of one import declaration.

 @param statement - complete import declaration text with runs of whitespace collapsed

 @returns module specifier, or an empty string when none was found
 */
function moduleSpecifierOf(statement: string,): string {
  /**
   Parts around each `from` in the declaration.
   */
  const parts = statement.split(' from ',);
  if (parts.length > 1) {
    return quotedSpecifierAtStartOf(
      (parts.at(-1) ?? '').trimStart(),
    );
  }
  return quotedSpecifierAtStartOf(
    statement.slice('import'.length,).trimStart(),
  );
}

/**
 Finds a file's first runtime import that is neither a type import nor a
 `node:` module.

 @param source - text of a test file

 @returns module specifier of that import, or an empty string when absent
 */
function firstRuntimeImportOf(source: string,): string {
  /**
   State of the import declaration being read.
   */
  const reading = {
    open: false,
    statement: '',
  };
  for (const line of source.split('\n',)) {
    if (!reading.open) {
      if (!line.startsWith('import ',))
        continue;
      reading.open = true;
    }
    /**
     Trimmed text of this line.
     */
    const trimmed = line.trim();
    reading.statement = reading.statement === ''
      ? trimmed
      : `${reading.statement} ${trimmed}`;
    if (!reading.statement.endsWith(';',))
      continue;
    /**
     Complete import declaration.
     */
    const declaration = reading.statement;
    reading.open = false;
    reading.statement = '';
    if (declaration.startsWith('import type ',))
      continue;
    /**
     Module specifier imported by this declaration.
     */
    const specifier = moduleSpecifierOf(declaration,);
    if ((specifier === '') || specifier.startsWith('node:',))
      continue;
    return specifier;
  }
  return '';
}

/**
 Names one unit test file whose first runtime import is not the harness.

 @param root - folder that holds the path

 @param path - file path relative to the folder

 @returns the offending file and import, or an empty string when it obeys the rule
 */
async function offenderOfFileAt(root: string, path: string,): Promise<string> {
  /**
   Text of the file.
   */
  const source = await readFile(
    join(root, path,),
    'utf8',
  );
  /**
   First runtime import of the file.
   */
  const firstImport = firstRuntimeImportOf(source,);
  if (HARNESS_SPECIFIERS.has(firstImport,))
    return '';
  return `${path}: ${firstImport === '' ? 'no runtime import' : firstImport}`;
}

/**
 Names unit test files below a folder whose first runtime import is not the
 harness.

 @param root - folder to search for `*.unit.test.ts` files

 @returns each offending file path, relative to the folder, with its first
   runtime import
 */
async function filesWhoseFirstRuntimeImportIsNotHarness(root: string,): Promise<readonly string[]> {
  /**
   Unit test files below the folder.
   */
  const paths = (await Array.fromAsync(glob(
    '**/*.unit.test.ts',
    { cwd: root, },
  ),)).toSorted();
  /**
   Result for each file, empty when the file obeys the rule.
   */
  const results = await Promise.all(
    paths.map(path => offenderOfFileAt(root, path,),),
  );
  return results.filter(result => result !== '',);
}

await describe({
  name: 'unit test files load the harness first',
  children: [
    it({
      name: 'names no unit test file of this package whose first runtime import is not the harness',
      fn: async () => {
        /**
         Offending files found in this package.
         */
        const offenders = await filesWhoseFirstRuntimeImportIsNotHarness(PACKAGE_ROOT,);
        expect(offenders,).toEqual([],);
      },
    }),
    it({
      name: 'names a temporary file whose first non-node import is not the harness',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'mvm-import-order-',
        ),);
        await writeFile(
          join(folder.path, 'allowed-before-harness.unit.test.ts',),
          [
            "import type { Thing } from './thing.ts';",
            "import { join } from 'node:path';",
            "import { describe } from '@monochromatic-dev/test-harness-core/ts';",
            'void [null as Thing | null, join, describe];',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(folder.path, 'breaks-the-rule.unit.test.ts',),
          [
            "import { thing } from './package-code.ts';",
            "import { describe } from '@monochromatic-dev/test-harness-core/ts';",
            'void [thing, describe];',
            '',
          ].join('\n',),
        );
        expect(
          await filesWhoseFirstRuntimeImportIsNotHarness(folder.path,),
        ).toEqual([
          'breaks-the-rule.unit.test.ts: ./package-code.ts',
        ],);
      },
    }),
  ],
});
