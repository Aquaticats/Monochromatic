//! What:
//!  What a service answers,
//!  and how long a command looks:
//!  the two bounds of one look,
//!  whether anything accepts a connection at an address,
//!  whether something at it greets in this program's protocol,
//!  and what a start's wait for that greeting came to.
//! Why:
//!   One connection is the whole of what a command learns about a service it did not start,
//!  and the answers have to stay apart:
//!  an address nobody holds,
//!  one a service holds and greets,
//!  one a service holds and says nothing on,
//!  and a service that ended between two looks.
//!  They live beside the start rather than inside it because the start's own file is at the
//!  repository linter's line bound (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Look = { accepts(address): boolean; answered(address): boolean; waitedFor(deadline): 'greeted' | 'ended' | 'not-yet' };
//! ```

/// What:
///  `signal_probe` asks whether a process number still names a live process,
///  sending signal zero.
/// Why:
///  A start ends its wait early when the process it started is gone,
///  which is one look and no connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalProbe } from './process_identity.js';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::signal_probe;
/// What:
///  `connect` makes one connection within its own ceiling,
///  `listen` reads one greeting line,
///  and `Heard` is what that read came to.
/// Why:
///  The connect and the read are the two waits one look is made of,
///  and each has a bound of its own in the module that owns the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, listen, Heard } from './service_client_listen_and_ask_to_retire.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Heard,
    connect,
    listen,
};
/// What:
///  `Bind` is where a worktree's service listens:
///  a socket file,
///  or the kernel's own name for it.
/// Why:
///  A look is made at the address the route chose,
///  and it never asks which kind it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bind } from './service_server.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// What:
///  `BufReader` reads a stream's lines through a buffer,
///  and `UnixStream` is one connection to a socket file.
/// Why:
///  A greeting is one line,
///  and a reader without a buffer would ask the kernel for it a byte at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReadStream } from 'node:fs';
/// ```
use std::io::BufReader;
use std::time::{
    Duration,
    Instant,
};

/// How often a wait looks for the service's greeting.
pub(crate) const GREETING_POLL: Duration = Duration::from_millis(25);

/// The most one connection waits for a greeting.
pub(crate) const GREETING_READ: Duration = Duration::from_secs(1);

/// What:
///  What a start's wait for the greeting came to.
/// Why:
///  A service that ended before it greeted is a start that can be made again,
///  and one that is merely silent at the bound is the state the caller reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waited = 'greeted' | 'ended' | 'not-yet';
/// ```
pub(crate) enum Waited {
    /// The service greeted at the address.
    Greeted,
    /// The process this command started ended before it greeted.
    Ended,
    /// The bound passed with nothing greeting.
    NotYet,
}

/// What:
///  Waits for a greeting until `deadline`,
///  and ends early when the process this command started is gone.
/// Why:
///  The number is the one the middle process reported,
///  so it names the service this command started or nothing;
///  reading whether it is alive only makes the wait shorter,
///  and a number the kernel hands to another process makes it longer,
///  which the deadline bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitsForAGreetingOf(address, deadline, launched) // 'greeted' | 'ended' | 'not-yet'
/// ```
pub(crate) fn waits_for_a_greeting_of(
    address: &Bind,
    deadline: Instant,
    launched: Option<i32>,
) -> Waited {
    loop {
        if answered(address) {
            return Waited::Greeted;
        }
        if let Some(number) = launched
            && !signal_probe(i64::from(number)).unwrap_or(true)
        {
            return Waited::Ended;
        }
        if Instant::now() >= deadline {
            return Waited::NotYet;
        }
        std::thread::sleep(GREETING_POLL);
    }
}

/// What:
///  Whether something accepts a connection at this address,
///  which a listening socket does whether or not its process will greet.
/// Why:
///  It is how a command tells "nothing is bound here" from "a service is bound and not answering yet",
///  and the second is never a reason to bind the name again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// accepts(address) // connect succeeds
/// ```
pub(crate) fn accepts(address: &Bind) -> bool {
    return match connect(address) {
        // The connection was made: a process holds this address.
        Ok(_stream) => true,
        // What: A connection the bound ended is still a process holding the address: its queue is full and it takes no more.
        // Why:  A full queue and an address nobody holds are different states of the world, and only the refusal says the
        //       second: a server started on the first would fail to bind, and the caller would be told a start that did not
        //       greet while a service was there.
        Err(error) => error.kind() == std::io::ErrorKind::TimedOut,
    };
}

/// What:
///  Whether something at this address greets a connection in this program's protocol.
/// Why:
///   A service of another release greets too,
///  and that is a service the client may reach and ask to retire;
///  only silence and a closed connection are "nothing serves here".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answered(address) // connect + read one line in 1 s
/// ```
pub(crate) fn answered(address: &Bind) -> bool {
    let Ok(stream) = connect(address) else {
        return false;
    };
    let _timeout = stream.set_read_timeout(Some(GREETING_READ));
    let mut reader: BufReader<std::os::unix::net::UnixStream> = BufReader::new(stream);
    return matches!(
        listen(&mut reader),
        Heard::Message(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome { .. }
        )
    );
}

/// What:
///  Waits,
///  bounded,
///  for the service to greet.
/// Why:
///  The wait has a deadline of its own rather than a count of tries,
///  and each look inside it is bounded too:
///  a connection is made within `CONNECT_CEILING` and a greeting is read within `GREETING_READ`,
///  so one look can cost seconds and never the whole wait.
///  The wait can outlast its bound by at most one look,
///  which is what the caller's own ceiling allows for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitsForAGreeting(address, bound) // a greeting before the bound
/// ```
#[cfg(test)]
pub(crate) fn waits_for_a_greeting(
    address: &Bind,
    bound: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    loop {
        if answered(address) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(GREETING_POLL);
    }
}
