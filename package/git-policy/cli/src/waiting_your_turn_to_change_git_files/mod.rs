//! Git puts a lock file beside a file it changes;
//! this waits for those,
//! holds the one the commit helper needs,
//! finds who holds one and clears the ones a process that ended left,
//! asks Git the object questions a landing cannot answer from the files,
//! keeps a commit on the wrapper's own reference,
//! and decides whether a commit's writes wait for the disk.

pub mod asking_git_what_the_object_reader_would_not_answer;
pub mod clearing_the_locks_left_by_processes_that_have_ended;
pub mod deciding_whether_a_commit_waits_for_the_disk;
pub mod gathering_the_evidence_about_a_foreign_index_lock;
pub mod holding_the_index_lock_for_the_commit_service;
pub mod keeping_one_commit_on_the_wrappers_own_side_reference;
pub mod looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go;
pub mod the_state_a_landing_carries_with_its_task;
pub mod which_commands_write_the_index_and_what_came_of_a_wait;
