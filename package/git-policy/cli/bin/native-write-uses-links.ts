#!/usr/bin/env node
/**
 Write each `uses/` link the folder rule's allow list names, delete that finding's line in the same change, and refuse
 every link the record forbids.

 The rule the record gives (`AGENTS.md` rules `LYD`, `LYL` and `LYF`, and
 `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`) is that a folder's `uses/` links are written when
 that folder's uses no longer loop, and that the lines recording them are deleted in the same change. Until this tool a
 person held that rule: the linter reported each owed link with the command that makes it, and the person typed the
 command and deleted the line by hand. Nothing checked that the link was one the record allows, and nothing deleted the
 line when the link was written.

 So this reads the list, answers every line that names an owed link, and writes the links the record allows and no
 others:

 - a `missing-link <folder> -> <target>` line is written only when no `uses` line names the pair, the two folders do not
   already sit in one loop the `uses` lines tolerate, and the target is neither the folder nor an ancestor of it;
 - a `summary-missing <group> <entry>` line is written only when the group is a group folder of this tree and no `uses`
   line names that group on either side.

 A link is made the way the linter's own help prints it (`link_command`,
 `package/linter/monochromatic-lint/src/layout_link_entries.rs:122`): `<folder>/uses/<the target's name>`, pointing at
 the target with a path relative to the `uses` folder, so the link the tool writes is the link the linter reads as the
 one its finding wanted.

 A dry run is the default and `--write` acts, because the allow list is written by rounds running at the same time, and a
 run that wants to see what a write would do must not put its own link in their path.

 Unapproved and non-final: the owner declares completion.
 */
