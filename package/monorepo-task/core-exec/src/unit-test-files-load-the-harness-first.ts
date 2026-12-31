#!/usr/bin/env node

/**
 Checks that every unit test file of a package whose manifest sets
 `"emptyHomeForTests": true` loads `@monochromatic-dev/test-harness-core` before
 any other runtime import, so the empty home stands before code of the package
 loads.

 Reads every package manifest below `package/` and the unit test files of the
 packages that opt in, without walking `node_modules` or `dist`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/unit-test-files-load-the-harness-first.ts
 ```
 */

/* oxlint-disable eslint/no-await-in-loop -- a folder walk reads each directory once the listing of its parent named it. */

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
 What a breaking file has to do, in one sentence.
 */
const WHAT_TO_DO = 'import @monochromatic-dev/test-harness-core/ts before any other code of the package, '
  + 'because the empty home has to stand before that code loads.';

/**
 How many parts one quoted specifier splits into: before the opening quote, between the quotes and after the closing
 quote.
 */
const QUOTED_SPECIFIER_PARTS = 3;

/**
 One unit test file and the package folder it stands in.
 */
type TestFileCandidate = {
  /**
   Absolute path of the test file.
   */
  readonly file: string;
  /**
   Absolute path of the package folder.
   */
  readonly packageFolder: string;
  /**
   Package folder relative to the repository root.
   */
  readonly packagePath: string;
};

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
  const parts = text
    .split(quote,);
  if (parts.length < QUOTED_SPECIFIER_PARTS) return '';
  return parts[1] ?? '';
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
  const parts = statement
    .split(' from ',);
  if (parts.length > 1) {
    return quotedSpecifierAtStartOf(
      (parts.at(-1,) ?? '')
        .trimStart(),
    );
  }
  return quotedSpecifierAtStartOf(
    statement
      .slice('import'.length,)
      .trimStart(),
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
  for (const line of source
    .split('\n',)) {
    if (!reading.open) {
      if (!line.startsWith('import ',))
        continue;
      reading.open = true;
    }
    /**
     Trimmed text of this line.
     */
    const trimmed = line
      .trim();
    reading.statement = reading.statement === ''
      ? trimmed
      : `${reading.statement} ${trimmed}`;
    /**
     Whether this line completes the declaration.
     */
    const complete = reading.statement
      .endsWith(';',);
    if (!complete) continue;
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
async function filesEndingWith({
  folder,
  suffix,
}: {
  readonly folder: string;
  readonly suffix: string;
},): Promise<readonly string[]> {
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
    const current = pending
      .pop();
    if (current === undefined) break;
    /**
     Entries of this folder.
     */
    const entries = await readdir(
      current,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      if (SKIPPED_FOLDERS.has(entry.name,)) continue;
      /**
       Path of this entry.
       */
      const path = join(
        current,
        entry.name,
      );
      if (entry.isDirectory()) pending.push(path,);
      else if (entry.isFile()) {
        /**
         Whether this file's name has the wanted ending.
         */
        const wanted = entry.name
          .endsWith(suffix,);
        if (wanted) files.push(path,);
      }
    }
  }
  return files
    .toSorted();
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
  const pending: string[] = [
    join(
      repositoryRoot,
      'package',
    ),
  ];
  while (pending.length > 0) {
    /**
     Next folder to read.
     */
    const current = pending
      .pop();
    if (current === undefined) break;
    /**
     Entries of this folder.
     */
    const entries = await readdir(
      current,
      { withFileTypes: true, },
    );
    /**
     Whether this folder holds a manifest.
     */
    let hasManifest = false;
    for (const entry of entries) {
      if (entry.isFile() && (entry.name === 'package.json')) hasManifest = true;
    }
    if (hasManifest) {
      /**
       Parsed manifest of this folder.
       */
      const parsed: unknown = JSON.parse(
        await readFile(
          join(
            current,
            'package.json',
          ),
          'utf8',
        ),
      );
      if (((typeof parsed) === 'object')
        && (parsed !== null)
        && ('emptyHomeForTests' in parsed)
        && (parsed.emptyHomeForTests === true)) folders.push(current,);
    }
    for (const entry of entries) {
      if ((!entry.isDirectory()) || SKIPPED_FOLDERS.has(entry.name,)) continue;
      pending.push(
        join(
          current,
          entry.name,
        ),
      );
    }
  }
  return folders
    .toSorted();
}

/**
 Names one unit test file whose first runtime import is not the harness.

 @param file - absolute path of the test file

 @param packageFolder - absolute path of the package folder

 @param packagePath - package folder relative to the repository root

 @returns the offending file and what to do, or an empty string when it obeys the rule
 */
async function offenderOfFile({
  file,
  packageFolder,
  packagePath,
}: TestFileCandidate,): Promise<string> {
  /**
   First runtime import of the file.
   */
  const firstImport = firstRuntimeImportOf(
    await readFile(
      file,
      'utf8',
    ),
  );
  if (HARNESS_SPECIFIERS.has(firstImport,)) return '';
  /**
   File path relative to the package folder.
   */
  const filePath = relative(
    packageFolder,
    file,
  )
    .split(sep,)
    .join('/',);
  return `${packagePath}: ${filePath} reads ${firstImport === '' ? 'no runtime import' : firstImport} first; ${WHAT_TO_DO}`;
}

/**
 Names unit test files of every package that opts an empty home in for its
 tests whose first runtime import is not the test harness.

 @param repositoryRoot - folder holding the `package` folder

 @returns one line per offending file, naming its package, the file, its first
   runtime import and what to do

 @example
 ```ts
 await unitTestFilesViolatingTheHarnessFirstRuleIn(process.cwd());
 ```
 */
export async function unitTestFilesViolatingTheHarnessFirstRuleIn(repositoryRoot: string,): Promise<readonly string[]> {
  /**
   Packages whose manifest sets the empty-home field.
   */
  const folders = await packageFoldersWithEmptyHome(repositoryRoot,);
  /**
   Test files of those packages, each with its package folder.
   */
  const files: readonly TestFileCandidate[] = (await Promise.all(folders
    .map(async function filesOfPackage(folder: string,): Promise<readonly TestFileCandidate[]> {
      /**
       Unit test files below this package folder.
       */
      const found = await filesEndingWith({
        folder,
        suffix: '.unit.test.ts',
      },);
      return found
        .map(function candidateOf(file: string,): TestFileCandidate {
          return {
            file,
            packageFolder: folder,
            packagePath: relative(
              repositoryRoot,
              folder,
            )
              .split(sep,)
              .join('/',),
          };
        },);
    },),)).flat();
  /**
   What each file gave, empty when it obeys the rule.
   */
  const offenders = await Promise.all(files
    .map(offenderOfFile,),);
  return offenders
    .filter(function isOffender(offender: string,): boolean {
      return offender !== '';
    },)
    .toSorted();
}

if (import.meta.main) {
  /**
   Findings of the repository this process works in.
   */
  const findings = await unitTestFilesViolatingTheHarnessFirstRuleIn(process.cwd(),);
  for (const finding of findings) console.log(finding,);
  if (findings.length > 0) process.exitCode = 1;
}
