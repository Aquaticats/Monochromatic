// The rules for songs that a file manager hands to the app (decision D171), with no Android class in them,
// so plain tests run them.
//
// What:     `package ...core` puts this file with the app's other rules that need no Android.
// Why:      What counts as a song, which addresses are trusted and which folder holds all songs are decisions
//           worth testing alone.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer.core

/**
 * What:     The one address scheme a handed-over song may have. `const val` is a compile-time constant.
 * Why:      A `file:` address could name the app's own private files.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const CONTENT_SCHEME = "content";
 * ```
 */
private const val CONTENT_SCHEME: String = "content"

/**
 * What:     Types outside `audio/` that providers give to audio files.
 * Why:      Ogg and FLAC carry `application/` types on some providers.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const APPLICATION_AUDIO_TYPES = new Set(["application/ogg", "application/x-ogg", "application/x-flac"]);
 * ```
 */
private val APPLICATION_AUDIO_TYPES: Set<String> = setOf("application/ogg", "application/x-ogg", "application/x-flac")

/**
 * What:     Types Android gives films whose sound the player plays, whatever else the film holds.
 * Why:      Android gives a WebM or Matroska film `video/` types, so a file manager would not offer the player.
 *           `video/mp4` stays out: cameras write it, so every camera video would ask which app.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const FILM_TYPES = new Set(["video/webm", "video/x-matroska"]);
 * ```
 */
private val FILM_TYPES: Set<String> = setOf("video/webm", "video/x-matroska")

/**
 * What:     The type a provider gives a file it does not know.
 * Why:      A song so typed is accepted only when its name ends like a song's.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const UNKNOWN_TYPE = "application/octet-stream";
 * ```
 */
private const val UNKNOWN_TYPE: String = "application/octet-stream"

/**
 * What:     Whether an address may be asked about at all: a `content:` address of a provider that is not this
 *           app's. `String?` is "a string or null", and `Set<String>` is TS's `Set<string>`.
 * Why:      The app can open its own providers and private files without a grant, so another app must not be able
 *           to name one. An authority with `@` names a provider of another user of the device, and is refused.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function mayBeAskedAbout(scheme: string | null, authority: string | null, own: Set<string>): boolean
 * ```
 */
fun mayBeAskedAbout(scheme: String?, authority: String?, ownAuthorities: Set<String>): Boolean =
    scheme == CONTENT_SCHEME && !authority.isNullOrEmpty() && '@' !in authority && authority !in ownAuthorities

/**
 * What:     Whether the type and name a provider told make an address a song.
 * Why:      Only audio is played. A provider that does not know the type is believed by the file name.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function isHandedSong(type: string | null, name: string | null): boolean
 * ```
 */
fun isHandedSong(type: String?, name: String?): Boolean {
    if (type != null && (type.startsWith("audio/") || type in APPLICATION_AUDIO_TYPES || type in FILM_TYPES)) {
        return true
    }
    // What:     `name != null && ...` checks for null before the name is read.
    // Why:      A provider may tell neither a type nor a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (type === null || type === UNKNOWN_TYPE) && name !== null && isAudioFile(name);
    // ```
    return (type == null || type == UNKNOWN_TYPE) && name != null && isAudioFile(name)
}

/**
 * What:     The deepest folder that holds every song. Each inner list is one song's chain of document ids, from
 *           the granted folder down to the song itself. `List<List<String>>` is TS's `string[][]`; the result
 *           `String?` is null when there is no song or the chains share no folder.
 * Why:      D171 opens the most common parent folder of the opened songs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deepestCommonFolder(chains: string[][]): string | null
 * ```
 */
fun deepestCommonFolder(chains: List<List<String>>): String? {
    // What:     `firstOrNull() ?: return null` takes the first list, or ends the function when there is none.
    //           `?:` is TS's `??`. `dropLast(1)` is `slice(0, -1)`: the song itself is no folder.
    // Why:      The folders of the first song are the longest the answer can be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chains.length === 0) return null; let shared = chains[0].slice(0, -1);
    // ```
    /** What every chain seen so far has in common. */
    var shared: List<String> = (chains.firstOrNull() ?: return null).dropLast(1)
    for (chain in chains) {
        // What:     `zip` pairs the two lists up to the shorter one; `takeWhile` keeps pairs while they agree.
        // Why:      Cut what is shared down to what this song is in too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shared = commonPrefix(shared, chain.slice(0, -1));
        // ```
        shared = shared.zip(chain.dropLast(1)).takeWhile { (one, other) -> one == other }.map { (one, _) -> one }
    }
    return shared.lastOrNull()
}
