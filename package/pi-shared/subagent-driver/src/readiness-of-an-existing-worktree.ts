/**
 Whether a worktree a launch finds already standing at a run's path may be worked in: the path must be a linked worktree of the
 intended checkout, registered there on the requested branch, with a checkout present, and its `.git` entry must be an ordinary
 file so no Git command is ever run inside a copied `.git` directory.

 The checks are ordinary Git questions asked in the checkout and, only after the path is proved to be a linked worktree registered
 with that checkout, in the worktree. No worktree is added, removed or changed here, and a dirty worktree is welcome: the checks
 prove identity and a checkout, never cleanliness.

 @module
 */

import {
  lstat,
  readdir,
  realpath,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { worktreesIn, } from './finished-worktrees.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The name of the marker every checkout holds, which is a file in a linked worktree.
 */
const GIT_MARKER = '.git';

/**
 One Git question this reader asks, which the package's Git runner answers.

 The shape is written here rather than imported from the worktree module so this file and that module import no values from each
 other.
 */
export type WorktreeQuestion = (request: {
  readonly words: readonly string[];
  readonly folder: string;
}) => Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly problem?: string;
}>;

/**
 A worktree proved ready for its launch.
 */
type ReadyExistingWorktree = {
  readonly ready: true;
};

/**
 A worktree this launch cannot prove ready, and the one problem that kept it from being proved.
 */
type UnreadyExistingWorktree = {
  readonly ready: false;

  /**
   What Git or the file system showed instead of a ready worktree, for the refusal's line.
   */
  readonly problem: string;
};

/**
 What readiness of an existing worktree came to: ready, or the one problem that kept it from being proved ready.
 */
export type ExistingWorktreeReadiness = ReadyExistingWorktree | UnreadyExistingWorktree;

/**
 Every spelling of one path this reader compares another with: the path as given, made absolute, and the path the file system
 resolves it to when it exists.

 @param path - the path to spell

 @returns the spellings

 @example
 ```ts
 const spellings = await spellingsOfPath('/repo/.claude/worktrees/pi-a');
 ```
 */
async function spellingsOfPath(path: string,): Promise<ReadonlySet<string>> {
  /**
   The spelling as given, made absolute.
   */
  const given = resolve(path,);
  /**
   The spellings found so far.
   */
  const spellings = new Set([given,],);
  try {
    spellings.add(await realpath(given,),);
  }
  catch (error) {
    // A path whose own spelling cannot be resolved keeps the spelling it was given, which is the one an answer may name.
    errorCodeOf(error,);
  }
  return spellings;
}

/**
 Says whether one path has a spelling in common with another.

 @param left - the first path's spellings

 @param right - the second path's spellings

 @returns whether they name the same path
 */
function spellingsMeet({
  left,
  right,
}: {
  readonly left: ReadonlySet<string>;
  readonly right: ReadonlySet<string>;
},): boolean {
  for (const spelling of left) {
    if (right.has(spelling,)) {
      return true;
    }
  }
  return false;
}

/**
 The words of a Git answer that did not give the one path expected.

 @param answered - what Git answered

 @returns what a reader can act on
 */
function answerTextOf(answered: {
  readonly status: number;
  readonly stderr: string;
  readonly problem?: string;
},): string {
  /**
   What Git complained about, when it complained.
   */
  const complaint = (answered.problem ?? answered.stderr).trim();
  return (complaint === '')
    ? `answered ${String(answered.status,)} and said nothing`
    : `answered ${String(answered.status,)}: ${complaint}`;
}

/**
 What one path question answered: the path, or the problem that kept it from naming one.
 */
type OnePathReading = {
  readonly path?: string;
  readonly problem?: string;
};

/**
 Reads the one path a Git question answered, or the problem that kept it from naming one.

 @param answered - what Git answered

 @param what - the path the question named

 @returns the path, or the problem
 */
