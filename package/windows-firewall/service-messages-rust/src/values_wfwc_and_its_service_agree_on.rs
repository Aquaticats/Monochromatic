//! What:
//!     Fixed values that `wfwc.exe` and its service both have to use alike:
//!     a waiting time,
//!     the name of a registry value,
//!     a hidden command word and three exit codes.
//! Why:
//!     One of the two programs writes or says such a value and the other one looks for it,
//!     so a second copy could differ and neither would notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const RECONCILE_INTERVAL_SECONDS = 300;
//! export const LAST_START_FAILURE_VALUE = 'LastStartFailure';
//! ```

/// What:
///     `RECONCILE_INTERVAL_SECONDS` is how often the service compares its wanted rules with Windows.
/// Why:
///     The service waits this long,
///     and `wfwc doctor` tells a person how long until the service looks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_INTERVAL_SECONDS = 300;
/// ```
pub const RECONCILE_INTERVAL_SECONDS: i64 = 300;

/// What:
///     `LAST_START_FAILURE_VALUE` is the registry value under the service's Parameters key
///     that holds the reason its last start failed.
/// Why:
///     The service writes the reason and setup reads it through this one shared name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_START_FAILURE_VALUE = 'LastStartFailure';
/// ```
pub const LAST_START_FAILURE_VALUE: &str = "LastStartFailure";

/// What:
///     `CONFIRM_POPUP_QUESTION_FLAG` is the hidden word the service passes `wfwc.exe` with one pop-up question number.
/// Why:
///     The service starts `wfwc.exe` with this shared word and the command accepts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIRM_POPUP_QUESTION_FLAG = '--confirm-popup-question';
/// ```
pub const CONFIRM_POPUP_QUESTION_FLAG: &str = "--confirm-popup-question";

/// What:
///     `PERMISSION_EXIT_ANSWERED` is `wfwc.exe`'s exit code after it applied a confirmed answer.
/// Why:
///     The service treats this code as an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_ANSWERED = 0;
/// ```
pub const PERMISSION_EXIT_ANSWERED: u32 = 0;

/// What:
///     `PERMISSION_EXIT_DECLINED` is `wfwc.exe`'s exit code when the person said no
///     or closed Windows' permission window.
/// Why:
///     A declined window decides nothing and is not a trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_DECLINED = 2;
/// ```
pub const PERMISSION_EXIT_DECLINED: u32 = 2;

/// What:
///     `PERMISSION_EXIT_FAILED` is `wfwc.exe`'s exit code when it could not ask or apply the answer.
/// Why:
///     The service logs only this code or an unknown one as trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_FAILED = 3;
/// ```
pub const PERMISSION_EXIT_FAILED: u32 = 3;
