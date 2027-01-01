//! What:
//! How long an open terminal keeps the service there.
//! Why:
//! Too short is a service that starts anew under whoever works,
//! and too long is one that never stops.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('open terminals', () => {});
//! ```

/// What:
/// Other programs.
/// Why:
/// `cat` takes the place of a terminal,
/// because it ends when its input does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// What:
/// Sharing one value.
/// Why:
/// The service shares both parts in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::sync::Arc;

/// What:
/// A length of time.
/// Why:
/// The tests wait for quiet and give up after a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// Giving up on something that takes too long.
/// Why:
/// A service that stays is one that never says it is quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `AbortSignal.timeout()`.
/// ```
use tokio::time::timeout;

/// What:
/// The type under test.
/// Why:
/// It watches the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenTerminals } from './terminals_that_are_open.ts';
/// ```
use super::OpenTerminals;

/// What:
/// A program with its number and its start,
/// and counting what the service is doing.
/// Why:
/// The one is watched and the other says what came of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '../making_stand_ins/programs_that_are_running.ts';
/// ```
use crate::{
    making_stand_ins::programs_that_are_running::RunningProgram,
    passing_requests_on::how_busy_it_is::Work,
};

/// How long nothing may happen before the service would stop.
const QUIET: Duration = Duration::from_millis(1);

/// How long a test looks whether the service stays.
const A_WHILE: Duration = Duration::from_millis(200);

/// When a test gives up.
const TOO_LONG: Duration = Duration::from_secs(20);

/// The service stays while the terminal is open,
/// also when it asked twice,
/// and can stop when it is closed.
#[tokio::test]
async fn it_stays_until_the_terminal_is_closed() {
    let mut terminal: Child = Command::new("cat")
        .stdin(Stdio::piped())
        .spawn()
        .expect("starts");
    let program = RunningProgram::look_up(terminal.id())
        .expect("can look")
        .expect("runs");
    let work: Arc<Work> = Arc::new(Work::default());
    let terminals: Arc<OpenTerminals> = Arc::new(OpenTerminals::default());
    terminals.stay_for(program, &work);
    terminals.stay_for(program, &work);
    assert_eq!(terminals.list().len(), 1);
    timeout(A_WHILE, work.nothing_for(QUIET))
        .await
        .expect_err("stays");
    drop(terminal.stdin.take());
    timeout(TOO_LONG, work.nothing_for(QUIET))
        .await
        .expect("can stop");
    assert!(terminals.list().is_empty());
    terminal.wait().expect("ended");
}

/// Another program that got the same number does not keep the service.
#[tokio::test]
async fn an_old_number_does_not_count() {
    let own = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("runs");
    let before = RunningProgram {
        started: own.started - 1,
        ..own
    };
    let work: Arc<Work> = Arc::new(Work::default());
    let terminals: Arc<OpenTerminals> = Arc::new(OpenTerminals::default());
    terminals.stay_for(before, &work);
    timeout(TOO_LONG, work.nothing_for(QUIET))
        .await
        .expect("can stop");
    assert!(terminals.list().is_empty());
}
