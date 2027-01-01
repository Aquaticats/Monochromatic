//! The playback session shared by the desktop and Android music players.
//!
//! What:
//! the stored field names,
//! the desktop JSON record and its tolerant reader,
//! the Android session record and its values,
//! the stored-value fallbacks,
//! and the start-place and Play-request song rules.
//! Why:
//! both apps used to keep their own session code,
//! and one broken field or a changed library could cost more than it should;
//! one crate owns the shared names,
//! defaults and decisions.

/// Stored field names for both platforms.
pub mod keys;

/// Desktop session record,
/// defaults and tolerant JSON reading.
pub mod desktop;

/// Android session record and defaults.
pub mod android;

/// Stored-value fallbacks shared by both apps.
pub mod stored;

/// The four desktop text sizes,
/// their limits and their stored-field rule.
pub mod text_size;

/// Which song and place a start shows when the library changed.
pub mod restore;

pub use android::{
    Session,
    default_session,
};
pub use restore::{
    FolderPlace,
    PlaceSource,
    Resumption,
};

/// The UniFFI surface Android calls behind the `uniffi` feature.
#[cfg(feature = "uniffi")]
#[path = "uniffi_ffi.rs"]
pub mod uniffi_ffi;

// Declare this crate's UniFFI namespace when the feature is on.
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();
