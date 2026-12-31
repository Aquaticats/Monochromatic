//! What:
//!     The functions a program in another language calls,
//!     in the form C uses.
//!     They only translate:
//!     every rule is in the crate `monochromatic-fs-id`.
//! Why:
//!     `@monochromatic-dev/fs-id-core` opens this library with `node:ffi`.
//!     Such a call stops everything else in Node until it returns,
//!     and resolving waits for other programs.
//!     So `fs_id_start` leaves the work to a thread and returns at once,
//!     and `fs_id_take` asks whether the answer is there.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answer_text.rs`:
//!   writes an answer as lines of text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! declare function fs_id_start(path: string, preserveTargetPath: 0 | 1): Ticket;
//! declare function fs_id_take(ticket: Ticket): Text | null;
//! declare function fs_id_free_text(text: Text): void;
//! declare function fs_id_is_valid(text: string): 0 | 1;
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Writes an answer as lines of text.
mod answer_text;

/// What:
///     The function that writes an answer as text,
///     from this crate.
/// Why:
///     The thread runs it,
///     so that only finished text crosses to the other language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerText } from './answer_text.ts';
/// ```
use answer_text::answer_text;
/// What:
///     `FsId` is the checked identity,
///     `ResolveOptions` the choices of a call and `resolve_fs_id_with` the call itself.
/// Why:
///     They are all this library gives access to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsId, type ResolveOptions, resolveFsIdWith } from 'monochromatic-fs-id';
/// ```
use monochromatic_fs_id::{
    FsId,
    ResolveOptions,
    resolve_fs_id_with,
};
/// What:
///     Text as C keeps it,
///     which ends at the first zero byte.
///     `CStr` borrows such text and `CString` owns it;
///     `c_char` is one byte of it.
///     Rust's own `String` knows its length instead and may hold zero bytes.
/// Why:
///     C has no other form of text,
///     and every language can read this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string; `node:ffi` converts it.
/// ```
use std::ffi::{
    CStr,
    CString,
    c_char,
};
/// What:
///     A channel hands a value from one thread to another.
///     `Receiver` is the end that gets it,
///     `Sender` the end that gives it,
///     and `TryRecvError` says why nothing came.
///     `mpsc` stands for many senders and one receiver.
/// Why:
///     The caller asks for the answer without waiting and without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
    TryRecvError,
    channel,
};

/// What:
///     One piece of work that was started.
///     The caller only holds its address.
/// Why:
///     Two calls that overlap each need their own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ticket = { answer: MessagePort };
/// ```
pub struct Ticket {
    /// Where the thread puts the answer.
    answer: Receiver<CString>,
}

/// What:
///     Starts naming the filesystem that holds `path` and returns a ticket at once.
///     `*const c_char` is the address of C text and `*mut Ticket` the address of a ticket,
///     which Rust does not watch over the way it does a `&`.
/// Why:
///     The caller goes on with other work.
///     `#[unsafe(no_mangle)]` keeps the name as written,
///     because the other language looks the function up by it,
///     and `extern "C"` passes arguments the way C does.
///
/// # Safety
///
/// `path` is null or the address of text that ends with a zero byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fs_id_start(path: string, preserveTargetPath: 0 | 1): Ticket
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fs_id_start(
    path: *const c_char,
    preserve_target_path: u8,
) -> *mut Ticket {
    // SAFETY: the caller promises the same of `path`.
    let owned_path: String = unsafe { text_at(path) };
    let options: ResolveOptions = ResolveOptions {
        // Whoever asked reports the answer: the other language has a log of its own.
        emit_diagnostics: false,
        preserve_target_path: preserve_target_path != 0,
    };
    let (sender, answer): (Sender<CString>, Receiver<CString>) = channel();
    let refusal: Sender<CString> = sender.clone();
    // `move` gives the function its own path and sender, because it outlives this call.
    let started: std::io::Result<std::thread::JoinHandle<()>> =
        std::thread::Builder::new().spawn(move || {
            // Sending fails only when the ticket is gone, and then nobody wants the answer.
            sender
                .send(c_text(&answer_text(&resolve_fs_id_with(
                    owned_path.as_ref(),
                    options,
                ))))
                .ok();
        });
    if let Err(error) = started {
        refusal
            .send(c_text(&format!(
                "failed\nno thread could be started: {error}"
            )))
            .ok();
    }
    // `Box::new` puts the ticket where it can stay, and `into_raw` gives up its address without freeing it.
    return Box::into_raw(Box::new(Ticket {
        answer,
    }));
}

