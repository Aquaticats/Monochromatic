/**
 The plan written to disk: every folder made, every text written, every Rust file formatted with `rustfmt`, and every path
 put back when a step stops.
 */

import {
  existsSync,
} from 'node:fs';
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
  SourceFolderMoveRefusal,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';
import {
  UndoLog,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 Writes every text the plan holds, renames every path it moved, and records what a stop must put back.

 @param options - the move's options, the plan and the record of what to undo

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
        await readlink(join(
          crateRoot,
          moved.from,
        ),),
      );
    }
    catch (error) {
      if (((error as { readonly code?: unknown; }).code !== 'EINVAL')
        && ((error as { readonly code?: unknown; }).code !== 'ENOENT')) throw error;
    }
  }
  /**
   The paths the move renamed once, which later links to the same old path are created beside.
   */
  const renamed = new Set<string>();
  for (const moved of plan.moved) {
    const from: string = join(
      crateRoot,
      moved.from,
    );
    const to: string = join(
      crateRoot,
      moved.to,
    );
    for (const folder of await foldersToMake({
      crateRoot,
      path: moved.to,
    },)) undo.folderMade({ path: folder, },);
    await mkdir(
      dirname(to,),
      { recursive: true, },
    );
    const target: string | undefined = linkTargets.get(moved.from,);
    /**
     The link's new target, resolved from the path the link pointed at and written again from the place the link now
     stands: a link whose target is the folder this move splits takes the folder its own new name spells, and every other
     target keeps its folder with the source root's level taken off it.
     */
    const newTarget: string | undefined = target === undefined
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
      if (inPlace) await unlink(from,);
      await symlink(
        newTarget,
        to,
        'dir',
      );
      if (!inPlace) await unlink(from,);
      renamed.add(moved.from,);
      continue;
    }
    undo.rename({
      from: moved.from,
      to: moved.to,
    },);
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
    const before: string | null = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (before !== null) {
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
    undo.write({
      path: list.path,
      before: await textOrNothing({ path: join(
        crateRoot,
        list.path,
      ), },),
    },);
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
    undo.write({
      path,
      before: await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },),
    },);
    try {
      await unlink(join(
        crateRoot,
        path,
      ),);
    }
    catch (error) {
      if ((error as { readonly code?: unknown; }).code !== 'ENOENT') throw error;
    }
  }
  /**
   The folders the move emptied, which are removed when they hold nothing.
   */
  for (const folder of emptiedFolders({
    sourceFolder: options.sourceFolder,
    moved: plan.moved,
  },)) {
    if (!existsSync(join(
      crateRoot,
      folder,
    ),)) continue;
    undo.folderRemoved({ path: folder, },);
    await rmdir(join(
      crateRoot,
      folder,
    ),)
      .catch(function stillHolds(): void {
        return undefined;
      },);
  }
  /**
   The links the move writes where no link stood, each pointing at the folder it names from the place it stands.
   */
  for (const made of plan.linksMade) {
    for (const folder of await foldersToMake({
      crateRoot,
      path: made.path,
    },)) undo.folderMade({ path: folder, },);
    const at: string = join(
      crateRoot,
      made.path,
    );
    await mkdir(
      dirname(at,),
      { recursive: true, },
    );
    undo.linkMade({ path: made.path, },);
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
    const at: string = join(
      crateRoot,
      path,
    );
    undo.linkRemoved({
      path,
      target: await readlink(at,),
    },);
    await unlink(at,);
  }
}

/**
 A file's text, or nothing when the file does not stand there.

 @param options - the file's absolute path

 @returns the file's text, or nothing when it does not exist

 @example
 ```ts
 await textOrNothing({ path: '/repo/package/git-policy/cli/src/lib.rs' });
 ```
 */
export async function textOrNothing({ path, }: {
  readonly path: string;
},): Promise<string | null> {
  if (!existsSync(path,)) return null;
  return readFile(
    path,
    'utf8',
  );
}

/**
 The folders one written path needs, from the shallowest that does not exist down to its own folder, each under the
 crate's root.

 @param options - the crate's root and the path the move writes under it

 @returns each folder the write creates, shallowest first

 @example
 ```ts
 await foldersToMake({ crateRoot, path: 'src/native/the_lock/uses/testing' });
 ```
 */
async function foldersToMake({
  crateRoot,
  path
}: {
  readonly crateRoot: string;
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The folders the write creates, shallowest first.
   */
  const made: string[] = [];
  /**
   The path's own folder, and each folder above it down to the crate's root.
   */
  const above: string[] = [];
  for (let folder = dirname(path,); (folder !== '.') && (folder !== '/'); folder = dirname(folder,)) above.push(folder,);
  for (const folder of above.reverse())
    if (!existsSync(join(
      crateRoot,
      folder,
    ),)) made.push(folder,);
  return made;
}
