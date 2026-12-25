// Path translation between the cache folder's paths and the opened folder's track URIs.

// What:     `package dev.monochromatic.musicplayer` places this translation beside the cache facade that owns it.
// Why:      every caller reaches track URIs and cache paths through one place for both document provider kinds.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.net.Uri` is the parsed document URI type of every track address.
// Why:      building a track URI and reading its document id both need Android's URI parser.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` builds and reads tree document ids and URIs.
// Why:      the framework's own helpers encode percent signs, colons and non-ASCII names exactly once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import ...EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the provider whose ids are paths.
// Why:      only that provider lets a folder path become a document id by appending segments.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import ...isUnderFolder` compares folder segments instead of text prefixes.
// Why:      `Music2` must not count as lying below `Music` when the prefix is chosen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isUnderFolder } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.isUnderFolder

// What:     `import ...treeDocumentPathOf` splits a provider document id into volume and folder segments.
// Why:      the opened folder's path below the cache folder is the difference of those segment lists.
//
// In TS you'd write (pseudocode):
// ```ts
// import { treeDocumentPathOf } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.treeDocumentPathOf

// What:     `import java.util.concurrent.ConcurrentHashMap` is a map several threads may read and write at once. Its
//           siblings are `HashMap` and `LinkedHashMap` (what `mutableMapOf()` makes), which lose entries or loop for
//           ever when two threads touch them at once.
// Why:      the walk's thread fills the maps while the player's and the owner's threads read them.
// Gotcha:   TS has no such type: its code runs on one thread, so a `Map` never needs it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: every Map is safe on a single thread.
// ```
import java.util.concurrent.ConcurrentHashMap

/**
 * Computes the opened folder's path below the cache folder.
 *
 * What:
 * `openedPrefixOf` returns the extra folder segments of `openedId` below `baseId`.
 * Why:
 * the shared cache file stores paths below the cache root while the app walks the opened folder.
 *
 * @param openedId document id of the opened folder
 * @param baseId document id of the folder holding the hidden cache
 * @param externalAuthority whether both ids belong to the external storage provider
 */
internal fun openedPrefixOf(openedId: String, baseId: String, externalAuthority: Boolean): String {
    if (openedId == baseId) {
        return ""
    }
    if (!externalAuthority) {
        return ""
    }
    /** Volume and folder segments of the opened folder. */
    val openedPath = treeDocumentPathOf(openedId)
    /** Volume and folder segments of the cache folder. */
    val basePath = treeDocumentPathOf(baseId)
    if (openedPath.documentVolume != basePath.documentVolume) {
        return ""
    }
    if (!isUnderFolder(openedPath.folderParts, basePath.folderParts)) {
        return ""
    }
    return openedPath.folderParts.drop(basePath.folderParts.size).joinToString("/")
}

/**
 * Translates paths both ways for one opened folder and its cache folder.
 *
 * What:
 * `class MusicFolderPaths` maps cache-root paths, opened-folder paths and track URIs in one place.
 * Why:
 * the external storage provider derives ids from paths, while other providers hand opaque ids that only
 * the walk reveals, and both must survive percent signs, colons, slashes and non-ASCII names.
 *
 * @param openedTreeUri tree URI of the opened folder
 * @param baseDocumentId document id of the folder holding the hidden cache
 */
