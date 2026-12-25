// What the providers say about songs that another app handed over: whether each address is one the app may
// open, what it is called, and where it lies among the folders the person gave the app (decision D171). Every
// call here can wait on another process, so none runs on the main thread.
// What:     `package` names the folder of code this file belongs to.
// Why:      The app's other files see these names without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `ContentResolver` is Android's client for other apps' data.
// Why:      The type, the name and the folders of a song are asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // like fetch(), for content: addresses
// ```
import android.content.ContentResolver

// What:     `Context` is the app's handle to the system.
// Why:      The resolver, the package's own providers and the media library are reached from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent: a bag of platform services
// ```
import android.content.Context

// What:     `PackageManager` answers questions about installed packages.
// Why:      The app's own providers are read from it, so none of them is opened for another app.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent
// ```
import android.content.pm.PackageManager

// What:     `Uri` is a parsed address.
// Why:      Songs and folders are named by addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri

// What:     `Build.VERSION` tells which Android runs.
// Why:      One media library call exists only from Android 10.
//
// In TS you'd write (pseudocode):
// ```ts
// // process.versions
// ```
import android.os.Build

// What:     `DocumentsContract` builds and reads addresses of the system's document providers.
// Why:      A song is looked for under a granted folder, and its folders are asked for.
//
// In TS you'd write (pseudocode):
// ```ts
// // a URL builder for one protocol
// ```
import android.provider.DocumentsContract

// What:     `MediaStore` is Android's media library.
// Why:      A library address is turned into the document address of the same file.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent
// ```
import android.provider.MediaStore

// What:     `OpenableColumns` names the column that holds a file's name.
// Why:      The name shown for a handed song is the provider's.
//
// In TS you'd write (pseudocode):
// ```ts
// // const DISPLAY_NAME = "_display_name"
// ```
import android.provider.OpenableColumns

// What:     `Log` writes to the device log.
// Why:      A refused address or a silent provider must be traceable.
//
// In TS you'd write (pseudocode):
// ```ts
// // console.log / console.warn
// ```
import android.util.Log

// What:     The rule that picks the folder holding all songs.
// Why:      Used once the chain of each song is known.
//
// In TS you'd write (pseudocode):
// ```ts
// import { deepestCommonFolder } from "./core/OutsideSongRules";
// ```
import dev.monochromatic.musicplayer.core.deepestCommonFolder

// What:     The rule for what counts as a song.
// Why:      Asked of each handed address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isHandedSong } from "./core/OutsideSongRules";
// ```
import dev.monochromatic.musicplayer.core.isHandedSong

// What:     The rule for which addresses are trusted.
// Why:      Asked before any provider call.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mayBeAskedAbout } from "./core/OutsideSongRules";
// ```
import dev.monochromatic.musicplayer.core.mayBeAskedAbout
// What:     `FileNotFoundException` is the exception a provider throws for a document that is gone.
// Why:      a refresh drops only a song whose query answers empty or throws this, never a provider that died.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: an Error with a code.
// ```
import java.io.FileNotFoundException

/**
 * What:     A tag for log lines. `const val` is a compile-time constant.
 * Why:      Log lines of this file are found by it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TAG = "OutsideSongs";
 * ```
 */
private const val TAG: String = "OutsideSongs"

/**
 * What:     The authority of the media library's own addresses.
 * Why:      Such an address has no document id until the library is asked.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MEDIA_AUTHORITY = "media";
 * ```
 */
private const val MEDIA_AUTHORITY: String = "media"

/**
 * What:     The authority of the media library's document provider (the "Audio" root of the Files app).
 * Why:      Its documents lie in no folder; the file behind one does.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MEDIA_DOCUMENTS_AUTHORITY = "com.android.providers.media.documents";
 * ```
 */
private const val MEDIA_DOCUMENTS_AUTHORITY: String = "com.android.providers.media.documents"

/**
 * What:     One song that may be played. `data class` is a plain record with value equality; `Uri?` and
 *           `String?` may be null. `playAddress` is the address under a granted folder when the song lies in
 *           one, and the handed address otherwise.
 * Why:      The engine, the list and the folder rule each need a part of this.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type OutsideSong = { playAddress: Uri; name: string; trees: Uri[]; documentId: string | null;
 *   folderName: string | null };
 * ```
 */
