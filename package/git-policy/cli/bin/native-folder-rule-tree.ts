/**
 What the tree says about the folders one allow list names: what stands at a link's path, which folders are groups, which
 folders sit in one loop of the recorded uses, and the link one owed line asks for.

 The answers are the linter's own, so a link this tool writes is the link the linter reads as the one its finding wanted:
 `link_command` in `package/linter/monochromatic-lint/src/layout_link_entries.rs` writes `<folder>/uses/<the target's
 name>` pointing at the target with a path relative to the `uses` folder, `find_groups` in `layout_group_entries.rs`
 recognizes a group, and `use_loops` in `layout_folder_uses.rs` finds the loops a link would join.
 */
import {
  lstat,
  readlink,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
} from 'node:path';

import {
  type UseLine,
  FolderRuleListError,
} from './native-folder-rule-line.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The folder of a source folder that holds the links to the folders its code uses.
 */
export const usesFolderName = 'uses';

/**
 The text a link of this tree holds when its own target cannot be read, which no run writes over.
 */
const unreadableLinkText = 'a target that cannot be read';

/**
 The name a folder's index carries when that folder is a group.

 A group is a folder whose index is a `mod.rs` and that has a source folder directly inside it
 (`package/linter/monochromatic-lint/src/layout_group_entries.rs`, `find_groups`), and the crate's own root folder is
 never a group, because its index is the crate's `lib.rs` and `main.rs`.
 */
const groupIndexName = 'mod.rs';

/**
 The extension a source file carries, which is what makes a folder a source folder.
 */
const sourceExtension = '.rs';

/**
 The segment a crate's own folder has, which holds every source folder a list path names.
 */
const sourceFolderName = 'src';

/**
 The name of the list file the folder rule reads.
 */
const allowListFileName = 'folder-rule.txt';

/**
 The folder of the crate that holds the two allow lists.
 */
const allowListFolderName = 'layout-allow-list';

/**
 The number of nodes one loop holds at least, which is what makes it a loop.
 */
const loopNodes = 2;

/**
 What stands at one path of the tree.

 `absent` is a path nothing holds, `link` is a symbolic link and the text it holds, and `other` is a file, a folder or
 anything else that is not a link.
 */
export type Standing =
  | {
    /**
     Marks a path nothing holds.
     */
    readonly kind: 'absent';
  }
    | {
    /**
     Marks a symbolic link.
     */
      readonly kind: 'link';
    /**
     The text the link holds.
     */
      readonly text: string;
    }
    | {
    /**
     Marks a path that is not a symbolic link.
     */
      readonly kind: 'other';
    };

/**
 The link one owed line asks for: where it goes and what its own text holds.
 */
export type LinkPlan = {
  /**
   The entry's path, relative to the crate's root.
   */
  readonly entryPath: string;
  /**
   What the link's own text holds, relative to the `uses` folder.
   */
  readonly linkTarget: string;
};

/**
 Every group folder of one crate, read from the tree alone through the crate's one walk.

 A group is a folder whose index is a `mod.rs` and that has a source folder directly inside it
 (`package/linter/monochromatic-lint/src/layout_group_entries.rs`, `find_groups`), and the crate's root folder is never
 a group, because its index is the crate's `lib.rs` and `main.rs`.

 @param crateRoot - the crate's own folder, whose `src` is the tree every list path starts below

 @returns the groups' paths relative to it, each once

 @throws FolderRuleListError when the crate's `src` folder cannot be read

 @example
 ```ts
 const groups = await groupFoldersOf('/repo/package/git-policy/cli');
 groups.has('src/native/health'); // => true
 ```
 */
