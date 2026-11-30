/**
 The folder a scan's Git reads run in, found without asking Git: the nearest folder
 up from the one the scan was started in that holds `.git`, which is a folder in the
 main checkout and a file in a linked worktree.

 Every case makes its own folder under the test harness's scratch root, which is
 outside every checkout, and removes it when its scope ends: a case that walked up
 from inside this worktree would answer this worktree and prove nothing.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { folderGitReadsRunIn, } from '../dist/final/node/index.mjs';

//region The folders these cases read

/**
 One folder under the scratch root, and the way that removes it.
 */
type ScratchFolder = {
  /**
   The folder's own path.
   */
  readonly path: string;
};

/**
 Makes a folder under the scratch root that has nothing above it but the scratch
 root, which holds no checkout.
 
 @param name - what the folder is for, which its own name says
 
 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using folder = await scratchFolder('a-checkout-below-three-folders');
 ```
 */
async function scratchFolder(name: string,): Promise<ScratchFolder & AsyncDisposable> {
  /**
   The folder's own path, fresh and empty.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    `folder-git-reads-run-in-${name}-`,
  ),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion The folders these cases read

await describe({
  name: folderGitReadsRunIn.name,
  children: [
    //region A checkout marked by a folder

    it({
      name: 'answers the folder holding .git when the scan was started three folders below it',
      fn: async () => {
        await using checkout = await scratchFolder('a-main-checkout',);
        /**
         The folders between the checkout's top and the package folder a task runs
         in, which is where this repository's own folders put one.
         */
        const packageFolder = join(
          checkout.path,
          'package',
          'mvm',
          'cli',
        );
        await mkdir(
          join(
            checkout.path,
            '.git',
          ),
          { recursive: true, },
        );
        await mkdir(
          packageFolder,
          { recursive: true, },
        );
        expect(await folderGitReadsRunIn({ folder: packageFolder, },),).toBe(checkout.path,);
      },
    },),

    it({
      name: 'answers the checkout itself when it is started at the top',
      fn: async () => {
        await using checkout = await scratchFolder('started-at-the-top',);
        await mkdir(
          join(
            checkout.path,
            '.git',
          ),
          { recursive: true, },
        );
        expect(await folderGitReadsRunIn({ folder: checkout.path, },),).toBe(checkout.path,);
      },
    },),

    //endregion A checkout marked by a folder

    //region A worktree, which marks itself with a file

    it({
      name: 'answers the top of the worktree when its .git is a file naming a Git directory elsewhere',
      fn: async () => {
        await using worktree = await scratchFolder('a-linked-worktree',);
        /**
         The folder below the worktree's top that a package task runs in.
         */
        const packageFolder = join(
          worktree.path,
          'package',
          'mvm',
          'cli',
        );
        // A linked worktree marks itself with a file that names the Git directory it
        // was given; the file's own content is not read to find the top.
        await writeFile(
          join(
            worktree.path,
            '.git',
          ),
          `gitdir: ${join(worktree.path, 'a-git-directory-elsewhere',)}\n`,
        );
        await mkdir(
          packageFolder,
          { recursive: true, },
        );
        expect(await folderGitReadsRunIn({ folder: packageFolder, },),).toBe(worktree.path,);
      },
    },),

    it({
      name: 'answers the nearest checkout when one folder stands inside another, so a worktree is never read as the checkout it was made from',
      fn: async () => {
        await using outer = await scratchFolder('the-checkout-a-worktree-came-from',);
        /**
         The worktree's own folder, inside the checkout that made it, exactly as this
         repository's worktrees stand under `.claude/worktrees/`.
         */
        const worktree = join(
          outer.path,
          'worktrees',
          'a-round',
        );
        /**
         The folder below the worktree's top that the round's package task runs in.
         */
        const packageFolder = join(
          worktree,
          'package',
          'mvm',
          'cli',
        );
        await mkdir(
          join(
            outer.path,
            '.git',
          ),
          { recursive: true, },
        );
        await mkdir(
          packageFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            worktree,
            '.git',
          ),
          `gitdir: ${join(outer.path, '.git', 'worktrees', 'a-round',)}\n`,
        );
        expect(await folderGitReadsRunIn({ folder: packageFolder, },),).toBe(worktree,);
      },
    },),

    //endregion A worktree, which marks itself with a file

    //region A folder no checkout holds

    it({
      name: 'answers the folder itself where nothing above it marks a checkout, so Git reports its own refusal',
      fn: async () => {
        await using folder = await scratchFolder('no-checkout-anywhere-above',);
        /**
         A folder below it, which no `.git` above marks.
         */
        const below = join(
          folder.path,
          'a',
          'b',
        );
        await mkdir(
          below,
          { recursive: true, },
        );
        expect(await folderGitReadsRunIn({ folder: below, },),).toBe(below,);
      },
    },),

    it({
      name: 'resolves the caller\'s own spelling of the folder, so one folder is compared with what it names',
      fn: async () => {
        await using checkout = await scratchFolder('a-spelled-out-path',);
        await mkdir(
          join(
            checkout.path,
            '.git',
          ),
          { recursive: true, },
        );
        await mkdir(
          join(
            checkout.path,
            'package',
          ),
          { recursive: true, },
        );
        expect(await folderGitReadsRunIn({
          folder: join(
            checkout.path,
            'package',
            '..',
            'package',
            '.',
          ),
        },),).toBe(checkout.path,);
      },
    },),

    //endregion A folder no checkout holds
  ],
},);
