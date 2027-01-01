/**
 The plan's whole decision for a check that looks at packages one by one.

 A push looks at the packages it changed, the packages that read a changed package or a shared input, and the packages
 that were red at the last run that looked at them. A package that passed and has not changed since is not looked at
 again. A lost or malformed record selects every package, so a package can never drop out unseen. Linting the changed
 packages and testing them are both checks of this kind.

 @module
 */

import {
  decodeFoldersRecordState,
  isPackageFolder,
} from './ci-push-checks-per-package-record-state.ts';
import { encodeTestFileSelections, } from './ci-push-checks-package-tests-file-selection-text.ts';
import type { PackageSelection, } from './ci-push-checks-per-package-selection.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

/**
 How many characters of a commit a reason line names.
 */
const SHORT_COMMIT_LENGTH = 7;

//region The plan's decision for a per-package check

/**
 The words a per-package check's reason lines use for itself.
 */
export type PackageCheckWords = {
  /**
   What the check does with a package: `lints`, `tests`.
   */
  readonly does: string;
  /**
   What of a package a change must reach: `lint reads`, `tests read`.
   */
  readonly reads: string;
  /**
   What the check looks at, when that is not TypeScript packages: `Rust crates`.
   */
  readonly subjects?: string;
  /**
   One of what its reason lines count, when that is no package: `container task`.
   */
  readonly counted?: string;
};

/**
 What one per-package check brings to the shared decision.
 */
export type PerPackageCheck = {
  /**
   The check's id in the catalogue.
   */
  readonly id: string;
  /**
   The words of its reason lines.
   */
  readonly words: PackageCheckWords;
  /**
   The package list's value when every package is selected, given the packages the record names red, which a list that
   holds only testable packages must not drop.
   */
  readonly everyPackage: (redPackages: readonly string[],) => string;
  /**
   Whether a record store that could not be read runs every package, or reports the check failed without running it,
   which is what a heavy check does.
   */
  readonly unreadableStore: 'runs-every-package' | 'fails';
  /**
   Whether one folder can stand in the check's record as a red package, for a check whose packages are not all
   `package/<category>/<name>` folders. Absent means that shape alone.
   */
  readonly isRecordedFolder?: (folder: string,) => boolean;
  /**
   The packages one range selects, the red ones among them.
   */
  readonly select: (request: {
    readonly changed: ChangedPaths;
    readonly redPackages: readonly string[];
  }) => PackageSelection | Promise<PackageSelection>;
};

/**
 The plan's decision for one per-package check.
 */
export type PackageDecision = {
  /**
   The check this answers for.
   */
  readonly id: string;
  /**
   Whether the workflow must run the check at this head.
   */
  readonly run: boolean;
  /**
   The commit the check's range starts at, or `whole-tree`.
   */
  readonly start: string;
  /**
   One line saying why.
   */
  readonly reason: string;
  /**
   What the check's record step must do at this head.
   */
  readonly record: 'never' | 'on-success' | 'always';
  /**
   The packages the run looks at.
   */
  readonly packages: string;
  /**
   Whether the check is reported failed without running, because its record could not be read.
   */
  readonly fail: boolean;
  /**
   The selected unit test files of each package, as JSON text, when the selection narrowed them.
   */
  readonly testFiles?: string;
};

/**
 The decision that runs every package over the whole tree.

 @param check - the per-package check

 @param reason - why every package runs

 @param record - what the record step must do

 @returns the decision

 @example
 ```ts
 everyPackageDecision({ check, reason: 'no record', record: 'on-success' });
 ```
 */
function everyPackageDecision({
  check,
  reason,
  record,
}: {
  readonly check: PerPackageCheck;
  readonly reason: string;
  readonly record: PackageDecision['record'];
},): PackageDecision {
  return {
    id: check.id,
    run: true,
    start: WHOLE_TREE_START,
    reason,
    record,
    packages: check.everyPackage([],),
    fail: false,
  };
}

/**
 What a check looks at, in the words of its reason lines.

 @param words - the check's words

 @returns its subjects, TypeScript packages when it names none

 @example
 ```ts
 subjectsOf({ does: 'tests', reads: 'tests read' }); // 'TypeScript packages'
 ```
 */
function subjectsOf(words: PackageCheckWords,): string {
  return words.subjects ?? 'TypeScript packages';
}

/**
 One of what a check's reason lines count.

 @param words - the check's words

 @returns the noun, `package` when it names none

 @example
 ```ts
 countedOf({ does: 'tests', reads: 'tests read' }); // 'package'
 ```
 */
function countedOf(words: PackageCheckWords,): string {
  return words.counted ?? 'package';
}

/**
 The decision for a pull request or a merge group, which compares against its base and records nothing.

 @param check - the per-package check

 @param requestChanged - the request's cumulative range

 @returns the decision

 @example
 ```ts
 await requestDecision({ check, requestChanged });
 ```
 */
