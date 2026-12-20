/**
 The daily update's check state: the packages whose checks last failed on this machine and the time of the last full
 Rust pass.

 A missing or unreadable state is not an error: the caller rebuilds it with one full pass, the same rule the push checks
 follow when their record is lost. The file holds only the red set, as the push-check record does, so unchanged packages
 that passed are not written down and are not checked again until something they read moves.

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

import { isPackageFolder, } from './ci-push-checks-oxlint-record-state.ts';

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in one day.
 */
const HOURS_PER_DAY = 24;

/**
 Days between two full Rust check passes.
 The owner chose "Nightly only moved crates, weekly all" on 2026-12-20 (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`, section "The daily update checks only what it moved, and the design is to be built").
 */
export const RUST_FULL_PASS_INTERVAL_DAYS = 7;

/**
 Milliseconds between two full Rust check passes.
 */
export const RUST_FULL_PASS_INTERVAL_MS: number = RUST_FULL_PASS_INTERVAL_DAYS
  * HOURS_PER_DAY
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 What the state file says, as far as one read can tell.
 */
export type CheckState =
  | {
    /**
     A readable state with its red packages and last full Rust pass.
     */
    readonly kind: 'present';
    /**
     Package folders whose checks failed in an earlier run, ordered.
     */
    readonly failedPackages: readonly string[];
    /**
     ISO 8601 time of the last pass that ran every Rust check.
     */
    readonly lastFullRustPassAt: string;
  }
    | {
      /**
       No state file is there, so one full pass builds it.
       */
      readonly kind: 'missing';
    }
    | {
      /**
       The state file is there and cannot be read as state, so one full pass rebuilds it.
       */
      readonly kind: 'unreadable';
      /**
       What was wrong with it, for the report.
       */
      readonly reason: string;
    };

/**
 The state written after a run.
 */
export type WrittenCheckState = {
  /**
   Package folders whose checks failed, ordered.
   */
  readonly failedPackages: readonly string[];
  /**
   ISO 8601 time of the last pass that ran every Rust check.
   */
  readonly lastFullRustPassAt: string;
};

/**
 The JSON text one state file holds.

 @param state - the state to write

 @returns the text, ending with a newline

 @example
 ```ts
 const text = encodeCheckState({ failedPackages: ['package/a/b',], lastFullRustPassAt: '2026-12-21T00:14:00.000Z', });
 ```
 */
export function encodeCheckState(state: WrittenCheckState,): string {
  /**
   Distinct failed package folders, ordered so one state always spells the same way.
   */
  const failedPackages = [...new Set(state.failedPackages,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  return `${JSON.stringify(
    {
      failedPackages,
      lastFullRustPassAt: state.lastFullRustPassAt,
    },
    undefined,
    2,
  )}\n`;
}

/**
 Whether a value is a state object's failed package list, ordered as written.

 @param value - parsed failedPackages value

 @returns whether every entry is a package folder path

 @example
 ```ts
 isFailedPackageList(['package/a/b',],); // true
 ```
 */
function isFailedPackageList(value: unknown,): value is readonly string[] {
  if (!Array.isArray(value,)) return false;
  for (const entry of value) {
    if ((typeof entry) !== 'string') return false;
    if (!isPackageFolder(entry,)) return false;
  }
  return true;
}

/**
 Reads a state file's text as state.

 @param text - the file's text

 @returns the state, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeCheckState('{"failedPackages":[],"lastFullRustPassAt":"2026-12-21T00:14:00.000Z"}');
 ```
 */
export function decodeCheckState(text: string,): CheckState {
  try {
    /**
     The parsed text.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null)) {
      return {
        kind: 'unreadable',
        reason: 'it is not a JSON object',
      };
    }
    /**
     The parsed object's named fields, narrowed to unknown values before each is checked.
     */
    const record = parsed as {
      readonly failedPackages?: unknown;
      readonly lastFullRustPassAt?: unknown;
    };
    /**
     The parsed object's failed package list.
     */
    const failed = record.failedPackages;
    if (!isFailedPackageList(failed,)) {
      return {
        kind: 'unreadable',
        reason: 'it has no failedPackages list of package folders',
      };
    }
    /**
     The parsed object's last full Rust pass time.
     */
    const lastPass = record.lastFullRustPassAt;
    if (((typeof lastPass) !== 'string') || Number.isNaN(Date.parse(lastPass,))) {
      return {
        kind: 'unreadable',
        reason: 'it has no valid lastFullRustPassAt time',
      };
    }
    return {
      kind: 'present',
      failedPackages: [...new Set(failed,),].toSorted(function byPath(
        left: string,
        right: string,
      ): number {
        return left.localeCompare(right,);
      },),
      lastFullRustPassAt: lastPass,
    };
  }
  catch (error) {
    return {
      kind: 'unreadable',
      reason: `it is not valid JSON: ${String(error,)}`,
    };
  }
}

/**
 Reads the check state from disk.

 @param path - absolute path of the state file

 @returns the state, with a missing or unreadable file reported as what it is

 @example
 ```ts
 const state = await readCheckState('/repo/.cache/chromapm-daily-update-failed-packages.json',);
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
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return { kind: 'missing', };
    }
    return {
      kind: 'unreadable',
      reason: `it could not be read: ${String(error,)}`,
    };
  }
}

/**
 Writes the check state by renaming a fresh file into place, so no reader sees half a file and no lock is needed.

 @param path - absolute path of the state file

 @param state - the state to write

 @throws Error when the fresh file cannot be written or renamed into place

 @example
 ```ts
 await writeCheckState({ failedPackages: [], lastFullRustPassAt: '2026-12-21T00:14:00.000Z', path: '/repo/.cache/chromapm-daily-update-failed-packages.json', });
 ```
 */
export async function writeCheckState({
  path,
  state,
}: {
  readonly path: string;
  readonly state: WrittenCheckState;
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
