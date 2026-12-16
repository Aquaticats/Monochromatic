/**
 The folder graph a move writes its allow-list lines against: the edges one target folder's files make, the loop a split
 makes visible, and the counts a person reads beside the lines the move wrote.
 */

import {
  dirname,
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  isALink,
} from './native-source-folder-move-refusing-a-taken-target.ts';
import {
  everyEntryUnder,
  productionTextOf,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  modulePathOfFolder,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  withoutLevel,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  AddedAllowLine,
} from './native-source-folder-move-types.ts';

/**
 The front every path under the crate's sources carries, which a module path does not.
 */
const SOURCE_PREFIX = 'src/';

/**
 One path under the crate's sources without the front a path of the tree carries.

 @param path - a path under the crate's sources

 @returns the path as a module path spells it, which carries no `src/`

 @example
 ```ts
 withoutTheSrcPrefix('src/invocation'); // 'invocation'
 ```
 */
function withoutTheSrcPrefix(path: string,): string {
  return path.startsWith(SOURCE_PREFIX,) ? path.slice(SOURCE_PREFIX.length,) : path;
}

/**
 The folder one `crate::` path reaches, and the prefix of the path that names it.

 @param segments - the path's own module segments

 @param moduleFolders - every folder of the crate, keyed by the module path it is named by

 @returns the folder the longest prefix naming one of the crate's folders gives, or that the use reaches the file's own
 folder, or that it reaches none

 @example
 ```ts
 folderReachedBy({ segments: ['invocation', 'action'], moduleFolders }); // { kind: 'aFolder', folder: 'src/invocation', resolved: 'invocation' }
 ```
 */
function folderReachedBy({
  segments,
  moduleFolders,
}: {
  readonly segments: readonly string[];
  readonly moduleFolders: ReadonlyMap<string, string>;
},): { readonly kind: 'theSameFolder' } | { readonly kind: 'noFolder' } | {
  readonly kind: 'aFolder';
  readonly folder: string;
  readonly resolved: string
} {
  for (let at = segments.length; at > 0; at -= 1) {
    /**
     The prefix of the path this step names.
     */
    const candidate: string = segments.slice(
      0,
      at,
    )
      .join('::',);
    /**
     The folder that prefix names, and nothing when no folder of the crate is named by it.
     */
    const folder = moduleFolders.get(candidate,);
    if (folder === undefined) continue;
    return {
      kind: 'aFolder',
      folder,
      resolved: candidate,
    };
  }
  return { kind: 'noFolder', };
}

/**
 The folders of the crate after the move, each use between two of them, and the file that makes it.

 The two layout rules read the folder graph of production code only, and they report a use inside one folder as no
 dependency at all. A move needs the same graph to know which of its lines a use still needs: a `uses` line tolerates a
 use only inside a loop, and a pair with a use and no `uses/` link needs a `missing-link` line.

 @param placements - the files the move places

 @param newSourceText - every source file's text after the move

 @param levelTake - whether the move takes the source root's level

 @param sourceRoot - the source root the crate's sources stand below

 @param unlinked - the paths the move removes

 @returns the folder of each file, each folder's uses, and the file that makes each use

 @example
 ```ts
 const graph = postMoveFolderGraph({ crateRoot, placements, newSourceText, levelTake, sourceRoot, unlinked });
 ```
 */
