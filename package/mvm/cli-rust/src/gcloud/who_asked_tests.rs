//! What:
//!  Runs two Google Cloud sizes commands at once in this one process,
//!  each with its own environment,
//!  and checks that each command answers from its own environment.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment must reach only that command.

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to the dispatcher,
///     `WhoAskedParts` builds one from a test's words and environment,
///     and `AskedToEnd` is the command's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Both commands run in this process with different parts,
/// so they must not share process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// Import the dispatcher's answer type and answer function.
/// What:
///     `answer` reads one command line from who asked and answers it,
///     and `Answer` says whether a command was answered or handed over.
///     Their siblings are the provider folders that answer each backend.
/// Why:
///     The dispatcher is the one place the command line reaches the Google Cloud folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the Google Cloud route reader.
/// What:
///     `network_route` reads the route a Google Cloud machine reaches the network on.
///     Its sibling is today's `gcloudNetworkRoute`.
/// Why:
///     Both programs must accept the same routes and refuse a removed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudNetworkRoute } from './config.ts';
/// ```
use crate::gcloud::gcloud_exec_ssh::network_route;

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the owned operating-system string type of one environment entry.
use std::ffi::OsString;

/// Import the barrier that releases both command threads together.
/// What:
///     `Barrier` holds threads until the stated count reaches it.
///     Its sibling `Mutex` guards data,
/// not a shared start moment.
/// Why:
///     Both commands must run while the other is in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.all([runA(), runB()])
/// ```
use std::sync::{
    Arc,
    Barrier,
};

/// Made-up machine type the first command's environment names.
const FIRST_MACHINE_TYPE: &str = "n4-standard-16";

/// Made-up machine type the second command's environment names.
const SECOND_MACHINE_TYPE: &str = "e2-standard-4";

/// One answered command's streams and status.
/// What:
///     `Answered` holds what the dispatcher printed on both streams and the exit status.
///     Its sibling is the hand-over answer,
/// which this control refuses.
/// Why:
///     Each concurrent command must answer itself instead of handing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered = { stdout: string; stderr: string; status: number };
/// ```
type Answered = (String, String, i32);

/// Make who asked for one Google Cloud sizes command naming a machine type in its environment.
/// What:
///     `who_for_sizes` builds the words and environment for one command.
///     Its sibling is the second command built with the other machine type.
/// Why:
///     Two commands in one process differ only in the environment that names their machine type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForSizes(machineType: string): WhoAsked { ... }
/// ```
fn who_for_sizes(machine_type: &str) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  its machine-type variable names the type its refusal must quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map([['MVM_GCLOUD_MACHINE_TYPE', machineType]]);
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(
        OsString::from("MVM_GCLOUD_MACHINE_TYPE"),
        OsString::from(machine_type),
    );
    // What: the command's caller with the sizes words and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'gcloud', 'sizes', '--vcpus', '1'], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            OsString::from("--backend"),
            OsString::from("gcloud"),
            OsString::from("sizes"),
            OsString::from("--vcpus"),
            OsString::from("1"),
        ],
        environment,
        working_folder: Option::None,
        home: Option::None,
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Make who asked for one command with only a network route in its environment.
/// What:
///     `who_with_route` builds the words and environment for one `exec` command.
///     Its sibling is the process's own caller.
/// Why:
///     The route reader reads the route from the caller's environment alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoWithRoute(route: string): WhoAsked { ... }
/// ```
fn who_with_route(route: &str) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  its route variable names the route the reader must judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map([['MVM_GCLOUD_NETWORK', route]]);
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(
        OsString::from("MVM_GCLOUD_NETWORK"),
        OsString::from(route),
    );
    // What: the command's caller with the exec words and its own environment.
    // Why:  the route reader reads only this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'gcloud', 'exec', 'dev', '--', 'true'], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            OsString::from("--backend"),
            OsString::from("gcloud"),
            OsString::from("exec"),
            OsString::from("dev"),
            OsString::from("--"),
            OsString::from("true"),
        ],
        environment,
        working_folder: Option::None,
        home: Option::None,
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// The route reader accepts only the two external-address routes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only iap-external-ip and external-ip are routes', () => { ... });
/// ```
#[test]
fn network_route_accepts_only_the_two_external_address_routes() {
    assert_eq!(
        network_route(&who_with_route("")),
        Some(String::from("iap-external-ip")),
    );
    assert_eq!(
        network_route(&who_with_route("iap-external-ip")),
        Some(String::from("iap-external-ip")),
    );
    assert_eq!(
        network_route(&who_with_route("external-ip")),
        Some(String::from("external-ip")),
    );
    assert_eq!(network_route(&who_with_route("iap-nat")), Option::None);
    assert_eq!(network_route(&who_with_route("not-a-route")), Option::None);
}

