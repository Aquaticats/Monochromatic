// What the player does with songs another app handed over (decision D171): it sounds the first one at once,
// then shows the deepest given folder that holds them all. It is a visit: the folder the person chose and their
// place in it stay saved as they were.
// What:     `package` names the folder of code this file belongs to.
// Why:      The app's other files see these names without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` is the app's handle to the system.
// Why:      The providers, the kept folders and the settings are reached from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent: a bag of platform services
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      Songs arrive as addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri

// What:     `DocumentsContract` reads addresses of document providers.
// Why:      Two addresses of one document are told to be the same song by their document id.
//
// In TS you'd write (pseudocode):
// ```ts
// // a URL parser for one protocol
// ```
import android.provider.DocumentsContract

// What:     `Log` writes to the device log.
// Why:      What became of an opening must be traceable.
//
// In TS you'd write (pseudocode):
// ```ts
// // console.log
// ```
import android.util.Log

// What:     The error that ends a cancelled coroutine.
// Why:      A catch of everything must pass it on, or cancelling stops working.
//
// In TS you'd write (pseudocode):
// ```ts
// if (e.name === "AbortError") throw e;
// ```
import kotlinx.coroutines.CancellationException

// What:     `FolderWalkResult` is what listing a folder gives: the tracks and whether the listing is whole.
// Why:      A visited folder that lists only in part must not take songs out of the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `buildLibrary` turns a list of tracks into rows and pages.
// Why:      Songs listed alone are built so that their one folder stays a page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildLibrary } from "./core/BuiltLibrary";
// ```
import dev.monochromatic.musicplayer.core.buildLibrary

// What:     `Dispatchers.IO` names the threads for waiting work.
// Why:      No provider is asked on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // a worker thread pool
// ```
import kotlinx.coroutines.Dispatchers

// What:     `withContext` runs a block on other threads and waits for it, like awaiting a worker.
// Why:      Provider work runs off the main thread and its answer comes back to it.
//
// In TS you'd write (pseudocode):
// ```ts
// const x = await inWorker(() => work());
// ```
import kotlinx.coroutines.withContext

/**
 * What:     A tag for log lines.
 * Why:      Log lines of this file are found by it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TAG = "OutsideOpening";
 * ```
 */
private const val TAG: String = "OutsideOpening"

/**
 * What:     The name of songs that lie in no one given folder.
 * Why:      The header needs a name while such songs are listed; the plan calls them by it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const OPENED_SONGS_NAME = "Opened songs";
 * ```
 */
internal const val OPENED_SONGS_NAME: String = "Opened songs"

/**
 * What:     What the screen knows about a visit. `data class` is a plain record.
 * Why:      The header shows the name, a visit with a real folder is listed again from it, and a virtual folder
 *           keeps its opened songs and the folder names providers told for songs whose names repeat.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type OutsideVisit = { name: string; folder: OutsideFolder | null; opened: OutsideSong[];
 *   folderNames: Map<string, string> };
 * ```
 */
internal data class OutsideVisit(
    val name: String,
    val folder: OutsideFolder? = null,
    /** Songs of a virtual folder, in the order the system named them; empty for a visit with a real folder. */
    val opened: List<OutsideSong> = emptyList(),
    /** Folder name each opened song's provider told, by the address the list shows for the song. */
    val folderNames: Map<String, String> = emptyMap(),
)

/**
 * What:     While a visit is showing, stores the volume and playback mode and says it did; otherwise stores
 *           nothing and says so. `Boolean` is true or false.
 * Why:      A visit must leave the saved track, position and folder place as they were, so the usual save must
 *           not run (decision D171).
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function savedSettingsOfVisit(context, controller): boolean
 * ```
 */
internal fun savedSettingsOfVisit(context: Context, controller: PlayerController): Boolean {
    if (controller.visit == null) {
        return false
    }
    SessionStore.saveSettings(context, controller.currentSession())
    return true
}

