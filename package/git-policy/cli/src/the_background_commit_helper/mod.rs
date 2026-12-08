//! The background helper itself: lands commits in batches, pushes them and tidies up, finishes what an earlier helper left open, runs the package repair a new worktree hands it, and asks systemd's user manager for the unit it runs in.

pub mod after_commit_work_of_the_service;
pub mod finishing_what_an_earlier_commit_service_left_open;
pub mod landing_commits;
pub mod talking_to_the_systemd_user_manager;
pub mod the_service_program;