import {
  lstat,
  mkdir,
  readFile,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import { parseArgs } from 'node:util';

import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The name this tool prints in every refusal it makes from the command line.

 `native-write-uses-links`.
 */
const programName = 'native-write-uses-links';

/**
 The crate's root, which is the folder this command's `bin/` sits in.

 `package/git-policy/cli`.
 */
const defaultCrateRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 The folder of a source folder that holds the links to the folders its code uses.
 */
const usesFolderName = 'uses';

/**
 The arrow one line of the list writes between the two folders of a use.
 */
const arrow = '->';

/**
 The one word a line of the list starts with that records a use inside a tolerated loop.
 */
const useWord = 'uses';

/**
 The one word a line of the list starts with that records a link a folder owes.
 */
const missingLinkWord = 'missing-link';

/**
 The one word a line of the list starts with that records a summary link a group owes.
 */
const summaryMissingWord = 'summary-missing';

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
 What one line of the list says, in the words this tool acts on.

 A `write` is a link the record allows, a `refused` is a link the record forbids, and a `fault` is an entry the tool will
 not act on because the tree already stands in a way the line does not explain.
 */
export type EntryAnswer =
  | {
    /** The link this entry owes, which the record allows. */
    readonly kind: 'write';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** The entry's path, relative to the crate's root. */
    readonly entryPath: string;
    /** What the link's own text holds, relative to the `uses` folder. */
    readonly linkTarget: string;
  }
  | {
    /** The entry the record forbids, which the tool leaves as it stands. */
    readonly kind: 'refused';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** The line of the list that decides the refusal, which is the entry's own when nothing else does. */
    readonly decidedBy: number;
    /** One sentence saying why the record forbids the link. */
    readonly reason: string;
  }
  | {
    /** The entry the tool will not act on, because the tree stands in a way its line does not explain. */
    readonly kind: 'fault';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** One sentence saying what the tree holds where the entry must go. */
    readonly reason: string;
  };

/**
 What one run of the tool answered.

 The answers stand in the order the list holds its lines, so a reader compares the run with the file line by line.
 */
export type WriteUsesLinksReport = {
  /** The list the run read, relative to the crate's root. */
  readonly allowList: string;
  /** Whether the run changed nothing (`true`) or wrote the links and deleted their lines (`false`). */
  readonly dryRun: boolean;
  /** Every data line of the list, which is every line but the comments and the empty ones. */
  readonly entriesRead: number;
  /** One answer per line that names an owed link, in the order the list holds them. */
  readonly answered: readonly EntryAnswer[];
  /** The sentence a reader needs when the tree holds no group folder, and nothing otherwise. */
  readonly summaryNote: string | undefined;
  /** The status the command exits with: `0` for a run that answered its list, `1` for a write run that met a fault. */
  readonly exitCode: number;
};

/**
 What the list or an entry of it could not be read as, which is no state a retry of a later step mends.

 The tool refuses the whole list rather than guessing: a line it cannot read as one of the three shapes it acts on is a
 line whose owed link nobody can write from this reading.
 */
export class FolderRuleListError extends Error {
  /**
   Names the list and the line, or the entry, that this reading cannot make sense of.

   @param message - what the tool could not read
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'FolderRuleListError';
  }
}

/**
 One use the list records, with the line it stands on.

 The pair is the two folders the line names, each written as the list writes it, relative to the crate's root.
 */
type UseLine = {
  /** The line of the list the use stands on. */
  readonly line: number;
  /** The folder whose code makes the use. */
  readonly from: string;
  /** The folder the use names. */
  readonly to: string;
};

/**
 One line that names a link a folder or a group owes.
 */
type OwedLine = {
  /** The line of the list the finding stands on. */
  readonly line: number;
  /** The line's own text, trimmed as the list holds it. */
  readonly text: string;
  /** The folder that owes the link, or the group that owes the summary link. */
  readonly from: string;
  /** The folder the link points at, or the entry the summary links. */
  readonly to: string;
};

/**
 Every use, owed link and summary link one list holds, and how many data lines it holds.

 The three lists keep the order the file holds them, which is the order the answers print in.
 */
type ListReading = {
  /** The uses the list records. */
  readonly uses: readonly UseLine[];
  /** The links a folder owes. */
  readonly missingLinks: readonly OwedLine[];
  /** The summary links a group owes. */
  readonly summaryLinks: readonly OwedLine[];
  /** How many data lines the list holds, which is every line but the comments and the empty ones. */
  readonly entriesRead: number;
};

/**
 What stands at one path of the tree.

 `absent` is a path nothing holds, `link` is a symbolic link and the text it holds, and `other` is a file, a folder or
 anything else that is not a link.
 */
type Standing =
  | { readonly kind: 'absent'; }
  | { readonly kind: 'link'; readonly text: string; }
  | { readonly kind: 'other'; };

/**
 The sentence that refuses one line the tool cannot read as the shape its word names.

 @param options - the list, the line, its text, and the shape the word takes

 @returns the sentence, which names the file, the line and the shape

 @example
 ```ts
 unreadableShape({ path: 'folder-rule.txt', line: 1, text: 'missing-link src/a', shape: 'missing-link <folder> -> <target>' });
 ```
 */
function unreadableShape({ path, line, text, shape, }: {
  readonly path: string;
  readonly line: number;
  readonly text: string;
  readonly shape: string;
},): string {
  return `${path} line ${String(line,)} holds \`${text}\`, which is not the shape a line of this list takes: `
    + `${shape}, with the words separated by one space.`;
}

/**
 The two folders one `uses` line names, in the order it writes them.

 @param options - the line's text, trimmed

 @returns the pair, or nothing when the line does not hold one

 @example
 ```ts
 usePair({ text: 'uses src/native/a -> src/native/b' }); // => { from: 'src/native/a', to: 'src/native/b' }
 ```
 */
function usePair({ text, }: {
  readonly text: string;
},): { readonly from: string; readonly to: string; } | undefined {
  const words: readonly string[] = text.split(' ',);
  if (words.length !== 4 || words[0] !== useWord || words[2] !== arrow) return undefined;
  const from: string | undefined = words[1];
  const to: string | undefined = words[3];
  if (from === undefined || to === undefined || from === '' || to === '') return undefined;
  return {
    from,
    to,
  };
}

/**
 The folder and its target one owed-link line names.

 @param options - the line's text, trimmed, and the word the line starts with

 @returns the pair, or nothing when the line does not hold one

 @example
 ```ts
 owedPair({ text: 'missing-link src/native/a -> src/native/b', word: 'missing-link' }); // => { from: 'src/native/a', to: 'src/native/b' }
 owedPair({ text: 'summary-missing src/native/g src/native/b', word: 'summary-missing' }); // => { from: 'src/native/g', to: 'src/native/b' }
 ```
 */
function owedPair({ text, word, }: {
  readonly text: string;
  readonly word: string;
},): { readonly from: string; readonly to: string; } | undefined {
  const words: readonly string[] = text.split(' ',);
  const wanted: number = word === missingLinkWord ? 4 : 3;
  if (words.length !== wanted || words[0] !== word) return undefined;
  if (word === missingLinkWord && words[2] !== arrow) return undefined;
  const from: string | undefined = words[1];
  const to: string | undefined = word === missingLinkWord ? words[3] : words[2];
  if (from === undefined || to === undefined || from === '' || to === '') return undefined;
  return {
    from,
    to,
  };
}

/**
 The three lists one allow list holds, read line by line.

 @param options - the list's text and the list's path, which every refusal names

 @returns every use, owed link and summary link, and how many data lines the list holds

 @throws FolderRuleListError when a line of one of the three shapes this tool acts on cannot be read as one

 @example
 ```ts
 const reading = readTheList({ text, path: 'layout-allow-list/folder-rule.txt' });
 ```
 */
function readTheList({ text, path, }: {
  readonly text: string;
  readonly path: string;
},): ListReading {
  const uses: UseLine[] = [];
  const missingLinks: OwedLine[] = [];
  const summaryLinks: OwedLine[] = [];
  let entriesRead = 0;
  for (const [index, raw,] of text.split('\n',).entries()) {
    const trimmed: string = raw.trim();
    if (trimmed === '' || trimmed.startsWith('#',)) continue;
    entriesRead += 1;
    const line: number = index + 1;
    const word: string = trimmed.split(' ',)[0] ?? '';
    if (word === useWord) {
      const pair: { readonly from: string; readonly to: string; } | undefined = usePair({ text: trimmed, },);
      if (pair === undefined) {
        throw new FolderRuleListError(unreadableShape({
          path,
          line,
          text: trimmed,
          shape: `${useWord} <folder> ${arrow} <folder>`,
        },),);
      }
      uses.push({
        line,
        ...pair,
      },);
      continue;
    }
    if (word !== missingLinkWord && word !== summaryMissingWord) continue;
    const pair: { readonly from: string; readonly to: string; } | undefined = owedPair({
      text: trimmed,
      word,
    },);
    if (pair === undefined) {
      throw new FolderRuleListError(unreadableShape({
        path,
        line,
        text: trimmed,
        shape: word === missingLinkWord
          ? `${missingLinkWord} <folder> ${arrow} <target>`
          : `${summaryMissingWord} <group> <entry>`,
      },),);
    }
    const owed: OwedLine = {
      line,
      text: trimmed,
      ...pair,
    };
    if (word === missingLinkWord) missingLinks.push(owed,);
    else summaryLinks.push(owed,);
  }
  return {
    uses,
    missingLinks,
    summaryLinks,
    entriesRead,
  };
}

/**
 The list's own text, read from one path.

 @param options - the list's path

 @returns the file's text

 @throws FolderRuleListError when the file cannot be read

 @example
 ```ts
 const text = await readTheListFile({ path: 'layout-allow-list/folder-rule.txt' });
 ```
 */
async function readTheListFile({ path, }: {
  readonly path: string;
},): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    throw new FolderRuleListError(`the allow list ${path} cannot be read: ${String(error)}`, { cause: error, },);
  }
}

