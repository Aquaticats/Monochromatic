// Check the guest's own evidence rules with passing logs, incomplete logs and deliberate false positives.
// Run with the binding's test:tooling task or node e2e/the-zfs-worktree-add-and-snapshot-logs.check.ts.

import {
  deepStrictEqual,
  doesNotThrow,
  strictEqual,
  throws,
} from 'node:assert/strict';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { refuseAnotherRepositoryForTheWrapperTests, } from './build-the-wrapper-tests-in-the-guest.ts';
import { checkBatchLog, } from './fixture.run-the-zfs-snapshot-batch-tests.ts';
import { checkSweepLog, } from './fixture.run-the-zfs-sweep-guest-tests.ts';
import {
  ORIGIN_SNAPSHOT_ARM,
  allowedNotRun,
  allowedNotRunWithMissingStep,
  asAccount,
  asRoot,
  checkAddLog,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  textHoldsCode,
  theRecipesOwnText,
} from './the-recipe-files-a-check-reads.ts';

//region The log shape emitted by the guest's nextest with output capture off

/**
 A test name and its binary finish each nextest result row.
 */
const prefix = '        PASS [   0.006s] monochromatic-git-policy-cli::native_binary zfs_add_guest::';

/**
 The row nextest writes before a test's own output.
 */
const starting = '       START [         ] monochromatic-git-policy-cli::native_binary zfs_add_guest::';

/**
 The rows of one arm that only says it has to run separately.
 */
function returnedAtOnce({
  name,
  unrun,
}: {
  readonly name: string;
  readonly unrun: string;
},): readonly string[] {
  return [
    `${starting}${name}`,
    `${unrun} is split across a reboot or a power cut`,
    `${prefix}${name}`,
  ];
}

/**
 A passing checkout run also explains which arms have to run separately.
 */
const checkout: readonly string[] = [
  ...asRoot.map((name,) => `${prefix}${name}`),
  `${prefix}${ORIGIN_SNAPSHOT_ARM}`,
  ...splitArms.flatMap(returnedAtOnce,),
  ...returnedAtOnce({
    name: asAccount,
    unrun: 'UNRUN the delegated account arm: CLI_GIT_ZFS_ADD_ACCOUNT_ARM is unset',
  },),
];

/**
 The rows whose absence has to refuse the run. An arm that returns at once proves nothing by its own PASS row.
 */
const required = checkout.filter((row,) =>
  row === `${prefix}${ORIGIN_SNAPSHOT_ARM}`
  || asRoot.some((name,) => row === `${prefix}${name}`)
  || row.startsWith('UNRUN ',)
);

/**
 Runs that exit zero and still prove less than the list asks.
 */
const badCheckoutResults: readonly (readonly string[])[] = [
  // A test the list does not name.
  [
    ...checkout,
    `${prefix}a_test_no_list_names`,
  ],
  // A listed test that returned without running, although nextest wrote its PASS row.
  [
    ...checkout,
    `${starting}${asRoot[0]}`,
    'UNRUN this arm needs something the run did not give it',
    `${prefix}${asRoot[0]}`,
  ],
];

/**
 The delegated arm can return success after printing UNRUN even though it never added a worktree.
 */
/**
 The one row the account invocation needs.
 */
const added = `${prefix}${asAccount}`;

/**
 The message from a test outside the named guest.
 */
const skipped = 'SKIP binary_zfs_add_guest: CLI_GIT_ZFS_ADD_GUEST is unset';
/**
 The message the origin snapshot arm prints when its guest variable is unset.
 */
const originSkipped = 'SKIP zfs_origin_snapshot_mount_guest: CLI_GIT_ZFS_ADD_GUEST is unset, so this arm runs only in the throwaway mvm guest';

//endregion The log shape emitted by the guest's nextest with output capture off

//region Run the same checks the guest does, with a disposable log

/**
 Keep the subject's paths out of the developer's home.
 */
