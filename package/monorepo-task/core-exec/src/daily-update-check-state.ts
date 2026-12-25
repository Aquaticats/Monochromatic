/**
 What the daily update keeps between two runs: its own commits that GitHub's push checks have not been read for yet.

 A missing state is not an error: it is the state of a machine where no update waits. An unreadable one is told to the
 owner, and what it held is not judged.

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

import type { GithubCheckId, } from './daily-update-package-check-types.ts';

/**
 One update run's commits that wait for one check.
 */
export type Waiting = {
  /**
   The check.
   */
  readonly check: GithubCheckId;
  /**
   Commit the repository was at before that run's commits.
   */
  readonly before: string;
  /**
   That run's commits, oldest first, never empty.
   */
  readonly commits: readonly string[];
  /**
   The only packages still to be judged, when the others already are.
   */
  readonly packages?: readonly string[];
  /**
   The commit those packages were last seen passing at, present with them.
   */
  readonly passedCommit?: string;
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
     What waits for GitHub's results.
     */
    readonly waiting: readonly Waiting[];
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
 Whether a value is one waiting entry.

 @param value - a parsed value

 @returns whether it names a check, the commit before and at least one commit of the update

 @example
 ```ts
 isWaiting({ check: 'rust-lint', before: 'a', commits: ['b',], },); // true
 ```
 */
function isWaiting(value: unknown,): value is Waiting {
  if (((typeof value) !== 'object') || (value === null)
    || (!('check' in value))
    || (!('before' in value))
    || (!('commits' in value)))
    return false;
  /**
   The parts every entry holds, not yet narrowed.
   */
  const {
    check,
    before,
    commits,
  } = value;
  if (((typeof check) !== 'string') || ((typeof before) !== 'string')
    || (!isTextList(commits,))
    || (commits.length === 0))
    return false;
  if (!('packages' in value))
    return true;
  return isTextList(value.packages,) && ('passedCommit' in value)
    && ((typeof value.passedCommit) === 'string');
}

/**
 The JSON text one state file holds.

 @param state - the state to write

 @returns the text, ending with a newline

 @example
 ```ts
 const text = encodeCheckState({ kind: 'present', waiting: [], },);
 ```
 */
export function encodeCheckState(state: Extract<CheckState, { readonly kind: 'present' }>,): string {
  return `${JSON.stringify(
    { waiting: state.waiting, },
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
 decodeCheckState('{"waiting":[]}');
 ```
 */
export function decodeCheckState(text: string,): CheckState {
  try {
    /**
     The parsed text.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null)
      || (!('waiting' in parsed))) {
      return {
        kind: 'unreadable',
        reason: 'it holds no list of what waits',
      };
    }
    /**
     The entries, not yet narrowed.
     */
    const { waiting, } = parsed;
    if ((!Array.isArray(waiting,)) || (!waiting.every(isWaiting,))) {
      return {
        kind: 'unreadable',
        reason: 'an entry of what waits names no check, commit before and commits of the update',
      };
    }
    return {
      kind: 'present',
      waiting,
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
 await writeCheckState({ path: '/r/.cache/state.json', state: { kind: 'present', waiting: [], }, },);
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
