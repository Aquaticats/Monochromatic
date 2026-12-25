//! What:
//!  What a service answers,
//!  and how long a command looks:
//!  the two bounds of one look,
//!  whether anything accepts a connection at an address,
//!  and whether something at it greets in this program's protocol.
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
//! type Look = { accepts(address): boolean; answered(address): boolean };
//! ```

/// What:
///  `ANSWER_POLL` is how often the program library's wait for a server asks whether it answers.
/// Why:
///  The waits of this wrapper look at the service at the same cadence as the start itself does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANSWER_POLL } from 'monochromatic-starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::ANSWER_POLL;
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
use std::time::Duration;

/// How often a wait of this wrapper looks at the service:
/// the cadence of the start's own wait for its greeting.
pub(crate) const GREETING_POLL: Duration = ANSWER_POLL;

/// The most one connection waits for a greeting.
pub(crate) const GREETING_READ: Duration = Duration::from_secs(1);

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
