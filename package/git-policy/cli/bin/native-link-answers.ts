/**
 The answer one line of the folder rule's allow list gets: the link the record allows, the refusal it decides, or the
 fault the tree makes.

 The record's rule, in the words the decision holds
 (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`): a folder's links are written when that folder's
 uses no longer loop, and each line of the list is deleted when its finding goes. A `missing-link` line therefore names a
 link this tool writes only when no `uses` line names the pair, the two folders sit in no one loop, and the target is
 neither the folder nor an ancestor of it; and a `summary-missing` line only when the group is a group folder of the tree
 and no `uses` line names it on either side.
 */
import { join, } from 'node:path';

import {
  type OwedLine,
  type UseLine,
  type UseSearch,
  useNamingTheFolder,
  useOfThePair,
} from './native-folder-rule-line.ts';
import {
  type LinkPlan,
  type Standing,
  isAncestorOf,
  isFolderOfTheTree,
  linkOf,
  standingAt,
} from './native-folder-rule-tree.ts';

/**
 The arrow these sentences print between a link and its target, which is the list's own arrow.
 */
const arrow = '->';

/**
 The one space a sentence separates its words with.
 */
const wordSpace = ' ';

/**
 What one line of the list says, in the words this tool acts on.

 A `write` is a link the record allows, a `refused` is a link the record forbids, and a `fault` is an entry the tool will
 not act on because the tree already stands in a way the line does not explain.
 */
export type EntryAnswer =
  | {
    /**
     Marks the link this entry owes, which the record allows.
     */
    readonly kind: 'write';
    /**
     The line of the list this entry stands on.
     */
    readonly line: number;
    /**
     The entry's own line, trimmed as the list holds it.
     */
    readonly text: string;
    /**
     The entry's path, relative to the crate's root.
     */
    readonly entryPath: string;
    /**
     What the link's own text holds, relative to the `uses` folder.
     */
    readonly linkTarget: string;
  }
    | {
    /**
     Marks the entry the record forbids, which the tool leaves as it stands.
     */
      readonly kind: 'refused';
    /**
     The line of the list this entry stands on.
     */
      readonly line: number;
    /**
     The entry's own line, trimmed as the list holds it.
     */
      readonly text: string;
    /**
     The line of the list that decides the refusal, which is the entry's own when nothing else does.
     */
      readonly decidedBy: number;
    /**
     One sentence saying why the record forbids the link.
     */
      readonly reason: string;
    }
    | {
    /**
     Marks the entry the tool will not act on, because the tree stands in a way its line does not explain.
     */
      readonly kind: 'fault';
    /**
     The line of the list this entry stands on.
     */
      readonly line: number;
    /**
     The entry's own line, trimmed as the list holds it.
     */
      readonly text: string;
    /**
     One sentence saying what the tree holds where the entry must go.
     */
      readonly reason: string;
    };

/**
 What one answer run reads of the tree: the loops the list's uses make, and how many group folders it holds.
 */
export type TreeReading = {
  /**
   The loop's mark for each folder that sits in one.
   */
  readonly loopOf: ReadonlyMap<string, number>;
  /**
   The lines of the uses inside each loop, keyed by the loop's mark.
   */
  readonly loopLines: ReadonlyMap<number, readonly number[]>;
  /**
   The crate's group folders, which a summary line's group must be one of.
   */
  readonly groups: ReadonlySet<string>;
};

/**
 One refusal, said in the answer's own words.

 @param owed - the entry the record forbids

 @param decidedBy - the line of the list that decides the refusal

 @param reason - one sentence saying why

 @returns the answer this entry gets

 @example
 ```ts
 refused({ owed, decidedBy: 463, reason: 'the list holds uses a -> b, a use inside a loop it tolerates' });
 ```
 */
function refused({
  owed,
  decidedBy,
  reason
}: {
  readonly owed: OwedLine;
  readonly decidedBy: number;
  readonly reason: string;
},): EntryAnswer {
  return {
    kind: 'refused',
    line: owed.line,
    text: owed.text,
    decidedBy,
    reason,
  };
}

/**
 One fault, said in the answer's own words.

 @param owed - the entry the tool will not act on

 @param reason - one sentence saying what the tree holds where the entry must go

 @returns the answer this entry gets

 @example
 ```ts
 fault({ owed, reason: 'src/native/a/uses/b already stands as a link to ../../c' });
 ```
 */
function fault({
  owed,
  reason
}: {
  readonly owed: OwedLine;
  readonly reason: string;
},): EntryAnswer {
  return {
    kind: 'fault',
    line: owed.line,
    text: owed.text,
    reason,
  };
}

/**
 One link the record allows, in the answer's own words.

 @param owed - the entry whose link the record allows

 @param plan - the entry's path and the text its link holds

 @returns the answer this entry gets

 @example
 ```ts
 allowed({ owed, plan: { entryPath: 'src/native/a/uses/b', linkTarget: '../../b' } });
 ```
 */
function allowed({
  owed,
  plan
}: {
  readonly owed: OwedLine;
  readonly plan: LinkPlan;
},): EntryAnswer {
  return {
    kind: 'write',
    line: owed.line,
    text: owed.text,
    entryPath: plan.entryPath,
    linkTarget: plan.linkTarget,
  };
}

/**
 The use one owed line is decided by, which is the pair's own line or the line naming a group on either side.

 @param uses - the uses the list records

 @param owed - the entry the answer is about

 @returns the use that decides the entry, or that no line does

 @example
 ```ts
 const decidingUse = decidingUseOf(uses, owed);
 ```
 */
export function decidingUseOf({
  uses,
  owed,
}: {
  readonly uses: readonly UseLine[];
  readonly owed: OwedLine;
},): UseSearch {
  return owed.summary
    ? useNamingTheFolder({
      uses,
      folder: owed.from,
    },)
    : useOfThePair({
      uses,
      from: owed.from,
      to: owed.to,
    },);
}

