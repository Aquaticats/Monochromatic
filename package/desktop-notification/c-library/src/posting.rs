//! What:
//!     Does the work of one request on the calling thread:
//!     reads it,
//!     posts it,
//!     and says what came of it.
//!     A panic on the way becomes an answer too.
//! Why:
//!     Every end of a post has to reach the other language as words.
//!     Nothing here may end the program that loaded the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function post(requestText: string, makePoster: (identity: AppIdentity) => Poster): Promise<string> {}
//! ```

/// What:
///     `Any` is a value of a type nothing is known about,
///     like TypeScript's `unknown`.
/// Why:
///     What a panic carries arrives as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `catch (error: unknown)`.
/// ```
use std::any::Any;
/// What:
///     `catch_unwind` runs a function and hands back a panic inside it as a value,
///     and `UnwindSafe` marks a function that leaves nothing half changed when it panics.
///     A panic is Rust's thrown exception for a defect.
/// Why:
///     The caller gets the words of a panic instead of silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `try { } catch { }`.
/// ```
use std::panic::{
    UnwindSafe,
    catch_unwind,
};

/// What:
///     `Poster` is the crate's line to the notification server.
/// Why:
///     It posts the notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::Poster;
/// What:
///     `AppIdentity` says who the app is.
/// Why:
///     A poster is made for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type AppIdentity } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::notice::AppIdentity;

/// What:
///     The words of an answer,
///     from this library's own file.
///     `crate::` starts a path at the top of this library.
/// Why:
///     A post ends in one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHOWN, failed, notificationFailed, shownAndKept } from './answer_text.ts';
/// ```
use crate::answer_text::{
    SHOWN,
    failed,
    notification_failed,
    shown_and_kept,
};
/// What:
///     Keeping a notification that may be withdrawn later,
///     from this library's own file.
/// Why:
///     This thread ends with its post.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keep } from './kept_notifications.ts';
/// ```
use crate::kept_notifications::keep;
/// What:
///     The request as the caller's JSON holds it,
///     from this library's own file.
/// Why:
///     Its fields become the notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Request } from './request.ts';
/// ```
use crate::request::Request;

/// What:
///     Reads one request and posts it.
///     `impl FnOnce(AppIdentity) -> Poster` is "a function that is called once,
///     takes who the app is and gives a poster".
/// Why:
///     The library gives a poster on the person's session bus
///     and a test one on a bus of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function post(requestText: string, makePoster: (identity: AppIdentity) => Poster): string
/// ```
pub(crate) fn post(
    request_text: &str,
    make_poster: impl FnOnce(AppIdentity) -> Poster,
) -> String {
    // What:     `serde_json::from_str` reads JSON text into the named type, and returns a `Result`:
    //           `Ok` with the value or `Err` with what is wrong. `match` takes it apart.
    // Why:      A request that cannot be read is answered in words and nothing is posted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = v.parse(Request, JSON.parse(requestText));
    // ```
    let request: Request = match serde_json::from_str(request_text) {
        Ok(read) => read,
        Err(error) => {
            return failed(
                "bad-request",
                &format!("the request cannot be read: {error}"),
            );
        }
    };
    // What:     `cfg!` is true when the library was built with the named feature, and `panic!` throws.
    // Why:      A test builds such a library to see that a panic reaches the caller as words.
    //           The library a package ships is built without the feature, and this block is left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (PANICKING_FOR_TESTS) throw new Error('panicking on purpose, for a test');
    // ```
    if cfg!(feature = "panicking-for-tests") {
        panic!("panicking on purpose, for a test");
    }
    // Read before the next line takes the request apart.
    let withdrawable: bool = request.withdrawable;
    // `let (a, b) =` takes the pair apart.
    let (identity, notice) = request.into_identity_and_notice();
    // `mut` marks a value that changes: posting opens its connection.
    let mut poster: Poster = make_poster(identity);
    // What:     `.post(&notice, None)` lends the notice and passes no function for button presses.
    //           `Ok(shown) if withdrawable` is the case of a success the caller wants to withdraw,
    //           and `Ok(_)` every other success, whose value is ignored.
    // Why:      This library offers no buttons and never replaces.
    //           Only a notification that will be withdrawn is worth keeping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   const shown = poster.post(notice);
    //   return withdrawable ? shownAndKept(keep(poster, shown)) : SHOWN;
    // } catch (e) { return notificationFailed(e); }
    // ```
    return match poster.post(&notice, None) {
        Ok(shown) if withdrawable => shown_and_kept(keep(poster, shown)),
        // `.to_string()` makes an owned copy of the built-in word.
        Ok(_) => SHOWN.to_string(),
        Err(error) => notification_failed(&error),
    };
}

/// What:
///     The answer of `work`,
///     or the words of the panic that ended it.
/// Why:
///     A panic then reaches the caller as a failure like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(work: () => string): string
/// ```
pub(crate) fn answer_of(work: impl FnOnce() -> String + UnwindSafe) -> String {
    // What:     `catch_unwind` returns `Ok` with the result or `Err` with what the panic carried.
    //           `.unwrap_or_else` takes the result, or calls the named function with the `Err`.
    // Why:      Either way there is an answer to send.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return work(); } catch (payload) { return failed('panic', panicWords(payload)); }
    // ```
    return catch_unwind(work).unwrap_or_else(answer_for_a_panic);
}

/// What:
///     The answer for a panic.
///     `Box<dyn Any + Send>` is an owned value of any type that may move between threads,
///     which is how `catch_unwind` hands over what a panic carried.
///     Its sibling `&dyn Any` only borrows one.
/// Why:
///     It is what `answer_of` calls when the work panicked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerForAPanic = (payload: unknown): string => failed('panic', panicWords(payload));
/// ```
fn answer_for_a_panic(payload: Box<dyn Any + Send>) -> String {
    // `.as_ref()` lends what the box holds.
    return failed("panic", panic_words(payload.as_ref()));
}

/// What:
///     The words a panic carries.
///     `&(dyn Any + Send)` borrows a value of any type that may move between threads.
/// Why:
///     A panic carries a built-in text or an owned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const panicWords = (payload: unknown): string => typeof payload === 'string' ? payload : 'a panic without words';
/// ```
fn panic_words(payload: &(dyn Any + Send)) -> &str {
    // What:     `downcast_ref::<&str>()` gives the value as that type, or nothing when it is another.
    //           `::<..>` names the type asked for, and `if let Some(x)` runs the block when there is one.
    // Why:      `panic!` with a fixed text carries this type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof payload === 'string') return payload;
    // ```
    if let Some(words) = payload.downcast_ref::<&str>() {
        return words;
    }
    // `panic!` with values filled into its text carries an owned `String`.
    if let Some(words) = payload.downcast_ref::<String>() {
        return words;
    }
    return "a panic without words";
}

/// The controls of this file,
/// compiled only for a test run on Linux,
/// where the private bus is.
#[cfg(all(test, target_os = "linux"))]
#[path = "posting_tests.rs"]
mod tests;
