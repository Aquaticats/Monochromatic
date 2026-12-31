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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// Does what was typed and ends with its exit code.
/// Why:
/// Scripts look at that code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(runCli(process.argv));
/// ```
fn main() {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let code: i32 = secret_store::doing_what_is_asked::command_line::run_cli(arguments);
    std::process::exit(code);
}
