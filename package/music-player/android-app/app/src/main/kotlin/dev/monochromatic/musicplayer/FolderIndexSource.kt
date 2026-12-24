// Lists a chosen folder from Android's media index, which holds the device's audio rows and answers in about a tenth
// of a second where the folder walk through the Storage Access Framework takes about ten seconds for a few thousand
// tracks. Every row becomes the same address, tree-relative display path, size and whole-second time the folder walk
// gives the same file, so the session, the gain table and the encrypted cache fit whichever source listed it. Only
// rows below the chosen folder on its own volume count; a grant from another provider, a missing audio permission, an
// empty index answer or a failed query answers nothing, so the caller keeps the walk as today.

// What:     `package dev.monochromatic.musicplayer` places this source beside the folder walk and the library seam.
// Why:      It reads the media index and records the same track metadata the walk records.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` brings the app environment handle used to check the audio permission and
//           read the media index's external volume names.
// Why:      Both checks and the volume set need a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.database.Cursor` brings the cursor type the media index query answers with.
// Why:      Rows are read from a cursor, one column at a time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Cursor } from "android/database";
// ```
import android.database.Cursor

// What:     `import android.net.Uri` brings Android's parsed URI type for the chosen tree URI and the per-row document
//           URI.
// Why:      The chosen folder is a tree URI and every row is addressed through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.os.Build` exposes the running release, which decides whether the relative path and
//           trashed columns exist.
// Why:      The folder index listing is available from Android 10 and the trashed column from Android 11.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Build } from "android/os";
// ```
import android.os.Build

// What:     `import android.provider.DocumentsContract` builds each row's document URI inside the chosen tree.
// Why:      The walk addresses a filed through the granted tree the same way, so the addresses match.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.provider.MediaStore` names the audio collection, its columns and the external volume set.
// Why:      The listing reads the chosen volume's audio rows through these names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MediaStore } from "android/provider";
// ```
import android.provider.MediaStore

// What:     `import android.util.Log` writes the source's info and warning lines to logcat.
// Why:      A failed or empty query is logged with its cause before the walk takes over.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the storage provider
//           whose document ids are paths on a volume.
// Why:      Only that provider's grants are indexed by the media store.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY


// What:     `import dev.monochromatic.musicplayer.core.documentIdOf` and its sibling path rules share one namespace
//           with the pure rules tested on the JVM.
// Why:      Keeping the path arithmetic pure makes every edge case testable without a content provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { documentIdOf, folderPartsOf, isUnderFolder, parentFolderNameOf, relativeDisplayPathOf,
//   treeDocumentPathOf, wholeSecondNanosOfSeconds, mediaStoreVolumeOf } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.documentIdOf
import dev.monochromatic.musicplayer.core.folderPartsOf
import dev.monochromatic.musicplayer.core.isAudioFile
import dev.monochromatic.musicplayer.core.isUnderFolder
import dev.monochromatic.musicplayer.core.mediaStoreVolumeOf
import dev.monochromatic.musicplayer.core.parentFolderNameOf
import dev.monochromatic.musicplayer.core.relativeDisplayPathOf
import dev.monochromatic.musicplayer.core.treeDocumentPathOf

// What:     `import dev.monochromatic.musicplayer.core.liesInATrashFolder` imports the app's own
//           `liesInATrashFolder` function from `core/TrashFolders.kt`, which holds what counts as a trash.
// Why:      The media index indexes some trash folders, such as `$RECYCLE.BIN`, like any other folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { liesInATrashFolder } from "./core/TrashFolders";
// ```
import dev.monochromatic.musicplayer.core.liesInATrashFolder

// What:     `import kotlinx.coroutines.CancellationException` is the cancellation signal a coroutine throws.
// Why:      A cancelled listing must propagate, never be logged as a failed query.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CancellationException } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.CancellationException

