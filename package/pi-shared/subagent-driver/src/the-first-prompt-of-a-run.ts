/**
 The line above a run's brief that names its scratch folder, and the first prompt the run is sent: the brief's own text, whole
 and unchanged, with that line above it when the launcher named a folder.

 @module
 */

import { KEPT_FOLDER_NAME, } from './scratch-folder-of-a-run.ts';

/**
 The line that names a run's scratch folder, which stands above the brief's own text in the run's first prompt.

 It is one sentence so the brief it precedes stays the reader's text rather than a document this package grows a heading and a
 section list for.

 @param folder - the scratch folder the run's launcher made

 @returns the line, with no line ending of its own

 @example
 ```ts
 const line = scratchFolderLineOf({ folder: '/home/a/temp/agent/copy-route-scratch' },);
 ```
 */
export function scratchFolderLineOf({ folder, }: { readonly folder: string },): string {
  return `Your scratch folder for this run is ${folder}: write there everything that is not part of the worktree, and put your report, your logs and the measurements a reader of the report needs in its ${KEPT_FOLDER_NAME}/ subfolder, which is what stays when the run ends.`;
}

/**
 What Pi is sent as one run's first prompt: the line naming the run's scratch folder when its launcher named one, a blank line, and
 the brief's own text, whole and unchanged.

 A run whose launcher named no folder, which is a driver started by hand, gets the brief's text exactly as it stood.

 @param brief - the brief file's text, read whole

 @param scratchFolder - the folder the run's launcher made and will clear, when it made one

 @returns the text sent as the run's first prompt

 @example
 ```ts
 const prompt = firstPromptOfARun({ brief: 'do the work\n', scratchFolder: '/home/a/temp/agent/a-scratch' },);
 ```
 */
export function firstPromptOfARun({
  brief,
  scratchFolder,
}: {
  readonly brief: string;
  readonly scratchFolder?: string;
},): string {
  if (scratchFolder === undefined) {
    return brief;
  }
  return `${scratchFolderLineOf({ folder: scratchFolder },)}\n\n${brief}`;
}
