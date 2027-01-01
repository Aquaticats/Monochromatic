/**
 Exercise the wrapper's ZFS worktree add inside a prepared guest.
 The restricted account takes ownership of the fixture so its test has a separate invocation.

 @example
 ```ts
 const commands = addTestSteps('checkout');
 ```
 */

import {
  refuseZedDenialsLines,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this recipe module is source run by the recipe itself, not an artifact test; config: the e2e recipe's test-import rule only exempts check files, and the AppArmor profile helper is shared recipe source
} from './apparmor-zed-profile.ts';

/**
 Reuse the exact Cargo selection of the build. An unqualified nextest run would rebuild a wrapper
 without the test switches and let the interrupted adds go to completion.
 */
export const addNextest = 'cargo nextest run --locked --features test-only-switches --test native_binary --test-threads 1 --no-capture --run-ignored all --color never';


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
  'a_clean_checkout_add_asks_one_status_for_the_clone_questions',
  'a_dirty_checkout_add_counts_the_git_listings_it_starts',
  'a_changed_attributes_file_in_the_main_checkout_declines_to_gits_checkout',
  'an_add_accepts_plain_lfs_files_its_clean_filter_reports_modified',
  'slot_entries::a_removal_moves_the_files_aside_mounts_the_clone_and_removes_it',
  'slot_entries::a_second_cancellation_moves_the_files_aside_and_mounts_the_clone_again',
  'slot_entries::a_resumed_plan_with_new_work_in_a_remounted_clone_refuses_without_force',
  'slot_entries::a_removal_refusing_after_moving_files_aside_names_the_kept_folder',
  'slot_entries::a_removal_of_a_mounted_clone_keeps_a_commit_only_its_detached_head_names',
  'the_new_lines_of_one_service_log_are_read_beside_an_older_log',
  'slot_entries::a_removal_killed_after_its_first_snapshot_finishes_by_the_plain_repeat',
  'slot_entries::a_removal_killed_after_its_first_snapshot_moves_a_new_file_aside_and_finishes',
  'slot_entries::a_removal_killed_after_its_first_snapshot_finishes_after_a_reboot_empties_the_receipts',
  'slot_entries::a_resumed_removal_killed_before_or_after_its_unmount_request_finishes_by_the_plain_repeat',
  'slot_entries::a_resumed_removal_killed_while_the_clone_is_mounted_leaves_new_work_refused',
  'slot_entries::a_removal_whose_requested_head_lost_its_clone_finishes_unforced',
  'slot_entries::a_removal_whose_unknown_head_lost_its_clone_finishes_unforced',
  'unfinished_add::an_add_cut_off_after_its_clean_step_settles_by_itself',
  'unfinished_add::a_try_that_meets_a_live_slot_claim_waits_and_still_makes_its_held_try',
  'unfinished_add::a_typed_add_takes_the_claim_from_a_held_try_and_finishes',
  'unfinished_add::an_add_typed_again_keeps_a_persons_edits_after_a_try_gave_way',
  'unfinished_add::a_typed_removal_succeeds_while_a_try_to_settle_is_held_open',
  'claims_and_kept::a_held_copies_fill_killed_around_the_exchange_is_finished',
  'unfinished_add::a_command_in_an_unmounted_clone_asks_for_the_mount_and_refuses_when_it_cannot_come_back',
  'unfinished_add::a_shell_in_the_bare_folder_enters_the_mounted_tree_on_its_next_command',
  'claims_and_kept::a_persons_edit_during_a_repeated_adds_comparison_keeps_the_tree',
  'claims_and_kept::a_persons_edit_in_a_held_copies_resumed_fill_keeps_the_tree',
  'claims_and_kept::an_unchanged_held_copies_killed_fill_is_finished',
  'claims_and_kept::a_whole_worktree_recorded_cloned_keeps_a_persons_edit',
  'claims_and_kept::a_whole_worktree_recorded_cloned_is_recorded_filled',
  'a_write_between_the_capture_and_the_snapshot_still_makes_a_clone',
  'a_write_on_every_attempt_ends_with_gits_own_checkout_and_the_reason',
  'a_commit_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing',
  'a_staged_change_in_the_live_checkout_between_the_snapshot_and_the_proof_refuses_nothing',
  'a_status_that_refreshes_times_between_the_snapshot_and_the_proof_refuses_nothing',
  'an_edit_of_a_tracked_file_between_the_snapshot_and_the_proof_refuses_nothing',
  'old_roots_and_kills::a_root_half_without_the_request_ends_in_todays_order_and_says_so',
  'old_roots_and_kills::a_root_half_that_cannot_make_its_folders_files_the_refusal_and_the_add_stops_at_once',
  'old_roots_and_kills::a_root_half_that_refuses_the_request_ends_in_todays_order_and_destroys_only_its_own',
  'old_roots_and_kills::a_kill_after_the_silent_root_checkout_then_the_same_add_and_remove_finish',
  'old_roots_and_kills::a_kill_at_each_way_back_stop_then_the_same_add_and_remove_leave_nothing',
  'old_roots_and_kills::a_kill_at_the_snapshot_settled_by_the_service_then_added_and_removed_ends_clean',
  'old_roots_and_kills::a_record_as_alpha_147_left_it_is_added_again_and_removed_clean',
  'old_roots_and_kills::a_refused_snapshot_destroy_on_the_way_back_leaves_a_record_the_next_add_and_remove_finish',
  'old_roots_and_kills::a_retry_settle_stopped_between_its_writes_is_finished_by_the_next_add',
  'old_roots_and_kills::a_retry_settle_stopped_between_its_writes_is_removed_by_git_worktree_remove',
  'old_roots_and_kills::a_root_half_that_never_answers_finishes_with_gits_own_checkout_and_leaves_the_clone_to_the_service',
  'old_roots_and_kills::the_same_add_after_leaving_clone_set_aside_keeps_a_person_file_and_completes_the_folder',
  'old_roots_and_kills::the_same_add_after_the_leaving_clone_checkout_keeps_person_work',
  'old_roots_and_kills::the_same_add_after_the_proof_fallback_before_checkout_keeps_a_person_file_and_completes_the_folder',
  'old_roots_and_kills::the_same_add_after_the_proof_fallback_checkout_keeps_person_work',
  'old_roots_and_kills::a_capture_refused_from_the_snapshot_takes_todays_order_after_the_file_is_mended',
  'old_roots_and_kills::a_resumed_add_without_a_capture_refuses_and_keeps_the_worktree_file',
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
  'kept_writers::a_tracked_file_edited_at_the_restore_is_set_aside_and_named',
  'kept_writers::a_tracked_write_before_the_proof_is_set_aside_and_named',
  'kept_writers::a_tracked_file_replaced_by_an_outside_link_keeps_the_target',
  'kept_writers::an_untracked_new_file_at_the_restore_is_set_aside_and_named',
  'kept_writers::a_new_file_whose_name_the_commit_has_keeps_its_bytes_in_the_trash',
  'kept_writers::an_executable_made_at_the_restore_keeps_its_mode',
  'kept_writers::an_ordinary_add_with_source_changes_prints_nothing_and_sets_nothing_aside',
  'kept_writers::a_folder_made_at_the_restore_holds_an_ignored_file_and_a_new_file',
  'kept_writers::a_write_below_an_inherited_untracked_folder_is_set_aside_and_named',
  'kept_writers::a_file_a_folder_and_a_file_below_an_untracked_folder_written_after_the_leave_outs_are_set_aside_and_named',
  'kept_writers::an_untracked_file_written_after_the_listing_and_before_the_snapshot_is_not_set_aside',
  'an_add_stopped_before_its_mount_record_compares_with_its_origin_snapshot',
  'how_many_write_rounds_one_add_waits_for',
  'the_fill_timing_record_names_its_parts_and_leaves_a_small_rest',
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
  'untouched_clone::a_fresh_clone_written_space_matches_after_a_pool_sync_without_extra_write_rounds',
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
  'an_apparmor_profile_denying_fdinfo_still_runs_status_and_commit_in_a_zfs_worktree_clone',
  'a_clone_mounted_before_the_add_can_record_its_receipt_can_be_removed',
  'an_unmounted_settling_clone_keeps_its_registration_until_explicit_removal',
  'grants::every_withheld_permission_refuses_or_warns_as_the_record_says',
  'grants::the_whole_delegation_prints_no_line',
  'grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld',
  'a_cargo_target_folder_written_before_the_add_snapshot_does_not_reach_the_worktree',
  'an_add_through_the_zfs_route_starts_no_cargo',
  'a_plain_file_written_before_the_add_snapshot_arrives_whole_in_the_worktree',
] as const;

