// How many newly found songs a library scan gathers before it hands another batch to the screen.

// What:     `package dev.monochromatic.musicplayer.core` places this constant beside the other pure library rules.
// Why:      The listing hand-over and the tests that size their inputs read it by this package's name.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val LIBRARY_BATCH_SIZE: Int = 128` declares a TOP-LEVEL compile-time constant: how many newly
//           found tracks must accumulate before a scan hands over another batch.
// Why:      Around 128 keeps the repaint count low (a few thousand tracks hand over a couple dozen times) while still
//           showing the first rows quickly, and one named place holds the threshold both listings share.
// Gotcha:   `const` here is a Kotlin compile-time constant (only primitives and `String` qualify), not TS's
//           block-scoped `const`.
//
// In TS you'd write (pseudocode):
// ```ts
// export const LIBRARY_BATCH_SIZE = 128;
// ```
/** Number of newly found tracks one library batch holds. */
const val LIBRARY_BATCH_SIZE: Int = 128
