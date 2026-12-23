/**
 The per-package state the closure rule check writes into its record step name.

 The state token names the Rust package folders that were red when the last completed run looked at them: every other
 package that was already green stays green without its name in the record, because a package is only ever decided by the
 changes since the run the record comes from.

 @module
 */

import {
  type Absence,
  NOTHING_FOUND,
} from './ci-push-checks-types.ts';
import { RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX, } from './rust-closure-ubuntu-packages.ts';

//region The check this state belongs to

/**
 The id of the closure rule check in the catalogue.
 */
export const CLOSURE_RUST_CHECK_ID = 'closure-rust';

/**
 The marker the closure rule check's record step carries.
 */
export const CLOSURE_RUST_MARKER = 'ci-push-checks-closure-rust-v2';

/**
 The prefix every closure record state token starts with.
 */
export const CLOSURE_RECORD_STATE_PREFIX = 'state=';

/**
 The smallest number of parts a Rust package folder has: `package/<category>/<name>`.
 */
const CLOSURE_FOLDER_MIN_PARTS = 3;

//endregion The check this state belongs to

//region The Rust package folders

/**
 Whether one folder is a Rust package folder the closure check can run over.

 A Cargo package sits anywhere under `package/`, also deeper than `package/<category>/<name>`.
 Fuzz and bench sidecars and fixture crates are left out because the linter skips them or they are no package of the
 repository. A package Linux cannot build is left out by its name in
 {@link RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX}, which gives the reason for each.

 @param folder - the candidate folder

 @returns whether the closure check may run over it

 @example
 ```ts
 isClosurePackageFolder('package/music-player/desktop-app'); // true
 isClosurePackageFolder('package/git-policy/cli.fuzz'); // false
 isClosurePackageFolder('package/music-player/android-app/rust'); // false, it needs the Android NDK
 ```
 */
export function isClosurePackageFolder(folder: string,): boolean {
  /**
   The folder's own parts.
   */
  const parts = folder.split('/',);
  if ((parts.length < CLOSURE_FOLDER_MIN_PARTS) || (parts[0] !== 'package')) return false;
  if (Object.hasOwn(
    RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,
    folder,
  )) return false;
  if (parts.some(function isEmpty(part: string,): boolean {
    return part === '';
  },)) return false;
  /**
   The folder's own name, which decides whether it is a sidecar.
   */
  const name = parts.at(-1) ?? '';
  if (name.endsWith('.fuzz',) || name.endsWith('.bench',)) return false;
  return !parts.some(function isFixture(part: string,): boolean {
    return (part === 'fixtures') || (part === 'tests');
  },);
}

//endregion The Rust package folders

//region Encoding and decoding the record's state token

/**
 The folders one state token names, or why the token is unreadable.
 */
export type ClosureRecordStateRead =
  | {
    /**
     Whether the state token was read.
     */
    readonly present: true;
    /**
     The red package folders the token named.
     */
    readonly value: readonly string[];
  }
    | {
    /**
     Whether the state token was read.
     */
      readonly present: false;
    /**
     What was wrong with the token, for the reason line.
     */
      readonly reason: string;
    };

/**
 Whether text is a whole number in decimal digits.

 @param text - the text to read

 @returns whether every character is a digit and there is at least one

 @example
 ```ts
 isWholeNumberText('12'); // true
 ```
 */
function isWholeNumberText(text: string,): boolean {
  if (text === '') return false;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if ((character < '0') || (character > '9')) return false;
  }
  return true;
}

/**
 The red package list as the state token a record step name carries.

 An empty list is `state=0`; a non-empty one is `state=<count>:<folder>,<folder>,...`, with the count letting a
 truncated name be told from a complete one.

 @param redPackages - package folders that were red when the run ended

 @returns the state token, with no whitespace

 @example
 ```ts
 encodeClosureRecordState(['package/wg/cli-quicker-exempt']); // 'state=1:package/wg/cli-quicker-exempt'
 ```
 */
