// Pure path and time rules for listing a chosen folder from Android's media index. A tree document id names a volume
// and a folder path; a media index row names a volume, a folder path and a file name. These rules turn both into the
// same address, tree-relative display path, parent folder name and whole-second time key, so the session, the gain
// table and the encrypted cache fit whichever source listed a track.

// What:     `package ...core` places the rules beside the other platform-independent file logic.
// Why:      The rules have no Android types, so JVM tests reach them directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` is the authority of Android's external storage document
//           provider, the one provider whose document ids name a path on a volume the media index covers.
// Why:      A grant from any other provider keeps the folder walk, because the index holds no rows for it.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY = "com.android.externalstorage.documents";
// ```
/** Authority of the storage provider whose document ids name paths on volumes the media index covers. */
const val EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY: String = "com.android.externalstorage.documents"

// What:     `const val PRIMARY_DOCUMENT_VOLUME` is the volume word the storage provider uses for the device's primary
//           shared storage, and `const val PRIMARY_MEDIA_VOLUME` is the media index's name for the same volume.
// Why:      The two providers spell the primary volume differently, so the mapping lives once.
//
// In TS you'd write (pseudocode):
// ```ts
// const PRIMARY_DOCUMENT_VOLUME = "primary";
// const PRIMARY_MEDIA_VOLUME = "external_primary";
// ```
/** Volume word the storage provider uses for the primary shared storage. */
private const val PRIMARY_DOCUMENT_VOLUME: String = "primary"

/** Media index volume name of the primary shared storage. */
internal const val PRIMARY_MEDIA_VOLUME: String = "external_primary"

// What:     `const val MILLIS_PER_SECOND` and `const val NANOS_PER_SECOND` are the unit conversions between the media
//           index's whole seconds and the milliseconds and nanoseconds the rest of the app keys tracks by.
// Why:      The index reports whole seconds and the document provider may report milliseconds; cutting both to whole
//           seconds keeps one key for an unchanged file.
//
// In TS you'd write (pseudocode):
// ```ts
// const MILLIS_PER_SECOND = 1000;
// const NANOS_PER_SECOND = 1_000_000_000;
// ```
/** Milliseconds in one second, the size of the step a media index time carries. */
private const val MILLIS_PER_SECOND: Long = 1000L

/** Nanoseconds in one second, the unit of the cache's whole-second time key. */
private const val NANOS_PER_SECOND: Long = 1_000_000_000L

// What:     `data class TreeDocumentPath(val documentVolume: String, val folderParts: List<String>)` is a tree
//           document id split at its colon into the volume and the named folder segments below the volume root.
// Why:      Containment, the document id of a row and the parent folder name all compare these parts, never a text
//           prefix, so `Music2` is not inside `Music`.
//
// In TS you'd write (pseudocode):
// ```ts
// type TreeDocumentPath = { readonly documentVolume: string; readonly folderParts: readonly string[] };
// ```
/** Volume and folder segments a tree document id names. */
data class TreeDocumentPath(
    /** Volume word before the colon, such as `primary` or a card's volume id. */
    val documentVolume: String,
    /** Named folder segments below the volume root, without empty segments. */
    val folderParts: List<String>,
)

// What:     `fun treeDocumentPathOf(documentId: String): TreeDocumentPath` splits a document id at its first colon.
// Why:      Both the chosen folder's tree id and a media index row's path are compared on these parts.
//
// In TS you'd write (pseudocode):
// ```ts
// function treeDocumentPathOf(documentId: string): TreeDocumentPath {
//   const colon = documentId.indexOf(":");
//   const volume = colon < 0 ? "" : documentId.slice(0, colon);
//   const path = colon < 0 ? documentId : documentId.slice(colon + 1);
//   return { documentVolume: volume, folderParts: folderPartsOf(path) };
// }
// ```
/**
 * Splits [documentId] at its first colon into the volume and its folder segments.
 *
 * @param documentId document id of a folder or file of the storage provider, such as `primary:Music/Albums`
 */
