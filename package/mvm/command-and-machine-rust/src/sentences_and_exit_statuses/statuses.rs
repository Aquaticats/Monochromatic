//! What:
//!     The exit status numbers a `run-commit` run can end with on its own,
//!     apart from the guest command's own status.
//! Why:
//!     A caller such as a GitHub job reads these numbers to tell a lost
//!     machine,
//!     a lost connection,
//!     an unrented machine and a command that
//!     never started apart from a command that ran and failed.
//!     The numbers are today's numbers and must stay as they are.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statuses.ts
//! export const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS = 121;
//! ```

/// What:
///     `121` means the machine was gone before the command's own status could
///     be read.
/// Why:
///     No shell uses `121`,
///     so a caller can tell a gone machine from every
///     command's own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS = 121;
/// ```
pub const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS: i32 = 121;

/// What:
///     `120` means no machine could be rented,
///     so the command never started.
/// Why:
///     A caller can tell a run that rented no machine from a command that ran
///     and failed,
///     and it stays apart from `121`,
///     `122`,
///     `123`,
///     `125` and
///     coreutils timeout's `124`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_NO_MACHINE_EXIT_STATUS = 120;
/// ```
pub const RUN_COMMIT_NO_MACHINE_EXIT_STATUS: i32 = 120;

/// What:
///     `122` means no connection carried any record within the retry window,
///     so the guest runner never answered and the command may not have
///     started.
/// Why:
///     The caller can tell this case apart from a record that stopped after
///     the command had started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_NO_RECORD_EXIT_STATUS = 122;
/// ```
pub const RUN_COMMIT_NO_RECORD_EXIT_STATUS: i32 = 122;

/// What:
///     `123` means the command had started in the guest,
///     then no connection
///     carried a record within the retry window.
/// Why:
///     The command may still run in the guest,
///     and a caller must know that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS = 123;
/// ```
pub const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS: i32 = 123;

/// What:
///     `125` means the guest failed during checkout or preparation,
///     before the
///     caller's command line started.
/// Why:
///     No worktree template is saved from such a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS = 125;
/// ```
pub const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS: i32 = 125;

/// What:
///     `3` means a one-shot run's destroy did not confirm the machine gone,
///     and the guest command itself succeeded.
/// Why:
///     The machine may still stand and still bill,
///     and a script that reads a
///     run's status can tell that from a success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_MAY_STILL_STAND_EXIT_STATUS = 3;
/// ```
pub const MACHINE_MAY_STILL_STAND_EXIT_STATUS: i32 = 3;

/// What:
///     `255` is the status OpenSSH and remote command transports use when the
///     connection failed rather than the guest command answering.
/// Why:
///     One transport status tells a lost connection from the command's own
///     exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_LOST_EXIT_STATUS = 255;
/// ```
pub const CONNECTION_LOST_EXIT_STATUS: i32 = 255;
