//! What:
//!     The functions a program in another language calls,
//!     in the form C uses,
//!     and the thread each post and each withdrawal runs on.
//! Why:
//!     A call through `node:ffi` stops everything else in Node until it returns,
//!     and posting waits for the notification server.
//!     So `desktop_notification_start` leaves the work to a thread and returns at once,
//!     as `desktop_notification_start_withdrawing` does,
//!     and `desktop_notification_take` asks whether the answer is there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! declare function desktop_notification_start(request: string): Ticket;
//! declare function desktop_notification_start_withdrawing(number: number): Ticket;
//! declare function desktop_notification_take(ticket: Ticket): Text | null;
//! declare function desktop_notification_free_text(text: Text): void;
//! ```

/// What:
///     Writing a failure and turning a text into C's form,
///     from this library.
///     `use` brings a name into this file.
/// Why:
///     The thread's answer crosses to the other language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failed, cText } from './answer_text.ts';
/// ```
use crate::answer_text::{
    c_text,
    failed,
};
/// What:
///     Withdrawing a notification by its number,
///     from this library.
/// Why:
///     The thread of a withdrawal runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withdraw } from './kept_notifications.ts';
/// ```
use crate::kept_notifications::withdraw;
/// What:
///     Posting a request and catching a panic,
///     from this library.
/// Why:
///     The thread runs both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { post, answerOf } from './posting.ts';
/// ```
use crate::posting::{
    answer_of,
    post,
};
/// What:
///     `Poster` is the crate's line to the notification server.
/// Why:
///     `Poster::session` makes one on the person's session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::Poster;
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
///     `UnwindSafe` marks a function that leaves nothing half changed when it panics.
/// Why:
///     The work handed to the thread has to be one,
///     so that its panic can be caught.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// ```
use std::panic::UnwindSafe;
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
///     One post or withdrawal that was started.
///     The caller only holds its address.
/// Why:
///     Two posts that overlap each need their own answer.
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
///     Starts posting the notification the JSON text describes and returns a ticket at once.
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
/// `request` is null or the address of text that ends with a zero byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function desktop_notification_start(request: string): Ticket
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn desktop_notification_start(request: *const c_char) -> *mut Ticket {
    // What:     `unsafe { .. }` marks a step the compiler cannot check, and `SAFETY` says why it holds.
    // Why:      Reading text at an address is only right while the caller keeps its promise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestText = request;
    // ```
    // SAFETY: the caller promises the same of `request`.
    let request_text: String = unsafe { text_at(request) };
    // What:     `move || ..` is a function without arguments that takes what it uses with it.
    //           `Poster::session` is passed as a function, not called here.
    // Why:      The thread outlives this call, so it needs the text for its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ticketFor(() => post(requestText, Poster.session));
    // ```
    return ticket_for(move || return post(&request_text, Poster::session));
}

/// What:
///     Starts withdrawing the notification of a number and returns a ticket at once.
///     The number is the second line of the answer to a post that asked to be withdrawable.
/// Why:
///     Withdrawing waits for the notification server as posting does.
///     It takes a number and no address,
///     so nothing here depends on a promise of the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function desktop_notification_start_withdrawing(number: number): Ticket
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn desktop_notification_start_withdrawing(number: u32) -> *mut Ticket {
    // `move` copies the number to the thread, which outlives this call.
    return ticket_for(move || return withdraw(number));
}