export function postMoveFolderGraph({
  placements,
  newSourceText,
  levelTake,
  sourceRoot,
  unlinked,
}: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
  readonly unlinked: ReadonlySet<string>;
}): {
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly edges: ReadonlyMap<string, ReadonlySet<string>>;
  readonly userOf: ReadonlyMap<string, string>;
  readonly movedOf: ReadonlyMap<string, string>;
} {
  /**
   The target folder each placed file lands in, keyed by the path the file stood at.
   */
  const placed: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      `src/${placement.source}`,
      `src/${dirname(placement.target,)}`,
    ];
  },),);
  /**
   The folder each file stands in after the move, keyed by the path it stood at.
   */
  const folderOfFile = new Map<string, string>();
  for (const path of newSourceText.keys()) {
    /**
     A file the move removes stands nowhere after it, so it makes no folder and no use: an index a split reads away would
     otherwise keep the folder the move empties in the graph.
     */
    if (unlinked.has(path,)) continue;
    /**
     The target folder the move places the file in, and nothing when the file keeps its own.
     */
    const here = placed.get(path,);
    if (here !== undefined) {
      folderOfFile.set(
        path,
        here,
      );
      continue;
    }
    /**
     The folder the file keeps, which its own path already names under `src/`, with the source root's own level taken off
     when this move takes it.
     */
    const kept: string = dirname(path,);
    folderOfFile.set(
      path,
      levelTake ? withoutLevel({
        path: kept,
        sourceRoot,
      },) : kept,
    );
  }
  /**
   The module path each folder of the crate is named by after the move, keyed by that path.
   */
  const moduleFolders = new Map<string, string>();
  for (const folder of new Set(folderOfFile.values(),)) {
    /**
     The folder's own segments under `src/`, which no `crate::` path writes the `src` of, and none of which names the
     source root either: a module path begins below it.
     */
    const segments: readonly string[] = modulePathOfFolder({
      path: withoutTheSrcPrefix(folder,),
      sourceRoot,
    },)
      .split('/',);
    moduleFolders.set(
      segments.join('::',),
      folder,
    );
  }
  /**
   Each folder's uses, and the file and the moved file that make each one.
   */
  const edges = new Map<string, Set<string>>();
  /**
   The file that makes each use, keyed by the pair its two folder ends name.
   */
  const userOf = new Map<string, string>();
  /**
   The moved file each use named, keyed by the pair its two folder ends name.
   */
  const movedOf = new Map<string, string>();
  /**
   The file each module of a target folder is declared in, keyed by its module path.
   */
  const moduleOfFile: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      [
        placement.modulePath,
        placement.targetModule,
      ].filter(function isSegment(segment): boolean {
        return segment !== '';
      },)
        .join('::',),
      `src/${placement.source}`,
    ];
  },),);
  for (const [path, text] of newSourceText) {
    /**
     The file's folder after the move, and nothing when the move gives it none.
     */
    const here = folderOfFile.get(path,);
    if (here === undefined) continue;
    /**
     The file's text as the rules read it, which holds no test file and no item `#[cfg(test)]` gates.
     */
    const read: string = productionTextOf({
      text,
      path,
    },);
    if (read === '') continue;
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a crate path is a keyword and a chain of module segments, which a scan would restate as three index checks; input: one file's production text; backtracking: one name class repeated over a colon-joined chain, where every step consumes at least one character, so no repetition can nest
    for (const found of read.matchAll(/(?<![A-Za-z0-9_])crate::(?<chain>[a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)*)/gu,)) {
      /**
       The path the use names, and the folder it resolves to, which the longest folder prefix gives.
       */
      const named: string = found.groups
        ?.chain
        ?? '';
      /**
       The path's own module segments.
       */
      const segments: readonly string[] = named.split('::',);
      /**
       The folder the use reaches, which the longest prefix naming a folder of the crate gives.
       */
      const reaches = folderReachedBy({
        segments,
        moduleFolders,
      },);
      if ((reaches.kind !== 'aFolder') || (reaches.folder === here)) continue;
      /**
       The pairs this folder already reaches, which this use adds to.
       */
      const held: Set<string> = edges.get(here,) ?? new Set();
      held.add(reaches.folder,);
      edges.set(
        here,
        held,
      );
      /**
       The use's own key, which the file that makes it is recorded under.
       */
      const key: string = `${here} -> ${reaches.folder}`;
      if (!userOf.has(key,)) userOf.set(
        key,
        path,
      );
      /**
       The moved file the use named, when the folder it resolved to is a target folder and the segment below it names a
       module of that folder.
       */
      const below: string = segments
        .slice(reaches.resolved
          .split('::',)
          .length,)
        .join('::',);
      /**
       The file of the module the use's last segment names, and nothing when the use names a folder.
       */
      const moved = below === '' ? undefined : moduleOfFile.get(`${reaches.resolved}::${below}`,);
      if ((moved !== undefined) && (!movedOf.has(key,))) movedOf.set(
        key,
        moved,
      );
    }
  }
  return {
    folderOfFile,
    edges,
    userOf,
    movedOf,
  };
}

/**
 Whether one folder reaches another, which makes a use between two folders a use inside a loop.

 The folder rule tolerates a `uses` line only for a use inside a loop (`layout_allow_list.rs`, and
 `liveUseEntries`), so a pair whose second folder cannot reach its first is a pair no line may tolerate.

 @param edges - each folder's uses

 @param from - the folder the use leaves

 @param to - the folder the use reaches

 @returns whether the reached folder reaches the leaving folder

 @example
 ```ts
 reachesBack({ edges, from: 'src/a', to: 'src/b' });
 ```
 */
export function reachesBack({
  edges,
  from,
  to,
}: {
  readonly edges: ReadonlyMap<string, ReadonlySet<string>>;
  readonly from: string;
  readonly to: string;
}): boolean {
  /**
   The folders still to walk, and the ones already seen.
   */
  const walk: string[] = [to,];
  /**
   The folders this walk reached, which no folder is walked twice from.
   */
  const seen = new Set<string>([to,],);
  while (walk.length > 0) {
    /**
     The folder this step leaves.
     */
    const here = walk.pop();
    if (here === undefined) continue;
    for (const next of edges.get(here,) ?? new Set()) {
      if (next === from) return true;
      if (seen.has(next,)) continue;
      seen.add(next,);
      walk.push(next,);
    }
  }
  return false;
}

