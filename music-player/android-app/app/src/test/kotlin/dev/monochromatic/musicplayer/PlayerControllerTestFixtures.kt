// Shared invented-controller fixtures for the PlayerController test classes.

// What:     `package dev.monochromatic.musicplayer` places this fixture beside the controller tests that use it.
// Why:      The tests call the internal track lookup of PlayerController through one helper.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `internal fun PlayerController.trackUriAt(index: Int)` returns the URI of the track at a load index.
// Why:      Each controller test needs the invented URI for an index, and one owner keeps the failure message too.
//
// In TS you'd write (pseudocode):
// ```ts
// function uriAt(controller: PlayerController, index: number): string {
//   const uri = controller.trackAt(index)?.uri;
//   if (uri == null) throw new Error(`No track at ${index}`);
//   return uri;
// }
// ```
/**
 * Returns the URI of the track at [index] in this controller's library.
 *
 * @param index load-order index of the track
 * @return URI of the track at that index
 * @throws IllegalStateException when the library holds no track at [index]
 */
internal fun PlayerController.trackUriAt(index: Int): String = trackAt(index)?.uri ?: error("No track at $index")