/// Run one command line in this process and answer its streams and status.
/// What:
///     `answered` calls the dispatcher and answers its answered streams and status,
///     or an error word when the call handed over.
///     Its sibling is the dispatcher answer `Answer`.
/// Why:
///     The control wants one answered command,
/// never a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answered(who: WhoAsked): Answered | Error { ... }
/// ```
fn answered(who: &WhoAsked) -> Result<Answered, String> {
    // What: the dispatcher's answer to this command line.
    // Why:  only the answered variant proves the Google Cloud folder used this caller's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = answerCommandLine(who);
    // ```
    let found: Answer = answer_command_line(who);
    return match found {
        // Both streams and the status are the answer this command produced.
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        // Any other answer means the call did not reach this caller's own environment.
        _ => Err(String::from("the command was not answered")),
    };
}

/// Two commands at once in one process each answer from their own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two gcloud commands at once keep their environments apart', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_answer_from_their_own_environment() {
    // What: the first command's caller.
    // Why:  its environment names the first machine type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstWho = whoForSizes(FIRST_MACHINE_TYPE);
    // ```
    let first_who: WhoAsked = who_for_sizes(FIRST_MACHINE_TYPE);
    // What: the second command's caller.
    // Why:  its environment names the second machine type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondWho = whoForSizes(SECOND_MACHINE_TYPE);
    // ```
    let second_who: WhoAsked = who_for_sizes(SECOND_MACHINE_TYPE);
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Barrier(2);
    // ```
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    // What: the first command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstStart = start;
    // ```
    let first_start: Arc<Barrier> = Arc::clone(&start);
    // What: the second command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondStart = start;
    // ```
    let second_start: Arc<Barrier> = Arc::clone(&start);
    // What: the first command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstResult = Promise.resolve().then(() => { start.wait(); return answered(firstWho); });
    // ```
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    // What: the second command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondResult = Promise.resolve().then(() => { start.wait(); return answered(secondWho); });
    // ```
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    // What: what each command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own machine type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstResult = await firstThread;
    // ```
    let first_result: Result<Answered, String> = match first_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    // What: what the second command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own machine type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondResult = await secondThread;
    // ```
    let second_result: Result<Answered, String> = match second_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    // What: the first command's answer.
    // Why:  the first thread must have answered rather than handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(firstResult).toEqual(...);
    // ```
    let first_answer: Answered = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    // What: the second command's answer.
    // Why:  the second thread must have answered rather than handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(secondResult).toEqual(...);
    // ```
    let second_answer: Answered = match second_result {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 1);
    assert_eq!(second_answer.2, 1);
    assert_eq!(first_answer.0, "");
    assert_eq!(second_answer.0, "");
    assert!(first_answer.1.contains(FIRST_MACHINE_TYPE));
    assert!(second_answer.1.contains(SECOND_MACHINE_TYPE));
    assert!(!first_answer.1.contains(SECOND_MACHINE_TYPE));
    assert!(!second_answer.1.contains(FIRST_MACHINE_TYPE));
}