export function encodeClosureRecordState(redPackages: readonly string[],): string {
  /**
   The distinct folders, ordered so one state always spells the same way.
   */
  const folders = [...new Set(redPackages,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (folders.length === 0) return `${CLOSURE_RECORD_STATE_PREFIX}0`;
  return `${CLOSURE_RECORD_STATE_PREFIX}${String(folders.length,)}:${folders.join(',',)}`;
}

/**
 The red packages a state token holds, or why the token is unreadable.

 @param state - the token a record step name carried after its marker, or {@link NOTHING_FOUND} when none was carried

 @returns the red package list, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeClosureRecordState(present('state=0')); // { present: true, value: [] }
 ```
 */
export function decodeClosureRecordState(state: Absence<string>,): ClosureRecordStateRead {
  if (!state.present) {
    return {
      present: false,
      reason: `its record step carries no ${CLOSURE_RECORD_STATE_PREFIX} token`,
    };
  }
  if (!state.value
    .startsWith(CLOSURE_RECORD_STATE_PREFIX,)) {
    return {
      present: false,
      reason: `its record state does not start with ${CLOSURE_RECORD_STATE_PREFIX}`,
    };
  }
  /**
   The token's text after its prefix.
   */
  const body = state.value
    .slice(CLOSURE_RECORD_STATE_PREFIX.length,);
  if (body === '0') {
    return {
      present: true,
      value: [],
    };
  }
  /**
   Where the count ends in the token body.
   */
  const colonAt = body.indexOf(':',);
  if (colonAt <= 0) {
    return {
      present: false,
      reason: 'its record state holds no count and package list',
    };
  }
  /**
   The count text before the colon.
   */
  const countText = body.slice(
    0,
    colonAt,
  );
  /**
   The package list after the colon.
   */
  const listText = body.slice(colonAt + 1,);
  if (!isWholeNumberText(countText,)) {
    return {
      present: false,
      reason: 'its record state count is not a whole number',
    };
  }
  /**
   The count the token names.
   */
  const count = Number(countText,);
  if ((!Number.isSafeInteger(count,)) || (count < 1)) {
    return {
      present: false,
      reason: 'its record state count is not a positive whole number',
    };
  }
  /**
   The folders the token lists.
   */
  const folders = listText.split(',',);
  if (folders.length !== count) {
    return {
      present: false,
      reason: `its record state names ${String(folders.length,)} package(s) where its count says ${String(count,)}`,
    };
  }
  /**
   The folders already seen in the list, which a duplicate would repeat.
   */
  const seen = new Set<string>();
  for (const folder of folders) {
    if (!isClosurePackageFolder(folder,)) {
      return {
        present: false,
        reason: `its record state names ${folder === '' ? 'an empty folder' : `a path outside a Rust package folder: ${folder}`}`,
      };
    }
    if (seen.has(folder,)) {
      return {
        present: false,
        reason: `its record state names ${folder} twice`,
      };
    }
    seen.add(folder,);
  }
  return {
    present: true,
    value: folders.toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },),
  };
}

/**
 Every shard's red packages joined into one state token.

 A shard state that cannot be decoded is returned as it stands, so the plan's own decode treats the whole record as
 unreadable and checks every Rust package rather than dropping a shard's red packages.

 @param states - each shard's state token

 @returns one state token naming every red package

 @example
 ```ts
 mergeClosureRecordStates({ states: ['state=0', 'state=1:package/wg/cli-quicker-exempt'] });
 // 'state=1:package/wg/cli-quicker-exempt'
 ```
 */
export function mergeClosureRecordStates({ states, }: {
  readonly states: readonly string[];
},): string {
  /**
   The red folders seen in the shard states so far.
   */
  const red = new Set<string>();
  for (const state of states) {
    /**
     What this shard's state token says.
     */
    const decoded = decodeClosureRecordState({
      present: true,
      value: state,
    },);
    if (!decoded.present) return state;
    for (const folder of decoded.value) red.add(folder,);
  }
  return encodeClosureRecordState([...red,],);
}

//endregion Encoding and decoding the record's state token
