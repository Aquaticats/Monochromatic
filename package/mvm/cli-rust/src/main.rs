//! What:
//!     The not-yet-written hand-over of `mvm` to today's TypeScript program.
//! Why:
//!     This stub exists for the first commit,
//!     so the crate's tests are shown red before the hand-over lands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error('mvm: not implemented yet');
//! ```
fn main() {
    // What:     refuse with one line so no call is handed over.
    // Why:      every test that expects the real hand-over fails against this stub.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error('mvm: not implemented yet');
    // process.exit(1);
    // ```
    eprintln!("mvm: not implemented yet");
    // Exit nonzero so a caller sees no call ran.
    std::process::exit(1);
}
