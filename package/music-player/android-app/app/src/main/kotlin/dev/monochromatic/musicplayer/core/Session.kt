// A session is the platform-independent value restored before Android scans its
// library. Android persists the library grant separately, so this record stores only
// selected-track identity and the name the app showed for it, resume state, volume,
// and one playback mode.

// What:     `package ...core` places this pure value beside Queue and PlaybackMode.
// Why:      Host JVM tests can exercise the model without Android framework classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `data class Session(...)` is Kotlin's immutable value-record syntax.
//           It generates structural equality and a `copy` method from the declared
//           read-only properties.
// Why:      Restore and persistence code exchange one comparable snapshot without
//           retaining independent shuffle and repeat state.
//
// In TS you'd write (pseudocode):
// ```ts
// type Session = {
//   readonly selected: string | null;
//   readonly selectedDisplay: string | null;
//   readonly positionSecs: number;
//   readonly volume: number;
//   readonly playbackMode: PlaybackMode;
// };
// ```
/** Describes the Android playback state that survives process restarts. */
data class Session(
    // What:     `String?` is nullable text, unlike non-null `String`.
    // Why:      No selected track is a valid first-run and post-rescan state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly selected: string | null;
    // ```
    /** Stable content URI text for the selected track, or null. */
    val selected: String? = null,

    // What:     `String?` is nullable text, so `selectedDisplay` holds the display path the library showed for the
    //           selected track, or null when nothing is selected or the store predates this field.
    // Why:      A Play request reaches a restarted service before any scan has delivered the library, and the media
    //           notification has to name the track it resumes; this is the name the app already showed for it.
    // Gotcha:   `selected` is the identity the resume opens the file by; this is only a label, and the scan's own
    //           display path replaces it as soon as the library holds the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly selectedDisplay: string | null;
    // ```
    /** Display path of the selected track as the library showed it, or null when the store does not hold one. */
    val selectedDisplay: String? = null,

    // What:     `Double` is Kotlin's 64-bit floating type; `Float` is its 32-bit
    //           sibling.
    // Why:      Position keeps sub-second precision for long tracks, so it uses
    //           Double rather than Float.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly positionSecs: number;
    // ```
    /** Resume position in seconds. */
    val positionSecs: Double = 0.0,

    // What:     `Float` is Kotlin's 32-bit floating type; `Double` is its wider
    //           sibling.
    // Why:      Volume matches the 32-bit audio path and needs no Double precision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly volume: number;
    // ```
    /** Output gain from zero to one. */
    val volume: Float = 1.0f,

    // What:     `PlaybackMode` is the closed four-state enum from the sibling file.
    // Why:      One value, rather than shuffle plus a boolean, makes exactly one
    //           playback behavior selected and persisted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly playbackMode: PlaybackMode;
    // ```
    /** Selected behavior for completion and transport. */
    val playbackMode: PlaybackMode = PlaybackMode.IN_ORDER,

    // What:     `selectedGain: Float?` is nullable 32-bit floating-point gain the saved track is known to have, or
    //           null when the session knew none. `Double` is its 64-bit sibling; the native attenuation path carries
    //           gains as 32-bit `f32`, so `Float` matches it bit for bit.
    // Why:      A resume by media key and the launch restore start at this gain before the cache answers, and null
    //           keeps an unmeasured track's ceiling start from being saved as a measurement.
    // Gotcha:   `selectedGain` is only filled when the sealed selection is opened; a plain read has no gain yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly selectedGain: number | null;
    // ```
    /** Gain the saved track is known to have, or null when the session knows none. */
    val selectedGain: Float? = null,
    // What:     `String?` and `Long?` are values that may be null; `Long` is a 64-bit integer.
    // Why:      The app's storage must say which library its place belongs to and when it was written, so it can be
    //           compared with the music folder's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // placeLibrary: string | null; placeWrittenAtNanos: bigint | null;
    // ```
    /** Mark of the library the selected track and position belong to, or null when none was stored. */
    val placeLibrary: String? = null,
    /** Time the place was written in nanoseconds since 1970, or null when none was stored. */
    val placeWrittenAtNanos: Long? = null,
)
