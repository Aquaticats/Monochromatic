/**
 Comparing revisions and collecting the blob SHAs those comparisons need.

 @module
 */

import type { GitFileChange, } from './git-dates-history.ts';
import { textChangedWords, } from './git-dates-words.ts';

/**
 Reports whether one change altered words or code, rather than only white space
 outside fenced code blocks.
 
 An added file always counts: there was no earlier text to compare, and its
 author date is the post's first date.
 
 @param change - commit and blob pair from `git log --raw`

 @param blobTexts - texts read from the clone's object database

 @returns `true` when the change counts as a word change

 @example
 ```ts
 changeChangedWords({ change, blobTexts }); // true when words changed
 ```
 */
export function changeChangedWords(
  {
    change,
    blobTexts,
  }: {
    readonly change: GitFileChange;
    readonly blobTexts: ReadonlyMap<string, string>;
  },
): boolean {
  if (change.added)
    return true;
  /**
   Text before the commit, or absence when the blob is not in this clone.
   */
  const before = blobTexts.get(change.oldBlob,);
  /**
   Text after the commit, or absence when the blob is not in this clone.
   */
  const after = blobTexts.get(change.newBlob,);
  if ((before === undefined) || (after === undefined))
    return true;
  return textChangedWords({
    before,
    after,
  },);
}

/**
 Collects the blob SHAs that must be read to compare every modification in the
 supplied histories.
 
 Added entries need no blob read because they always count.
 
 @param changesByFile - histories whose modifications are compared

 @returns unique blob SHAs to read through one `git cat-file --batch`

 @example
 ```ts
 collectBlobShas([changes]); // blob hashes the comparisons need
 ```
 */
export function collectBlobShas(
  changesByFile: readonly (readonly GitFileChange[])[],
): string[] {
  /**
   Unique blob SHAs gathered from every history.
   */
  const shas = new Set<string>();
  for (const changes of changesByFile) {
    for (const change of changes) {
      if (change.added)
        continue;
      if (change.oldBlob !== '')
        shas.add(change.oldBlob,);
      if (change.newBlob !== '')
        shas.add(change.newBlob,);
    }
  }
  return [...shas,];
}
