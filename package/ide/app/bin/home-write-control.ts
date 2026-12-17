// The guard-control check that proves the directory snapshot sees a write to the disposable home.
// What: when the copied cargo config puts cargo's build directory in the home, cargo's own difference must be non-empty;
//       otherwise an explicit probe file's difference must be non-empty, and an empty probe difference fails.
// Why: the former `!buildDirInHome || !empty(homeDifference)` passed without comparing anything on a host whose cargo
//      config set no build-dir, so the control proved nothing about the comparator the confined case relies on.
// Tested in home-write-control.test.ts.

/**
 The paths a directory snapshot found added, removed, and changed between two readings.
 */
export type DirectoryDifference = {
  readonly added: readonly string[];
  readonly removed: readonly string[];
  readonly changed: readonly string[];
};

/**
 Whether two directory snapshots have no difference.


 @returns true when all three lists are empty
 
 @param difference - the added, removed, and changed paths between them
 
 @internal
 */
export function isEmptyDirectoryDifference(difference: DirectoryDifference): boolean {
  return (difference.added
    .length
    + difference.removed
      .length
    + difference.changed
      .length)
    === 0;
}

/**
 The check and result the guard control records for the home snapshot comparator.


 @returns the check's name and whether it passed

 @example
 ```ts
 homeWriteControl({ buildDirInHome: false, homeDifference: empty, probeDifference: { added: ['/.probe'], removed: [], changed: [] } });
 ```
 
 @param buildDirInHome - whether cargo writes its build directory into the home, cargo's difference, and the probe file's difference
 *
 @param homeDifference - The homeDifference field of the options.
 *
 @param probeDifference - The probeDifference field of the options.
 */
export function homeWriteControl({
  buildDirInHome,
  homeDifference,
  probeDifference
}: {
  readonly buildDirInHome: boolean;
  readonly homeDifference: DirectoryDifference;
  readonly probeDifference: DirectoryDifference;
}): {
  readonly check: string;
  readonly passed: boolean
} {
  if (buildDirInHome) {
    return {
      check: 'the home check can see cargo writing the cargo home',
      passed: !isEmptyDirectoryDifference(homeDifference),
    };
  }
  return {
    check: 'the home check can see a file written into the disposable home',
    passed: !isEmptyDirectoryDifference(probeDifference),
  };
}
