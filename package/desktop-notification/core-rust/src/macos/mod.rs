//! macOS:
//! notifications through `UNUserNotificationCenter`.
//!
//! The files,
//! each using only those listed before it:
//! `center`,
//! `board`,
//! `system_center`,
//! `shared_board`,
//! `poster`,
//! `progress`,
//! and for the tests `recording_center`.

/// What:
///     `mod center;` declares that the file `center.rs` is part of this folder's code;
///     a `mod` is a namespace.
///     Without `pub` it is seen only inside this folder.
///     It holds the seam to the system's center.
/// Why:
///     A file that is not declared is not built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as center from './center';
/// ```
mod center;
/// What is up,
/// what is offered and what a press does.
mod board;
/// The real center and the delegate that hears presses.
mod system_center;
/// The one board of this process.
mod shared_board;
/// Post,
/// replace and withdraw.
mod poster;
/// The progress of a running job.
mod progress;

/// Offers `Poster`.
/// What:
///     `pub use` imports a name and offers it onwards,
/// as a re-export.
/// Without it the name stays inside the folder.
/// Why:
///     The crate offers every system's poster under one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Poster } from './poster';
/// ```
pub use poster::Poster;

/// Offers `Shown`.
/// What:
///     `pub use` imports a name and offers it onwards,
/// as a re-export.
/// The same re-export.
/// Why:
///     An app keeps it to replace or withdraw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Shown } from './poster';
/// ```
pub use poster::Shown;

/// Offers `ProgressNotification`.
/// What:
///     `pub use` imports a name and offers it onwards,
/// as a re-export.
/// The same re-export.
/// Why:
///     An app builds one for its job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ProgressNotification } from './progress';
/// ```
pub use progress::ProgressNotification;

/// Offers `ProgressSignal`.
/// What:
///     `pub use` imports a name and offers it onwards,
/// as a re-export.
/// The same re-export.
/// Why:
///     An app passes it back to `read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ProgressSignal } from './progress';
/// ```
pub use progress::ProgressSignal;

/// A center that records its calls,
/// for the tests.
/// `#[cfg(test)]` compiles the next item only for tests.
#[cfg(test)]
mod recording_center;
