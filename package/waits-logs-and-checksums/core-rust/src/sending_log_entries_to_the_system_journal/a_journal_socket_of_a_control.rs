//! What:
//!  The journal socket one control binds so it can read back the entry a shipped call sends,
//!  and the readers that turn one entry and one `blocker-ended` line into the pairs they carry.
//! Why:
//!  A shipped call sends its entry to the socket `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` names
//!  (`keeping_a_line_the_wrapper_printed_in_the_journal/client_journal.rs`),
//!  so a control that proves what an ending records binds exactly that socket,
//!  and this account's journal is written by nothing here.
//!  The name reaches a shipped call through this process's environment,
//!  which no control of a threaded run may set in the run's own process,
//!  so a control runs its body in a child of the test binary
//!  (`process_wide_state_child_test_support.rs`) and hands that child the name this file builds.
//!  The entry's facts and the line's are read as pairs,
//!  so one list of names says whether the two carry the same fact with the same value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const named = aSocketName('one-ending');
//! runTheBodyWithAnEnvironmentOfItsOwn(module, control, [[SOCKET_SWITCH, named]], [], () => {
//!   const socket = theSocketOfTheEntry();
//!   const entry = theOneEntry(socket);
//! });
//! ```

/// The switch value that names the socket a control binds.
use crate::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
/// The ordered map that holds one entry's fields and one line's pairs keyed by name.
use std::collections::BTreeMap;
/// The Linux extension that builds an abstract socket address from a name.
use std::os::linux::net::SocketAddrExt;
/// The datagram socket and its address type that the control binds and reads.
use std::os::unix::net::{
    SocketAddr,
    UnixDatagram,
};
/// The read waits that bound a control's wait for an entry or for nothing.
use std::time::Duration;

/// What:
///  The three fields every entry carries,
///  besides the ones this crate names:
///  `PRIORITY`,
///  `SYSLOG_IDENTIFIER`,
///  and `MESSAGE`.
/// Why:
///  A control that counted only the crate's own fields would pass on an entry that carried a
///  fourth field the line never had,
///  so the count a control asserts is this number and one for each fact of the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROTOCOLS_OWN_FIELDS = 3;
/// ```
pub const THE_PROTOCOLS_OWN_FIELDS: usize = 3;

/// What:
///  How long a control waits for the entry that must never come,
///  in milliseconds.
/// Why:
///  A datagram a call sent is in the receiving socket's queue before that call returns,
///  so a wait that is short against a wrong answer is still long against the right one,
///  and this wait bounds a wrong answer rather than any promise the code makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NOTHING_ARRIVED_WAIT_MILLISECONDS = 1000;
/// ```
const THE_NOTHING_ARRIVED_WAIT_MILLISECONDS: u64 = 1000;

/// What:
///  How long a control waits for the one entry it expects,
///  in seconds.
/// Why:
///  A shipped call sends before it answers,
///  so this ceiling only stops a control that would otherwise wait for ever,
///  and it is the same patience the controls of this crate's children use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENTRY_ARRIVES_WITHIN_SECONDS = 30;
/// ```
const THE_ENTRY_ARRIVES_WITHIN_SECONDS: u64 = 30;

/// What:
///  The switch value that names the abstract socket one control binds,
///  built from this process's own number and a name for what the control is about.
/// Why:
///  A control's body runs in a child of the test binary,
///  and it reads this value back from that child's environment,
///  so the name is made once,
///  here,
///  by the process that starts the child,
///  and two runs of the module never share a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = `@cli-git-test-journal-${process.pid}-${about}`;
/// ```
pub fn a_socket_name(about: &str) -> String {
    return format!("@cli-git-test-journal-{}-{about}", std::process::id());
}

/// What:
///  The socket one control binds,
///  named by the switch value the child running its body was given.
/// Why:
///  A shipped call sends its entry to the socket `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` names,
///  so the control binds exactly that socket and the account's journal is written by nothing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = process.env.CLI_GIT_TEST_ONLY_JOURNAL_SOCKET!;
/// const socket = dgram.createSocket('unix_dgram');
/// socket.bind('\0' + named.slice(1));
/// ```
pub fn the_socket_of_the_entry() -> UnixDatagram {
    let named: String = std::env::var(TEST_SOCKET_VARIABLE)
        .expect("the child this body runs in was given the socket its control binds");
    let name: &str = named
        .strip_prefix('@')
        .expect("a control names an abstract socket");
    let address: SocketAddr = SocketAddr::from_abstract_name(name.as_bytes())
        .expect("an abstract name fits one socket address");
    return UnixDatagram::bind_addr(&address).expect("the control binds its own socket");
}