internal data class OutsideSong(
    val playAddress: Uri,
    val name: String,
    val trees: List<Uri>,
    val documentId: String?,
    /** Innermost folder name the provider told for this song, or null when it told none. */
    val folderName: String? = null,
)

/**
 * What:     The folder all songs lie in: the granted tree, the id of the folder, the address that names it in
 *           the app and the name shown for it.
 * Why:      A granted folder is named by its tree address, as a chosen folder is; a folder below it by its
 *           document address under that tree.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type OutsideFolder = { tree: Uri; documentId: string; key: string; name: string };
 * ```
 */
internal data class OutsideFolder(
    val tree: Uri,
    val documentId: String,
    val key: String,
    val name: String,
)

/**
 * What:     `object` is a single instance that holds functions, like a TS module.
 * Why:      The provider work of an opening sits in one place, off the screen and the service.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export const outsideSongs = { accept, keptTrees, place, folderOf };
 * ```
 */
internal object OutsideSongs {
    /**
     * What:     The authorities of every content provider this package declares. `PackageManager.GET_PROVIDERS`
     *           asks for them; `?.` reads only when the value is not null; `orEmpty()` turns null into an empty
     *           list; `flatMap` is `flatMap`; `toSet()` makes a `Set`.
     * Why:      No other app may make the player open one of the player's own documents.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function ownAuthorities(context): Set<string>
     * ```
     */
    fun ownAuthorities(context: Context): Set<String> =
        context.packageManager
            .getPackageInfo(context.packageName, PackageManager.GET_PROVIDERS)
            .providers
            ?.flatMap { provider -> provider.authority.orEmpty().split(';') }
            .orEmpty()
            .toSet()

    /**
     * What:     Looks at one handed address and returns the song it names, or null. `vararg`-free, plain
     *           parameters. `try`/`catch` as in TS.
     * Why:      Refuses what is not a trusted audio document. An audio document that cannot be read is kept,
     *           and the player reports it as it reports every unreadable track.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function accept(context: Context, address: Uri, own: Set<string>): OutsideSong | null
     * ```
     */
    fun accept(context: Context, address: Uri, own: Set<String>): OutsideSong? {
        if (!mayBeAskedAbout(address.scheme, address.authority, own)) {
            Log.w(TAG, "refused an address of another kind or of this app: $address")
            return null
        }
        /** The client of other apps' data. */
        val resolver: ContentResolver = context.contentResolver
        // What:     `LimitedProviderCalls.call` runs the block on a thread of its own and gives up after a
        //           limit, throwing `FileNotReached`. The block's last expression is its value; `to` makes a
        //           pair.
        // Why:      A provider that never answers must not hold the opening up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [type, name] = await withLimit(address, () => [getType(address), nameOf(address)]);
        // ```
        /** Type and name as the provider told them. */
        val told: Pair<String?, String?> = try {
            LimitedProviderCalls.call(address.toString()) { resolver.getType(address) to nameOf(resolver, address) }
        } catch (unreached: FileNotReached) {
            Log.w(TAG, "nothing is known about $address", unreached)
            return null
        }
        val (type: String?, name: String?) = told
        if (!isHandedSong(type, name)) {
            Log.w(TAG, "not a song: $address type=$type")
            return null
        }
        return OutsideSong(
            playAddress = address,
            name = name ?: address.lastPathSegment.orEmpty(),
            trees = emptyList(),
            documentId = null,
        )
    }

