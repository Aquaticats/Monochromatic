/**
 Removes the checks worktrees earlier landings left behind, once their landing processes have ended, through the wrapper's
 unforced `git worktree remove`. A removal that still cannot happen keeps or writes its record, so a later landing tries it
 again.

 @module
 */

import {
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  checksWorktreePathPrefixOf,
  checksWorktreeRecordsFolderOf,
  recordChecksWorktreeLeft,
  recordInFileOf,
} from './a-record-of-a-checks-worktree-left.ts';
import {
  entriesOrNothingIn,
  folderIsThere,
  landingPidOf,
  processIsAlive,
  refusalTextOf,
} from './the-git-and-process-questions-of-checks-worktrees-left.ts';
import { worktreesIn, } from './finished-worktrees.ts';
import {
  type Report,
  timedLineOf,
} from './landing-report.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 The suffix of one checks worktree record file, which names a record this pass reads.
 */
const RECORD_FILE_SUFFIX = '.json';

/**
 One checks worktree this pass looks at, with the process number its record or folder name names and its record file when one
 exists.
 */
type ChecksWorktreeCandidate = {
  /**
   The landing process number that made the worktree.
   */
  readonly pid?: number;

  /**
   The record file that names the worktree.
   */
  readonly recordFile?: string;
};

/**
 Reads the records folder into the candidates map, naming any record file that holds no record.

 @param recordsFolder - the folder holding the records

 @param prefix - the checks worktree path prefix

 @param candidates - the candidates map the records are added to

 @param report - where an unreadable record file's line goes

 @example
 ```ts
 await addRecordCandidates({ recordsFolder: '/repo/.git/landing-checks-worktrees-left', prefix: '/repo/.claude/worktrees/landing-checks-', candidates: new Map(), report, });
 ```
 */