export async function groupFoldersOf(crateRoot: string,): Promise<ReadonlySet<string>> {
  /**
   The crate's own source folder, which every path of the list starts below.
   */
  const src = join(
    crateRoot,
    sourceFolderName,
  );
  /**
   Every file of the crate's source folder, each once, read through the one walk.
   */
  const files = await sourceFilesBelow(src,);
  /**
   Every folder that holds a source file.
   */
  const sources: Set<string> = new Set<string>();
  /**
   Every folder whose index is a `mod.rs`.
   */
  const indexes: Set<string> = new Set<string>();
  for (const file of files) {
    if (!file.endsWith(sourceExtension,)) continue;
    /**
     The file's path relative to the crate's root, which is how the list writes one.
     */
    const path = relative(
      crateRoot,
      file,
    );
    /**
     The folder the file sits in.
     */
    const folder = dirname(path,);
    sources.add(folder,);
    if (basename(path,) === groupIndexName) indexes.add(folder,);
  }
  /**
   The groups, each a folder whose index is a `mod.rs` and that has a source folder directly inside it.
   */
  const groups: Set<string> = new Set<string>();
  for (const index of indexes) {
    /**
     Whether a source folder sits directly inside this one.
     */
    const inside = [...sources,].some(function directlyIn(folder): boolean {
      return (folder !== index) && (dirname(folder,) === index);
    },);
    if (inside) groups.add(index,);
  }
  return groups;
}

/**
 Every file below one source folder, read through the crate's one walk.

 @param root - the folder to walk

 @returns the files' absolute paths

 @throws FolderRuleListError when the folder cannot be read

 @example
 ```ts
 const files = await sourceFilesBelow('/repo/package/git-policy/cli/src');
 ```
 */
async function sourceFilesBelow(root: string,): Promise<readonly string[]> {
  try {
    return await sourceTreeFiles({ root, },);
  }
  catch (error) {
    throw new FolderRuleListError(
      `the folder ${root} cannot be read, so no group folder of this tree can be told: ${String(error)}`,
      { cause: error, },
    );
  }
}

/**
 Whether one folder is above another in the tree.

 @param ancestor - the folder that may be the ancestor

 @param folder - the folder below it

 @returns whether the second sits anywhere below the first

 @example
 ```ts
 isAncestorOf('src/native', 'src/native/a'); // => true
 isAncestorOf('src/native/a', 'src/native/a'); // => false
 ```
 */
export function isAncestorOf({
  ancestor,
  folder,
}: {
  readonly ancestor: string;
  readonly folder: string;
},): boolean {
  return folder.startsWith(`${ancestor}/`,);
}

/**
 Whether one path of the crate is a folder of its tree.

 @param crateRoot - the crate's own folder

 @param path - the path, relative to it

 @returns whether a folder stands there, read without following a link

 @throws FolderRuleListError when the path is there and cannot be read

 @example
 ```ts
 await isFolderOfTheTree('/repo/package/git-policy/cli', 'src/native/a');
 ```
 */
export async function isFolderOfTheTree({
  crateRoot,
  path,
}: {
  readonly crateRoot: string;
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     What the crate's own path holds, without following a link.
     */
    const found = await lstat(join(
      crateRoot,
      path,
    ),);
    return found.isDirectory();
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error)
      && (error.code === 'ENOENT')) return false;
    throw new FolderRuleListError(
      `the path ${path} cannot be read: ${String(error)}`,
      { cause: error, },
    );
  }
}

/**
 What stands at one path of the crate, read without following a link.

 @param path - the path, read as the operating system holds it

 @returns `absent`, the text of a link, or that something else stands there

 @throws FolderRuleListError when the path is there and cannot be read

 @example
 ```ts
 const standing = await standingAt('/repo/package/git-policy/cli/src/native/a/uses/b');
 ```
 */
export async function standingAt(path: string,): Promise<Standing> {
  try {
    /**
     What the path itself is, without following a link.
     */
    const found = await lstat(path,);
    if (!found.isSymbolicLink()) return { kind: 'other', };
    try {
      return {
        kind: 'link',
        text: await readlink(path,),
      };
    }
    catch (error) {
      return {
        kind: 'link',
        text: `${unreadableLinkText}: ${String(error)}`,
      };
    }
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error)
      && (error.code === 'ENOENT')) return { kind: 'absent', };
    throw new FolderRuleListError(
      `the path ${path} cannot be read: ${String(error)}`,
      { cause: error, },
    );
  }
}

