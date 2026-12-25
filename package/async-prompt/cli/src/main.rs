//! What:
//! Where the program starts.
//! Why:
//! It only hands the arguments to the library,
//! so everything else can be tested without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(runCli(process.argv));
//! ```

/// What:
/// Runs the command line and ends the program with its exit code.
/// Why:
/// The operating system reads the exit code of this process,
/// and a shell hook goes on when it is zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   process.exit(runCli(process.argv));
/// }
/// ```
fn main() {
    // What:
    // `std::env::args_os()` gives every argument as the operating system passed it.
    // `Vec<std::ffi::OsString>` is the growable owned list they are collected into;
    // its siblings are the borrowed slice `&[OsString]` and the fixed array `[OsString; N]`.
    // `OsString` is the operating system's own text type;
    // its sibling `String` would refuse an argument holding bytes that are not valid UTF-8.
    // `.collect()` builds the list from the iterator `args_os` returns.
    // Why:
    // The library takes one owned list,
    // and a `Vec` is what grows while `args_os` yields its arguments one at a time;
    // a fixed array cannot hold a count known only at run time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node gives process.argv as a plain string array; it never exposes non-UTF-8 argument bytes.
    // const arguments_: string[] = process.argv;
    // ```
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    // TEMPORARY, not to be merged: `render` waits as long as the variable says, to make this build slower.
    if arguments.get(1).is_some_and(|word| return word == "render") {
        let micros: u64 = std::env::var("ASYNC_PROMPT_SLOW_RENDER_MICROS")
            .ok()
            .and_then(|text| return text.parse::<u64>().ok())
            .unwrap_or(0);
        std::thread::sleep(std::time::Duration::from_micros(micros));
    }
    // What:
    // `run_cli` reads the arguments and hands back the number to exit with.
    // `i32` is a signed 32-bit integer, the type `std::process::exit` takes;
    // its siblings `u32` and `i64` would need a conversion before it.
    // Why:
    // The binary holds no parsing of its own,
    // so the library can be tested without starting a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitCode: number = runCli(arguments_);
    // ```
    let exit_code: i32 =
        async_prompt::reading_the_command_line::running_the_command_line::run_cli(arguments);
    // What:
    // `std::process::exit` ends the process at once with the given status.
    // Why:
    // The shell reads this status to learn whether the program did what was asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(exitCode);
    // ```
    std::process::exit(exit_code);
}
