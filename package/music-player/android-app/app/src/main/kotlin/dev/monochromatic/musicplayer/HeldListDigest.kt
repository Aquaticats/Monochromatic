// What stands for a held list once it is written, so that the list itself is not kept.
//
// What:     `package ...` is this folder's namespace.
// Why:      The folder's owner compares a walk's list with the one in the file.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import java.security.MessageDigest

/** A SHA-256 over every address and path of [pairs] in their order, read one pair at a time. */
internal fun digestOf(pairs: List<Pair<String, String>>): String {
    /** Running hash the pairs are fed into. */
    val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
    for ((uri, path) in pairs) {
        digest.update(uri.toByteArray(Charsets.UTF_8))
        digest.update(0.toByte())
        digest.update(path.toByteArray(Charsets.UTF_8))
        digest.update(0.toByte())
    }
    return digest.digest().joinToString("") { byte -> "%02x".format(byte) }
}
