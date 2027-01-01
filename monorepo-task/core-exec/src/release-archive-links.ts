/**
 Finds links in an unpacked release archive whose target leaves the archive's top folder.

 @module
 */

import {
  readlink,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  runProgram,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

/**
 Checks every link below an unpacked archive's top folder and ends the step when one points outside it.

 @param root - The unpacked top folder

 @throws {@link StepExitError} With status 1 naming each link and its target that leaves the folder

 @example
 ```ts
 await checkReleaseArchiveLinks({ root: 'unpacked/app-1.0.0-linux-x64', });
 ```
 */
export async function checkReleaseArchiveLinks({ root, }: { readonly root: string; },): Promise<void> {
  /**
   What `find . -type l` printed, naming every link without following it.
   */
  const printed = await runProgram({
    file: 'find',
    args: [
      '.',
      '-type',
      'l',
    ],
    captureStdout: true,
    cwd: root,
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  /**
   One message for each link whose target leaves the top folder.
   */
  const outside = (await Promise.all(withoutTrailingLineBreaks(printed.stdout,)
    .split('\n',)
    .filter(function isLink(listing: string,): boolean {
      return listing !== '';
    },)
    .map(async function outsideLink(listing: string,): Promise<string> {
      /**
       The link's path from the top folder, without its leading `./`.
       */
      const shown = listing.slice('./'.length,);
      /**
       Text the link holds.
       */
      const target = await readlink(join(
        root,
        shown,
      ),);
      /**
       Path the target names, resolved against the link's folder.
       */
      const targetPath = resolve(
        dirname(join(
          root,
          shown,
        ),),
        target,
      );
      /**
       The target relative to the top folder.
       */
      const inside = relative(
        resolve(root,),
        targetPath,
      );
      if ((inside === '') || ((!inside.startsWith('..',)) && (!isAbsolute(inside,)))) return '';
      return `::error::The link ${shown} points outside the archive: ${target}`;
    },),))
    .filter(function isOutside(line: string,): boolean {
      return line !== '';
    },);
  if (outside.length === 0) return;
  for (const line of outside) say(line,);
  throw new StepExitError(1,);
}
