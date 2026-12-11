/**
 The record of every write a move makes, which a stop after the first write puts back to the commit it started from.
 */

import {
  mkdir,
  rename as renamePath,
  rmdir,
  symlink,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { isMissingPathError, } from './native-gate-paths.ts';
import {
  unstagePaths,
} from './native-source-folder-move-committing-a-move.ts';
import type {
  MoveOptions,
  WritePlan,
  UndoStep,
  UndoAnswer,
} from './native-source-folder-move-types.ts';

/**
 Removes one path, and answers a path that is already gone as nothing left to do.

 @param path - the path to remove

 @example
 ```ts
 await removedOrGone({ path: '/repo/src/lib.rs' });
 ```
 */
async function removedOrGone({ path, }: {
  readonly path: string;
},): Promise<void> {
  try {
    await unlink(path,);
  }
  catch (caught) {
    if (!isMissingPathError({ error: caught, },)) throw caught;
  }
}

/**
 Removes one folder, and keeps it when it still holds something.

 @param path - the folder to remove

 @example
 ```ts
 await emptiedOrKept({ path: '/repo/src/native/old_folder' });
 ```
 */
async function emptiedOrKept({ path, }: {
  readonly path: string;
},): Promise<void> {
  try {
    await rmdir(path,);
  }
  catch (caught) {
    // A folder a stop keeps is one that still holds a file, which is the answer of a folder the move emptied only when no
    // file of it was left: the answer is read for the sentence a person reads and the stop goes on either way.
    caughtValueText(caught,);
  }
}

/**
 Every write one move makes, recorded in the order it makes them, so a stop puts back exactly those paths.

 The record is the move's own, never Git's: a path the move wrote is put back to the bytes it read before the write, and
 every path the move writes was proved to hold no uncommitted change before the first write, so those bytes are the
 starting commit's. Git is asked only for the index, which a refused stage can leave holding paths.
 */
export type UndoLog = {
  /**
   Records a rename the move made.
   */
  readonly rename: (step: {
    readonly from: string;
    readonly to: string
  }) => void;
  /**
   Records a text the move wrote, with what the path held before, or that the move created the path.
   */
  readonly write: (step: {
    readonly path: string;
    readonly before?: string
  }) => void;
  /**
   Records a link the move made under a new name.
   */
  readonly link: (step: {
    readonly from: string;
    readonly to: string;
    readonly target: string
  }) => void;
  /**
   Records a folder the move made.
   */
  readonly folderMade: (step: { readonly path: string }) => void;
  /**
   Records a folder the move emptied and removed.
   */
  readonly folderRemoved: (step: { readonly path: string }) => void;
  /**
   Records a `uses/` link the move wrote where no link stood.
   */
  readonly linkMade: (step: { readonly path: string }) => void;
  /**
   Records a `uses/` link the move removed, with the target it held.
   */
  readonly linkRemoved: (step: {
    readonly path: string;
    readonly target: string
  }) => void;
  /**
   Puts back every path the move wrote, in the reverse of the order it wrote them, and unstages what Git holds.
   */
  readonly undoAll: (step: {
    readonly crateRoot: string;
    readonly options: MoveOptions;
    readonly startCommit: string;
    readonly written: readonly string[]
  }) => Promise<UndoAnswer>;
};

/**
 Makes the record of every write one move makes, which a stop after the first write puts back to the commit it started
 from.

 @returns the record, its steps held by the closure and no field of it writable

 @example
 ```ts
 const undo = undoLog();
 undo.folderMade({ path: 'src/native/target_folder' });
 ```
 */
export function undoLog(): UndoLog {
  /**
   The steps the move made, in the order it made them.
   */
  const steps: UndoStep[] = [];

  /**
   Records a rename the move made.

   @param from - the path the file stood at

   @param to - the path the file stands at now
   */
  function rename({
    from,
    to,
  }: {
    readonly from: string;
    readonly to: string
  },): void {
    steps
      .push({
        kind: 'rename',
        from,
        to,
      },);
  }

  /**
   Records a text the move wrote, with what the path held before, or that the move created the path.

   @param path - the path the move wrote

   @param before - the text the path held before the write, which is absent when the move created it
   */
  function write({
    path,
    before,
  }: {
    readonly path: string;
    readonly before?: string
  },): void {
    steps
      .push(before === undefined
        ? {
          kind: 'write-created',
          path,
        }
        : {
          kind: 'write',
          path,
          before,
        },);
  }

  /**
   Records a link the move made under a new name.

   @param from - the path the link stood at

   @param to - the path the link stands at now

   @param target - the folder the link pointed at before the move
   */
  function link({
    from,
    to,
    target,
  }: {
    readonly from: string;
    readonly to: string;
    readonly target: string
  },): void {
    steps
      .push({
        kind: 'link',
        from,
        to,
        target,
      },);
  }

  /**
   Records a folder the move made.

   @param path - the folder's path under the crate's root
   */
  function folderMade({ path, }: { readonly path: string; },): void {
    steps
      .push({
        kind: 'folder-made',
        path,
      },);
  }

  /**
   Records a folder the move emptied and removed.

   @param path - the folder's path under the crate's root
   */
  function folderRemoved({ path, }: { readonly path: string; },): void {
    steps
      .push({
        kind: 'folder-removed',
        path,
      },);
  }

  /**
   Records a `uses/` link the move wrote where no link stood.

   @param path - the link's path under the crate's root
   */
  function linkMade({ path, }: { readonly path: string; },): void {
    steps
      .push({
        kind: 'link-made',
        path,
      },);
  }

  /**
   Records a `uses/` link the move removed, with the target it held.

   @param path - the link's path under the crate's root

   @param target - the target the link spelled
   */
  function linkRemoved({
    path,
    target,
  }: {
    readonly path: string;
    readonly target: string
  },): void {
    steps
      .push({
        kind: 'link-removed',
        path,
        target,
      },);
  }

  /**
   Puts back every path the move wrote, in the reverse of the order it wrote them, and unstages what Git holds.

   @param crateRoot - the crate's root

   @param options - the move's own words

   @param startCommit - the commit the move started from

   @param written - every path the move wrote

   @returns every path the stop put back, and what Git answered for the index

   @example
 ```ts
 const putBack = await undo.undoAll({ crateRoot, options, startCommit, written });
 ```
   */
  async function undoAll({
    crateRoot,
    options,
    startCommit,
    written,
  }: {
    readonly crateRoot: string;
    readonly options: MoveOptions;
    readonly startCommit: string;
    readonly written: readonly string[];
  },): Promise<UndoAnswer> {
    /**
     The paths the stop put back, in the order it put them back.
     */
    const paths: string[] = [];
    for (const step of [...steps,].toReversed()) {
      if (step.kind === 'write') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await writeFile(
          join(
            crateRoot,
            step.path,
          ),
          step.before,
        );
        paths.push(step.path,);
        continue;
      }
      if (step.kind === 'write-created') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await removedOrGone({ path: join(
          crateRoot,
          step.path,
        ), },);
        paths.push(step.path,);
        continue;
      }
      if (step.kind === 'rename') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await renamePath(
          join(
            crateRoot,
            step.to,
          ),
          join(
            crateRoot,
            step.from,
          ),
        );
        paths.push(step.from,);
        continue;
      }
      if (step.kind === 'link') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await removedOrGone({ path: join(
          crateRoot,
          step.to,
        ), },);
        /**
         The old path, which a link that became two links has already put back once.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await removedOrGone({ path: join(
          crateRoot,
          step.from,
        ), },);
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await mkdir(
          dirname(join(
            crateRoot,
            step.from,
          ),),
          { recursive: true, },
        );
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await symlink(
          step.target,
          join(
            crateRoot,
            step.from,
          ),
          'dir',
        );
        paths.push(step.from,);
        continue;
      }
      if (step.kind === 'folder-made') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await emptiedOrKept({ path: join(
          crateRoot,
          step.path,
        ), },);
        continue;
      }
      if (step.kind === 'link-made') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await removedOrGone({ path: join(
          crateRoot,
          step.path,
        ), },);
        paths.push(step.path,);
        continue;
      }
      if (step.kind === 'link-removed') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await mkdir(
          dirname(join(
            crateRoot,
            step.path,
          ),),
          { recursive: true, },
        );
        // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
        await symlink(
          step.target,
          join(
            crateRoot,
            step.path,
          ),
          'dir',
        );
        paths.push(step.path,);
        continue;
      }
      // oxlint-disable-next-line eslint/no-await-in-loop -- the steps are put back in the order the move made them, one before the next
      await mkdir(
        join(
          crateRoot,
          step.path,
        ),
        { recursive: true, },
      );
    }
    return {
      paths,
      index: await unstagePaths({
        options,
        startCommit,
        written,
      },),
    };
  }

  return Object.freeze({
    rename,
    write,
    link,
    folderMade,
    folderRemoved,
    linkMade,
    linkRemoved,
    undoAll,
  },);
}

/**
 Every path one plan writes, under the crate's root, in the order the move touches them.

 @param plan - the plan's own words, which name every path the move writes

 @returns both ends of each rename, each rewritten text, and the two lists

 @example
 ```ts
 everyWrittenPath({ plan });
 ```
 */
export function everyWrittenPath({ plan, }: {
  readonly plan: WritePlan;
},): readonly string[] {
  return [
    ...plan.moved
      .map(function newEnd(moved): string {
        return moved.to;
      },),
    ...plan.moved
      .map(function oldEnd(moved): string {
        return moved.from;
      },),
    ...plan.texts
      .keys(),
    ...plan.removed,
    ...plan.linksMade
      .map(function pathOf(made): string {
        return made.path;
      },),
    ...plan.removedLinks,
    ...plan.allowList === undefined ? [] : [plan.allowList
      .path,],
    ...plan.itemList === undefined ? [] : [plan.itemList
      .path,],
  ];
}
