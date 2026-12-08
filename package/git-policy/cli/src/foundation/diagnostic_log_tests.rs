//! Controls for the door over a diagnostic line's words:
//! with the verbose switch on,
//! a debug record and a warning reach standard error with the userinfo of a URL masked,
//! and with it off only the warning appears.
//!
//! The words themselves are controlled beside the file that holds them
//! (`the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote_tests.rs`):
//! one line per record,
//! the exact values the two switches answer to,
//! and the userinfo staying off a line.

use super::*;

/// The user and the password of the URL in the fake Git output;
/// neither is a real credential.
const FAKE_USER: &str = "fake-user";
/// The fake password,
/// short enough that the repository scanner's `url-userinfo-credential` rule does not match it.
const FAKE_PASSWORD: &str = "fakepass1";

/// What Git says when a remote refuses:
/// its words carry the remote's URL with userinfo.
///
/// A copy of the function of the same name beside the words' own control:
/// the two controls sit in two sidecars after the words moved out of this file,
/// and neither sidecar reaches the other's items.
fn git_words_naming_a_remote() -> String {
    return format!(
        "git fetch said: fatal: unable to access 'https://{FAKE_USER}:{FAKE_PASSWORD}@example.invalid/team/repo.git/': 403"
    );
}

/// The variable that marks the child process of the stream controls.
const CHILD_VARIABLE: &str = "CLI_GIT_DIAGNOSTIC_CHILD";

/// What the child prints,
/// so the parent can tell that its stream was read.
const CHILD_TAG: &str = "streamControl";

/// The body the parent starts in a child:
/// it prints one debug and one warning line carrying Git's words.
/// Run without the child's variable it returns at once and checks nothing.
#[test]
fn child_prints_a_debug_and_a_warning_line_naming_a_remote() {
    if std::env::var_os(CHILD_VARIABLE).is_none() {
        return;
    }
    debug(CHILD_TAG, git_words_naming_a_remote().as_str());
    warn(CHILD_TAG, git_words_naming_a_remote().as_str());
}

/// Standard error of a child that runs the test binary on `child_prints_a_debug_and_a_warning_line_naming_a_remote`,
///  with the verbose switch set or removed.
fn child_stderr(verbose: bool) -> String {
    let module: &str = module_path!();
    let path: String = format!(
        "{}::child_prints_a_debug_and_a_warning_line_naming_a_remote",
        module
            .split_once("::")
            .map_or(module, |(_, rest)| return rest)
    );
    let mut environment: Vec<(&str, &std::ffi::OsStr)> =
        vec![(CHILD_VARIABLE, std::ffi::OsStr::new("1"))];
    if verbose {
        environment.push(("MONOCHROMATIC_VERBOSE", std::ffi::OsStr::new("true")));
    }
    // The warning switch is never inherited, and neither is the verbose one in the arm that must run without it.
    let mut cleared: Vec<&str> = vec!["MONOCHROMATIC_WARN"];
    if !verbose {
        cleared.push("MONOCHROMATIC_VERBOSE");
    }
    // The child's pass is this control's assertion; what this reads is its standard error.
    let output: std::process::Output =
        crate::testing::child_test_process::passed(crate::testing::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: environment.as_slice(),
            cleared_environment: cleared.as_slice(),
            ..crate::testing::child_test_process::ChildTest::default()
        });
    return String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
}

/// With the verbose switch on,
/// the debug line Git's words ride in reaches standard error with the userinfo masked;
///  the warning line is masked too,
///  and with the switch off only the warning appears.
#[test]
fn git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo() {
    let verbose: String = child_stderr(true);
    let debug_line: &str = verbose
        .lines()
        .find(|line| return line.starts_with("[debug]"))
        .expect(verbose.as_str());
    assert!(debug_line.contains(CHILD_TAG), "{verbose}");
    assert!(debug_line.contains("403"), "{verbose}");
    assert!(
        verbose
            .lines()
            .any(|line| return line.starts_with("[warn]")),
        "{verbose}"
    );
    assert!(!verbose.contains(FAKE_USER), "{verbose}");
    assert!(!verbose.contains(FAKE_PASSWORD), "{verbose}");
    assert!(
        verbose.contains(crate::lfs::lfs_output_mask_url_parts::CREDENTIALS_MASK),
        "{verbose}"
    );
    // The positive control for the switch: without it the debug line is absent, so the line above came from the switch.
    let quiet: String = child_stderr(false);
    assert!(
        !quiet.lines().any(|line| return line.starts_with("[debug]")),
        "{quiet}"
    );
    assert!(
        quiet.lines().any(|line| return line.starts_with("[warn]")),
        "{quiet}"
    );
    assert!(!quiet.contains(FAKE_PASSWORD), "{quiet}");
}

/// The tag the event of the layer's own control states,
///  so the line it reads can be told from every other line of the run.
const LAYER_TAG: &str = "outputLayer";

