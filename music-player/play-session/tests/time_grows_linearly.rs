//! Times resuming a saved song from a growing library.
//!
//! What:
//! checks that the work of answering what a Play request resumes grows linearly with the library size.
//! Why:
//! a million-track library must not make one Play request scan more than its list once.

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use std::hint::black_box;

use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
use play_session::restore::Resumption;
use play_session::restore::resumption_for;

/// The library grows from this many addresses.
const FIRST_TRACKS: usize = 1_000;

/// The address of one invented track at a library size.
fn address_of(tracks: usize) -> String {
    return format!("content://invented/track/{tracks}");
}

/// A library of `tracks` invented addresses and the saved song at its end.
fn library_of(tracks: usize) -> (String, Vec<String>) {
    let saved: String = address_of(tracks - 1);
    let mut library: Vec<String> = Vec::with_capacity(tracks);
    for index in 0..tracks {
        library.push(address_of(index));
    }
    return (saved, library);
}

/// Resuming a saved song from a library of one growing size stays linear.
#[test]
fn time_growth_of_resuming_a_saved_song_is_linear() {
    assert_time_grows_linearly(
        "resuming a saved song from a growing library",
        FIRST_TRACKS,
        |tracks: usize| return tracks,
        |tracks: &mut usize| {
            let (saved, library) = library_of(*tracks);
            let answer = resumption_for(Some(saved), Some(library), 12.5);
            assert!(matches!(answer, Resumption::Resume { .. }));
            black_box(answer);
        },
    );
}