/// What:
///  The one entry that arrived on `socket`,
///  read within this file's own patience.
/// Why:
///  A control that read nothing has to say what it waited for,
///  and the failure names the wait that ran out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = theOneEntry(socket);
/// ```
pub fn the_one_entry(socket: &UnixDatagram) -> BTreeMap<String, String> {
    socket
        .set_read_timeout(Some(Duration::from_secs(THE_ENTRY_ARRIVES_WITHIN_SECONDS)))
        .expect("a read timeout on the control's own socket");
    let mut buffer: Vec<u8> = vec![0; 8192];
    let length: usize = socket
        .recv(buffer.as_mut_slice())
        .expect("one entry arrives for the ending the act made");
    return the_fields_of_an_entry(&buffer[..length]);
}

/// What:
///  Whether nothing more arrived on `socket` inside this file's short bound.
/// Why:
///  One ending owes one entry,
///  and a second entry would record an ending that never happened,
///  so the wait that runs out is the answer a control asserts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quiet = nothingMoreArrived(socket);
/// ```
pub fn nothing_more_arrived(socket: &UnixDatagram) -> bool {
    socket
        .set_read_timeout(Some(Duration::from_millis(
            THE_NOTHING_ARRIVED_WAIT_MILLISECONDS,
        )))
        .expect("a read timeout on the control's own socket");
    let mut buffer: Vec<u8> = vec![0; 8192];
    // What: the read's own answer, which is the number of bytes it took or the error it met.
    // Why:  a read that ran out of time is the answer this control wants and a read that took bytes is
    //       the wrong one, so both are named before the match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = socket.receive(); // a Buffer, or an error
    // ```
    let answer: std::io::Result<usize> = socket.recv(buffer.as_mut_slice());
    return match answer {
        Ok(_more) => false,
        Err(error) => {
            error.kind() == std::io::ErrorKind::WouldBlock
                || error.kind() == std::io::ErrorKind::TimedOut
        }
    };
}

/// What:
///  The `NAME=value` lines of one entry's datagram.
/// Why:
///  The native protocol writes one such line per field,
///  and a reader that compared an entry with a line by hand would miss a field that changed name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = new Map(text.split('\n').filter(Boolean).map((line) => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
/// ```
fn the_fields_of_an_entry(bytes: &[u8]) -> BTreeMap<String, String> {
    let text: &str = std::str::from_utf8(bytes).expect("an entry is text");
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let (name, value) = line
            .split_once('=')
            .expect("every line of an entry is a field");
        fields.insert(String::from(name), String::from(value));
    }
    return fields;
}

/// What:
///  The `key=value` pairs one line of an act prints,
///  with the quotes the line puts around a value taken off.
/// Why:
///  The line is what a person reads,
///  so a control compares each of its facts with the entry's own field,
///  and the quotes are how the line keeps one value one token rather than part of the value.
/// Gotcha:
///  This reads one token per fact,
///  which holds because no value of an ending holds a space:
///  a dataset name,
///  a nonce,
///  a namespace,
///  a read's word,
///  a signal list,
///  and numbers;
///  the quoting of a value that does is held by the controls of `the_acts_journal_lines`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pairs = new Map(line.split(' ').slice(2).map((token) => [token.slice(0, token.indexOf('=')), token.slice(token.indexOf('=') + 1).replace(/^'|'$/g, '')]));
/// ```
pub fn the_pairs_of_a_blocker_line(line: &str) -> BTreeMap<String, String> {
    let mut pairs: BTreeMap<String, String> = BTreeMap::new();
    for token in line.split(' ').skip(2) {
        let (key, value) = token
            .split_once('=')
            .expect("every fact of the line is a key and its value");
        pairs.insert(String::from(key), String::from(value.trim_matches('\'')));
    }
    return pairs;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "a_journal_socket_of_a_control_tests.rs"]
mod tests;