/// What:
///     Gives the answer of a ticket,
///     or null while the work still runs.
///     With the answer the ticket is used up and its address must not be used again.
/// Why:
///     It never waits,
///     so the caller can ask again a little later.
///
/// # Safety
///
/// `ticket` is null or came from `fs_id_start`,
/// and has given no answer yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fs_id_take(ticket: Ticket): Text | null
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fs_id_take(ticket: *mut Ticket) -> *mut c_char {
    // SAFETY: the caller promises that the address is null or a ticket still in use.
    let Some(waiting) = (unsafe { ticket.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let answer: CString = match waiting.answer.try_recv() {
        Ok(answer) => answer,
        Err(TryRecvError::Empty) => return std::ptr::null_mut(),
        // The thread stopped without sending, which only a defect in this library can cause.
        Err(TryRecvError::Disconnected) => c_text("failed\nthe thread ended without an answer"),
    };
    // SAFETY: the address came from `Box::into_raw`, and the caller does not use it again.
    drop(unsafe { Box::from_raw(ticket) });
    return answer.into_raw();
}

/// What:
///     Frees a text `fs_id_take` gave.
/// Why:
///     Only the language that made a text knows how to free it.
///
/// # Safety
///
/// `text` is null or came from `fs_id_take`,
/// and is not used again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the garbage collector does it.
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fs_id_free_text(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: the address came from `CString::into_raw`, and the caller does not use it again.
        drop(unsafe { CString::from_raw(text) });
    }
}

/// What:
///     Whether a text is an identity,
///     as 1 or 0.
/// Why:
///     C has no agreed form for `true` and `false`.
///
/// # Safety
///
/// `text` is null or the address of text that ends with a zero byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fs_id_is_valid(text: string): 0 | 1
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fs_id_is_valid(text: *const c_char) -> u8 {
    // SAFETY: the caller promises the same of `text`.
    return u8::from(unsafe { text_at(text) }.parse::<FsId>().is_ok());
}

/// What:
///     Copies C text into a Rust text.
///     Null gives an empty one,
///     and bytes that are not Unicode a replacement mark.
/// Why:
///     The caller may free or change its text as soon as the call returns.
///
/// # Safety
///
/// `address` is null or the address of text that ends with a zero byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textAt = (text: string | null): string => text ?? '';
/// ```
unsafe fn text_at(address: *const c_char) -> String {
    if address.is_null() {
        return String::new();
    }
    // SAFETY: the caller promises that the text ends with a zero byte.
    return unsafe { CStr::from_ptr(address) }
        .to_string_lossy()
        .into_owned();
}

/// What:
///     A text in the form C uses,
///     with a replacement mark for every zero byte inside.
/// Why:
///     A zero byte would end the text early,
///     and the output of a failed program may hold one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cText = (text: string): string => text.replaceAll('\0', '\uFFFD');
/// ```
fn c_text(text: &str) -> CString {
    // `unwrap_or_default` would give an empty text, but the line before it removes the only cause.
    return CString::new(text.replace('\0', "\u{fffd}")).unwrap_or_default();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

/// The speed test of one whole C answer,
/// compiled only for a test run on Linux.
#[cfg(all(test, target_os = "linux"))]
#[path = "speed_tests.rs"]
mod speed_tests;