fun treeDocumentPathOf(documentId: String): TreeDocumentPath {
    /** Offset of the colon that separates the volume from the folder path, or -1 when there is none. */
    val colon: Int = documentId.indexOf(':')
    if (colon < 0) {
        return TreeDocumentPath(documentVolume = "", folderParts = folderPartsOf(documentId))
    }
    return TreeDocumentPath(
        documentVolume = documentId.substring(0, colon),
        folderParts = folderPartsOf(documentId.substring(colon + 1)),
    )
}

// What:     `fun folderPartsOf(path: String?): List<String>` splits a slash path into its named segments.
// Why:      Empty segments are dropped, and names with percent signs, quotes, line breaks or other scripts stay
//           whole, because only the slash separates folders.
//
// In TS you'd write (pseudocode):
// ```ts
// const folderPartsOf = (path: string | null): string[] =>
//   path === null ? [] : path.split("/").filter((part) => part.length > 0);
// ```
/**
 * Splits [path] at `/` and drops the empty segments.
 *
 * @param path relative folder path such as a media row's `RELATIVE_PATH`, or null when it has none
 */
fun folderPartsOf(path: String?): List<String> {
    if (path == null) {
        return emptyList()
    }
    return path.split('/').filter { part -> part.isNotEmpty() }
}

// What:     `fun mediaStoreVolumeOf(documentVolume: String): String` names the media index volume of a storage
//           provider volume.
// Why:      `primary` is `external_primary` in the media index, while a card's volume id is its own name in both.
//
// In TS you'd write (pseudocode):
// ```ts
// const mediaStoreVolumeOf = (documentVolume: string): string =>
//   documentVolume === "primary" ? "external_primary" : documentVolume;
// ```
/**
 * Returns the media index volume name for [documentVolume].
 *
 * @param documentVolume volume word of a storage provider document id
 */
fun mediaStoreVolumeOf(documentVolume: String): String =
    if (documentVolume == PRIMARY_DOCUMENT_VOLUME) PRIMARY_MEDIA_VOLUME else documentVolume

// What:     `fun isUnderFolder(rowFolderParts, treeFolderParts): Boolean` tells whether a row's folder is the chosen
//           folder or lies below it.
// Why:      Comparing path parts rather than a text prefix keeps `Music/Albums2` out of `Music/Albums`.
//
// In TS you'd write (pseudocode):
// ```ts
// const isUnderFolder = (rowFolderParts: string[], treeFolderParts: string[]): boolean =>
//   rowFolderParts.length >= treeFolderParts.length &&
//   treeFolderParts.every((part, index) => rowFolderParts[index] === part);
// ```
/**
 * Reports whether [rowFolderParts] equals [treeFolderParts] or lies below it, segment by segment.
 *
 * @param rowFolderParts folder segments of a media index row, from the volume root
 * @param treeFolderParts folder segments of the chosen folder, from the volume root
 */
fun isUnderFolder(rowFolderParts: List<String>, treeFolderParts: List<String>): Boolean {
    if (rowFolderParts.size < treeFolderParts.size) {
        return false
    }
    return treeFolderParts.indices.all { index -> rowFolderParts[index] == treeFolderParts[index] }
}

// What:     `fun documentIdOf(documentVolume, rowFolderParts, name): String` builds the storage provider document id
//           of a row, which is the volume, a colon, the folder segments and the file name joined with slashes.
// Why:      The folder walk derives its address from the provider's document id, so building the same text gives the
//           media index listing the same address for the same file.
//
// In TS you'd write (pseudocode):
// ```ts
// const documentIdOf = (documentVolume: string, rowFolderParts: string[], name: string): string =>
//   `${documentVolume}:${[...rowFolderParts, name].join("/")}`;
// ```
/**
 * Builds the document id of the file [name] in the folder [rowFolderParts] of [documentVolume].
 *
 * @param documentVolume volume word of the storage provider
 * @param rowFolderParts folder segments of the row, from the volume root
 * @param name file name of the row
 */
fun documentIdOf(documentVolume: String, rowFolderParts: List<String>, name: String): String {
    /** Segments of the file's path below the volume root, folders then file name. */
    val segments: List<String> = rowFolderParts + name
    return documentVolume + ":" + segments.joinToString("/")
}

