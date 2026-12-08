/**
 The two kinds of file round 7 reads without a placement row of their own: a sidecar, which follows its subject, and an
 old folder index file, which the plan's new index files replace.

 A sidecar's subject is the file that names it. The plan fixes that in one sentence
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "The crate split"):
 "The `#[path = "..."]` line in the subject is the only place that names it." So the reading finds a sidecar's subject
 by the `#[path]` line that names it, and by the `mod` line of the index file beside it for the sidecars an index
 declares. A sidecar whose subject no file of its folder names is counted apart, and the round that reads it stays not
 done: a sidecar nothing names is a file the move cannot follow.

 An old index file is replaced rather than moved, so it is left behind when the folder it indexes holds no file that
 stands in place. The plan's own sentence is
 "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files." A folder that still holds a
 file in place holds the index file the move wrote there, and a folder the move emptied holds one it left behind.

 A test target root is a file whose name ends in `_tests.rs` that the program's own manifest names with a `[[test]]`
 path. Its subject is the manifest, whose path names where it stands, so it is read where it stands and every sidecar
 its `#[path]` lines declare follows it.
 */
import {
  basename,
  dirname,
  join,
} from 'node:path';

import type { PlacementData, } from './the-crate-split-rounds-left-data-shapes.ts';
import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import type { Placements, } from './the-crate-split-rounds-left-placements.ts';
import { targetPathOf, } from './the-crate-split-rounds-left-placements.ts';
import {
  INDEX_FILE_NAMES,
  PROGRAM_CRATE,
  PROGRAM_MANIFEST,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import {
  crateAndPathOf,
  folderOf,
  isOldIndexFile,
  isSidecar,
} from './the-crate-split-rounds-left-source-paths.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

/**
 How many subjects a chain of sidecars may follow before the reading refuses it.

 A sidecar's subject is normally one file and a chain of two is the longest the tree of 2026-12-07 holds, so a longer
 chain is a cycle or a file that names itself rather than a shape of a finished move.
 */
const MOST_SUBJECTS_IN_A_CHAIN = 8;

/**
 What the reading of the two kinds found.

 Every name is a file's path under the crate's `src` folder, so a line prints the path a reader opens from the package
 folder and never an absolute path of the machine the reading ran on.
 */
export type LeftoversReading = {
  /**
   Every sidecar the crate holds, which is every file whose name ends in `_tests.rs`.
   */
  readonly sidecars: number;
  /**
   The sidecars whose subject the reading found and which stand at another folder than its placement names.
   */
  readonly sidecarsElsewhere: readonly string[];
  /**
   The sidecars whose subject no file of their folder names, which the reading cannot follow.
   */
  readonly sidecarsWithoutSubject: readonly string[];
  /**
   The sidecars that stand where the program's manifest names them, which is where a test target root stands.
   */
  readonly testTargets: number;
  /**
   Every old folder index file the crate holds.
   */
  readonly oldIndexFiles: number;
  /**
   The old index files whose folder holds no file that stands in place, which the move left behind.
   */
  readonly oldIndexFilesLeftBehind: readonly string[];
};

/**
 The `#[path]` names one line declares.

 A line that is a comment is skipped, because the plan and this package's docs quote the attribute in prose.

 @param line - one line of a source's text

 @param names - the names already read, which this line adds to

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
  let from = 0;
  while (true) {
    /**
     Where this line holds another `#[path`.
     */
    const at = line.indexOf('#[path', from,);
    if (at === (-1))
      return names;
    from = at + '#[path'.length;
    /**
     What follows the attribute's own name, which holds its value when the line writes one.
     */
    const after = line.slice(from,);
    /**
     Where the value's `=` stands.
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
    const close = written.indexOf('"', 1,);
    if (close === (-1))
      continue;
    /**
     The path the line names, and its last segment, because a `#[path]` may be written relative to the module's own
     folder.
     */
    const named = written.slice(1, close,);
    names.push(named.includes('/',) ? named.slice(named.lastIndexOf('/',) + 1,) : named,);
  }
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
  for (const line of linesOf({ text, },))
    pathNamesIn({
      line,
      names,
    },);
  return names;
}

