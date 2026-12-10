//! Git puts a lock file beside a file it changes; this waits for those, holds the one the commit helper needs, finds who holds one and clears the ones a process that ended left, asks Git the object questions a landing cannot answer from the files, keeps a commit on the wrapper's own reference, and decides whether a commit's writes wait for the disk.

pub mod asking_git_what_the_object_reader_would_not_answer;
pub mod deciding_whether_a_commit_waits_for_the_disk;
pub mod holding_the_index_lock_for_the_commit_service;
pub mod keeping_one_commit_on_the_wrappers_own_side_reference;
pub mod the_state_a_landing_carries_with_its_task;
