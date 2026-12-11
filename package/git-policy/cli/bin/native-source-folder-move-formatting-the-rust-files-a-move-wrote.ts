/**
 The `rustfmt` run that leaves every Rust file a move rewrote with its imports in order, before the check command and the
 commit.
 */

import {
  execFile,
} from 'node:child_process';
import {
  join,
  resolve,
} from 'node:path';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  SourceFolderMoveRefusal,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';
import type {
  UndoLog,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 Runs the crate's formatter over every Rust file the move rewrote or renamed, so no move leaves an import out of order.

 The formatter is `rustfmt`, the program the package's own `format:rust` task runs, given the crate's edition and only
 the files this move wrote: a whole-crate format would rewrite files the move did not touch, and a stop would then have
 to put back paths the move never planned. `skip_children` keeps it on those files alone, because the tree a move stands
 in the middle of is no module tree: a target folder's index is written by the round that splits a folder's re-exports,
 and a formatter that walked into a rewritten crate root would refuse the parent module it cannot yet resolve.

 @param options - the move's options, the crate's edition, the plan and the record of what to undo

 @returns every Rust file the formatter was given, in code unit order

 @throws SourceFolderMoveRefusal when the formatter exits nonzero, naming it and the last lines it wrote

 @example
 ```ts
 const formatted = await formatRewrittenRust({ options, edition: '2024', plan, undo });
 ```
 */
export async function formatRewrittenRust({
  options,
  edition,
  plan,
  undo,
}: {
  readonly options: MoveOptions;
  readonly edition: string;
  readonly plan: WritePlan;
  readonly undo: UndoLog;
},): Promise<readonly string[]> {
  /**
   Every Rust file the move wrote: each renamed Rust file, each rewritten one, and each index a split wrote.

   A path the same move removes is no file the formatter is handed: the index a split replaces is unlinked, and the
   formatter would refuse the whole move over a path that no longer stands.
   */
  const files: readonly string[] = [...new Set([
    ...plan.moved
      .map(function renamed(moved): string {
        return moved.to;
      },),
    ...plan.rewritten
      .map(function rewritten(file): string {
        return file.path;
      },),
    ...plan.texts
      .keys(),
  ],),].filter(function isRust(path): boolean {
    return path.endsWith('.rs',);
  },)
    .filter(function stillStands(path): boolean {
      return !plan.removed
        .includes(path,);
    },)
    .toSorted();
  if (files.length === 0) return files;
  for (const path of files) {
    undo.write({
      path,
      before: await textOrNothing({ path: join(
        options.crateRoot,
        path,
      ), },),
    },);
  }
  const command: string = `rustfmt --edition ${edition} --config skip_children=true ${files.join(' ',)}`;
  await new Promise<void>(function started(
    resolve,
    reject
  ): void {
    execFile(
      'rustfmt',
      [
        '--edition',
        edition,
        '--config',
        'skip_children=true',
        ...files.map(function absolute(path): string {
          return join(
            options.crateRoot,
            path,
          );
        },),
      ],
      {
        cwd: options.crateRoot,
        maxBuffer: 64 * 1_024
          * 1_024,
      },
      function answered(
        error,
        stdout,
        stderr
      ): void {
        if (error === null) {
          resolve();
          return;
        }
        const tail: string = `${stdout}\n${stderr}`.split('\n',)
          .slice(-20,)
          .join('\n',);
        reject(new SourceFolderMoveRefusal(
          `the formatter '${command}' exited ${String((typeof (error as { readonly code?: unknown; }).code) === 'number' ? (error as { readonly code: number; }).code : 1,)} after the move wrote its files and before the check command:\n${tail}`,
        ),);
      },
    );
  },);
  return files;
}
