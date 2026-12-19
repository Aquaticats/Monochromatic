/**
 The per-package state the Oxlint package check writes into its record step name.

 The state token names the packages that were red when the last completed run looked at them: every other package that
 was already green stays green without its name in the record, because a package is only ever decided by the changes
 since the run the record comes from.

 @module
 */

import {
  type Absence,
  NOTHING_FOUND,
} from './ci-push-checks-types.ts';

//region The check this state belongs to

/**
 The id of the Oxlint package check in the catalogue.
 */
export const OXLINT_PACKAGES_CHECK_ID = 'oxlint-packages';

/**
 The marker the Oxlint package check's record step carries.
 */
export const OXLINT_PACKAGES_MARKER = 'ci-push-checks-oxlint-packages-v4';

/**
 The value a decision's package list carries when every package is selected.
 */
export const OXLINT_ALL_PACKAGES = '*';

/**
 The prefix every Oxlint record state token starts with.
 */
export const OXLINT_RECORD_STATE_PREFIX = 'state=';

/**
 How many parts a package folder path has: `package/<category>/<name>`.
 */
export const PACKAGE_FOLDER_PART_COUNT = 3;

/**
 How many parts a path with a file under a package folder has at least.
 */
export const PACKAGE_FILE_PATH_MIN_PARTS = 4;

//endregion The check this state belongs to

//region The paths every package's lint reads

/**
 The top-level files and folders whose change changes what every package's lint reads.

 The root Oxlint configuration and its shared configuration package decide the rules and plugins; the plugin packages
 hold the rule implementations the shared configuration resolves at configuration time; the wrapper and its guidance
 decide how a run is started and read; the lock and workspace files decide the linter version and its plugins; and the
 TypeScript configuration packages decide what type-aware lint sees.
 */
export const OXLINT_SHARED_READ_PATTERNS: readonly string[] = [
  'oxlint.config.ts',
  'package/config/oxlint/',
  'package/config/typescript/',
  'package/oxlint-plugin/',
  'package/monorepo-task/core-exec/src/oxlint-*',
  'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-*',
  'package/monorepo-task/core-exec/src/tool-failure.ts',
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
  'tsconfig.json',
];

/**
 Whether one changed path changes what every package's lint reads.

 @param path - repository-relative path from the check's range

 @returns whether every package must be linted

 @example
 ```ts
 isOxlintSharedReadPath('oxlint.config.ts'); // true
 ```
 */
export function isOxlintSharedReadPath(path: string,): boolean {
  return OXLINT_SHARED_READ_PATTERNS.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('/',)) return path.startsWith(pattern,);
    if (pattern.endsWith('*',)) {
      /**
       The path the wildcard pattern starts with, without its trailing star.
       */
      const prefix = pattern.slice(
        0,
        -1,
      );
      return path.startsWith(prefix,);
    }
    return path === pattern;
  },);
}

/**
 Whether one path names a package folder this repository can lint: `package/<category>/<name>`.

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

//endregion The paths every package's lint reads

//region Encoding and decoding the record's state token

/**
 The folders one mask or state token names, or why the token is unreadable.
 */
export type OxlintRecordStateRead =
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
 encodeOxlintRecordState(['package/logger/core']); // 'state=1:package/logger/core'
 ```
 */
export function encodeOxlintRecordState(redPackages: readonly string[],): string {
  /**
   The distinct folders, ordered so one state always spells the same way.
   */
  const folders = [...new Set(redPackages,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (folders.length === 0) return `${OXLINT_RECORD_STATE_PREFIX}0`;
  return `${OXLINT_RECORD_STATE_PREFIX}${String(folders.length,)}:${folders.join(',',)}`;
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

 @param state - the token a record step name carried after its marker, or {@link NOTHING_FOUND} when none was carried

 @returns the red package list, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeOxlintRecordState(present('state=0')); // { present: true, value: [] }
 ```
 */
export function decodeOxlintRecordState(state: Absence<string>,): OxlintRecordStateRead {
  if (!state.present) {
    return {
      present: false,
      reason: `its record step carries no ${OXLINT_RECORD_STATE_PREFIX} token`,
    };
  }
  if (!state.value
    .startsWith(OXLINT_RECORD_STATE_PREFIX,)) {
    return {
      present: false,
      reason: `its record state does not start with ${OXLINT_RECORD_STATE_PREFIX}`,
    };
  }
  /**
   The token's text after its prefix.
   */
  const body = state.value
    .slice(OXLINT_RECORD_STATE_PREFIX.length,);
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
    if (!isPackageFolder(folder,)) {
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
