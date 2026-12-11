/**
 One source folder's files, each with its text, and the `#[path]` declarations of the whole source tree.

 A `#[path]` line names the file a module is declared by, which is how a module declares the controls beside it and how a
 file declares the modules it was split into, so those declarations are the first of the three places a sidecar's subject
 is found. The walk enters each folder once and never descends a link (`sourceTreeFiles`), so a folder whose `uses/` links
 point back into the tree is read once per file rather than once per chain of links above it.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import { PlacementDataError, } from './native-source-folder-placement-placement-data-error.ts';
import { testTargetRootsOf, } from './native-source-folder-placement-reading-the-crates-manifest.ts';
import {
  isSidecar,
  moduleOfFile,
} from './native-source-folder-placement-the-names-of-a-file.ts';
import type { SourceFile, } from './native-source-folder-placement.ts';
import { isMissingPathError, } from './native-gate-paths.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 Reads the files of one source folder, each with its text, the `#[path]` declarations of the whole source tree, and the
 test target roots the crate's manifest names.

 The walk is `sourceTreeFiles`, which enters each folder once and never descends a link, so a folder whose `uses/` links
 point back into the tree is read once per file rather than once per chain of links above it. The manifest is read once
 here beside the `#[path]` declarations, because both name a subject a file of the folder follows and neither changes
 between two files of one folder.

 @param crateRoot - the crate's root

 @param folder - the source folder's path under `src/`

 @returns the folder's Rust files, the source file each sidecar name is declared by, and each file's own test target fact

 @throws Error when a folder of the tree cannot be read

 @example
 ```ts
 const read = await readSourceFiles({ crateRoot: '/repo/package/git-policy/cli', folder: 'lock' });
 ```
 */
export async function readSourceFiles({
  crateRoot,
  folder,
}: {
  readonly crateRoot: string;
  readonly folder: string;
},): Promise<{
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
}> {
  /**
   The folder of the tree this walk enters.
   */
  const folderPath: string = join(
    crateRoot,
    'src',
    folder,
  );
  /**
   The folder's files, or a refusal naming the folder when the crate holds none of that name.
   */
  const paths = await theFolderSFiles({
    folder,
    folderPath,
  },);
  /**
   The test target roots the crate's manifest names, which stand at a path under `src/` like every other source file.
   */
  const testTargets: ReadonlySet<string> = await testTargetRootsOf({ crateRoot, },);
  /**
   Every file whose `#[path]` line names each name, read once beside the manifest: a sidecar follows one declarer, and two
   declarers are refused rather than picked between.
   */
  const declarers: ReadonlyMap<string, readonly string[]> = await readPathDeclarations({ crateRoot, },);
  /**
   The Rust files of the walk, each with its whole text, read together so one instruction waits on the kernel once.
   */
  const rustFiles: readonly {
    readonly path: string;
    readonly text: string
  }[] = await Promise.all(
    paths.filter(function isRust(path): boolean {
      return path.endsWith('.rs',);
    },)
      .map(async function textOf(path): Promise<{
        readonly path: string;
        readonly text: string
      }> {
        return {
          path,
          text: await readFile(
            path,
            'utf8',
          ),
        };
      },),
  );
  /**
   The folder's own Rust files, in the walk's order, each by its path under the folder it stands in, so a folder that
   holds folders of its own places each file by the name it stands under and not by a flattened one.
   */
  const files: readonly SourceFile[] = rustFiles.map(function oneFile({
    path,
    text
  }): SourceFile {
    /**
     The file's path below the source folder, which the path under `src/` is built from.
     */
    const belowTheFolder: string = relative(
      folderPath,
      path,
    );
    /**
     The file's path under `src/`, which is the path a decided row and the manifest's own path are keyed by.
     */
    const underSource: string = `${folder}/${belowTheFolder}`;
    return {
      path: underSource,
      module: moduleOfFile({ file: path, },),
      text,
      sidecar: isSidecar({ file: path, },),
      testTarget: testTargets.has(underSource,),
      declaredBy: declarers.get(`${moduleOfFile({ file: path, },)}.rs`,)
        ?? [],
    };
  },);
  return {
    files,
    declarations: theLastDeclarerOfEachName({ declarers, },),
  };
}

/**
 The files below one source folder, or the refusal that names a folder the crate does not hold.

 @param folder - the source folder's path under `src/`, for the refusal

 @param folderPath - the folder the walk enters

 @returns every file the walk found, in its own order

 @throws PlacementDataError when the crate holds no folder of that name

 @example
 ```ts
 await theFolderSFiles({ folder: 'lock', folderPath: '/repo/package/git-policy/cli/src/lock' });
 ```
 */
async function theFolderSFiles({
  folder,
  folderPath,
}: {
  readonly folder: string;
  readonly folderPath: string;
},): Promise<readonly string[]> {
  try {
    return await sourceTreeFiles({ root: folderPath, },);
  }
  catch (error) {
    if (!isMissingPathError({ error, },)) throw error;
    throw new PlacementDataError(`the source folder '${folder}' is not in this crate: '${folderPath}' holds nothing`,);
  }
}

