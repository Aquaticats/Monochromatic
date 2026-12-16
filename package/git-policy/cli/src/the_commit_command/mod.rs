//! The git commit command:
//! prepares the commit aside,
//! asks the helper to land it and says what the service answered,
//! reads the line a client sent,
//! and runs the Git LFS step a typed push needs.

pub mod preparing_a_commit_and_running_the_git_it_needs;
pub mod reading_the_line_a_client_sent_as_a_message;
pub mod running_the_commit_command_and_saying_what_the_service_answered;
pub mod running_the_typed_push_upload_on_the_persons_own_terminal;
