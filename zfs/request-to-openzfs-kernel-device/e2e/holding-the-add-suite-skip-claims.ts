// Holding that a test of the add suite that prints SKIP or an unsplit UNRUN is failed rather than passed.

import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  mergeAddSuiteLogs,
} from './the-add-suite-split-across-guests.ts';

/**
 The summary time the skip claims report.
 */
const SAMPLE_ELAPSED_SECONDS = 3;

/**
 One guest log where a test printed the add guest's SKIP line and still got a PASS row.
 */
const SAMPLE_SKIP_LOG = [
  '       START [         ] monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
  'SKIP binary_zfs_add_guest: CLI_GIT_ZFS_ADD_GUEST is unset',
  '        PASS [ 1.000s] (  1/1) pkg::native_binary zfs_add_guest::a',
].join('\n',);

/**
 One guest log where a test outside the split arms printed UNRUN and still got a PASS row.
 */
const SAMPLE_UNRUN_LOG = [
  '       START [         ] monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
  'UNRUN large-files: CLI_GIT_ZFS_ADD_LARGE_FILES is unset',
  '        PASS [ 1.000s] (  1/1) pkg::native_binary zfs_add_guest::a',
].join('\n',);

/**
 Hold the add-suite skip claims.

 @example
 ```ts
 holdTheAddSuiteSkipClaims();
 ```
 */
export function holdTheAddSuiteSkipClaims(): void {
  /**
   The combined log of a test that printed the add guest's SKIP line.
   */
  const skippedMerge = mergeAddSuiteLogs({
    parts: [
      {
        label: 'part-one',
        assignedNames: ['zfs_add_guest::a',],
        text: SAMPLE_SKIP_LOG,
      },
    ],
    expectedNames: ['zfs_add_guest::a',],
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  hold({
    claim: 'a test of the add suite that prints its SKIP line is failed rather than passed',
    holds: skippedMerge.failedNames
      .includes('zfs_add_guest::a',)
      && (!skippedMerge.passedNames
        .includes('zfs_add_guest::a',)),
  },);
  /**
   The combined log of a test outside the split arms that printed UNRUN.
   */
  const unrunMerge = mergeAddSuiteLogs({
    parts: [
      {
        label: 'part-one',
        assignedNames: ['zfs_add_guest::a',],
        text: SAMPLE_UNRUN_LOG,
      },
    ],
    expectedNames: ['zfs_add_guest::a',],
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  hold({
    claim: 'a test outside the split arms that prints UNRUN is failed rather than passed',
    holds: unrunMerge.failedNames
      .includes('zfs_add_guest::a',)
      && (!unrunMerge.passedNames
        .includes('zfs_add_guest::a',)),
  },);
}
