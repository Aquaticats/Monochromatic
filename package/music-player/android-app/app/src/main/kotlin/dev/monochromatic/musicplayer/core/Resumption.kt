// The closed set of answers to "what does this Play request resume?": the saved track and position, or the
// reason nothing is resumed (D11, D86 keep resume always on).

// What:     `package ...musicplayer.core` places this closed set beside Session, Queue and the resumption decision that
//           returns it.
// Why:      The session layer and the media session's callback name these variants, and a host JVM test walks every one
//           of them without the Android framework.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `sealed interface Resumption` declares a closed set of answers to "what does this Play request resume?": a
//           closed set means every variant lives in this file, so `when` over it needs no `else` branch.
// Why:      The Play request has three outcomes the log and the media session must tell apart: play the saved track,
//           resume nothing because nothing was ever saved, and resume nothing because the saved file is gone.
// Gotcha:   `sealed` is not TS's `interface`: it forbids implementors outside this file, which is what lets the
//           compiler prove a `when` covers every case.
//
// In TS you'd write (pseudocode):
// ```ts
// type Resumption =
//   | { kind: "resume"; uri: string; positionSecs: number }
//   | { kind: "nothingSaved" }
//   | { kind: "savedTrackGone"; uri: string };
// ```
/** What one Play request that reached a session holding no current track resumes, or why it resumes nothing. */
sealed interface Resumption {
    // What:     `data class Resume(...)` is the variant that plays a saved track: `val uri` is the track's content URI
    //           and `val positionSecs` the second to start it at. `data class` gives structural equality and `copy`.
    // Why:      The session layer needs both values to load the track and seek, and a test compares whole values.
    // Gotcha:   `Double` here is Kotlin's 64-bit float (the 32-bit sibling is `Float`); the session stores the resume
    //           position as seconds in a `Double`, so no conversion is lost on the way in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: "resume"; uri: string; positionSecs: number }
    // ```
    /** Play the saved track [uri] from [positionSecs], which is never negative and never not-a-number. */
    data class Resume(val uri: String, val positionSecs: Double) : Resumption

    // What:     `data object NothingSaved` is the variant for a preference file that names no selected track, so there
    //           is nothing to resume. A `data object` is a value type with one instance and readable equality.
    // Why:      A first install asks for Play with no session at all, and the answer must say so instead of inventing a
    //           track to start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: "nothingSaved" }
    // ```
    /** Nothing was ever saved, so the Play request resumes nothing. */
    data object NothingSaved : Resumption

    // What:     `data class SavedTrackGone(val uri: String)` is the variant for a saved track the library no longer
    //           holds, so the file was deleted or its provider stopped listing it.
    // Why:      Resuming a URI nothing can open would fail a load for no reason; naming the URI in the log is what
    //           tells a reader which file went away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: "savedTrackGone"; uri: string }
    // ```
    /** The saved track [uri] is not in the library any more, so the Play request resumes nothing. */
    data class SavedTrackGone(val uri: String) : Resumption
}
