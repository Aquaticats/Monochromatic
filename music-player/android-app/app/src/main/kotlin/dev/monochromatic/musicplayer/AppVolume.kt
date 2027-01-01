// The Android bridge to the shared Rust app-volume factor.

// What:     `package dev.monochromatic.musicplayer` places this helper beside the engine and the Settings host.
// Why:      both call the shared Rust function through `NativeBridge`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `fun gainOfAppVolume(percent: Int): Float` returns the linear factor for a slider percentage.
// Why:      D194 and the shared `truepeak-core` rule make the third power the one formula for both apps;
//           Kotlin only asks the native function and keeps no second copy of it.
//
// In TS you'd write (pseudocode):
// ```ts
// const gainOfAppVolume = (percent: number): number => NativeBridge.nativeGainOfAppVolume(percent);
// ```
/** Returns the shared linear gain factor for a whole app-volume [percent]. */
internal fun gainOfAppVolume(percent: Int): Float = NativeBridge.nativeGainOfAppVolume(percent)
