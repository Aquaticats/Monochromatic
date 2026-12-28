// Holding the static add-suite claims: the rented archive script, measured split, merged logs and the two old faults.

import {
  rentedAddTestsBuildScript,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  holdTheAddSuiteGuestShareClaims,
} from './holding-the-add-suite-guest-share-claims.ts';
import {
  holdTheAddSuiteStopAndBackendClaims,
} from './holding-the-add-suite-stop-and-backend-claims.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import {
  addSuiteFiltersetOf,
  mergeAddSuiteLogs,
  partitionAddSuiteTests,
  weightOfTest,
} from './the-add-suite-split-across-guests.ts';
import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';
import {
  parseSuiteRepeatCount,
} from './the-options-a-guest-run-names.ts';
import {
  accountGuestCheckScript,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  presentAndMissingLogs,
} from './the-step-10-teardown-and-record.ts';
import {
  MEASURED_ADD_SUITE_SECONDS,
} from './measured-add-suite-times.ts';

//region Constants

/**
 The share ratio a balanced two-guest split must beat: each guest within a quarter above the mean.
 */
const BALANCE_ALLOWANCE = 1.25;

/**
 The guest count the measured split claim uses.
 */
const TWO_GUESTS = 2;

/**
 The summary line time the combined-log claims report.
 */
const SAMPLE_ELAPSED_SECONDS = 3;

/**
 The fake list JSON whose sorted names the list claim checks.
 */
const SAMPLE_LIST_JSON = JSON.stringify({
  'rust-suites': {
    'a::native_binary': {
      testcases: {
        'zfs_add_guest::b': {},
        'zfs_add_guest::a': {},
        'other::x': {},
      },
    },
  },
},);

/**
 The one passing guest log the lost-guest claim joins.
 */
const SAMPLE_PASS_LOG = '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::a\n────────────\n     Summary [ 1.000s] 1 tests run: 1 passed, 0 failed';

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
 The one cut-off guest log the cut-off claim joins.
 */
const SAMPLE_CUT_OFF_LOG = '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::a\nCUT OFF BY THE LIMIT after 300 s with no progress in the log; the bound is three times the slowest measured add test (94.4 s)';

/**
 The sorted names the sample list JSON holds.
 */
const SAMPLE_LISTED_NAMES = addSuiteTestNamesFromListJson(SAMPLE_LIST_JSON,);

/**
 The present and missing log names split from one record manifest.
 */
const SAMPLE_RECORD_SPLIT = presentAndMissingLogs({
  logNames: [
    'step10-suite',
    'step10-account',
  ],
  manifestText: 'step10-suite\n',
},);

/**
 The log names one sample record manifest says are present.
 */
const SAMPLE_RECORD_PRESENT = SAMPLE_RECORD_SPLIT.present;

/**
 The log names one sample record manifest says are missing.
 */
const SAMPLE_RECORD_MISSING = SAMPLE_RECORD_SPLIT.missing;

//endregion Constants

//region The add-suite claims

/**
 Whether `run` refuses by throwing.

 @param run - the call expected to refuse

 @returns whether it threw
 */
function didRefuse(run: () => void,): boolean {
  try {
    run();
    return false;
  }
  catch (error) {
    return ((typeof error) === 'object');
  }
}

/**
 Hold every static claim for the add-suite step, its split and logs, the guest-share claims and the two old faults.

 @param folder - the check's own home folder, under which the stand-in shares work

 @example
 ```ts
 await holdTheAddSuiteClaims({ folder });
 ```
 */