// What:     `fun relativeDisplayPathOf(treeFolderParts, rowFolderParts, name): String` gives the tree-relative display
//           path the folder walk shows for the same file.
// Why:      The walk's display paths are relative to the chosen folder, so the index listing must cut the tree
//           folder's segments from the row's folder.
//
// In TS you'd write (pseudocode):
// ```ts
// const relativeDisplayPathOf = (treeFolderParts: string[], rowFolderParts: string[], name: string): string =>
//   [...rowFolderParts.slice(treeFolderParts.length), name].join("/");
// ```
/**
 * Returns the display path of [name] below [treeFolderParts], from [rowFolderParts] and the file name.
 *
 * @param treeFolderParts folder segments of the chosen folder, from the volume root
 * @param rowFolderParts folder segments of the row, from the volume root; must lie under [treeFolderParts]
 * @param name file name of the row
 */
fun relativeDisplayPathOf(treeFolderParts: List<String>, rowFolderParts: List<String>, name: String): String {
    /** Folder segments below the chosen folder. */
    val below: List<String> = rowFolderParts.drop(treeFolderParts.size)
    return (below + name).joinToString("/")
}

// What:     `fun parentFolderNameOf(treeFolderParts, rowFolderParts, rootFolderName): String` names the folder holding
//           the file, as the folder walk records it in the cache metadata.
// Why:      A file directly in the chosen folder takes the chosen folder's own name, which its document id alone
//           cannot give at a volume root.
//
// In TS you'd write (pseudocode):
// ```ts
// const parentFolderNameOf = (treeFolderParts: string[], rowFolderParts: string[], rootFolderName: string): string => {
//   const below = rowFolderParts.slice(treeFolderParts.length);
//   return below.length === 0 ? rootFolderName : below[below.length - 1];
// };
// ```
/**
 * Returns the parent folder name of a row of the chosen folder: the last segment below the tree folder, or
 * [rootFolderName] for a file directly in it.
 *
 * @param treeFolderParts folder segments of the chosen folder, from the volume root
 * @param rowFolderParts folder segments of the row, from the volume root
 * @param rootFolderName display name of the chosen folder itself
 */
fun parentFolderNameOf(treeFolderParts: List<String>, rowFolderParts: List<String>, rootFolderName: String): String {
    /** Folder segments below the chosen folder. */
    val below: List<String> = rowFolderParts.drop(treeFolderParts.size)
    if (below.isEmpty()) {
        return rootFolderName
    }
    return below.last()
}

// What:     `fun wholeSecondMillis(ms: Long): Long` cuts a millisecond time down to its whole second.
// Why:      The media index reports whole seconds and the document provider may report milliseconds, so both are cut
//           to the same whole second for the shared key.
//
// In TS you'd write (pseudocode):
// ```ts
// const wholeSecondMillis = (ms: number): number => Math.floor(ms / 1000) * 1000;
// ```
/**
 * Returns [ms] cut down to its whole second in milliseconds.
 *
 * @param ms modification time in milliseconds
 */
fun wholeSecondMillis(ms: Long): Long = Math.floorDiv(ms, MILLIS_PER_SECOND) * MILLIS_PER_SECOND

// What:     `fun wholeSecondNanos(ms: Long): Long` cuts a millisecond time down to its whole second in nanoseconds.
// Why:      The cache's stat key takes nanoseconds, and an unchanged file must key the same from both sources.
//
// In TS you'd write (pseudocode):
// ```ts
// const wholeSecondNanos = (ms: number): number => Math.floor(ms / 1000) * 1_000_000_000;
// ```
/**
 * Returns [ms] cut down to its whole second, in nanoseconds.
 *
 * @param ms modification time in milliseconds
 */
fun wholeSecondNanos(ms: Long): Long =
    Math.floorDiv(ms, MILLIS_PER_SECOND) * NANOS_PER_SECOND

// What:     `fun wholeSecondNanosOfSeconds(seconds: Long): Long` turns the media index's whole seconds into the same
//           nanoseconds.
// Why:      A media index row carries seconds, and the cache key wants nanoseconds.
//
// In TS you'd write (pseudocode):
// ```ts
// const wholeSecondNanosOfSeconds = (seconds: number): number => seconds * 1_000_000_000;
// ```
/**
 * Returns the media index's whole seconds as nanoseconds.
 *
 * @param seconds modification time in whole seconds
 */
fun wholeSecondNanosOfSeconds(seconds: Long): Long = seconds * NANOS_PER_SECOND
