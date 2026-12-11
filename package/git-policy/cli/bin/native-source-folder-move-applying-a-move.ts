/**
 The plan written to disk: every folder made, every text written, every Rust file formatted with `rustfmt`, and every path
 put back when a step stops.

 The siblings stand in dependency order: `native-source-folder-move-applying-a-move-the-folders-a-write-needs.ts` reads the
 disk alone, and this file writes the plan with it. A path that holds no text answers the sentinel `NO_FILE_TEXT`, so the
 absence is a case a caller narrows rather than a nullish value (`AGENTS.md`, the style card's `no-nullish-union`).
 */

import {
  mkdir,
  readFile,
  readlink,
  rename,
  rmdir,
  symlink,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import { isMissingPathError, } from './native-gate-paths.ts';
import {
  answersWithOneOf,
  foldersToMake,
  isThere,
} from './native-source-folder-move-applying-a-move-the-folders-a-write-needs.ts';
import {
  spellingsThatDisagree,
} from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
import {
  emptiedFolders,
} from './native-source-folder-move-committing-a-move.ts';
import {
  linkTargetAfterTheMove,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  NO_FILE_TEXT,
  SourceFolderMoveRefusal,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';
import type {
  UndoLog,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 Writes every text the plan holds, renames every path it moved, and records what a stop must put back.

 @param options - the move's own words

 @param plan - everything the move writes, worked out before anything on disk changes

 @param undo - the record of what a stop must put back

 @param options - the move's own words

 @param plan - everything the move writes, worked out before anything on disk changes

 @param undo - the record of what a stop must put back

 @param options - the move's own words

 @param plan - everything the move writes, worked out before anything on disk changes

 @param undo - the record of what a stop must put back

 @example
 ```ts
 await applyPlan({ options, plan, undo });
 ```
 */
export async function applyPlan({
  options,
  plan,
  undo,
}: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
  readonly undo: UndoLog;
},): Promise<void> {
  /**
   The move's own words, which name the crate's root.
   */
  const { crateRoot, } = options;
  /**
   The target of each link the move carries, read before any link moves, because one folder's link is renamed once and
   then created again for each target the folder's files use.
   */
  const linkTargets = new Map<string, string>();
  for (const moved of plan.moved) {
    if (linkTargets.has(moved.from,)) continue;
    try {
      linkTargets.set(
        moved.from,
        // oxlint-disable-next-line eslint/no-await-in-loop -- each link's target is read before any link moves
        await readlink(join(
          crateRoot,
          moved.from,
        ),),
      );
    }
    catch (caught) {
      if (!answersWithOneOf({
        caught,
        codes: [
          'EINVAL',
          'ENOENT',
        ],
      },)) throw caught;
    }
  }
  /**
   The paths the move renamed once, which later links to the same old path are created beside.
   */
  const renamed = new Set<string>();
  for (const moved of plan.moved) {
    /**
     The path the moved file or link stood at.
     */
    const from: string = join(
      crateRoot,
      moved.from,
    );
    /**
     The path the moved file or link stands at now.
     */
    const to: string = join(
      crateRoot,
      moved.to,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each folder a path needs is made before its own write
    for (const folder of await foldersToMake({
      crateRoot,
      path: moved.to,
    },)) undo.folderMade({ path: folder, },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- a folder is made before the write that needs it
    await mkdir(
      dirname(to,),
      { recursive: true, },
    );
    /**
     The path the link pointed at before the move, and nothing when the moved path is no link.
     */
    const target = linkTargets.get(moved.from,);
    /**
     The link's new target, resolved from the path the link pointed at and written again from the place the link now
     stands: a link whose target is the folder this move splits takes the folder its own new name spells, and every other
     target keeps its folder with the source root's level taken off it.
     */
    const newTarget = target === undefined
      ? undefined
      : linkTargetAfterTheMove({
        oldTarget: resolve(
          dirname(from,),
          target,
        ),
        newLink: to,
        crateRoot,
        sourceFolder: options.sourceFolder,
        sourceRoot: plan.sourceRoot,
        levelTake: plan.levelTake,
        folderPaths: plan.folderPaths,
      },);
    if ((newTarget !== undefined) && renamed.has(moved.from,)) {
      undo.link({
        from: moved.from,
        to: moved.to,
        target: target ?? '',
      },);
      // oxlint-disable-next-line eslint/no-await-in-loop -- one link is written before the next target it serves
      await symlink(
        newTarget,
        to,
        'dir',
      );
      continue;
    }
    if (newTarget !== undefined) {
      undo.link({
        from: moved.from,
        to: moved.to,
        target: target ?? '',
      },);
      /**
       Whether the link is re-aimed at the name it already holds, which a target folder named as the source folder is: a
       link cannot be written over itself, so the standing one goes first and a stop puts it back through the undo record.
       */
      const inPlace: boolean = from === to;
      // oxlint-disable-next-line eslint/no-await-in-loop -- a link standing at its own name goes before it is written
      if (inPlace) await unlink(from,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- the new link is written before the old one goes
      await symlink(
        newTarget,
        to,
        'dir',
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- the old link goes once the new one stands
      if (!inPlace) await unlink(from,);
      renamed.add(moved.from,);
      continue;
    }
    undo.rename({
      from: moved.from,
      to: moved.to,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one rename at a time, so each is recorded before it is made
    await rename(
      from,
      to,
    );
    renamed.add(moved.from,);
  }
  for (const [path, text] of plan.texts) {
    /**
     The file's own text as it stands now, read again: the plan was worked out over the whole tree, and a file that
     changed under it is not the file the rewrite was proved against.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file's own text is read before that file is written
    const before = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (before !== NO_FILE_TEXT) {
      /**
       The folder spellings this file writes two ways on disk, which no half rewrite may be written over.
       */
      const disagreements: readonly string[] = spellingsThatDisagree({
        path,
        before,
        after: text,
        carried: plan.carried,
        rewrites: plan.rewrites,
        sourceRoot: plan.sourceRoot,
        childFolders: plan.childFolders,
      },);
      if (disagreements.length > 0) throw new SourceFolderMoveRefusal(disagreements.join(' ',),);
    }
    undo.write({
      path,
      before,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file is written before the next is read
    await writeFile(
      join(
        crateRoot,
        path,
      ),
      text,
    );
  }
  for (const list of [
    plan.allowList,
    plan.itemList,
  ]) {
    if (list === undefined) continue;
    /**
     The list's own text as it stands now, or the sentinel when no list stood there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each list's own text is read before that list is written
    const before = await textOrNothing({ path: join(
      crateRoot,
      list.path,
    ), },);
    undo.write({
      path: list.path,
      before,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one list is written before the next is read
    await writeFile(
      join(
        crateRoot,
        list.path,
      ),
      list.text,
    );
  }
  /**
   The files the move removes, which is the old index each split replaced: a stop writes each one back.
   */
  for (const path of plan.removed) {
    /**
     The removed file's own text as it stands now, or the sentinel when it is gone already.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each removed file's text is read before it goes
    const before = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    undo.write({
      path,
      before,
    },);
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one file goes before the next is read
      await unlink(join(
        crateRoot,
        path,
      ),);
    }
    catch (caught) {
      if (!answersWithOneOf({
        caught,
        codes: ['ENOENT',],
      },)) throw caught;
    }
  }
  /**
   The folders the move emptied, which are removed when they hold nothing.
   */
  for (const folder of emptiedFolders({
    sourceFolder: options.sourceFolder,
    moved: plan.moved,
  },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each folder is looked at before it is removed
    if (!await isThere({ path: join(
      crateRoot,
      folder,
    ), },)) continue;
    undo.folderRemoved({ path: folder, },);
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one folder goes before the next is looked at
      await rmdir(join(
        crateRoot,
        folder,
      ),);
    }
    catch (caught) {
      if (!answersWithOneOf({
        caught,
        codes: [
          'ENOTEMPTY',
          'EEXIST',
          'ENOENT',
        ],
      },)) throw caught;
    }
  }
  /**
   The links the move writes where no link stood, each pointing at the folder it names from the place it stands.
   */
  for (const made of plan.linksMade) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each folder a link needs is made before its own write
    for (const folder of await foldersToMake({
      crateRoot,
      path: made.path,
    },)) undo.folderMade({ path: folder, },);
    /**
     The link's own path under the crate's root.
     */
    const at: string = join(
      crateRoot,
      made.path,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- a folder is made before the link that needs it
    await mkdir(
      dirname(at,),
      { recursive: true, },
    );
    undo.linkMade({ path: made.path, },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one link is written before the next is made
    await symlink(
      relative(
        dirname(at,),
        join(
          crateRoot,
          'src',
          made.to,
        ),
      ),
      at,
      'dir',
    );
  }
  /**
   The links the move removes, because no file of the folder that keeps standing uses the folder any more.
   */
  for (const path of plan.removedLinks) {
    /**
     The link's own path under the crate's root.
     */
    const at: string = join(
      crateRoot,
      path,
    );
    undo.linkRemoved({
      path,
      // oxlint-disable-next-line eslint/no-await-in-loop -- each link's target is read before the link goes
      target: await readlink(at,),
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one link goes before the next is read
    await unlink(at,);
  }
}

/**
 A file's text, or the sentinel `NO_FILE_TEXT` when the file does not stand there.

 @param path - the file's absolute path

 @returns the file's text, or the sentinel when it does not exist

 @example
 ```ts
 await textOrNothing({ path: '/repo/package/git-policy/cli/src/lib.rs' });
 ```
 */
export async function textOrNothing({ path, }: {
  readonly path: string;
},): Promise<string | typeof NO_FILE_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (caught) {
    if (isMissingPathError({ error: caught, },)) return NO_FILE_TEXT;
    throw caught;
  }
}
