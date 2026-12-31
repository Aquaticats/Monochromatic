/**
 Names the unit test files of every package that sets `"emptyHomeForTests": true`
 in its manifest whose first runtime import is not the test harness.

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

/**
 Module specifiers of the harness entry that a test file may import first.
 */
const HARNESS_SPECIFIERS: ReadonlySet<string> = new Set([
  '@monochromatic-dev/test-harness-core',
  '@monochromatic-dev/test-harness-core/ts',
],);

/**
 Folders a walk over a package leaves out.
 */
const SKIPPED_FOLDERS: ReadonlySet<string> = new Set([
  'dist',
  'node_modules',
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
      (parts.at(-1,) ?? '').trimStart(),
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
 Every file in a folder tree whose name ends with one suffix, without walking
 into `node_modules` or `dist`.

 @param folder - folder to walk

 @param suffix - ending a wanted file name has

 @returns absolute paths of the matching files
 */
async function filesEndingWith(folder: string, suffix: string,): Promise<readonly string[]> {
  /**
   Matching files found so far.
   */
  const files: string[] = [];
  /**
   Folders still to walk.
   */
  const pending: string[] = [folder,];
  while (pending.length > 0) {
    /**
     Next folder to read.
     */
    const current = pending.pop();
    if (current === undefined) break;
    for (const entry of await readdir(
      current,
      { withFileTypes: true, },
    )) {
      if (SKIPPED_FOLDERS.has(entry.name)) continue;
      /**
       Path of this entry.
       */
      const path = join(current, entry.name,);
      if (entry.isDirectory()) pending.push(path,);
      else if (entry.isFile() && entry.name.endsWith(suffix,)) files.push(path,);
    }
  }
  return files.toSorted();
}

/**
 Folders whose manifest opts the package in to an empty home for its test files.

 @param repositoryRoot - folder holding the `package` folder

 @returns absolute paths of those package folders
 */
async function packageFoldersWithEmptyHome(repositoryRoot: string,): Promise<readonly string[]> {
  /**
   Folders whose manifest sets the empty-home field.
   */
  const folders: string[] = [];
  /**
   Folders still to walk.
   */
  const pending: string[] = [join(repositoryRoot, 'package',),];
  while (pending.length > 0) {
    /**
     Next folder to read.
     */
    const current = pending.pop();
    if (current === undefined) break;
    /**
     Entries of this folder.
     */
    const entries = await readdir(
      current,
      { withFileTypes: true, },
    );
    if (entries.some(entry => entry.isFile() && (entry.name === 'package.json'),)) {
      /**
       Parsed manifest of this folder.
       */
      const parsed: unknown = JSON.parse(await readFile(join(
        current,
        'package.json',
      ), 'utf8',),);
      if (((typeof parsed) === 'object')
        && (parsed !== null)
        && ('emptyHomeForTests' in parsed)
        && (parsed.emptyHomeForTests === true)) folders.push(current,);
    }
    for (const entry of entries) {
      if (!entry.isDirectory() || SKIPPED_FOLDERS.has(entry.name)) continue;
      pending.push(join(current, entry.name,),);
    }
  }
  return folders.toSorted();
}

/**
 Names one unit test file whose first runtime import is not the harness.

 @param file - absolute path of the test file

 @param packagePath - package folder relative to the repository root

 @param packageFolder - absolute path of the package folder

 @returns the offending file and import, or an empty string when it obeys the rule
 */
async function offenderOfFile({
  file,
  packageFolder,
  packagePath,
}: {
  readonly file: string;
  readonly packageFolder: string;
  readonly packagePath: string;
},): Promise<string> {
  /**
   First runtime import of the file.
   */
  const firstImport = firstRuntimeImportOf(await readFile(file, 'utf8',),);
  if (HARNESS_SPECIFIERS.has(firstImport,)) return '';
  /**
   File path relative to the package folder.
   */
  const filePath = relative(packageFolder, file,).split(sep,)
    .join('/',);
  return `${packagePath}: ${filePath}: ${firstImport === '' ? 'no runtime import' : firstImport}`;
}

/**
 Names unit test files of every package that opts an empty home in for its
 tests whose first runtime import is not the test harness.

 @param repositoryRoot - folder holding the `package` folder

 @returns one line per offending file, naming its package, the file and the
   first runtime import
 */
export async function unitTestFilesViolatingTheHarnessFirstRuleIn(repositoryRoot: string,): Promise<readonly string[]> {
  /**
   Packages whose manifest sets the empty-home field.
   */
  const folders = await packageFoldersWithEmptyHome(repositoryRoot,);
  /**
   Test files of those packages, each with its package folder.
   */
  const files = (await Promise.all(folders.map(async function filesOfPackage(folder: string,) {
    return (await filesEndingWith(folder, '.unit.test.ts',)).map(file => ({
      file,
      packageFolder: folder,
      packagePath: relative(repositoryRoot, folder,).split(sep,)
        .join('/',),
    }),);
  },),)).flat();
  /**
   What each file gave, empty when it obeys the rule.
   */
  const offenders = await Promise.all(files.map(file => offenderOfFile(file,),),);
  return offenders.filter(offender => offender !== '',).toSorted();
}
