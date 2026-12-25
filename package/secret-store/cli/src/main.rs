//! What:
//! Where the `secret` program starts.
//! Why:
//! It only hands over to the library,
//! so everything else can be tested without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(runCli(process.argv));
//! ```

/// What:
/// Ends the program with a failure until the commands exist.
/// Why:
/// A program that does nothing must not look as if it had worked.
fn main() {
    eprintln!("secret: no command is built yet");
    std::process::exit(1);
}