internal class MusicFolderPaths(
    /** Tree URI of the opened folder. */
    private val openedTreeUri: Uri,
    /** Document id of the folder holding the hidden cache. */
    baseDocumentId: String,
) {
    /** Document id of the opened folder. */
    private val openedDocumentId: String = DocumentsContract.getTreeDocumentId(openedTreeUri)

    /** Whether this provider's document ids are folder paths. */
    private val externalAuthority: Boolean =
        openedTreeUri.authority == EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

    /** Path of the opened folder below the cache root, or empty when both are the same folder. */
    val openedPrefix: String = openedPrefixOf(openedDocumentId, baseDocumentId, externalAuthority)

    /**
     * The songs of the last whole walk or held list, by path and by address, for providers whose addresses cannot be
     * made from paths. It is the list the app holds when the walk changed nothing, so it takes no room of its own.
     * The two maps hold only what these rows do not answer.
     */
    @Volatile
    private var rows: PackedTracks? = null

    /** Track URIs the walk revealed, by opened-folder relative path, for opaque providers. */
    private val uriByOpenedPath: MutableMap<String, String> = ConcurrentHashMap()

    /** Opened-folder relative paths the walk revealed, by document id, for opaque providers. */
    private val openedPathByDocumentId: MutableMap<String, String> = ConcurrentHashMap()

    /** Prefixes one opened-folder path with the opened folder's path below the cache root. */
    fun cachePathOfOpenedPath(openedPath: String): String {
        if (openedPrefix.isEmpty()) {
            return openedPath
        }
        return "$openedPrefix/$openedPath"
    }

    /** Strips the cache-root prefix from one path, returning null when it lies outside the opened folder. */
    fun openedPathOfCachePath(cachePath: String): String? {
        if (openedPrefix.isEmpty()) {
            return cachePath
        }
        /** Text every path inside the opened folder starts with. */
        val prefixWithSlash: String = "$openedPrefix/"
        if (!cachePath.startsWith(prefixWithSlash)) {
            return null
        }
        return cachePath.substring(prefixWithSlash.length)
    }

    /** Builds or looks up the track URI of one path below the opened folder. */
    fun trackUriOfOpenedPath(openedPath: String): String? {
        if (openedPath.isEmpty()) {
            return null
        }
        if (externalAuthority) {
            /** Document id of the file below the opened folder. */
            val fileId: String = if (openedDocumentId.endsWith(':')) {
                openedDocumentId + openedPath
            } else {
                "$openedDocumentId/$openedPath"
            }
            return DocumentsContract.buildDocumentUriUsingTree(openedTreeUri, fileId).toString()
        }
        return uriByOpenedPath[openedPath] ?: uriInRows(rows, openedPath)
    }

    /** Returns the opened-folder relative path of one track URI, or null when it is outside that folder. */
    fun openedPathOfTrackUri(trackUri: String): String? {
        /** Parsed form of the track address. */
        val uri: Uri = Uri.parse(trackUri)
        if (uri.authority != openedTreeUri.authority) {
            return null
        }
        /** Document id the track URI names, or null when the URI has no document id. */
        val documentId: String = try {
            DocumentsContract.getDocumentId(uri)
        } catch (failure: IllegalArgumentException) {
            logMusicFolderFailure("openedPathOfTrackUri", MUSIC_FOLDER_ERROR_IO, failure)
            return null
        }
        if (!externalAuthority) {
            return openedPathByDocumentId[documentId] ?: pathInRows(trackUri, documentId)
        }
        if (documentId == openedDocumentId) {
            return ""
        }
        if (openedDocumentId.endsWith(':')) {
            if (!documentId.startsWith(openedDocumentId) || documentId.length <= openedDocumentId.length) {
                return null
            }
            return documentId.substring(openedDocumentId.length)
        }
        /** Text every child document id under a non-root folder starts with. */
        val documentPrefix: String = "$openedDocumentId/"
        if (!documentId.startsWith(documentPrefix)) {
            return null
        }
        return documentId.substring(documentPrefix.length)
    }

    /** Builds the track URI of one file whose path stands below the cache root. */
    fun trackUriOfCachePath(cachePath: String): String? {
        /** Path below the opened folder, or null when the cache path is outside it. */
        val openedPath: String = openedPathOfCachePath(cachePath) ?: return null
        return trackUriOfOpenedPath(openedPath)
    }

    /** Returns the cache-root path of one track URI, or null when it is outside the opened folder. */
    fun cachePathOfTrackUri(trackUri: String): String? {
        /** Path below the opened folder, or null when the URI is outside it. */
        val openedPath: String = openedPathOfTrackUri(trackUri) ?: return null
        return cachePathOfOpenedPath(openedPath)
    }

    /**
     * Remembers the songs of [next] without keeping a string for any of them. A [whole] list, and the first one,
     * answers in place of the list before it; only what the older list alone knew is kept in the maps. A list that is
     * not whole adds to the maps what the one held does not answer.
     */
    fun rememberRows(next: PackedTracks, whole: Boolean) {
        /** What is held so far. */
        val before: PackedTracks? = rows
        if (externalAuthority || before === next) {
            return
        }
        if (before != null && !whole) {
            for (at in 0 until next.size) {
                if (trackUriOfOpenedPath(next.pathAt(at)) != next.uriAt(at)) {
                    rememberWalkTrack(next.pathAt(at), next.uriAt(at))
                }
            }
            return
        }
        uriByOpenedPath.keys.removeIf { path -> next.positionOfPath(path) >= 0 }
        openedPathByDocumentId.values.removeIf { path -> next.positionOfPath(path) >= 0 }
        rows = next
        if (before != null) {
            // A song that left the folder is still named, so that its level can be forgotten.
            for (at in 0 until before.size) {
                if (next.positionOfPath(before.pathAt(at)) < 0) {
                    rememberWalkTrack(before.pathAt(at), before.uriAt(at))
                }
            }
        }
    }

    /** Reads from [held] from now on when it names the same files as the rows kept, so that both are not held. */
    fun readFrom(held: PackedTracks) {
        /** The rows kept. */
        val kept: PackedTracks = rows ?: return
        if (kept !== held && kept.holdsTheSameFiles(held)) {
            rows = held
        }
    }

    /** The address [held] gives the song at [openedPath], or null. */
    private fun uriInRows(held: PackedTracks?, openedPath: String): String? {
        /** Its place in the rows. */
        val at: Int = held?.positionOfPath(openedPath) ?: -1
        return if (at < 0) null else held!!.uriAt(at)
    }

    /** The path the rows give the song at [trackUri], or at this tree's own address of [documentId], or null. */
    private fun pathInRows(trackUri: String, documentId: String): String? {
        /** The rows held. */
        val held: PackedTracks = rows ?: return null
        /** The song's place, asked for under the address as given first. */
        var at: Int = held.byAddress.positionOf(trackUri)
        if (at < 0) {
            at = held.byAddress.positionOf(
                DocumentsContract.buildDocumentUriUsingTree(openedTreeUri, documentId).toString(),
            )
        }
        return if (at < 0) null else held.pathAt(at)
    }

    /** Remembers one walk track so an opaque provider's URI can be found from its relative path. */
    fun rememberWalkTrack(relativePath: String, trackUri: String) {
        // What:     `return` leaves before anything is stored.
        // Why:      for the phone's own storage both translations are read off the address itself
        //           (`trackUriOfOpenedPath` and `openedPathOfTrackUri` never open the maps), so
        //           the maps would hold two entries for every track that nobody reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (externalAuthority) return;
        // ```
        if (externalAuthority) {
            return
        }
        /** Parsed track address. */
        val uri: Uri = Uri.parse(trackUri)
        if (uri.authority != openedTreeUri.authority || uriInRows(rows, relativePath) == trackUri) {
            return
        }
        /** Document id the walk track carries. */
        val documentId: String = try {
            DocumentsContract.getDocumentId(uri)
        } catch (failure: IllegalArgumentException) {
            logMusicFolderFailure("rememberWalkTrack", MUSIC_FOLDER_ERROR_IO, failure)
            return
        }
        uriByOpenedPath[relativePath] = trackUri
        openedPathByDocumentId[documentId] = relativePath
    }
}
