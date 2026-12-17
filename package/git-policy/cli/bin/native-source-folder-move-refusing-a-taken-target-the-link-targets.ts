/**
 The links a move already aimed and the taken link names it refuses.
 */

import {
  lstat,
  readlink,
} from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { linkTargetAfterTheMove, } from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type MovedPath,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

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
