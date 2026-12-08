//! Git puts a lock file beside a file it changes; this waits for those, holds the one the commit helper needs, and finds who holds one.

pub mod holding_the_index_lock_for_the_commit_service;
