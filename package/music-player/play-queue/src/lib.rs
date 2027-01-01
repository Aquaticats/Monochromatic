//! The play queue shared by the desktop and Android music players.
//!
//! What:
//! this crate owns which track plays next,
//! which played before,
//! how the playback mode shapes the scope of the current page,
//! and how shuffle draws without replacement.
//! It knows neither Slint nor Android,
//! so both apps call one copy of the rule.
//! Why:
//! the desktop and Android players kept the queue twice,
//! and their playback order and page rules drifted apart;
//! one crate owns the answers and their tests.

/// What:
/// `pub mod playback_mode;` declares the playback modes and their stored names.
/// Why:
/// the session file and Android preferences share one set of stored mode strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as playbackMode from "./playback_mode";
/// ```
pub mod playback_mode;

/// What:
/// `pub mod scope;` declares the set of track positions held as stretches.
/// Why:
/// a page and a sequential order stay small even when they hold a million tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scope from "./scope";
/// ```
pub mod scope;

/// What:
/// `pub mod pages;` declares the pages of a list and their identity lookup.
/// Why:
/// the queue finds a track's page and restores a displayed page by identity across a rescan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pages from "./pages";
/// ```
pub mod pages;

/// What:
/// `pub mod play_queue;` declares the queue model,
/// mode and page operations.
/// Why:
/// desktop and Android call one queue for playback order,
/// history and shuffle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as playQueue from "./play_queue";
/// ```
pub mod play_queue;

/// What:
/// `pub use` offers the queue types at the crate root.
/// Why:
/// callers name the queue,
/// page table and mode without a second module hop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Page, Pages, PlayQueue, PlaybackMode, Scope } from "./...";
/// ```
pub use pages::{
    Page,
    Pages,
};
/// What:
/// `PlayQueue` is the queue model.
/// Why:
/// callers name the queue without the module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PlayQueue } from './play_queue';
/// ```
pub use play_queue::PlayQueue;
/// What:
/// `PlaybackMode` is the four-state playback mode.
/// Why:
/// callers name the mode without the module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PlaybackMode } from './playback_mode';
/// ```
pub use playback_mode::PlaybackMode;
/// What:
/// `Scope` and `ScopeBuilder` hold positions as stretches.
/// Why:
/// callers name the scope types without the module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Scope, ScopeBuilder } from './scope';
/// ```
pub use scope::{
    Scope,
    ScopeBuilder,
};

/// What:
/// `#[cfg(feature = "uniffi")] #[path = "uniffi_ffi.rs"] mod uniffi_ffi;` declares the Kotlin bindings surface.
/// Why:
/// Android binds to the queue through UniFFI,
/// and the surface stays off unless the feature is enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./uniffi_ffi";
/// ```
#[cfg(feature = "uniffi")]
#[path = "uniffi_ffi.rs"]
pub mod uniffi_ffi;

// What: declare this crate's UniFFI namespace and buffer helpers when the feature is on.
// Why:  the JNI backend generates the scaffolding from the exported object and records.
//
// In TS you'd write (pseudocode):
// ```ts
// setupScaffolding();
// ```
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();