/**
 The sentence that refuses one entry for the use line that decided it.

 @param use - the use the list records, which refuses the link

 @param owed - the entry the record forbids

 @returns the sentence, which names the use and, for a summary, the group

 @example
 ```ts
 useRefusal(use, owed);
 ```
 */
function useRefusal({
  use,
  owed,
}: {
  readonly use: UseLine;
  readonly owed: OwedLine;
},): string {
  /**
   The use line as the list writes it, which the sentence quotes.
   */
  const quoted = `the list holds uses ${[
    use.from,
    arrow,
    use.to,
  ].join(wordSpace,)}`;
  return owed.summary
    ? `${quoted}, so the group ${owed.from} sits on one side of a loop it tolerates`
    : `${quoted}, a use inside a loop it tolerates`;
}

/**
 The mark this reading answers when both folders of an entry stand in the tree.
 */
const noMissingFolder = '';

/**
 The one folder of an entry that no folder of this tree holds.

 @param crateRoot - the crate's own folder

 @param owed - the entry whose two folders are read

 @returns the folder that stands nowhere, or `noMissingFolder` when both stand

 @throws FolderRuleListError when a path is there and cannot be read

 @example
 ```ts
 const missing = await missingFolderOf({ crateRoot, owed });
 ```
 */
async function missingFolderOf({
  crateRoot,
  owed
}: {
  readonly crateRoot: string;
  readonly owed: OwedLine;
},): Promise<string> {
  /**
   The folders the entry names, both of which a link needs.
   */
  const folders: readonly string[] = [
    owed.from,
    owed.to,
  ];
  /**
   What each folder's own path answered, read in one pass.
   */
  const stands = await Promise.all(folders.map(async function folderAt(folder): Promise<boolean> {
    return await isFolderOfTheTree({
      crateRoot,
      path: folder,
    },);
  },),);
  for (const [index, folder,] of folders.entries()) {
    if (stands[index] === true) continue;
    return folder;
  }
  return noMissingFolder;
}

/**
 The answer one owed link needs: the link it owes, the refusal the list decides, or the fault the tree makes.

 @param crateRoot - the crate's own folder, which every path of this answer is read from

 @param owed - the entry the answer is about

 @param decidingUse - the use line that decides the entry, or that no line does

 @param tree - the loops the list's uses make, and how many group folders the crate holds

 @returns the answer this entry gets, in the list's own words

 @example
 ```ts
 const answer = await answerOf({ crateRoot, owed, decidingUse: { kind: 'absent' }, tree });
 ```
 */
export async function answerOf({
  crateRoot,
  owed,
  decidingUse,
  tree
}: {
  readonly crateRoot: string;
  readonly owed: OwedLine;
  readonly decidingUse: UseSearch;
  readonly tree: TreeReading;
},): Promise<EntryAnswer> {
  if (owed.summary && (!tree.groups
    .has(owed.from,))) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.from} is not a group folder of this tree, so its summary link is not this tool's to write`,
    },);
  }
  if (decidingUse.kind === 'found') {
    return refused({
      owed,
      decidedBy: decidingUse.use
        .line,
      reason: useRefusal({
        use: decidingUse.use,
        owed,
      },),
    },);
  }
  /**
   The loop the folder that owes the link sits in, when it sits in one.
   */
  const fromLoop = tree.loopOf
    .get(owed.from,);
  /**
   The loop the folder the link names sits in, when it sits in one.
   */
  const toLoop = tree.loopOf
    .get(owed.to,);
  if ((!owed.summary) && (fromLoop !== undefined)
    && (fromLoop === toLoop)) {
    /**
     The uses lines inside that loop, which are the lines that put the two folders together.
     */
    const inside = tree.loopLines
      .get(fromLoop,)
      ?? [];
    return refused({
      owed,
      decidedBy: inside[0] ?? owed.line,
      reason: `${owed.from} and ${owed.to} sit in one loop, and none of the uses lines `
        + `${inside.map(String,)
          .join(', ',)} names the pair`,
    },);
  }
  if ((!owed.summary) && (owed.to === owed.from)) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.to} is the folder itself, so a link would point at the folder it sits in`,
    },);
  }
  if ((!owed.summary) && isAncestorOf({
    ancestor: owed.to,
    folder: owed.from,
  })) {
    return refused({
      owed,
      decidedBy: owed.line,
      reason: `${owed.to} is an ancestor of ${owed.from}, so the link would point up its own tree`,
    },);
  }
  /**
   The folder this entry names that no folder of this tree holds, if one of them does not.
   */
  const missing = await missingFolderOf({
    crateRoot,
    owed,
  },);
  if (missing !== noMissingFolder) {
    return fault({
      owed,
      reason: `${missing} is not a folder of this tree, so no link of it can be read`,
    },);
  }
  /**
   The link this entry asks for, which the linter's own help would print.
   */
  const plan = linkOf({
    crateRoot,
    from: owed.from,
    to: owed.to,
  },);
  /**
   What already stands where the link must go.
   */
  const standing: Standing = await standingAt(join(
    crateRoot,
    plan.entryPath,
  ),);
  if ((standing.kind === 'link') && (standing.text === plan.linkTarget)) return allowed({
    owed,
    plan,
  },);
  if (standing.kind === 'link') {
    return fault({
      owed,
      reason: `${plan.entryPath} already stands as a link to ${standing.text}`,
    },);
  }
  if (standing.kind === 'other') {
    return fault({
      owed,
      reason: `${plan.entryPath} already stands, and it is not a link`,
    },);
  }
  return allowed({
    owed,
    plan,
  },);
}