/**
 The module names an index file's `mod` lines declare beside it.

 Only an index file's `mod` line names a file of its own folder: a `mod` line of any other file names a file of the
 folder below it, which is no sidecar of that file.

 @param text - the index file's whole text

 @returns the module names its `mod` lines declare, each without its ending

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
    if (!trimmed.endsWith(';',) || trimmed.startsWith('//',))
      continue;
    /**
     The words the line spells, of which `mod` names what the line declares.
     */
    const words = wordsOf({ line: trimmed, },);
    /**
     Where `mod` stands among them.
     */
    const at = words.indexOf('mod',);
    if ((at === (-1)) || (at !== (words.length - 2)))
      continue;
    /**
     The module's name, which is the last word the line spells.
     */
    const name = words.at(-1,);
    if ((name !== undefined) && (name !== ''))
      names.push(name,);
  }
  return names;
}

/**
 Every sidecar of the crate, by the subject that names it.

 A `#[path]` line of any file beside the sidecar is read first, because it names the file the sidecar tests. A folder's
 index file names its own sidecars with `mod` lines, which is the other place a sidecar's subject is read from: those
 sidecars test the folder and follow the index file the move writes there.

 @param sources - the crate's sources, read once for every predicate

 @param underOf - each source's path under the crate's `src` folder

 @returns the subject's absolute path for each sidecar's absolute path, and no entry for a sidecar nothing names

 @example
 ```ts
 const subjects = subjectOf({ sources, underOf });
 ```
 */
function subjectOf({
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
    held.set(basename(file,), file,);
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
    for (const name of pathNamesInText({ text: sources.texts.get(file,)
      ?? '', },))
      declare({
        folder,
        name,
        subject: file,
      },);
  }
  for (const file of sources.sources) {
    if (!INDEX_FILE_NAMES.includes(basename(file,),))
      continue;
    /**
     The folder this index file stands in, whose declared modules are its siblings.
     */
    const folder = dirname(file,);
    for (const name of modulesDeclaredIn({ text: sources.texts.get(file,)
      ?? '', },))
      declare({
        folder,
        name: `${name}.rs`,
        subject: file,
      },);
  }
  return subjects;
}

/**
 A name a manifest line assigns as a text.

 @param line - one line of the manifest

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
  if (!line.startsWith(`${name} `,) && !line.startsWith(`${name}=`,))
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
  const close = written.indexOf('"', 1,);
  return close === (-1) ? {} : { text: written.slice(1, close,), };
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
async function testTargetsOf({ root, }: {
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
  let inATestSection = false;
  for (const line of linesOf({ text, },)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      inATestSection = trimmed === '[[test]]';
      continue;
    }
    if (!inATestSection)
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

/**
 Where one sidecar's subject puts it, or why the reading cannot say.

 @param sidecar - the sidecar's path under the crate's `src` folder

 @param subject - the subject's path under the crate's `src` folder

 @param chain - the subjects this sidecar's chain follows, which a cycle would repeat

 @param sources - the crate's sources, read once for every predicate

 @param data - the plan's placement data, whose group map puts a program folder under its group

 @param placements - the placing of one file, in the order the placement README gives

 @param subjects - each sidecar's subject by its absolute path

 @param underOf - each source's path under the crate's `src` folder

 @param foldersInPlace - the folders that hold a release file standing at its placement

 @param testTargets - the test target paths the program's manifest names

 @returns whether the sidecar stands where its subject's placement names, or why no subject places it

 @example
 ```ts
 const placed = placeOfSidecar({ sidecar, subject, ... });
 ```
 */
