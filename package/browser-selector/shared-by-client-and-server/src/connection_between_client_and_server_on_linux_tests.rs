//! Tests the connection with real sockets,
//! each under a name of its own,
//! so tests that run at once do not meet.

/// The functions under test,
/// from the file this one belongs to.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The tests call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressForRuntimeFolder } from './connection_between_client_and_server_on_linux.ts';
/// ```
use super::address_for_runtime_folder;
/// Connect as a client.
/// What:
///     `connect` of the file under test.
/// Why:
///     The client's side of each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from './connection_between_client_and_server_on_linux.ts';
/// ```
use super::connect;
/// Listen as a server.
/// What:
///     `listen` of the file under test.
/// Why:
///     The server's side of each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listen } from './connection_between_client_and_server_on_linux.ts';
/// ```
use super::listen;
/// The reading and writing methods.
/// What:
///     `Read` gives `read_to_end`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// The writing methods.
/// What:
///     `Write` gives `write_all`.
/// Why:
///     See `Read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     A made-up runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     No read of a test may wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     An address no other test or program uses.
///     `format!` builds text from a template;
///     the `!` marks a macro,
///     code that writes code.
/// Why:
///     The folder is never made:
///     only its path goes into the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedFolder = (name: string) => `/nonexistent/${name}-${process.pid}`;
/// ```
fn unused_folder(name: &str) -> String {
    return format!(
        "/nonexistent/browser-selector-test-{}-{name}",
        std::process::id()
    );
}

/// What:
///     One folder gives one address;
///     two folders give two;
///     a second listener on a taken address gets nothing.
///     `#[test]` marks a test;
///     `-> std::io::Result<()>` lets it use `?`.
/// Why:
///     Two runtime folders must never share a server,
///     and one must never have two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one listener for each folder', () => { });
/// ```
#[test]
fn one_folder_has_one_listener_and_two_folders_have_two() -> std::io::Result<()> {
    // `&unused_folder("first")` lends the text, which `Path::new` views as a path.
    let first = address_for_runtime_folder(Path::new(&unused_folder("first")))?;
    let second = address_for_runtime_folder(Path::new(&unused_folder("second")))?;
    // `assert!` fails the test when the condition is false; `.is_some()` is true when there is a listener.
    let holder = listen(&first)?;
    assert!(holder.is_some());
    assert!(
        listen(&address_for_runtime_folder(Path::new(&unused_folder(
            "first"
        )))?)?
        .is_none()
    );
    assert!(listen(&second)?.is_some());
    return Ok(());
}

/// What:
///     A served connection carries bytes both ways;
///     after a stop nobody can connect,
///     and the address is free again.
/// Why:
///     A server of a newer build takes the address the moment it was told the old one stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('stop frees the address', async () => { });
/// ```
#[test]
fn a_stopped_listener_refuses_and_frees_its_address() -> std::io::Result<()> {
    let address = address_for_runtime_folder(Path::new(&unused_folder("stopped")))?;
    // `.expect(text)` takes the value out of an `Option` or fails the test with that text.
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     `std::thread::spawn` runs the closure on a new thread and answers a handle; `move` gives it the
    //           listener. `|mut connection| ...` is an arrow function whose parameter may change.
    // Why:      Serving blocks, so it needs a thread of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const served = listener.serve((connection) => { connection.write('hello'); connection.end(); });
    // ```
    let served = std::thread::spawn(move || {
        return listener.serve(|mut connection| {
            // `let _` discards the answer; `b"hello"` writes bytes as text.
            let _ = connection.write_all(b"hello");
            connection.finish();
        });
    });
    let mut client = connect(&address)?;
    client.set_read_limit(Duration::from_secs(10))?;
    // `Vec::new()` is an empty list the read fills; `&mut` lends it to be written.
    let mut received = Vec::new();
    client.read_to_end(&mut received)?;
    assert_eq!(received, b"hello");

    stop.stop_and_wait();
    // `.is_err()` is true when the connection was refused.
    assert!(connect(&address).is_err());
    assert!(listen(&address)?.is_some());
    // `.join()` waits for the thread and answers what it returned.
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     A client learns the number of the process that listens,
///     which here is this very test.
/// Why:
///     The tests of the programs tell one server from another by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the listener is this process', () => { });
/// ```
#[test]
fn the_other_end_of_a_client_is_the_listening_process() -> std::io::Result<()> {
    let address = address_for_runtime_folder(Path::new(&unused_folder("process")))?;
    // `_listener` keeps the socket listening until the test ends; the underscore says it is not read.
    let _listener = listen(&address)?.expect("a free address");
    let client = connect(&address)?;
    // What:     `std::process::id()` is this process's number, a `u32`; `i32::try_from` converts it to the signed
    //           type the kernel answers in, and `Ok(...)` wraps it for the comparison.
    // Why:      Listener and client are both this test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(client.processOfTheOtherEnd()).toBe(process.pid);
    // ```
    assert_eq!(
        Ok(client.process_of_the_other_end()?),
        i32::try_from(std::process::id())
    );
    return Ok(());
}
