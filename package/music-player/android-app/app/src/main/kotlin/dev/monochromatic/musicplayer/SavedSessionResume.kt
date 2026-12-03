// The app's answer to a Play request that reached the media session holding no current track: the saved session's track
// and position, restored paused, or a log line saying why nothing is resumed (D11, D86 keep resume always on).

// What:     `package dev.monochromatic.musicplayer` places this beside PlaybackService, which installs the answer on
//           its media session, and beside PlayerController, which loads the track.
// Why:      It reads the Android preference store through the service and drives the controller directly, so it lives
//           in the Android package rather than the pure `core` one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.util.Log` writes the one line that says what a Play request resumed.
// Why:      "Play resumes nothing" must be visible in logcat, or a reader cannot tell a missing session from a dead
//           session.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import dev.monochromatic.musicplayer.core.Resumption` imports the closed set of answers this class
//           returns.
// Why:      The media session's callback needs to tell "play this track" from the two "resume nothing" cases.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Resumption } from "./core/PlaybackResumption";
// ```
import dev.monochromatic.musicplayer.core.Resumption

// What:     `import dev.monochromatic.musicplayer.core.Session` imports the persisted-session value this class reads.
// Why:      The saved selected track and resume position are the whole input of the decision.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import dev.monochromatic.musicplayer.core.resumptionFor` imports the pure decision over a session and the
//           library's URIs.
// Why:      The rule lives in `core` where a host JVM test covers each case without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { resumptionFor } from "./core/PlaybackResumption";
// ```
import dev.monochromatic.musicplayer.core.resumptionFor

// What:     `private const val TAG: String = "SavedSessionResume"` is a compile-time constant, the logcat tag of this
//           file's lines.
// Why:      `adb logcat -s SavedSessionResume` then shows exactly the resumption decisions.
//
// In TS you'd write (pseudocode):
// ```ts
// const TAG = "SavedSessionResume";
// ```
/** Log tag of the resumption lines. */
private const val TAG: String = "SavedSessionResume"

// What:     `interface SavedSessionResumption` declares the one thing the media session's callback needs from the app:
//           an answer to "what does this Play request resume?". An interface lets a test hand the callback a fixed
//           answer.
// Why:      The callback is media3's object and the answer needs the controller and the preference store; the interface
//           is the seam between them, so neither side reaches into the other.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SavedSessionResumption {
//   answer(startPlayback: boolean): Resumption;
// }
// ```
/** What a Play request that reached a session holding nothing resumes. */
interface SavedSessionResumption {
    // What:     `fun answer(startPlayback: Boolean): Resumption` declares the one method: `startPlayback` is true when
    //           the controller asked for playback and false when it only asked for the item's metadata.
    // Why:      media3 asks twice in different situations, and a metadata-only ask must not start audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer(startPlayback: boolean): Resumption;
    // ```
    /**
     * The saved track and position this Play request resumes, or why it resumes nothing; with [startPlayback] true the
     * track is loaded paused so the following play starts it from the saved second.
     */
    fun answer(startPlayback: Boolean): Resumption
}

// What:     `class SavedSessionResume(private val controller: PlayerController, private val savedSession: () ->
//           Session)` implements the interface from the two things it needs: the brain that loads tracks, and a
//           function returning the session as last saved. `() -> Session` is a function type, Kotlin's "a value that is
//           called to give a `Session`" (the sibling `Session` would be a value read once at construction).
// Why:      The saved session changes as the person uses the app, so it is read at each request rather than captured;
//           and the class holds one dependency that decides everything, which a test supplies with a fixed session.
// Gotcha:   The class takes a `PlayerController` rather than an `AudioEngine`, because a resume must also select the
//           saved track in the queue when the library holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// class SavedSessionResume implements SavedSessionResumption {
//   constructor(private readonly controller: PlayerController, private readonly savedSession: () => Session) {}
// }
// ```
/**
 *           Answers a Play request from the saved session: the track and position it holds, restored paused when
 *           playback is asked for, or a log line saying there is nothing to resume.
 *
 * @param controller brain that loads the resumed track and holds the library the decision reads
 * @param savedSession session as last written by [SessionStore], read at each request
 */