export async function holdTheAddSuiteClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  hold({
    claim: 'the rented-machine archive script builds the same archive selection and lists every add test',
    holds: rentedAddTestsBuildScript()
      .includes('cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file /root/add-tests.tar.zst',)
      && rentedAddTestsBuildScript()
        .includes('cargo nextest list --release --locked --features test-only-switches --test native_binary --run-ignored all --filterset \'test(zfs_add_guest::) | test(zfs_add_changed_kind_guest::) | test(zfs_add_large_files_guest::) | test(zfs_landed_untouched_ignored_file_guest::)\' --message-format json > /root/add-tests-list.json',),
  },);
  /**
   Every measured test name with its module prefix.
   */
  const measuredNames = Object.keys(MEASURED_ADD_SUITE_SECONDS,)
    .map(function fullName(
      name: string,
    ): string {
      return `zfs_add_guest::${name}`;
    },);
  /**
   The measured tests shared over two guests by measured time.
   */
  const twoParts = partitionAddSuiteTests({
    names: measuredNames,
    guestCount: TWO_GUESTS,
  },);
  /**
   The measured load of each guest.
   */
  const twoLoads = twoParts.map(function loadOf(
    part: readonly string[],
  ): number {
    return part.reduce(
      function add(
        load: number,
        name: string,
      ): number {
        return load + weightOfTest(name,);
      },
      0,
    );
  },);
  /**
   The total measured load across both guests.
   */
  const totalLoad = twoLoads.reduce(
    function add(
      left: number,
      right: number,
    ): number {
      return left + right;
    },
    0,
  );
  /**
   Every test of the measured split in one list.
   */
  const flatParts = twoParts.flat();
  hold({
    claim: 'the measured suite is shared over two guests, every test on one guest and no guest above a quarter more than the mean',
    holds: (flatParts.length === measuredNames.length)
      && (new Set(flatParts,).size === measuredNames.length)
      && twoLoads.every(function underBound(load: number,): boolean {
        return load <= ((totalLoad / TWO_GUESTS) * BALANCE_ALLOWANCE);
      },),
  },);
  hold({
    claim: 'each guest filterset names exactly its assigned tests',
    holds: twoParts.every(function exactFilterset(part: readonly string[],): boolean {
      /**
       The filterset for this guest's assigned tests.
       */
      const filterset = addSuiteFiltersetOf(part,);
      return part.every(function hasExactTest(name: string,): boolean {
        return filterset.includes(`test(=${name})`,);
      },);
    },),
  },);
  hold({
    claim: 'the list JSON names the add suite tests sorted and refuses a list holding none',
    holds: SAMPLE_LISTED_NAMES.join(',',) === 'zfs_add_guest::a,zfs_add_guest::b',
  },);
  /**
   A log with one passing guest and a lost guest that returned no log.
   */
  const mergedWithMissing = mergeAddSuiteLogs({
    parts: [
      {
        label: 'part-one',
        assignedNames: [
          'zfs_add_guest::a',
        ],
        text: SAMPLE_PASS_LOG,
      },
      {
        label: 'part-two',
        assignedNames: [
          'zfs_add_guest::b',
        ],
        failureReason: 'guest gone',
      },
    ],
    expectedNames: [
      'zfs_add_guest::a',
      'zfs_add_guest::b',
    ],
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  /**
   The lost-guest combined log's text.
   */
  const {
    text: lostText,
    failedNames: lostFailedNames,
  } = mergedWithMissing;
  hold({
    claim: 'a lost guest without a log leaves a FAIL row for its assigned tests and a failed summary',
    holds: lostText.includes('        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::b (guest part-two did not finish: guest gone)',)
      && lostText.includes('Summary [ 3.000s] 2 tests run: 1 passed (0 slow), 1 failed',)
      && (lostFailedNames.join(',',) === 'zfs_add_guest::b'),
  },);
  /**
   A log whose share was cut off before it ran its second assigned test.
   */
  const mergedCutOff = mergeAddSuiteLogs({
    parts: [
      {
        label: 'part-one',
        assignedNames: [
          'zfs_add_guest::a',
          'zfs_add_guest::b',
        ],
        text: SAMPLE_CUT_OFF_LOG,
        cutOff: true,
      },
    ],
    expectedNames: [
      'zfs_add_guest::a',
      'zfs_add_guest::b',
    ],
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  /**
   The cut-off combined log's text, failed names and never-ran names.
   */
  const {
    text: cutOffText,
    failedNames: cutOffFailedNames,
    neverRanNames: cutOffNeverRanNames,
  } = mergedCutOff;
  hold({
    claim: 'a cut-off share reports tests it never ran as never ran, not as failed tests',
    holds: cutOffText.includes('Summary [ 3.000s] 1 tests run: 1 passed (0 slow), 0 failed, cut off by the limit, 1 tests never ran',)
      && (cutOffFailedNames.length === 0)
      && (cutOffNeverRanNames.join(',',) === 'zfs_add_guest::b'),
  },);
  /**
   The narrowed combined log.
   */
  const narrowed = mergeAddSuiteLogs({
    parts: [
      {
        label: 'part-one',
        assignedNames: [
          'zfs_add_guest::a',
        ],
        text: SAMPLE_PASS_LOG,
      },
    ],
    expectedNames: narrowAddSuiteTests({
      allNames: [
        'zfs_add_guest::a',
        'zfs_add_guest::b',
      ],
      only: '::a',
    },),
    wholeTestCount: 2,
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  /**
   The narrowed log's whole text.
   */
  const narrowedText: string = narrowed.text;
  /**
   Whether a word matching no test is refused.
   */
  const noTestWordRefused: boolean = didRefuse(function narrowNoMatch(): void {
    narrowAddSuiteTests({
      allNames: [
        'zfs_add_guest::a',
      ],
      only: 'no-such-test',
    },);
  },);
  hold({
    claim: 'a --suite-only word that matches no test is refused',
    holds: noTestWordRefused,
  },);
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
    holds: skippedMerge.failedNames.includes('zfs_add_guest::a',)
      && !skippedMerge.passedNames.includes('zfs_add_guest::a',),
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
    holds: unrunMerge.failedNames.includes('zfs_add_guest::a',)
      && !unrunMerge.passedNames.includes('zfs_add_guest::a',),
  },);
  /**
   Whether a repeat count that is no positive whole number is refused.
   */
  const badRepeatRefused: boolean = didRefuse(function repeatZero(): void {
    parseSuiteRepeatCount('0',);
  },);
  hold({
    claim: 'a --suite-repeat count that is no positive whole number is refused',
    holds: badRepeatRefused && (parseSuiteRepeatCount('10',) === 10),
  },);
  hold({
    claim: 'a narrowed summary says in words that only so many of so many tests ran',
    holds: narrowedText.includes('only 1 of 2 tests ran'),
  },);
  await holdTheAddSuiteGuestShareClaims({ folder, },);
  await holdTheAddSuiteStopAndBackendClaims({ folder, },);
  hold({
    claim: 'zfs-add-arm-account refuses a guest another add arm used in its first step and names worktrees and slot records',
    holds: accountGuestCheckScript()
      .includes('this guest was already used by another add arm',)
      && accountGuestCheckScript()
        .includes('.claude/worktrees',)
      && accountGuestCheckScript()
        .includes('git-worktree-clone-slot-identities',)
      && accountGuestCheckScript()
        .includes('exit 1',),
  },);
  hold({
    claim: 'the record step takes the logs a manifest names and names the logs that are missing',
    holds: (SAMPLE_RECORD_PRESENT.join(',',) === 'step10-suite')
      && (SAMPLE_RECORD_MISSING.join(',',) === 'step10-account'),
  },);
  hold({
    claim: 'the check held every add-suite claim',
    holds: claimsHeld.length > 0,
  },);
}

//endregion The add-suite claims