// What:     `import kotlinx.coroutines.Dispatchers` names the thread pools coroutines run on.
// Why:      The cursor query runs on the IO pool, off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent — JS is single-threaded; picture a Worker pool named "IO"
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.withContext` runs the listing block on the IO pool and waits for its value.
// Why:      The suspend entry point stays callable from any coroutine while its I/O runs off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { withContext } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.withContext

// What:     `import dev.monochromatic.musicplayer.core.TrackSignatures` imports the process-wide size and time
//           signatures the analysis compares a replaced file by.
// Why:      The index listing records the same signature the folder walk records for the same file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.wholeSecondNanosOfSeconds

// What:     `import dev.monochromatic.musicplayer.core.MediaStoreMark` brings the pure pair of version and generation
//           values the folder walk gate compares.
// Why:      reading the index mark here keeps MediaStore access beside the index listing that uses the same volume.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `object FolderIndexSource` is the singleton namespace that lists a chosen folder from the media index.
// Why:      It holds no state, so one shared namespace is enough.
//
// In TS you'd write (pseudocode):
// ```ts
// export const FolderIndexSource = { query, indexFolderOf };
// ```
/** Lists a chosen folder's tracks from Android's media index, or answers nothing so the walk lists them. */
object FolderIndexSource {
    /** Logcat tag of the listing's own lines. */
    private const val SOURCE_TAG: String = "FolderIndexSource"

    /** Milliseconds in one second, because the media index reports its modification time in whole seconds. */
    private const val MILLIS_PER_SECOND: Long = 1000L

    // What:     `data class IndexFolder(val documentVolume, val folderParts, val mediaVolume)` is the chosen tree
    //           folder as the media index needs it: the storage provider's volume word, its folder segments and the
    //           media index volume to ask.
    // Why:      The three values travel together through the query and the row conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type IndexFolder = { readonly documentVolume: string; readonly folderParts: string[];
    //   readonly mediaVolume: string };
    // ```
    /** Chosen folder resolved to the media index volume and the storage provider's path words. */
    internal data class IndexFolder(
        /** Volume word before the colon of the storage provider's document ids. */
        val documentVolume: String,
        /** Named folder segments of the chosen folder, from the volume root. */
        val folderParts: List<String>,
        /** Media index volume whose audio rows cover the chosen folder. */
        val mediaVolume: String,
    )

    // What:     `data class RowColumns` holds the cursor positions of the columns a row read needs.
    // Why:      Column positions are looked up once per cursor rather than per row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type RowColumns = { name: number; size: number; modified: number; relativePath: number;
    //   pending: number; trashed: number };
    // ```
    /** Cursor positions of the media index columns a row read uses, with -1 for a column the release lacks. */
    private data class RowColumns(
        /** Position of the file name column. */
        val name: Int,
        /** Position of the byte size column. */
        val size: Int,
        /** Position of the whole-second modification time column. */
        val modified: Int,
        /** Position of the relative folder path column. */
        val relativePath: Int,
        /** Position of the pending column, or -1 when the release lacks it. */
        val pending: Int,
        /** Position of the trashed column, or -1 when the release lacks it. */
        val trashed: Int,
    )

    // What:     `fun indexFolderOf(treeUri): IndexFolder?` turns a tree URI into the folder the media index can list,
    //           or null when the grant is from another provider.
    // Why:      Only the storage provider's document ids name paths on a volume the media index covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indexFolderOf = (treeUri: Uri): IndexFolder | null => {
    //   if (treeUri.authority !== EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) return null;
    //   const path = treeDocumentPathOf(DocumentsContract.getTreeDocumentId(treeUri));
    //   if (path.documentVolume.length === 0) return null;
    //   return { documentVolume: path.documentVolume, folderParts: path.folderParts,
    //     mediaVolume: mediaStoreVolumeOf(path.documentVolume) };
    // };
    // ```
    /**
     * Resolves [treeUri] to the folder the media index can list, or null when the index does not cover it.
     *
     * @param treeUri granted folder tree URI
     */
    internal fun indexFolderOf(treeUri: Uri): IndexFolder? {
        if (treeUri.authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
            return null
        }
        /** Volume and folder segments of the chosen tree's document id. */
        val path = treeDocumentPathOf(DocumentsContract.getTreeDocumentId(treeUri))
        if (path.documentVolume.isEmpty()) {
            return null
        }
        /** Media index volume that covers the chosen volume. */
        val mediaVolume: String = mediaStoreVolumeOf(path.documentVolume)
        return IndexFolder(
            documentVolume = path.documentVolume,
            folderParts = path.folderParts,
            mediaVolume = mediaVolume,
        )
    }