/**
 Every `uses/` link the tree holds now, each by the path it stands at under the crate's root.

 A move needs the links the tree already holds to know which use a line can be a `missing-link` about: a link that
 stands answers the finding, and one that does not is what the line records.

 @param crateRoot - the crate's root

 @returns each link's path under the crate's root, in code unit order

 @example
 ```ts
 await linkPathsNow({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function linkPathsNow({ crateRoot, }: {
  readonly crateRoot: string;
}): Promise<readonly string[]> {
  /**
   Every entry under the crate's source root, which a link is one of.
   */
  const entries: readonly string[] = await everyEntryUnder({ folder: join(
    crateRoot,
    'src',
  ), },);
  /**
   The entries that stand in a folder's `uses/` folder, which a link is one of.
   */
  const candidates: readonly string[] = entries.filter(function inAUsesFolder(path): boolean {
    return path.split('/')
      .includes('uses',);
  },);
  /**
   Whether each candidate is a link, read once for every entry.
   */
  const aLink: readonly boolean[] = await Promise.all(candidates.map(function isOne(path) {
    return isALink({ path: join(
      crateRoot,
      'src',
      path,
    ), },);
  },),);
  /**
   The links the tree holds now, each by its path under the crate's root.
   */
  return candidates.flatMap(function underSrc(
    path,
    at
  ): readonly string[] {
    return aLink[at] === true ? [`src/${path}`,] : [];
  },);
}

/**
 The entries of one list, each kept once, in the order they came.

 @param values - the values to keep

 @returns the values with every repeat after the first left out

 @example
 ```ts
 firstOfEach({ values: ['a', 'b', 'a'] }); // ['a', 'b']
 ```
 */
export function firstOfEach({ values, }: {
  readonly values: readonly string[];
},): readonly string[] {
  /**
   The values as they came, each once.
   */
  const kept: string[] = [];
  /**
   The values already kept, which a repeat is left out by.
   */
  const seen: Set<string> = new Set<string>();
  for (const value of values) {
    if (seen.has(value)) continue;
    seen.add(value,);
    kept.push(value,);
  }
  return kept;
}

/**
 Every line the move wrote, each once, with only the lines the list now holds that it did not hold before.

 A line two old lines emptied into stands once, so the report names one line the move added; a line the list already held
 is no line the move added, so the report leaves it out.

 @param added - the lines the move reported

 @param held - the lines the list holds

 @param stood - the lines the list held before

 @returns each added line once, in the order the move wrote them

 @example
 ```ts
 reportAddedLines({ added, held, stood });
 ```
 */
export function reportAddedLines({
  added,
  held,
  stood,
}: {
  readonly added: readonly AddedAllowLine[];
  readonly held: ReadonlySet<string>;
  readonly stood: ReadonlySet<string>;
},): readonly AddedAllowLine[] {
  /**
   The lines the move added, each once.
   */
  const reported: AddedAllowLine[] = [];
  /**
   The lines already reported, which a line two old lines emptied into is reported once by.
   */
  const written: Set<string> = new Set<string>();
  for (const entry of added) {
    if ((!held.has(entry.line,)) || stood.has(entry.line,)
      || written.has(entry.line,)) continue;
    written.add(entry.line,);
    reported.push(entry,);
  }
  return reported;
}

/**
 The count of each first word in one list's lines.

 @param lines - the list's data lines

 @returns the count of each first word, in code unit order

 @example
 ```ts
 countByFirstWord({ lines: ['uses a -> b', 'link p q'] }); // { link: 1, uses: 1 }
 ```
 */
export function countByFirstWord({ lines, }: {
  readonly lines: readonly string[];
},): Readonly<Record<string, number>> {
  /**
   The count of each first word.
   */
  const counts: Record<string, number> = {};
  for (const line of lines) {
    /**
     The line's first word, which the count is keyed by.
     */
    const word: string = wordOf({
      words: line.split(' ',),
      position: 0,
    },);
    counts[word] = (counts[word] ?? 0) + 1;
  }
  /**
   Each word the list names, in code unit order.
   */
  const words: readonly string[] = Object.keys(counts,)
    .toSorted();
  return Object.fromEntries(words.map(function countOf(word): readonly [
    string,
    number
  ] {
    return [
      word,
      counts[word] ?? 0,
    ];
  },),);
}
