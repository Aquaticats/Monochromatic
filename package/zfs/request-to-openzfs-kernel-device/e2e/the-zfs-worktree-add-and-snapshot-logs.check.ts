// Check the guest's own evidence rules with passing logs, incomplete logs and deliberate false positives.
// Run with the binding's test:tooling task or node e2e/the-zfs-worktree-add-and-snapshot-logs.check.ts.

import {
  doesNotThrow,
  strictEqual,
  throws,
} from 'node:assert/strict';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { refuseAnotherRepositoryForTheWrapperTests, } from './build-the-wrapper-tests-in-the-guest.ts';
import { checkBatchLog, } from './fixture.run-the-zfs-snapshot-batch-tests.ts';
import { checkSweepLog, } from './fixture.run-the-zfs-sweep-guest-tests.ts';
import { checkAddLog, } from './fixture.run-the-zfs-worktree-add-tests.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region The log shape emitted by the guest's nextest with output capture off

/**
 A test name and its binary finish each nextest result row.
 */
const prefix = '        PASS [   0.006s] monochromatic-git-policy-cli::native_binary zfs_add_guest::';

/**
 A passing checkout run also explains which arms have to run separately.
 */
const checkout = [
  `${prefix}a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for`,
  `${prefix}a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
  `${prefix}a_write_between_the_capture_and_the_snapshot_still_makes_a_clone`,
  `${prefix}a_write_on_every_attempt_ends_with_gits_own_checkout_and_the_reason`,
  `${prefix}a_refused_settle_leaves_a_state_the_next_add_continues`,
  `${prefix}a_refused_settle_leaves_a_state_git_worktree_remove_clears`,
  `${prefix}a_person_write_into_a_half_filled_worktree_is_kept_and_named`,
  `${prefix}a_holder_in_another_mount_namespace_still_leaves_a_right_worktree`,
  `${prefix}adding_the_branch_a_stopped_add_made_continues_it`,
  `${prefix}each_interrupted_phase_compares_with_the_origin_with_and_without_a_draft`,
  `${prefix}a_draft_in_an_unmounted_clone_survives_the_next_command`,
  `${prefix}two_recoveries_of_one_slot_leave_no_recovery_slot_or_handler_record`,
  `${prefix}a_second_status_after_a_kept_tree_makes_no_second_clone`,
  `${prefix}what_happens_to_a_persons_files_written_before_the_restore`,
  `${prefix}a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut`,
  `${prefix}an_add_stopped_before_its_mount_record_compares_with_its_origin_snapshot`,
  `${prefix}a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
  `${prefix}an_add_ended_at_clone_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_clone_inventory_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_mount_intent_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_mount_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_proof_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_leave_outs_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_index_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_restore_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_trash_entry_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_publish_is_settled_by_the_next_wrapper_command`,
  `${prefix}an_add_ended_at_exchange_is_settled_by_the_next_wrapper_command`,
  `${prefix}a_file_saved_after_its_entry_was_compared_and_before_the_unmount_keeps_the_tree`,
  `${prefix}a_wrapper_command_inside_a_copied_slot_finishes_the_exchange_before_git_runs`,
  `${prefix}a_changed_clone_identity_survives_a_recovery`,
  `${prefix}a_persons_edit_in_an_interrupted_mounted_slot_is_kept`,
  `${prefix}a_same_sized_overwrite_in_an_interrupted_mounted_slot_is_kept`,
  `${prefix}grants::every_withheld_permission_refuses_or_warns_as_the_record_says`,
  `${prefix}grants::the_whole_delegation_prints_no_line`,
  `${prefix}grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld`,
  `${prefix}the_add_makes_a_verified_clone_and_a_second_add_refuses`,
  `${prefix}an_add_goes_through_while_another_command_holds_the_index_lock`,
  'UNRUN the boot arm is split across a reboot or a power cut',
  'UNRUN the power-loss arm is split across a reboot or a power cut',
  'UNRUN the delegated account arm: CLI_GIT_ZFS_ADD_ACCOUNT_ARM is unset',
] as const;

/**
 The delegated arm can return success after printing UNRUN even though it never added a worktree.
 */
const account = 'grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy';

/**
 The one row the account invocation needs.
 */
const added = `${prefix}${account}`;

/**
 The message from a test outside the named guest.
 */
const skipped = 'SKIP binary_zfs_add_guest: CLI_GIT_ZFS_ADD_GUEST is unset';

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
},): Promise<void> {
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
      stdio: 'ignore',
    },
  );
  await once(
    child,
    'exit',
  );
  strictEqual(
    child.exitCode,
    expected,
    lines.join('\n',),
  );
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
  [`test zfs_add_guest::${account} ... ok`,],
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
  ...checkout.map(function omitOne(missing,) {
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
console.log('ZFS add and batch logs accepted the expected runs and refused missing, skipped and misleading results.',);

//endregion Run the same checks the guest does, with a disposable log

//region The build reads one checkout only

/**
 The checkout this recipe lives in, which is the one its build pushes.
 */
const thisCheckout = join(
  import.meta.dirname,
  '../../../..',
);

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
