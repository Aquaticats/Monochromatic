/**
 What one file-keyed run prints: every folder it moved files out of, with each rename, rewrite, format, index, list,
 check and commit; every folder a sweep read and moved nothing out of; and, for a run that moved nothing at all, the
 clause that says so.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import type { MoveReport, } from './native-source-folder-move.ts';

/**
 Prints every folder a run moved something out of, and every folder whose files already stood where their rows send them.

 @param moved - the folders this run moved files out of, with what each move answered

 @param nothingToMove - the folders a sweep read and moved nothing out of

 @param dryRun - whether the run wrote nothing

 @example
 ```ts
 printReport({ moved, nothingToMove, dryRun: true });
 ```
 */
export function printReport({
  moved,
  nothingToMove,
  dryRun,
}: {
  readonly moved: readonly {
    readonly folder: string;
    readonly report: MoveReport
  }[];
  readonly nothingToMove: readonly string[];
  readonly dryRun: boolean;
},): void {
  if (moved.length === 0) {
    console.log(`native-move-source-file: nothing moved: ${nothingMovedClause({ nothingToMove, })}`,);
    return;
  }
  for (const attempt of moved) printOneFoldersReport({
    attempt,
    dryRun,
  },);
  for (const folder of nothingToMove) console.log(`already at its target: src/${folder}`,);
}

/**
 The clause a run prints after "nothing moved:" when no folder had a file to move.

 @param nothingToMove - the folders a sweep read and moved nothing out of

 @returns what the run found instead of a report, which names the folders that stood where their rows send them

 @example
 ```ts
 nothingMovedClause({ nothingToMove: ['lock'] }); // "every file of the folder 'lock' stands in the folder its row names"
 ```
 */
function nothingMovedClause({ nothingToMove, }: {
  readonly nothingToMove: readonly string[];
},): string {
  if (nothingToMove.length === 0) return 'the source root holds no folder of Rust files';
  /**
   The folders the clause names, which the run names by its path when it swept one folder.
   */
  const folders: string = nothingToMove.length === 1
    ? `the folder '${nothingToMove[0] ?? ''}'`
    : `${String(nothingToMove.length,)} folders`;
  return `every file of ${folders} stands in the folder its row names`;
}

/**
 Prints one folder's renames, rewrites, formats, indexes, lists, check and commit, and a dry run's placements instead.

 @param attempt - the folder and what its move answered

 @param dryRun - whether the run wrote nothing

 @example
 ```ts
 printOneFoldersReport({ attempt, dryRun: false });
 ```
 */
function printOneFoldersReport({
  attempt,
  dryRun,
}: {
  readonly attempt: {
    readonly folder: string;
    readonly report: MoveReport
  };
  readonly dryRun: boolean;
},): void {
  /**
   What the move answered for this folder.
   */
  const report: MoveReport = attempt.report;
  /**
   The files this folder's move placed out of it.
   */
  const { placements, } = report;
  console.log(`${dryRun ? 'would move' : 'moved'} ${String(placements.length,)} files out of src/${attempt.folder}`,);
  for (const placement of placements) console.log(`  ${placement.target} <- ${placement.source} (${placement.rule})`,);
  for (const refused of report.refused) console.log(`  REFUSED ${refused.message}`,);
  if (dryRun) {
    printADryRun({ report, },);
    return;
  }
  for (const path of report.moved) console.log(`renamed ${path.from} -> ${path.to}`,);
  for (const written of report.rewritten) console.log(`rewrote ${written.path}: line ${written.lines
    .join(', ',)}`,);
  /**
   The Rust files this folder's move formatted, which a move that rewrote none answers none of.
   */
  const { formatted, } = report;
  if (formatted.length > 0) console.log(`formatted ${String(formatted.length,)} Rust files: ${formatted.join(', ')}`,);
  for (const index of report.index) {
    /**
     The index's own job sentence, which its record may leave out.
     */
    const jobSentence: string = index.jobSentence ?? 'none';
    /**
     The folders the index's `uses/` row names, which an index that names none prints as `none`.
     */
    const usesRow: string = index.usesRow
      ?.join(', ')
      ?? 'none';
    console.log(`index ${index.path}: written order ${index.writtenOrder
      .join(', ')}; job sentence: ${jobSentence}; uses row: ${usesRow}`,);
  }
  /**
   The allow list this move rewrote, which a move that rewrote none answers no name for.
   */
  const { allowList, } = report;
  if (allowList !== undefined) console.log(`allow list ${allowList.path}: ${String(allowList.beforeLines,)} -> ${String(allowList.afterLines,)} lines`,);
  /**
   The published-name list this move rewrote, which a move that rewrote none answers no name for.
   */
  const { itemList, } = report;
  if (itemList !== undefined) console.log(`published-name list ${itemList.path}: ${String(itemList.lines,)} lines, ${String(itemList.renamed,)} keys renamed`,);
  /**
   The check this move ran before its commit, which a run that named none answers no name for.
   */
  const { check, } = report;
  if (check !== undefined) console.log(`check '${check.command}' exited ${String(check.exitCode,)}`,);
  /**
   The commit this folder's move made, which a dry run and a stop before the commit answer no name for.
   */
  const { commit, } = report;
  if (commit !== undefined) {
    /**
     The paths the commit holds.
     */
    const { paths, } = commit;
    /**
     The lines of the message the commit was given, whose first line the report prints.
     */
    const messageLines: readonly string[] = commit.message
      .split('\n',);
    console.log(`committed ${commit.hash} on top of ${report.startCommit ?? 'nothing'}: ${String(paths.length,)} paths, message '${messageLines[0] ?? ''}'`,);
  }
}

/**
 Prints what a dry run would do with one folder: every widening it would make, the fields those widenings reach, and the
 target folders its files would land in.

 @param report - what this folder's move answered without writing

 @example
 ```ts
 printADryRun({ report });
 ```
 */
function printADryRun({ report, }: {
  readonly report: MoveReport;
},): void {
  for (const wide of report.widened) console.log(`  widened ${wide.file}:${String(wide.line,)} ${wide.item} to pub(crate): used by ${wide.usedBy} in ${wide.folder}`,);
  /**
   The lines this folder's move would widen, and the fields those widenings reach.
   */
  const { widening, } = report;
  console.log(`  widened ${String(widening.lines,)} lines, ${String(widening.outsideTests,)} of them outside tests`,);
  console.log(`  widened fields: ${String(widening.fields,)} (an upper bound: a field's users are reached through the value of its type, not by a path)`,);
  /**
   The target folders this folder's files would land in.
   */
  const { targetFolders, } = report;
  console.log(`  target folders: ${targetFolders.join(', ')}`,);
}
