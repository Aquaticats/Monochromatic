/**
 The text-level decision a merge landing during the daily update needs: keep the file, keep what Git made of the two,
 or refuse because the two versions conflict.

 The base is the file as the group found it, the head is the file as the branch now carries it after the merge, and the
 work is the file as the update left it. A side that did not change cannot lose the other; when both changed, Git's own
 three-way merge makes the one text, and a conflict is refused rather than either side written over the other.

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';

/**
 Answer of a three-way merge of two texts that conflict.
 A `unique symbol`; callers narrow with `=== MERGE_CONFLICT`.
 */
export const MERGE_CONFLICT: unique symbol = Symbol('the two changed texts conflict',);

/**
 Makes one text of a base, the branch's head and the update's work.
 */
export type MergeTexts = (request: {
  readonly base: string;
  readonly head: string;
  readonly work: string;
}) => Promise<string | typeof MERGE_CONFLICT>;

/**
 What one path's three versions become.
 */
export type MergedText =
  /**
   The text the path should hold now, or `FILE_NOT_THERE` when it should be absent.
   */
  | {
    readonly kind: 'text';
    readonly text: FileText;
  }
  /**
   Both sides changed the same text, so neither may overwrite the other.
   */
    | {
      readonly kind: 'conflict';
    };

/**
 Decides what one path holds after a merge landed while the update ran.

 @param base - the path's text when the group began, or absence

 @param head - the path's text on the merged branch now, or absence

 @param work - the path's text as the update left it, or absence

 @param mergeTexts - the three-way merge of two changed texts

 @returns the text to keep, or a conflict

 @example
 ```ts
 await mergedTextOf({ base: 'a\n', head: 'a\nb\n', work: 'a\n', mergeTexts, });
 ```
 */
export async function mergedTextOf({
  base,
  head,
  work,
  mergeTexts,
}: {
  readonly base: FileText;
  readonly head: FileText;
  readonly work: FileText;
  readonly mergeTexts: MergeTexts;
},): Promise<MergedText> {
  // A side that did not move cannot win over the side that did.
  if (head === base) {
    return {
      kind: 'text',
      text: work,
    };
  }
  if (work === base) {
    return {
      kind: 'text',
      text: head,
    };
  }
  if (head === work) {
    return {
      kind: 'text',
      text: head,
    };
  }
  // Both sides moved and one is an absence: an add beside a change or two different adds have no text to merge.
  if (base === FILE_NOT_THERE) {
    return {
      kind: 'conflict',
    };
  }
  if (head === FILE_NOT_THERE) {
    return {
      kind: 'conflict',
    };
  }
  if (work === FILE_NOT_THERE) {
    return {
      kind: 'conflict',
    };
  }
  /**
   What Git's three-way merge of the head, the base and the work answered.
   */
  const merged = await mergeTexts({
    base,
    head,
    work,
  },);
  if (merged === MERGE_CONFLICT) {
    return {
      kind: 'conflict',
    };
  }
  return {
    kind: 'text',
    text: merged,
  };
}