function onePathOf({
  answered,
  what,
}: {
  readonly answered: {
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
    readonly problem?: string;
  };
  readonly what: string;
}): OnePathReading {
  if (answered.status !== 0) {
    return {
      problem: `git could not name ${what} (${answerTextOf(answered,)})`,
    };
  }
  /**
   The path as Git printed it, without the record terminator around it.
   */
  const path = answered.stdout
    .trim();
  if (path === '') {
    return {
      problem: `git named no ${what}`,
    };
  }
  return {
    path,
  };
}

/**
 Reads whether a worktree standing at the path is ready for a launch: its `.git` is an ordinary file, the intended checkout has it
 registered on the branch, its Git answers agree with that checkout, it is on the branch, and a checkout is present.

 @param git - how one Git question is asked

 @param checkoutFolder - the checkout the worktree must belong to

 @param worktree - the path the worktree stands at

 @param branch - the branch the run asked for

 @returns ready, or the problem that kept it from being proved ready

 @example
 ```ts
 const readiness = await readinessOfExistingWorktree({ git, checkoutFolder: '/repo', worktree: '/repo/.claude/worktrees/pi-a', branch: 'feat/a', });
 ```
 */
export async function readinessOfExistingWorktree({
  git,
  checkoutFolder,
  worktree,
  branch,
}: {
  readonly git: WorktreeQuestion;
  readonly checkoutFolder: string;
  readonly worktree: string;
  readonly branch: string;
}): Promise<ExistingWorktreeReadiness> {
  /**
   The marker of the worktree, whose kind is read before any Git question runs inside it.
   */
  const marker = join(
    worktree,
    GIT_MARKER,
  );
  try {
    /**
     The marker's own metadata, which is not followed through a symbolic link.
     */
    const metadata = await lstat(marker,);
    if (!metadata.isFile()) {
      /**
       What the marker is instead of the ordinary file a linked worktree holds.
       */
      const kind = metadata.isDirectory() ? 'a directory' : 'not an ordinary file';
      return {
        ready: false,
        problem: `${marker} is ${kind}, not the pointer file of a linked worktree, so no Git command was run inside it`,
      };
    }
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {
        ready: false,
        problem: `${marker} is not there`,
      };
    }
    return {
      ready: false,
      problem: `${marker} could not be examined (${String(error,)})`,
    };
  }
  /**
   The spellings of the worktree path.
   */
  const worktreeSpellings = await spellingsOfPath(worktree,);
  /**
   The intended checkout's common Git directory.
   */
  const checkoutCommon = await git({
    folder: checkoutFolder,
    words: [
      'rev-parse',
      '--path-format=absolute',
      '--git-common-dir',
    ],
  },);
  /**
   The path of the intended checkout's common Git directory, or the problem naming it.
   */
  const checkoutCommonPath = onePathOf({
    answered: checkoutCommon,
    what: `the common Git directory of ${checkoutFolder}`,
  },);
  if (checkoutCommonPath.path === undefined) {
    return {
      ready: false,
      problem: checkoutCommonPath.problem ?? 'the intended checkout named no common Git directory',
    };
  }
  /**
   The worktrees the intended checkout lists as registered.
   */
  const listed = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'list',
      '--porcelain',
    ],
  },);
  if (listed.status !== 0) {
    return {
      ready: false,
      problem: `git could not list the worktrees of ${checkoutFolder} (${answerTextOf(listed,)})`,
    };
  }
  /**
   Every registered worktree the listing names.
   */
  const listedWorktrees = worktreesIn({ shown: listed.stdout, },);
  /**
   The registered entries whose path is this worktree.
   */
  const matchingEntries = listedWorktrees.filter(function namesThisPath(entry,) {
    return worktreeSpellings.has(resolve(entry.path,),);
  },);
  if (matchingEntries.length === 0) {
    return {
      ready: false,
      problem: `${worktree} is not registered among the worktrees of ${checkoutFolder}`,
    };
  }
  /**
   The entry that puts this path on the branch the run asked for.
   */
  const entryOnBranch = matchingEntries.find(function isOnBranch(entry,) {
    return entry.branch === branch;
  },);
  if (entryOnBranch === undefined) {
    /**
     The first registered entry for this path, which names the branch it stands on instead.
     */
    const [firstMatching,] = matchingEntries;
    /**
     The branch the registered entry shows instead.
     */
    const actualBranch = (firstMatching === undefined) ? '' : firstMatching.branch;
    return {
      ready: false,
      problem: `${worktree} is registered on ${actualBranch === '' ? 'no branch' : `branch ${actualBranch}`}, not ${branch}`,
    };
  }
  /**
   The common Git directory Git names when asked inside the worktree, which is safe now its marker is an ordinary file.
   */
  const worktreeCommon = await git({
    folder: worktree,
    words: [
      'rev-parse',
      '--path-format=absolute',
      '--git-common-dir',
    ],
  },);
  /**
   The worktree's common Git directory, or the problem naming it.
   */
  const worktreeCommonPath = onePathOf({
    answered: worktreeCommon,
    what: `the common Git directory of ${worktree}`,
  },);
  if (worktreeCommonPath.path === undefined) {
    return {
      ready: false,
      problem: worktreeCommonPath.problem ?? `the worktree ${worktree} named no common Git directory`,
    };
  }
  if (!spellingsMeet({
    left: await spellingsOfPath(checkoutCommonPath.path,),
    right: await spellingsOfPath(worktreeCommonPath.path,),
  },)) {
    return {
      ready: false,
      problem: `${worktree} answers with common Git directory ${worktreeCommonPath.path}, not the intended checkout's ${checkoutCommonPath.path}`,
    };
  }
  /**
   The top level Git names for the worktree.
   */
  const topLevel = await git({
    folder: worktree,
    words: [
      'rev-parse',
      '--show-toplevel',
    ],
  },);
  /**
   The worktree's top-level path, or the problem naming it.
   */
  const topLevelPath = onePathOf({
    answered: topLevel,
    what: `the top level of ${worktree}`,
  },);
  if (topLevelPath.path === undefined) {
    return {
      ready: false,
      problem: topLevelPath.problem ?? `the worktree ${worktree} named no top level`,
    };
  }
  if (!spellingsMeet({
    left: worktreeSpellings,
    right: await spellingsOfPath(topLevelPath.path,),
  },)) {
    return {
      ready: false,
      problem: `Git names ${topLevelPath.path} as the top level of ${worktree}, not the intended checkout path`,
    };
  }
  /**
   The branch checked out in the worktree.
   */
  const checkedOutBranch = await git({
    folder: worktree,
    words: [
      'symbolic-ref',
      '--quiet',
      'HEAD',
    ],
  },);
  if (checkedOutBranch.status !== 0) {
    return {
      ready: false,
      problem: `${worktree} is not on branch ${branch} (${answerTextOf(checkedOutBranch,)})`,
    };
  }
  /**
   Compare the full reference. A tag with the same name changes Git's short spelling.
   */
  const actualBranch = checkedOutBranch.stdout
    .trim();
  if (actualBranch !== `refs/heads/${branch}`) {
    return {
      ready: false,
      problem: `${worktree} is on branch ${actualBranch === '' ? 'none' : actualBranch}, not ${branch}`,
    };
  }
  /**
   The entries of the worktree folder, which must hold more than a lone `.git`.
   */
  const entries = await readdir(worktree,);
  if (!entries.some(function isNotOnlyTheMarker(entry,) {
    return entry !== GIT_MARKER;
  },)) {
    return {
      ready: false,
      problem: `${worktree} holds only ${GIT_MARKER} and no checkout`,
    };
  }
  /**
   The index entries Git lists for the worktree, which prove a checkout index exists without requiring the worktree to be clean.
   */
  const indexEntries = await git({
    folder: worktree,
    words: [
      'ls-files',
      '--cached',
      // A mark per entry keeps long paths out of the command runner's output buffer.
      '--format=.',
      '-z',
    ],
  },);
  if (indexEntries.status !== 0) {
    return {
      ready: false,
      problem: `git could not read the checkout index of ${worktree} (${answerTextOf(indexEntries,)})`,
    };
  }
  if (indexEntries.stdout === '') {
    return {
      ready: false,
      problem: `${worktree} holds no checked-out index entries`,
    };
  }
  return { ready: true, };
}