/**
 What stands at one path of the crate, read without following a link.

 @param options - the path, read as the operating system holds it

 @returns `absent`, the text of a link, or that something else stands there

 @example
 ```ts
 const standing = await standingAt({ path: '/repo/package/git-policy/cli/src/native/a/uses/b' });
 ```
 */
async function standingAt({ path, }: {
  readonly path: string;
},): Promise<Standing> {
  try {
    const found = await lstat(path,);
    if (!found.isSymbolicLink()) return { kind: 'other', };
    return {
      kind: 'link',
      text: await readLinkText({ path, },),
    };
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error) && (error.code === 'ENOENT')) return { kind: 'absent', };
    throw error;
  }
}

/**
 The text one symbolic link holds, which is what a reader compares its target with.

 @param options - the link's path

 @returns the link's own text, or a sentence saying it cannot be read

 @example
 ```ts
 const text = await readLinkText({ path: '/repo/package/git-policy/cli/src/native/a/uses/b' });
 ```
 */
async function readLinkText({ path, }: {
  readonly path: string;
},): Promise<string> {
  try {
    return await readlink(path,);
  }
  catch {
    return 'a target that cannot be read';
  }
}

/**
 Whether one folder is above another in the tree.

 @param options - the folder that may be the ancestor, and the folder below it

 @returns whether the second sits anywhere below the first

 @example
 ```ts
 isAncestorOf({ ancestor: 'src/native', folder: 'src/native/a' }); // => true
 isAncestorOf({ ancestor: 'src/native/a', folder: 'src/native/a' }); // => false
 ```
 */
