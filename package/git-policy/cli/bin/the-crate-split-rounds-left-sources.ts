/**
 The reads every predicate of the crate split's rounds stands on: the walk of the crate's sources, the small questions
 asked of one file or one folder, and the line scanners that keep the readings free of regular expressions.

 A reading never reads the tree twice. The walk is taken once by `readCrateSources`, and a predicate that needs a file's
 text is handed it rather than reading it again.
 */
import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type CrateSources,
  PACKAGE_FOLDER,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

//region The walk of the crate's sources

/**
 Read every file of the program crate's source tree once, and hold the Rust sources' text.

 The walk is `sourceTreeFiles`, which enters each folder once and never descends the `uses/` links every source folder
 holds, because a recursive read of this tree reaches one file once per chain of links above it.

 @param context - repository root whose crate is read

 @returns every file, the Rust sources, and their text

 @throws Error when a folder of the tree cannot be read

 @example
 ```ts
 const sources = await readCrateSources({ root: '/repo' });
 ```
 */
export async function readCrateSources(context: ReadingContext,): Promise<CrateSources> {
  /**
   Folder holding the program crate's sources.
   */
  const sourceRoot = sourceRootOf(context,);
  /**
   Everything under that folder, links not descended.
   */
  const files = await sourceTreeFiles({ root: sourceRoot, },);
  /**
   The Rust sources among them, which is what a reading of the code walks.
   */
  const sources = files.filter(function isRust(file) {
    return file.endsWith('.rs',);
  },);
  /**
   Each source's text, read together so one instruction waits on the kernel once rather than once per file.
   */
  const read = await Promise.all(sources.map(async function textOf(source) {
    return {
      source,
      text: await readText({ path: source, },),
    };
  },),);
  /**
   The same texts, keyed by each source's own absolute path.
   */
  const texts = new Map(read.map(function pairOf(one: {
    readonly source: string;
    readonly text: string;
  },) {
    return [
      one.source,
      one.text,
    ] as const;
  },),);
  return {
    files,
    sources,
    texts,
  };
}

/**
 The folder a crate's sources stand in, under the package folder it holds.

 Every path the command names inside a crate starts with it, and the reading of a lifted library's packages spells it the
 same way, so it is exported once here rather than written inline by each reading.
 */
export const SOURCE_FOLDER = 'src';

/**
 The folder the program crate's sources sit in.

 @param context - repository root whose crate is read

 @returns absolute path of the crate's `src` folder

 @example
 ```ts
 const sourceRoot = sourceRootOf({ root: '/repo' });
 ```
 */
export function sourceRootOf(context: ReadingContext,): string {
  return join(
    context.root,
    PACKAGE_FOLDER,
    SOURCE_FOLDER,
  );
}

//endregion The walk of the crate's sources

//region One file or one folder, asked about

/**
 Read one file of the tree as text.

 @param path - absolute path of the file

 @returns its text

 @throws Error when the file cannot be read, which the caller reports as the tool failure it is

 @example
 ```ts
 const text = await readText({ path: '/repo/doc/planning/cli-git-source-layout-groups.json' });
 ```
 */
export async function readText({ path, }: {
  readonly path: string;
},): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Whether a file of the tree stands.

 A path that is not there, a path whose parent is not there and a path this account may not read all answer the same
 thing: the predicates that ask name a file whose absence is the round's own finding, not a failure to report.

 @param path - absolute path to ask about

 @returns true when the kernel answers that a file is there

 @example
 ```ts
 const stands = await exists({ path: '/repo/package/git-policy/cli/Cargo.toml' });
 ```
 */
export async function exists({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  /**
   What the kernel answered about the path.
   */
  const [answered,] = await Promise.allSettled([stat(path,),],);
  return (answered.status === 'fulfilled')
    && answered.value
      .isFile();
}

/**
 Whether a path of the tree is a folder.

 @param path - absolute path to ask about

 @returns true when the kernel answers that a directory is there

 @example
 ```ts
 const stands = await isDirectory({ path: '/repo/package/git-policy/cli/src/native/lock' });
 ```
 */
export async function isDirectory({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  /**
   What the kernel answered about the path.
   */
  const [answered,] = await Promise.allSettled([stat(path,),],);
  return (answered.status === 'fulfilled')
    && answered.value
      .isDirectory();
}

/**
 Whether a library stands: its package folder holds a manifest of its own, and that manifest declares a package.

 A file named `Cargo.toml` that declares no package is not a library the plan lifted, so the reading asks for the
 declaration rather than for the name.

 @param path - absolute path of the manifest the library would publish itself with

 @returns true when the manifest stands and declares a package

 @example
 ```ts
 const stands = await manifestStands({ path: '/repo/package/safe-file-saving/core-rust/Cargo.toml' });
 ```
 */
export async function manifestStands({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  if (!await exists({ path, },))
    return false;
  return (await readText({ path, },)).includes('[package]',);
}

//endregion One file or one folder, asked about
