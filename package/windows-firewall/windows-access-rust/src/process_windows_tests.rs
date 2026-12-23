//! Controls for listing running programs and resolving a process id to its image.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// The running program list contains this test executable,
/// and its path resolves by pid.
#[test]
fn running_programs_contains_this_process() {
    let executable = std::env::current_exe().expect("this test's executable path");
    let executable_text = executable.to_string_lossy().to_string();
    let expected = executable_text.to_lowercase();
    let programs = running_programs().expect("listing running programs");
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
    assert_eq!(process_image(4), ListeningProgram::System);
}