/**
 Every node of one graph, in the order its walk finished, which is what a two-pass component search reads.

 The walk carries its own stack, so a graph of any depth is read in one pass and no stack of the machine's is spent.

 @param edges - the graph's edges, one list per node

 @returns each node's number, in the order its walk finished

 @example
 ```ts
 finishingOrder([[1], []]); // => [1, 0]
 ```
 */
function finishingOrder(edges: readonly (readonly number[])[],): readonly number[] {
  /**
   Whether each node's walk has started.
   */
  const seen: boolean[] = edges.map(function unvisited(): boolean {
    return false;
  },);
  /**
   Each node's number, in the order its walk finished.
   */
  const finished: number[] = [];
  for (const [start,] of edges.entries()) {
    if (seen[start] === true) continue;
    seen[start] = true;
    /**
     The walk's own stack: a node, and whether its children are already listed.
     */
    const work: {
      readonly node: number;
      readonly expanded: boolean
    }[] = [{
      node: start,
      expanded: false,
    },];
    while (work.length > 0) {
      /**
       The node this step of the walk reads.
       */
      const frame = work.pop();
      if (frame === undefined) continue;
      if (frame.expanded) {
        finished.push(frame.node,);
        continue;
      }
      work.push({
        node: frame.node,
        expanded: true,
      },);
      for (const next of edges[frame.node] ?? []) {
        if (seen[next] === true) continue;
        seen[next] = true;
        work.push({
          node: next,
          expanded: false,
        },);
      }
    }
  }
  return finished;
}

/**
 The folders that sit in one loop of the uses a list records, each with a mark its loop holds.

 The loops are the strongly connected components of the uses graph, which is the answer the linter's own `use_loops`
 computes (`package/linter/monochromatic-lint/src/layout_folder_uses.rs:174`, over `layout_loops::find_loops`): two
 folders in one component reach each other through the uses the list tolerates, so a link joining them would put the
 crate's links in a loop that `cargo package` follows without end.

 @param uses - the uses the list records

 @returns the loop's mark for each folder that sits in one, and nothing for a folder that sits in none

 @example
 ```ts
 const loopOf = loopsOf(uses);
 loopOf.get('src/native/a'); // a number when a uses b and b uses a
 ```
 */
export function loopsOf(uses: readonly UseLine[],): ReadonlyMap<string, number> {
  /**
   Every folder the uses name, in code unit order, each once.
   */
  const names = [...new Set(uses.flatMap(function bothEnds(use): readonly string[] {
    return [
      use.from,
      use.to,
    ];
  },),),].toSorted();
  /**
   Each folder's number, which is its place in `names`.
   */
  const position = new Map<string, number>(names.map(function numbered(
    name,
    index
  ): [
    string,
    number
  ] {
    return [
      name,
      index,
    ];
  },),);
  /**
   Each folder's uses, as the numbers of the folders they name.
   */
  const forward: number[][] = names.map(function noEdges(): number[] {
    return [];
  },);
  /**
   Each folder's users, as the numbers of the folders that use it.
   */
  const backward: number[][] = names.map(function noEdges(): number[] {
    return [];
  },);
  for (const use of uses) {
    /**
     The number of the folder whose code makes the use.
     */
    const from = position.get(use.from,);
    /**
     The number of the folder the use names.
     */
    const to = position.get(use.to,);
    if ((from === undefined) || (to === undefined)) continue;
    forward[from]
      ?.push(to,);
    backward[to]
      ?.push(from,);
  }
  /**
   Every node's number, in the order its walk finished, which the second pass reads backwards.
   */
  const finished = finishingOrder(forward,);
  /**
   The loop's mark for each folder that sits in one.
   */
  const loopOf: Map<string, number> = new Map<string, number>();
  /**
   Whether each node was already counted into a loop.
   */
  const seen: boolean[] = names.map(function unvisited(): boolean {
    return false;
  },);
  for (const start of finished.toReversed()) {
    /**
     The nodes this component holds.
     */
    const members: number[] = [];
    /**
     The walk's own stack, which reads the reverse graph.
     */
    const work: number[] = [start,];
    while (work.length > 0) {
      /**
       The node this step of the walk reads.
       */
      const node = work.pop();
      if ((node === undefined) || (seen[node] === true)) continue;
      seen[node] = true;
      members.push(node,);
      for (const next of backward[node] ?? []) {
        if (seen[next] !== true) work.push(next,);
      }
    }
    /**
     The component's members, of which the first names the loop its folders carry as their mark.
     */
    const [mark,] = members;
    if ((mark === undefined) || (members.length < loopNodes)) continue;
    for (const member of members) {
      /**
       The folder's path, which is the key this reading answers.
       */
      const name = names[member];
      if (name !== undefined) loopOf.set(
        name,
        mark,
      );
    }
  }
  return loopOf;
}