/// What:
///     Gives the answer of a ticket,
///     or null while the post or the withdrawal still runs.
///     With the answer the ticket is used up and its address must not be used again.
/// Why:
///     It never waits,
///     so the caller can ask again a little later.
///
/// # Safety
///
/// `ticket` is null or came from `desktop_notification_start` or `desktop_notification_start_withdrawing`,
/// and has given no answer yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function desktop_notification_take(ticket: Ticket): Text | null
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn desktop_notification_take(ticket: *mut Ticket) -> *mut c_char {
    // What:     `.as_ref()` turns an address into "a borrowed ticket or nothing", and
    //           `let Some(x) = .. else { .. }` leaves early when there is nothing.
    //           `std::ptr::null_mut()` is the address that means nothing.
    // Why:      A null ticket does no harm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ticket === null) return null;
    // ```
    // SAFETY: the caller promises that the address is null or a ticket still in use.
    let Some(waiting) = (unsafe { ticket.as_ref() }) else {
        return std::ptr::null_mut();
    };
    // `try_recv` looks without waiting: the answer, nothing yet, or a thread that is gone.
    let answer: CString = match waiting.answer.try_recv() {
        Ok(sent) => sent,
        Err(TryRecvError::Empty) => return std::ptr::null_mut(),
        // The thread stopped without sending, which only a defect in this library can cause.
        Err(TryRecvError::Disconnected) => {
            c_text(&failed("other", "the thread ended without an answer"))
        }
    };
    // What:     `Box::from_raw` takes back the ticket `into_raw` gave up, and `drop` frees it.
    // Why:      The answer was taken, so the ticket is used up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: the garbage collector does it.
    // ```
    // SAFETY: the address came from `Box::into_raw`, and the caller does not use it again.
    drop(unsafe { Box::from_raw(ticket) });
    // `into_raw` gives up the text's address without freeing it; the caller frees it later.
    return answer.into_raw();
}

/// What:
///     Frees a text `desktop_notification_take` gave.
/// Why:
///     Only the language that made a text knows how to free it.
///
/// # Safety
///
/// `text` is null or came from `desktop_notification_take`,
/// and is not used again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the garbage collector does it.
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn desktop_notification_free_text(text: *mut c_char) {
    if !text.is_null() {
        // What:     `CString::from_raw` takes back the text `into_raw` gave up.
        // Why:      Dropping it frees its memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: the garbage collector does it.
        // ```
        // SAFETY: the address came from `CString::into_raw`, and the caller does not use it again.
        drop(unsafe { CString::from_raw(text) });
    }
}

/// What:
///     Runs `work` on a thread of its own and returns the ticket its answer arrives on.
///     `impl FnOnce() -> String + Send + UnwindSafe + 'static` is "a function called once that returns a text,
///     may move to another thread,
///     can have its panic caught,
///     and borrows nothing that could go away".
/// Why:
///     The calling thread returns at once,
///     and a panic in the work stays on that thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ticketFor(work: () => string): Ticket
/// ```
fn ticket_for(work: impl FnOnce() -> String + Send + UnwindSafe + 'static) -> *mut Ticket {
    // What:     `channel()` returns both ends of a channel as a pair.
    // Why:      The thread gets the sending end and the ticket the receiving one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1, port2 } = new MessageChannel();
    // ```
    let (sender, answer): (Sender<CString>, Receiver<CString>) = channel();
    // `.clone()` makes a second sending end, for the case that no thread starts.
    let refusal: Sender<CString> = sender.clone();
    // What:     `Builder::new().name(..).spawn(..)` starts a thread and returns a `Result`,
    //           where `std::thread::spawn` would panic. `JoinHandle` is the handle of the thread.
    //           `.to_string()` makes the owned text the name wants.
    // Why:      A panic in the calling function would end the program that loaded the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(work);
    // ```
    let started: std::io::Result<std::thread::JoinHandle<()>> = std::thread::Builder::new()
        .name("notification".to_string())
        .spawn(move || {
            // `.ok()` drops the failure of sending, which happens only when the ticket is gone
            // and then nobody wants the answer. `&` lends the answer to be copied into C's form.
            sender.send(c_text(&answer_of(work))).ok();
        });
    // `if let Err(error)` runs only when no thread started.
    if let Err(error) = started {
        refusal
            .send(c_text(&failed(
                "other",
                &format!("no thread could be started: {error}"),
            )))
            .ok();
    }
    // `Box::new` puts the ticket where it can stay, and `into_raw` gives up its address without freeing it.
    return Box::into_raw(Box::new(Ticket {
        answer,
    }));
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
        // `String::new()` is an empty owned text; it reads as no request at all.
        return String::new();
    }
    // What:     `CStr::from_ptr` borrows the text up to its zero byte, `to_string_lossy` reads it as
    //           Unicode, and `into_owned` copies it.
    // Why:      The copy stays when the caller's text is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    // SAFETY: the caller promises that the text ends with a zero byte.
    return unsafe { CStr::from_ptr(address) }
        .to_string_lossy()
        .into_owned();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "functions_called_from_c_tests.rs"]
mod tests;
