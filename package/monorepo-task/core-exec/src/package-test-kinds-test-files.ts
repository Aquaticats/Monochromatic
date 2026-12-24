/**
 Which tracked files are test files, by their names.

 A Rust file can also be a test file by what it declares, which the caller reads from its tokens.

 @module
 */

import { posix, } from 'node:path';

/**
 The language a test file is written in.
 */
export type TestLanguage = 'typescript' | 'rust' | 'kotlin';

/**
 How many path segments name a package's folder, as `package/<category>/<name>`.
 */
const PACKAGE_FOLDER_SEGMENTS = 3;

/**
 The extensions a TypeScript or JavaScript source ends in.
 */
export const SCRIPT_EXTENSIONS: readonly string[] = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.mjs',
  '.cjs',
];

/**
 What a TypeScript or JavaScript test file's name ends in before its extension.
 */
const SCRIPT_TEST_ENDINGS: readonly string[] = [
  '.test',
  '-test',
  '_test',
];

/**
 Folders inside a package that hold data for tests rather than tests.
 */
const DATA_FOLDERS: ReadonlySet<string> = new Set([
  'asset',
  'corpus',
  'fixture',
  'fixtures',
  'seed',
  'test-fixtures',
  'testdata',
],);

/**
 The category whose packages are data for other packages' tests.
 */
export const FIXTURE_CATEGORY = 'test-fixture';

/**
 The package folder a path stands in, empty for a path outside every package.

 @param path - a path from the repository root

 @returns `package/<category>/<name>`, or an empty text

 @example
 ```ts
 packageFolderOf('package/a/b/src/c.ts'); // 'package/a/b'
 ```
 */
export function packageFolderOf(path: string,): string {
  /**
   The path's segments.
   */
  const segments = path.split('/',);
  if ((segments[0] !== 'package') || (segments.length <= PACKAGE_FOLDER_SEGMENTS)) return '';
  return segments.slice(
    0,
    PACKAGE_FOLDER_SEGMENTS,
  )
    .join('/',);
}

/**
 Whether a path stands among data for tests, in a fixture package or a data folder.

 @param path - a path from the repository root

 @returns true when no file there is a test of its own

 @example
 ```ts
 isTestData('package/test-fixture/a/b.test.ts'); // true
 ```
 */
export function isTestData(path: string,): boolean {
  /**
   The path's segments.
   */
  const segments = path.split('/',);
  return (segments[1] === FIXTURE_CATEGORY)
    || segments.slice(
      PACKAGE_FOLDER_SEGMENTS,
      -1,
    )
      .some(function isDataFolder(segment,): boolean {
        return DATA_FOLDERS.has(segment,);
      },);
}

/**
 Whether a file's extension is a TypeScript or JavaScript one.

 @param path - a path

 @returns true for a script source

 @example
 ```ts
 isScript('a.mjs'); // true
 ```
 */
export function isScript(path: string,): boolean {
  return SCRIPT_EXTENSIONS.includes(posix.extname(path,),);
}

/**
 The language of a file whose name says it is a test file, empty otherwise.

 @param path - a path from the repository root

 @returns the language, or an empty text

 @example
 ```ts
 testLanguageByName('package/a/b/src/c.unit.test.ts'); // 'typescript'
 ```
 */
export function testLanguageByName(path: string,): TestLanguage | '' {
  if (isTestData(path,)) return '';
  /**
   The name without its extension.
   */
  const stem = posix.basename(
    path,
    posix.extname(path,),
  );
  if (isScript(path,)) return SCRIPT_TEST_ENDINGS.some(function endsAsTest(ending,): boolean {
    return stem.endsWith(ending,);
  },)
    ? 'typescript'
    : '';
  if (path.endsWith('.kt',)) return ((stem.endsWith('Test',) || stem.endsWith('Tests',))
      && (path.includes('/src/test/',) || path.includes('/src/androidTest/',)))
    ? 'kotlin'
    : '';
  if (!path.endsWith('.rs',)) return '';
  return (path.includes('/tests/',) || stem.endsWith('_test',) || stem.endsWith('_tests',) || (stem === 'tests'))
    ? 'rust'
    : '';
}