function isAncestorOf({ ancestor, folder, }: {
  readonly ancestor: string;
  readonly folder: string;
},): boolean {
  return folder.startsWith(`${ancestor}/`,);
}

/**
 Whether one path of the crate is a folder of its tree.

 @param options - the crate's root and the path, relative to it

 @returns whether a folder stands there, read without following a link

 @example
 ```ts
 await isFolderOfTheTree({ crateRoot: '/repo/package/git-policy/cli', path: 'src/native/a' });
 ```
 */
async function isFolderOfTheTree({ crateRoot: root, path, }: {
  readonly crateRoot: string;
  readonly path: string;
},): Promise<boolean> {
  try {
    const found = await lstat(join(
      root,
      path,
    ),);
    return found.isDirectory();
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error) && (error.code === 'ENOENT')) return false;
    throw error;
  }
}

/**
 The sentence a run prints when the tree holds no group folder, so no summary line was read.

 @returns the sentence, which says what a group folder is

 @example
 ```ts
 console.log(noGroupFolderNote());
 ```
 */
function noGroupFolderNote(): string {
  return 'no group folder in this tree, so no summary-missing line was read '
    + `(a group is a folder holding a ${groupIndexName} and a source folder directly inside it)`;
}

/**
 Every group folder of one crate, read from the tree alone through the crate's one walk.

 A group is a folder whose index is a `mod.rs` and that has a source folder directly inside it
 (`package/linter/monochromatic-lint/src/layout_group_entries.rs`, `find_groups`), and the crate's root folder is never
 a group, because its index is the crate's `lib.rs` and `main.rs`.

 @param options - the crate's root

 @returns the groups' paths relative to it, each once

 @throws FolderRuleListError when the crate's `src/` folder cannot be read

 @example
 ```ts
 const groups = await groupFoldersOf({ crateRoot: '/repo/package/git-policy/cli' });
 groups.has('src/native/health'); // => true
 ```
 */
async function groupFoldersOf({ crateRoot: root, }: {
  readonly crateRoot: string;
},): Promise<ReadonlySet<string>> {
  let files: readonly string[];
  try {
    files = await sourceTreeFiles({ root: join(root, 'src',), },);
  }
  catch (error) {
    throw new FolderRuleListError(
      `the folder ${join(root, 'src',)} cannot be read, so no group folder of this tree can be told: ${String(error)}`,
      { cause: error, },
    );
  }
  const sources: Set<string> = new Set<string>();
  const indexes: Set<string> = new Set<string>();
  for (const file of files) {
    if (!file.endsWith(sourceExtension,)) continue;
    const path: string = relative(
      root,
      file,
    );
    const folder: string = dirname(path,);
    sources.add(folder,);
    if (basename(path,) === groupIndexName) indexes.add(folder,);
  }
  const groups: Set<string> = new Set<string>();
  for (const index of indexes) {
    const inside: boolean = [...sources,].some(function directlyIn(folder): boolean {
      return folder !== index && dirname(folder,) === index;
    },);
    if (inside) groups.add(index,);
  }
  return groups;
}

/**
 Every node of one graph, in the order its walk finished, which is what a two-pass component search reads.

 The walk carries its own stack, so a graph of any depth is read in one pass and no stack of the machine's is spent.

 @param options - the graph's edges, one list per node

 @returns each node's number, in the order its walk finished

 @example
 ```ts
 finishingOrder({ edges: [[1], []] }); // => [1, 0]
 ```
 */
