// Symphonia
// Copyright (c) 2019-2026 The Project Symphonia Developers.
//
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What:
//!     The ID3v1 numeric genre table,
//!     also used by iTunes `gnre` atom values and ID3v2 `TCON` frames.
//!     Each byte value maps to a genre name,
//!     and a value outside the table has no name.
//! Why:
//!     Three formats store the same numeric genre index,
//!     so one table keeps the words identical everywhere.
//!     The table is borrowed static text adapted from the original Symphonia genre table,
//!     which means no allocation happens when a genre is named.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function genre(index: number): string | undefined { return GENRES[index]; }
//! ```

/// What:
///     `genre` looks up one numeric genre index and returns its borrowed name.
///     `index: u8` is the one-byte genre value from an ID3v1 footer,
///     an iTunes `gnre` atom or an ID3v2 `TCON` frame.
///     The returned `Option<&'static str>` is either a name borrowed from the table,
///     or `None` when the index is outside the table.
///     `Option<T>` is Rust's way to write `T | undefined`,
///     with `Some` holding a value and `None` holding nothing.
///     `&'static str` is borrowed text baked into the program for its whole run;
///     its sibling `String` is an owned heap buffer that would allocate on every lookup.
/// Why:
///     Every container calls this same lookup so an index shows the same genre everywhere.
///     An unknown index must stay silent rather than inventing a name.
///     Returning borrowed text avoids one allocation per genre tag read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function genre(index: number): string | undefined {
///   return GENRES[index];
/// }
/// ```
pub(crate) fn genre(index: u8) -> Option<&'static str> {
    // Widen the one-byte index to usize for the slice lookup; `get` returns None past the end.
    // `.copied()` turns the borrowed Option<&&str> into Option<&str> by copying the pointer and length.
    return GENRES.get(usize::from(index)).copied();
}

/// What:
///     `GENRES: &[&str]` is the ordered table of genre names,
///     where the index into the slice is the numeric genre value.
///     `&[&str]` is a borrowed slice of borrowed text slices;
///     its sibling `Vec<String>` would own every name separately on the heap.
/// Why:
///     The names never change at run time,
///     so a static borrowed slice compiled into the program is enough and costs no startup work.
///     The table holds the original ID3v1 genres followed by the Winamp 1.91+ and Winamp 5.0+ extensions,
///     matching the previous player's genre words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GENRES: readonly string[] = ['Blues', 'Classic rock', /* ... */];
/// ```
const GENRES: &[&str] = &[
    // Standard Genres as per ID3v1 specification
    "Blues",
    "Classic rock",
    "Country",
    "Dance",
    "Disco",
    "Funk",
    "Grunge",
    "Hip-Hop",
    "Jazz",
    "Metal",
    "New Age",
    "Oldies",
    "Other",
    "Pop",
    "Rhythm and Blues",
    "Rap",
    "Reggae",
    "Rock",
    "Techno",
    "Industrial",
    "Alternative",
    "Ska",
    "Death metal",
    "Pranks",
    "Soundtrack",
    "Euro-Techno",
    "Ambient",
    "Trip-Hop",
    "Vocal",
    "Jazz & Funk",
    "Fusion",
    "Trance",
    "Classical",
    "Instrumental",
    "Acid",
    "House",
    "Game",
    "Sound clip",
    "Gospel",
    "Noise",
    "Alternative Rock",
    "Bass",
    "Soul",
    "Punk",
    "Space",
    "Meditative",
    "Instrumental Pop",
    "Instrumental Rock",
    "Ethnic",
    "Gothic",
    "Darkwave",
    "Techno-Industrial",
    "Electronic",
    "Pop-Folk",
    "Eurodance",
    "Dream",
    "Southern Rock",
    "Comedy",
    "Cult",
    "Gangsta",
    "Top 40",
    "Christian Rap",
    "Pop/Funk",
    "Jungle",
    "Native US",
    "Cabaret",
    "New Wave",
    "Psychedelic",
    "Rave",
    "Show tunes",
    "Trailer",
    "Lo-Fi",
    "Tribal",
    "Acid Punk",
    "Acid Jazz",
    "Polka",
    "Retro",
    "Musical",
    "Rock 'n Roll",
    "Hard Rock",
    // Winamp 1.91+ Extended Genres
    "Folk",
    "Folk-Rock",
    "National Folk",
    "Swing",
    "Fast Fusion",
    "Bebop",
    "Latin",
    "Revival",
    "Celtic",
    "Bluegrass",
    "Avantgarde",
    "Gothic Rock",
    "Progressive Rock",
    "Psychedelic Rock",
    "Symphonic Rock",
    "Slow rock",
    "Big Band",
    "Chorus",
    "Easy Listening",
    "Acoustic",
    "Humour",
    "Speech",
    "Chanson",
    "Opera",
    "Chamber music",
    "Symphonia",
    "Symphony",
    "Booty bass",
    "Primus",
    "Porn groove",
    "Satire",
    "Slow jam",
    "Club",
    "Tango",
    "Samba",
    "Folklore",
    "Ballad",
    "Power ballad",
    "Rhythmic Soul",
    "Freestyle",
    "Duet",
    "Punk Rock",
    "Drum solo",
    "A cappella",
    "Euro-House",
    "Dance Hall",
    "Goa",
    "Drum & Bass",
    "Club-House",
    "Hardcore Techno",
    "Terror",
    "Indie",
    "BritPop",
    // Genre #133 was originally defined to be an offensive term. Symphonia uses the inoffensive
    // version from Winamp 5.63+.
    "Afro-Punk",
    "Polsk Punk",
    "Beat",
    "Christian Gangsta Rap",
    "Heavy Metal",
    "Black Metal",
    "Crossover",
    "Contemporary Christian",
    "Christian rock",
    "Merengue",
    "Salsa",
    "Thrash Metal",
    "Anime",
    "Jpop",
    "Synthpop",
    // Winamp 5.0+ Extended Genres
    "Abstract",
    "Art Rock",
    "Baroque",
    "Bhangra",
    "Big beat",
    "Breakbeat",
    "Chillout",
    "Downtempo",
    "Dub",
    "EBM",
    "Eclectic",
    "Electro",
    "Electroclash",
    "Emo",
    "Experimental",
    "Garage",
    "Global",
    "IDM",
    "Illbient",
    "Industro-Goth",
    "Jam Band",
    "Krautrock",
    "Leftfield",
    "Lounge",
    "Math Rock",
    "New Romantic",
    "Nu-Breakz",
    "Post-Punk",
    "Post-Rock",
    "Psytrance",
    "Shoegaze",
    "Space Rock",
    "Trop Rock",
    "World Music",
    "Neoclassical",
    "Audiobook",
    "Audio theatre",
    "Neue Deutsche Welle",
    "Podcast",
    "Indie-Rock",
    "G-Funk",
    "Dubstep",
    "Garage Rock",
    "Psybient",
];