class SavedSessionResume(
    private val controller: PlayerController,
    private val savedSession: () -> Session,
) : SavedSessionResumption {
    // What:     `override fun answer(startPlayback: Boolean): Resumption` implements the interface's method; `override`
    //           is what marks it as the implementation of a declared member.
    // Why:      Every Play request that reached the session holding nothing goes through this one decision, so its log
    //           line is the record of what happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer(startPlayback: boolean): Resumption { ... }
    // ```
    /**
     * Answers with the saved track, restored paused when [startPlayback] is true, or with the reason nothing is
     * resumed.
     */
    override fun answer(startPlayback: Boolean): Resumption {
        // What:     `val session: Session = savedSession()` calls the supplied function and stores one `Session` value.
        // Why:      Reading it once means the decision below cannot see two different saved sessions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session: Session = this.savedSession();
        // ```
        /** The session as last saved: selected track URI, resume position and playback settings. */
        val session: Session = savedSession()
        // What:     `val libraryUris: List<String>? = if (controller.uiState.loading) null else
        //           controller.urisSnapshot()` reads the library's URIs, or null while a scan is still running.
        //           `uiState.loading` is the brain's flag for a load in flight, and `urisSnapshot()` copies the URI
        //           list.
        // Why:      A scan in flight may simply not have reached the saved track yet, so "the library does not hold it"
        //           would be wrong then; null tells the pure rule that the answer is unknown.
        // Gotcha:   The ternary is spelled `if (cond) a else b` in Kotlin, an EXPRESSION that yields a value, so it can
        //           initialise a `val`; TS's `cond ? a : b` means the same thing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const libraryUris: readonly string[] | null = this.controller.uiState.loading
        //   ? null
        //   : this.controller.urisSnapshot();
        // ```
        /** The library's URIs, or null while a scan has not delivered one. */
        val libraryUris: List<String>? = if (controller.uiState.loading) null else controller.urisSnapshot()
        // What:     `val resumption: Resumption = resumptionFor(session = session, libraryUris = libraryUris)` runs the
        //           pure rule with both inputs passed by name.
        // Why:      One decision, so the log line and the load below always describe the same case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resumption: Resumption = resumptionFor(session, libraryUris);
        // ```
        /** What this request resumes, or why it resumes nothing. */
        val resumption: Resumption = resumptionFor(session = session, libraryUris = libraryUris)
        // What:     `when (resumption) { is Resumption.Resume -> ...; Resumption.NothingSaved -> ...; is
        //           Resumption.SavedTrackGone -> ... }` is Kotlin's `switch` as an EXPRESSION over a sealed type: `is`
        //           tests a variant and smart-casts it, and a `data object` variant is matched by its name alone. The
        //           compiler proves the three arms cover the interface, so no `else` is needed.
        // Why:      Each case has its own log line, and only the first restores anything.
        // Gotcha:   In a `when` over a nullable or non-sealed subject Kotlin would demand an `else`; here the sealed
        //           interface is what makes the three arms exhaustive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (resumption.kind) {
        //   case "resume": /* log, then restore when startPlayback */ break;
        //   case "nothingSaved": /* log */ break;
        //   case "savedTrackGone": /* log */ break;
        // }
        // ```
        when (resumption) {
            is Resumption.Resume -> {
                // What:     `Log.i(TAG, "play request resumes uri=... position=... playback=...")` records the URI, the
                //           saved second and whether playback was asked for, with `${...}` string interpolation.
                // Why:      A reader of logcat learns exactly which track a Play key resumed, which is what the defect
                //           report lacked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.info(`[${TAG}] play request resumes uri=${resumption.uri} ...`);
                // ```
                Log.i(
                    TAG,
                    "play request resumes uri=${resumption.uri} position=${resumption.positionSecs} " +
                        "playback=$startPlayback",
                )
                // What:     `if (startPlayback) { controller.resumeTrack(uri = ..., positionSecs = ..., displayPath =
                //           session.selectedDisplay) }` loads the saved track only when the controller asked for
                //           playback, with the URI, second and saved name passed by name.
                // Why:      A metadata-only ask describes the item; starting audio then would be the opposite of what
                //           was requested. The name is what the media session shows while the library scan has not
                //           listed the track yet.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (startPlayback) {
                //   this.controller.resumeTrack(resumption.uri, resumption.positionSecs, session.selectedDisplay);
                // }
                // ```
                if (startPlayback) {
                    controller.resumeTrack(
                        uri = resumption.uri,
                        positionSecs = resumption.positionSecs,
                        displayPath = session.selectedDisplay,
                    )
                }
            }
            // What:     `Resumption.NothingSaved -> Log.i(...)` is the arm for a store that names no selected track:
            //           the arrow `->` separates the pattern from the code that runs for it.
            // Why:      The request resumes nothing, and saying so in the log is how a reader tells this apart from a
            //           disk read that failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "nothingSaved": console.info(`[${TAG}] play request resumes nothing: no session is saved`); break;
            // ```
            Resumption.NothingSaved -> Log.i(TAG, "play request resumes nothing: no session is saved")
            // What:     `is Resumption.SavedTrackGone -> Log.i(...)` is the arm for a saved track the finished scan
            //           does not list, and it interpolates that track's URI.
            // Why:      Nothing is loaded for a file the device no longer has, and the log names which file went away.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //           case "savedTrackGone": console.info(`[${TAG}] play request resumes nothing:
            //           uri=${resumption.uri}`); break;
            // ```
            is Resumption.SavedTrackGone -> Log.i(
                TAG,
                "play request resumes nothing: the saved track is gone uri=${resumption.uri}",
            )
        }
        // What:     `return resumption` hands the same value back as the method's tail, so the caller can build the
        //           media session's item list from it.
        // Why:      The media session needs the URI and position to describe what it will play, and the value is
        //           already computed here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return resumption;
        // ```
        return resumption
    }
}
