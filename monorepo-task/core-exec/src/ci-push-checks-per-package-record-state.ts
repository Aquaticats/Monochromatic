/**
 The state a per-package check writes into its record step name, and how the shards of one run join theirs.

 The state names the packages that were red when the last completed run looked at them: every other package that was
 already green stays green without its name in the record, because a package is only ever decided by the changes since the
 run the record comes from. The linting of changed packages and the testing of changed packages keep the same state.

 @module
 */

import {
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The prefix every per-package record state token starts with.
 */
export const PACKAGE_RECORD_STATE_PREFIX = 'state=';

/**
 How many parts a package folder path has: `package/<category>/<name>`.
 */
export const PACKAGE_FOLDER_PART_COUNT = 3;

/**
 How many parts a path with a file under a package folder has at least.
 */
export const PACKAGE_FILE_PATH_MIN_PARTS = 4;

//endregion Constants

//region Naming a package folder

/**
 Whether one path names a package folder of this repository: `package/<category>/<name>`.

 @param folder - the candidate folder

 @returns whether it is a package folder

 @example
 ```ts
 isPackageFolder('package/logger/core'); // true
 ```
 */
export function isPackageFolder(folder: string,): boolean {
  /**
   The folder's own path parts.
   */
  const parts = folder.split('/',);
  return (parts.length === PACKAGE_FOLDER_PART_COUNT)
    && (parts[0] === 'package')
    && ((parts[1] ?? '') !== '')
    && ((parts[2] ?? '') !== '');
}

//endregion Naming a package folder

//region Encoding and decoding the record's state token

/**
 The folders one state token names, or why the token is unreadable.
 */
export type PackageRecordStateRead =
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
 The red package list as the state token a record step name carries.

 An empty list is `state=0`; a non-empty one is `state=<count>:<folder>,<folder>,...`, with the count letting a
 truncated name be told from a complete one.

 @param redPackages - package folders that were red when the run ended

 @returns the state token, with no whitespace

 @example
 ```ts
 encodePackageRecordState(['package/logger/core']); // 'state=1:package/logger/core'
 ```
 */
export function encodePackageRecordState(redPackages: readonly string[],): string {
  /**
   The distinct folders, ordered so one state always spells the same way.
   */
  const folders = [...new Set(redPackages,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (folders.length === 0) return `${PACKAGE_RECORD_STATE_PREFIX}0`;
  return `${PACKAGE_RECORD_STATE_PREFIX}${String(folders.length,)}:${folders.join(',',)}`;
}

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
 The red packages a state token holds, or why the token is unreadable.

 @param state - the token a record step name carried after its marker, or nothing when none was carried

 @param isFolder - whether one folder can be among the check's packages

 @returns the red package list, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeFoldersRecordState({ state: present('state=0'), isFolder: isPackageFolder }); // { present: true, value: [] }
 ```
 */
export function decodeFoldersRecordState({
  state,
  isFolder,
}: {
  readonly state: Absence<string>;
  readonly isFolder: (folder: string,) => boolean;
},): PackageRecordStateRead {
  if (!state.present) {
    return {
      present: false,
      reason: `its record step carries no ${PACKAGE_RECORD_STATE_PREFIX} token`,
    };
  }
  if (!state.value
    .startsWith(PACKAGE_RECORD_STATE_PREFIX,)) {
    return {
      present: false,
      reason: `its record state does not start with ${PACKAGE_RECORD_STATE_PREFIX}`,
    };
  }
  /**
   The token's text after its prefix.
   */
  const body = state.value
    .slice(PACKAGE_RECORD_STATE_PREFIX.length,);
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
    if (!isFolder(folder,)) {
      return {
        present: false,
        reason: `its record state names ${folder === '' ? 'an empty folder' : `a path outside a package folder: ${folder}`}`,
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

//endregion Encoding and decoding the record's state token

/**
 The red `package/<category>/<name>` folders a state token holds, or why the token is unreadable.

 @param state - the token a record step name carried after its marker, or nothing when none was carried

 @returns the red package list, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodePackageRecordState(present('state=0')); // { present: true, value: [] }
 ```
 */
export function decodePackageRecordState(state: Absence<string>,): PackageRecordStateRead {
  return decodeFoldersRecordState({
    state,
    isFolder: isPackageFolder,
  },);
}

//region Joining the shards' record states

/**
 The red packages every shard's state token names, as one state token.

 A shard state that cannot be decoded is returned as it stands, so the check chooser's own decode treats the whole
 record as unreadable and runs every package rather than dropping a shard's red packages.

 @param states - each shard's state token

 @param isFolder - whether one folder can be among the check's packages

 @returns one state token naming every red package

 @example
 ```ts
 mergePackageRecordStates({ states: ['state=0', 'state=1:package/a/core'] });
 // 'state=1:package/a/core'
 ```
 */
export function mergePackageRecordStates({
  states,
  isFolder,
}: {
  readonly states: readonly string[];
  readonly isFolder?: (folder: string,) => boolean;
},): string {
  /**
   The red folders seen in the shard states so far.
   */
  const red = new Set<string>();
  for (const state of states) {
    /**
     What this shard's state token says.
     */
    const decoded = decodeFoldersRecordState({
      state: present(state,),
      isFolder: isFolder ?? isPackageFolder,
    },);
    if (!decoded.present) return state;
    for (const folder of decoded.value) red.add(folder,);
  }
  return encodePackageRecordState([...red,],);
}

//endregion Joining the shards' record states
