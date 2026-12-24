/**
 Exercise the wrapper's ZFS worktree add inside a prepared guest.
 The restricted account takes ownership of the fixture so its test has a separate invocation.

 @example
 ```ts
 const commands = addTestSteps('checkout');
 ```
 */

/**
 Reuse the exact Cargo selection of the build. An unqualified nextest run would rebuild a wrapper
 without the test switches and let the interrupted adds go to completion.
 */
export const addNextest = 'cargo nextest run --release --locked --features test-only-switches --test native_binary --test-threads 1 --no-capture --run-ignored all --color never';


//region Require evidence from the tests that apply to this invocation

/**
 The add that hands the checkout to the delegated account runs alone.
 */
const asAccount = 'grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy';

/**
 The tests that exercise the live checkout while the guest's administrator owns it.
 */
const asRoot = [
  'the_add_makes_a_verified_clone_and_a_second_add_refuses',
  'an_add_goes_through_while_another_command_holds_the_index_lock',
  'a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes',
  'an_add_ended_at_clone_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_clone_inventory_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_mount_intent_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_mount_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_proof_is_settled_by_the_next_wrapper_command',
  'the_service_settles_a_proof_refused_gone_clone_and_keeps_a_changed_one',
  'settle_death::the_next_pass_settles_a_clone_a_dead_service_left_at_its_private_slot',
  'settle_death::a_write_into_the_clone_a_dead_service_left_mounted_is_kept',
  'settle_death::a_mount_that_never_came_leaves_no_request_behind',
  'settle_death::the_next_add_after_a_dead_service_keeps_the_clone_and_the_next_pass_settles_it',
  'an_add_ended_at_leave_outs_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_index_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_restore_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_trash_entry_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_publish_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_exchange_is_settled_by_the_next_wrapper_command',
  'a_wrapper_command_inside_a_copied_slot_finishes_the_exchange_before_git_runs',
  'a_changed_clone_identity_survives_a_recovery',
  'a_persons_edit_in_an_interrupted_mounted_slot_is_kept',
  'a_same_sized_overwrite_in_an_interrupted_mounted_slot_is_kept',
  'a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration',
  'a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for',
  'a_write_between_the_capture_and_the_snapshot_still_makes_a_clone',
  'a_write_on_every_attempt_ends_with_gits_own_checkout_and_the_reason',
  'a_refused_settle_leaves_a_state_the_next_add_continues',
  'a_refused_settle_leaves_a_state_git_worktree_remove_clears',
  'a_person_write_into_a_half_filled_worktree_is_kept_and_named',
  'a_holder_in_another_mount_namespace_still_leaves_a_right_worktree',
  'adding_the_branch_a_stopped_add_made_continues_it',
  'each_interrupted_phase_compares_with_the_origin_with_and_without_a_draft',
  'a_draft_in_an_unmounted_clone_survives_the_next_command',
  'two_recoveries_of_one_slot_leave_no_recovery_slot_or_handler_record',
  'a_second_status_after_a_kept_tree_makes_no_second_clone',
  'a_file_saved_after_its_entry_was_compared_and_before_the_unmount_keeps_the_tree',
  'what_happens_to_a_persons_files_written_before_the_restore',
  'a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut',
  'an_add_stopped_before_its_mount_record_compares_with_its_origin_snapshot',
  'untouched_clone::a_retry_destroys_a_clone_nobody_wrote_into_without_comparing_it',
  'untouched_clone::a_file_written_into_the_first_clone_keeps_it',
  'untouched_clone::a_file_written_between_the_read_and_the_unmount_keeps_the_first_clone',
  'untouched_clone::a_same_sized_overwrite_in_the_first_clone_keeps_it',
  'untouched_clone::a_write_through_a_mapping_without_msync_keeps_the_first_clone',
  'untouched_clone::an_add_killed_before_it_recorded_the_new_clone_is_rolled_back_by_comparing',
  'untouched_clone::an_add_killed_after_it_recorded_the_new_clone_is_rolled_back_without_comparing',
  'untouched_clone::a_settle_killed_after_its_unmount_is_finished_by_the_next_add',
  'untouched_clone::a_rollback_waits_for_the_mount_a_killed_add_asked_for',
  'untouched_clone::a_snapshot_of_the_first_clone_does_not_end_the_add',
  'untouched_clone::the_rollback_of_an_untouched_clone_clears_a_left_comparison_clone',
  'untouched_clone::the_next_command_ends_an_add_whose_clone_went_before_its_comparison_clone',
  'untouched_clone::the_retry_settle_clears_a_left_comparison_clone',
  'untouched_clone::the_fallback_clears_a_left_comparison_clone',
  'untouched_clone::the_gone_clone_settle_clears_a_left_comparison_clone',
  'untouched_clone::the_service_destroys_an_untouched_gone_clone_without_mounting_it',
  'grants::every_withheld_permission_refuses_or_warns_as_the_record_says',
  'grants::the_whole_delegation_prints_no_line',
  'grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld',
] as const;

