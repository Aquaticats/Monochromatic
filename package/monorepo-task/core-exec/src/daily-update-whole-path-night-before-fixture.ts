/**
 What the night before left in the whole-path run's repository: the update's commit over older versions, and the record
 of GitHub's checks that waits for its result.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  GITHUB_CHECK_IDS,
  GITHUB_CHECKS_STATE_PATH,
} from '../dist/final/node/testing.mjs';
import { run, } from './daily-update-whole-path-programs-fixture.ts';
import {
  put,
  runGitStep,
} from './daily-update-whole-path-repository-fixture.ts';
import { CARGO_LOCK, } from './daily-update-whole-path-scripts-fixture.ts';

/**
 One file with its text.
 */
type FileWithText = {
  /**
   Repository-relative path.
   */
  readonly path: string;
  /**
   Its text.
   */
  readonly text: string;
};

/**
 The files the night before moved, with what they held before it.
 */
const MOVED: readonly FileWithText[] = [
  {
    path: 'chromapm.lock.json',
    text: '{"tools":{"rust":{"version":"nightly-0"}}}\n',
  },
  {
    path: 'package/a/broken-crate/Cargo.lock',
    text: CARGO_LOCK.replace(
      '5.19.0',
      '5.18.0',
    ),
  },
];

/**
 Writes and commits one version of the moved files.

 @param root - absolute path of the repository

 @param environment - process environment for `git`

 @param files - the files with their text

 @param message - the commit's subject

 @returns the commit

 @throws Error when a `git` step fails

 @example
 ```ts
 await commitFiles({ root: '/r', environment, files: [], message: 'm', },);
 ```
 */
async function commitFiles({
  root,
  environment,
  files,
  message,
}: {
  readonly root: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly files: readonly FileWithText[];
  readonly message: string;
},): Promise<string> {
  await Promise.all(files.map(async function writes(file: FileWithText,) {
    await put({
      path: join(
        root,
        file.path,
      ),
      content: file.text,
    },);
  },),);
  await runGitStep({
    args: [
      'commit',
      '--quiet',
      '--message',
      message,
      '--',
      ...files.map(function pathOf(file: FileWithText,): string {
        return file.path;
      },),
    ],
    root,
    environment,
  },);
  /**
   What `git` says the commit is.
   */
  const { stdout, } = await run({
    program: standingGitProgram,
    args: [
      'rev-parse',
      'HEAD',
    ],
    directory: root,
    environment: {
      ...environment,
      ...fixtureGitEnvironment(),
    },
  },);
  return stdout.trim();
}

/**
 Commits what the night before's update moved, after holding the older versions in a commit of their own, and writes the
 record that night left: one crate already red, and its commit waiting for every check.

 @param root - absolute path of the repository, laid out

 @param environment - process environment for `git`

 @returns the commit of the night before's update

 @throws Error when a `git` step fails

 @example
 ```ts
 const checked = await layOutNightBefore({ root: '/r', environment, },);
 ```
 */
export async function layOutNightBefore({
  root,
  environment,
}: {
  readonly root: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<string> {
  /**
   What the moved files hold now.
   */
  const current = await Promise.all(MOVED.map(async function textOf(file: FileWithText,): Promise<FileWithText> {
    return {
      path: file.path,
      text: await readFile(
        join(
          root,
          file.path,
        ),
        'utf8',
      ),
    };
  },),);
  /**
   The commit the night before started from.
   */
  const before = await commitFiles({
    root,
    environment,
    files: MOVED,
    message: 'fixture: older versions',
  },);
  /**
   The commit of that night's update.
   */
  const commit = await commitFiles({
    root,
    environment,
    files: current,
    message: 'fixture: the update of the night before',
  },);
  /**
   What each check waits for.
   */
  const waits = {
    before,
    commits: [commit,],
  };
  await put({
    path: join(
      root,
      GITHUB_CHECKS_STATE_PATH,
    ),
    content: `${JSON.stringify(
      {
        redPackages: {
          'oxlint-packages': [],
          'package-tests': [],
          'rust-lint': ['package/c/red-crate',],
        },
        awaiting: Object.fromEntries(GITHUB_CHECK_IDS.map(function waiting(check,) {
          return [
            check,
            waits,
          ] as const;
        },),),
      },
      undefined,
      2,
    )}\n`,
  },);
  return commit;
}
