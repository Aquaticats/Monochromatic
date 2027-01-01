//! Provider cancellation tests.
//! A provider's idle read must wake with cancellation when the engine drops its handle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './engine_provider_tests';
//! ```
/// What:
///     `super` imports the parent module's items,
///     so this test can call `Provider::new` and `Provider`'s trait methods.
/// Why:
///     The unit test lives in a child module and must reach the private provider it exercises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as provider from "./engine_provider.ts";
/// ```
use super::*;
/// What:
///     `std::io::Write` is the trait that lets the test's socket sender write bytes.
///     `std::os::fd::OwnedFd` is an owned raw file descriptor that closes on drop.
///     Its sibling `BorrowedFd` only borrows a descriptor and does not close it.
/// Why:
///     The test writes `RIFF` through one socket end and wraps the other as a `File`
///     so it can exercise the provider exactly as the engine does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from "node:stream";
/// // Built in: Node's socket descriptor is an owned handle.
/// ```
use std::{
    io::Write,
    os::fd::OwnedFd,
};

/// What:
///     `closing_the_control_handle_interrupts_an_idle_provider` is the unit test for the provider.
///     It checks that seek,
///     length,
///     empty reads and cancellation answer as the engine expects.
/// Why:
///     The engine replaces or stops a provider by dropping its cancellation handle,
///     so an idle read must wake with `WouldBlock` rather than hang forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("closing the control handle interrupts an idle provider", () => { ... });
/// ```
#[test]
fn closing_the_control_handle_interrupts_an_idle_provider() {
    // What:
    //     `UnixStream::pair()` makes the provider pipe's two connected ends for the test.
    //     `sender` is the end the test writes bytes into,
    //     and `input` is the end that becomes the provider's `File`.
    //     `.expect("provider")` unwraps the pair or fails the test with that message.
    // Why:
    //     A real provider descriptor behaves like a connected pipe end,
    //     so a socket pair reproduces its read and close behavior without a real content provider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [input, sender] = socketPair();
    // ```
    let (input, mut sender) = UnixStream::pair().expect("provider");
    // What:
    //     `File::from(OwnedFd::from(input))` wraps the socket's raw descriptor in an owned `File`.
    //     `OwnedFd::from(input)` converts the socket into an owned descriptor,
    //     and `File::from` takes ownership so dropping the provider closes it.
    //     `mut sender` is mutable because writing bytes advances its buffer state.
    // Why:
    //     `Provider::new` takes a `File`, matching how the engine passes a duplicated provider descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = new File(input.fd);
    // ```
    let file = File::from(OwnedFd::from(input));
    // What:
    //     `Provider::new(file)` builds the provider and returns its cancellation handle.
    //     `.expect("cancellation")` unwraps the pair or fails the test with that message.
    // Why:
    //     The test needs both the provider under test and the handle whose drop triggers cancellation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [source, cancel] = Provider.new(file);
    // ```
    let (mut source, cancel) = Provider::new(file).expect("cancellation");
    // What:
    //     `assert!` checks the provider reports itself as non-seekable and with no byte length;
    //     `assert_eq!` checks that seeking is refused and that a zero-length read returns zero.
    // Why:
    //     These are the contract answers the shared decoder relies on before it starts reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(source.isSeekable()).toBe(false);
    // expect(source.byteLen()).toBeUndefined();
    // ```
    assert!(!source.is_seekable());
    assert_eq!(source.byte_len(), None);
    assert!(source.seek(SeekFrom::Start(0)).is_err());
    assert_eq!(source.read(&mut []).expect("empty"), 0);
    // What:
    //     `bytes` is a four-byte stack buffer for the next read.
    //     `sender.write_all(b"RIFF")` writes four bytes through the other socket end;
    //     `.expect("provider prefix")` fails the test if the write fails.
    //     `source.read_exact(&mut bytes)` reads those four bytes into the buffer,
    //     and `assert_eq!` checks the bytes arrived unchanged.
    // Why:
    //     This proves the provider's ordinary data path reads the provider's bytes as a pipe would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(4);
    // sender.write("RIFF");
    // source.readExact(bytes);
    // expect(bytes).toEqual(ascii("RIFF"));
    // ```
    let mut bytes = [0; 4];
    sender.write_all(b"RIFF").expect("provider prefix");
    source.read_exact(&mut bytes).expect("header");
    assert_eq!(&bytes, b"RIFF");
    // What:
    //     `mpsc::channel()` creates a one-sender, one-receiver queue for the worker thread's answer.
    //     `std::thread::spawn(move || ...)` starts a thread that reads from the now-idle provider
    //     and sends the `io::Result<usize>` back through `result`.
    //     `move` transfers ownership of `source`, `bytes` and `result` into the thread.
    // Why:
    //     The cancellation must be observed while a read is actually blocked,
    //     so the read runs on another thread while the test drops the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [result, answer] = channel();
    // const worker = spawn(() => result.send(source.read(bytes)));
    // ```
    let (result, answer) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let read = source.read(&mut bytes);
        result.send(read).expect("report read");
    });
    // What:
    //     `A_HANG` is the test harness's shared hang deadline, a duration after which a wait fails.
    //     `drop(cancel)` closes the engine's handle, which triggers the cancellation event.
    //     `answer.recv_timeout(bound)` waits for the worker's reply up to that deadline,
    //     returning `Ok(result)` or `Err(timeout)`.
    // Why:
    //     Dropping the handle before waiting runs the cancellation race,
    //     and a timeout keeps a broken implementation from hanging the whole test suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = A_HANG;
    // cancel.close();
    // const read = await answer.receive(bound);
    // ```
    let bound = monochromatic_waiting_in_tests::A_HANG;
    drop(cancel);
    let read = answer.recv_timeout(bound);
    // What:
    //     `drop(sender)` closes the test's data socket end after the worker has finished or timed out,
    //     so the thread cannot stay blocked on it.
    //     `worker.join()` waits for the worker thread to return;
    //     `.expect("worker")` fails the test if the thread panicked.
    // Why:
    //     Every started thread must be joined before the test ends to report a panic and leave no thread behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sender.close();
    // await worker.join();
    // ```
    drop(sender);
    worker.join().expect("worker");
    // What:
    //     `read.expect("interrupted")` unwraps the reply and fails if the worker never answered.
    //     `.expect_err("cancel")` requires the read to have failed and unwraps the error.
    //     `.kind()` reads the error's category, and `assert_eq!` checks it is `WouldBlock`.
    // Why:
    //     The test's point is that closing the control handle wakes an idle provider
    //     with the exact cancellation category the engine treats differently from a lost drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(read).rejects.toThrow("WouldBlock");
    // ```
    assert_eq!(
        read.expect("interrupted").expect_err("cancel").kind(),
        ErrorKind::WouldBlock
    );
}
