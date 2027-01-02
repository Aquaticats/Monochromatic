/**
 What the main checkout says about itself before a refresh decides anything: the commit it stands at, the paths a bundle is made from
 that a commit changed, the changes its working tree holds that no commit covers, and whether its installed dependencies are the ones
 its lock file names.

 Every one of these answers can fail, and a failure is an answer here and not an exception: a start must never be refused by this work
 (`./bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`, "Every state the refresh cannot mend ends in one line").

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  INSTALLED_LOCK_FILE_PARTS,
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
} from './built-files-of-the-pi-plugins.ts';
import type { RunCommand, } from './run-command.ts';

//region Constants

/**
 How many bytes of a refused git call's complaint a line keeps, which is enough for the first thing git said.
 */
const COMPLAINT_CHARACTERS = 240;

/**
 The code the operating system answers a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Columns `git status --porcelain` puts before a path: two letters for its state and a space.
 */
const STATE_COLUMNS = 3;

/**
 The paths, below the checkout, whose changes make a build of this repository read code no commit holds: every source a bundle is
 inlined from is a package, which sits below `package/`, and the two root files decide which workspace and which third-party versions
 produce it.
 */
const PATHS_A_BUNDLE_IS_MADE_FROM: readonly string[] = [
  'package',
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
];

//endregion Constants

//region What the checkout says

/**
 The commit a checkout stands at, or why git named none.
 */
export type CommitOfTheCheckout = {
  /**
   The commit, absent when git named none.
   */
  readonly head?: string;

  /**
   What git said when it named no commit, absent when it named one.
   */
  readonly problem?: string;
};

/**
 How many paths a checkout's working tree holds changes for, or why git did not answer.
 */
export type ChangesInTheWorkingTree = {
  /**
   How many paths the checkout reports as changed, absent when git did not answer.
   */
  readonly changedPaths?: number;

  /**
   Those paths below the checkout, both the old and the new one of a file that was moved, absent when git did not answer. A folder
   Git does not track yet is one path that ends with a slash.
   */
  readonly paths?: readonly string[];

  /**
   What git said when it did not answer, absent when it did.
   */
  readonly problem?: string;
};

/**
 What a file the refresh compares holds, or nothing when it is not there.
 */
export type TextOfAFile = {
  /**
   What the file holds, absent when the operating system says it is not there.
   */
  readonly text?: string;
};

/**
 The first thing a refused command said, cut to the bytes a line keeps.

 @param answered - what the command answered

 @returns what a reader needs of why it refused

 @example
 ```ts
 const reason = complaintOf({ answered, },);
 ```
 */
export function complaintOf({ answered, }: {
  readonly answered: {
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  };
},): string {
  /**
   The first line of either stream that holds anything, which is where git puts the reason.
   */
  const first = `${answered.stderr}\n${answered.stdout}`
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function holdsSomething(line: string,): boolean {
      return line.length > 0;
    },);
  return (first ?? `git exited with status ${String(answered.status,)}`).slice(
    0,
    COMPLAINT_CHARACTERS,
  );
}

/**
 The commit the main checkout stands at.

 @param run - how a command is run

 @param mainCheckout - the checkout whose commit is asked for

 @returns the commit, or why git named none

 @example
 ```ts
 const { head } = await headOf({ run, mainCheckout: '/repo', },);
 ```
 */
export async function headOf({
  run,
  mainCheckout,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
},): Promise<CommitOfTheCheckout> {
  /**
   What git answered.
   */
  const answered = await run({
    command: 'git',
    words: [
      'rev-parse',
      'HEAD',
    ],
    folder: mainCheckout,
  },);
  /**
   The commit it named, which is the whole of what is wanted.
   */
  const head = answered.stdout
    .trim();
  if ((answered.status === 0) && (head.length > 0)) {
    return { head, };
  }
  return { problem: complaintOf({ answered, },), };
}

/**
 The paths below the checkout that a commit changed since the commit a refresh recorded, or nothing when the comparison cannot say.

 A record that names no commit, and a git call that did not answer, leave the caller no list of changed paths: every source a bundle
 is made from may have moved, so the caller treats every plugin as stale. A comparison that answered with no path says that none of
 those sources moved, which lets a plugin whose inputs did not change keep its built file.

 @param run - how a command is run

 @param mainCheckout - the checkout whose commits are compared

 @param recorded - what the checkout's record said, which holds no commit when the folder holds no record

 @param to - the commit the checkout stands at now

 @returns the changed paths below the checkout, absent when the comparison could not be made

 @example
 ```ts
 const { paths: changed } = await changedBundleSourcePaths({ run, mainCheckout: '/repo', recorded, to: 'cafef00d', },);
 ```
 */
export async function changedBundleSourcePaths({
  run,
  mainCheckout,
  recorded,
  to,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
  readonly recorded: { readonly stamp?: { readonly head: string } };
  readonly to: string;
},): Promise<{ readonly paths?: readonly string[] }> {
  /**
   The commit the last refresh brought the built files to, when there is a record of one.
   */
  const from = recorded.stamp
    ?.head;
  if (from === undefined) {
    return {};
  }
  /**
   What git answered about the two commits.
   */
  const answered = await run({
    command: 'git',
    words: [
      'diff',
      '--name-only',
      from,
      to,
      '--',
      ...PATHS_A_BUNDLE_IS_MADE_FROM,
    ],
    folder: mainCheckout,
  },);
  if (answered.status !== 0) {
    return {};
  }
  return {
    paths: answered.stdout
      .split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .filter(function holdsSomething(line: string,): boolean {
        return line.length > 0;
      },),
  };
}

