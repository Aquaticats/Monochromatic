/**
 The lines above a run's brief, which name its scratch folder and the folder a resumed session works in now, and the first prompt the
 run is sent: the brief's own text, whole and unchanged, with those lines above it when there is something to name.

 @module
 */

import type { DriverOptions, } from './driver-types.ts';
import { KEPT_FOLDER_NAME, } from './scratch-folder-of-a-run.ts';

/**
 The line that names a run's scratch folder, which stands above the brief's own text in the run's first prompt.

 It is one sentence so the brief it precedes stays the reader's text rather than a document this package grows a heading and a
 section list for.

 @param folder - the scratch folder the run's launcher made

 @returns the line, with no line ending of its own

 @example
 ```ts
 const line = scratchFolderLineOf({ folder: '~/temp/agent/copy-route-scratch' },);
 ```
 */
export function scratchFolderLineOf({ folder, }: { readonly folder: string },): string {
  return `Your scratch folder for this run is ${folder}: write there everything that is not part of the worktree, and put your report, your logs and the measurements a reader of the report needs in its ${KEPT_FOLDER_NAME}/ subfolder, which is what stays when the run ends.`;
}

/**
 The two folders of a resumed session: the one it worked in before, and the one it works in now.
 */
export type MovedSession = {
  readonly from: string;
  readonly to: string;
};

/**
 The line that tells a resumed agent its folder is another one now, because every path of its history names the old one.

 @param from - folder the session worked in before

 @param to - folder it works in now

 @returns the line, with no line ending of its own

 @example
 ```ts
 const line = movedSessionLineOf({ from: '/worktrees/pi-a', to: '/worktrees/pi-b' },);
 ```
 */
export function movedSessionLineOf({
  from,
  to,
}: MovedSession,): string {
  return `You work in ${to} now: the paths of this conversation so far name ${from}, which was the folder of an earlier run. Look at what stands in your folder before you go on, because it may not hold what that run left.`;
}

/**
 What a run's options give to name above its brief: the scratch folder, and the two folders of a session that moved.

 @param options - options of the run

 @returns what {@link firstPromptOfARun} takes beside the brief

 @example
 ```ts
 const prompt = firstPromptOfARun({ brief, ...namedAboveTheBriefOf(options,), },);
 ```
 */
export function namedAboveTheBriefOf(options: DriverOptions,): {
  readonly scratchFolder?: string;
  readonly moved?: MovedSession;
} {
  return {
    ...((options.scratchFolder === undefined) ? {} : { scratchFolder: options.scratchFolder, }),
    ...((options.sessionWorkedIn === undefined) ? {} : {
      moved: {
        from: options.sessionWorkedIn,
        to: options.workingFolder,
      },
    }),
  };
}

/**
 What Pi is sent as one run's first prompt: the line naming the run's scratch folder when its launcher named one, the line naming the
 folder a resumed session works in now when that is another one, and the brief's own text, whole and unchanged. A blank line stands
 after each.

 A run with nothing to name, which is a driver started by hand on no session of another folder, gets the brief's text exactly as it
 stood.

 @param brief - the brief file's text, read whole

 @param scratchFolder - the folder the run's launcher made and will clear, when it made one

 @param moved - the two folders of a resumed session that worked in another folder before

 @returns the text sent as the run's first prompt

 @example
 ```ts
 const prompt = firstPromptOfARun({ brief: 'do the work\n', scratchFolder: '~/temp/agent/a-scratch' },);
 ```
 */
export function firstPromptOfARun({
  brief,
  scratchFolder,
  moved,
}: {
  readonly brief: string;
  readonly scratchFolder?: string;
  readonly moved?: MovedSession;
},): string {
  return [
    ...((scratchFolder === undefined) ? [] : [scratchFolderLineOf({ folder: scratchFolder, },),]),
    ...((moved === undefined) ? [] : [movedSessionLineOf(moved,),]),
    brief,
  ].join('\n\n',);
}