    // What:     `fun mediaStoreMarkOf(context, treeUri): MediaStoreMark?` reads the media index version and
    //           generation of the volume covering [treeUri], or null before Android 11 or when either cannot be read.
    // Why:      the folder walk can be left out on a return to the front only when both values match the last
    //           finished walk, and a null answer keeps the walk as the safe route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function mediaStoreMarkOf(context: Context, treeUri: Uri): MediaStoreMark | null { ... }
    // ```
    /**
     * Reads the media index version and generation of the volume covering [treeUri], or answers null when the release
     * has no such values or they cannot be read.
     *
     * @param context context whose content resolver answers the media index values
     * @param treeUri granted folder tree URI
     */
    internal fun mediaStoreMarkOf(context: Context, treeUri: Uri): MediaStoreMark? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            return null
        }
        // What:     `val folder: IndexFolder = indexFolderOf(treeUri) ?: return null` resolves the tree to the media
        //           index volume, or gives up when another provider granted it.
        // Why:      version and generation belong to the media index volume that covers the chosen folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = indexFolderOf(treeUri); if (folder === null) return null;
        // ```
        /** Chosen folder resolved to the media index volume. */
        val folder: IndexFolder = indexFolderOf(treeUri) ?: return null
        // What:     `try { ... } catch (expectedFailure: Exception) { Log.w(...); return null }` reads the two values
        //           and turns a provider failure into a null mark with its cause logged.
        // Why:      an unreadable mark must never crash a foreground return; a null mark makes the walk run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const version = MediaStore.getVersion(context, folder.mediaVolume); ... }
        // catch (error) { console.warn("...", error); return null; }
        // ```
        return try {
            // What:     `val version: String? = MediaStore.getVersion(context, folder.mediaVolume)` reads the volume's
            //           version text, which may be null when the provider answers none.
            // Why:      a version change is one of the two signs that the index moved since the last finished walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = MediaStore.getVersion(context, folder.mediaVolume);
            // ```
            /** Media index version text of the volume, or null when none was answered. */
            val version: String? = MediaStore.getVersion(context, folder.mediaVolume)
            if (version == null) {
                return null
            }
            // What:     `val generation: Long = MediaStore.getGeneration(context, folder.mediaVolume)` reads the
            //           volume's generation number.
            // Why:      a generation change is the other sign that the index moved since the last finished walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const generation = MediaStore.getGeneration(context, folder.mediaVolume);
            // ```
            /** Media index generation number of the volume. */
            val generation: Long = MediaStore.getGeneration(context, folder.mediaVolume)
            MediaStoreMark(version = version, generation = generation)
        } catch (expectedFailure: Exception) {
            Log.w(
                SOURCE_TAG,
                "could not read the media index version and generation; the folder walk stays the safe route",
                expectedFailure,
            )
            null
        }
    }

    // What:     `suspend fun query(context, treeUri): List<Track>?` lists the chosen folder's tracks from the media
    //           index, or answers null when the index cannot list it.
    // Why:      A null answer sends the caller to the folder walk it uses today, so a missing permission, an empty
    //           index or a failed query never breaks a launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function query(context: Context, treeUri: Uri): Promise<Track[] | null> { /* permission, query, sort */ }
    // ```
    /**
     * Lists the tracks under [treeUri] from the media index, sorted by tree-relative display path, or answers null
     * when the index cannot list the folder and the walk must.
     *
     * @param context context whose audio permission gates the query
     * @param treeUri granted folder tree URI
     */
    suspend fun query(context: Context, treeUri: Uri): List<Track>? = withContext(Dispatchers.IO) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            return@withContext null
        }
        if (!hasAudioPermission(context)) {
            Log.i(SOURCE_TAG, "audio permission is not held; the folder walk lists the library")
            return@withContext null
        }
        /** The chosen folder resolved to the media index, or null when the index does not cover it. */
        val folder: IndexFolder = indexFolderOf(treeUri) ?: return@withContext null
        /** Rows the media index answered for the chosen folder, or null when the query failed. */
        val listing: MediaIndexListing? = try {
            readFolder(context = context, treeUri = treeUri, folder = folder)
        } catch (cancellation: CancellationException) {
            throw cancellation
        } catch (expectedFailure: Exception) {
            Log.w(
                SOURCE_TAG,
                "the media index query for the chosen folder failed; the folder walk lists the library",
                expectedFailure,
            )
            null
        }
        if (listing == null) {
            return@withContext null
        }
        if (listing.size == 0) {
            Log.i(
                SOURCE_TAG,
                "the media index holds no track under the chosen folder; the folder walk lists the library",
            )
            return@withContext null
        }
        Log.i(SOURCE_TAG, "the media index listed ${listing.size} tracks for the chosen folder")
        // What:     `listing.tracks()` is a read-only `List<Track>` over the packed rows, sorted by display path in
        //           code point order; a listing without a batch receiver is sorted here. It is the block's last line
        //           with no `return`, so it is what `query` answers.
        // Why:      the walk and the index list a folder in the same order, and no `Track` is held for a song.
        // Gotcha:   each read of the list makes a new `Track`, equal to the last one but not the same object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return listing.tracks();
        // ```
        listing.tracks()
    }

    // What:     `suspend fun readFolder(context, treeUri, folder): MediaIndexListing?` runs the volume's audio query
    //           and adds each row under the chosen folder to a packed listing. `suspend` because adding to a
    //           listing may wait for a batch receiver; this one has none.
    // Why:      The row filter compares path parts on the device and drops pending, trashed and non-audio rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function readFolder(context, treeUri, folder): Promise<MediaIndexListing | null> {
    //   const cursor = context.contentResolver.query(collection, projection, selection, null, null);
    //   if (cursor === null) return null;
    //   /* loop rows, filter path parts and flags, convert */
    // }
    // ```
    /**
     * Reads the media index rows of [folder]'s volume and returns a listing of the tracks below the chosen folder,
     * or null when the provider answered with no cursor.
     *
     * @param context context whose content resolver runs the query
     * @param treeUri granted folder tree URI
     * @param folder chosen folder resolved to the media index volume
     */
    private suspend fun readFolder(context: Context, treeUri: Uri, folder: IndexFolder): MediaIndexListing? {
        /** Whether the trashed column exists on this release. */
        val hasTrashed: Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
        /** Columns the query asks for, in projection order. */
        val projection: List<String> = buildList {
            add(MediaStore.Audio.Media.DISPLAY_NAME)
            add(MediaStore.Audio.Media.SIZE)
            add(MediaStore.Audio.Media.DATE_MODIFIED)
            add(MediaStore.Audio.Media.RELATIVE_PATH)
            add(MediaStore.Audio.Media.IS_PENDING)
            if (hasTrashed) {
                add(MediaStore.MediaColumns.IS_TRASHED)
            }
        }
        /** Selection that drops pending rows and, where the column exists, trashed rows. */
        val selection: String = buildList {
            add("${MediaStore.Audio.Media.IS_PENDING} = 0")
            if (hasTrashed) {
                add("${MediaStore.MediaColumns.IS_TRASHED} = 0")
            }
        }.joinToString(" AND ")
        /** Base collection of [folder]'s media index volume. */
        val collection: Uri = MediaStore.Audio.Media.getContentUri(folder.mediaVolume)
        /** Cursor of the volume's audio rows, or null when the provider failed. */
        val cursor: Cursor = context.contentResolver.query(
            collection,
            projection.toTypedArray(),
            selection,
            null,
            null,
        ) ?: run {
            Log.w(
                SOURCE_TAG,
                "the media index query for the chosen folder answered no cursor; the folder walk lists the library",
            )
            return null
        }
        /** Display name of the chosen folder itself, which a direct child's parent folder name is. */
        val rootFolderName: String = SafTreeSource.treeFolderNameOf(treeUri)
        // What:     `MediaIndexListing(null)` makes a packed list of the rows with no batch receiver (`null`).
        // Why:      the rows go there, so that no list of `Track` objects holds them as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listing = new MediaIndexListing(null);
        // ```
        /** The songs converted from the rows under the chosen folder. */
        val listing = MediaIndexListing(null)
        cursor.use {
            /** Positions of the columns this release's projection asked for. */
            val columns = RowColumns(
                name = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.DISPLAY_NAME),
                size = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.SIZE),
                modified = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.DATE_MODIFIED),
                relativePath = cursor.getColumnIndexOrThrow(MediaStore.Audio.Media.RELATIVE_PATH),
                pending = cursor.getColumnIndex(MediaStore.Audio.Media.IS_PENDING),
                trashed = if (hasTrashed) cursor.getColumnIndex(MediaStore.MediaColumns.IS_TRASHED) else -1,
            )
            while (cursor.moveToNext()) {
                /** Whether the row is neither pending nor trashed. */
                val live: Boolean = (columns.pending < 0 || cursor.getInt(columns.pending) == 0) &&
                    (columns.trashed < 0 || cursor.getInt(columns.trashed) == 0)
                if (!live) {
                    continue
                }
                addTrackOf(
                    listing = listing,
                    cursor = cursor,
                    columns = columns,
                    treeUri = treeUri,
                    folder = folder,
                    rootFolderName = rootFolderName,
                )
            }
        }
        return listing
    }

    // What:     `suspend fun addTrackOf(listing, cursor, ...)` adds one media index row to [listing] as the track
    //           the folder walk would give the same file, recording its signature and metadata.
    // Why:      The row's name, path parts, size and whole-second time become the shared address and keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function addTrackOf(listing, cursor, columns, treeUri, folder, rootFolderName): Promise<void> {
    //   const name = mediaStoreTrackName(cursor.getString(columns.name));
    //   if (name === null || !isAudioFile(name)) return;
    //   const rowFolderParts = folderPartsOf(cursor.getString(columns.relativePath));
    //   if (!isUnderFolder(rowFolderParts, folder.folderParts)) return;
    //   /* build uri, record signature and metadata, add to the listing */
    // }
    // ```
    /**
     * Adds the current media index row to [listing], unless its name is unusable or not an audio file, or its
     * folder does not lie below the chosen folder.
     *
     * @param listing listing the row is added to
     * @param cursor cursor positioned at the row
     * @param columns column positions of the cursor
     * @param treeUri granted folder tree URI
     * @param folder chosen folder resolved to the media index volume
     * @param rootFolderName display name of the chosen folder itself
     */
    private suspend fun addTrackOf(
        listing: MediaIndexListing,
        cursor: Cursor,
        columns: RowColumns,
        treeUri: Uri,
        folder: IndexFolder,
        rootFolderName: String,
    ) {
        /** Clean file name of the row, or null when the row should be skipped. */
        val name: String = MediaStoreSource.mediaStoreTrackName(cursor.getString(columns.name)) ?: return
        if (!isAudioFile(name)) {
            return
        }
        /** Folder segments of this row, from the volume root. */
        val rowFolderParts: List<String> = folderPartsOf(cursor.getString(columns.relativePath))
        if (!isUnderFolder(rowFolderParts, folder.folderParts)) {
            return
        }
        // What:     `rowFolderParts.drop(n)` is `slice(n)`: the row's folders below the chosen folder.
        // Why:      A row in a trash is no track. The chosen folder's own names do not count, so a trash opened
        //           on purpose lists its songs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (liesInATrashFolder(rowFolderParts.slice(folder.folderParts.length))) return null;
        // ```
        if (liesInATrashFolder(rowFolderParts.drop(folder.folderParts.size))) {
            return
        }
        /** Byte size of the file. */
        val size: Long = cursor.getLong(columns.size)
        /** Whole-second modification time of the row. */
        val modifiedSeconds: Long = cursor.getLong(columns.modified)
        /** Storage provider document id of the file, which the walk's address is built from too. */
        val documentId: String = documentIdOf(folder.documentVolume, rowFolderParts, name)
        /** Per-track content URI inside the granted tree, the same address the walk gives the file. */
        val uri: String = DocumentsContract.buildDocumentUriUsingTree(treeUri, documentId).toString()
        // What:     `TrackSignatures.record(uri, ...)` keeps this address's signature, made of size and time, in a
        //           map shared by the whole app.
        // Why:      the analysis asks for a track's signature by its address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // TrackSignatures.record(uri, TrackSignatures.signatureOf(size, modifiedSeconds * 1000));
        // ```
        TrackSignatures.record(
            uri,
            TrackSignatures.signatureOf(sizeBytes = size, modifiedMs = modifiedSeconds * MILLIS_PER_SECOND),
        )
        TrackCacheMetadata.record(
            uri,
            TrackFingerprint.CacheMeta(
                folder = parentFolderNameOf(folder.folderParts, rowFolderParts, rootFolderName),
                name = name,
                size = size,
                mtimeNs = wholeSecondNanosOfSeconds(modifiedSeconds),
                unit = treeUri.toString(),
            ),
        )
        // What:     `listing.add(...)` appends the row to the packed list: its address, display path, size, time in
        //           milliseconds, own name and the chosen tree it was listed for.
        // Why:      the row is the track, and later steps read its size, time and names from these columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await listing.add(uri, displayPath, size, modifiedSeconds * 1000, name, treeUri.toString());
        // ```
        listing.add(
            uri = uri,
            displayPath = relativeDisplayPathOf(folder.folderParts, rowFolderParts, name),
            sizeBytes = size,
            modifiedMs = modifiedSeconds * MILLIS_PER_SECOND,
            name = name,
            unit = treeUri.toString(),
        )
    }
}
