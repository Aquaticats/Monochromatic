/**
 The crate's list of the names another crate can reach, read for a reading that has to know which of them a release
 publishes: `source_guard/items_nameable_from_outside_release.txt`.

 A line of that list names one item three ways, `<module path> <kind> <name>`, or a re-export as
 `<module path> pub use <target>::<published name>`; a module path is the item's module read from the crate's library root,
 and the root itself is written `crate`. The list's own reader compares whole entry lines, so this reading builds the line a
 declaration would take and asks whether the list holds it, which matches the module path and the name and never the name
 alone: two items of one kind and name in two modules are two entries.

 The module path of a file is read from the library root the tree holds, which is the folder of the crate's `lib.rs` and is
 `src/native` while the crate keeps that level and `src` once the level has left. Data that holds no `lib.rs`, as a fixture
 tree does, reads its whole source root as the module root.
 */
import {
  basename,
  dirname,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  entryLines,
  nameInTree,
  oneLine,
} from './the-crate-split-rounds-left-lines.ts';
import {
  type CrateSources,
  INDEX_FILE_NAMES,
} from './the-crate-split-rounds-left-reading.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

//region The list, and what it answers

/**
 The file the crate's published names stand in, beside the control that holds the crate's published surface to it.
 */
export const PUBLISHED_NAMES_FILE = 'items_nameable_from_outside_release.txt';

/**
 The folder the guard of the published surface stands in, which is where the list stands beside it.
 */
const GUARD_FOLDER = 'source_guard';

/**
 The word the list writes for the library root itself, which is the module path of a name the root publishes.
 */
export const THE_ROOT = 'crate';

/**
 The kind a function takes in the list, which is the only kind a byte test is published as.
 */
export const FUNCTION_KIND = 'fn';

/**
 The characters a module path is written with, between the names of its modules.
 */
const MODULE_SEPARATOR = '::';

/**
 The names one release publishes: every entry line the list holds, and the refusal when no list could be read.
 */
export type PublishedNames = {
  /**
   Every entry line, trimmed as the list writes it, which is what the list's own reader compares a published name with.
   */
  readonly entries: ReadonlySet<string>;
  /**
   Why no list could be read, which is absent when one was.
   */
  readonly problem?: string;
};

//endregion The list, and what it answers

//region Where a file's module path begins, and the line it would take

/**
 The folder one crate's module paths are read from: the folder of the shallowest `lib.rs` under the crate's sources.

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns absolute path of the folder the library root stands in, and the source root itself for a tree that holds no
 `lib.rs`

 @example
 ```ts
 const root = moduleRootOf({ sources, sourceRoot: '/repo/package/git-policy/cli/src' });
 ```
 */
