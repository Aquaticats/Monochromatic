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

// What:     `MessageDigest` computes a fixed-length fingerprint of bytes, here SHA-256.
// Why:      the kept list's digest is compared with a walk's without keeping the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
import java.security.MessageDigest

/**
 * What:     feeds one row's address and path into a fresh SHA-256, with a zero byte after each.
 * Why:      a walk's rows and a kept list file's rows must hash the same way to compare digests.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function feedDigest(digest: MessageDigest, uri: string, path: string): void {
 *   digest.update(utf8(uri)); digest.update(0); digest.update(utf8(path)); digest.update(0);
 * }
 * ```
 */
internal fun feedDigest(digest: MessageDigest, uri: String, path: String) {
    // What:     `toByteArray` turns the text into its UTF-8 bytes.
    // Why:      `MessageDigest.update` takes bytes, never text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // digest.update(new TextEncoder().encode(uri));
    // ```
    digest.update(uri.toByteArray(Charsets.UTF_8))
    digest.update(0.toByte())
    digest.update(path.toByteArray(Charsets.UTF_8))
    digest.update(0.toByte())
}

/**
 * What:     the finished digest as lowercase hexadecimal text.
 * Why:      two digests are compared as text, so the comparison names no byte layout.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function digestText(digest: MessageDigest): string { return digest.digest('hex'); }
 * ```
 */
internal fun digestText(digest: MessageDigest): String =
    digest.digest().joinToString("") { byte -> "%02x".format(byte) }

/** A SHA-256 over every address and path of [pairs] in their order, read one pair at a time. */
internal fun digestOf(pairs: List<Pair<String, String>>): String {
    /** Running hash the pairs are fed into. */
    val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
    for ((uri, path) in pairs) {
        feedDigest(digest, uri, path)
    }
    return digestText(digest)
}
