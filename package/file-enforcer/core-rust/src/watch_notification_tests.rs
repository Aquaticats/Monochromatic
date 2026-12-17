//! What:
//!  Tests for the notification arguments and the bounded process attempt of `watch_notification`.
//! Why:
//!  A desktop notification must name the edited file as one argument,
//!  succeed when a command exits zero,
//!  and be killed and reported as not taken when the command is missing or outlives its bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch notification', () => { it('names the path as one word', () => { ... }); });
//! ```

/// What:
///  Imports the arguments builder,
///  the bounded runner and both constants from the module under test.
/// Why:
///  The tests check the private helpers directly beside the module that calls them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watchNotification from './watchNotification';
/// ```
use super::*;

/// The arguments name the application and the edited path as separate words,
/// and no urgency:
/// the desktop keeps a critical notification on the screen until somebody closes it.
#[test]
fn the_arguments_name_the_path_as_one_word() {
    let arguments = notification_arguments("CLAUDE.md");
    assert_eq!(
        arguments,
        vec![
            "--app-name=file-enforcer",
            "file-enforcer: write protected",
            "\"CLAUDE.md\" was modified externally and has been reverted.",
        ]
    );
}

/// A command that exits zero is reported as taken;
/// a program that does not exist is reported as not taken without panicking.
#[test]
fn a_present_command_succeeds_and_a_missing_one_fails_quietly() {
    assert!(run_notification(
        "/bin/true",
        &[],
        Duration::from_secs(2),
    ));
    assert!(!run_notification(
        "/nonexistent/file-enforcer-notify-send",
        &[],
        Duration::from_secs(2),
    ));
}

/// A child that outlives its bound is killed and reported as not taken.
#[test]
fn a_child_that_outlives_its_bound_is_killed() {
    let started = Instant::now();
    assert!(!run_notification(
        "/bin/sleep",
        &["30".to_string()],
        Duration::from_millis(100),
    ));
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the bound ended the child without waiting for its sleep"
    );
}
