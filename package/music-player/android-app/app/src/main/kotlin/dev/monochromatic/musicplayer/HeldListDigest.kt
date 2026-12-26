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

// What:     `Uri` is Android's parsed address type.
// Why:      a plain pair list gives the address only as text, and its document id is read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `DocumentsContract` takes the document id out of an address.
// Why:      the digest hashes the id the kept list stores, which packed rows already hold in parts.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract

// What:     `MessageDigest` computes a fixed-length fingerprint of bytes, here SHA-256.
// Why:      the kept list's digest is compared with a walk's without keeping the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
import java.security.MessageDigest

/**
 * What:     feeds one row's document id and path into a fresh SHA-256, with a zero byte after each.
 * Why:      the kept list file holds exactly these two texts; hashing them avoids building every full address,
 *           and a walk's packed rows give the id from its parts.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function feedDigest(digest: MessageDigest, documentId: string, path: string): void {
 *   digest.update(utf8(documentId)); digest.update(0); digest.update(utf8(path)); digest.update(0);
 * }
 * ```
 */
internal fun feedDigest(digest: MessageDigest, documentId: String, path: String) {
    // What:     `toByteArray` turns the text into its UTF-8 bytes.
    // Why:      `MessageDigest.update` takes bytes, never text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // digest.update(new TextEncoder().encode(documentId));
    // ```
    digest.update(documentId.toByteArray(Charsets.UTF_8))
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

/**
 * What:     a SHA-256 over every row's document id and path of [pairs] in their order, read one row at a time.
 * Why:      a packed list gives its id in parts without making the whole address; other lists take it from the
 *           address they hold.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function digestOf(pairs: List<Pair<string, string>>): string {
 *   const d = sha256();
 *   for (const [uri, path] of pairs) feedDigest(d, documentIdOf(uri), path);
 *   return hex(d);
 * }
 * ```
 */
internal fun digestOf(pairs: List<Pair<String, String>>): String {
    /** Running hash the rows are fed into. */
    val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
    // What:     `as?` is TS's `instanceof` test that answers null when the type differs.
    // Why:      packed rows hold the id in pieces, so no whole address string is made for a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packed = pairs instanceof PackedFileList ? pairs.tracks : undefined;
    // ```
    /** The packed rows behind [pairs], when it has them. */
    val packed: PackedTracks? = (pairs as? PackedFileList)?.tracks
    if (packed != null) {
        for (place in 0 until packed.size) {
            feedDigest(digest, packed.documentIdAt(place), packed.pathAt(place))
        }
    } else {
        for ((uri, path) in pairs) {
            feedDigest(digest, DocumentsContract.getDocumentId(Uri.parse(uri)), path)
        }
    }
    return digestText(digest)
}