/// What:
///  The program's own field of every line,
///  which this control states in its own process and then holds the layer to.
/// Why:
///  The layer takes the field from the process's words,
///  and so would a builder called with those words:
///  a comparison of the two could not tell a layer that dropped the field from one that kept it.
///  Stated here and written out below,
///  the literal is the independent value,
///  and a layer that passed another word fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_FIELD = 'monochromatic-git-policy-cli';
/// ```
const THE_PROGRAMS_FIELD: &str = "monochromatic-git-policy-cli";

/// What:
///  The longest a caller waits for its own line in this control,
///  which none of its assertions is about.
/// Why:
///  The words a process states carry the bound as well as the field,
///  and a bound no line here reaches keeps the queue's wait out of what this control measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BOUND_NO_LINE_REACHES = 250;
/// ```
const A_BOUND_NO_LINE_REACHES: std::time::Duration = std::time::Duration::from_millis(250);

/// A tab is a control character:
///  a line that kept it would let one record start a second column,
///  or reach a terminal as a cursor motion.
const A_CONTROL_CHARACTER: &str = "\t";

/// What:
///  `the_time_of_a_line(level, line)` is the time a line of one level states,
///  or nothing when the line is not a line of that level in this layer's shape.
/// Why:
///  The layer stamps the time at the moment the event reaches it,
///  so the expected line can be rebuilt only from the time the line itself carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTimeOfALine = (level, line) => new RegExp(`^\\[${level}\\] \\[([^\\]]+)\\] `).exec(line)?.[1];
/// ```
fn the_time_of_a_line(
    level: &str,
    line: &str,
) -> Option<String> {
    // The line's own opening, which names its level and then its time.
    let after_the_level: &str = line.strip_prefix(format!("[{level}] [").as_str())?;
    // The line's own time, which the layer stamps at the moment the event reaches it.
    let (time, _rest): (&str, &str) = after_the_level.split_once("] ")?;
    return Some(String::from(time));
}

/// A line said through the output layer is the line the builder builds,
///  with the userinfo of the URL hidden and the control character a space.
#[test]
fn a_line_said_through_the_output_layer_is_the_line_the_builder_builds_with_the_userinfo_hidden() {
    // This thread's record, cleared so the line read below is this control's own.
    let _cleared: Vec<String> =
        crate::foundation::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    // The words this process's diagnostics are said under, stated as this program's start states them.
    crate::foundation::diagnostic_lines_off_the_calling_thread::state_the_words(
        crate::foundation::diagnostic_lines_off_the_calling_thread::DiagnosticWords {
            message_prefix: THE_PROGRAMS_FIELD,
            longest_wait: A_BOUND_NO_LINE_REACHES,
        },
    );
    // The field the layer will take, which this control's own process now holds, so the compare can fail on it.
    assert_eq!(
        prefix(),
        THE_PROGRAMS_FIELD,
        "this control's process states no program field, so the comparison below could not fail on it"
    );
    // The program's one output, installed before the event, as this program's start installs it.
    install_the_output_layer();
    // A message holding a URL with a user and a password, then one control character, then words.
    let message: String = format!(
        "git fetch said: https://{FAKE_USER}:{FAKE_PASSWORD}@example.invalid/team/repo.git/{A_CONTROL_CHARACTER}after the control character"
    );
    // One line of each of the two levels this crate says with a message, in the order they are said.
    tracing::warn!(tag = LAYER_TAG, message = message.as_str());
    tracing::error!(tag = LAYER_TAG, message = message.as_str());
    let said: Vec<String> =
        crate::foundation::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    assert_eq!(
        said.len(),
        2,
        "two lines said through the output layer reached the record {said:?}, and a line said through the layer is one line of the queue's"
    );
    for (index, level) in ["warn", "error"].iter().enumerate() {
        // The line itself, which is the subject of every assertion below.
        let line: &str = said[index].as_str();
        // The line's own time, which the layer stamped when the event reached it, so the builder rebuilds the rest.
        let time: String =
            the_time_of_a_line(level, line).expect("a line of this layer's shape at its level");
        let expected: String = diagnostic_line(
            level,
            time.as_str(),
            THE_PROGRAMS_FIELD,
            LAYER_TAG,
            message.as_str(),
        );
        assert_eq!(
            line, expected,
            "the layer's {level} line is not the line the builder builds for the same event"
        );
        assert!(
            line.contains(LAYER_TAG),
            "the line does not carry the event's tag: {line}"
        );
        assert!(
            !line.contains(FAKE_USER) && !line.contains(FAKE_PASSWORD),
            "the line carries the URL's userinfo: {line}"
        );
        assert!(
            line.contains(crate::lfs::lfs_output_mask_url_parts::CREDENTIALS_MASK),
            "the line does not say that the userinfo was hidden: {line}"
        );
        assert!(
            !line.contains(A_CONTROL_CHARACTER),
            "the line carries the control character: {line:?}"
        );
        assert!(
            line.contains("after the control character"),
            "the words after the control character are gone: {line}"
        );
    }
}