function finishingOrder({ edges, }: {
  readonly edges: readonly (readonly number[])[];
},): readonly number[] {
  const seen: boolean[] = edges.map(function unvisited(): boolean {
    return false;
  },);
  const finished: number[] = [];
  for (const [start,] of edges.entries()) {
    if (seen[start] === true) continue;
    seen[start] = true;
    const work: { readonly node: number; readonly expanded: boolean; }[] = [{ node: start, expanded: false, },];
    while (work.length > 0) {
      const frame: { readonly node: number; readonly expanded: boolean; } | undefined = work.pop();
      if (frame === undefined) continue;
      if (frame.expanded) {
        finished.push(frame.node,);
        continue;
      }
      work.push({ node: frame.node, expanded: true, },);
      for (const next of edges[frame.node] ?? []) {
        if (seen[next] === true) continue;
        seen[next] = true;
        work.push({ node: next, expanded: false, },);
      }
    }
  }
  return finished;
}

/**
 The folders that sit in one loop of the uses the list records, each with the loop's number.

 The loops are the strongly connected components of the uses graph, which is the answer the linter's own `use_loops`
 computes (`package/linter/monochromatic-lint/src/layout_folder_uses.rs:174`, over `layout_loops::find_loops`): two
 folders in one component reach each other through the uses the list tolerates, so a link joining them would put the
 crate's links in a loop that `cargo package` follows without end.

 @param options - the uses the list records

 @returns the loop's number for each folder that sits in one, and nothing for a folder that sits in none

 @example
 ```ts
 const loopOf = loopsOf({ uses });
 loopOf.get('src/native/a'); // => 0 when a uses b and b uses a
 ```
 */
function loopsOf({ uses, }: {
  readonly uses: readonly UseLine[];
},): ReadonlyMap<string, number> {
  const names: string[] = [...new Set(uses.flatMap(function bothEnds(use): readonly string[] {
    return [use.from, use.to,];
  },),),].toSorted();
  const position: Map<string, number> = new Map(names.map(function numbered(name, index): [string, number] {
    return [name, index,];
  },),);
  const forward: number[][] = names.map(function noEdges(): number[] {
    return [];
  },);
  const backward: number[][] = names.map(function noEdges(): number[] {
    return [];
  },);
  for (const use of uses) {
    const from: number | undefined = position.get(use.from,);
    const to: number | undefined = position.get(use.to,);
    if (from === undefined || to === undefined) continue;
    const out: number[] | undefined = forward[from];
    const back: number[] | undefined = backward[to];
    if (out === undefined || back === undefined) continue;
    out.push(to,);
    back.push(from,);
  }
  const finished: readonly number[] = finishingOrder({ edges: forward, },);
  const loopOf: Map<string, number> = new Map<string, number>();
  const seen: boolean[] = names.map(function unvisited(): boolean {
    return false;
  },);
  let loop = 0;
  for (const start of finished.toReversed()) {
    const members: number[] = [];
    const work: number[] = [start,];
    while (work.length > 0) {
      const node: number | undefined = work.pop();
      if (node === undefined || seen[node] === true) continue;
      seen[node] = true;
      members.push(node,);
      for (const next of backward[node] ?? []) {
        if (seen[next] !== true) work.push(next,);
      }
    }
    if (members.length < 2) continue;
    for (const member of members) {
      const name: string | undefined = names[member];
      if (name !== undefined) loopOf.set(name, loop,);
    }
    loop += 1;
  }
  return loopOf;
}

/**
 The link one owed line asks for: where it goes and what its own text holds.

 @param options - the crate's root, the folder that owes the link and the folder the link names

 @returns the entry's path relative to the crate's root, and the text the link holds

 @example
 ```ts
 const link = linkOf({ crateRoot: '/c', from: 'src/native/a', to: 'src/native/b' });
 link.entryPath; // => 'src/native/a/uses/b'
 link.linkTarget; // => '../../b'
 ```
 */
function linkOf({ crateRoot: root, from, to, }: {
  readonly crateRoot: string;
  readonly from: string;
  readonly to: string;
},): { readonly entryPath: string; readonly linkTarget: string; } {
  return {
    entryPath: `${from}/${usesFolderName}/${basename(to,)}`,
    linkTarget: relative(
      join(
        root,
        from,
        usesFolderName,
      ),
      join(root, to,),
    ),
  };
}

