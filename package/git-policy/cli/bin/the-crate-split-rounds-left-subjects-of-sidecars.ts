/**
 The subject each sidecar of the crate follows, read from the lines that name it.

 The plan's sentence is (`doc/planning/cli-git-source-layout-target-tree.md`, section "The crate split"):
 "The `#[path = "..."]` line in the subject is the only place that names it." So a sidecar's subject is the file that
 names it, read in two places:

 - any file of the sidecar's own folder whose `#[path = "..."]` line names the sidecar's file name, which is how a module
   names its controls;
 - the folder's own index file, whose `mod` line names it, which is how a folder's controls follow the index file the move
   writes there.

 A file that names a sidecar nothing in its folder declares is no subject, so a sidecar whose subject this reading cannot
 find has no entry in the map, and round 7 counts it apart.

 A test target root is the file whose name ends in `_tests.rs` that the program's own manifest names with a `[[test]]`
 path. Its subject is the manifest, which names where it stands, so it is read where it stands and the sidecars its own
 `#[path]` lines declare follow it as they follow any subject.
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
import { isSidecar, } from './the-crate-split-rounds-left-source-paths.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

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
 ```ts
 const names = pathNamesInText({ text: '#[path = "../testing/a_fixture.rs"]\nmod a_fixture;\n' });
 ```
 */
function pathNamesInText({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  for (const line of linesOf({ text, },)) {
    pathNamesIn({
      line,
      names,
    },);
  }
  return names;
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
    if ((!trimmed.endsWith(';',)) || trimmed.startsWith('//',))
      continue;
    /**
     The words the line spells, of which `mod` stands second to last in a declaration.
     */
    const words = wordsOf({ line: trimmed, },);
    /**
     The module's name, which is the last word the line spells.
     */
    const name = words.at(-1,);
    if ((name !== undefined) && (words.at(-2,) === 'mod'))
      names.push(name,);
  }
  return names;
}

/**
 Every sidecar of the crate, by the subject that names it.

 @param sources - the crate's sources, read once for every predicate

 @param underOf - each source's path under the crate's `src` folder

 @returns the subject's absolute path for each sidecar's absolute path, and no entry for a sidecar nothing names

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
},): ReadonlyMap<string, string> {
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
   The subject found for each sidecar so far.
   */
  const subjects = new Map<string, string>();
  /**
   Record one declaration, keeping the first one found so a `#[path]` line wins over a `mod` line.

   @param folder - the folder the name is read in

   @param name - the file name the declaration spells

   @param subject - the absolute path of the file that declares it
   */
  function declare({
    folder,
    name,
    subject,
  }: {
    readonly folder: string;
    readonly name: string;
    readonly subject: string;
  },): void {
    /**
     The file the name finds in that folder, when the folder holds one.
     */
    const found = byFolder.get(folder,)
      ?.get(name,);
    if ((found === undefined) || subjects.has(found,))
      return;
    if (!isSidecar({ pathUnderSource: underOf.get(found,)
      ?? '', },))
      return;
    subjects.set(
      found,
      subject,
    );
  }
  for (const file of sources.sources) {
    /**
     The folder this source stands in, which a name it declares is read in.
     */
    const folder = dirname(file,);
    for (const name of pathNamesInText({ text: sources.texts
      .get(file,)
      ?? '', },)) {
      declare({
        folder,
        name,
        subject: file,
      },);
    }
  }
  for (const file of sources.sources) {
    if (!INDEX_FILE_NAMES.includes(basename(file,),))
      continue;
    /**
     The folder this index file stands in, whose declared modules are its siblings.
     */
    const folder = dirname(file,);
    for (const name of modulesDeclaredIn({ text: sources.texts
      .get(file,)
      ?? '', },)) {
      declare({
        folder,
        name: `${name}.rs`,
        subject: file,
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
