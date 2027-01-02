/**
 The shell lines that bring one checkout to a pushed commit, shared by the
 `run-commit` guest scripts and the refresh script of a kept machine.

 The checkout keeps the folders their own tool checks, removes every tracked
 change, untracked file and other ignored file the earlier run or command left,
 and answers failure after removing the checkout when Git does not stand at the
 asked commit.

 @module
 */

import { runCommitFetchLinesOf, } from './commit-fetch-retry.ts';
import { removeIgnoredFilesNoToolChecksLineOf, } from './remove-ignored-files-no-tool-checks.ts';

//region Lines

/**
 The shell lines that bring the checkout to the commit, from making the
 repository if none stands there through the check of `HEAD`.

 @param commit - quoted full commit hash

 @param dir - quoted folder of the checkout

 @param git - words that start Git for any folder, such as `git` or
 `git -c safe.directory=<dir>`

 @param url - quoted anonymous remote URL

 @param fetchLowSpeedLimitBytesPerSecond - bytes per second below which Git
 ends the HTTP transfer, the rented value when omitted

 @returns the shell lines, one per step

 @example
 ```ts
 runCommitCheckoutLinesOf({ commit: `'${'a'.repeat(40)}'`, dir: `'/root/work/repository'`, git: 'git', url: `'https://example.invalid/owner/repo.git'` });
 ```
 */
export function runCommitCheckoutLinesOf({
  commit,
  dir,
  fetchLowSpeedLimitBytesPerSecond,
  git,
  url,
}: {
  readonly commit: string;
  readonly dir: string;
  readonly fetchLowSpeedLimitBytesPerSecond?: number;
  readonly git: string;
  readonly url: string;
},): readonly string[] {
  return [
    `if ! test -d ${dir}/.git; then`,
    `  rm --recursive --force ${dir}`,
    `  mkdir --parents ${dir}`,
    `  ${git} -C ${dir} init --quiet`,
    'fi',
    `if ! ${git} -C ${dir} remote get-url origin > /dev/null 2>&1; then`,
    `  ${git} -C ${dir} remote add origin ${url}`,
    'else',
    `  ${git} -C ${dir} remote set-url origin ${url}`,
    'fi',
    `if test "$(${git} -C ${dir} rev-parse HEAD 2>/dev/null || true)" != ${commit}; then`,
    ...runCommitFetchLinesOf({
      commit,
      dir,
      git,
      ...((fetchLowSpeedLimitBytesPerSecond === undefined) ? {} : { lowSpeedLimitBytesPerSecond: fetchLowSpeedLimitBytesPerSecond, }),
    },),
    `  ${git} -C ${dir} checkout --quiet --force --detach ${commit}`,
    'fi',
    `${git} -C ${dir} reset --hard --quiet ${commit}`,
    `${git} -C ${dir} clean --force -d --quiet`,
    removeIgnoredFilesNoToolChecksLineOf({
      dir,
      git,
    },),
    `if test "$(${git} -C ${dir} rev-parse HEAD)" != ${commit}; then`,
    `  rm --recursive --force ${dir}`,
    '  exit 1',
    'fi',
  ];
}

//endregion Lines
