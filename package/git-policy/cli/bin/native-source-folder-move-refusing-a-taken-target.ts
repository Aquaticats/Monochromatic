/**
 The collisions a move refuses before its first write: two files at one target name, a target already holding a file, a link
 name already taken, and an index whose child folder still stands.
 */

import {
  lstat,
  readlink,
} from 'node:fs/promises';
import { pathKindOf, } from './native-gate-paths.ts';
import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import type {
  PlacementAnswer,
  RetiredIndexTopDoc,
} from './native-source-folder-placement.ts';
import {
  sourceTreeFiles,
} from './source-tree-files.ts';
import {
  linkTargetAfterTheMove,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type MovedPath,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

/**
 Refuses the two collisions a dry run must show as well as a real one does.

 The data may place one target name twice, and a target folder may already hold a file: both end a move before any file
 leaves its folder, because a commit that met either would hold a half-moved folder.

 @param crateRoot - the crate's root

 @param answer - the answer the placement gave

 @throws SourceFolderMoveRefusalError when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 refuseCollisions({ crateRoot: '/repo/package/git-policy/cli', answer });
 ```
 */
export async function refuseCollisions({
  crateRoot,
  answer,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): Promise<void> {
  /**
   The source files that would end at one target name, keyed by the target path.
   */
  const atOneTarget = new Map<string, string[]>();
  for (const placement of answer.placements) {
    /**
     The source files that would end at this target name, which this placement joins.
     */
    const sources: string[] = atOneTarget.get(placement.target,) ?? [];
    sources.push(placement.source,);
    atOneTarget.set(
      placement.target,
      sources,
    );
  }
  for (const [target, sources] of atOneTarget) {
    if (sources.length <= 1) continue;
    /**
     Two indexes ending at one target index are no collision either: the folder holds one index, which carries both
     folders' `mod` lines and lists both folders' files.
     */
    if (sources.every(function isAnIndex(source): boolean {
      return source.endsWith('/mod.rs',);
    },)) continue;
    throw new SourceFolderMoveRefusalError(
      `'${sources.join('\' and \'',)}' would both end at '${target}': the data places two source files at one target name`,
    );
  }
  for (const placement of answer.placements) {
    /**
     A file the data places at the name it already holds is no collision: the file standing there is itself.
     */
    if (placement.source === placement.target) continue;
    /**
     One index landing on an index that stands is no collision either: the move merges the carried `mod` lines, `use`
     items and list entries into the standing index, and the folder holds one index file rather than two.
     */
    if (placement.source
      .endsWith('/mod.rs',)
      && placement.target
        .endsWith('/mod.rs',)) continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each placement's target path is looked at before the next one is
    if ((await pathKindOf({ path: join(
      crateRoot,
      'src',
      placement.target,
    ), },)) !== 'missing') {
      throw new SourceFolderMoveRefusalError(
        `'${placement.target}' already holds a file: the target of '${placement.source}' is not empty`,
      );
    }
  }
}

/**
 Every link a move would write whose name already holds a link pointing where the move would point it.

 Two source folders' files can land in one target folder, and the earlier move writes the folder's `uses/` link for the
 pair; the later move then finds the name taken by a link that already says what it would say. Keeping it writes nothing
 and loses nothing, and the later folder still moves.

 @param crateRoot - the crate's root

 @param links - the links the move would write

 @param sourceFolder - the folder the move was handed

 @param sourceRoot - the source root the crate's sources stand below

 @param levelTake - whether the move takes the source root's level

 @param folderPaths - the path each target folder has after the move

 @returns the old path of each link the move keeps as it stands

 @example
 ```ts
 const kept = await linksAlreadyAimed({ crateRoot, links, sourceFolder: 'conflict', sourceRoot: '', levelTake: false, folderPaths });
 ```
 */
export async function linksAlreadyAimed({
  crateRoot,
  links,
  sourceFolder,
  sourceRoot,
  levelTake,
  folderPaths,
}: {
  readonly crateRoot: string;
  readonly links: readonly MovedPath[];
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly folderPaths: ReadonlyMap<string, string>;
},): Promise<ReadonlySet<string>> {
  /**
   The old path of each link the move finds already aimed where it would write it.
   */
  const kept = new Set<string>();
  /**
   Whether each link's pair already stands as the move would write it.
   */
  const aimed: readonly boolean[] = await Promise.all(links.map(function standsAimed(link) {
    return isAlreadyAimed({
      crateRoot,
      link,
      sourceFolder,
      sourceRoot,
      levelTake,
      folderPaths,
    },);
  },),);
  for (const [at, link,] of links.entries()) if (aimed[at] === true) kept.add(link.from,);
  return kept;
}

/**
 Whether one link the move would write already stands, aimed where the move would point it.

 @param crateRoot - the crate's root

 @param link - the link's old path and the path it is written at

 @param sourceFolder - the folder the move was handed

 @param sourceRoot - the source root the crate's sources stand below

 @param levelTake - whether the move takes the source root's level

 @param folderPaths - the path each target folder has after the move

 @returns whether the pair already stands as the move would write it

 @example
 ```ts
 await isAlreadyAimed({ crateRoot, link, sourceFolder: 'conflict', sourceRoot: '', levelTake: false, folderPaths });
 ```
 */
async function isAlreadyAimed({
  crateRoot,
  link,
  sourceFolder,
  sourceRoot,
  levelTake,
  folderPaths,
}: {
  readonly crateRoot: string;
  readonly link: MovedPath;
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly folderPaths: ReadonlyMap<string, string>;
},): Promise<boolean> {
  /**
   The link's own path and the path the move writes it at.
   */
  const from: string = join(
    crateRoot,
    link.from,
  );
  /**
   The path the move writes the link at.
   */
  const to: string = join(
    crateRoot,
    link.to,
  );
  /**
   A link re-aimed at the name it already holds is written in place, so it is no link to keep.
   */
  if (from === to) return false;
  if (!await isALink({ path: from, },)) return false;
  if (!await isALink({ path: to, },)) return false;
  /**
   The target the move would write at the standing link's own name, read as `applyPlan` reads it.
   */
  const newTarget = linkTargetAfterTheMove({
    oldTarget: resolve(
      dirname(from,),
      await readlink(from,),
    ),
    newLink: to,
    crateRoot,
    sourceFolder,
    sourceRoot,
    levelTake,
    folderPaths,
  },);
  if (newTarget === undefined) return false;
  return resolve(
    dirname(to,),
    await readlink(to,),
  ) === resolve(
    dirname(to,),
    newTarget,
  );
}

/**
 Refuses a move whose link would be written at a name another entry already holds, before its first write.

 A link the move re-aims is written at a name the tree may already hold: an earlier move's link, or a hand-written one.
 Writing over it loses the standing link, a commit that met the loss would keep the wrong `uses/` folder, and a stop
 after some writes has already moved files. So every link's new name is checked against the tree before the move writes
 anything, and a name another path of the same move frees is no collision.

 @param crateRoot - the crate's root

 @param moved - every path the move renames

 @throws SourceFolderMoveRefusalError naming the link and the path already standing at its new name

 @example
 ```ts
 await refuseTakenLinkNames({ crateRoot, moved });
 ```
 */
export async function refuseTakenLinkNames({
  crateRoot,
  moved,
}: {
  readonly crateRoot: string;
  readonly moved: readonly MovedPath[];
},): Promise<void> {
  /**
   Every path this move frees, which a later write of the same move may take.
   */
  const freed: ReadonlySet<string> = new Set(moved.map(function oldPath(path): string {
    return path.from;
  },),);
  /**
   The names this move's own links write, which no two links may share either.
   */
  const taken = new Set<string>();
  /**
   Whether each path the move renames stands as a link, which a folder or a file does not.
   */
  const aLink: readonly boolean[] = await Promise.all(moved.map(function standsAsALink(path) {
    return isALink({ path: join(
      crateRoot,
      path.from,
    ), },);
  },),);
  /**
   Whether each path the move writes already holds an entry of any kind.
   */
  const holdsAnEntry: readonly boolean[] = await Promise.all(moved.map(function holdsSomething(path) {
    return entryExists({ path: join(
      crateRoot,
      path.to,
    ), },);
  },),);
  for (const [at, path,] of moved.entries()) {
    if (path.to === path.from) continue;
    if (aLink[at] !== true) continue;
    if (taken.has(path.to,)) {
      throw new SourceFolderMoveRefusalError(
        `two links of this move would be written at '${path.to}': the move refuses before its first write rather than lose one of them`,
      );
    }
    taken.add(path.to,);
    if (freed.has(path.to,)) continue;
    if (holdsAnEntry[at] !== true) continue;
    throw new SourceFolderMoveRefusalError(
      `'${path.to}' already holds a link or a file, and the move would write the link of '${path.from}' there: the move refuses before its first write rather than replace what stands`,
    );
  }
}

/**
 Whether one path is a symbolic link, never following it.

 @param path - the path

 @returns whether the path is a link, which a file, a folder or nothing at all is not

 @example
 ```ts
 await isALink({ path: '/repo/package/git-policy/cli/src/lock/uses/testing' });
 ```
 */
export async function isALink({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    await readlink(path,);
    return true;
  }
  catch (error) {
    /**
     What the kernel answered, which a path that is no link answers with its own reason rather than a target.
     */
    return caughtValueText(error,)
      .length
      < 0;
  }
}

/**
 Whether one path holds an entry of any kind, a link whose target is gone included.

 @param path - the path

 @returns whether something stands at the path

 @example
 ```ts
 await entryExists({ path: '/repo/package/git-policy/cli/src/lock/uses/testing' });
 ```
 */
async function entryExists({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     What the path itself is, without following a link: a link whose target is gone still stands there.
     */
    await lstat(path,);
    return true;
  }
  catch (error) {
    /**
     What the kernel answered, which a path that holds nothing answers with its own reason.
     */
    const reason: string = caughtValueText(error,);
    return reason.length
      < 0;
  }
}

/**
 The retired index of a folder this move would take, whose child folder still stands after it.

 A retirement removes the index and keeps its paragraph on the page of replaced top docs, which is right only when the
 child folder it declared has already left. The planning data says where a folder goes, and never that a walk reached it,
 so a child whose move refused or whose row placed nothing leaves the line its parent's index declares pointing at a
 folder that still stands; this move may also carry that folder's own files, in which case the folder stands until the
 move writes and its line is carried with it. The mover reads the tree, and refuses the folder rather than lose the
 module.

 @param crateRoot - the crate's root

 @param answer - the placement answer, which names every index a split retired

 @returns the sentence that refuses the folder, and the empty text when every child folder a retired index declared either
 left or goes with this move

 @example
 ```ts
 const sentence = await aRetiredIndexWhoseChildStillStands({ crateRoot, answer });
 ```
 */
export async function aRetiredIndexWhoseChildStillStands({
  crateRoot,
  answer,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): Promise<string> {
  /**
   Every file this move places, which is every file of a child folder it carries away whole.
   */
  const placed: ReadonlySet<string> = new Set(answer.placements
    .map(function sourceOf(placement): string {
      return placement.source;
    },),);
  /**
   Every child folder a retired index declares, with the index that declares it.
   */
  /**
   Every index a split retired, which its declared child folders are read from.
   */
  const indexes: readonly RetiredIndexTopDoc[] = answer.retiredIndexTopDocs;
  /**
   Each declared child folder, with the index that declares it.
   */
  const declared: readonly {
    readonly retired: RetiredIndexTopDoc;
    readonly child: string
  }[] = indexes.flatMap(function childrenOf(retired): readonly {
    readonly retired: RetiredIndexTopDoc;
    readonly child: string
  }[] {
    /**
     Every child folder the index declares, which each becomes a pair with it.
     */
    const children: readonly string[] = retired.children;
    return children.map(function pair(child): {
      readonly retired: RetiredIndexTopDoc;
      readonly child: string
    } {
      return {
        retired,
        child,
      };
    },);
  },);
  /**
   The sentence each declared child that still stands is refused with, and an empty text for one that left.
   */
  const sentences: readonly string[] = await Promise.all(declared.map(function refuses(one) {
    return aChildThatStillStands({
      crateRoot,
      one,
      placed,
    },);
  },),);
  return sentences.find(function refuses(sentence): boolean {
    return sentence !== '';
  },)
    ?? '';
}

/**
 The sentence one retired index's declared child folder is refused with, when its own files still stand.

 @param crateRoot - the crate's root

 @param one - the retired index and the child folder it declares

 @param placed - every file this move places, which the child's own files are compared against

 @returns the refusal's sentence, and an empty text when the child folder left with this move

 @throws SourceFolderMoveRefusalError when a folder the child names cannot be read

 @example
 ```ts
 await aChildThatStillStands({ crateRoot, one: { retired, child: 'a_folder' }, placed });
 ```
 */
async function aChildThatStillStands({
  crateRoot,
  one,
  placed,
}: {
  readonly crateRoot: string;
  readonly one: {
    readonly retired: RetiredIndexTopDoc;
    readonly child: string
  };
  readonly placed: ReadonlySet<string>;
},): Promise<string> {
  /**
   The folder the index's line names, as its path under `src/`.
   */
  /**
   The retired index's own folder, which the child folder stands inside.
   */
  /**
   The retired index that declares this child folder.
   */
  const retired: RetiredIndexTopDoc = one.retired;
  /**
   The retired index's own folder, which the child folder stands inside.
   */
  const retiredFolder: string = retired.folder;
  /**
   The child folder's own name, which the folder stands under.
   */
  const child: string = one.child;
  /**
   The folder the index's line names, as its path under `src/`.
   */
  const folder: string = `${retiredFolder}/${child}`;
  /**
   The folder's own path under the crate's root.
   */
  const folderPath: string = join(
    crateRoot,
    'src',
    folder,
  );
  /**
   Every file of the folder, which a folder the kernel says is not there answers with nothing and a folder the process may
   not read refuses the move for: a reading that answered nothing would let a retirement erase the only line that declares
   a folder which may still stand.
   */
  const standing: readonly string[] = await filesOfTheFolder({
    folderPath,
    folder,
    retired: one.retired,
  },);
  /**
   Each module of the folder that stands and that this move does not place: one is enough for the folder to stand after
   the move, and for its parent's index to be the only line that declares it. A `uses/` link or any file that declares no
   module leaves the folder standing with no module of its own, which the move's removal of the parent's line answers, so
   only a `.rs` file counts.
   */
  const left: readonly string[] = standing.map(function pathUnderSrc(path): string {
    return `${folder}/${relative(
      folderPath,
      path,
    )}`;
  },)
    .filter(function stays(path): boolean {
      return path.endsWith('.rs',) && (!placed.has(path,));
    },);
  /**
   The first module the folder still holds, which one is enough to refuse the retirement for.
   */
  const [first,] = left;
  if (first === undefined) return '';
  /**
   The index's own path, which the refusal names.
   */
  const source: string = retired.source;
  /**
   The line the refusal writes, which names the index, the child folder and the file that stays.
   */
  const refusal: string = `the index '${source}' declares the child folder '${child}', whose file 'src/${first}' stays
 beside this move: the move would retire the index of a folder whose child never left, so nothing of this move is written`;
  return refusal;
}

/**
 Every file one folder holds, and nothing when the kernel says the folder is not there.

 @param folderPath - the folder's own path under the crate's root

 @param folder - the folder's path under `src/`, which the refusal names

 @param retired - the retired index whose line declares the folder

 @returns each file of the folder, and nothing when the folder stands nowhere

 @throws SourceFolderMoveRefusalError when the folder is there and cannot be read

 @example
 ```ts
 await filesOfTheFolder({ folderPath, folder: 'a_folder/child', retired });
 ```
 */
async function filesOfTheFolder({
  folderPath,
  folder,
  retired,
}: {
  readonly folderPath: string;
  readonly folder: string;
  readonly retired: RetiredIndexTopDoc;
},): Promise<readonly string[]> {
  try {
    return await sourceTreeFiles({ root: folderPath, },);
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error)
      && (error.code === 'ENOENT')) return [];
    /**
     Every child folder the retired index declares, which the refusal names.
     */
    /**
     Every child folder the retired index declares, which the refusal names.
     */
    /**
     Every child folder the index declares.
     */
    const declared: readonly string[] = retired.children;
    /**
     Those child folders as one text, which the refusal names.
     */
    const children: string = declared.join(', ',);
    /**
     The index's own path, which the refusal names.
     */
    const source: string = retired.source;
    /**
     What the kernel answered, which the refusal names.
     */
    const answer: string = caughtValueText(error,);
    throw new SourceFolderMoveRefusalError(
      `the move cannot read 'src/${folder}', where the index '${source}' declares the child folder '${children}': ${answer}, and a folder it cannot read may still hold the module that line declares, so nothing of this move is written`,
    );
  }
}
