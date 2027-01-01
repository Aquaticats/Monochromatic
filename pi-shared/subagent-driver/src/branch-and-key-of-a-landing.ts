/**
 Which branch a landing merges, and the key a run's state files and check logs name it by. A landing selects the local
 branch whose name equals `find` even when longer branch names hold it, or the only branch whose name holds it when none
 equals it: the branch's name after its first slash, matched against the run folders and the session's handled and unmerged
 lists.

 @module
 */

import {
  appendFile,
  mkdir,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  handledEntryLineOf,
  keyInStateLine,
} from './agent-watch-state-files.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { keyOfRunName, } from './send-back-of-an-ended-agent.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 How many leading characters of a key the session's state files carry.
 */
const KEY_CHARACTERS = 40;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The file a handled round's key is appended to once its branch has merged.
 */
const HANDLED_FILE_NAME = 'handled.txt';

/**
 The file the session's watch reads for rounds that ended without merging.
 */
const ENDED_NOT_MERGED_FILE_NAME = 'ended-and-not-merged-yet.txt';

/**
 The character code of `0`.
 */
const DIGIT_ZERO_CODE = 0x30;

/**
 The character code of `9`.
 */
const DIGIT_NINE_CODE = 0x39;

/**
 No single local branch matched the settings' `find`.
 */
export class BranchSelectionError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BranchSelectionError';
}

/**
 Finds the local branch a landing's `find` text names: the branch whose name equals the text even when longer branch
 names hold it, and otherwise the one branch whose name holds it. Refuses when no branch equals the text and zero or
 several branches hold it, naming them and saying that none is named exactly the text.

 @param git - how git is asked, the main checkout and the text the branch's name must hold
 
 @param checkoutFolder - one of the fields the request names.
 
 @param find - one of the fields the request names.

 @returns the branch's short name

 @throws BranchSelectionError when no branch is named exactly the text and the number of branches holding it is not one

 @example
 ```ts
 const branch = await branchNamedBy({ git, checkoutFolder: '/repo', find: 'feat/x', });
 ```
 */
export async function branchNamedBy({
  git,
  checkoutFolder,
  find,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
  readonly find: string;
},): Promise<string> {
  /**
   What `git for-each-ref` printed.
   */
  const listed = await git({
    folder: checkoutFolder,
    words: [
      'for-each-ref',
      '--format=%(refname:short)',
      'refs/heads',
    ],
  },);
  if (listed.status !== 0) {
    throw new BranchSelectionError(`git for-each-ref did not answer in ${checkoutFolder}: ${listed.stderr
      .trim()}`,);
  }
  /**
   The local branches Git listed.
   */
  const branches = listed.stdout
    .split('\n',)
    .filter(function nonempty(line,) {
      return line !== '';
    },);
  /**
   The local branch whose name is exactly the settings' text, when one is.
   */
  const exact = branches.find(function isExact(line,) {
    return line === find;
  },);
  if (exact !== undefined) {
    return exact;
  }
  /**
   The local branches whose names hold the settings' text.
   */
  const matches = branches.filter(function holdsFind(line,) {
    return line.includes(find,);
  },);
  if (matches.length === 1) {
    return matches[0] ?? '';
  }
  /**
   The matches as one text for the refusal.
   */
  const names = matches.join(', ',) || 'none';
  throw new BranchSelectionError(
    `find "${find}" named ${String(matches.length,)} local branches, and none is named exactly "${find}": ${names}. Name a branch's exact name, or a text that holds in one branch's name.`,
  );
}

/**
 Reads a text file's lines, answering none when the file is not there.

 @param path - the file to read

 @returns its nonempty lines

 @example
 ```ts
 const lines = await linesOfFileOrNone('/state/handled.txt',);
 ```
 */