/**
 Says whether a commit changed any source a bundle of this repository is made from.

 The paths are the packages, because every source a bundle inlines is under one of them, and the two files that decide which workspace
 and which bundler produce it: a newer bundler alone changes the bytes of every bundle while no source moved, which is how five
 plugins' built files changed on 2026-11-30 with no file of their own newer than the file Pi loaded
 (`../../doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).

 @param run - how a command is run

 @param mainCheckout - the checkout whose commits are compared

 @param recorded - what the checkout's record said, which holds no commit when the folder holds no record

 @param to - the commit the checkout stands at now

 @returns whether anything a bundle is made from changed, which a comparison that cannot be made answers yes to

 @example
 ```ts
 const moved = await bundleSourcesChanged({ run, mainCheckout: '/repo', recorded, to: 'cafef00d', },);
 ```
 */
export async function bundleSourcesChanged({
  run,
  mainCheckout,
  recorded,
  to,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
  readonly recorded: { readonly stamp?: { readonly head: string } };
  readonly to: string;
},): Promise<boolean> {
  /**
   The changed paths below the checkout, absent when the comparison could not be made.
   */
  const { paths: changed, } = await changedBundleSourcePaths({
    run,
    mainCheckout,
    recorded,
    to,
  },);
  return (changed === undefined) || (changed.length > 0);
}

/**
 How many paths the checkout's working tree holds changes for under the folders a bundle is made from, which a build would put into the
 files every Pi on the machine loads.

 A build reads the working tree and not the commit, so uncommitted source in the main checkout reaches every bundle the next refresh
 makes while the record says the files are the commit's. This counts them instead, and a start that finds any does not build.

 @param run - how a command is run

 @param mainCheckout - the checkout whose working tree is read

 @param paths - the paths below the checkout the changes are counted under, whose shipped value is every path a bundle of this
 repository is made from; a caller that builds one package asks about the paths that build reads and no others, because the main
 checkout of this repository usually holds another session's changes somewhere under `package/`

 @returns how many paths the checkout reports as changed, or why it did not answer

 @example
 ```ts
 const { changedPaths } = await workingTreeChangesIn({ run, mainCheckout: '/repo', },);
 ```
 */
export async function workingTreeChangesIn({
  run,
  mainCheckout,
  paths = PATHS_A_BUNDLE_IS_MADE_FROM,
}: {
  readonly run: RunCommand;
  readonly mainCheckout: string;
  readonly paths?: readonly string[];
},): Promise<ChangesInTheWorkingTree> {
  /**
   What git answered about the working tree.
   */
  const answered = await run({
    command: 'git',
    words: [
      'status',
      '--porcelain',
      '--',
      ...paths,
    ],
    folder: mainCheckout,
  },);
  if (answered.status !== 0) {
    return { problem: complaintOf({ answered, },), };
  }
  /**
   One line for each changed path.
   */
  const lines = answered.stdout
    .split('\n',)
    .filter(function holdsSomething(line: string,): boolean {
      return line.trim()
        .length
        > 0;
    },);
  return {
    changedPaths: lines.length,
    paths: lines.flatMap(function pathsOf(line: string,): readonly string[] {
      return line.slice(STATE_COLUMNS,)
        .split(' -> ',)
        .map(function withoutQuotes(path: string,): string {
          return path.replaceAll(
            '"',
            '',
          );
        },);
    },),
  };
}

/**
 Reads a file the refresh compares, answering nothing when it is not there.

 @param path - the file to read

 @returns what it holds, or nothing when the operating system says it is not there

 @throws whatever a reader answers that is neither the text nor a path that is not there, which the caller reports as a stop

 @example
 ```ts
 const { text } = await textIfThere({ path: '/repo/pnpm-lock.yaml', },);
 ```
 */
export async function textIfThere({ path, }: { readonly path: string },): Promise<TextOfAFile> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return {};
  }
}

/**
 Says whether the dependencies installed in a checkout were installed from the lock file the checkout holds.

 pnpm writes the lock file it installed into `node_modules/.pnpm/lock.yaml`, so the two files differing is the state a merge that moved
 the lock and landed before the install leaves: a build then reads the previous install's versions and records the new commit as
 current, and nothing after the install builds again.

 @param mainCheckout - the checkout whose install and lock are compared

 @returns whether they differ, which a checkout holding no install at all answers no to because nothing was installed from anything

 @throws whatever reading either file answers other than a path that is not there, which the caller reports as a stop

 @example
 ```ts
 const differs = await installDiffersFromTheLock({ mainCheckout: '/repo', },);
 ```
 */
export async function installDiffersFromTheLock({ mainCheckout, }: { readonly mainCheckout: string },): Promise<boolean> {
  /**
   The lock file the checkout holds.
   */
  const checkedOut = await textIfThere({ path: join(
    mainCheckout,
    LOCK_FILE_NAME,
  ), },);
  /**
   The lock file pnpm last installed from.
   */
  const installed = await textIfThere({ path: join(
    mainCheckout,
    ...INSTALLED_LOCK_FILE_PARTS,
  ), },);
  if ((checkedOut.text === undefined) || (installed.text === undefined)) {
    return false;
  }
  return checkedOut.text !== installed.text;
}

//endregion What the checkout says