/**
 The one origin snapshot mount arm, which runs alone in its own step.
 */
export const ORIGIN_SNAPSHOT_ARM = 'origin_snapshot_mount::the_origin_snapshot_mounts_read_only_at_a_private_path_and_goes_on_its_own_request';

/**
 A test that returns on its own `SKIP` or `UNRUN` line in the checkout run, and the recipe step that runs it.
 The reading refuses any other such line by the test's name, and refuses a name here that no step runs.
 */
export const allowedNotRun: readonly {
  readonly name: string;
  readonly step: string;
}[] = [
  {
    name: asAccount,
    step: 'zfs-add-arm-account',
  },
  {
    name: splitArms[0]
      .name,
    step: 'zfs-add-boot-before',
  },
  {
    name: splitArms[1]
      .name,
    step: 'zfs-add-power-before',
  },
  {
    name: splitArms[2]
      .name,
    step: 'zfs-add-log-draft-before',
  },
];

/**
 Each allowed skip whose step the recipe's own step table does not hold.
 A list naming a step no run has would quietly excuse a test nobody runs.

 @param stepNames - the step names this recipe dispatches

 @returns one sentence for each allowed skip whose step is missing

 @example
 ```ts
 allowedNotRunWithMissingStep(new Set(['zfs-add-arm-account']));
 ```
 */