/**
 * What:     One opening of handed songs. The functions it takes are callbacks without arguments, a track list
 *           callback, and the suspend registration of the songs' levels. `private val` keeps an argument as a field.
 * Why:      The service owns the saved place and the running loads; this class owns the order of the steps, so
 *           that order is tested without a service.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class OutsideOpening { constructor(context, controller, leaveOwnFolder, listed, registerLevels) }
 * ```
 */
internal class OutsideOpening(
    private val context: Context,
    private val controller: PlayerController,
    private val leaveOwnFolder: () -> Unit,
    private val listed: (List<Track>) -> Unit,
    private val registerLevels: suspend (List<Track>) -> Unit = {},
) {
    /**
     * What:     Opens the handed addresses; false when none of them is a song, and then nothing changed.
     *           `suspend` marks an async function.
     * Why:      The order matters: the song sounds before its folder is listed, so a large folder does not delay it.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async function open(addresses: Uri[]): Promise<boolean>
     * ```
     */
    suspend fun open(addresses: List<Uri>): Boolean {
        /** The songs, each with the granted folders that hold it. */
        val placed: List<OutsideSong> = withContext(Dispatchers.IO) {
            /** Authorities of this app, which no other app may name. */
            val own: Set<String> = OutsideSongs.ownAuthorities(context)
            /** The addresses that are songs. */
            val songs: List<OutsideSong> =
                addresses.mapNotNull { address -> OutsideSongs.accept(context, address, own) }
            /** The granted folders. */
            val trees: List<Uri> = if (songs.isEmpty()) emptyList() else OutsideSongs.keptTrees(context)
            songs.map { song -> OutsideSongs.place(context, song, trees) }
        }
        if (placed.isEmpty()) {
            return false
        }
        /** The address the engine holds now. */
        val loaded: String? = controller.loadedUriSnapshot()
        /** The rows of the handed songs. */
        val tracks: List<Track> = placed.map { song ->
            Track(uri = loadedAs(context, loaded, song) ?: song.playAddress.toString(), displayPath = song.name)
        }
        /** The address of the song to select. */
        val first: String = tracks.first().uri
        // What:     `all` is `every`.
        // Why:      Songs the list holds already are selected in it, and the list is not replaced before their
        //           folder is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const allListed = !loading && tracks.every(t => indexOf(t.uri) >= 0);
        // ```
        /** Whether the list holds every handed song already. */
        val allListed: Boolean = !controller.uiState.loading &&
            tracks.all { track -> controller.indexOfUri(track.uri) >= 0 }
        leaveOwnFolder()
        MusicFolderMeasuring.levelsGoToPrivateCacheOnly = false
        controller.visit = OutsideVisit(name = controller.visit?.name ?: OPENED_SONGS_NAME)
        /** The person's "Auto-play on select". */
        val autoPlay: Boolean = SessionStore.loadAutoPlayOnSelect(context)
        // Songs of two trees or of none make a virtual folder without asking a provider about a common folder.
        if (OutsideSongs.commonTreeOf(placed) == null) {
            showVirtualFolder(placed = placed, tracks = tracks, autoPlay = autoPlay, first = first)
            return true
        }
        if (!allListed) {
            showAlone(tracks)
        }
        controller.selectOpened(first, autoPlay)
        /** The one real folder of the songs, when there is one. */
        val folder: OutsideFolder? = withContext(Dispatchers.IO) { OutsideSongs.folderOf(context, placed) }
        if (folder == null) {
            if (allListed) {
                showAlone(tracks)
            }
            withoutARealFolder(placed = placed, tracks = tracks)
            return true
        }
        controller.visit = OutsideVisit(name = folder.name, folder = folder)
        if (allListed && folder.key == controller.listedFolder()) {
            Log.i(TAG, "the folder of the opened songs is open already: ${folder.key}")
            return true
        }
        showFolder(folder, tracks)
        return true
    }

    /**
     * What:     Opens songs that lie in no one given folder as the virtual folder named "Opened songs", with the
     *           folder names providers told for repeated names, and levels in the private cache only.
     * Why:      The virtual folder is one page and one list; nothing is written into any song's folder.
     */
    private suspend fun showVirtualFolder(
        placed: List<OutsideSong>,
        tracks: List<Track>,
        autoPlay: Boolean,
        first: String,
    ) {
        // The given-folder level rules do not apply while a virtual folder shows.
        MusicFolderMeasuring.levelsGoToPrivateCacheOnly = true
        /** The songs with the folder names their providers told for repeated names. */
        val named: List<OutsideSong> = withContext(Dispatchers.IO) { OutsideSongs.withFolderNames(context, placed) }
        /** Folder names the providers told, by the shown address of each song. */
        val folderNames: Map<String, String> = folderNamesOf(named, tracks)
        rememberOpenedNames(songs = named, tracks = tracks)
        registerLevels(tracks)
        showAlone(tracks)
        controller.visit = OutsideVisit(
            name = OPENED_SONGS_NAME,
            folder = null,
            opened = named,
            folderNames = folderNames,
        )
        controller.selectOpened(first, autoPlay)
        Log.i(TAG, "${tracks.size} opened songs lie in no one given folder; the virtual folder shows them")
    }

    /**
     * What:     Makes the handed songs the whole list.
     * Why:      They sound and can be chosen while their folder is listed, and stay so when they have none. All stand
     *           in one folder: songs without a folder are listed on a page per first letter, and playing stays on
     *           a page, so the second of two shared songs would never start (seen on the emulator).
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function showAlone(tracks: Track[]): void
     * ```
     */
    private fun showAlone(tracks: List<Track>) {
        controller.listsFolder(null)
        /** The songs under the one folder they are listed in. */
        val inOneFolder: List<Track> = tracks.map { track ->
            track.copy(displayPath = "$OPENED_SONGS_NAME/${track.displayPath.replace('/', '_')}")
        }
        // The folder all of them lie in would be left out of an ordinary build, and letter pages would return.
        controller.openBuilt(buildLibrary(inOneFolder, keepFolders = true), feedSearch = true)
    }

    /**
     * What:     What happens to songs that cannot be placed in one real folder: songs of two granted folders,
     *           or of none. They are shown as the virtual folder named "Opened songs".
     * Why:      The plan's step 10 makes them a virtual folder here.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function withoutARealFolder(placed: OutsideSong[], tracks: Track[]): void
     * ```
     */
    private suspend fun withoutARealFolder(placed: List<OutsideSong>, tracks: List<Track>) {
        MusicFolderMeasuring.levelsGoToPrivateCacheOnly = true
        /** The songs with the folder names their providers told for repeated names. */
        val named: List<OutsideSong> = withContext(Dispatchers.IO) { OutsideSongs.withFolderNames(context, placed) }
        /** Folder names the providers told, by the shown address of each song. */
        val folderNames: Map<String, String> = folderNamesOf(named, tracks)
        rememberOpenedNames(songs = named, tracks = tracks)
        registerLevels(tracks)
        controller.visit = OutsideVisit(
            name = OPENED_SONGS_NAME,
            folder = null,
            opened = named,
            folderNames = folderNames,
        )
        Log.i(TAG, "${tracks.size} opened songs lie in no one given folder; they are listed alone")
    }

    /**
     * What:     Lists the folder and puts it in the place of the songs alone. The playing song is in the
     *           listing, so it goes on.
     * Why:      The person gets the folder of the song, as with a chosen folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async function showFolder(folder: OutsideFolder, opened: Track[]): Promise<void>
     * ```
     */
    private suspend fun showFolder(folder: OutsideFolder, opened: List<Track>) {
        /** The tracks of the folder. */
        val listing: List<Track> = withContext(Dispatchers.IO) { listingOfOutsideFolder(context, folder) }
        if (listing.isEmpty()) {
            Log.w(TAG, "the folder did not list; the opened songs stay alone: ${folder.key}")
            return
        }
        /** Addresses the listing holds. */
        val present: Set<String> = listing.mapTo(HashSet()) { track -> track.uri }
        /** Opened songs the listing lacks, such as a file without a song's extension. */
        val missing: List<Track> = opened.filter { track -> track.uri !in present }
        /** The list to show. */
        val whole: List<Track> = if (missing.isEmpty()) listing else listing + missing
        controller.listsFolder(folder.key)
        controller.openLibrary(whole)
        listed(whole)
        Log.i(TAG, "the folder of the opened songs holds ${whole.size} tracks: ${folder.key}")
    }

}

