/**
 The collisions a move refuses before its first write: two files at one target name, a target already holding a file, a link
 name already taken, and an index whose child folder still stands.
 */

import {
  existsSync,
} from 'node:fs';
import {
  readlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import type {
  PlacementAnswer,
} from './native-source-folder-placement.ts';
import {
  sourceTreeFiles,
} from './source-tree-files.ts';
import {
  linkTargetAfterTheMove,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type MovedPath,
  SourceFolderMoveRefusal,
} from './native-source-folder-move-types.ts';

/**
 Refuses the two collisions a dry run must show as well as a real one does.

 The data may place one target name twice, and a target folder may already hold a file: both end a move before any file
 leaves its folder, because a commit that met either would hold a half-moved folder.

 @param options - the crate's root and the answer the placement gave

 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 refuseCollisions({ crateRoot: '/repo/package/git-policy/cli', answer });
 ```
 */
export function refuseCollisions({
  crateRoot,
  answer,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): void {
  /**
   The source files that would end at one target name, keyed by the target path.
   */
  const atOneTarget = new Map<string, string[]>();
  for (const placement of answer.placements) {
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
    throw new SourceFolderMoveRefusal(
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
    if (existsSync(join(
      crateRoot,
      'src',
      placement.target,
    ),)) {
      throw new SourceFolderMoveRefusal(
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

 @param options - the crate's root, the links the move would write, the moved folder and the facts a link's new target is
 read from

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
  for (const link of links) {
    const from: string = join(
      crateRoot,
      link.from,
    );
    const to: string = join(
      crateRoot,
      link.to,
    );
    /**
     A link re-aimed at the name it already holds is written in place, so it is no link to keep.
     */
    if (from === to) continue;
    if (!await isALink({ path: from, },)) continue;
    if (!await isALink({ path: to, },)) continue;
    /**
     The target the move would write at the standing link's own name, read as `applyPlan` reads it.
     */
    const newTarget: string | undefined = linkTargetAfterTheMove({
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
    if (newTarget === undefined) continue;
    if (resolve(
      dirname(to,),
      await readlink(to,),
    ) === resolve(
      dirname(to,),
      newTarget,
    )) kept.add(link.from,);
  }
  return kept;
}

/**
 Refuses a move whose link would be written at a name another entry already holds, before its first write.

 A link the move re-aims is written at a name the tree may already hold: an earlier move's link, or a hand-written one.
 Writing over it loses the standing link, a commit that met the loss would keep the wrong `uses/` folder, and a stop
 after some writes has already moved files. So every link's new name is checked against the tree before the move writes
 anything, and a name another path of the same move frees is no collision.

 @param options - the crate's root and every path the move renames

 @throws SourceFolderMoveRefusal naming the link and the path already standing at its new name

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
  for (const path of moved) {
    if (path.to === path.from) continue;
    /**
     Whether the path the move renames is a link at all, which a folder or a file is not.
     */
    const aLink: boolean = await isALink({ path: join(
      crateRoot,
      path.from,
    ), },);
    if (!aLink) continue;
    if (taken.has(path.to,)) {
      throw new SourceFolderMoveRefusal(
        `two links of this move would be written at '${path.to}': the move refuses before its first write rather than lose one of them`,
      );
    }
    taken.add(path.to,);
    if (freed.has(path.to,)) continue;
    if (!await entryExists({ path: join(
      crateRoot,
      path.to,
    ), },)) continue;
    throw new SourceFolderMoveRefusal(
      `'${path.to}' already holds a link or a file, and the move would write the link of '${path.from}' there: the move refuses before its first write rather than replace what stands`,
    );
  }
}

/**
 Whether one path is a symbolic link, never following it.

 @param options - the path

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
  catch {
    return false;
  }
}

/**
 Whether one path holds an entry of any kind, a link whose target is gone included.

 @param options - the path

 @returns whether something stands at the path

 @example
 ```ts
 await entryExists({ path: '/repo/package/git-policy/cli/src/lock/uses/testing' });
 ```
 */
async function entryExists({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  if (existsSync(path,)) return true;
  return isALink({ path, },);
}

/**
 The retired index of a folder this move would take, whose child folder still stands after it.

 A retirement removes the index and keeps its paragraph on the page of replaced top docs, which is right only when the
 child folder it declared has already left. The planning data says where a folder goes, and never that a walk reached it,
 so a child whose move refused or whose row placed nothing leaves the line its parent's index declares pointing at a
 folder that still stands; this move may also carry that folder's own files, in which case the folder stands until the
 move writes and its line is carried with it. The mover reads the tree, and refuses the folder rather than lose the
 module.

 @param options - the crate's root and the folder's placement answer

 @returns the sentence that refuses the folder, or nothing when every child folder a retired index declared either left or
 goes with this move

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
},): Promise<string | undefined> {
  /**
   Every file this move places, which is every file of a child folder it carries away whole.
   */
  const placed: ReadonlySet<string> = new Set(answer.placements
    .map(function sourceOf(placement): string {
      return placement.source;
    },),);
  for (const retired of answer.retiredIndexTopDocs) {
    for (const child of retired.children) {
      /**
       The folder the index's line names, as its path under `src/`.
       */
      const folder: string = `${retired.folder}/${child}`;
      const folderPath: string = join(
        crateRoot,
        'src',
        folder,
      );
      /**
       Every file of the folder, which a folder the kernel says is not there answers with nothing and a folder the process
       may not read refuses the move for: a reading that answered nothing would let a retirement erase the only line that
       declares a folder which may still stand.
       */
      let standing: readonly string[];
      try {
        standing = await sourceTreeFiles({ root: folderPath, },);
      }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') continue;
        throw new SourceFolderMoveRefusal(
          `the move cannot read 'src/${folder}', where the index '${retired.source}' declares the child folder '${child}': ${(error as Error).message}, and a folder it cannot read may still hold the module that line declares, so nothing of this move is written`,
        );
      }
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
      if (left.length === 0) continue;
      return `the index '${retired.source}' declares the child folder '${child}', whose file 'src/${left[0]}' stays
 beside this move: the move would retire the index of a folder whose child never left, so nothing of this move is written`;
    }
  }
  return undefined;
}
