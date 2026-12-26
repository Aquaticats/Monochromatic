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
export const asAccount = 'grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy';

/**
 The arms split across a reboot or a power cut. The suite's own run cannot hold either half, so each prints its `UNRUN`
 line and returns, and nextest still writes a PASS row for it. Their halves run in the recipe's own steps.
 */
export const splitArms = [
  {
    name: 'the_boot_arm_reads_a_record_written_before_the_guest_rebooted',
    unrun: 'UNRUN the boot arm',
  },
  {
    name: 'a_flushed_write_is_read_back_after_the_guest_loses_power',
    unrun: 'UNRUN the power-loss arm',
  },
  {
    name: 'a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut',
    unrun: 'UNRUN the log-only draft power arm',
  },
] as const;

/**
 The tests that exercise the live checkout while the guest's administrator owns it.
 */
export const asRoot = [
  'origin_snapshot_mount::the_origin_snapshot_mounts_read_only_at_a_private_path_and_goes_on_its_own_request',
  'the_add_makes_a_verified_clone_and_a_second_add_refuses',
  'an_add_goes_through_while_another_command_holds_the_index_lock',
  'a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes',
  'an_add_ended_at_clone_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_clone_inventory_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_mount_intent_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_mount_is_settled_by_the_next_wrapper_command',
  'an_add_ended_at_proof_is_settled_by_the_next_wrapper_command',
  'the_service_settles_a_proof_refused_gone_clone_and_keeps_a_changed_one',
  'doctor_lists_a_clone_left_in_settling_longer_than_a_pass_takes',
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
  'a_dirty_checkout_add_counts_the_git_listings_it_starts',
  'unfinished_add::an_add_cut_off_after_its_clean_step_settles_by_itself',
  'unfinished_add::a_typed_removal_succeeds_while_a_try_to_settle_is_held_open',
  'a_write_between_the_capture_and_the_snapshot_still_makes_a_clone',
  'a_write_on_every_attempt_ends_with_gits_own_checkout_and_the_reason',
  'a_commit_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing',
  'a_staged_change_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing',
  'a_status_that_refreshes_times_between_the_snapshot_and_the_proof_refuses_nothing',
  'an_edit_of_a_tracked_file_between_the_snapshot_and_the_proof_refuses_nothing',
  'old_roots_and_kills::a_root_half_without_the_request_ends_in_todays_order_and_says_so',
  'old_roots_and_kills::a_root_half_that_refuses_the_request_ends_in_todays_order_and_destroys_only_its_own',
  'old_roots_and_kills::a_root_half_that_never_answers_ends_in_todays_order_and_destroys_only_its_own',
  'old_roots_and_kills::giving_up_keeps_a_foreign_clone_and_snapshot_of_the_same_names_and_says_so',
  'old_roots_and_kills::a_kill_at_each_new_step_then_the_same_add_leaves_a_good_worktree_and_no_leftover',
  'old_roots_and_kills::the_capture_records_the_origin_snapshots_private_path_as_its_source',
  'old_roots_and_kills::a_worktree_removed_after_the_add_destroys_its_origin_snapshot_with_no_mount_holding_it_busy',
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
  'an_add_stopped_before_its_mount_record_compares_with_its_origin_snapshot',
  'untouched_clone::a_retry_destroys_a_clone_nobody_wrote_into_without_comparing_it',
  'untouched_clone::a_retry_destroys_a_clone_zfs_itself_wrote_into_without_comparing_it',
  'untouched_clone::a_file_added_to_a_clone_zfs_wrote_into_keeps_it',
  'untouched_clone::a_file_changed_in_a_clone_zfs_wrote_into_keeps_it',
  'untouched_clone::a_file_renamed_in_a_clone_zfs_wrote_into_keeps_it',
  'untouched_clone::a_file_made_executable_in_a_clone_zfs_wrote_into_keeps_it',
  'untouched_clone::a_file_given_an_attribute_in_a_clone_zfs_wrote_into_keeps_it',
  'untouched_clone::a_file_added_after_the_change_times_were_read_keeps_the_clone',
  'untouched_clone::a_write_through_a_mapping_after_the_change_times_were_read_keeps_the_clone',
  'untouched_clone::a_snapshot_of_the_second_clone_taken_while_it_is_compared_does_not_end_the_add',
  'untouched_clone::a_snapshot_of_the_first_clone_taken_before_the_proof_does_not_end_an_add_that_compares',
  'untouched_clone::a_second_clone_that_will_not_go_is_handed_to_the_service',
  'untouched_clone::a_clone_the_add_cannot_tell_untouched_at_once_is_set_aside_and_not_read',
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
  'untouched_clone::held_copy::a_working_folder_that_leaves_costs_the_add_only_its_time',
  'untouched_clone::held_copy::an_open_file_that_closes_costs_the_add_only_its_time',
  'untouched_clone::held_copy::a_private_mount_that_goes_costs_the_add_only_its_time',
  'untouched_clone::held_copy::a_private_mount_that_goes_before_the_settle_costs_the_add_only_its_time',
  'untouched_clone::held_copy::a_following_namespace_that_leaves_costs_the_add_only_its_time',
  'untouched_clone::held_copy::a_detached_mount_that_goes_costs_the_add_only_its_time',
  'untouched_clone::held_copy::a_working_folder_that_stays_is_named_and_the_worktree_is_finished',
  'untouched_clone::held_copy::an_open_file_that_stays_is_named_and_the_worktree_is_finished',
  'untouched_clone::held_copy::a_private_mount_that_stays_is_named_and_the_worktree_is_finished',
  'untouched_clone::held_copy::a_detached_mount_that_stays_still_gets_a_finished_worktree',
  'untouched_clone::held_copy::a_write_made_while_the_add_waits_keeps_the_copy',
  'only_the_named_idle_sweep_can_wait_for_the_next_request',
  'only_a_fresh_guest_checkout_accepts_reallocated_directory_numbers',
  'a_draft_in_the_working_folder_survives_a_repeated_add',
  'a_draft_in_the_copied_git_folder_survives_another_fill_step',
  'an_add_after_pointer_preparation_keeps_a_draft_without_a_rollback_digest',
  'a_persons_draft_after_mount_is_not_an_input_to_a_fresh_retry',
  'an_unproved_mount_only_blocks_commands_that_need_that_worktree',
  'a_clone_mounted_before_the_add_can_record_its_receipt_can_be_removed',
  'an_unmounted_settling_clone_keeps_its_registration_until_explicit_removal',
  'grants::every_withheld_permission_refuses_or_warns_as_the_record_says',
  'grants::the_whole_delegation_prints_no_line',
  'grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld',
  'leave_out_pool::the_pool_difference_agrees_with_the_full_walk_for_each_change',
  'leave_out_pool::a_small_tree_takes_the_walk_and_says_a_full_search_is_quicker',
  'leave_out_pool::a_real_add_twice_leaves_out_what_the_full_walk_does_for_each_change',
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
 Refuse a log that holds a test no list names, or an `UNRUN` line under a test that was expected to run. The first is a
 test nobody would miss if it stopped running; the second is a PASS row for a test that returned at once.

 @returns one shell command reading the selected log

 @example
 ```ts
 everyTestIsNamedAndRan();
 ```
 */
function everyTestIsNamedAndRan(): string {
  /**
   Every test this recipe names, padded so that a whole name is matched and never a part of one.
   */
  const named = ` ${[...asRoot, ...splitArms.map(({ name, },) => name), asAccount,].join(' ',)} `;
  /**
   The only tests whose `UNRUN` line is expected in the checkout's run.
   */
  const mayNotRun = ` ${[...splitArms.map(({ name, },) => name), asAccount,].join(' ',)} `;
  return [
    `awk -v named='${named}' -v may_not_run='${mayNotRun}' '`,
    '/^[[:space:]]*(START|PASS)[[:space:]].*::native_binary zfs_add_guest::/ {',
    '  name = $NF; sub(/^zfs_add_guest::/, "", name)',
    '  if (index(named, " " name " ") == 0) { print "a test no list names: " name; bad = 1 }',
    '  current = ($1 == "START") ? name : ""',
    '}',
    '/^UNRUN / { if (index(may_not_run, " " current " ") == 0) { print "returned without running: " current; bad = 1 } }',
    'END { exit bad }',
    '\' "$log"',
  ].join('\n',);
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
        ...splitArms.map(({ unrun, },) => `grep --quiet "^${unrun}" "$log"`),
        'grep --quiet "^UNRUN the delegated account arm" "$log"',
        everyTestIsNamedAndRan(),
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
