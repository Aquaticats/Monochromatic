package dev.monochromatic.musicplayer

// What:     `internal class TransportWish(...)` is a class seen inside this module only. Its constructor takes
//           four FUNCTIONS: `() -> PendingLoad?` takes nothing and returns the load still opening or `null`,
//           `() -> Boolean` returns a yes or no, `() -> Unit` returns nothing (`void`).
// Why:      A pause or a play can come while the track's file is still being opened, before the engine holds the
//           load. Every speaker (a person, the audio focus, pulled headphones) then has to reach that waiting load
//           as well as the engine. Taking functions keeps this free of Android and JNI, so a host test runs it.
//
// In TS you'd write (pseudocode):
// ```ts
// class TransportWish {
//   constructor(opening: () => PendingLoad | null, engineWishesToPlay: () => boolean,
//               enginePlay: () => void, enginePause: () => void) {}
// }
// ```
/**
 * The last word on playing or pausing, delivered to the load still opening and to the engine.
 */
internal class TransportWish(
    private val opening: () -> PendingLoad?,
    private val engineWishesToPlay: () -> Boolean,
    private val enginePlay: () -> Unit,
    private val enginePause: () -> Unit,
) {
    // What:     `private var ...: Boolean = false` is a reassignable yes or no.
    // Why:      While a track opens behind the one that is heard there are two tracks, each with its own wish. A call
    //           or another short interruption pauses both, and its end gives back to each only what it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private resumeHeard = false;
    // ```
    /** Whether the end of a short interruption starts the engine's track again. */
    private var resumeHeard: Boolean = false

    // What:     a second flag of the same kind.
    // Why:      it is the wish of the load still opening, kept apart from the heard track's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private resumeOpening = false;
    // ```
    /** Whether the track still opening was wanted playing when the interruption came. */
    private var resumeOpening: Boolean = false

    // What:     `fun personSpoke()` takes nothing and returns nothing.
    // Why:      A person's load, play or unload is a newer word than the interrupted wish, which is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // personSpoke(): void { this.resumeHeard = this.resumeOpening = false; }
    // ```
    /** A person asked for something, so an interrupted wish to play no longer holds. */
    fun personSpoke() {
        resumeHeard = false
        resumeOpening = false
    }

    // What:     `fun pauseForGood()` takes nothing and returns nothing.
    // Why:      A person's pause, pulled headphones and a permanent focus loss all end in a pause that stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pauseForGood(): void { this.personSpoke(); this.pause(); }
    // ```
    /** Pauses, and nothing but a new play starts again. */
    fun pauseForGood() {
        personSpoke()
        pauseNow()
    }

    // What:     `resumeOnFocusGain || (opening()?.play ?: engineWishesToPlay())`. `?.` reads `play` only when a
    //           load is opening; `?:` asks the engine when there is none. `||` keeps an earlier yes.
    // Why:      A second interruption finds playing already paused and must not forget what the first one noted.
    //           The wish is asked, not whether sound is coming out: a track still opening, or one whose output
    //           is being opened again, is wanted all the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // this.resumeOnFocusGain ||= this.opening()?.play ?? this.engineWishesToPlay();
    // ```
    // What:     `fun openingTookOver()` takes nothing and returns nothing.
    // Why:      Once the opening track is handed to the engine it is the engine's track, and the earlier one is gone:
    //           its noted wish goes with it, and the newcomer's takes its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openingTookOver(): void { this.resumeHeard = this.resumeOpening; this.resumeOpening = false; }
    // ```
    /** The opening load's file has arrived and the engine holds it now. */
    fun openingTookOver() {
        resumeHeard = resumeOpening
        resumeOpening = false
    }

    // What:     `resumeHeard || engineWishesToPlay()` keeps an earlier yes (`||` is TS's `||`). `load.keepsCurrent`
    //           says a loaded track goes on behind the one opening.
    // Why:      A second interruption finds playing already paused and must not forget what the first one noted.
    //           The wish is asked, not whether sound is coming out: a track still opening, or one whose output
    //           is being opened again, is wanted all the same. With no track behind it the engine is not asked,
    //           because what it holds is not what was asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (load) this.resumeOpening ||= load.play;
    // if (!load || load.keepsCurrent) this.resumeHeard ||= this.engineWishesToPlay();
    // ```
    /** Pauses for a short interruption, noting for each track whether playing was wanted. */
    fun pauseForAWhile() {
        /** Load still opening, if any. */
        val load: PendingLoad? = opening()
        if (load != null) {
            resumeOpening = resumeOpening || load.play
        }
        if (load == null || load.keepsCurrent) {
            resumeHeard = resumeHeard || engineWishesToPlay()
        }
        pauseNow()
    }

    // What:     `load.play = true` changes the opening load in place; `enginePlay()` starts the engine's track.
    // Why:      A load still opening starts by its own flag once its file arrives, so each of the two gets back only
    //           its own wish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (load && this.resumeOpening) load.play = true;
    // if (this.resumeHeard) this.enginePlay();
    // ```
    /** Gives each track what a short interruption took from it, if nobody spoke since. */
    fun resumeAfterInterruption() {
        /** The load still opening its file, if any. */
        val load: PendingLoad? = opening()
        if (load != null && resumeOpening) {
            load.play = true
        }
        /** Whether the engine's track was wanted playing. */
        val heard: Boolean = resumeHeard
        personSpoke()
        if (heard) {
            enginePlay()
        }
    }

    // What:     `fun stopForFailedOpen()` takes nothing; it only calls the pause below.
    // Why:      A file that could not be opened stops the sound, but says nothing about what was wanted: a
    //           replacement may follow, during the same call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stopForFailedOpen(): void { this.pauseNow(); }
    // ```
    /** Stops after a failed open, keeping what an interruption noted. */
    fun stopForFailedOpen() {
        pauseNow()
    }

    // What:     `keepsCurrent: Boolean` is yes or no; `||` keeps an earlier yes.
    // Why:      A replacement with no track behind it inherits the wish of the track it replaces, so the end of a
    //           call still starts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!keepsCurrent) { this.resumeOpening ||= this.resumeHeard; this.resumeHeard = false; }
    // ```
    /** A load the player makes by itself, in place of a file that could not be played, is about to start. */
    fun carryToReplacement(keepsCurrent: Boolean) {
        if (!keepsCurrent) {
            resumeOpening = resumeOpening || resumeHeard
            resumeHeard = false
        }
    }

    // What:     `opening()?.play = false` changes the opening load only when there is one.
    // Why:      Without it the load starts playing when its file arrives, after the pause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const load = this.opening(); if (load) load.play = false; this.enginePause();
    // ```
    /** Pauses the load still opening and the engine. */
    private fun pauseNow() {
        opening()?.play = false
        enginePause()
    }
}
