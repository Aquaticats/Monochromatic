#!/bin/sh
# The package's own round on the rented machine: check, then clippy, in the order its guide types them.
set -u
cd -- /home/user/Monochromatic/.claude/worktrees/pi-planning-git-policy-cli-the-ways-to-run-the-four-controls-the-gates-container-refuses-a-procfs-to-are-laid-out-and-ranked-for-the-owner || exit 1
export MVM_BACKEND=ovh
export MVM_OVH_FLAVOR=c3-16-flex
D=/home/user/temp/agent/planning-git-policy-cli-the-ways-to-run-the-four-controls-the-gates-container-refuses-a-procfs-to-are-laid-out-and-ranked-for-the-owner-scratch/keep/measurements

timeout 2800 mise run //package/git-policy/cli:native:rented:check -- ue-r1 \
  > "$D/ue-r1-rented-check.out" 2>&1
echo "check exit=$?"

timeout 2800 mise run //package/git-policy/cli:native:rented:clippy -- ue-r1 \
  > "$D/ue-r1-rented-clippy.out" 2>&1
echo "clippy exit=$?"

timeout 2800 mise run //package/git-policy/cli:native:rented:test -- ue-r1 \
  'worktree_clone_forced_removal::blocker_end::tests::the_stage_ends_nothing_whose_number_another_task_took' \
  > "$D/ue-r1-rented-test-one-filter.out" 2>&1
echo "test exit=$?"