function placeOfSidecar({
  sidecar,
  subject,
  chain,
  data,
  placements,
  subjects,
  underOf,
  foldersInPlace,
  testTargets,
}: {
  readonly sidecar: string;
  readonly subject: string;
  readonly chain: ReadonlySet<string>;
  readonly data: PlacementData;
  readonly placements: Placements;
  readonly subjects: ReadonlyMap<string, string>;
  readonly underOf: ReadonlyMap<string, string>;
  readonly foldersInPlace: ReadonlySet<string>;
  readonly testTargets: ReadonlySet<string>;
},): { readonly inPlace?: boolean; readonly countedApart?: string } {
  /**
   The subject's path under the crate's `src` folder.
   */
  const under = underOf.get(subject,)
    ?? '';
  if (isOldIndexFile({ pathUnderSource: under, },)) {
    /**
     Whether the folder this index file stands in holds a release file that stands in place, which is the folder's
     index file the move wrote there rather than one it left behind.
     */
    return { inPlace: foldersInPlace.has(folderOf({ pathUnderSource: under, },),), };
  }
  if (isSidecar({ pathUnderSource: under, },)) {
    if (testTargets.has(under,)) {
      /**
       The sidecar's own crate and its folder inside that crate, which a test target's sidecar must share.
       */
      const own = crateAndPathOf({
        pathUnderSource: sidecar,
        crates: placements.crates,
      },);
      return {
        inPlace: (own.crate === PROGRAM_CRATE)
          && (folderOf({ pathUnderSource: own.path, },) === folderOf({ pathUnderSource: under, },)),
      };
    }
    if (chain.size >= MOST_SUBJECTS_IN_A_CHAIN)
      return { countedApart: 'its chain of subjects is longer than the reading follows', };
    /**
     The subject of that sidecar, which is the next file of the chain.
     */
    const next = subjects.get(subject,);
    if (next === undefined)
      return { countedApart: 'the subject it follows has no subject of its own', };
    if (chain.has(next,))
      return { countedApart: 'its chain of subjects runs in a circle', };
    return placeOfSidecar({
      sidecar,
      subject: next,
      chain: new Set([
        ...chain,
        next,
      ],),
      data,
      placements,
      subjects,
      underOf,
      foldersInPlace,
      testTargets,
    },);
  }
  /**
   Where the plan puts the subject.
   */
  const { row, } = placements.rowOf(under,);
  if (row === undefined)
    return { countedApart: 'its subject stands where no source of the placement data places a file', };
  /**
   The sidecar's own crate and its path inside that crate.
   */
  const own = crateAndPathOf({
    pathUnderSource: sidecar,
    crates: placements.crates,
  },);
  /**
   The folder the subject's placement names, as a path inside its crate, and the crate itself.
   */
  const expected = targetPathOf({
    row,
    groups: data.groups,
  },);
  return {
    inPlace: (own.crate === row.crate)
      && (folderOf({ pathUnderSource: own.path, },) === expected.folder),
  };
}

/**
 Read the two kinds of file the move does not place by a row of its own.

 @param root - repository root the program manifest is read from

 @param sources - the crate's sources, read once for every predicate

 @param data - the plan's placement data

 @param placements - the placing of one file, in the order the placement README gives

 @param underOf - each source's path under the crate's `src` folder

 @param inPlace - the release files that stand at their placement, as paths under the crate's `src` folder

 @returns the sidecars and old index files read, and those of them that are not in place

 @example
 ```ts
 const leftovers = await leftoversRead({ root: '/repo', sources, data, placements, underOf, inPlace });
 ```
 */
export async function leftoversRead({
  root,
  sources,
  data,
  placements,
  underOf,
  inPlace,
}: {
  readonly root: string;
  readonly sources: CrateSources;
  readonly data: PlacementData;
  readonly placements: Placements;
  readonly underOf: ReadonlyMap<string, string>;
  readonly inPlace: ReadonlySet<string>;
},): Promise<LeftoversReading> {
  /**
   The test target roots the program's manifest names.
   */
  const testTargets = await testTargetsOf({ root, },);
  /**
   Each sidecar's subject, by the sidecar's absolute path.
   */
  const subjects = subjectOf({
    sources,
    underOf,
  },);
  /**
   The folders that hold a release file standing in place, which is what an index file's presence and a sidecar of an
   index file rest on.
   */
  const foldersInPlace = new Set([...inPlace,].map(function folderOfPath(placed) {
    return folderOf({ pathUnderSource: placed, },);
  },),);
  /**
   What the reading found.
   */
  const found = {
    sidecars: 0,
    sidecarsElsewhere: [] as string[],
    sidecarsWithoutSubject: [] as string[],
    testTargets: 0,
    oldIndexFiles: 0,
    oldIndexFilesLeftBehind: [] as string[],
  };
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = underOf.get(file,)
      ?? '';
    if (isOldIndexFile({ pathUnderSource: under, },)) {
      found.oldIndexFiles += 1;
      if (!foldersInPlace.has(folderOf({ pathUnderSource: under, },),))
        found.oldIndexFilesLeftBehind
          .push(under,);
      continue;
    }
    if (!isSidecar({ pathUnderSource: under, },))
      continue;
    found.sidecars += 1;
    if (testTargets.has(under,)) {
      found.testTargets += 1;
      continue;
    }
    /**
     The subject this sidecar's own folder names, and nothing when no file of the folder names one.
     */
    const subject = subjects.get(file,);
    if (subject === undefined) {
      found.sidecarsWithoutSubject
        .push(under,);
      continue;
    }
    /**
     Where that subject puts the sidecar.
     */
    const placed = placeOfSidecar({
      sidecar: under,
      subject,
      chain: new Set([subject,],),
      data,
      placements,
      subjects,
      underOf,
      foldersInPlace,
      testTargets,
    },);
    if (placed.inPlace === true)
      continue;
    found.sidecarsElsewhere
      .push(under,);
  }
  return found;
}
