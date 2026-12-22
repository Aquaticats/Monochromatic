//! What:
//!  The shared bounds and file modes every guest driver uses:
//!  host command timeout,
//!  guest timeout margin,
//!  poll interval,
//!  swap size,
//!  recipe step timeout,
//!  launcher start-record wait and private folder and log modes.
//! Why:
//!  The TypeScript module `mvm-guest-bounds.ts` carries one answer for every
//!  guest driver.
//!  Keeping the values here lets the eventual Rust runner share
//!  the same bounds without reading process state or starting a guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const HOST_COMMAND_TIMEOUT_MS = 120_000;
//! export const RECIPE_STEP_TIMEOUT_MS = HOST_COMMAND_TIMEOUT_MS * 60;
//! ```

/// What:
///  Milliseconds one host command may take:
///  the `mvm` client calls and the
///  host's `tar` around a guest run.
///  `i64` is signed because guest timeout arithmetic can fall below zero
///  when a caller gives a bound shorter than the margin (siblings `u64` and
///  `i32` cannot hold the subtraction result consistently).
/// Why:
///  Every host command uses one bound so a stalled client is stopped at the
///  same deadline everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HOST_COMMAND_TIMEOUT_MS = 120_000;
/// ```
pub const HOST_COMMAND_TIMEOUT_MS: i64 = 120_000;

/// What:
///  Seconds the guest's own `timeout` fires before `mvm`'s kill.
///  `i64` matches the millisecond arithmetic and the sibling signed types
///  (`i32` is narrower and `u64` cannot represent a negative guest timeout).
/// Why:
///  A script that runs away is stopped inside the guest,
///  where its log is,
///  instead of losing the transport with the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const GUEST_TIMEOUT_MARGIN_SECONDS = 60;
/// ```
pub const GUEST_TIMEOUT_MARGIN_SECONDS: i64 = 60;

/// What:
///  How often the host asks a guest whether a detached script has finished,
///  in milliseconds.
///  `i64` matches the timeout units and allows the same arithmetic as the
///  TypeScript number (siblings `u32` and `i32` were considered and rejected
///  for consistency with the bounds).
/// Why:
///  A build takes minutes,
///  so a closer poll only costs the guest agent's own
///  answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POLL_INTERVAL_MS = 15_000;
/// ```
pub const POLL_INTERVAL_MS: i64 = 15_000;

/// What:
///  The swap file a guest adds,
///  in gibibytes,
///  as the shell word `6G`.
///  `&'static str` is baked into the executable and does not allocate
///  (sibling `String` would own a fresh buffer).
/// Why:
///  One `rustc` of this crate's tests at 6.7 to 6.9 GiB must not exhaust the
///  guest's 8 GiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SWAP_GIBIBYTES = '6G';
/// ```
pub const SWAP_GIBIBYTES: &str = "6G";

/// What:
///  How many host-command bounds one guest-recipe step gets before its own
///  compile and install work,
///  as a plain count.
///  `i64` multiplies with the millisecond bound (siblings `u32` and `usize`
///  would require casts before the product).
/// Why:
///  The recipe builds packages,
///  OpenZFS and the Rust toolchain inside one
///  step,
///  so one host-command bound is too short for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECIPE_BOUNDS_PER_HOST_COMMAND = 60;
/// ```
const RECIPE_BOUNDS_PER_HOST_COMMAND: i64 = 60;

/// What:
///  Milliseconds one guest-recipe step may take.
///  `i64` holds the multiplied bound without a narrowing cast.
/// Why:
///  A long recipe step gets sixty host-command bounds before it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RECIPE_STEP_TIMEOUT_MS = HOST_COMMAND_TIMEOUT_MS * RECIPE_BOUNDS_PER_HOST_COMMAND;
/// ```
pub const RECIPE_STEP_TIMEOUT_MS: i64 =
    HOST_COMMAND_TIMEOUT_MS * RECIPE_BOUNDS_PER_HOST_COMMAND;

/// What:
///  Milliseconds in one second,
///  so a bound stated in milliseconds becomes
///  the whole seconds a shell's `timeout` takes.
///  `i64` divides with the other millisecond bounds.
/// Why:
///  One named constant keeps the conversion from being written twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MILLISECONDS_PER_SECOND = 1_000;
/// ```
pub const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// What:
///  How long the guest's launcher waits,
///  in seconds,
///  for the step file it
///  started to write its own start record:
///  half of one host command's bound.
///  `i64` holds the division result and compares with the other bounds.
/// Why:
///  A step file whose shell never ran becomes news before the host's own bound
///  stops the launcher,
///  which would lose the launcher's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STEP_START_RECORD_WAIT_SECONDS = HOST_COMMAND_TIMEOUT_MS / MILLISECONDS_PER_SECOND / 2;
/// ```
pub const STEP_START_RECORD_WAIT_SECONDS: i64 =
    HOST_COMMAND_TIMEOUT_MS / MILLISECONDS_PER_SECOND / 2;

/// What:
///  Seconds between two looks of the start-record wait.
///  `i64` interpolates directly into the shell script text.
/// Why:
///  A shell's `sleep` takes whole seconds and the step file's first line
///  normally runs in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STEP_START_RECORD_POLL_SECONDS = 1;
/// ```
pub const STEP_START_RECORD_POLL_SECONDS: i64 = 1;

/// What:
///  The permissions a folder a driver makes has:
///  the account that runs the
///  driver,
///  and nobody else.
///  `u32` is the mode type `std::os::unix::fs::PermissionsExt::from_mode`
///  takes (siblings `u16` and `i32` would need a cast).
/// Why:
///  A driver's folders hold guest credentials and logs that no other account
///  may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FOLDER_MODE = 0o700;
/// ```
pub const FOLDER_MODE: u32 = 0o700;

/// What:
///  The permissions a log a driver writes has:
///  the account that runs the
///  driver,
///  and nobody else.
///  `u32` matches the permissions mode API and the sibling folder mode.
/// Why:
///  A guest log holds guest output and fixture names,
///  and this machine's
///  `/home` is shared with other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LOG_FILE_MODE = 0o600;
/// ```
pub const LOG_FILE_MODE: u32 = 0o600;
