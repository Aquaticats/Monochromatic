//! The programs a machine's start and shutdown run to reconnect worktree clones,
//! the dataset the checkout sits on,
//! and what a program reads from a machine or writes to one:
//! the per-person service manager over the session bus,
//! the errno and reason words a status line carries,
//! a Git settings file's text,
//! the directory a `.git` pointer file names,
//! a review's credential,
//! the limits of the saved copies,
//! and the name a worktree's commit helper answers to.

pub mod naming_the_commit_service_of_each_worktree_from_its_git_folder;
pub mod reading_the_git_directory_a_pointer_file_names;
pub mod reading_the_limits_of_the_saved_copies;
pub mod talking_to_the_per_person_service_manager_over_the_session_bus;
pub mod the_boot_units_that_reconcile_zfs_clones;
pub mod the_dataset_the_checkout_sits_on;
pub mod the_errno_and_reason_words_a_status_line_carries;
pub mod the_review_credential_that_hides_its_value;
pub mod turning_the_text_of_a_git_settings_file_into_entries;