async function linesOfFileOrNone(path: string,): Promise<readonly string[]> {
  try {
    /**
     What the file holds.
     */
    const text = await readFile(
      path,
      { encoding: 'utf8', },
    );
    return text.split('\n',)
      .filter(function nonempty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the names of a folder's entries, answering none when the folder is not there.

 @param folder - the folder to list

 @returns its entries' names

 @example
 ```ts
 const entries = await entriesOrEmpty('/runs');
 ```
 */
async function entriesOrEmpty(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the newest run folder of a key or run name, preferring a folder of that exact name and otherwise one whose run name
 shares its key.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param key - the key or run name the handled entry will name

 @returns the newest run folder of that key, or nothing when the runs folder holds none

 @example
 ```ts
 const folder = await newestRunFolderOfKey({ runsFolder: '/runs', key: 'copy-route' },);
 ```
 */
async function newestRunFolderOfKey({
  runsFolder,
  key,
}: {
  readonly runsFolder: string;
  readonly key: string;
},): Promise<{ readonly folder?: string }> {
  /**
   The entries of the runs folder, or none for a folder that is not there yet.
   */
  const entries = await entriesOrEmpty(runsFolder,);
  /**
   Each matching folder, its attempt number and whether its run name is the key itself.
   */
  const candidates: {
    readonly folder: string;
    readonly number: number;
    readonly exact: boolean;
  }[] = [];
  /**
   The key's first forty characters.
   */
  const keyText = keyOfRunName({ name: key, },);
  for (const folder of entries) {
    /**
     Where the attempt's number starts.
     */
    const split = folder.lastIndexOf('-',);
    if (split <= 0) {
      continue;
    }
    /**
     The attempt's number text.
     */
    const written = folder.slice(split + 1,);
    if (!isDigitsOnly(written,)) {
      continue;
    }
    /**
     The run's name.
     */
    const name = folder.slice(
      0,
      split,
    );
    if ((name !== key) && (keyOfRunName({ name, },) !== keyText)) {
      continue;
    }
    candidates.push({
      folder,
      number: Number(written,),
      exact: name === key,
    },);
  }
  /**
   The newest candidate whose run name is the key itself.
   */
  const exact = candidates.filter(function isExact(candidate,) {
    return candidate.exact;
  },)
    .toSorted(function newestAttemptFirst(
      left,
      right,
    ) {
      return right.number - left.number;
    },)
    .at(0,);
  /**
   The newest candidate whose run name only shares the key.
   */
  const sharing = candidates.filter(function sharesOnly(candidate,) {
    return !candidate.exact;
  },)
    .toSorted(function newestAttemptFirst(
      left,
      right,
    ) {
      return right.number - left.number;
    },)
    .at(0,);
  /**
   The chosen folder's candidate, preferring an exact run name.
   */
  const chosen = exact ?? sharing;
  return (chosen === undefined) ? {} : { folder: chosen.folder, };
}

/**
 Says whether a character code is a digit.

 @param code - the character code

 @returns whether it is `0` through `9`

 @example
 ```ts
 const digit = isDigitCode(0x31,);
 ```
 */
function isDigitCode(code: number,): boolean {
  return (code >= DIGIT_ZERO_CODE) && (code <= DIGIT_NINE_CODE);
}

/**
 Takes an attempt's trailing number off a run folder's name, as the scratch script did with a pattern.

 @param folder - the run folder's name

 @returns the run's name without its attempt number

 @example
 ```ts
 const runName = withoutAttemptNumber('copy-route-12',);
 ```
 */
function withoutAttemptNumber(folder: string,): string {
  for (let start = folder.length; start > 0; start -= 1) {
    if (isDigitCode((folder.codePointAt(start - 1,) ?? (-1)),)) {
      continue;
    }
    if ((start < folder.length) && (folder.charAt(start - 1,) === '-')) {
      return folder.slice(
        0,
        start - 1,
      );
    }
    return folder;
  }
  return folder;
}

/**
 Finds the longest run name a key ends with, if any.

 @param runNames - the run names and the key
 
 @param key - one of the fields the request names.

 @returns the longest run name the key ends with, or the key itself

 @example
 ```ts
 const key = longestRunNameEnding({ runNames: new Set(['a-b',]), key: 'pkg-a-b', });
 ```
 */
function longestRunNameEnding({
  runNames,
  key,
}: {
  readonly runNames: ReadonlySet<string>;
  readonly key: string;
},): string {
  /**
   The run names the key ends with, longest first.
   */
  const ending = [...runNames,]
    .filter(function endsWithKey(runName,) {
      return key.endsWith(`-${runName}`,);
    },)
    .toSorted(function longerFirst(
      left,
      right,
    ) {
      return right.length - left.length;
    },);
  return ending[0] ?? key;
}

/**
 Reads the key a branch's round is known by in the session's files.

 @param branch - the branch, the folder of Pi runs and the session's state folder
 
 @param runsFolder - one of the fields the request names.
 
 @param stateFolder - one of the fields the request names.

 @returns the key, at most {@link KEY_CHARACTERS} characters

 @example
 ```ts
 const key = await keyOfBranch({ branch: 'feat/x', runsFolder: '/runs', stateFolder: '/state', });
 ```
 */
export async function keyOfBranch({
  branch,
  runsFolder,
  stateFolder,
}: {
  readonly branch: string;
  readonly runsFolder: string;
  readonly stateFolder: string;
},): Promise<string> {
  /**
   Where the branch's type ends.
   */
  const slash = branch.indexOf('/',);
  /**
   The branch's name without its type, which is the run's name unless the branch carries a package in front of it.
   */
  const afterSlash = (slash === (-1)) ? branch : branch.slice(slash + 1,);
  /**
   The run names the runs folder holds, with each attempt's number taken off.
   */
  const runNames = new Set((await entriesOrEmpty(runsFolder,)).map(withoutAttemptNumber,),);
  /**
   The branch's key before the session's state files rename it.
   */
  const runKey = runNames.has(afterSlash,)
    ? afterSlash
    : longestRunNameEnding({
      runNames,
      key: afterSlash,
    },);
  /**
   The state files' lines that name this key by its start or its first characters.
   */
  const stateLines = [
    ...await linesOfFileOrNone(join(
      stateFolder,
      ENDED_NOT_MERGED_FILE_NAME,
    ),),
    ...await linesOfFileOrNone(join(
      stateFolder,
      HANDLED_FILE_NAME,
    ),),
  ];
  /**
   The first state line that names this key.
   */
  const named = stateLines.find(function namesKey(line,) {
    /**
     The key the state line names, without a run folder a handled entry adds.
     */
    const lineKey = keyInStateLine(line,);
    return (lineKey !== '') && (runKey.startsWith(lineKey,) || lineKey.startsWith(runKey.slice(
      0,
      KEY_CHARACTERS,
    ),));
  },);
  return (named === undefined) ? runKey.slice(
    0,
    KEY_CHARACTERS,
  ) : keyInStateLine(named,);
}

/**
 Appends a handled key to the session's `handled.txt`, naming the run folder it handled when the runs folder holds one, and
 making the state folder when it is not there.

 @param stateFolder - the folder holding the session's state files and the key to append

 @param key - the key or run name the handled entry holds

 @param runsFolder - the folder the driver writes one run folder per run into, whose newest run of that key the entry names

 @example
 ```ts
 await appendHandledKey({ stateFolder: '/state', key: 'x', runsFolder: '/runs', });
 ```
 */
export async function appendHandledKey({
  stateFolder,
  key,
  runsFolder,
}: {
  readonly stateFolder: string;
  readonly key: string;
  readonly runsFolder?: string;
},): Promise<void> {
  /**
   The run folder the handled entry names, when the runs folder was given and holds one.
   */
  const runFolderEntry = (runsFolder === undefined) ? {} : await newestRunFolderOfKey({
    runsFolder,
    key,
  },);
  await mkdir(
    stateFolder,
    { recursive: true, },
  );
  await appendFile(
    join(
      stateFolder,
      HANDLED_FILE_NAME,
    ),
    `${handledEntryLineOf({
      key,
      ...((runFolderEntry.folder === undefined) ? {} : { runFolder: runFolderEntry.folder, }),
    },)}\n`,
    { encoding: 'utf8', },
  );
}