async function addRecordCandidates({
  recordsFolder,
  prefix,
  candidates,
  report,
}: {
  readonly recordsFolder: string;
  readonly prefix: string;
  readonly candidates: Map<string, ChecksWorktreeCandidate>;
  readonly report: Report;
},): Promise<void> {
  /**
   The records folder's entries.
   */
  const entries = await entriesOrNothingIn(recordsFolder,);
  /* oxlint-disable eslint/no-await-in-loop -- each record file is read once before any worktree is removed, in the folder the
     file system lists them from. See doc/lint/sequential-awaits.md. */
  for (const entry of entries) {
    if (!entry.endsWith(RECORD_FILE_SUFFIX,)) {
      continue;
    }
    /**
     The record file.
     */
    const file = join(
      recordsFolder,
      entry,
    );
    /**
     What the record file holds.
     */
    const read = await recordInFileOf({
      file,
      prefix,
    },);
    if ('problem' in read) {
      report(`${timedLineOf({ line: `checks worktree record ${file} could not be read: ${read.problem}`, },)}\n`,);
      continue;
    }
    /**
     The record the file holds.
     */
    const { record, } = read;
    /**
     The checks worktree the record names.
     */
    const { worktree, } = record;
    /**
     The landing process number the record names.
     */
    const { pid, } = record;
    candidates.set(
      worktree,
      {
        pid,
        recordFile: file,
      },
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Reads the worktrees Git lists into the listed paths and the candidates map.

 @param checkoutFolder - the checkout whose worktrees are listed

 @param git - how git is asked

 @param prefix - the checks worktree path prefix

 @param listedPaths - the set the listed paths are added to

 @param candidates - the candidates map the listed worktrees are added to

 @param report - where a failed listing line goes

 @returns whether the worktree listing was read

 @example
 ```ts
 await addListedWorktrees({ checkoutFolder: '/repo', git, prefix: '/repo/.claude/worktrees/landing-checks-', listedPaths: new Set(), candidates: new Map(), report, });
 ```
 */
async function addListedWorktrees({
  checkoutFolder,
  git,
  prefix,
  listedPaths,
  candidates,
  report,
}: {
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly prefix: string;
  readonly listedPaths: Set<string>;
  readonly candidates: Map<string, ChecksWorktreeCandidate>;
  readonly report: Report;
},): Promise<boolean> {
  /**
   What `git worktree list --porcelain` answered.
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
    report(`${timedLineOf({ line: `earlier checks worktrees could not be listed: ${refusalTextOf({ answered: listed, },)}`, },)}\n`,);
    return false;
  }
  for (const worktree of worktreesIn({ shown: listed.stdout, },)) {
    /**
     The listed worktree's path.
     */
    const { path, } = worktree;
    listedPaths.add(path,);
    if ((!path.startsWith(prefix,)) || candidates.has(path,)) {
      continue;
    }
    /**
     The landing process number the folder's name carries.
     */
    const { pid, } = landingPidOf({ worktree: path, },);
    if (pid !== undefined) {
      candidates.set(
        path,
        { pid, },
      );
    }
  }
  return true;
}

/**
 Removes one checks worktree of an ended landing, keeping or writing its record when the removal still cannot happen.

 @param checkoutFolder - the checkout the worktree belongs to

 @param git - how git is asked

 @param worktree - the checks worktree to remove

 @param candidate - the process number and record file of that worktree

 @param report - where the removal's line goes

 @param listedPaths - the folders Git lists as worktrees now

 @param listingSucceeded - whether the worktree listing was read

 @example
 ```ts
 await removeOneChecksWorktree({ checkoutFolder: '/repo', git, worktree: '/repo/.claude/worktrees/landing-checks-1-a', candidate: { pid: 1, }, report, listedPaths: new Set(), listingSucceeded: true, });
 ```
 */
async function removeOneChecksWorktree({
  checkoutFolder,
  git,
  worktree,
  candidate,
  report,
  listedPaths,
  listingSucceeded,
}: {
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly worktree: string;
  readonly candidate: ChecksWorktreeCandidate;
  readonly report: Report;
  readonly listedPaths: ReadonlySet<string>;
  readonly listingSucceeded: boolean;
},): Promise<void> {
  /**
   The landing process number named for this worktree.
   */
  const { pid, } = candidate;
  if ((pid === undefined) || processIsAlive(pid,)) {
    return;
  }
  if ((!await folderIsThere(worktree,)) && (!listedPaths.has(worktree,))) {
    if (candidate.recordFile !== undefined) {
      await rm(
        candidate.recordFile,
        { force: true, },
      );
    }
    return;
  }
  /**
   What the wrapper's unforced `git worktree remove` answered.
   */
  const removed = await git({
    folder: checkoutFolder,
    words: [
      'worktree',
      'remove',
      '--',
      worktree,
    ],
    timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
  },);
  if (removed.status === 0) {
    if (candidate.recordFile !== undefined) {
      await rm(
        candidate.recordFile,
        { force: true, },
      );
    }
    report(`${timedLineOf({ line: `earlier landing's checks worktree gone: ${worktree}`, },)}\n`,);
    return;
  }
  if (listingSucceeded && (!listedPaths.has(worktree,))) {
    // A failed forced removal can leave a folder Git has already dropped from its registrations; no worktree command removes
    // such a folder, and the checks worktree of an ended landing holds no one's work.
    try {
      await rm(
        worktree,
        {
          recursive: true,
          force: true,
        },
      );
      if (candidate.recordFile !== undefined) {
        await rm(
          candidate.recordFile,
          { force: true, },
        );
      }
      report(`${timedLineOf({ line: `earlier landing's checks worktree gone: ${worktree}`, },)}\n`,);
      return;
    }
    catch (error) {
      report(`${timedLineOf({ line: `earlier landing's checks worktree could not be removed: ${worktree}: ${caughtValueText(error,)}`, },)}\n`,);
    }
  }
  else {
    report(`${timedLineOf({ line: `earlier landing's checks worktree could not be removed: ${worktree}: ${refusalTextOf({ answered: removed, },)}`, },)}\n`,);
  }
  if (candidate.recordFile === undefined) {
    try {
      await recordChecksWorktreeLeft({
        checkoutFolder,
        worktree,
        pid,
      },);
    }
    catch (error) {
      report(`${timedLineOf({ line: `checks worktree record could not be written: ${caughtValueText(error,)}`, },)}\n`,);
    }
  }
}

/**
 Removes the checks worktrees earlier landings left behind, once their landing processes have ended, through the wrapper's
 unforced `git worktree remove`, keeping a record for any removal that still cannot happen.

 @param checkoutFolder - the checkout whose checks worktrees are read
 
 @param git - how git is asked
 
 @param report - where each removal's line goes

 @example
 ```ts
 await removeChecksWorktreesOfEndedLandings({ checkoutFolder: '/repo', git, report, });
 ```
 */
export async function removeChecksWorktreesOfEndedLandings({
  checkoutFolder,
  git,
  report,
}: {
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly report: Report;
},): Promise<void> {
  /**
   The prefix every checks worktree path of this checkout starts with.
   */
  const prefix = checksWorktreePathPrefixOf({ checkoutFolder, },);
  /**
   The records folder.
   */
  const recordsFolder = checksWorktreeRecordsFolderOf({ checkoutFolder, },);
  /**
   The candidates to look at, by worktree path.
   */
  const candidates = new Map<string, ChecksWorktreeCandidate>();
  await addRecordCandidates({
    recordsFolder,
    prefix,
    candidates,
    report,
  },);
  /**
   The folders Git lists as worktrees now.
   */
  const listedPaths = new Set<string>();
  /**
   Whether the worktree listing was read.
   */
  const listingSucceeded = await addListedWorktrees({
    checkoutFolder,
    git,
    prefix,
    listedPaths,
    candidates,
    report,
  },);
  /**
   The candidates in path order, so a report reads the same way every time.
   */
  const ordered = [...candidates.entries(),].toSorted(function byPath(
    left: readonly [
      string,
      ChecksWorktreeCandidate,
    ],
    right: readonly [
      string,
      ChecksWorktreeCandidate,
    ],
  ) {
    /**
     The left path.
     */
    const [leftPath,] = left;
    /**
     The right path.
     */
    const [rightPath,] = right;
    return leftPath.localeCompare(rightPath,);
  },);
  /* oxlint-disable eslint/no-await-in-loop -- one worktree is removed after another, because each removal has its own git answer
     and its own line. See doc/lint/sequential-awaits.md. */
  for (const [worktree, candidate,] of ordered) {
    await removeOneChecksWorktree({
      checkoutFolder,
      git,
      worktree,
      candidate,
      report,
      listedPaths,
      listingSucceeded,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
