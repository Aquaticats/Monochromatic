//! What:
//! Reads the pipe a shell holds open for its prompt and tells the worker's main loop what it heard:
//! that the prompt has ended,
//! or that fish has drawn a result.
//! Why:
//! Reading waits until something arrives,
//! so it runs in a thread of its own beside the main loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function tellTheMainLoopWhatTheShellSays(pipe: File, sender: Sender<WorkerEvent>, promptHasEnded: { value: boolean }): void
//! ```

/// Import the owned file type.
/// What:
/// `File` is an owned open file and closes it when dropped.
/// Why:
/// The pipe's reading end belongs to the thread that reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// Import the byte-reading trait.
/// What:
/// `Read` gives `read` to types that can lend bytes;
/// `Write` is the sibling trait that accepts them.
/// Why:
/// `read` waits for the shell's next byte and gives zero bytes once the pipe is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::io::Read;

/// Import the shared owner of the flag that says the prompt has ended.
/// What:
/// `Arc` lets several threads own one value;
/// its sibling `Rc` does so within a single thread only.
/// Why:
/// The main loop and the painter read the flag this thread sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two closures can hold the same object.
/// ```
use std::sync::Arc;

/// Import the flag type two threads can use at once.
/// What:
/// `AtomicBool` is a true or false value that one thread may change while another reads it;
/// its sibling `bool` allows no such sharing.
/// Why:
/// The prompt's end is seen here first and matters elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
use std::sync::atomic::AtomicBool;

/// Import the word for how strictly a flag's writes are ordered.
/// What:
/// `Ordering::Relaxed` promises only that the flag itself is written whole;
/// its siblings `Release` and `SeqCst` also order the memory around it.
/// Why:
/// Nobody reads anything else because of this flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// ```
use std::sync::atomic::Ordering;

/// Import the channel's writing end.
/// What:
/// `Sender` is the writing end of the queue whose `Receiver` the main loop holds.
/// Why:
/// Everything the main loop hears arrives through that one queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a MessageChannel port serves this role.
/// ```
use std::sync::mpsc::Sender;

/// Import the events the main loop waits for.
/// What:
/// `WorkerEvent` is the list of things that can happen to a worker.
/// Why:
/// This file reports two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkerEvent } from './worker_events_and_the_liveness_path.ts';
/// ```
use crate::running_a_prompt_worker::worker_events_and_the_liveness_path::WorkerEvent;

/// What:
/// The one byte fish's hook writes through the liveness pipe for each result a drawing found.
/// `u8` is one raw byte (siblings:
/// `char`,
/// which is a Unicode scalar value,
/// and `usize`,
/// a count).
/// Why:
/// The worker asks fish again until every result is drawn.
/// zsh's hook wrote it too before `0.1.0-alpha.12`,
/// and a shell opened before an upgrade keeps its old hook,
/// so it must never be taken for the stop byte (`b'.'`) that ends the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_DRAWN_BYTE = 0x0a;
/// ```
const RESULT_DRAWN_BYTE: u8 = b'\n';

/// What:
/// Reads `pipe` until the prompt ends and reports each thing it hears through `sender`.
/// `pipe` is the reading end,
/// taken whole and closed when this returns;
/// `prompt_has_ended` is the shared flag,
/// set right before the ending is reported.
/// Why:
/// A closed pipe,
/// a stop byte and a pipe that cannot be read any more all end the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellTheMainLoopWhatTheShellSays(pipe: File, sender: Sender<WorkerEvent>, promptHasEnded: { value: boolean }): void
/// ```
pub(super) fn tell_the_main_loop_what_the_shell_says(
    mut pipe: File,
    sender: &Sender<WorkerEvent>,
    prompt_has_ended: &Arc<AtomicBool>,
) {
    // What:
    // `buf` is a small byte array the read may fill; `[u8; 64]` is a fixed array
    // whose siblings `Vec<u8>` and `&mut [u8]` are growable or borrowed.
    // Why:
    // A hook writes one byte at a time, so a few fit into any one reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buf = new Uint8Array(64);
    // ```
    let mut buf: [u8; 64] = [0_u8; 64];
    // What:
    // `loop { ... }` repeats the read until the pipe closes or fails.
    // Why:
    // A read can return early bytes or an interrupted error and the pipe stays open until EOF.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:
        // `pipe.read(&mut buf)` reads bytes and returns their count or an error;
        // `&mut buf` lends the buffer for writing.
        // Why:
        // A zero count is the operating system's EOF when every writing end closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = readSync(pipe, buf);
        // ```
        let read_result: std::io::Result<usize> = pipe.read(&mut buf);
        match read_result {
            // What:
            // `Ok(0)` is the end of the pipe.
            // Why:
            // End of file ends the worker's group, as the design says,
            // because the shell closed its end of the liveness pipe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (read === 0) { sender.send({ kind: 'pipe-closed' }); return; }
            // ```
            Ok(0) => {
                // `prompt_has_ended.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                prompt_has_ended.store(true, Ordering::Relaxed);
                // `sender.send(WorkerEvent::PipeClosed)` hands the closure event to the main loop.
                let _send_result = sender.send(WorkerEvent::PipeClosed);
                return;
            }
            // What:
            // `Ok(bytes_read)` means some bytes arrived on the pipe.
            // Why:
            // A hook's stop byte must end the whole group at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = buf.slice(0, bytesRead);
            // ```
            Ok(bytes_read) => {
                // What:
                // `saw_stop_byte` becomes true at the first byte that is no report of a drawn result;
                // `buf.iter().take(bytes_read)` walks the received bytes only.
                // Why:
                // Several reports and a stop byte can arrive in one reading.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const byte of bytes) {
                //   if (byte === RESULT_DRAWN_BYTE) sender.send({ kind: 'result-drawn' });
                //   else sawStopByte = true;
                // }
                // ```
                let mut saw_stop_byte: bool = false;
                for received_byte in buf.iter().take(bytes_read) {
                    // `*received_byte` reads the byte behind the borrowed reference.
                    if *received_byte == RESULT_DRAWN_BYTE {
                        let _send_result = sender.send(WorkerEvent::ResultDrawn);
                    } else {
                        saw_stop_byte = true;
                    }
                }
                if saw_stop_byte {
                    // `prompt_has_ended.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                    prompt_has_ended.store(true, Ordering::Relaxed);
                    // `sender.send(WorkerEvent::PipeClosed)` hands the stop event to the main loop.
                    let _send_result = sender.send(WorkerEvent::PipeClosed);
                    return;
                }
            }
            // What:
            // `Err(error) if error.kind() == std::io::ErrorKind::Interrupted` matches a signal-interrupted read.
            // `continue` starts the loop again without treating it as closure.
            // Why:
            // A signal may interrupt a blocking read while the pipe is still open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'EINTR') continue;
            // ```
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            // What:
            // Any other read error means this process can no longer watch the pipe.
            // Why:
            // Treating it as closure ends the whole group rather than leaving an unwatched worker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sender.send({ kind: 'pipe-closed' });
            // ```
            Err(_error) => {
                // `prompt_has_ended.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                prompt_has_ended.store(true, Ordering::Relaxed);
                let _send_result = sender.send(WorkerEvent::PipeClosed);
                return;
            }
        }
    }
}
