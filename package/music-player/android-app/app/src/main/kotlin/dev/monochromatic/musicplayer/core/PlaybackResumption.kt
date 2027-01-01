// What a Play request resumes: the track the engine already holds, or the saved session's track and position
// (D11, D86 keep resume always on, with no setting). Pure Kotlin, so a host JVM test decides every case with no
// Android runtime and no media3.

// What:     `package ...musicplayer.core` places this decision beside Session, Queue and LoadOrigin, which it reads.
// Why:      Host JVM unit tests exercise it without the Android framework, and the session layer reaches it through
//           its own package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `sharedResumptionFor` is the crate's Play-request answer.
// Why:      The saved song, unknown-library and gone-library rules are shared with the other app.
import dev.monochromatic.musicplayer.session.Resumption as SharedResumption
import dev.monochromatic.musicplayer.session.resumptionFor as sharedResumptionFor

// What:     `fun resumptionFor(session: Session, libraryUris: List<String>?): Resumption` reads a saved session and the
//           library's URIs and answers what a Play request resumes. `List<String>?` is nullable text list: null means
//           the library scan has not delivered a list yet, so "the saved track is gone" cannot be told.
// Why:      One decision answers every Play request that reached a session holding nothing, so the log line, the
//           media-session item list and the load all agree on which case ran.
// Gotcha:   A null [libraryUris] is NOT "the library holds the track"; it is "unknown", and the answer is to try the
//           saved URI, because the engine opens a file the library has not listed yet and the scan adopts the track
//           when it lands.
//
// In TS you'd write (pseudocode):
// ```ts
// function resumptionFor(session: Session, libraryUris: readonly string[] | null): Resumption {
//   const saved = session.selected;
//   if (saved === null) return { kind: "nothingSaved" };
//   if (libraryUris !== null && !libraryUris.includes(saved)) return { kind: "savedTrackGone", uri: saved };
//   return { kind: "resume", uri: saved, positionSecs: usablePosition(session.positionSecs) };
// }
// ```
/** What a Play request resumes from [session], given the library's [libraryUris] or null while a scan runs. */
fun resumptionFor(session: Session, libraryUris: List<String>?): Resumption {
    /** Answer the shared crate chose for this saved song and library. */
    val answer: SharedResumption = sharedResumptionFor(session.selected, libraryUris, session.positionSecs)
    return when (answer) {
        is SharedResumption.Resume -> Resumption.Resume(uri = answer.uri, positionSecs = answer.positionSecs)
        SharedResumption.NothingSaved -> Resumption.NothingSaved
        is SharedResumption.SavedTrackGone -> Resumption.SavedTrackGone(answer.uri)
    }
}

// What:     `fun resumesLoadedTrack(loadedUri: String?, currentUri: String?): Boolean` answers whether a Play request
//           resumes the track the engine already holds: the engine holds one (`loadedUri != null`) and either no track
//           is current in the library (`currentUri == null`, which is a track loaded before the scan delivered it) or
//           the loaded track IS the current one.
// Why:      A resume request loads the saved track paused before the library scan finishes, so the queue has no current
//           track yet; without this rule the later Play would find nothing to start and load a track again.
// Gotcha:   `==` here is Kotlin's null-safe value equality on nullable text, so two nulls are equal; the explicit null
//           check on `loadedUri` is what keeps "nothing loaded" from answering true.
//
// In TS you'd write (pseudocode):
// ```ts
// function resumesLoadedTrack(loadedUri: string | null, currentUri: string | null): boolean {
//   return loadedUri != null && (currentUri == null || loadedUri == currentUri);
// }
// ```
/** Whether Play resumes the engine's loaded track rather than loading one, given the loaded and current track URIs. */
fun resumesLoadedTrack(loadedUri: String?, currentUri: String?): Boolean {
    // What:     `return loadedUri != null && (currentUri == null || loadedUri == currentUri)` is the whole rule as one
    //           expression: `&&` is logical AND, `||` is logical OR, and the parentheses keep the two alternatives
    //           inside the "something is loaded" test.
    // Why:      The two callers (the deck's toggle and the media session's play) then share one rule instead of
    //           repeating a condition that drifted apart once already.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return loadedUri != null && (currentUri == null || loadedUri == currentUri);
    // ```
    return loadedUri != null && (currentUri == null || loadedUri == currentUri)
}

// What:     `private const val END_ROUNDING_SECS: Double = 0.001` is the slack allowed at the end of a track, in
//           seconds; `Double` is the 64-bit float whose sibling `Float` is 32-bit, and `0.001` is the literal one
//           millisecond.
// Why:      The engine reports its playhead as rendered frames divided by the sample rate, while the duration is the
//           container's length in whole milliseconds, so a track that has ended can report a fraction under its
//           duration; one millisecond covers that rounding and is far shorter than anything a person hears.
//
// In TS you'd write (pseudocode):
// ```ts
// const END_ROUNDING_SECS = 0.001;
// ```
/** Slack at the end of a track in seconds: the millisecond frames and container length differ. */
private const val END_ROUNDING_SECS: Double = 0.001

// What:     `fun sitsAtItsEnd(positionSecs: Double, durationSecs: Double): Boolean` answers whether the engine's
//           playhead is already at the end of the loaded track.
// Why:      A play there only opens the engine's gate and reaches the end it already sits at, so nothing is heard: the
//           real engine reports its natural end once and does not report it again until a load or a seek, which is how
//           the owner's Pixel 6 run of 2026-12-03 ended up parked at the end of the saved track.
// Gotcha:   A track whose length is unknown (`durationSecs == 0.0`) never sits at its end, because "the end" is then
//           not a position the engine can report.
//
// In TS you'd write (pseudocode):
// ```ts
// function sitsAtItsEnd(positionSecs: number, durationSecs: number): boolean {
//   return durationSecs > 0 && positionSecs >= durationSecs - END_ROUNDING_SECS;
// }
// ```
/** Whether [positionSecs] is the end of a track that is [durationSecs] long, as far as the engine can tell. */
fun sitsAtItsEnd(positionSecs: Double, durationSecs: Double): Boolean {
    // What:     `return durationSecs > 0.0 && positionSecs >= durationSecs - END_ROUNDING_SECS` is the whole rule as
    //           one expression: `&&` is logical AND, `>=` is "at or past", and the subtraction is plain arithmetic on
    //           two `Double`s.
    // Why:      One rule decides both places that must not play into an end, so the deck's Play and the media
    //           session's Play cannot drift apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return durationSecs > 0 && positionSecs >= durationSecs - END_ROUNDING_SECS;
    // ```
    return durationSecs > 0.0 && positionSecs >= durationSecs - END_ROUNDING_SECS
}
