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
    // What:     `private var resumeOnFocusGain: Boolean = false` is a reassignable flag.
    // Why:      A call or another short interruption paused playing that was wanted; its end resumes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private resumeOnFocusGain = false;
    // ```
    /** Whether the end of a short interruption starts playing again. */
    private var resumeOnFocusGain: Boolean = false

    // What:     `fun personSpoke()` takes nothing and returns nothing.
    // Why:      A person's load, play or unload is a newer word than the interrupted wish, which is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // personSpoke(): void { this.resumeOnFocusGain = false; }
    // ```
    /** A person asked for something, so an interrupted wish to play no longer holds. */
    fun personSpoke() {
        resumeOnFocusGain = false
    }

    // What:     `fun pauseForGood()` takes nothing and returns nothing.
    // Why:      A person's pause, pulled headphones and a permanent focus loss all end in a pause that stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pauseForGood(): void { this.resumeOnFocusGain = false; this.pause(); }
    // ```
    /** Pauses, and nothing but a new play starts again. */
    fun pauseForGood() {
        resumeOnFocusGain = false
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
    /** Pauses for a short interruption, noting whether playing was wanted. */
    fun pauseForAWhile() {
        /** Load still opening, if any. */
        val load: PendingLoad? = opening()
        /** Whether sound is wanted, by the load or by the track that goes on behind it. */
        val wished: Boolean = when {
            load == null -> engineWishesToPlay()
            load.keepsCurrent -> load.play || engineWishesToPlay()
            else -> load.play
        }
        resumeOnFocusGain = resumeOnFocusGain || wished
        pauseNow()
    }

    // What:     `if (!resumeOnFocusGain) { return }` leaves early. `val load: PendingLoad? = opening()` keeps the
    //           opening load, or `null`; `load.play = true` changes it in place.
    // Why:      A load still opening starts by its own flag once its file arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resume(): void { if (!this.resumeOnFocusGain) return; this.resumeOnFocusGain = false; ... }
    // ```
    /** Starts again after a short interruption, if it paused wanted playing and nobody spoke since. */
    fun resumeAfterInterruption() {
        if (!resumeOnFocusGain) {
            return
        }
        resumeOnFocusGain = false
        /** The load still opening its file, if any. */
        val load: PendingLoad? = opening()
        if (load != null) {
            load.play = true
            // A load that waits behind the loaded track leaves that track to go on now.
            if (!load.keepsCurrent) {
                return
            }
        }
        enginePlay()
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