/** Remembers each opened song's provider display name under its play address and its shown address. */
private fun rememberOpenedNames(songs: List<OutsideSong>, tracks: List<Track>) {
    for (index in songs.indices) {
        OpenedSongCacheMeta.remember(songs[index].playAddress.toString(), songs[index].name)
        if (index < tracks.size) {
            OpenedSongCacheMeta.remember(tracks[index].uri, songs[index].name)
        }
    }
}

/** Folder names providers told for [songs], keyed by the shown address each song has in [tracks]. */
private fun folderNamesOf(songs: List<OutsideSong>, tracks: List<Track>): Map<String, String> {
    /** Folder names gathered so far by shown address. */
    val names: MutableMap<String, String> = LinkedHashMap()
    for (index in songs.indices) {
        /** Folder name the provider told for this song, or null when it told none. */
        val folder: String? = songs[index].folderName?.takeIf { name -> name.isNotBlank() }
        if (folder != null && index < tracks.size) {
            names[tracks[index].uri] = folder
        }
    }
    return names
}

/**
 * What:     The address the loaded track already has, when it names the same document as this song; else
 *           null. `takeIf` keeps a value only when the test holds.
 * Why:      The current song opened again must go on, under whatever address the list knows it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function loadedAs(context, loaded: string | null, song: OutsideSong): string | null
 * ```
 */