async function requestDecision({
  check,
  requestChanged,
}: {
  readonly check: PerPackageCheck;
  readonly requestChanged: ChangedPaths;
},): Promise<PackageDecision> {
  /**
   The packages the request's cumulative range selects.
   */
  const selection = await check.select({
    changed: requestChanged,
    redPackages: [],
  },);
  /**
   What every decision of this request shares.
   */
  const shared = {
    id: check.id,
    start: requestChanged.start,
    record: 'never',
    fail: false,
  } as const;
  if (selection.all) {
    return {
      ...shared,
      run: true,
      reason: selection.reason ?? `the request changes what every package's ${check.words
        .reads}`,
      packages: check.everyPackage([],),
    };
  }
  if (selection.packages
    .length
    === 0) {
    return {
      ...shared,
      run: false,
      reason: `nothing the ${subjectsOf(check.words,)}' ${check.words
        .reads} changed in the request`,
      packages: '',
    };
  }
  return {
    ...shared,
    run: true,
    reason: `${check.words
      .does} ${String(selection.packages
        .length,)} ${countedOf(check.words,)}(s) the request changed`,
    packages: selection.packages
      .join(' ',),
    ...(selection.testFiles === undefined ? {} : { testFiles: await encodeTestFileSelections({ selections: selection.testFiles, }), }),
  };
}

/**
 The plan's decision for one per-package check on one run.

 The check runs when it has packages to look at or every package is selected. A push to main reads the state its own
 record carries; a run whose record is absent or whose state cannot be read runs every package, which is the
 coverage-safe answer. A record store that could not be read at all is a different fact, and the check itself says
 whether that runs every package or fails without running.

 @param check - the per-package check

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decidePackageCheck({ check, record, kind: 'push-main', requestChanged, changedPathsFrom });
 ```
 */
export async function decidePackageCheck({
  check,
  record,
  kind,
  requestChanged,
  changedPathsFrom,
}: {
  readonly check: PerPackageCheck;
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
},): Promise<PackageDecision> {
  if (kind === 'dispatch') {
    return everyPackageDecision({
      check,
      reason: 'a manual dispatch runs every check over the whole tree',
      record: 'never',
    },);
  }
  if (kind === 'schedule') {
    return everyPackageDecision({
      check,
      reason: 'the daily run starts the whole Linux profile over the whole tree',
      record: 'never',
    },);
  }
  if (kind === 'request') {
    return await requestDecision({
      check,
      requestChanged,
    },);
  }
  if (kind === 'push-other') {
    return everyPackageDecision({
      check,
      reason: 'a push to another branch reads the whole tree',
      record: 'never',
    },);
  }
  if ((record.kind === 'unreadable') && (check.unreadableStore === 'fails')) {
    return {
      id: check.id,
      run: false,
      start: WHOLE_TREE_START,
      reason: `its record could not be read: ${record.message}`,
      record: 'never',
      packages: '',
      fail: true,
    };
  }
  if (record.kind !== 'found') {
    return everyPackageDecision({
      check,
      reason: record.kind === 'unreadable'
        ? `its record could not be read, so it ${check.words
          .does} every ${countedOf(check.words,)}: ${record.message}`
        : `no record of a passed run, so it ${check.words
          .does} every ${countedOf(check.words,)}`,
      record: 'on-success',
    },);
  }
  /**
   The state token the record step carried, or nothing when it carried none.
   */
  const recordState = record.state === undefined ? NOTHING_FOUND : present(record.state,);
  /**
   The red packages the record's state token holds, or why it cannot be read.
   */
  const decoded = decodeFoldersRecordState({
    state: recordState,
    isFolder: check.isRecordedFolder ?? isPackageFolder,
  },);
  if (!decoded.present) {
    return everyPackageDecision({
      check,
      reason: `${decoded.reason}, so it ${check.words
        .does} every ${countedOf(check.words,)}`,
      record: 'on-success',
    },);
  }
  /**
   What changed since the commit the record names.
   */
  const changed = await changedPathsFrom(record.commit,);
  /**
   The packages this push looks at.
   */
  const selection = await check.select({
    changed,
    redPackages: decoded.value,
  },);
  if (selection.all) {
    return {
      id: check.id,
      run: true,
      start: record.commit,
      reason: selection.reason ?? `a change to what every ${countedOf(check.words,)}'s ${check.words
        .reads} selects every ${countedOf(check.words,)}`,
      record: 'on-success',
      packages: check.everyPackage(decoded.value,),
      fail: false,
    };
  }
  /**
   The commit in the short form a reason line names.
   */
  const shortCommit = record.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  if (selection.packages
    .length
    === 0) {
    return {
      id: check.id,
      run: false,
      start: record.commit,
      reason: `nothing the ${countedOf(check.words,)}s' ${check.words
        .reads} changed since ${shortCommit} and no ${countedOf(check.words,)} is red`,
      record: 'always',
      packages: '',
      fail: false,
    };
  }
  /**
   How many packages the record still carries as red.
   */
  const redCount = decoded.value
    .length;
  return {
    id: check.id,
    run: true,
    start: record.commit,
    reason: selection.note === undefined
      ? (redCount > 0
        ? `${check.words
          .does} ${String(selection.packages
            .length,)} ${countedOf(check.words,)}(s) since ${shortCommit}: the changed ones and ${String(redCount,)} still red`
        : `${check.words
          .does} ${String(selection.packages
            .length,)} changed ${countedOf(check.words,)}(s) since ${shortCommit}`)
      : `${check.words
        .does} ${String(selection.packages
          .length,)} ${countedOf(check.words,)}(s) since ${shortCommit}: ${selection.note}${redCount > 0 ? `, and ${String(redCount,)} still red` : ''}`,
    record: 'on-success',
    packages: selection.packages
      .join(' ',),
    ...(selection.testFiles === undefined ? {} : { testFiles: await encodeTestFileSelections({ selections: selection.testFiles, }), }),
    fail: false,
  };
}

//endregion The plan's decision for a per-package check
