/**
 The paths, folders and processes of one run's worktree: whether a path is inside a folder, which folders of a run must hold no
 process before its worktree may be removed, and how a process's working folder is read.

 @module
 */

import { join, } from 'node:path';

/**
 Reads the folder an entry belongs to, whether it is the folder itself or something inside it.

 @param entry - a path a process works in

 @param folder - the folder to ask about

 @returns whether the process works in that folder

 @example
 ```ts
 const inside = isInside({ entry: '/repo/.claude/worktrees/pi-a/package/x', folder: '/repo/.claude/worktrees/pi-a', },);
 ```
 */
export function isInside({
  entry,
  folder,
}: {
  readonly entry: string;
  readonly folder: string;
},): boolean {
  return (entry === folder) || entry.startsWith(`${folder}/`,);
}

/**
 Reads the folders of one run that must hold no process before its worktree may be removed: the worktree itself, every attempt's
 run folder, and the review's own folder when the run is a review's.

 @param name - the run's name

 @param worktree - the run's worktree

 @param runsFolder - folder the driver writes one run folder per run into

 @param entries - every entry of the runs folder

 @param reviewFolder - the folder that holds one folder per review

 @returns the folders a process working in keeps the worktree

 @example
 ```ts
 const folders = ownFoldersOf({ name: 'a', worktree: '/repo/.claude/worktrees/pi-a', runsFolder: '/runs', entries: ['a-1'], reviewFolder: '/reviews', },);
 ```
 */
export function ownFoldersOf({
  name,
  worktree,
  runsFolder,
  entries,
  reviewFolder,
}: {
  readonly name: string;
  readonly worktree: string;
  readonly runsFolder: string;
  readonly entries: readonly string[];
  readonly reviewFolder: string;
},): readonly string[] {
  /**
   The start of a Kimi review's run name.
   */
  const reviewStart = 'kimi-review-';
  return [
    worktree,
    ...entries
      .filter(function isAnAttemptOfThatName(entry,) {
        /**
         What follows the run's name in this entry.
         */
        const after = entry.startsWith(`${name}-`,)
          ? entry.slice(name.length + 1,)
          : '';
        return isDigitsOnlyText({ text: after, },);
      },)
      .map(function folderOf(entry,) {
        return join(
          runsFolder,
          entry,
        );
      },),
    ...((name.startsWith(reviewStart,))
      ? [join(
        reviewFolder,
        name.slice(reviewStart.length,),
      ),]
      : []),
  ];
}

/**
 Reads whether text is digits only, which a run folder's number is written as.

 @param text - the text to read

 @returns whether every character is a digit and there is at least one

 @example
 ```ts
 const isANumber = isDigitsOnlyText({ text: '42', },);
 ```
 */
function isDigitsOnlyText({ text, }: { readonly text: string },): boolean {
  if (text === '') {
    return false;
  }
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(index,);
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Reads whether a process works in any of one run's folders.

 @param folders - the run's own folders

 @param workingFolders - the folder every process of the machine works in

 @returns the folder a process works in, or nothing when none does

 @example
 ```ts
 const working = folderSomeProcessWorksIn({ folders: ['/repo/.claude/worktrees/pi-a'], workingFolders: [], },);
 ```
 */
export function folderSomeProcessWorksIn({
  folders,
  workingFolders,
}: {
  readonly folders: readonly string[];
  readonly workingFolders: readonly string[];
},): { readonly folder?: string } {
  for (const folder of folders) {
    /**
     Whether any process works in this folder.
     */
    const inUse = workingFolders.some(function isInsideThatFolder(entry,) {
      return isInside({
        entry,
        folder,
      },);
    },);
    if (inUse) {
      return { folder, };
    }
  }
  return {};
}