internal fun loadedAs(context: Context, loaded: String?, song: OutsideSong): String? = loaded?.takeIf { held ->
    /** The loaded address, parsed. */
    val address: Uri = Uri.parse(held)
    song.documentId != null &&
        address.authority == song.playAddress.authority &&
        DocumentsContract.isDocumentUri(context, address) &&
        DocumentsContract.getDocumentId(address) == song.documentId
}

/**
 * What:     The tracks of a folder. For the chosen folder itself the list it keeps is read, which is far
 *           quicker than listing it; any other folder is listed. `await()` waits for a value being read.
 * Why:      A chosen folder can hold very many songs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function listingOf(folder: OutsideFolder): Promise<Track[]>
 * ```
 */
internal suspend fun listingOfOutsideFolder(context: Context, folder: OutsideFolder): List<Track> {
    /** Whether the folder is the granted tree itself. */
    val isRoot: Boolean = folder.documentId == DocumentsContract.getTreeDocumentId(folder.tree)
    if (isRoot && folder.tree == LibraryRoot.rememberedRoot(context)) {
        /** The list the folder keeps of itself. */
        val kept: List<Pair<String, String>> = MusicFolderProcessOwner.fileListOf(context, folder.tree).await()
        if (kept.isNotEmpty()) {
            return rowsOfFileList(kept, facts = emptyMap(), unit = "")
        }
    }
    return walkOfOutsideFolder(context, folder).tracks
}

/**
 * What:     Lists a visited folder. `runCatching { ... }.getOrElse { e -> ... }` is `try`/`catch` written as a
 *           value; a cancellation is thrown on.
 * Why:      A provider can refuse or fail; the answer is then an incomplete listing, never a crash.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function walkOfOutsideFolder(context, folder: OutsideFolder): Promise<FolderWalkResult>
 * ```
 */
