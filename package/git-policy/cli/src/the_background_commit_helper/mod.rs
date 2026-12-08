//! The background helper itself: lands commits in batches, pushes them and tidies up, finishes what an earlier helper left open, runs the package repair a new worktree hands it, and asks systemd's user manager for the unit it runs in.

pub mod repairs_the_service_runs_for_a_new_worktree;
