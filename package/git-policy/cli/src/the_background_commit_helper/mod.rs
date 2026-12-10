//! The background helper itself: lands commits in batches, pushes them and tidies up, settles the batches an earlier helper accepted and retires the units it left, runs one command and the package repair a new worktree hands it, keeps what it holds while it lands and sweeps up after the services of removed worktrees, runs the steps of one ZFS add, and asks systemd's user manager for the unit it runs in.

pub mod landing_commits;