internal suspend fun walkOfOutsideFolder(context: Context, folder: OutsideFolder): FolderWalkResult = runCatching {
    SafTreeSource.query(context.contentResolver, folder.tree, startDocumentId = folder.documentId)
}.getOrElse { failure ->
    if (failure is CancellationException) {
        throw failure
    }
    Log.w(TAG, "the visited folder did not list: ${folder.key}", failure)
    FolderWalkResult(tracks = emptyList(), files = emptyList(), complete = false)
}

/** Remembers the provider metadata of [tracks] and registers their views, so their levels go to the private cache. */
internal suspend fun registerOpenedLevels(context: Context, tracks: List<Track>) {
    withContext(Dispatchers.IO) {
        for (track in tracks) {
            TrackFingerprint.metaOf(context, Uri.parse(track.uri))
        }
    }
    TruePeakGain.registerViews(context, tracks)
}

/**
 * What:     Asks each opened song whether it is still there and shows those that answered present, keeping the
 *           playing one when it is among them. A provider that does not answer drops nothing.
 * Why:      A rescan refreshes the virtual folder without a folder walk, and asks one question per song.
 */
internal suspend fun refreshOpenedSongs(
    context: Context,
    controller: PlayerController,
    visit: OutsideVisit,
): Boolean {
    /** The library as the asking begins: what leaves it meanwhile stays gone. */
    val since: LibraryAsItWas = controller.libraryNow()
    /** The address the engine holds now. */
    val loaded: String? = controller.loadedUriSnapshot()
    /** Opened songs that still answer, or that their provider did not answer about. */
    val present: List<OutsideSong> = withContext(Dispatchers.IO) {
        visit.opened.filter { song -> OutsideSongs.stillThere(context, song.playAddress) }
    }
    /** The rows of the songs that stay. */
    val tracks: List<Track> = present.map { song ->
        Track(
            uri = loadedAs(context, loaded, song) ?: song.playAddress.toString(),
            displayPath = "$OPENED_SONGS_NAME/${song.name.replace('/', '_')}",
        )
    }
    rememberOpenedNames(songs = present, tracks = tracks)
    controller.visit = visit.copy(folderNames = folderNamesOf(present, tracks))
    controller.reconcileFromScan(tracks, since = since, keepFolders = true)
    Log.i(TAG, "the opened songs were asked again: ${tracks.size} of ${visit.opened.size} remain")
    return true
}

/**
 * What:     Brings the list of a visit up to date with its folder, and says whether a visit is showing. Without
 *           a visit it does nothing and answers false. A visit of songs in no one folder asks each known song
 *           whether it is still there.
 * Why:      A rescan, and the reload after a trash, would otherwise put the person's own folder in the place of
 *           the opened songs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function relistVisit(context, controller): Promise<boolean>
 * ```
 */
internal suspend fun relistVisit(
    context: Context,
    controller: PlayerController,
    registerLevels: suspend (List<Track>) -> Unit = { tracks -> registerOpenedLevels(context, tracks) },
): Boolean {
    /** The visit that is showing. */
    val visit: OutsideVisit = controller.visit ?: return false
    /** Its real folder, when it has one. */
    val folder: OutsideFolder? = visit.folder
    if (folder == null) {
        MusicFolderMeasuring.levelsGoToPrivateCacheOnly = true
        return refreshOpenedSongs(context = context, controller = controller, visit = visit)
    }
    /** The library as the listing begins: what leaves it while the listing is read stays gone. */
    val since: LibraryAsItWas = controller.libraryNow()
    /** The folder's songs now. */
    val walk: FolderWalkResult = withContext(Dispatchers.IO) { walkOfOutsideFolder(context, folder) }
    if (walk.complete || walk.tracks.isNotEmpty()) {
        // The default registers the tracks with the native level store, which a test on the build computer has not.
        registerLevels(walk.tracks)
        controller.reconcileFromScan(walk.tracks, since = since)
    }
    return true
}
