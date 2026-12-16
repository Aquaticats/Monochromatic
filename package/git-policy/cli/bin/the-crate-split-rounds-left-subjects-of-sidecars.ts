/**
 The file each module of the crate is declared in, read from the lines that name it.

 The plan's sentence is (`doc/planning/cli-git-source-layout-target-tree.md`, section "The crate split"):
 "The `#[path = "..."]` line in the subject is the only place that names it." A `#[path = "..."]` line makes the file it
 names a module of the file that holds the line, so the reading answers every file such a line names, and not only the
 sidecars among them:

 - any file whose `#[path = "..."]` line names another file's name, which is how a module declares its controls and how a
   file declares the modules it was split into;
 - the folder's own index file, whose `mod` line names a sidecar of its own folder, which is how a folder's controls
   follow the index file the move writes there. A `mod` line of an index file names a module of the folder and no module
   of the index file, so only a sidecar's entry is read from it.

 A file that names a file nothing in its folder declares is no declaring file, so a file whose declaring file this reading
 cannot find has no entry in the map, and the rounds count it where it stands.

 A test target root is the file whose name ends in `_tests.rs` that the program's own manifest names with a `[[test]]`
 path. Its declaring file is the manifest, which names where it stands, so it is read where it stands and the sidecars its
 own `#[path]` lines declare follow it as they follow any declaring file.
 */
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import {
  INDEX_FILE_NAMES,
  PROGRAM_MANIFEST,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import {
  type Declaration,
  isSidecar,
} from './the-crate-split-rounds-left-source-paths.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

/**
 One module a file declares in another file: the file name its `#[path]` line names, and the module name its `mod` line
 gives when one follows it.

 The two are not the same word: `#[path = "run_progress_readers.rs"]` with `mod readers;` below it declares the module
 `readers`, so a `super::readers::OWN_READINGS` written in a sibling declares module names `readers` and not
 `run_progress_readers`. A `#[path]` line a `mod` line does not follow still declares the file, which is the shape the
 fixtures of this reading's own controls write, and the module then carries the file's own name.
 */
type DeclaredModule = {
  /**
   The file name the `#[path]` line names, which is the name a folder is searched for.
   */
  readonly name: string;
  /**
   The module's own name, which its `mod` line spells, and no name when no `mod` line follows the attribute.
   */
  readonly module?: string;
};

/**
 The attribute a subject names its sidecar with.
 */
const PATH_ATTRIBUTE = '#[path';

/**
 How many subjects a chain of sidecars may follow before the reading refuses it.

 A sidecar's subject is normally one file, and a chain of two is the longest the tree of 2026-12-07 holds, so a longer
 chain is a circle or a file that names itself rather than a shape of a moved tree.
 */
export const MOST_SUBJECTS_IN_A_CHAIN = 8;

/**
 The `#[path]` names one line declares.

 A line that is a comment is skipped, because the plan and this package's docs quote the attribute in prose.

 @param line - one line of a source's text

 @param names - the names read so far, which this line adds to

 @returns the last path segment each `#[path = "..."]` on the line names

 @example
 ```ts
 const names = pathNamesIn({ line: '#[path = "../testing/a_fixture.rs"]', names: [] });
 ```
 */
function pathNamesIn({
  line,
  names,
}: {
  readonly line: string;
  readonly names: string[];
},): readonly string[] {
  if (line.trimStart()
    .startsWith('//',))
    return names;
  /**
   Where the search for another attribute begins.
   */
  const found = { at: line.indexOf(PATH_ATTRIBUTE,), };
  while (found.at !== (-1)) {
    /**
     What follows the attribute's own name, which holds its value when the line writes one.
     */
    const after = line.slice(found.at + PATH_ATTRIBUTE.length,);
    found.at = line.indexOf(
      PATH_ATTRIBUTE,
      found.at + PATH_ATTRIBUTE.length,
    );
    /**
     Where the value's `=` stands, and what is written after it.
     */
    const equals = after.indexOf('=',);
    if (equals === (-1))
      continue;
    /**
     The value's text, and an empty text when the line writes no string.
     */
    const written = after.slice(equals + 1,)
      .trimStart();
    if (!written.startsWith('"',))
      continue;
    /**
     Where the value's closing quote stands.
     */
    const close = written.indexOf(
      '"',
      1,
    );
    if (close === (-1))
      continue;
    /**
     The path the line names, and its last segment, because a `#[path]` is written relative to the module's own folder.
     */
    const named = written.slice(
      1,
      close,
    );
    names.push(named.includes('/',) ? named.slice(named.lastIndexOf('/',) + 1,) : named,);
  }
  return names;
}

/**
 The `#[path]` names a whole text declares, one line at a time.

 @param text - the source's whole text

 @returns the last path segment each `#[path = "..."]` line names

 @example
/**
 The modules one text declares in other files: each `#[path]` line's file name, and the name the `mod` line below it
 gives when one does.

 A line that is a comment is skipped, because the plan and this package's docs quote the attribute in prose. The `mod`
 line that names the module stands below the attribute, and the lines between them are the attributes and the comments
 that belong to the declaration; an item that is no `mod` declaration still declares the file the attribute named, and
 the module then carries the file's own name.

 @param text - the source's whole text

 @returns each declared module's file name and, when a `mod` line gives one, its own name, in the order the text
 declares them

 @example
 ```ts
 const declared = declaredModulesInText({ text: '#[path = "../testing/a_fixture.rs"]\nmod a_fixture;\n' });
 ```
 */
function declaredModulesInText({ text, }: {
  readonly text: string;
},): readonly DeclaredModule[] {
  /**
   The modules found so far.
   */
  const declared: DeclaredModule[] = [];
  /**
   The file name the last `#[path]` line named, which the item below it gives a module name, and an empty text between
   two declarations.
   */
  const pending = { name: '', };
  for (const line of linesOf({ text, },)) {
    /**
     The names this line's `#[path]` attributes declare, of which the last is the one the item below it belongs to.
     */
    const names = pathNamesIn({
      line,
      names: [],
    },);
    if (names.length > 0) {
      pending.name = names.at(-1,)
        ?? '';
      continue;
    }
    if (pending.name === '')
      continue;
    /**
     The line without its indentation, which is how a declaration is read here.
     */
    const trimmed = line.trim();
    if (trimmed === '')
      continue;
    if (trimmed.startsWith('//',) || trimmed.startsWith('#[',))
      continue;
    /**
     The module's name, which this line gives the file the attribute above it named, and nothing when the line is no
     `mod` declaration.
     */
    const { name: module, } = moduleNameIn({ line: trimmed, },);
    declared.push(module === undefined
      ? { name: pending.name, }
      : {
        name: pending.name,
        module,
      },);
    pending.name = '';
  }
  return declared;
}

/**
 The module name one line declares, when the line is a `mod` declaration.

 @param line - one line of a source's text, without its indentation

 @returns the name the line's `mod` word declares, and no name when the line declares no module

 @example
 ```ts
 const { name } = moduleNameIn({ line: 'pub(crate) mod readers;' });
 ```
 */
function moduleNameIn({ line, }: {
  readonly line: string;
},): { readonly name?: string } {
  if (!line.endsWith(';',))
    return {};
  /**
   The words the line spells, of which `mod` stands second to last in a declaration.
   */
  const words = wordsOf({ line, },);
  if (words.at(-2,) !== 'mod')
    return {};
  /**
   The module's own name, when the line spells one.
   */
  const name = words.at(-1,);
  return name === undefined ? {} : { name, };
}

/**
 The module names an index file's `mod` lines declare beside it.

 Only an index file's `mod` line names a file of its own folder: a `mod` line of any other file names a file of the
 folder below it, which is no sidecar of that file.

 @param text - the index file's whole text

 @returns the module names its `mod` lines declare

 @example
 ```ts
 const names = modulesDeclaredIn({ text: '#[cfg(test)]\nmod a_control_tests;\n' });
 ```
 */
function modulesDeclaredIn({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  for (const line of linesOf({ text, },)) {
    /**
     The line without its indentation, which is how a declaration is read here.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('//',))
      continue;
    /**
     The module's name, which is the last word the line spells.
     */
    const { name, } = moduleNameIn({ line: trimmed, },);
    if (name !== undefined)
      names.push(name,);
  }
  return names;
}

/**
 One file a file of a tree declares in another file: the name its `#[path]` line or its index file's `mod` line names,
 and the module's own name when a `mod` line follows.

 The name is the file's own, ending in `.rs`, because that is what the file must be called wherever the declaration is
 read. A declaration whose file does not stand is still a declaration, which is what a reading that asks whether the file
 stands needs; a reading that asks where a standing file's subject is looks only at those the tree holds.
 */
export type DeclaredFile = {
  /**
   The declared file's name, ending in the Rust ending.
   */
  readonly name: string;
  /**
   The module's own name, when a `mod` line names it, and absent when the declaration names no module.
   */
  readonly module?: string;
  /**
   Whether an index file's `mod` line declared it, rather than a `#[path]` line.
   */
  readonly ofIndexFile: boolean;
};

/**
 Every file a tree's own files declare in another file, by the declaring file.

 A `#[path = "..."]` line makes the file it names a module of the file that holds the line, and an index file's `mod` line
 names a file of the index file's own folder. The names are read from the declaring file's text whether or not the declared
 file stands, so a reading can ask for a file a lift lost.

 @param sources - a tree's sources and their text, read once for every predicate

 @returns the declared files of each declaring file, its `#[path]` declarations first and its index file's `mod`
 declarations after them, and no entry for a file that declares nothing

 @example
 ```ts
 const declared = declaredFilesOf({ sources });
 ```
 */
export function declaredFilesOf({ sources, }: {
  readonly sources: Pick<CrateSources, 'sources' | 'texts'>;
},): ReadonlyMap<string, readonly DeclaredFile[]> {
  /**
   Each declaring file's declared files, in the order the file reads them.
   */
  const declarations = new Map<string, readonly DeclaredFile[]>();
  for (const file of sources.sources) {
    /**
     This file's whole text.
     */
    const text = sources.texts
      .get(file,)
      ?? '';
    /**
     The files this one declares, its `#[path]` lines first.
     */
    const held: DeclaredFile[] = declaredModulesInText({ text, },)
      .map(function pathDeclared(declared) {
        return declared.module === undefined
          ? {
            name: declared.name,
            ofIndexFile: false,
          }
          : {
            name: declared.name,
            module: declared.module,
            ofIndexFile: false,
          };
      },);
    if (INDEX_FILE_NAMES.includes(basename(file,),)) {
      for (const name of modulesDeclaredIn({ text, },)) {
        held.push({
          name: `${name}.rs`,
          module: name,
          ofIndexFile: true,
        },);
      }
    }
    if (held.length > 0) {
      declarations.set(
        file,
        held,
      );
    }
  }
  return declarations;
}

/**
 Every module of the crate another file declares, by the file that declares it.

 A `#[path = "..."]` line makes the file it names a module of the file that holds the line, so the reading answers every
 such file, sidecars included: round 7 follows a sidecar's entry, and round 5 reads a declared file's `super::` path from
 the module the entry names.

 @param sources - the crate's sources, read once for every predicate

 @param underOf - each source's path under the crate's `src` folder

 @returns the declaring file and the module's own name for each declared file's absolute path, and no entry for a file
 nothing declares

 @example
 ```ts
 const subjects = subjectsOfSidecars({ sources, underOf });
 ```
 */
export function subjectsOfSidecars({
  sources,
  underOf,
}: {
  readonly sources: CrateSources;
  readonly underOf: ReadonlyMap<string, string>;
},): ReadonlyMap<string, Declaration> {
  /**
   Each folder's sources, by their own names, so a declared name is found in the folder that declares it.
   */
  const byFolder = new Map<string, Map<string, string>>();
  for (const file of sources.sources) {
    /**
     The folder this source stands in.
     */
    const folder = dirname(file,);
    /**
     The names already read of that folder.
     */
    const held = byFolder.get(folder,)
      ?? new Map<string, string>();
    held.set(
      basename(file,),
      file,
    );
    byFolder.set(
      folder,
      held,
    );
  }
  /**
   The declaration found for each module so far.
   */
  const subjects = new Map<string, Declaration>();
  /**
   Every file the tree's own files declare, read once.
   */
  const declarations = declaredFilesOf({ sources, },);
  /**
   Record one declaration, keeping the first one found so a `#[path]` line wins over a `mod` line.

   @param file - the absolute path of the file that declares it

   @param name - the file name the declaration spells

   @param module - the module's own name, which the declaration gives it, and an empty text when no `mod` line follows it

   @param sidecarsOnly - whether only a sidecar's entry is recorded, which an index file's `mod` line asks for
   */
  function declare({
    file,
    name,
    module,
    sidecarsOnly,
  }: {
    readonly file: string;
    readonly name: string;
    readonly module: string;
    readonly sidecarsOnly: boolean;
  },): void {
    /**
     The file the name finds in that folder, when the folder holds one.
     */
    const found = byFolder.get(dirname(file,),)
      ?.get(name,);
    if ((found === undefined) || subjects.has(found,))
      return;
    if (sidecarsOnly && (!isSidecar({ pathUnderSource: underOf.get(found,)
      ?? '', },)))
      return;
    subjects.set(
      found,
      module === ''
        ? { declaringFile: file, }
        : {
          declaringFile: file,
          module,
        },
    );
  }
  for (const [file, declared,] of declarations) {
    for (const one of declared) {
      if (one.ofIndexFile)
        continue;
      declare({
        file,
        name: one.name,
        module: one.module
          ?? '',
        sidecarsOnly: false,
      },);
    }
  }
  for (const [file, declared,] of declarations) {
    for (const one of declared) {
      if (!one.ofIndexFile)
        continue;
      declare({
        file,
        name: one.name,
        module: one.module
          ?? '',
        sidecarsOnly: true,
      },);
    }
  }
  return subjects;
}

/**
 A name one line of a manifest assigns as a text.

 @param line - one line of the manifest, without its indentation

 @param name - the key the line assigns

 @returns the text between the line's quotes, and nothing when the line assigns no such key

 @example
 ```ts
 const { text } = textValueOf({ line: 'path = "src/a_tests.rs"', name: 'path' });
 ```
 */
function textValueOf({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): { readonly text?: string } {
  if ((!line.startsWith(`${name} `,)) && (!line.startsWith(`${name}=`,)))
    return {};
  /**
   What follows the key, with the spaces before its `=` taken off.
   */
  const after = line.slice(name.length,)
    .trimStart();
  if (!after.startsWith('=',))
    return {};
  /**
   The value's text, and an empty text when the line writes no string.
   */
  const written = after.slice(1,)
    .trimStart();
  if (!written.startsWith('"',))
    return {};
  /**
   Where the value's closing quote stands.
   */
  const close = written.indexOf(
    '"',
    1,
  );
  return close === (-1) ? {} : { text: written.slice(
    1,
    close,
  ), };
}

/**
 The test target roots the program's manifest names, as their paths under the crate's `src` folder.

 @param root - repository root whose program manifest is read

 @returns each `[[test]]` section's `path`, with the `src/` it begins with taken off

 @throws Error when the program manifest cannot be read

 @example
 ```ts
 const targets = await testTargetsOf({ root: '/repo' });
 ```
 */
export async function testTargetsOf({ root, }: {
  readonly root: string;
},): Promise<ReadonlySet<string>> {
  /**
   The program manifest's whole text.
   */
  const text = await readText({ path: join(
    root,
    PROGRAM_MANIFEST,
  ), },);
  /**
   The test target paths found so far.
   */
  const targets = new Set<string>();
  /**
   Whether the lines being read stand in a `[[test]]` section.
   */
  const place = { inATestSection: false, };
  for (const line of linesOf({ text, },)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      place.inATestSection = trimmed === '[[test]]';
      continue;
    }
    if (!place.inATestSection)
      continue;
    /**
     The path this line assigns, when it assigns one.
     */
    const { text: named, } = textValueOf({
      line: trimmed,
      name: 'path',
    },);
    if ((named === undefined) || (!named.startsWith('src/',)))
      continue;
    targets.add(named.slice('src/'.length,),);
  }
  return targets;
}