export function allowedNotRunWithMissingStep(stepNames: ReadonlySet<string>,): readonly string[] {
  return allowedNotRun
    .filter(function noSuchStep({ step, },): boolean {
      return !stepNames.has(step,);
    },)
    .map(function say({
      name,
      step,
    },): string {
      return `the test ${name} is allowed to skip for step ${step}, which this recipe has no step for`;
    },);
}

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
function everyTestIsNamedAndRan({
  names,
  allowed,
}: {
  readonly names: readonly string[];
  readonly allowed: readonly {
    readonly name: string;
    readonly step: string;
  }[];
},): string {
  /**
   Every test this run names, padded so that a whole name is matched and never a part of one.
   */
  const named = ` ${names.join(' ',)} `;
  /**
   Each test another step runs, with the step that runs it.
   */
  const allowedWords = allowed.map(function word({
    name,
    step,
  },): string {
    return `${name}=${step}`;
  },)
    .join(' ',);
  return [
    `awk -v named='${named}' -v allowed='${allowedWords}' '`,
    'BEGIN { count = split(allowed, pairs, " "); for (i = 1; i <= count; i++) { split(pairs[i], pair, "="); elsewhere[pair[1]] = pair[2] } }',
    '/^[[:space:]]*(START|PASS)[[:space:]].*::native_binary zfs_add_guest::/ {',
    '  name = $NF; sub(/^zfs_add_guest::/, "", name)',
    '  if (index(named, " " name " ") == 0) { print "a test no list names: " name; bad = 1 }',
    '  current = ($1 == "START") ? name : ""',
    '  next',
    '}',
    '/^SKIP / || /^UNRUN / {',
    '  if (current == "" || !(current in elsewhere)) {',
    '    print "returned without running: " ((current == "") ? "(no START row)" : current) ": " $0',
    '    bad = 1',
    '  }',
    '}',
    'END { exit bad }',
    '\' "$log"',
  ].join('\n',);
}

/**
 Require the one origin snapshot arm to have run, not returned on its own SKIP or UNRUN line.

 @returns shell lines checking the guest's captured nextest log under `set -eu`

 @example
 ```ts
 checkOriginSnapshotLog();
 ```
 */
export function checkOriginSnapshotLog(): readonly string[] {
  return [
    passed(ORIGIN_SNAPSHOT_ARM,),
    everyTestIsNamedAndRan({
      names: [ORIGIN_SNAPSHOT_ARM,],
      allowed: [],
    },),
  ];
}

/**
 Require proof for the requested tests even when nextest exits successfully.
 A test that prints SKIP or UNRUN and returns can still receive a pass row, so the log itself is read for those lines.
 Every one fails by its test's name unless another step of the same run runs that test.

 @param role - fixture owner for this invocation

 @returns shell lines checking the guest's captured nextest log under `set -eu`

 @example
 ```ts
 checkAddLog('checkout');
 ```
 */
export function checkAddLog(role: 'checkout' | 'account',): readonly string[] {
  /**
   Every test the run names so an unnamed test is refused.
   */
  const names: readonly string[] = role === 'account'
    ? [asAccount,]
    : [
      ORIGIN_SNAPSHOT_ARM,
      ...asRoot,
      ...splitArms.map(function nameOf({ name, }: { readonly name: string; },): string {
        return name;
      },),
      asAccount,
    ];
  /**
   The tests another step runs, which may print a skip line here.
   */
  const allowed = role === 'account' ? [] : allowedNotRun;
  return [
    ...((role === 'account')
      ? [
        passed(asAccount,),
      ]
      : [
        ...asRoot.map(passed,),
        passed(ORIGIN_SNAPSHOT_ARM,),
        ...splitArms.map(function unrunRow({ unrun, }: { readonly unrun: string; },): string {
          return `grep --quiet "^${unrun}" "$log"`;
        },),
        'grep --quiet "^UNRUN the delegated account arm" "$log"',
      ]),
    everyTestIsNamedAndRan({
      names,
      allowed,
    },),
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
 addTestSteps({ role: 'account', });
 ```
 */
export function addTestSteps({
  role,
  runner = addNextest,
}: {
  readonly role: 'checkout' | 'account';
  readonly runner?: string;
},): readonly string[] {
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
    ...refuseZedDenialsLines(),
    'test "$status" = 0',
    ...checkAddLog(role,),
  ];
}

//endregion Require evidence from the tests that apply to this invocation