/**
 Every `#[path]` line of the crate's sources, as the name it declares to every file that declares it.

 A sidecar's subject is the file whose `#[path]` line names it, and a name-only rule would miss the sidecars whose names do
 not begin with their subject's. One name may be declared by more than one file, and the reading keeps every declarer in the
 order the walk gives them, so a caller can refuse two of them by name instead of picking one.

 @param crateRoot - the crate's root, whose `src/` is walked once

 @returns the declaring files' paths for each declared name, in the walk's order

 @example
 ```ts
 const declarers = await readPathDeclarations({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function readPathDeclarations({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlyMap<string, readonly string[]>> {
  /**
   Every file of the crate's source tree, in the walk's order.
   */
  const allPaths: readonly string[] = await sourceTreeFiles({
    root: join(
      crateRoot,
      'src',
    ),
  },);
  /**
   The sources, which are the files this reading asks for a `#[path]` line.
   */
  const sources: readonly string[] = allPaths.filter(function isRust(path): boolean {
    return path.endsWith('.rs',);
  },);
  /**
   Each source's text, read together so one instruction waits on the kernel once rather than once per file.
   */
  const texts: readonly string[] = await Promise.all(sources.map(async function textOf(path): Promise<string> {
    return await readFile(
      path,
      'utf8',
    );
  },),);
  return pathDeclarationsIn({
    files: sources.map(function oneSource(
      path,
      at
    ): {
      readonly path: string;
      readonly text: string
    } {
      return {
        path: relative(
          join(
            crateRoot,
            'src',
          ),
          path,
        ),
        text: texts[at] ?? '',
      };
    },),
  },);
}

/**
 Every `#[path]` line of the texts a walk has already read, as the name it declares to every file that declares it.

 The reading of a declaration is text alone, so a caller that holds the crate's sources reads the declarations from them
 rather than reading every file a second time, and one parser serves both.

 @param files - each source's path, which a declarer is named by, and its whole text

 @returns the declaring files' paths for each declared name, in the order the walk gives them

 @example
 ```ts
 const declarers = pathDeclarationsIn({ files: [{ path: 'lock/a.rs', text: '#[path = "a_tests.rs"]' }] });
 ```
 */
export function pathDeclarationsIn({ files, }: {
  readonly files: readonly {
    readonly path: string;
    readonly text: string
  }[];
},): ReadonlyMap<string, readonly string[]> {
  /**
   The declaring files' paths for each declared name, which every `#[path]` line of the texts gives.
   */
  const declarers = new Map<string, string[]>();
  for (const file of files) {
    for (const name of pathNamesIn({ text: file.text, },)) {
      /**
       The declaring files already read of that name.
       */
      const held: string[] = declarers.get(name,)
        ?? [];
      held.push(file.path,);
      declarers.set(
        name,
        held,
      );
    }
  }
  return declarers;
}

/**
 Every name a text's `#[path = "..."]` lines give, in the order the text writes them.

 The attribute is read as the pieces it is written with - its own name, a quote, the name, a quote and the bracket that
 closes it - so no regular expression stands here and the reading finds exactly the strings the attribute writes.

 @param text - one source's whole text

 @returns the name of each `#[path]` line, in the order the text writes them

 @example
 ```ts
 const names = pathNamesIn({ text: '#[path = "a_tests.rs"]' }); // ['a_tests.rs']
 ```
 */
function pathNamesIn({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The words the attribute opens with, which no other line of a Rust source writes.
   */
  const opens = '#[path = "';
  /**
   The names found so far.
   */
  const names: string[] = [];
  /**
   Where the last name was found, and where the search for the next one begins.
   */
  const found = { at: text.indexOf(opens,), };
  while (found.at !== (-1)) {
    /**
     Where the name begins, and where its quote closes it.
     */
    const from = found.at + opens.length;
    /**
   Where the name's closing quote stands, and nothing when the attribute has no closing quote.
   */
    const closes = text.indexOf(
      '"',
      from,
    );
    if ((closes !== (-1)) && (text.charAt(closes + 1,) === ']')
      && (closes > from)) {
      names.push(text.slice(
        from,
        closes,
      ),);
    }
    found.at = text.indexOf(
      opens,
      from,
    );
  }
  return names;
}

/**
 The one declaring file of each name a `#[path]` line gives, as the map a sidecar's subject is read from.

 A name two files declare keeps the later one, as the tree's walk gives them, which is what this reading answered before it
 counted the declarers of every name: a caller that reads a sidecar's subject alone keeps that answer, and the reading that
 refuses two declarers reads them from the file's own `declaredBy`.

 @param declarers - every file whose `#[path]` line names each name, in the tree's walk order

 @returns the declaring file of each name, and the empty text for a name no file holds

 @example
 ```ts
 const declarations = theLastDeclarerOfEachName({ declarers: new Map([['a_tests.rs', ['lock/a.rs']]]) });
 ```
 */
export function theLastDeclarerOfEachName({ declarers, }: {
  readonly declarers: ReadonlyMap<string, readonly string[]>;
},): ReadonlyMap<string, string> {
  /**
   The declaring file of each name.
   */
  const declarations = new Map<string, string>();
  for (const [name, declaring] of declarers) {
    declarations.set(
      name,
      declaring.at(-1,) ?? '',
    );
  }
  return declarations;
}
