//! The one board of this process:
//! macOS has one notification center and one delegate for an app,
//! so every poster and indicator shares them.

/// Import the number threads can share.
/// What:
///     `AtomicU32` is an unsigned 32-bit number that many threads may change without a lock;
///     its sibling `u32` may not be changed from two threads.
/// Why:
///     Posters on different threads draw from one counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let next = 1; // one thread, so a plain number
/// ```
use std::sync::atomic::AtomicU32;

/// Import the ordering of atomic operations.
/// What:
///     `Ordering` says how strictly other threads see memory changes in order;
/// `SeqCst` is the strictest.
/// Why:
///     Every atomic call asks for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart.
/// ```
use std::sync::atomic::Ordering;

/// Import the queue between threads.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver.
/// Why:
///     The delegate's answers travel through one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc;

/// Import the shared pointer.
/// What:
///     `Arc` ("atomically reference counted") comes with Rust's standard library.
/// It owns a value that
///     several owners share,
/// also across threads;
/// its sibling `Rc` is for one thread only.
/// Why:
///     Every poster holds the same board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference in TS is shared like this, so there is nothing to import.
/// ```
use std::sync::Arc;

/// Import the cell that is filled once.
/// What:
///     `OnceLock<T>` is empty until the first caller fills it,
/// and everyone after reads the same value,
///     also across threads.
/// Why:
///     macOS wants one delegate per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let board: Board | undefined; // board ??= connect();
/// ```
use std::sync::OnceLock;

/// What:
///     `Board` is what is up in Notification Center.
/// Why:
///     One is made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Board } from './board';
/// ```
use crate::macos::board::Board;

/// What:
///     `Answer` is what the delegate sends.
/// Why:
///     It is the type of the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from './system_center';
/// ```
use crate::macos::system_center::Answer;

/// What:
///     `SystemCenter` is the real center.
/// Why:
///     The shared board sits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemCenter } from './system_center';
/// ```
use crate::macos::system_center::SystemCenter;

/// What:
///     It says why this process cannot use the center.
/// Why:
///     Asked before the center is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { why_there_is_no_center } from './system_center';
/// ```
use crate::macos::system_center::why_there_is_no_center;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls in this file fail with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// The way a poster gets its board;
/// a test hands in one on a recording center.
///
/// What:
///     `Box<dyn Fn() -> ...>` is an owned function of this shape,
///     whichever it is;
///     `Box` because its size
///     is not known in advance.
///     `Send` lets it move to another thread with its poster.
/// Why:
///     A test hands in a function that returns its own board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Connect = () => Board; // may throw
/// ```
pub type Connect = Box<dyn Fn() -> Result<Arc<Board>, NotificationError> + Send + 'static>;

/// The number of the next notification;
/// every poster draws from it,
/// so no two share one.
///
/// What:
///     `static` is one value for the whole program;
///     `AtomicU32::new(1)` starts it at one.
/// Why:
///     No two notifications get the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let next = 1;
/// ```
static NEXT: AtomicU32 = AtomicU32::new(1);

/// A new number and the identifier spelled from it.
/// The process number keeps a new run from replacing what an earlier one left.
pub fn new_name() -> (u32, String) {
    // What:
    //     `fetch_add(1, ..)` adds one and returns the number before, in one step.
    // Why:
    //     Two threads cannot draw the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = next++;
    // ```
    let number = NEXT.fetch_add(1, Ordering::SeqCst);
    // What:
    //     `(a, b)` is a tuple of two values; `format!` builds a text from a template (`!` marks a macro).
    // Why:
    //     The caller needs both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [number, `desktop-notification-${process.pid}-${number}`];
    // ```
    return (
        number,
        format!("desktop-notification-{}-{number}", std::process::id()),
    );
}

/// The board on the system's center,
/// made on first use.
///
/// # Errors
/// `NoService` outside an app bundle,
/// and when the thread that hears presses cannot start.
pub fn shared_board() -> Result<Arc<Board>, NotificationError> {
    /// Filled by the first caller and kept.
    static BOARD: OnceLock<Result<Arc<Board>, NotificationError>> = OnceLock::new();
    // What:
    //     `get_or_init(f)` calls `f` only the first time. `.clone()` of a `Result<Arc<..>>` hands out another
    //     handle to the same board, or a copy of the same error.
    // Why:
    //     One board, however many posters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (board ??= connect());
    // ```
    return BOARD.get_or_init(connect).clone();
}

/// Build the board,
/// its delegate and the thread on which presses are heard.
fn connect() -> Result<Arc<Board>, NotificationError> {
    // What:
    //     `if let Some(x)` runs when there is a value and names it; `Err(...)` is the failure case of `Result`.
    // Why:
    //     The center would end the program here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = whyThereIsNoCenter(); if (why) throw new NoService(why);
    // ```
    if let Some(why) = why_there_is_no_center() {
        return Err(NotificationError::NoService(why));
    }
    // What:
    //     `::<Answer>` says what the queue carries; `let (a, b) =` takes the pair apart.
    // Why:
    //     The delegate gets one end, the thread the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1, port2 } = new MessageChannel();
    // ```
    let (sender, receiver) = mpsc::channel::<Answer>();
    let board = Arc::new(Board::new(Arc::new(SystemCenter::connect(sender))));
    // What:
    //     `Arc::clone` makes a second handle to the same board; `&` lends the first one to it.
    // Why:
    //     The thread needs its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hearing = board;
    // ```
    let hearing = Arc::clone(&board);
    // What:
    //     Starts a named thread. `move ||` is a closure without arguments that takes `receiver` and `hearing`
    //     with it to the new thread; the compiler checks that both may go there (`Send`).
    //     `.map_err(..)?` turns a failed start into our error and leaves the function.
    // Why:
    //     A press is handled without holding up macOS's thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { for (const [id, heard] of answers) hearing.heard(id, heard); });
    // ```
    std::thread::Builder::new()
        .name("notification-presses".to_string())
        .spawn(move || {
            // The loop ends when the delegate, which holds the sender, is gone.
            for (identifier, heard) in receiver {
                hearing.heard(&identifier, heard);
            }
        })
        .map_err(|error| return NotificationError::NoService(error.to_string()))?;
    return Ok(board);
}
