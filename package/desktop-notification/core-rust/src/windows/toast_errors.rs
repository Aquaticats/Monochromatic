//! What a failed call of Windows means to the caller.

/// What:
///     `Error` is the `windows` crate's error:
///     Windows' own number and sentence.
///     The leading `::` names the outside library,
///     not this crate's folder of the same name.
/// Why:
///     Every call into Windows fails with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A thrown error with a numeric `code`.
/// ```
use ::windows::core::Error;

/// What:
///     `HRESULT` is Windows' error number,
///     a signed 32 bit number in a wrapper type.
/// Why:
///     The numbers below are compared with what a call answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HResult = number;
/// ```
use ::windows::core::HRESULT;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     A Windows error is turned into one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     "Element not found" (`0x80070490`):
///     what `ToastNotifier.Setting` answers for an app id that is not registered
///     (seen on Windows Server 2025,
///     build 26100).
///     `.cast_signed()` reads the unsigned number as the signed one of the same bits,
///     which is how `HRESULT` stores it.
/// Why:
///     It is how a player without a registration is told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_REGISTERED = 0x80070490;
/// ```
pub const NOT_REGISTERED: HRESULT = HRESULT(0x8007_0490_u32.cast_signed());

/// "The size of the notification content is too large" (`0x803E0115`):
/// what `ToastNotifier.Show` answers for a toast it will not take
/// (seen on Windows Server 2025,
/// build 26100).
pub const TOO_LARGE: HRESULT = HRESULT(0x803E_0115_u32.cast_signed());

/// "Access is denied".
const ACCESS_DENIED: HRESULT = HRESULT(0x8007_0005_u32.cast_signed());

/// What:
///     Sort `error` into the reason a caller can act on.
///     `Error` is taken by value:
///     it is used up into the reason.
///     `fn name(input: Type) -> Type` declares a function;
///     the type after `->` is what it hands back.
/// Why:
///     A caller can act on a reason,
///     not on a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(input: Type): Type
/// ```
pub fn explain(error: Error) -> NotificationError {
    // What:
    //     `.to_string()` copies a borrowed text (`&str`) into an owned one (`String`), which may be kept.
    // Why:
    //     Windows' own sentence goes into the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = `${text}`;
    // ```
    let words = error.to_string();
    // `.code()` is the number alone.
    let code = error.code();
    if code == NOT_REGISTERED {
        // What:
        //     `return` hands a value back to the caller and ends the function.
        // Why:
        //     The first fitting reason ends the function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return NotificationError::NoService(words);
    }
    if code == ACCESS_DENIED {
        return NotificationError::Refused(words);
    }
    return NotificationError::Other(words);
}
