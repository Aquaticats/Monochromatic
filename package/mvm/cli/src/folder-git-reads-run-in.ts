/**
 The folder a scan's Git reads run in: the top of the checkout the scan was started
 in, found from that folder itself and without asking Git.

 This repository's `git` is its own wrapper (`package/git-policy/cli`), whose
 `require-root` policy refuses every Git command whose working folder is not the top
 of the repository. A scan started from a package's own folder, which is where Pants
 runs a package target, cannot ask Git for that top: the command that would answer it
 is the one the policy refuses
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`,
 "Fix"). So the top is found here, by walking up to the nearest folder that holds
 `.git`, which is a folder in the main checkout and a file in a linked worktree;
 every Git read of the scan then names that folder with `-C`, which the policy allows
 and which keeps the read on the worktree the scan was started in rather than on the
 checkout the worktree was made from.

 Walking up is what this repository already does for the same reason
 (`package/pi-shared/subagent-driver/src/checkout-of-a-command.ts`). It reads no
 marker of its own beyond `.git`, so a repository Git lays out any way it can still
 be found: only a checkout Git is pointed at from outside its own folders by
 `GIT_DIR`, `GIT_WORK_TREE`, `--git-dir` or `--work-tree` is not, and the scan passes
 none of those.

 @module
 */

import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { pathExists, } from './path-exists.ts';

//region The marker a checkout is found by

/**
 The name that marks the folder a checkout starts at, which is a folder in the main
 checkout and a file in a linked worktree.
 */
const CHECKOUT_MARKER = '.git';

//endregion The marker a checkout is found by

//region Finding the top

/**
 Every folder from the one given up to the filesystem's own top, nearest first.
 
 @param start - the folder the walk starts at
 
 @returns the folder and every folder above it, in the order a walk reads them

 @example
 ```ts
 foldersFrom('/work/tree/package'); // ['/work/tree/package', '/work/tree', '/work', '/']
 ```
 */
function foldersFrom(start: string,): readonly string[] {
  // The filesystem's own top is the last folder to read: its parent is itself, and
  // nothing above it is a checkout.
  return (function collect(): readonly string[] {
    /**
     The folders found so far, nearest first.
     */
    const folders: string[] = [];
    for (let candidate = start; ; candidate = dirname(candidate,)) {
      folders.push(candidate,);
      if (dirname(candidate,) === candidate) return folders;
    }
  })();
}

/**
 The folder every Git read of a scan runs in: the top of the checkout the given
 folder stands in, or the folder itself where nothing above it marks a checkout.
 
 The folder is answered as it is when nothing above it is a checkout, so a scan in a
 folder that holds no repository still asks Git, and Git's own refusal is what the
 scan reports: a scan that cannot be made never reads as a clean branch.
 
 @param folder - the folder the scan was started in
 
 @returns the checkout's top, which Git is asked about, or that same folder

 @throws Error when a folder on the way up cannot be read at all, which is neither a
 checkout nor the way to one

 @example
 ```ts
 await folderGitReadsRunIn({ folder: '/work/tree/package/mvm/cli' });
 // '/work/tree'
 ```
 */
export async function folderGitReadsRunIn({
  folder,
}: {
  readonly folder: string;
},): Promise<string> {
  /**
   The folders to read, nearest first, with every `.` and `..` of the caller's own
   spelling resolved so each is compared with what it names.
   */
  const folders = foldersFrom(resolve(folder,),);
  /**
   Whether each folder marks a checkout, read in the same order.
   */
  const marked = await Promise.all(folders.map(async function marksACheckout(candidate,) {
    return await pathExists(join(
      candidate,
      CHECKOUT_MARKER,
    ),);
  },),);
  /**
   Where the nearest folder that marks a checkout stands, or -1 when none does.
   */
  const nearest = marked.indexOf(true,);
  if (nearest === (-1)) return folders[0] ?? resolve(folder,);
  return folders[nearest] ?? resolve(folder,);
}

//endregion Finding the top
