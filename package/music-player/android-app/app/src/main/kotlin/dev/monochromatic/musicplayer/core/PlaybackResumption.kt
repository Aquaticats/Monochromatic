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
    // What:     `val saved: String? = session.selected` reads the saved selected-track URI into a local whose type is
    //           nullable text (`String?`), because a saved session may name no track.
    // Why:      Every branch below is about that one value, and reading it once keeps the three answers about the same
    //           saved track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved: string | null = session.selected;
    // ```
    /** URI of the track the saved session had selected, or null. */
    val saved: String? = session.selected
    // What:     `if (saved == null) { return Resumption.NothingSaved }` is an early return: `==` is Kotlin's null-safe
    //           value equality, and the `NothingSaved` object is the answer for a session that names no track.
    // Why:      A Play request with no saved track must resume nothing rather than start some other track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (saved == null) return { kind: "nothingSaved" };
    // ```
    if (saved == null) {
        // What:     `return Resumption.NothingSaved` hands back the one instance of the "nothing saved" variant.
        // Why:      The caller logs that the request resumes nothing and answers the media session with no items.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "nothingSaved" };
        // ```
        return Resumption.NothingSaved
    }
    // What:     `if (libraryUris != null && saved !in libraryUris) { return Resumption.SavedTrackGone(saved) }` is an
    //           early return whose condition has two parts: `libraryUris != null` says a scan has delivered a list, and
    //           `saved !in libraryUris` is Kotlin's `in` membership test negated, so the saved URI is not listed.
    // Why:      A library that has finished scanning and does not hold the saved track proves the file is gone; only
    //           then is resuming it pointless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (libraryUris !== null && !libraryUris.includes(saved)) {
    //   return { kind: "savedTrackGone", uri: saved };
    // }
    // ```
    if (libraryUris != null && saved !in libraryUris) {
        // What:     `return Resumption.SavedTrackGone(saved)` wraps the missing URI in the "gone" variant.
        // Why:      The log names that URI, so a reader learns which file the device no longer lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "savedTrackGone", uri: saved };
        // ```
        return Resumption.SavedTrackGone(saved)
    }
    // What:     `return Resumption.Resume(uri = saved, positionSecs = resumePositionOf(session.positionSecs))` builds
    //           the "play this track" variant with named arguments: the saved URI, and the saved second made usable by
    //           the helper below.
    // Why:      This is the D86 answer: the saved track comes back at the position it was left, which the Play request
    //           then starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "resume", uri: saved, positionSecs: resumePositionOf(session.positionSecs) };
    // ```
    return Resumption.Resume(uri = saved, positionSecs = resumePositionOf(session.positionSecs))
}

// What:     `fun resumePositionOf(positionSecs: Double): Double` keeps a saved position only when it is a real,
//           non-negative time, and answers zero otherwise.
// Why:      The store keeps the position as raw bits of a `Double`, so a damaged file can hold a negative number or a
//           not-a-number value; seeking to one of those asks the engine for a position no track has.
// Gotcha:   `isFinite()` is false for both `Double.NaN` and the infinities, which comparisons such as `>= 0.0` do not
//           all catch: every comparison with `Double.NaN` is false, so `positionSecs > 0.0` alone would let it through
//           as the `else` value only by luck.
//
// In TS you'd write (pseudocode):
// ```ts
// function resumePositionOf(positionSecs: number): number {
//   return Number.isFinite(positionSecs) && positionSecs > 0 ? positionSecs : 0;
// }
// ```
/** The saved resume position when it is a finite positive number of seconds, otherwise the start of the track. */
private fun resumePositionOf(positionSecs: Double): Double {
    // What:     `if (positionSecs.isFinite() && positionSecs > 0.0) { return positionSecs }` returns the saved second
    //           when it is a real number the engine can seek to: `.isFinite()` rejects not-a-number and the infinities,
    //           and `> 0.0` rejects zero and negatives.
    // Why:      Keep every usable resume position exactly as saved, so a track resumes where it was left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isFinite(positionSecs) && positionSecs > 0) return positionSecs;
    // ```
    if (positionSecs.isFinite() && positionSecs > 0.0) {
        // What:     `return positionSecs` hands the saved second back unchanged (it is the function's tail by early
        //           return, the same value the callers use).
        // Why:      No conversion is needed: both sides hold seconds in a `Double`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return positionSecs;
        // ```
        return positionSecs
    }
    // What:     `return 0.0` is the value for every position the engine cannot be asked for, the `Double` literal
    //           zero.
    // Why:      Starting the saved track from its beginning beats refusing to resume it at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 0;
    // ```
    return 0.0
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