const { folder, } = await useTheHomeACheckWritesUnder({ name: 'zfs-add-logs', },);

/**
 Each case runs the guest command against its own log in the check's disposable folder.

 @param role - guest account whose evidence must be present

 @param lines - nextest output to check

 @param expected - shell status required of the guest's evidence checks

 @throws Error when the command fails to start or gives an unexpected verdict

 @example
 ```ts
 await check({ role: 'account', lines: [added], expected: accepted });
 ```
 */
async function check({
  role,
  lines,
  expected,
}: {
  readonly role: 'checkout' | 'account' | 'batch' | 'sweep';
  readonly lines: readonly string[];
  readonly expected: number;
},): Promise<string> {
  /**
   A distinct path lets the checks run together without overwriting a sibling's evidence.
   */
  const directory = await mkdtemp(join(
    folder,
    role,
  ),);
  /**
   The command has to quote its log path even when it contains a space.
   */
  const log = join(
    directory,
    'guest log',
  );
  await writeFile(
    log,
    lines.join('\n',),
  );
  /**
   The real guest uses the same shell and exits on the first missing row.
   */
  const steps = (role === 'batch')
    ? checkBatchLog()
    : ((role === 'sweep') ? checkSweepLog() : checkAddLog(role,));
  /**
   A command that cannot start must never count as an expected refusal.
   */
  const child = spawn(
    'sh',
    [
      '-eu',
      '-c',
      steps.join('\n',),
    ],
    {
      env: {
        ...process.env,
        log,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the command printed, so a refusal can be checked to name the test it refuses.
   */
  let said = '';
  child.stdout?.on('data', (chunk: unknown,) => {
    said += String(chunk);
  },);
  child.stderr?.on('data', (chunk: unknown,) => {
    said += String(chunk);
  },);
  await once(
    child,
    'close',
  );
  strictEqual(
    child.exitCode,
    expected,
    `${lines.join('\n',)}\n${said}`,
  );
  return said;
}

/**
 The shell finished every check.
 */
const accepted = 0;
/**
 A required grep did not match or an explicit skip guard stopped the command.
 */
const refused = 1;

/**
 Cases that must fail despite a zero exit from a skipped or unrelated test.
 */
const badAccountResults: readonly (readonly string[])[] = [
  [
    added,
    skipped,
  ],
  [
    'UNRUN the delegated account arm: CLI_GIT_ZFS_ADD_ACCOUNT_ARM is unset',
    added,
  ],
  [`test zfs_add_guest::${asAccount} ... ok`,],
  [`${added}_another_test`,],
  checkout,
];

/**
 The live snapshots can differ by kernel version. All three test outcomes and both measurements must be present.
 */
const batchPrefix = '        PASS [   0.20s] (1/3) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::';
/**
 Both hold outcomes can be valid. The missing GUEST variable makes a returning test print a separate SKIP line.
 */
const batch = [
  `${batchPrefix}snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled`,
  `${batchPrefix}snapshot_batch_arm_one_request_destroys_the_whole_set`,
  `${batchPrefix}snapshot_batch_arm_a_budget_splits_the_set_across_requests`,
  'MEASUREMENT snapshot-batch requests=3 names=6 budget-bytes=164 encoded-bytes=492',
  'MEASUREMENT held-snapshot=held@s2 submitted=["held@s1", "held@s2"] live=["held@s2"] unreported=unknown',
];

/**
 The three tests of the root sweep's guest module, each with its pass row, and the refusal markers of the branch's
 slot-contents case.
 */
const sweepPrefix = '        PASS [   0.20s] (1/3) monochromatic-git-policy-cli::native_binary zfs_sweep_guest::';
const sweep = [
  `${sweepPrefix}a_clones_line_is_found_by_its_whole_name_and_never_by_a_longer_name_that_holds_it`,
  `${sweepPrefix}a_slot_folder_holding_files_is_refused_and_left_uncovered`,
  `${sweepPrefix}the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch`,
  'SWEEP done pool=git-policy-cli-store layout=design slot=one',
  'SWEEP slot-files refused slot=notes recorded=false mounted=false entry=person-notes.txt',
  'SWEEP slot-files refused slot=recorded-notes recorded=true mounted=false entry=framed-notes.txt',
];
/**
 The line a sweep test prints outside the guest, which a skip guard must refuse.
 */
const sweepSkipped = 'SKIP worktree_clone_mount_handler::sweep_guest: CLI_GIT_ZFS_SWEEP_GUEST is unset, so this arm runs only in the throwaway mvm guest';

await Promise.all([
  check({
    role: 'batch',
    lines: batch,
    expected: accepted,
  },),
  check({
    role: 'batch',
    lines: [
      ...batch,
      'SKIP removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_one_request_destroys_the_whole_set: MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST is unset',
    ],
    expected: refused,
  },),
  ...batch.map(function omitOne(missing,) {
    return check({
      role: 'batch',
      lines: batch.filter(function keep(row,) {
        return row !== missing;
      },),
      expected: refused,
    },);
  },),
  check({
    role: 'checkout',
    lines: checkout,
    expected: accepted,
  },),
  check({
    role: 'checkout',
    lines: [
      ...checkout,
      skipped,
    ],
    expected: refused,
  },),
  check({
    role: 'sweep',
    lines: sweep,
    expected: accepted,
  },),
  check({
    role: 'sweep',
    lines: [
      ...sweep,
      sweepSkipped,
    ],
    expected: refused,
  },),
  ...sweep.map(function omitOne(missing,) {
    return check({
      role: 'sweep',
      lines: sweep.filter(function keep(row,) {
        return row !== missing;
      },),
      expected: refused,
    },);
  },),
  check({
    role: 'account',
    lines: [added,],
    expected: accepted,
  },),
  ...badCheckoutResults.map(function refuse(lines,) {
    return check({
      role: 'checkout',
      lines,
      expected: refused,
    },);
  },),
  ...required.map(function omitOne(missing,) {
    return check({
      role: 'checkout',
      lines: checkout.filter(function keep(row,) {
        return row !== missing;
      },),
      expected: refused,
    },);
  },),
  ...badAccountResults.map(function refuse(lines,) {
    return check({
      role: 'account',
      lines,
      expected: refused,
    },);
  },),
],);

//region A skipped test that another step does not run is refused by its name

/**
 A log where the origin snapshot arm printed its SKIP line inside its START and PASS rows.
 */
const originSaid: string = await check({
  role: 'checkout',
  lines: [
    ...checkout,
    `${starting}${ORIGIN_SNAPSHOT_ARM}`,
    originSkipped,
    `${prefix}${ORIGIN_SNAPSHOT_ARM}`,
  ],
  expected: refused,
},);
strictEqual(
  originSaid.includes(ORIGIN_SNAPSHOT_ARM,),
  true,
  `the refusal names the skipped arm: ${originSaid}`,
);

/**
 A log where a root test returned on an UNRUN line that no step is named for.
 */
const unrunSaid: string = await check({
  role: 'checkout',
  lines: [
    ...checkout,
    `${starting}${asRoot[0]}`,
    'UNRUN this arm needs something the run did not give it',
    `${prefix}${asRoot[0]}`,
  ],
  expected: refused,
},);
strictEqual(
  unrunSaid.includes(asRoot[0],),
  true,
  `the refusal names the test that returned without running: ${unrunSaid}`,
);

/**
 Every allowed skip names a step the recipe's step table holds.
 */
const allowedSteps: ReadonlySet<string> = new Set(allowedNotRun.map(function stepOf({ step, },): string {
  return step;
},),);
deepStrictEqual(
  allowedNotRunWithMissingStep(allowedSteps,),
  [],
);
const withoutAccount: ReadonlySet<string> = new Set([...allowedSteps,].filter(function notAccount(step: string,): boolean {
  return step !== 'zfs-add-arm-account';
},),);
const missing: readonly string[] = allowedNotRunWithMissingStep(withoutAccount,);
strictEqual(missing.length, 1,);
strictEqual(missing[0]?.includes(asAccount,) ?? false, true,);
strictEqual(missing[0]?.includes('zfs-add-arm-account',) ?? false, true,);
const recipeText: string = await theRecipesOwnText({
  keeps: () => true,
},);
strictEqual(
  textHoldsCode({
    text: recipeText,
    fragment: 'allowedNotRunWithMissingStep(newSet(commands.keys(),),)',
  },),
  true,
  'the recipe refuses an allowed skip whose step is in no step',
);
console.log('ZFS add and batch logs accepted the expected runs and refused missing, skipped and misleading results.',);

//endregion A skipped test that another step does not run is refused by its name

//endregion Run the same checks the guest does, with a disposable log

//region The list names every test the sources hold

/**
 The checkout this recipe lives in, which is the one its build pushes.
 */
const thisCheckout = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The folder of the wrapper's binary tests.
 */
const testFolder = join(
  thisCheckout,
  'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses',
);

/**
 The names one source file's tests are run under, with those of the modules it declares by path.
 Comment lines are left out first, because a doc comment may mention the attribute.

 @param file - source file in the binary tests' folder

 @param module - module prefix of the names, empty at the top

 @returns the names as nextest prints them after `zfs_add_guest::`

 @example
 ```ts
 await testsOf({ file: 'binary_zfs_add_guest_tests.rs', module: '' });
 ```
 */
async function testsOf({
  file,
  module,
}: {
  readonly file: string;
  readonly module: string;
},): Promise<readonly string[]> {
  /**
   The file without its comment lines.
   */
  const source = (await readFile(
    join(
      testFolder,
      file,
    ),
    'utf8',
  ))
    .split('\n',)
    .filter((line,) => !line.trimStart().startsWith('//',))
    .join('\n',);
  /**
   Every test function the file itself holds.
   */
  const own = [...source.matchAll(/#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)/gu,),]
    .map((found,) => `${module}${found[1] ?? ''}`);
  strictEqual(
    own.length,
    source.split('#[test]',).length - 1,
    `a test of ${file} is written in a form this check cannot read`,
  );
  /**
   The tests of the modules the file declares in files of their own.
   */
  const nested = await Promise.all(
    [...source.matchAll(/#\[path = "([^"]+)"\]\s*mod (\w+);/gu,),]
      .map((found,) => testsOf({
        file: found[1] ?? '',
        module: `${module}${found[2] ?? ''}::`,
      },)),
  );
  return [
    ...own,
    ...nested.flat(),
  ];
}

deepStrictEqual(
  [...await testsOf({
    file: 'binary_zfs_add_guest_tests.rs',
    module: '',
  },),].toSorted(),
  [
    ...asRoot,
    ORIGIN_SNAPSHOT_ARM,
    ...splitArms.map(({ name, },) => name),
    asAccount,
  ].toSorted(),
  'the add suite\'s expected lists and the tests its sources hold differ',
);
console.log('The ZFS add lists name every test the sources hold.',);

//endregion The list names every test the sources hold

//region The build reads one checkout only

for (const step of ['zfs-add', 'zfs-add-arm', 'zfs-batch-arm', 'zfs-sweep-arm',]) {
  throws(
    function anotherCheckout() {
      refuseAnotherRepositoryForTheWrapperTests({
        step,
        wrapperRepository: folder,
      },);
    },
    /cannot build/u,
    step,
  );
  doesNotThrow(
    function thisOne() {
      refuseAnotherRepositoryForTheWrapperTests({
        step,
        wrapperRepository: thisCheckout,
      },);
    },
    step,
  );
}
doesNotThrow(function aStepThatPushesTheNamedRepository() {
  refuseAnotherRepositoryForTheWrapperTests({
    step: 'wrapper',
    wrapperRepository: folder,
  },);
},);

//endregion The build reads one checkout only