/**
 The use the list holds for one pair, which is the line that refuses the link joining them.

 @param options - the uses the list records, and the pair

 @returns the first line naming the pair, and nothing when the list names it on no line

 @example
 ```ts
 const use = useOfThePair({ uses, from: 'src/native/a', to: 'src/native/b' });
 ```
 */
function useOfThePair({ uses, from, to, }: {
  readonly uses: readonly UseLine[];
  readonly from: string;
  readonly to: string;
},): UseLine | undefined {
  for (const use of uses) {
    if (use.from === from && use.to === to) return use;
  }
  return undefined;
}

/**
 The use the list holds naming one folder on either side, which is what refuses a group's summary link.

 @param options - the uses the list records, and the folder the summary is about

 @returns the first line naming that folder on either side, and nothing when no line names it

 @example
 ```ts
 const use = useNamingTheFolder({ uses, folder: 'src/native/group' });
 ```
 */
function useNamingTheFolder({ uses, folder, }: {
  readonly uses: readonly UseLine[];
  readonly folder: string;
},): UseLine | undefined {
  for (const use of uses) {
    if (use.from === folder || use.to === folder) return use;
  }
  return undefined;
}

/**
 One refusal, said in the answer's own words.

 @param options - the entry, the line that decides the refusal, and the sentence saying why

 @returns the answer this entry gets

 @example
 ```ts
 refused({ owed, decidedBy: 463, reason: 'the list holds uses a -> b, a use inside a loop it tolerates' });
 ```
 */
function refused({ owed, decidedBy, reason, }: {
  readonly owed: OwedLine;
  readonly decidedBy: number;
  readonly reason: string;
},): EntryAnswer {
  return {
    kind: 'refused',
    line: owed.line,
    text: owed.text,
    decidedBy,
    reason,
  };
}

/**
 One fault, said in the answer's own words.

 @param options - the entry and the sentence saying what the tree holds where the entry must go

 @returns the answer this entry gets

 @example
 ```ts
 fault({ owed, reason: 'src/native/a/uses/b already stands as a link to ../../c' });
 ```
 */
function fault({ owed, reason, }: {
  readonly owed: OwedLine;
  readonly reason: string;
},): EntryAnswer {
  return {
    kind: 'fault',
    line: owed.line,
    text: owed.text,
    reason,
  };
}

/**
 The answer one owed link needs: the link it owes, the refusal the list decides, or the fault the tree makes.

 @param options - the crate's root, the entry, the use line that decides it, whether the group is no group of this
 tree, the loops the uses make, and whether a group's summary is the subject

 @returns the answer this entry gets, in the list's own words

 @example
 ```ts
 const answer = await answerOf({ crateRoot, owed, decidingUse: undefined, notAGroup: false, loopOf, summary: false });
 ```
 */
