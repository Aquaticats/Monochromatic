/**
 The sentence one refused line of an old index is answered with, for a reader who meets it in the move's report.

 Each finding names the item's first line, the item's whole text and one of the three reasons a line is refused, so a
 caller keeps every line no new index can hold.
 */
import type {
  LineFinding,
  UnsplitLine,
  UnsplitReason,
} from './native-one-index-per-target-folder-parts.ts';

//region The sentence a finding is written as

/**
 The sentence that says why one line cannot be split, for a reader who meets it.

 @param reason - one of the three reasons this reading answers

 @returns the reason as a clause a sentence reads

 @example
 ```ts
 reasonClause({ reason: 'names no placed module' }); // 'it names no placed module'
 ```
 */
function reasonClause({ reason, }: {
  readonly reason: UnsplitReason;
},): string {
  if (reason === 'code in the index') return 'it is code in the index, which an index may not hold';
  if (reason === 'names no placed module') return 'it names no placed module';
  return 'it is a line this reading cannot read';
}

/**
 One line this reading refuses, as the caller reads it.

 @param finding - the line, its block and the reason

 @param folder - the old index's folder, which the sentence names

 @returns the finding with the sentence that names the folder, the line, its text and the reason

 @example
 ```ts
 unsplitLine({ finding, folder: 'lock' });
 ```
 */
export function unsplitLine({
  finding,
  folder,
}: {
  readonly finding: LineFinding;
  readonly folder: string;
},): UnsplitLine {
  /**
   The reason, as the clause the sentence reads.
   */
  const clause = reasonClause({ reason: finding.reason, },);
  return {
    line: finding.line,
    text: finding.text,
    block: finding.block,
    reason: finding.reason,
    message: `The index of '${folder}' holds the line ${String(finding.line,)} that this reading cannot split, because ${clause}: ${finding.text}`,
  };
}

/**
 Every finding the reading answered, in the old index's line order.

 @param findings - every line the reading refused

 @param folder - the old index's folder, which every sentence names

 @returns the findings as the answer holds them

 @example
 ```ts
 findingsOf({ findings, folder: 'lock' });
 ```
 */
export function findingsOf({
  findings,
  folder,
}: {
  readonly findings: readonly LineFinding[];
  readonly folder: string;
},): readonly UnsplitLine[] {
  return findings
    .map(function sentence(finding): UnsplitLine {
      return unsplitLine({
        finding,
        folder,
      },);
    },)
    .toSorted(function inLineOrder(
      left,
      right,
    ): number {
      return left.line - right.line;
    },);
}

//endregion
