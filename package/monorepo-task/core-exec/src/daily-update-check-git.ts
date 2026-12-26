/**
 The daily update's Git reads of changed paths, used by the plugin-bundle step and its report.

 @module
 */

import { pathsOfNullSeparatedListing, } from './ci-push-checks-plugin-bundles-git.ts';
import { git, } from './daily-update-effects.ts';

/**
 Whether a path is a lock file whose movement can change what a committed plugin bundle holds.

 @param path - repository-relative path

 @returns whether it is one of the root lock files a plugin build reads

 @example
 ```ts
 isPluginBundleLockFile('pnpm-lock.yaml'); // true
 ```
 */
export function isPluginBundleLockFile(path: string,): boolean {
  return (path === 'pnpm-lock.yaml') || (path === 'chromapm.lock.json')
    || (path === 'browserslist-data.lock.json');
}

/**
 Reads the repository-relative paths two commits differ in.

 @param repository - absolute repository path

 @param from - older commit

 @param to - newer commit

 @returns changed paths, each once

 @throws Error when Git fails

 @example
 ```ts
 await changedPathsBetweenCommits({ repository: '/r', from: 'a', to: 'b', },);
 ```
 */
export async function changedPathsBetweenCommits({
  repository,
  from,
  to,
}: {
  readonly repository: string;
  readonly from: string;
  readonly to: string;
},): Promise<readonly string[]> {
  if (from === to) return [];
  try {
    return pathsOfNullSeparatedListing({
      text: await git({
        repository,
        args: [
          'diff',
          '--name-only',
          '--no-renames',
          '-z',
          from,
          to,
          '--',
        ],
      },),
    },);
  }
  catch (error) {
    throw new Error(
      `git diff ${from} ${to} failed: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Reads the repository-relative paths one commit changed against its parent.

 @param repository - absolute repository path

 @param commit - commit to read

 @returns changed paths, each once

 @throws Error when Git fails

 @example
 ```ts
 await changedPathsOfOneCommit({ repository: '/r', commit: 'abc', },);
 ```
 */
export async function changedPathsOfOneCommit({
  repository,
  commit,
}: {
  readonly repository: string;
  readonly commit: string;
},): Promise<readonly string[]> {
  try {
    return pathsOfNullSeparatedListing({
      text: await git({
        repository,
        args: [
          'diff-tree',
          '--root',
          '--no-commit-id',
          '--name-only',
          '-r',
          '-z',
          '--no-renames',
          commit,
          '--',
        ],
      },),
    },);
  }
  catch (error) {
    throw new Error(
      `git diff-tree ${commit} failed: ${String(error,)}`,
      { cause: error, },
    );
  }
}
