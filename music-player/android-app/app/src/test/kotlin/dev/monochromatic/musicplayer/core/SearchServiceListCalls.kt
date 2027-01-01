// The list-shaped calls the Search cases use: they hand the service plain lists, as a person writing a case thinks
// of them. A null list of addresses stands for tracks whose address the case never reads.

package dev.monochromatic.musicplayer.core

/** Appends `paths` with their addresses to library `generation`. */
internal fun SearchService.append(generation: Long, paths: List<String>, uris: List<String>?): Boolean =
    append(generation, SideBySidePathsAndAddresses(paths, uris ?: List(paths.size) { "" }))

/** Indexes `paths` with their addresses as a new library and returns its number. */
internal fun SearchService.replaceLibrary(paths: List<String>, uris: List<String>?): Long =
    replaceLibrary(SideBySidePathsAndAddresses(paths, uris ?: List(paths.size) { "" }))