/**
 The link one owed line asks for: where it goes and what its own text holds.

 @param crateRoot - the crate's own folder

 @param from - the folder whose code uses the target, which holds the `uses` folder

 @param to - the folder the link names

 @returns the entry's path relative to the crate's root, and the text the link holds

 @example
 ```ts
 const link = linkOf('/c', 'src/native/a', 'src/native/b');
 link.entryPath; // => 'src/native/a/uses/b'
 link.linkTarget; // => '../../b'
 ```
 */
export function linkOf({
  crateRoot,
  from,
  to,
}: {
  readonly crateRoot: string;
  readonly from: string;
  readonly to: string;
},): LinkPlan {
  return {
    entryPath: `${from}/${usesFolderName}/${basename(to,)}`,
    linkTarget: relative(
      join(
        crateRoot,
        from,
        usesFolderName,
      ),
      join(
        crateRoot,
        to,
      ),
    ),
  };
}

/**
 The sentence a run prints when the tree holds no group folder, so no summary line was read.

 @returns the sentence, which says what a group folder is

 @example
 ```ts
 console.log(noGroupFolderNote());
 ```
 */
export function noGroupFolderNote(): string {
  return 'no group folder in this tree, so no summary-missing line was read '
    + `(a group is a folder holding a ${groupIndexName} and a source folder directly inside it)`;
}

/**
 The uses lines that hold each loop of one list, keyed by the loop's mark.

 A refusal that no single line decides still names lines of the list: the uses inside the loop are what put the two
 folders together, so the sentence quotes them.

 @param uses - the uses the list records

 @param loopOf - the loop's mark for each folder that sits in one

 @returns the lines of the uses inside each loop, in the order the list holds them

 @example
 ```ts
 const linesOfLoop = loopLinesOf(uses, loopsOf(uses));
 ```
 */
export function loopLinesOf({
  uses,
  loopOf
}: {
  readonly uses: readonly UseLine[];
  readonly loopOf: ReadonlyMap<string, number>;
},): ReadonlyMap<number, readonly number[]> {
  /**
   The lines of the uses inside each loop, keyed by the loop's mark.
   */
  const lines: Map<number, number[]> = new Map<number, number[]>();
  for (const use of uses) {
    /**
     The loop the folder whose code makes the use sits in.
     */
    const fromLoop = loopOf.get(use.from,);
    if ((fromLoop === undefined) || (loopOf.get(use.to,) !== fromLoop)) continue;
    /**
     The lines this loop already holds, when another use of it was read first.
     */
    const held = lines.get(fromLoop,);
    if (held === undefined) {
      lines.set(
        fromLoop,
        [use.line,],
      );
      continue;
    }
    held.push(use.line,);
  }
  return lines;
}

/**
 The list a run reads when a caller names none, which is the folder rule's own.

 @param crateRoot - the crate's own folder

 @returns the absolute path of `layout-allow-list/folder-rule.txt` below it

 @example
 ```ts
 allowListOf('/repo/package/git-policy/cli');
 ```
 */
export function allowListOf(crateRoot: string,): string {
  return join(
    crateRoot,
    allowListFolderName,
    allowListFileName,
  );
}
