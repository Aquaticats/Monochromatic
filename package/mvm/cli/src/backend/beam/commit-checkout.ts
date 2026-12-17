/**
 The guest script a Beam run executes: check out one pushed commit, prepare
 the toolchain and run the caller's command line in that checkout.

 The tree keeps its ignored files between runs on the run's volume, so a later
 run reuses its dependency and build folders; tracked changes and untracked
 non-ignored files are reset so every run starts from exactly the pushed
 commit. Named result files are copied to the volume before the script ends,
 so the machine can be destroyed before they reach the host.

 @module
 */

import { dirname, } from 'node:path';

import { shellLineFromWords, } from '../../exec-shell.ts';
import type { CommitSource, } from './commit-source.ts';

//region Constants

/**
 Folder inside a Beam machine the checkout lives in.
 */
export const RUN_COMMIT_REPOSITORY_DIR = '/root/mvm-run-commit/repository';

/**
 Folder inside the run's volume where named result files wait for the host to
 copy them out.
 */
export const RUN_COMMIT_RESULTS_DIRECTORY = '/root/.mvm/results';

//endregion Constants

//region Script

/**
 One word quoted so a POSIX shell reads it back as that word alone.
 
 @param word - one shell word
 
 @returns the quoted word

 @example
 ```ts
 posixQuotedWord(`it's`); // => `'it'\\''s'`
 ```
 */
function posixQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The guest script that checks out the commit and runs the command line.
 
 @param preparation - shell lines that prepare the toolchain before the command
 
 @param resultFiles - guest files to copy to the volume before the script ends
 
 @param source - commit hash and anonymous remote URL
 
 @param words - caller's command words
 
 @param repositoryDir - folder inside the machine holding the checkout
 
 @returns the script, one line per step

 @example
 ```ts
 runCommitScriptOf({ source, words: ['uname', '-a'], repositoryDir: '/root/work/repository' });
 ```
 */
export function runCommitScriptOf({
  preparation = [],
  resultFiles = [],
  source,
  words,
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
}: {
  readonly preparation?: readonly string[];
  readonly resultFiles?: readonly string[];
  readonly source: CommitSource;
  readonly words: readonly string[];
  readonly repositoryDir?: string;
},): string {
  if (words.length === 0)
    throw new Error('run-commit needs a command line after --',);
  /**
   Quoted repository folder.
   */
  const dir = posixQuotedWord(repositoryDir,);
  /**
   Quoted lock file path beside the repository, held with flock while the checkout and command run.
   */
  const lockPath = posixQuotedWord(`${repositoryDir}.lock`,);
  /**
   Quoted parent folder of the checkout, which exists before the lock file is opened.
   */
  const lockDirectory = posixQuotedWord(dirname(repositoryDir,),);
  /**
   Quoted full commit hash.
   */
  const commit = posixQuotedWord(source.commit,);
  /**
   Quoted anonymous remote URL.
   */
  const url = posixQuotedWord(source.remoteUrl,);
  /**
   The command line the guest's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Lines that copy each named result file to the results folder on the volume.
   */
  const resultLines = resultFiles.flatMap(function resultLines(
    path: string,
    index: number,
  ): string[] {
    /**
     The file's path inside the guest, relative to the checkout when not absolute.
     */
    const guestPath = path.startsWith('/',)
      ? path
      : `${repositoryDir}/${path}`;
    /**
     Quoted guest path.
     */
    const quotedPath = posixQuotedWord(guestPath,);
    return [
      `if test -f ${quotedPath}; then`,
      `  cp -- ${quotedPath} ${RUN_COMMIT_RESULTS_DIRECTORY}/${String(index,)}`,
      'fi',
    ];
  },);
  return [
    'set -eu',
    `mkdir --parents ${lockDirectory}`,
    `rm --recursive --force ${RUN_COMMIT_RESULTS_DIRECTORY}`,
    `exec 9>${lockPath}`,
    'if ! flock --nonblock 9; then',
    `  printf '%s\\n' 'mvm run-commit: another command is running in this checkout; wait for it to finish, or run this command with another --name' >&2`,
    '  exit 75',
    'fi',
    `export GIT_ASKPASS=${posixQuotedWord('',)}`,
    'export GIT_TERMINAL_PROMPT=0',
    'export GIT_CONFIG_GLOBAL=/dev/null',
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_LFS_SKIP_SMUDGE=1',
    `if ! test -d ${dir}/.git; then`,
    `  rm --recursive --force ${dir}`,
    `  mkdir --parents ${dir}`,
    `  git -C ${dir} init --quiet`,
    'fi',
    `if ! git -C ${dir} remote get-url origin > /dev/null 2>&1; then`,
    `  git -C ${dir} remote add origin ${url}`,
    'else',
    `  git -C ${dir} remote set-url origin ${url}`,
    'fi',
    `if test "$(git -C ${dir} rev-parse HEAD 2>/dev/null || true)" != ${commit}; then`,
    `  git -C ${dir} fetch --quiet --depth=1 origin ${commit}`,
    `  git -C ${dir} checkout --quiet --force --detach ${commit}`,
    'fi',
    `git -C ${dir} reset --hard --quiet ${commit}`,
    `git -C ${dir} clean --force -d --quiet`,
    `if test "$(git -C ${dir} rev-parse HEAD)" != ${commit}; then`,
    `  rm --recursive --force ${dir}`,
    '  exit 1',
    'fi',
    `cd ${dir}`,
    ...preparation,
    'set +e',
    commandLine,
    'mvm_command_status=$?',
    'set -e',
    `mkdir --parents ${RUN_COMMIT_RESULTS_DIRECTORY}`,
    ...resultLines,
    'exit "$mvm_command_status"',
    '',
  ].join('\n',);
}

//endregion Script
