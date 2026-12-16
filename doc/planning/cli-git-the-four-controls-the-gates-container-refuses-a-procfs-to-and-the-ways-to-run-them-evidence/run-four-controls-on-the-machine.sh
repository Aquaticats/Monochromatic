#!/bin/sh
# The four controls, run on a rented machine's own kernel, outside any container.
#
# Each call is the package's own task, with one filter word, so the log says which control ran and what it answered.
set -u
cd -- /home/user/Monochromatic/.claude/worktrees/pi-planning-git-policy-cli-the-ways-to-run-the-four-controls-the-gates-container-refuses-a-procfs-to-are-laid-out-and-ranked-for-the-owner || exit 1
export MVM_BACKEND=ovh
export MVM_OVH_FLAVOR=c3-16-flex
D=/home/user/temp/agent/planning-git-policy-cli-the-ways-to-run-the-four-controls-the-gates-container-refuses-a-procfs-to-are-laid-out-and-ranked-for-the-owner-scratch/keep/measurements

timeout 2800 mise run //package/git-policy/cli:native:rented:test -- ue-r1 \
  'worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number' \
  > "$D/ue-r1-four-controls-on-the-machine-1-signal-goes-to-the-pinned-process.out" 2>&1
echo "call-1 exit=$?"

timeout 2800 mise run //package/git-policy/cli:native:rented:test -- ue-r1 \
  'worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number' \
  > "$D/ue-r1-four-controls-on-the-machine-2-the-pin-names-the-process.out" 2>&1
echo "call-2 exit=$?"

timeout 2800 mise run //package/git-policy/cli:native:rented:test -- ue-r1 \
  'lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone' \
  > "$D/ue-r1-four-controls-on-the-machine-3-the-stale-lock-writer.out" 2>&1
echo "call-3 exit=$?"

timeout 2800 mise run //package/git-policy/cli:native:rented:test:binary -- ue-r1 \
  'service_commit::a_commit_from_a_pid_namespace_lands' \
  > "$D/ue-r1-four-controls-on-the-machine-4-the-commit-from-a-pid-namespace.out" 2>&1
echo "call-4 exit=$?"
