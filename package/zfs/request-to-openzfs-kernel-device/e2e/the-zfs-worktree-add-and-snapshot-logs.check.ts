// Check the guest's own evidence rules with passing logs, incomplete logs and deliberate false positives.
// Run with the binding's test:tooling task or node e2e/the-zfs-worktree-add-and-snapshot-logs.check.ts.

import {
  deepStrictEqual,
  strictEqual,
} from 'node:assert/strict';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { checkBatchLog, } from './fixture.run-the-zfs-snapshot-batch-tests.ts';
import { checkSweepLog, } from './fixture.run-the-zfs-sweep-guest-tests.ts';
import {
  ORIGIN_SNAPSHOT_ARM,
  asAccount,
  asRoot,
  checkAddLog,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  checkSkippedTestsAreRefusedByName,
  checkTheBuildReadsOneCheckout,
  checkTheListNamesEveryTest,
} from './the-add-suite-log-checks.ts';
import {
  checkGuestModulesAreSelectedOrHaveADriver,
} from './the-guest-test-module-selection-check.ts';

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

 @returns the three rows the nextest output prints for that arm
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
  ...asRoot.map(function rowOf(name: string,): string {
    return `${prefix}${name}`;
  },),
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
const required = checkout.filter(function requiredRow(row: string,): boolean {
  if (row === `${prefix}${ORIGIN_SNAPSHOT_ARM}`)
    return true;
  if (row.startsWith('UNRUN ',))
    return true;
  return asRoot.some(function sameName(name: string,): boolean {
    return row === `${prefix}${name}`;
  },);
},);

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

 @returns what the command printed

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
  child.stdout
    ?.on(
    'data',
    function collectOut(chunk: unknown,): void {
      said += String(chunk);
    },
    );
  child.stderr
    ?.on(
    'data',
    function collectErr(chunk: unknown,): void {
      said += String(chunk);
    },
    );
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
/**
 The rows the sweep step requires in its log.
 */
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
await checkSkippedTestsAreRefusedByName({
  check,
  checkout,
  starting,
  prefix,
  refused,
  originSkipped,
},);
await checkTheListNamesEveryTest();
await checkGuestModulesAreSelectedOrHaveADriver();
checkTheBuildReadsOneCheckout({ folder, });
console.log('ZFS add and batch logs accepted the expected runs and refused missing, skipped and misleading results.',);
