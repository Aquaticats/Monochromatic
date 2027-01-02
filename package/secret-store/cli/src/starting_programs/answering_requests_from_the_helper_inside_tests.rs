//! What:
//! Tests that the helper inside the container answers one request when no thread can be started.
//! Why:
//! A refused thread is one refused client inside the container too,
//! never a helper that dies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a process in the containers network', () => {});
//! ```

/// What:
/// Reading the answer that comes back over the request connection.
/// Why:
/// The helper inside writes the failure as one line on the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::Read;

/// What:
/// Files and folders.
/// Why:
/// The child helper reports its answer through a file the parent reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Starting the helper process and using its streams.
/// Why:
/// A resource limit belongs to a whole process,
/// so the test gives it to a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// A pair of connections on this computer.
/// Why:
/// The helper inside answers one request over such a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// A folder for one test.
/// Why:
/// The child helper reports its answer through a file in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// A length of time.
/// Why:
/// Nothing in the test waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// Waiting a little between reads of the answer file.
/// Why:
/// The child writes the file after it is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout } from 'node:timers/promises';
/// ```
use std::thread;

/// What:
/// The function under test.
/// Why:
/// It answers one request of the other helper,
/// or refuses that one client when no thread can be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTheRequestOnItsOwnThread } from './a_process_in_the_containers_network.ts';
/// ```
use super::answer_the_request_on_its_own_thread;

/// What:
/// The one line every refused connection at the door gets.
/// Why:
/// The helper inside the container refuses its client with the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSAL_SENTENCE } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::REFUSAL_SENTENCE;

/// What:
/// How long the door waits for a request or an answer.
/// Why:
/// The helper inside answers one request with the same bound as the door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAITING_LIMIT } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::WAITING_LIMIT;

/// What:
/// The environment variable that names the folder the child writes its answer in.
/// Why:
/// The child's process limit is set before the helper's own code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_VARIABLE = 'SR_DOOR_INNER_THREAD_TEST_FOLDER';
/// ```
const FOLDER_VARIABLE: &str = "SR_DOOR_INNER_THREAD_TEST_FOLDER";

/// What:
/// The name of the file the child writes its answer in.
/// Why:
/// The parent reads the answer from the file once the child wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_FILE = 'answer';
/// ```
const ANSWER_FILE: &str = "answer";

/// What:
/// How long the test waits for the child's answer file.
/// Why:
/// No test waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_DEADLINE = 5000;
/// ```
const CHILD_DEADLINE: Duration = Duration::from_secs(5);

/// What:
/// The full name of the ignored child helper test.
/// Why:
/// The test starts itself again to run that one test in a fresh process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childRole(): string;
/// ```
fn child_role() -> String {
    let module = module_path!();
    let without_crate = module.strip_prefix("secret_store::").unwrap_or(module);
    return format!("{without_crate}::answers_a_request_when_the_system_gives_no_thread");
}

/// What:
/// The child process that answers one request with no thread left to start.
/// Why:
/// Its answer must be the refusal line rather than a panic that ends the helper.
#[test]
#[ignore = "run as a helper process by the refused thread test"]
fn answers_a_request_when_the_system_gives_no_thread() {
    let Ok(folder_text) = std::env::var(FOLDER_VARIABLE) else {
        return;
    };
    let folder = std::path::PathBuf::from(folder_text);
    let wanted = libc::rlimit {
        rlim_cur: 1,
        rlim_max: 1,
    };
    // SAFETY: this is a fresh helper process and `wanted` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NPROC, &raw const wanted) },
        0
    );
    let answer_file = folder.join(ANSWER_FILE);
    let (near, mut far) = UnixStream::pair().expect("a request pair is made");
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        answer_the_request_on_its_own_thread(near, WAITING_LIMIT);
    }));
    if caught.is_err() {
        fs::write(&answer_file, "panicked").expect("the answer file is written");
        return;
    }
    let _ = far.set_read_timeout(Some(CHILD_DEADLINE));
    let mut answer = [0u8; 256];
    let read = match far.read(&mut answer) {
        Ok(read) => read,
        Err(problem) => {
            fs::write(&answer_file, format!("read failed: {problem}"))
                .expect("the answer file is written");
            return;
        }
    };
    fs::write(&answer_file, &answer[..read]).expect("the answer file is written");
}

/// What:
/// A request that meets a helper with no thread left gets the refusal line.
/// Why:
/// The system refusing a thread must refuse that one client with words,
/// not end the helper.
#[test]
fn a_request_when_no_thread_can_be_started_gets_the_refusal_line() {
    let folder = fixture("door-inner-thread");
    let answer_file = folder.join(ANSWER_FILE);
    let role = child_role();
    let program = std::env::current_exe().expect("the test binary path");
    let mut child = Command::new(program)
        .args([
            "--ignored",
            "--nocapture",
            "--exact",
            &role,
            "--test-threads=1",
        ])
        .env(FOLDER_VARIABLE, &folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the helper child starts");
    let started = Instant::now();
    while !answer_file.is_file() {
        if started.elapsed() > CHILD_DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "the helper inside the container gave no answer when no thread could be started"
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    let answer = fs::read_to_string(&answer_file).expect("the answer file is read");
    let wanted = format!("E{REFUSAL_SENTENCE}\n");
    assert_eq!(
        answer, wanted,
        "a refused thread answers the one request with the refusal line"
    );
}
