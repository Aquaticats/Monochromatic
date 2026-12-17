//! What:
//! The program entry point.
//! Why:
//! It hands the command line to the library and exits with its code.
/// Starts the program and exits with the library's code.
fn main() {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let exit_code: i32 = before_enter::run_cli(arguments);
    std::process::exit(exit_code);
}
