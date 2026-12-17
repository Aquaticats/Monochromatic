/**
 Reads the Markdown documents and forbidden-strings appendixes the rule checker checks.
 */

import type { Dirent, } from 'node:fs';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import type {
  AppendixDocument,
  RuleDocument,
} from './agents-rules-types.ts';

/**
 Marks a forbidden-strings appendix or document file that is absent.
 */
export const FILE_ABSENT: unique symbol = Symbol('file is absent from this checkout',);

/**
 Folders under `package/` whose Markdown is not package documentation.
 */
const SKIPPED_PACKAGE_DIRECTORIES: ReadonlySet<string> = new Set([
  'node_modules',
  'target',
  'dist',
  '.git',
],);

/**
 Whether an error reports that a file or directory does not exist.

 @param error - caught value

 @returns whether the operating system reported ENOENT
 */
function isAbsentError(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Reads one optional text file.

 @param path - absolute path to read

 @returns its text, or {@link FILE_ABSENT} when the file is absent
 */
async function optionalTextOf({ path, }: { readonly path: string; },): Promise<string | typeof FILE_ABSENT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (isAbsentError(error,)) return FILE_ABSENT;
    throw error;
  }
}

/**
 Lists one directory, answering an empty list when it is absent.

 @param directory - absolute directory path

 @returns its entries, or an empty list when the directory is absent
 */
async function directoryEntriesOf({
  directory,
}: {
  readonly directory: string;
},): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      directory,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (isAbsentError(error,)) return [];
    throw error;
  }
}

/**
 Collects the package README and doc Markdown paths under one folder.

 @param directory - absolute folder to walk
 
 @param root - checkout root that relative paths are measured from
 
 @param paths - list the repository-relative paths are appended to
 */
async function walkPackageMarkdown({
  directory,
  root,
  paths,
}: {
  readonly directory: string;
  readonly root: string;
  readonly paths: string[];
},): Promise<void> {
  /**
   Directory entries to visit.
   */
  const entries = await directoryEntriesOf({ directory, },);
  await Promise.all(entries.map(async function visit(entry,) {
    if (entry.isSymbolicLink()) return;
    /**
     Absolute path of this entry.
     */
    const path = join(
      directory,
      entry.name,
    );
    if (entry.isDirectory()) {
      if (SKIPPED_PACKAGE_DIRECTORIES.has(entry.name,)) return;
      await walkPackageMarkdown({
        directory: path,
        root,
        paths,
      },);
      return;
    }
    if ((!entry.isFile()) || (!entry.name
      .endsWith('.md',))) return;
    /**
     Repository-relative path of this entry.
     */
    const relativePath = relative(
      root,
      path,
    )
      .replaceAll(
      '\\',
      '/',
      );
    /**
     Whether this entry is a package README.
     */
    const isReadme = entry.name === 'README.md';
    /**
     Whether this entry sits below a package doc folder.
     */
    const isDoc = `/${relativePath}`.includes('/doc/',);
    if (isReadme || isDoc) paths.push(relativePath,);
  },),);
}

/**
 Collects the rule documents and appendixes of one checkout.

 @param root - checkout root

 @returns the documents to check, in path order

 @example
 ```ts
 const sources = await collectRuleSources({ root: process.cwd() });
 ```
 */
export async function collectRuleSources({ root, }: { readonly root: string; },): Promise<{
  readonly files: readonly RuleDocument[];
  readonly appendices: readonly AppendixDocument[];
}> {
  /**
   Rule documents read so far.
   */
  const files: RuleDocument[] = [];
  /**
   Text of the root AGENTS.md, or the absent sentinel.
   */
  const agents = await optionalTextOf({ path: join(
    root,
    'AGENTS.md',
  ), },);
  if (agents !== FILE_ABSENT) files.push({
    path: 'AGENTS.md',
    text: agents,
  },);
  /**
   Folder holding the repository's skills.
   */
  const skillsRoot = join(
    root,
    '.agents',
    'skills',
  );
  /**
   Entries of the skills folder.
   */
  const skillEntries = await directoryEntriesOf({ directory: skillsRoot, },);
  /**
   Paths of each skill's SKILL.md file.
   */
  const skillPaths = skillEntries
    .filter(function isSkillDirectory(entry,) {
      return entry.isDirectory() && (!entry.isSymbolicLink());
    },)
    .map(function skillPath(entry,) {
      return join(
        skillsRoot,
        entry.name,
        'SKILL.md',
      );
    },);
  /**
   Skill documents read in parallel, absent files marked.
   */
  const skillDocuments = await Promise.all(skillPaths.map(async function readSkill(path,) {
    /**
     Skill file text, or the absent sentinel.
     */
    const text = await optionalTextOf({ path, },);
    if (text === FILE_ABSENT) return FILE_ABSENT;
    return {
      path: relative(
        root,
        path,
      )
        .replaceAll(
        '\\',
        '/',
        ),
      text,
    };
  },),);
  for (const document of skillDocuments) {
    if (document !== FILE_ABSENT) files.push(document,);
  }
  /**
   Repository-relative paths of package README and doc Markdown files.
   */
  const packagePaths: string[] = [];
  await walkPackageMarkdown({
    directory: join(
      root,
      'package',
    ),
    root,
    paths: packagePaths,
  },);
  /**
   Package Markdown documents read in parallel.
   */
  const packageDocuments = await Promise.all(packagePaths.toSorted()
    .map(async function readPackageDocument(relativePath,) {
    /**
     Package document text.
     */
      const text = await readFile(
        join(
          root,
          relativePath,
        ),
        'utf8',
      );
      return {
        path: relativePath,
        text,
      };
    },),);
  files.push(...packageDocuments,);
  /**
   Forbidden-strings appendixes read from the checkout.
   */
  const appendices: AppendixDocument[] = [];
  /**
   Repository-relative path of the committed shared appendix.
   */
  const sharedPath = 'forbidden-strings.append.txt';
  /**
   Shared appendix text, or the absent sentinel.
   */
  const shared = await optionalTextOf({ path: join(
    root,
    sharedPath,
  ), },);
  if (shared !== FILE_ABSENT) appendices.push({
    path: sharedPath,
    text: shared,
  },);
  /**
   Repository-relative path of the optional local appendix.
   */
  const localPath = 'forbidden-strings.append.local.txt';
  /**
   Local appendix text, or the absent sentinel.
   */
  const local = await optionalTextOf({ path: join(
    root,
    localPath,
  ), },);
  if (local !== FILE_ABSENT) appendices.push({
    path: localPath,
    text: local,
  },);
  return {
    files,
    appendices,
  };
}
