/**
 The subject each sidecar of the crate follows, read from the `#[path]` line a file of its own folder writes.

 `layout-placement/README.md` decides what a sidecar is and what it follows: "A sidecar, a file whose name ends in
 `_tests.rs`, has no row: it follows its subject. It follows its subject however the subject is placed: by a row of the
 planning data, by the split rule, by the rule of a folder with one target, or by a decided row."

 The plan names the one place that says which subject a sidecar follows
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "The crate split"): "The `#[path = "..."]` line in the
 subject is the only place that names it." So this reading asks the files of the sidecar's folder for that line and takes
 the file that writes it, and a sidecar no file of its folder names has no subject here.

 A name rule can stand in for the line only where the subject's name is a start of the sidecar's, and that is exactly the
 shape a reading places wrongly: on 2026-12-07 two sidecars whose subjects a decided row places stood at no placement,
 because no planning row places those subjects, and a third sidecar's subject stood in another folder.
 */
import {
  basename,
  dirname,
} from 'node:path';

import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import {
  INDEX_FILE_NAMES,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
/**
 The ending a sidecar's own name carries, which is the one rule `layout-placement/README.md` gives for it.
 */
const SIDECAR_ENDING = '_tests.rs';

/**
 The attribute a file names the sidecar it owns with.
 */
const PATH_ATTRIBUTE = '#[path';

/**
 How many subjects a chain of sidecars may follow before the reading refuses it.

 A sidecar's subject is one file, so a chain longer than a handful is a circle rather than a shape of the tree.
 */
export const MOST_SUBJECTS_IN_A_CHAIN = 8;

/**
 The `#[path]` names one line declares.

 A line that is a comment is skipped, because the plan and this package's documents quote the attribute in prose.

 @param line - one line of a source's text

 @returns the last path segment of each `#[path = "..."]` the line writes

 @example
 ```ts
 const names = pathNamesIn({ line: '#[path = "../testing/a_fixture.rs"]' });
 ```
 */
function pathNamesIn({ line, }: {
  readonly line: string;
},): readonly string[] {
  if (line.trimStart()
    .startsWith('//',))
    return [];
  /**
   The names found so far.
   */
  const names: string[] = [];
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
     The path the line names, and its last segment, because a `#[path]` is written relative to the folder of the module
     that writes it.
     */
    const named = written.slice(
      1,
      close,
    );
    names.push(named.includes('/',) ? named.slice(named.lastIndexOf('/') + 1,) : named,);
  }
  return names;
}

/**
 The `#[path]` names a whole text writes, one line at a time.

 @param text - the source's whole text

 @returns the last path segment of each `#[path = "..."]` the text writes

 @example
 ```ts
 const names = pathNamesInText({ text: '#[path = "a_control_tests.rs"]\nmod a_control_tests;\n' });
 ```
 */
function pathNamesInText({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  for (const line of linesOf({ text, },))
    names.push(...pathNamesIn({ line, },),);
  return names;
}

/**
 The module names an index file declares beside it.

 Only an index file's `mod` line names a file of its own folder: a `mod` line of any other file names a file of the folder
 below it, which is no sidecar of that file.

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

 @returns the subject's absolute path for each sidecar's absolute path, and no entry for a sidecar no file of its folder
 names

 @example
 ```ts
 const subjects = subjectsOfSidecars({ sources });
 ```
 */
export function subjectsOfSidecars({ sources, }: {
  readonly sources: CrateSources;
},): ReadonlyMap<string, string> {
  /**
   Each folder's sources, by their own file names, so a name a file of a folder writes is found in that folder.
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
   Record one name a file writes, when it finds a sidecar of that folder and no earlier line named it.

   @param folder - the folder the name is read in

   @param name - the file name the line writes

   @param subject - the absolute path of the file that writes it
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
    if ((found === undefined) || (subjects.has(found,)))
      return;
    if (!found.endsWith(SIDECAR_ENDING,))
      return;
    subjects.set(
      found,
      subject,
    );
  }
  for (const file of sources.sources) {
    /**
     The folder this source stands in, which a name it writes is read in.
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
     The folder this index file stands in, whose declared modules are its own folder's files.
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
