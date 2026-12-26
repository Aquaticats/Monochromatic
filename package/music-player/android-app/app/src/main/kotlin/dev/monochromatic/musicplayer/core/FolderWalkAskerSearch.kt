// How many folders the walk asks for at once, found by trying.
// It is the rule of the desktop player's ReaderCount::for_rates_that_jump
// (package/music-player/desktop-app/src/measure/how_many_readers.rs):
// start with one, double while the rate rises by a quarter of what the added askers would bring,
// try four once when two bring nothing, take askers away when the rate falls by half,
// and follow the newest window only in part because folder answers arrive in few numbers.

// What:     `package ...core` places the pure search beside the other app models without Android types.
// Why:      a JVM test drives the search directly, and the walk imports it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     share of the extra rate that added askers must bring to keep them.
// Why:      one small lucky window should not keep askers that brought nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// const WORTH = 0.25;
// ```
private const val WORTH: Double = 0.25

// What:     a rate below this share of the newest rate is a fall by half when rates jump.
// Why:      readings differ much from window to window; only a large fall removes askers.
//
// In TS you'd write (pseudocode):
// ```ts
// const FELL_WHEN_RATES_JUMP = 0.5;
// ```
private const val FELL_WHEN_RATES_JUMP: Double = 0.5

// What:     share of the newest window in the rate that the next trial must beat.
// Why:      where rates jump, one lucky window must not set the bar for the next trial.
//
// In TS you'd write (pseudocode):
// ```ts
// const NEWEST_SHARE = 0.3;
// ```
private const val NEWEST_SHARE_WHEN_RATES_JUMP: Double = 0.3

// What:     windows to stay put between two trials.
// Why:      a trial needs a rested window to say what the current number brings.
//
// In TS you'd write (pseudocode):
// ```ts
// const REST = 10;
// ```
private const val REST: Int = 10

// What:     what a window is trying.
// Why:      a trial overrides the kept number while it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// type Trial = { kind: 'kept' } | { kind: 'more'; readers: number } | { kind: 'fewer'; readers: number };
// ```
internal sealed interface FolderWalkAskerTrial {
    /** The kept number is at work. */
    data object Kept : FolderWalkAskerTrial

    /** A trial with more askers than kept. */
    data class More(
        /** Askers this trial asks at once. */
        val readers: Int,
    ) : FolderWalkAskerTrial

    /** A walk back down from a doubling that overshot. */
    data class Fewer(
        /** Askers kept on this step down. */
        val readers: Int,
    ) : FolderWalkAskerTrial
}

/** True when going from [fewer] askers to [more] raised the rate enough to keep the extra ones. */
private fun worthIt(fewer: Int, more: Int, fewerRate: Double, moreRate: Double): Boolean =
    moreRate > fewerRate * (1.0 + WORTH * (more - fewer).toDouble() / fewer.toDouble())

/** The search for the number of folder askers in a walk. */
internal class FolderWalkAskerSearch(
    /** Never more askers than this. */
    private val most: Int,
) {
    /** The number that paid off so far. */
    private var kept: Int = 1

    /** Answers per second measured with the kept number; zero before the first window. */
    private var rate: Double = 0.0

    /** What the running window tries. */
    private var trial: FolderWalkAskerTrial = FolderWalkAskerTrial.Kept

    /** True until the first trial that did not pay off. */
    private var doubling: Boolean = true

    /** Windows left before the next trial. */
    private var rest: Int = 0

    /** Whether the next rested trial goes up when true, down when false. */
    private var upNext: Boolean = true

    /** Askers allowed in the window that runs now. */
    fun allowed(): Int {
        /** Trial running now. */
        val now: FolderWalkAskerTrial = trial
        return when (now) {
            FolderWalkAskerTrial.Kept -> kept
            is FolderWalkAskerTrial.More -> now.readers
            is FolderWalkAskerTrial.Fewer -> now.readers
        }
    }

    /** Takes the answers per second of the window that just ended and returns the askers for the next. */
    fun next(rate: Double): Int {
        /** Trial that ran in the window just ended. */
        val now: FolderWalkAskerTrial = trial
        when (now) {
            is FolderWalkAskerTrial.More -> nextAfterMore(now = now, rate = rate)
            is FolderWalkAskerTrial.Fewer -> nextAfterFewer(now = now, rate = rate)
            FolderWalkAskerTrial.Kept -> nextAfterKept(rate = rate)
        }
        return allowed()
    }

    /** Judges a window that tried more askers than kept. */
    private fun nextAfterMore(now: FolderWalkAskerTrial.More, rate: Double) {
        if (worthIt(fewer = kept, more = now.readers, fewerRate = this.rate, moreRate = rate)) {
            kept = now.readers
            this.rate = rate
            tryMore()
            return
        }
        if (kept == 1 && doubling && now.readers == 2 && now.readers < most &&
            rate >= this.rate * FELL_WHEN_RATES_JUMP
        ) {
            // Two askers brought nothing on a slow drive, so four are tried once.
            kept = now.readers
            this.rate = rate
            trial = FolderWalkAskerTrial.More(readers = minOf(now.readers * 2, most))
            return
        }
        /** Whether the failed trial followed a doubling that may have overshot. */
        val overshot: Boolean = doubling
        doubling = false
        if (overshot && kept > 1) {
            trial = FolderWalkAskerTrial.Fewer(readers = kept - 1)
        } else {
            stay()
        }
    }

    /** Judges a window walking down from an overshot doubling. */
    private fun nextAfterFewer(now: FolderWalkAskerTrial.Fewer, rate: Double) {
        if (!worthIt(fewer = now.readers, more = kept, fewerRate = rate, moreRate = this.rate)) {
            kept = now.readers
            if (now.readers > 1) {
                trial = FolderWalkAskerTrial.Fewer(readers = now.readers - 1)
            } else {
                stay()
            }
        } else {
            stay()
        }
    }

    /** Judges a window that tried the kept number. */
    private fun nextAfterKept(rate: Double) {
        if (this.rate == 0.0) {
            this.rate = rate
            tryMore()
            return
        }
        if (rate < this.rate * FELL_WHEN_RATES_JUMP && kept > 1) {
            kept -= 1
            this.rate = rate
            rest = REST
            return
        }
        this.rate = this.rate * (1.0 - NEWEST_SHARE_WHEN_RATES_JUMP) + rate * NEWEST_SHARE_WHEN_RATES_JUMP
        if (rest > 0) {
            rest -= 1
        } else if (upNext || kept == 1) {
            upNext = false
            tryMore()
        } else {
            upNext = true
            trial = FolderWalkAskerTrial.Fewer(readers = kept - 1)
        }
    }

    /** Starts a trial with more askers when there is room for more. */
    private fun tryMore() {
        if (kept >= most) {
            stay()
            return
        }
        trial = FolderWalkAskerTrial.More(readers = minOf(kept * 2, most))
    }

    /** Ends the trials for a while. */
    private fun stay() {
        trial = FolderWalkAskerTrial.Kept
        rest = REST
    }

    companion object {
        /** A search for the folder walk: starts at one, never above [most], with the jumping-rate rules. */
        fun forRatesThatJump(most: Int): FolderWalkAskerSearch =
            FolderWalkAskerSearch(most = maxOf(1, most))
    }
}