async function answerOf({ crateRoot: root, owed, decidingUse, notAGroup, loopOf, summary, }: {
  readonly crateRoot: string;
  readonly owed: OwedLine;
  readonly decidingUse: UseLine | undefined;
  readonly notAGroup: boolean;
  readonly loopOf: ReadonlyMap<string, number>;
  readonly summary: boolean;
},): Promise<EntryAnswer> {
  if (notAGroup) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.from} is not a group folder of this tree, so its summary link is not this tool's to write`,
    },);
  }
  if (decidingUse !== undefined) {
    return refused({
      owed,
      decidedBy: decidingUse.line,
      reason: summary
        ? `the list holds uses ${decidingUse.from} ${arrow} ${decidingUse.to}, `
          + `so the group ${owed.from} sits on one side of a loop it tolerates`
        : `the list holds uses ${decidingUse.from} ${arrow} ${decidingUse.to}, a use inside a loop it tolerates`,
    },);
  }
  const fromLoop: number | undefined = loopOf.get(owed.from,);
  const toLoop: number | undefined = loopOf.get(owed.to,);
  if (!summary && fromLoop !== undefined && fromLoop === toLoop) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.from} and ${owed.to} sit in one loop of the uses lines this list tolerates, `
        + 'and no line names the pair',
    },);
  }
  if (!summary && owed.to === owed.from) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.to} is the folder itself, so a link would point at the folder it sits in`,
    },);
  }
  if (!summary && isAncestorOf({ ancestor: owed.to, folder: owed.from, },)) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.to} is an ancestor of ${owed.from}, so the link would point up its own tree`,
    },);
  }
  for (const folder of [owed.from, owed.to,]) {
    if (await isFolderOfTheTree({ crateRoot: root, path: folder, },)) continue;
    return fault({
      owed,
      reason: `${folder} is not a folder of this tree, so no link of it can be read`,
    },);
  }
  const link: { readonly entryPath: string; readonly linkTarget: string; } = linkOf({
    crateRoot: root,
    from: owed.from,
    to: owed.to,
  },);
  const standing: Standing = await standingAt({ path: join(root, link.entryPath,), },);
  if (standing.kind === 'link') {
    return fault({
      owed,
      reason: `${link.entryPath} already stands as a link to ${standing.text}`,
    },);
  }
  if (standing.kind === 'other') {
    return fault({
      owed,
      reason: `${link.entryPath} already stands, and it is not a link`,
    },);
  }
  return {
    kind: 'write',
    line: owed.line,
    text: owed.text,
    entryPath: link.entryPath,
    linkTarget: link.linkTarget,
  };
}

/**
 Write the links one reading allows and delete their lines from the list, which is one change.

 A link is made the way the linter's help prints it: its `uses` folder is made if it is absent, and the link's own text
 is the target read from that folder. The list is rewritten once, without the lines of the links written, so a run that
 writes three links deletes three lines and leaves every other byte of the file as it stands.

 @param options - the crate's root, the list's text and path, and the answers

 @returns nothing, once every link stands and the list holds no line of one

 @example
 ```ts
 await writeTheLinks({ crateRoot, text, path, answers });
 ```
 */
async function writeTheLinks({ crateRoot: root, text, path, answers, }: {
  readonly crateRoot: string;
  readonly text: string;
  readonly path: string;
  readonly answers: readonly EntryAnswer[];
},): Promise<void> {
  const written: readonly EntryAnswer[] = answers.filter(function writing(answer): boolean {
    return answer.kind === 'write';
  },);
  await Promise.all(written.map(async function makeIt(answer): Promise<void> {
    if (answer.kind !== 'write') return;
    const entry: string = join(root, answer.entryPath,);
    await mkdir(dirname(entry,), { recursive: true, },);
    await symlink(answer.linkTarget, entry,);
  },),);
  const gone: ReadonlySet<number> = new Set(written.map(function itsLine(answer): number {
    return answer.line;
  },),);
  const kept: readonly string[] = text.split('\n',).filter(function stays(_line, index): boolean {
    return !gone.has(index + 1);
  },);
  await writeFile(path, kept.join('\n',),);
}

/**
 Write each link the record allows, delete the lines of the links written, and answer every entry of the list.

 @param options - the crate, the list's path, and whether the run writes or only reports

 @returns one answer per entry, the sentence a tree with no group folder needs, and the status the command exits with

 @throws FolderRuleListError when the list, or a line of a shape this tool acts on, cannot be read

 @example
 ```ts
 const report = await writeUsesLinks({ crateRoot: '/repo/package/git-policy/cli', dryRun: true });
 report.answered.filter(function written(answer) { return answer.kind === 'write'; });
 ```
 */
export async function writeUsesLinks({ crateRoot: root, allowListPath, dryRun, }: {
  readonly crateRoot: string;
  readonly allowListPath?: string | undefined;
  readonly dryRun: boolean;
},): Promise<WriteUsesLinksReport> {
  const path: string = allowListPath ?? join(
    root,
    'layout-allow-list',
    'folder-rule.txt',
  );
  const text: string = await readTheListFile({ path, },);
  const allowList: string = relative(
    root,
    path,
  );
  const reading: ListReading = readTheList({
    text,
    path: allowList,
  },);
  const groups: ReadonlySet<string> = reading.summaryLinks.length === 0
    ? new Set<string>()
    : await groupFoldersOf({ crateRoot: root, },);
  const loopOf: ReadonlyMap<string, number> = loopsOf({ uses: reading.uses, },);
  const answered: EntryAnswer[] = [];
  for (const owed of reading.missingLinks) {
    answered.push(await answerOf({
      crateRoot: root,
      owed,
      decidingUse: useOfThePair({
        uses: reading.uses,
        from: owed.from,
        to: owed.to,
      },),
      notAGroup: false,
      loopOf,
      summary: false,
    },),);
  }
  for (const owed of reading.summaryLinks) {
    if (groups.size === 0) continue;
    answered.push(await answerOf({
      crateRoot: root,
      owed,
      decidingUse: groups.has(owed.from,)
        ? useNamingTheFolder({ uses: reading.uses, folder: owed.from, },)
        : undefined,
      notAGroup: !groups.has(owed.from,),
      loopOf,
      summary: true,
    },),);
  }
  if (!dryRun) {
    await writeTheLinks({
      crateRoot: root,
      text,
      path,
      answers: answered,
    },);
  }
  return {
    allowList,
    dryRun,
    entriesRead: reading.entriesRead,
    answered,
    summaryNote: reading.summaryLinks.length > 0 && groups.size === 0 ? noGroupFolderNote() : undefined,
    exitCode: dryRun
      ? 0
      : (answered.some(function faulty(answer): boolean {
        return answer.kind === 'fault';
      },) ? 1 : 0),
  };
}

/**
 One printed line for one answer of the list.

 @param options - the answer and whether the run wrote or only reported

 @returns the line this answer prints, without its line break

 @example
 ```ts
 answerLine({ answer, dryRun: true }); // => 'line 327: would write src/native/start_probe/uses/zfs_compatibility_gate -> ../../zfs_compatibility_gate, and delete the line'
 ```
 */
export function answerLine({ answer, dryRun, }: {
  readonly answer: EntryAnswer;
  readonly dryRun: boolean;
},): string {
  const head: string = `line ${String(answer.line,)}: `;
  if (answer.kind === 'refused') {
    return `${head}REFUSED ${answer.text}, decided by line ${String(answer.decidedBy,)}: ${answer.reason}`;
  }
  if (answer.kind === 'fault') return `${head}FAULT ${answer.text}, ${answer.reason}`;
  const verb: string = dryRun ? 'would write' : 'wrote';
  const deletion: string = dryRun ? 'delete the line' : 'deleted the line';
  return `${head}${verb} ${answer.entryPath} ${arrow} ${answer.linkTarget}, and ${deletion}`;
}

/**
 Every line one run prints: the list it read, one line per entry in the list's order, and what the run counted.

 @param options - what the run answered

 @returns the lines, in the order they print

 @example
 ```ts
 const lines = reportLines({ report });
 ```
 */
export function reportLines({ report, }: {
  readonly report: WriteUsesLinksReport;
},): readonly string[] {
  const lines: string[] = [
    `${programName}: ${report.dryRun ? 'dry run of' : 'write run of'} ${report.allowList}`,
  ];
  if (report.summaryNote !== undefined) lines.push(`note: ${report.summaryNote}`,);
  for (const answer of report.answered) lines.push(answerLine({ answer, dryRun: report.dryRun, },),);
  const writes: number = report.answered.filter(function writing(answer): boolean {
    return answer.kind === 'write';
  },).length;
  const refusals: number = report.answered.filter(function refusedOne(answer): boolean {
    return answer.kind === 'refused';
  },).length;
  const faults: number = report.answered.filter(function faulty(answer): boolean {
    return answer.kind === 'fault';
  },).length;
  lines.push(
    `totals: entries read: ${String(report.entriesRead,)}, this tool's: ${String(report.answered.length,)}, `
    + `writes: ${String(writes,)}, refusals: ${String(refusals,)}, faults: ${String(faults,)}`,
  );
  return lines;
}

if (import.meta.main) {
  const options = parseArgs({
    options: {
      'crate-root': { type: 'string', default: defaultCrateRoot, },
      'allow-list': { type: 'string', },
      'write': { type: 'boolean', default: false, },
    },
    allowPositionals: false,
  },);
  try {
    const report: WriteUsesLinksReport = await writeUsesLinks({
      crateRoot: options.values['crate-root'],
      allowListPath: options.values['allow-list'],
      dryRun: !options.values.write,
    },);
    for (const line of reportLines({ report, },)) console.log(line,);
    process.exitCode = report.exitCode;
  }
  catch (error) {
    if (error instanceof FolderRuleListError) {
      console.error(`${programName}: ${error.message}`,);
      process.exitCode = 1;
    }
    else throw error;
  }
}
