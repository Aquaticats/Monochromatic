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
import {
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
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
 The shortest length of a commit hash written in hexadecimal.
 */
const SHORTEST_COMMIT_TEXT_LENGTH = 40;

/**
 The longest length of a commit hash written in hexadecimal.
 */
const LONGEST_COMMIT_TEXT_LENGTH = 64;

/**
 The characters a commit hash written in hexadecimal holds.
 */
const HEXADECIMAL_CHARACTERS: ReadonlySet<string> = new Set<string>([
  '0',
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  'a',
  'b',
  'c',
  'd',
  'e',
  'f',
],);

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
 Reads a text file, or answers no text when the operating system refused the read.

 @param path - the file to read

 @returns its text, absent when it could not be read

 @example
 ```ts
 const { text } = await textOrNothingOf({ path: '/repo/.git/HEAD', });
 ```
 */
async function textOrNothingOf({ path, }: { readonly path: string },): Promise<{ readonly text?: string }> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    void caughtValueText(error,);
    return {};
  }
}

/**
 Reads the commit the main checkout's own Git files name, without starting a Git process.

 A checkout's `HEAD` names either a commit or the ref whose file, or line of `packed-refs`, holds the commit. A checkout whose files
 do not answer this way leaves no commit, and the caller asks Git instead.

 @param mainCheckout - the checkout whose commit is asked for

 @returns the commit its Git files name, or no commit when they do not answer simply

 @example
 ```ts
 const { head } = await headOfCheckoutFromItsGitFiles({ mainCheckout: '/repo', });
 ```
 */
/**
 Says whether a text is a commit hash written in hexadecimal.

 @param text - the text a Git file gave

 @returns whether the text is 40 to 64 hexadecimal characters, of either case

 @example
 ```ts
 const commit = isCommitText({ text: 'a'.repeat(40), });
 ```
 */
function isCommitText({ text, }: { readonly text: string }): boolean {
  /**
   The text in lower case, so both cases of a hexadecimal digit match.
   */
  const lower = text.toLowerCase();
  if (lower.length < SHORTEST_COMMIT_TEXT_LENGTH) {
    return false;
  }
  if (lower.length > LONGEST_COMMIT_TEXT_LENGTH) {
    return false;
  }
  for (const character of lower) {
    if (!HEXADECIMAL_CHARACTERS.has(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Reads the commit a Git directory's `HEAD` names, from its ref file or its `packed-refs` file.

 @param gitDirectory - the Git directory whose `HEAD` is read

 @returns the commit it names, or no commit when its files do not answer simply

 @example
 ```ts
 const { head } = await headOfGitDirectory({ gitDirectory: '/repo/.git', });
 ```
 */
async function headOfGitDirectory({ gitDirectory, }: { readonly gitDirectory: string },): Promise<CommitOfTheCheckout> {
  /**
   What the Git directory's `HEAD` holds.
   */
  const headText = await textOrNothingOf({ path: join(
    gitDirectory,
    'HEAD',
  ), },);
  const rawHead = headText.text;
  if (rawHead === undefined) {
    return {};
  }
  /**
   The trimmed `HEAD` line.
   */
  const shown = rawHead.trim();
  if (!shown.startsWith('ref:',)) {
    return isCommitText({ text: shown, }) ? { head: shown, } : {};
  }
  /**
   The ref name after `HEAD`'s `ref:` word.
   */
  const afterRef = shown.slice('ref:'.length,);
  /**
   The ref `HEAD` names, such as `refs/heads/main`.
   */
  const ref = afterRef.trim();
  if (!ref.startsWith('refs/',)) {
    return {};
  }
  /**
   The ref's own file, when it is a loose ref.
   */
  const loose = await textOrNothingOf({ path: join(
    gitDirectory,
    ref,
  ), },);
  const looseText = loose.text;
  if (looseText !== undefined) {
    /**
     The commit the loose ref names.
     */
    const commit = looseText.trim();
    return isCommitText({ text: commit, }) ? { head: commit, } : {};
  }
  /**
   The packed refs file, which holds a ref whose loose file is gone.
   */
  const packed = await textOrNothingOf({ path: join(
    gitDirectory,
    'packed-refs',
  ), },);
  const packedText = packed.text;
  if (packedText === undefined) {
    return {};
  }
  /**
   The lines of the packed refs file.
   */
  const packedLines = packedText.split('\n',);
  for (const line of packedLines) {
    if (line.startsWith('#',)) {
      continue;
    }
    /**
     The trimmed line of one packed ref.
     */
    const trimmedLine = line.trim();
    /**
     The fields of one packed ref line: the commit and the ref name.
     */
    const [commit, name,] = trimmedLine.split(' ',);
    if (name !== ref) {
      continue;
    }
    if (commit === undefined) {
      continue;
    }
    if (isCommitText({ text: commit, })) {
      return { head: commit, };
    }
  }
  return {};
}

export async function headOfCheckoutFromItsGitFiles({
  mainCheckout,
}: {
  readonly mainCheckout: string;
},): Promise<CommitOfTheCheckout> {
  /**
   The checkout's Git marker, which a plain checkout keeps as a folder and a linked worktree as a file naming its Git directory.
   */
  const marker = join(
    mainCheckout,
    '.git',
  );
  /**
   The text of the marker, which is no file for a plain checkout.
   */
  const markerText = await textOrNothingOf({ path: marker, },);
  const markerContent = markerText.text;
  if (markerContent === undefined) {
    return await headOfGitDirectory({ gitDirectory: marker, },);
  }
  /**
   The trimmed marker line.
   */
  const shownMarker = markerContent.trim();
  if (!shownMarker.startsWith('gitdir:',)) {
    return {};
  }
  /**
   The Git directory path after the marker's `gitdir:` word.
   */
  const afterGitdir = shownMarker.slice('gitdir:'.length,);
  return await headOfGitDirectory({ gitDirectory: resolve(
    mainCheckout,
    afterGitdir.trim(),
  ), },);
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
  return {
    changedPaths: answered.stdout
      .split('\n',)
      .filter(function holdsSomething(line: string,): boolean {
        return line.trim()
          .length
          > 0;
      },)
      .length,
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
