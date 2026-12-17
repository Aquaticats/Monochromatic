/**
 The record of every write a move makes, which a stop after the first write puts back to the commit it started from.
 */

import type { WritePlan, } from './native-source-folder-move-types.ts';

export {
  type UndoLog,
  undoLog,
} from './native-source-folder-move-undoing-a-stopped-move-the-undo-log.ts';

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
