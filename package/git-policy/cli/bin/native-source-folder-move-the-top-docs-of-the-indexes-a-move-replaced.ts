/**
 The page that keeps the top docs of the indexes a move replaced, with each record appended under the path of the index it
 keeps and the commit the move is made on.

 An old index's `What:`/`Why:` paragraph is carried into no new index, because it speaks of a folder that no longer stands,
 and no sentence of it may be lost: the move appends it to `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md` in
 the same commit as the move
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 7: what the index of a target folder opens with, and
 what becomes of an old index's top doc").
 */

import {
  join,
} from 'node:path';
import type {
  RetiredIndexTopDoc,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import { textOrNothing, } from './native-source-folder-move-applying-a-move.ts';
import {
  NO_FILE_AT_THE_PATH,
  OLD_TOP_DOCS_PAGE,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

/**
 The page one move appends the top docs of the indexes it replaced to.
 */
export type OldTopDocsPage = {
  /**
   The page's path under the crate's root.
   */
  readonly path: string;
  /**
   The page's whole text, with this move's records appended.
   */
  readonly text: string;
  /**
   The count of records this move appended.
   */
  readonly paragraphs: number;
};

/**
 The sentinel of a move that replaced no index, so no page holds a record of it.
 */
export const NO_OLD_TOP_DOCS_PAGE: unique symbol = Symbol('the move replaced no index so no page records one');

/**
 The page that keeps the top docs of the indexes a move replaced, with each record appended under the path of the index it
 keeps and the commit the move is made on.

 An old index's `What:`/`Why:` paragraph is carried into no new index, because it speaks of a folder that no longer stands,
 and no sentence of it may be lost: the move appends it to
 `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md` in the same commit as the move
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 7: what the index of a target folder opens with, and
 what becomes of an old index's top doc").

 @param crateRoot - the crate's root

 @param oldFolder - the old folder's own name

 @param splitIndexes - each index the folder's own index was split into

 @param retiredIndexTopDocs - each index the move retires without carrying a line of it

 @param message - the commit message

 @returns the page's path and new text with the count of records appended, or {@link NO_OLD_TOP_DOCS_PAGE} when no index was replaced

 @example
 ```ts
 const page = await planOldTopDocs({ crateRoot, oldFolder: 'lock', splitIndexes, retiredIndexTopDocs: [], message });
 ```
 */
export async function planOldTopDocs({
  crateRoot,
  oldFolder,
  splitIndexes,
  retiredIndexTopDocs,
  message,
}: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly retiredIndexTopDocs: readonly RetiredIndexTopDoc[];
  readonly message: string;
}): Promise<OldTopDocsPage | typeof NO_OLD_TOP_DOCS_PAGE> {
  /**
   Each record the page holds: the paragraph a replaced index gave back, under the folder this move was handed, and the
   whole top doc of each index the move retires, under the path that index stood at. A text two records hold stands once.
   */
  const records: readonly {
    readonly source: string;
    readonly text: string
  }[] = [...new Map<string, string>([
    ...splitIndexes.map(function paragraphOf(split): [
      string,
      string
    ] {
      return [
        split.oldParagraph,
        split.source,
      ];
    },),
    ...retiredIndexTopDocs.map(function retired(one): [
      string,
      string
    ] {
      return [
        one.topDoc,
        one.source,
      ];
    },),
  ],),].map(function record([text, source,]: readonly [
    string,
    string,
  ],): {
    readonly source: string;
    readonly text: string
  } {
    return {
      source,
      text,
    };
  },)
    .filter(function isParagraph(record): boolean {
      return record.text
        .trim()
        !== '';
    },);
  if (records.length === 0) return NO_OLD_TOP_DOCS_PAGE;
  /**
   The page's own path under the crate's root.
   */
  const path = OLD_TOP_DOCS_PAGE;
  /**
   The page as it stands, which a move that replaces an index always holds already.
   */
  const before = await textOrNothing({ path: join(
    crateRoot,
    path,
  ), },);
  if (before === NO_FILE_AT_THE_PATH) {
    throw new SourceFolderMoveRefusalError(
      `this move replaces the index of '${oldFolder}', whose \`What:\`/\`Why:\` paragraph no new index carries, and the page that keeps it, '${path}', is not there: the move refuses rather than lose a sentence of the old index`,
    );
  }
  /**
   Each record, with the path of the index it keeps and the commit its move is made on.
   */
  const appended: readonly string[] = records.map(function entry(record): string {
    return [
      `### \`${record.source}\``,
      '',
      `The commit \`${message.split('\n',)[0] ?? ''}\` moved this folder.`,
      '',
      '````text',
      record.text,
      '````',
      '',
    ].join('\n',);
  },);
  return {
    path,
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the page's trailing blank lines are a run at its end, which a scan would trim by hand; input: the page's own text, which the crate holds; backtracking: `\n+` is one greedy class anchored at the end, so no repetition can nest
    text: `${before.replaceAll(
      /\n+$/gu,
      '',
    )}\n\n${appended.join('\n',)}`,
    paragraphs: records.length,
  };
}