/**
 A nextest PASS must name the exact test. A filtered test, an ordinary libtest line
 and the start of a longer name cannot satisfy the check.

 @param name - fixed test name from this recipe

 @returns shell command checking the pass row in the selected log

 @example
 ```ts
 passed('the_add_makes_a_verified_clone_and_a_second_add_refuses');
 ```
 */
function passed(name: string,): string {
  return `grep --quiet --extended-regexp '^[[:space:]]*PASS[[:space:]].*::native_binary zfs_add_guest::${name}$' "$log"`;
}

/**
 Require proof for the requested tests even when nextest exits successfully.
 A test that prints SKIP or UNRUN and returns can still receive a pass row.

 @param role - fixture owner for this invocation

 @returns shell lines checking the guest's captured nextest log under `set -eu`

 @example
 ```ts
 checkAddLog('checkout');
 ```
 */
export function checkAddLog(role: 'checkout' | 'account',): readonly string[] {
  return [
    'if grep --quiet "^SKIP binary_zfs_add_guest:" "$log"; then echo "an add test returned without running"; exit 1; fi',
    ...((role === 'account')
      ? [
        'if grep --quiet "^UNRUN " "$log"; then echo "the delegated add did not run"; exit 1; fi',
        passed(asAccount,),
      ]
      : [
        ...asRoot.map(passed,),
        'grep --quiet "^UNRUN the boot arm" "$log"',
        'grep --quiet "^UNRUN the power-loss arm" "$log"',
        'grep --quiet "^UNRUN the delegated account arm" "$log"',
      ]),
  ];
}

/**
 Run the checkout tests together or the delegated add by itself.
 The split tests return successfully when no phase was requested, so check their explicit accounts of that too.

 @param role - fixture owner for this invocation

 @param runner - the nextest invocation, the in-guest build's or the prebuilt archive's

 @returns guest shell lines after entering the wrapper's crate and setting the guest variables

 @example
 ```ts
 addTestSteps('account');
 ```
 */
export function addTestSteps(role: 'checkout' | 'account', runner: string = addNextest,): readonly string[] {
  /**
   The two invocations leave separate logs even when one of them fails.
   */
  const account = role === 'account';
  /**
   Ask only for the delegated test when its fixture has to change hands.
   */
  const selection = account ? `test(=zfs_add_guest::${asAccount})` : 'test(zfs_add_guest::)';
  return [
    account ? 'export CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1' : 'unset CLI_GIT_ZFS_ADD_ACCOUNT_ARM',
    'unset CLI_GIT_ZFS_ADD_PHASE CLI_GIT_ZFS_ADD_PLANT',
    account ? 'log=/root/step10-account.log' : 'log=/root/step10-suite.log',
    `if ${runner} --no-fail-fast --status-level pass --filterset "${selection}" > "$log" 2>&1; then status=0; else status=$?; fi`,
    'tail --lines=100 "$log"',
    'test "$status" = 0',
    ...checkAddLog(role,),
  ];
}

//endregion Require evidence from the tests that apply to this invocation