export function moduleRootOf({
  sources,
  sourceRoot,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): string {
  /**
   The library root the walk reached, and the folder it stands in.
   */
  const root = {
    folder: sourceRoot,
    depth: Number.POSITIVE_INFINITY,
  };
  for (const file of sources.files) {
    if (basename(file,) !== 'lib.rs')
      continue;
    /**
     This file's folder.
     */
    const folder = dirname(file,);
    /**
     How many folders deep that folder stands below the source root, the root itself being none.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: folder,
    },);
    /**
     How deep that folder stands, the source root itself being none.
     */
    const depth = under === '' ? 0 : under.split('/',)
      .length;
    if (depth >= root.depth)
      continue;
    root.folder = folder;
    root.depth = depth;
  }
  return root.folder;
}

/**
 The module path one source file publishes from the crate's library root, as a line of the published list writes it.

 A file whose name is an index file's publishes its own folder's module, and the root's own files publish the root, which
 the list writes `crate`.

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @param source - absolute path of the file whose module path is wanted

 @returns the names of the modules between the crate root and the file's own item

 @example
 ```ts
 const names = moduleNamesOf({ sources, sourceRoot: '/repo/package/git-policy/cli/src', source: '/repo/package/git-policy/cli/src/native/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/finding_bytes_in_a_slice.rs' });
 ```
 */
export function moduleNamesOf({
  sources,
  sourceRoot,
  source,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly source: string;
},): readonly string[] {
  /**
   The file's path under the folder the module paths are read from.
   */
  const under = nameInTree({
    root: moduleRootOf({
      sources,
      sourceRoot,
    },),
    path: source,
  },);
  /**
   The names of the modules the file stands inside, its own name last.
   */
  const names = under.split('/',);
  /**
   The file's own name, which is kept only where it names a module of its own.
   */
  const own = names.at(-1) ?? '';
  /**
   Whether the file is its folder's index file, which publishes the folder's module and no module of its own name.
   */
  const isIndex = own.endsWith('.rs',)
    && INDEX_FILE_NAMES.includes(own,);
  /**
   The module names themselves.
   */
  return (isIndex ? names.slice(
    0,
    -1,
  ) : names).map(function withoutExtension(name) {
    return name.endsWith('.rs',) ? name.slice(
      0,
      -'.rs'.length,
    ) : name;
  },);
}

/**
 The module path one source file publishes from the crate's library root, as a line of the published list writes it.

 A file whose name is an index file's publishes its own folder's module, and the root's own files publish the root, which
 the list writes `crate`.

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @param source - absolute path of the file whose module path is wanted

 @returns the module path, with `::` between the names, and `crate` for the root itself

 @example
 ```ts
 const chain = modulePathOf({ sources, sourceRoot: '/repo/package/git-policy/cli/src', source: '/repo/package/git-policy/cli/src/native/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/finding_bytes_in_a_slice.rs' });
 ```
 */
export function modulePathOf({
  sources,
  sourceRoot,
  source,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly source: string;
},): string {
  /**
   The names of the modules between the root and the file's own item.
   */
  const names = moduleNamesOf({
    sources,
    sourceRoot,
    source,
  },);
  return names.length === 0 ? THE_ROOT : names.join(MODULE_SEPARATOR,);
}

/**
 The entry line a function of one file would take in the published list, which is how this reading matches a name the
 release publishes.

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @param source - absolute path of the file that declares the function

 @param name - the function's own name

 @returns the line the list would hold for it, as the list writes one

 @example
 ```ts
 const line = publishedKeyOf({ sources, sourceRoot: '/repo/package/git-policy/cli/src', source: '/repo/package/git-policy/cli/src/native/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/finding_bytes_in_a_slice.rs', name: 'is_slash' });
 ```
 */
export function publishedKeyOf({
  sources,
  sourceRoot,
  source,
  name,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly source: string;
  readonly name: string;
},): string {
  return `${
    modulePathOf({
      sources,
      sourceRoot,
      source,
    },)
  } ${FUNCTION_KIND} ${name}`;
}

//endregion Where a file's module path begins, and the line it would take

//region Reading the list

/**
 Read the names one release publishes, out of the list beside the control of the crate's published surface.

 The file is found among the crate's own sources rather than by a path a level above it would move, so a tree whose
 `native` level has left reads its list where it stands.

 @param root - repository root the refusal names a file against

 @param sources - the crate's sources, read once for every predicate

 @returns every entry line, and why no list could be read when none could

 @throws Never: a list that is missing or unreadable is answered as a refusal a reading prints

 @example
 ```ts
 const listed = await publishedNamesOf({ root: '/repo', sources });
 ```
 */
export async function publishedNamesOf({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<PublishedNames> {
  /**
   The list the walk reached, when one stands in the guard's own folder.
   */
  const list = sources.files
    .find(function isTheList(file) {
      return (basename(file,) === PUBLISHED_NAMES_FILE) && (basename(dirname(file,),) === GUARD_FOLDER);
    },);
  if (list === undefined) {
    return {
      entries: new Set<string>(),
      problem: `no list of published names stands in the crate's ${GUARD_FOLDER} folder (${PUBLISHED_NAMES_FILE})`,
    };
  }
  try {
    /**
     What the list holds, read out of the file.
     */
    const text = await readText({ path: list, },);
    return {
      entries: new Set(entryLines({ text, },),),
    };
  }
  catch (caught) {
    return {
      entries: new Set<string>(),
      problem: `${nameInTree({
        root,
        path: list,
      },)} could not be read: ${oneLine({ text: caughtValueText(caught,), },)}`,
    };
  }
}

//endregion Reading the list
