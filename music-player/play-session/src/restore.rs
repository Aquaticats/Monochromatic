//! Which song and place a start shows when the library has changed since.
//!
//! What:
//! `choose_place` picks the newer of the app's own place and the folder's place;
//! `whole_seconds` cuts a position to whole seconds;
//! `resumption_for` decides what a Play request resumes from a saved session and library.
//! Why:
//! both apps compare the same timestamps and saved positions at a start,
//! and an equal time comes from one write,
//! so the folder's readable place wins.

/// Mark of the media library that lies in no chosen folder.
pub const MEDIA_LIBRARY: &str = "media library";

/// Which place a start takes.
///
/// What:
/// `Folder` is the music folder's own file;
/// `App` is the app's own storage;
/// `None` means no track is selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum PlaceSource {
    /// The music folder's file.
    Folder,
    /// The app's own storage.
    App,
    /// No place and nothing selected.
    None,
}

/// The last track and position as the music folder holds them.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct FolderPlace {
    /// Address of the track,
    /// or null while only its path is known.
    pub track_uri: Option<String>,
    /// Path below the opened folder.
    pub path: String,
    /// Position in seconds.
    pub position_secs: f64,
    /// Time of writing in nanoseconds since 1970.
    pub written_at_nanos: i64,
}

/// What a Play request resumes,
/// or why it resumes nothing.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum Resumption {
    /// Play the saved track [uri] from [position_secs].
    Resume {
        /// Saved track address.
        uri: String,
        /// Saved position made usable.
        position_secs: f64,
    },
    /// Nothing was saved.
    NothingSaved,
    /// The finished library no longer lists the saved track.
    SavedTrackGone {
        /// Address the saved track had.
        uri: String,
    },
}

/// Picks the place written last.
///
/// What:
/// with no folder place only a counted app place is taken;
/// with both,
/// the app place must belong to the folder,
/// have a track and be written strictly later.
/// Equal times come from one write,
/// and the folder's readable path spares the key store.
#[must_use]
pub fn choose_place(
    folder: Option<FolderPlace>,
    app_counts: bool,
    app_written_at_nanos: Option<i64>,
) -> PlaceSource {
    let Some(folder_place) = folder else {
        return if app_counts {
            PlaceSource::App
        } else {
            PlaceSource::None
        };
    };
    let app_is_newer: bool = app_counts
        && app_written_at_nanos
            .is_some_and(|app_time| return app_time > folder_place.written_at_nanos);
    return if app_is_newer {
        PlaceSource::App
    } else {
        PlaceSource::Folder
    };
}

/// A position cut to whole seconds,
/// never negative or not-a-number.
#[must_use]
pub fn whole_seconds(position_secs: f64) -> i64 {
    if !position_secs.is_finite() || position_secs <= 0.0 {
        return 0;
    }
    return position_secs.floor() as i64;
}

/// What a Play request resumes from a saved track and the library's addresses,
/// or null while a scan has not delivered a list.
#[must_use]
pub fn resumption_for(
    saved_uri: Option<String>,
    library_uris: Option<Vec<String>>,
    position_secs: f64,
) -> Resumption {
    let Some(uri) = saved_uri else {
        return Resumption::NothingSaved;
    };
    if let Some(uris) = library_uris
        && !uris.contains(&uri)
    {
        return Resumption::SavedTrackGone {
            uri,
        };
    }
    return Resumption::Resume {
        uri,
        position_secs: crate::stored::resolve_position(position_secs, None),
    };
}