    /**
     * What:     The name a provider shows for an address, or null. `query` returns a cursor, a table of rows;
     *           `use` closes it after the block, like `try`/`finally`. `arrayOf` is an array literal.
     * Why:      The last part of an opaque or library address is a number.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function nameOf(resolver, address: Uri): string | null
     * ```
     */
    private fun nameOf(resolver: ContentResolver, address: Uri): String? =
        resolver.query(address, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { row ->
            if (row.moveToFirst()) row.getString(0) else null
        }

    /**
     * What:     The folders the person gave the app and Android still grants, the chosen one first. `sortedBy`
     *           sorts by a key, and `false` sorts before `true`.
     * Why:      A song in any of them is opened in its real folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function keptTrees(context: Context): Uri[]
     * ```
     */
    fun keptTrees(context: Context): List<Uri> {
        /** The folder the person chose. */
        val chosen: Uri? = LibraryRoot.rememberedRoot(context)
        return context.contentResolver.persistedUriPermissions
            .filter { held -> held.isReadPermission && DocumentsContract.isTreeUri(held.uri) }
            .map { held -> held.uri }
            .sortedBy { tree -> tree != chosen }
    }

    /**
     * What:     The song with the granted folders that hold it, addressed under the first of them.
     * Why:      Android refuses a document outside a tree, so one question per tree tells.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function place(context: Context, song: OutsideSong, trees: Uri[]): OutsideSong
     * ```
     */
    fun place(context: Context, song: OutsideSong, trees: List<Uri>): OutsideSong {
        /** The song as a document. */
        val document: Uri = documentOf(context, song.playAddress) ?: return song
        /** Its id in the provider. */
        val documentId: String = DocumentsContract.getDocumentId(document)
        /** The granted trees that hold it. */
        val holding: List<Uri> = trees.filter { tree ->
            tree.authority == document.authority && liesIn(context.contentResolver, tree, documentId)
        }
        /** The tree its address is built under. */
        val first: Uri = holding.firstOrNull() ?: return song
        return song.copy(
            playAddress = DocumentsContract.buildDocumentUriUsingTree(first, documentId),
            trees = holding,
            documentId = documentId,
        )
    }

    /**
     * What:     The document address of a handed address, or null when it has none. `when` is a `switch` that
     *           yields a value.
     * Why:      A media library address names the same file as a document, where the library says so.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function documentOf(context: Context, address: Uri): Uri | null
     * ```
     */
    private fun documentOf(context: Context, address: Uri): Uri? = runCatching {
        when (address.authority) {
            MEDIA_AUTHORITY -> MediaStore.getDocumentUri(context, address)
            MEDIA_DOCUMENTS_AUTHORITY -> documentOfMediaDocument(context, address)
            else -> address.takeIf { DocumentsContract.isDocumentUri(context, address) }
        }
    }.getOrElse { refused ->
        // What:     `runCatching { ... }.getOrElse { e -> ... }` is `try`/`catch` written as a value.
        // Why:      The library throws several kinds when it knows no document; each means the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (e) { log(e); return null; }
        // ```
        Log.i(TAG, "no document address for $address", refused)
        null
    }

    /**
     * What:     The document of the file behind a media library document. `Build.VERSION.SDK_INT` is the
     *           running Android's number.
     * Why:      The call that finds it exists from Android 10.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function documentOfMediaDocument(context: Context, address: Uri): Uri | null
     * ```
     */
    private fun documentOfMediaDocument(context: Context, address: Uri): Uri? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            return null
        }
        /** The library address of the same file. */
        val media: Uri = MediaStore.getMediaUri(context, address) ?: return null
        return MediaStore.getDocumentUri(context, media)
    }

    /**
     * What:     Whether a document lies in a granted tree.
     * Why:      The tree's provider answers for a document of the tree and throws for any other.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function liesIn(resolver, tree: Uri, documentId: string): boolean
     * ```
     */
    private fun liesIn(resolver: ContentResolver, tree: Uri, documentId: String): Boolean = try {
        /** The address under the tree. */
        val under: Uri = DocumentsContract.buildDocumentUriUsingTree(tree, documentId)
        LimitedProviderCalls.call(under.toString()) {
            resolver.query(under, arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID), null, null, null)
                ?.use { row -> row.moveToFirst() } == true
        }
    } catch (outside: FileNotReached) {
        // Expected for every tree that does not hold the song, so the refusal is told in one line.
        Log.i(TAG, "$documentId is not in $tree: ${outside.cause?.cause ?: outside.message}")
        false
    }

    /**
     * The one granted tree that holds every song, or null when there is none. `all` is `every`.
     * Why:      A song of two trees, or of none, makes a virtual folder without asking any provider.
     */
    fun commonTreeOf(songs: List<OutsideSong>): Uri? =
        songs.firstOrNull()?.trees?.firstOrNull { held -> songs.all { song -> held in song.trees } }

    /**
     * The songs with the folder name their provider tells for each name that occurs more than once.
     * Why:      Two songs with one name need their folders in the supporting line to be told apart.
     */
    fun withFolderNames(context: Context, songs: List<OutsideSong>): List<OutsideSong> {
        /** How often each shown name appears among the opening's songs. */
        val counts: Map<String, Int> = songs.groupingBy { song -> song.name }.eachCount()
        return songs.map { song ->
            if (counts[song.name] ?: 0 < 2) {
                return@map song
            }
            /** Folder name the provider told for this song, or null when it told none. */
            val folder: String? = folderNameOf(context, song)
            song.copy(folderName = folder)
        }
    }

    /** The innermost folder name the provider tells for [song], or null when it tells none. */
    fun folderNameOf(context: Context, song: OutsideSong): String? {
        /** A granted tree holding the song. */
        val tree: Uri = song.trees.firstOrNull() ?: return null
        /** The song's id in its provider. */
        val documentId: String = song.documentId ?: return null
        /** The song's document address under that tree. */
        val under: Uri = DocumentsContract.buildDocumentUriUsingTree(tree, documentId)
        return try {
            LimitedProviderCalls.call(under.toString()) {
                /** The path of ids from the tree's root down to the song. */
                val path: List<String> =
                    checkNotNull(DocumentsContract.findDocumentPath(context.contentResolver, under)).path
                /** The folder that directly holds the song. */
                val parentId: String = path.getOrNull(path.size - 2) ?: return@call null
                /** The folder address under the tree. */
                val parent: Uri = DocumentsContract.buildDocumentUriUsingTree(tree, parentId)
                nameOf(context.contentResolver, parent)?.trim()?.takeIf { name -> name.isNotEmpty() }
            }
        } catch (unreached: FileNotReached) {
            Log.w(TAG, "the folder of $documentId was not told: ${unreached.message}")
            null
        }
    }

    /**
     * Whether [address] still answers with a row, using one provider question. A provider that does not answer, or
     * whose query returns no cursor at all, keeps the song; only an empty answer or a missing document drops it.
     */
    fun stillThere(context: Context, address: Uri): Boolean = try {
        LimitedProviderCalls.call(address.toString()) {
            try {
                /** The provider's answer, or null when the provider died or refused without a row. */
                val answer: android.database.Cursor? = context.contentResolver
                    .query(address, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                if (answer == null) {
                    true
                } else {
                    answer.use { row -> row.moveToFirst() }
                }
            } catch (missing: FileNotFoundException) {
                Log.i(TAG, "an opened song is gone: $address")
                false
            } catch (refused: RuntimeException) {
                if (refused.cause is FileNotFoundException) {
                    Log.i(TAG, "an opened song is gone: $address")
                    false
                } else {
                    throw refused
                }
            }
        }
    } catch (unreached: FileNotReached) {
        Log.w(TAG, "an opened song was not asked whether it is there: ${unreached.message}")
        true
    }

    /**
     * What:     The deepest folder below one granted tree that holds all the songs, or null when a song is in
     *           no granted folder, or no one tree holds them all. `all` is `every`.
     * Why:      That folder is opened as a real one.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function folderOf(context: Context, songs: OutsideSong[]): OutsideFolder | null
     * ```
     */
    fun folderOf(context: Context, songs: List<OutsideSong>): OutsideFolder? {
        /** A tree that holds every song. */
        val tree: Uri = songs.firstOrNull()?.trees?.firstOrNull { held -> songs.all { song -> held in song.trees } }
            ?: return null
        /** The client of other apps' data. */
        val resolver: ContentResolver = context.contentResolver
        /** The id of the tree's own folder. */
        val rootId: String = DocumentsContract.getTreeDocumentId(tree)
        /** The ids of the songs. */
        val wanted: List<String> = songs.mapNotNull { song -> song.documentId }
        /** For each song, the ids from the root down to it. */
        val chains: List<List<String>> = chainsOf(resolver, tree, wanted) ?: return null
        /** The deepest shared folder. */
        val folderId: String = deepestCommonFolder(chains) ?: return null
        /** A folder address or id in hand. */
        val folder: Uri = DocumentsContract.buildDocumentUriUsingTree(tree, folderId)
        /** The folder's name. */
        val name: String = try {
            LimitedProviderCalls.call(folder.toString()) { nameOf(resolver, folder) }
        } catch (unreached: FileNotReached) {
            Log.w(TAG, "the folder did not tell its name: $folder", unreached)
            null
        } ?: folderId.substringAfterLast('/')
        return OutsideFolder(
            tree = tree,
            documentId = folderId,
            key = if (folderId == rootId) tree.toString() else folder.toString(),
            name = name,
        )
    }

    /**
     * What:     For each document, the ids from the tree's root down to it, or null when not all are found.
     * Why:      Most providers answer this; the others are searched folder by folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function chainsOf(resolver, tree: Uri, wanted: string[]): string[][] | null
     * ```
     */
    private fun chainsOf(resolver: ContentResolver, tree: Uri, wanted: List<String>): List<List<String>>? = try {
        wanted.map { documentId ->
            /** The address under the tree. */
            val under: Uri = DocumentsContract.buildDocumentUriUsingTree(tree, documentId)
            LimitedProviderCalls.call(under.toString()) {
                checkNotNull(DocumentsContract.findDocumentPath(resolver, under)).path
            }
        }
    } catch (unsupported: FileNotReached) {
        // What:     A provider without `findDocumentPath` throws inside the call, which arrives here as
        //           `FileNotReached`.
        // Why:      Its ids say nothing about folders, so its folders are listed until the songs are found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (e) { return searchedChains(resolver, tree, wanted); }
        // ```
        Log.i(TAG, "the provider tells no path under $tree; its folders are searched", unsupported)
        searchedChains(resolver, tree, wanted)
    }

    /**
     * What:     Lists folders of the tree, nearest first, until every wanted document is seen. `ArrayDeque` is
     *           a queue; `HashMap` is a `Map`; `generateSequence` follows each parent link until there is none.
     * Why:      A provider with opaque ids tells a document's folder only by listing that folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function searchedChains(resolver, tree: Uri, wanted: string[]): string[][] | null
     * ```
     */
    private fun searchedChains(resolver: ContentResolver, tree: Uri, wanted: List<String>): List<List<String>>? {
        /** The id of the tree's own folder. */
        val rootId: String = DocumentsContract.getTreeDocumentId(tree)
        /** The folder of each id seen. */
        val parents: HashMap<String, String> = HashMap()
        /** Songs not seen yet. */
        val missing: MutableSet<String> = wanted.toMutableSet()
        /** Folders still to list. */
        val pending: ArrayDeque<String> = ArrayDeque(listOf(rootId))
        while (pending.isNotEmpty() && missing.isNotEmpty()) {
            /** A folder address or id in hand. */
            val folder: String = pending.removeFirst()
            for ((child, isFolder) in childrenOf(resolver, tree, folder)) {
                if (child == rootId || child in parents) {
                    continue
                }
                parents[child] = folder
                missing.remove(child)
                if (isFolder) {
                    pending.addLast(child)
                }
            }
        }
        if (missing.isNotEmpty()) {
            return null
        }
        return wanted.map { documentId ->
            generateSequence(documentId) { child -> parents[child] }.toList().asReversed()
        }
    }

    /**
     * What:     The ids in one folder, each with whether it is a folder itself. A folder that does not answer
     *           counts as empty. `buildList` collects into a new list.
     * Why:      One step of the search.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function childrenOf(resolver, tree: Uri, folder: string): [string, boolean][]
     * ```
     */
    private fun childrenOf(resolver: ContentResolver, tree: Uri, folder: String): List<Pair<String, Boolean>> {
        /** The address that lists the folder. */
        val children: Uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder)
        /** What is asked of each child. */
        val columns: Array<String> = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        return try {
            LimitedProviderCalls.call(children.toString()) {
                buildList {
                    resolver.query(children, columns, null, null, null)?.use { rows ->
                        while (rows.moveToNext()) {
                            add(rows.getString(0) to (rows.getString(1) == DocumentsContract.Document.MIME_TYPE_DIR))
                        }
                    }
                }
            }
        } catch (unreached: FileNotReached) {
            Log.w(TAG, "a folder did not list: $children", unreached)
            emptyList()
        }
    }
}
