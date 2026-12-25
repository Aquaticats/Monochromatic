/**
 What the daily update keeps of GitHub's push checks between two runs: the packages each check last found red, and for
 each check the commits the update made that no result of it includes yet.

 A missing or unreadable state is not an error: the run that finds none records what GitHub says now and opens no issue,
 because nothing tells which of the red packages were red before.

 The file is written by renaming a fresh file into place, so a reader sees either the whole old file or the whole new
 one and no lock is needed (`AGENTS.md` rule `NLK`).

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

/**
 The update's commits that wait for one check's result.
 */
export type AwaitingCommits = {
  /**
   Commit the repository was at before the first of them.
   */
  readonly before: string;
  /**
   The update's commits, oldest first, never empty.
   */
  readonly commits: readonly string[];
};

/**
 What the state file says, as far as one read can tell.
 */
export type CheckState =
  | {
    /**
     A readable state.
     */
    readonly kind: 'present';
    /**
     Package folders each check last found red, by check id.
     */
    readonly redPackages: Readonly<Record<string, readonly string[]>>;
    /**
     The commits each check has no result of yet, by check id; a check with none has no entry.
     */
    readonly awaiting: Readonly<Record<string, AwaitingCommits>>;
  }
    | {
      /**
       No state file is there.
       */
      readonly kind: 'missing';
    }
    | {
      /**
       The state file is there and cannot be read as state.
       */
      readonly kind: 'unreadable';
      /**
       What was wrong with it, for the report.
       */
      readonly reason: string;
    };

/**
 Whether a value is a list of texts.

 @param value - a parsed value

 @returns whether it is

 @example
 ```ts
 isTextList(['a',],); // true
 ```
 */
function isTextList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,) && value.every(function isText(entry: unknown,): boolean {
    return (typeof entry) === 'string';
  },);
}

/**
 Whether a value is the commits that wait for one check.

 @param value - a parsed value

 @returns whether it names the commit before and at least one commit of the update

 @example
 ```ts
 isAwaitingCommits({ before: 'a', commits: ['b',], },); // true
 ```
 */
function isAwaitingCommits(value: unknown,): value is AwaitingCommits {
  if (((typeof value) !== 'object') || (value === null)
    || (!('before' in value))
    || (!('commits' in value)))
    return false;
  /**
   The commit before and the update's commits, not yet narrowed.
   */
  const {
    before,
    commits,
  } = value;
  if (((typeof before) !== 'string') || (!isTextList(commits,)))
    return false;
  return commits.length > 0;
}

/**
 The test of an object whose every value passes a test.

 @param isEntry - the test of one value

 @returns the test of the object

 @example
 ```ts
 recordOf(isTextList,)({ a: [], },); // true
 ```
 */
function recordOf<const Entry,>(
  isEntry: (entry: unknown,) => entry is Entry,
): (value: unknown,) => value is Readonly<Record<string, Entry>> {
  return function isRecord(value: unknown,): value is Readonly<Record<string, Entry>> {
    return ((typeof value) === 'object')
      && (value !== null)
      && Object.values(value,)
        .every(isEntry,);
  };
}

/**
 The JSON text one state file holds.

 @param state - the state to write

 @returns the text, ending with a newline

 @example
 ```ts
 const text = encodeCheckState({ kind: 'present', redPackages: { 'rust-lint': ['package/a/b',], }, awaiting: {}, },);
 ```
 */
export function encodeCheckState(state: Extract<CheckState, { readonly kind: 'present' }>,): string {
  return `${JSON.stringify(
    {
      redPackages: state.redPackages,
      awaiting: state.awaiting,
    },
    undefined,
    2,
  )}\n`;
}

/**
 Reads a state file's text as state.

 @param text - the file's text

 @returns the state, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeCheckState('{"redPackages":{},"awaiting":{}}');
 ```
 */
export function decodeCheckState(text: string,): CheckState {
  try {
    /**
     The parsed text.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object')
      || (parsed === null)
      || (!('redPackages' in parsed))
      || (!('awaiting' in parsed))) {
      return {
        kind: 'unreadable',
        reason: 'it holds no redPackages and awaiting objects',
      };
    }
    /**
     Both objects, narrowed below.
     */
    const {
      redPackages,
      awaiting,
    } = parsed;
    if (!recordOf(isTextList,)(redPackages,)) {
      return {
        kind: 'unreadable',
        reason: 'its redPackages is not a list of folders for each check',
      };
    }
    if (!recordOf(isAwaitingCommits,)(awaiting,)) {
      return {
        kind: 'unreadable',
        reason: 'its awaiting is not a commit with a list of commits for each check',
      };
    }
    return {
      kind: 'present',
      redPackages,
      awaiting,
    };
  }
  catch (error) {
    return {
      kind: 'unreadable',
      reason: `it is not JSON: ${String(error,)}`,
    };
  }
}

/**
 Reads the state file.

 @param path - absolute path of the file

 @returns the state, missing when no file is there, unreadable when it cannot be read

 @example
 ```ts
 const state = await readCheckState('/r/.cache/chromapm-daily-update-github-checks.json',);
 ```
 */
export async function readCheckState(path: string,): Promise<CheckState> {
  try {
    return decodeCheckState(await readFile(
      path,
      'utf8',
    ),);
  }
  catch (error) {
    if ((Error.isError(error,))
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return { kind: 'missing', };
    return {
      kind: 'unreadable',
      reason: String(error,),
    };
  }
}

/**
 Writes the state file by renaming a fresh file into place.

 @param path - absolute path of the file

 @param state - the state to write

 @example
 ```ts
 await writeCheckState({ path: '/r/.cache/state.json', state: { kind: 'present', redPackages: {}, awaiting: {}, }, },);
 ```
 */
export async function writeCheckState({
  path,
  state,
}: {
  readonly path: string;
  readonly state: Extract<CheckState, { readonly kind: 'present' }>;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  /**
   Path of the fresh file written beside the state file, in the same folder so the rename stays on one filesystem.
   */
  const fresh = `${path}.${randomUUID()}.tmp`;
  try {
    await writeFile(
      fresh,
      encodeCheckState(state,),
    );
    await rename(
      fresh,
      path,
    );
  }
  catch (error) {
    await rm(
      fresh,
      { force: true, },
    );
    throw error;
  }
}
