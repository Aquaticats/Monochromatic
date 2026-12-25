// The gain rule for a short interruption that allows ducking, such as a notification sound (D134).

// What:     `package ...core` places this pure rule beside the other platform-independent rules.
// Why:      The rule takes a boolean, so host JVM tests exercise it without Android framework classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val DUCKED_GAIN_FACTOR: Float = 0.2f` is the share of full gain that stays while ducked.
// Why:      It is the level Android's own ducking ramps to (-14 dB), so a notification sound sounds the same here as
//           it does over other apps. The framework cannot duck this app's AAudio output itself, so the engine does it.
//
// In TS you'd write (pseudocode):
// ```ts
// const DUCKED_GAIN_FACTOR = 0.2;
// ```
/** Share of full gain that remains while another sound ducks the player. */
const val DUCKED_GAIN_FACTOR: Float = 0.2f

// What:     `fun gainWhileDucked(ducked: Boolean): Float` gives the engine gain to play at.
// Why:      A can-duck focus loss lowers the playing gain instead of pausing, and the regained focus puts full gain
//           back, so the engine asks this rule for the gain of the current duck state.
//
// In TS you'd write (pseudocode):
// ```ts
// const gainWhileDucked = (ducked: boolean): number =>
//   ducked ? DUCKED_GAIN_FACTOR : 1.0;
// ```
/** Returns the engine gain to play at: full gain, lowered by [DUCKED_GAIN_FACTOR] while [ducked]. */
fun gainWhileDucked(ducked: Boolean): Float =
    if (ducked) DUCKED_GAIN_FACTOR else 1.0f
