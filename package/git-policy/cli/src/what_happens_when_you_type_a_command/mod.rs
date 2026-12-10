//! Where this program starts: the first stop of a typed command, which reads what was typed and hands it to the real Git, runs another part or refuses and says why, and the background commit service at work as a mode of the same program.

pub mod reading_a_typed_command_and_deciding_what_runs;
