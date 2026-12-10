//! The messages, log lines and saved still-to-do notes that pass between a command and the background commit helper: the protocol lines and the sentence of each failure, the note of a held commit and the scratch an open batch keeps, the socket paths and unit names of one instance, how a command reaches, starts and ends a helper, how a control ends or holds it, and how a commit's records reach the disk.

pub mod reaching_the_service_of_a_worktree;
