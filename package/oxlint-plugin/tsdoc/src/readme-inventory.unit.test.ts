/**
 Guards the package README against the manifest and the source tree.

 The README title names the package and its Source files section inventories
 every non-test source file under `src`, as issue 1480 asks.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixture paths and markers

/** Package directory, one level above this test's source folder. */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/** Manifest naming the package the README title must match. */
const MANIFEST_FILE = join(PACKAGE_ROOT, 'package.json',);

/** Package README whose title and source inventory the tests read. */
const README_FILE = join(PACKAGE_ROOT, 'README.md',);

/** Source folder whose non-test modules the Source files section must name. */
const SOURCE_DIRECTORY = import.meta.dirname;

/** Extension every TypeScript module in the source tree carries. */
const SOURCE_EXTENSION = '.ts';

/** Marker that identifies a test module, excluded from the inventory. */
const TEST_FILE_MARKER = '.test.';

/** Heading opening the source inventory section of the README. */
const SOURCE_FILES_HEADING = '## Source files';

/** Heading prefix that closes the source inventory section. */
const HEADING_PREFIX = '## ';

/** Character delimiting a code token in the README source inventory. */
const BACKTICK = '`';

//endregion Fixture paths and markers

/**
 Reads the package name from `package.json`.

 @returns package name the README title names

 @example
 ```ts
 await manifestName();
 ```
 */
async function manifestName(): Promise<string> {
  const parsed: unknown = JSON.parse(
    await readFile(MANIFEST_FILE, 'utf8',),
  );
  if ((typeof parsed)
    !== 'object')
    throw new Error('package.json is not an object naming the package');
  if (parsed === null)
    throw new Error('package.json is not an object naming the package');
  if (!('name' in parsed))
    throw new Error('package.json is not an object naming the package');
  const { name, } = parsed;
  if ((typeof name)
    !== 'string')
    throw new Error('package.json name is not a string');
  return name;
}

/**
 Lists every non-test source module under `src`, relative to that folder.

 @param directory - source folder to walk

 @returns sorted relative module paths using `/` separators

 @example
 ```ts
 await sourceFiles(SOURCE_DIRECTORY);
 ```
 */
async function sourceFiles(directory: string,): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true, },);
  const nested = await Promise.all(entries.map(
    async function entryPath(entry,): Promise<string[]> {
      const path = join(directory, entry.name,);
      if (entry.isDirectory())
        return sourceFiles(path,);
      if (!entry.isFile())
        return [];
      if (!entry.name.endsWith(SOURCE_EXTENSION,))
        return [];
      if (entry.name.includes(TEST_FILE_MARKER,))
        return [];
      return [relative(SOURCE_DIRECTORY, path,).split(sep,).join('/',),];
    },
  ),);
  return nested.flat().toSorted();
}

/**
 Reads the Source files section of the README.

 @param readme - whole README text

 @returns text from the Source files heading to the next second-level heading

 @example
 ```ts
 sourceFilesSection(readme);
 ```
 */
function sourceFilesSection(readme: string,): string {
  const lines = readme.split('\n',);
  const headingLine = lines.indexOf(SOURCE_FILES_HEADING,);
  if (headingLine === (-1))
    throw new Error(`README has no ${SOURCE_FILES_HEADING} heading`);
  const body = lines.slice(headingLine + 1,);
  const nextHeading = body.findIndex(function startsNextSection(line,) {
    return line.startsWith(HEADING_PREFIX,);
  },);
  return (nextHeading === (-1) ? body : body.slice(0, nextHeading,))
    .join('\n',);
}

/**
 Lists the backticked code tokens in one text.

 @param text - Markdown text whose code spans are read

 @returns code tokens in source order

 @example
 ```ts
 backtickedTokens('`index.ts`');
 ```
 */
function backtickedTokens(text: string,): string[] {
  return text
    .split(BACKTICK,)
    .slice(1,)
    .filter(function isToken(_part, index,) {
      return ((index % 2)
        === 0);
    },);
}

await describe({
  name: 'README inventory',
  children: [
    it({
      name: 'titles the README with the package manifest name',
      fn: async () => {
        const name = await manifestName();
        const readme = await readFile(README_FILE, 'utf8',);
        const [title,] = readme.split('\n',);
        expect(title,).toBe(`# ${name}`,);
      },
    },),
    it({
      name: 'lists every non-test source file under the Source files heading',
      fn: async () => {
        const files = await sourceFiles(SOURCE_DIRECTORY,);
        const section = sourceFilesSection(
          await readFile(README_FILE, 'utf8',),
        );
        const listed = new Set(backtickedTokens(section,),);
        expect(files.length,).toBeGreaterThan(0,);
        expect(files.filter(function missing(file,) {
          return !listed.has(file,);
        },),)
          .toEqual([],);
      },
    },),
  ],
},);
