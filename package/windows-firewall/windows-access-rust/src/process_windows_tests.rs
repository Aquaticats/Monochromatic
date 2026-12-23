//! Controls for listing running programs and resolving a process id to its image.

/// What:
///     `use super::*;` pulls every name of `process_windows.rs` into this test module,
///     the functions `running_programs` and `process_image` and the enum `ListeningProgram`,
///     with its private helpers included.
/// Why:
///     The control below lists running programs on Windows and looks this test process up by pid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as processWindows from './process_windows.ts';
/// ```
use super::*;

/// The running program list contains this test executable,
/// and its path resolves by pid.
#[test]
fn running_programs_contains_this_process() {
    // What:     `std::env::current_exe()` returns this test program's path in a `Result`,
    //           `.expect("...")` unwraps it and `.to_string_lossy().to_string()` copies it into owned text,
    //           replacing any unrepresentable character with `U+FFFD`.
    // Why:      The test compares Windows' view of the running program against its own path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executableText = process.execPath;
    // ```
    let executable = std::env::current_exe().expect("this test's executable path");
    let executable_text = executable.to_string_lossy().to_string();
    // `.to_lowercase()` gives the case-insensitive text Windows paths compare equal on.
    let expected = executable_text.to_lowercase();
    let programs = running_programs().expect("listing running programs");
    // What:     `.iter().any(|path| return path.to_lowercase() == expected)` walks the listed paths,
    //           the closure returns whether one matches after lowercasing.
    // Why:      The path must appear although Windows reports it in its own casing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(programs.some((path) => path.toLowerCase() === expected));
    // ```
    assert!(
        programs
            .iter()
            .any(|path| return path.to_lowercase() == expected)
    );
    // `match` unwraps the named program path this test process must have.
    let own = match process_image(std::process::id()) {
        ListeningProgram::Named(path) => path,
        other => panic!("this process should be named, got {other:?}"),
    };
    assert_eq!(own.to_lowercase(), expected);
    // `process_image(4)` looks pid 4 up; Windows always runs the kernel there,
    // so the answer must be the `ListeningProgram::System` variant.
    assert_eq!(process_image(4), ListeningProgram::System);
}
