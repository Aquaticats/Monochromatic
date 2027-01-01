// An invented listing of the media index, and one scan of it run as the service runs a scan, for the tests of the two
// sources that read the media index.

package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.database.AbstractCursor
import android.database.Cursor
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.robolectric.Robolectric
import org.robolectric.Shadows.shadowOf

/** Songs in each invented folder. */
internal const val LISTED_PER_FOLDER: Int = 1_000

/** Whole-second modification time of the first invented song; each later one is a second newer. */
internal const val LISTED_FIRST_SECOND: Long = 1_700_000_000L

/** Appends [value] in decimal with at least [width] digits, padded with zeroes on the left. */
private fun appendNumber(builder: StringBuilder, value: Int, width: Int) {
    /** Decimal digits of [value]. */
    val digits: String = value.toString()
    repeat(width - digits.length) { builder.append('0') }
    builder.append(digits)
}

/** Folder of an invented song, below the storage root, with the slash the media index ends it with. */
internal fun listedFolderOf(song: Int): String {
    /** Folder being built without a format string's temporary objects. */
    val folder = StringBuilder("Music/Album ")
    folder.append(song / LISTED_PER_FOLDER)
    folder.append('/')
    return folder.toString()
}

/** File name of an invented song. */
internal fun listedNameOf(song: Int): String {
    /** Name being built without a format string's temporary objects. */
    val name = StringBuilder()
    appendNumber(name, song % LISTED_PER_FOLDER, 2)
    name.append(" - A Track Title ")
    appendNumber(name, song, 7)
    name.append(".flac")
    return name.toString()
}

/** Byte size of an invented song. */
internal fun listedSizeOf(song: Int): Long = 1_000L + song

/** Values of one invented row, by the column names either media index query asks for. */
private fun listedValue(column: String, row: Int, song: Int, volume: String): Any? = when (column) {
    MediaStore.Audio.Media._ID -> row.toLong()
    MediaStore.Audio.Media.DISPLAY_NAME -> listedNameOf(song)
    MediaStore.Audio.Media.SIZE -> listedSizeOf(song)
    MediaStore.Audio.Media.DATE_MODIFIED -> LISTED_FIRST_SECOND + song
    MediaStore.Audio.Media.RELATIVE_PATH -> listedFolderOf(song)
    MediaStore.MediaColumns.VOLUME_NAME -> volume
    else -> 0
}

/** A cursor that makes each invented row's values as the reading asks for them, holding no row objects. */
private class ListedCursor(
    /** Column names the query asked for. */
    private val columns: List<String>,
    /** Song numbers of the rows. */
    private val songs: IntArray,
    /** Volume of the row at an index. */
    private val volumeOf: (Int) -> String,
) : AbstractCursor() {
    /** Column names as an array, for [getColumnNames]. */
    private val names: Array<String> = columns.toTypedArray()

    /** Field type of each column. */
    private val types: IntArray = IntArray(columns.size) { at ->
        when (columns[at]) {
            MediaStore.Audio.Media._ID, MediaStore.Audio.Media.SIZE, MediaStore.Audio.Media.DATE_MODIFIED ->
                Cursor.FIELD_TYPE_INTEGER
            else -> Cursor.FIELD_TYPE_STRING
        }
    }

    /** Value of [column] at the current row. */
    private fun value(column: Int): Any? =
        listedValue(names[column], position, songs[position], volumeOf(position))

    override fun getCount(): Int = songs.size

    override fun getColumnNames(): Array<String> = names

    override fun getType(column: Int): Int = types[column]

    override fun getString(column: Int): String = value(column)?.toString() ?: ""

    override fun getShort(column: Int): Short = numberIn(column).toInt().toShort()

    override fun getInt(column: Int): Int = numberIn(column).toInt()

    override fun getLong(column: Int): Long = numberIn(column).toLong()

    override fun getFloat(column: Int): Float = numberIn(column).toFloat()

    override fun getDouble(column: Int): Double = numberIn(column).toDouble()

    /** Value of [column] as a number, reading digits of a text value as a cursor does. */
    private fun numberIn(column: Int): Double {
        /** Raw value of the column. */
        val raw: Any? = value(column)
        return (raw as? Number)?.toDouble() ?: raw?.toString()?.toDouble() ?: 0.0
    }

    override fun isNull(column: Int): Boolean = false
}

/** Returns a cursor of the invented songs [songs] in the asked columns; a row's media ID is its place among them. */
private fun listedCursor(columns: List<String>, songs: Iterable<Int>, volumeOf: (Int) -> String): Cursor {
    /** Song numbers of the rows, without boxing a range. */
    val numbers: IntArray = if (songs is IntRange) {
        IntArray(songs.last - songs.first + 1) { at -> songs.first + at * songs.step }
    } else {
        songs.toList().toIntArray()
    }
    return ListedCursor(columns, numbers, volumeOf)
}

/** Grants the audio permission and installs a media index that answers every query with the invented songs. */
internal fun installListing(songs: Iterable<Int>, volumeOf: (Int) -> String = { "external_primary" }) {
    shadowOf(ApplicationProvider.getApplicationContext<Application>())
        .grantPermissions(Manifest.permission.READ_MEDIA_AUDIO, Manifest.permission.READ_EXTERNAL_STORAGE)
    Robolectric.setupContentProvider(MediaStoreAudioProvider::class.java, MediaStore.AUTHORITY).answer =
        { columns -> listedCursor(columns, songs, volumeOf) }
}

/** The chosen folder the invented songs lie under. */
internal fun listedTree(): Uri =
    DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, "primary:Music")

/** What one scan leaves: the controller, Search, the source's own answer and the finished library's tracks. */
internal class ListedScan(
    /** The controller that shows the library. */
    val controller: PlayerController,
    /** Search, which the scan fed. */
    val search: SearchHost,
    /** What the source answered, which the service holds while the walk behind an index listing runs. */
    var answer: List<Track>?,
    /** The finished library's tracks. */
    var library: List<Track>?,
)

/** Runs [source] through a scan as the service does, on a worker, with the main looper running. */
@OptIn(DelicateCoroutinesApi::class)
internal fun scanListing(
    into: ListedScan? = null,
    source: suspend (suspend (List<Track>) -> Unit) -> List<Track>,
): ListedScan {
    // The same player and search for a second scan, as the app has one of each.
    val search: SearchHost = into?.search ?: SearchHost()
    val controller: PlayerController = into?.controller ?: PlayerController(FakeAudioEngine())
    val answer = arrayOfNulls<List<Track>>(1)
    val scanner = LibraryScanner(controller, search)
    val scanning = GlobalScope.async(Dispatchers.Default) {
        scanner.scan(
            source = { onBatch ->
                val listed: List<Track> = source(onBatch)
                answer[0] = listed
                dev.monochromatic.musicplayer.core.FolderWalkResult(tracks = listed, files = emptyList(), complete = true)
            },
            publish = { built -> controller.reconcileBuilt(built, feedSearch = false) },
        )
    }
    while (!scanning.isCompleted) {
        shadowOf(Looper.getMainLooper()).idle()
        Thread.sleep(5L)
    }
    val library = arrayOfNulls<List<Track>>(1)
    runBlocking { scanning.await() }.use { outcome ->
        controller.openBuilt(outcome.final!!.built, feedSearch = false)
        library[0] = outcome.final.built.tracks
        runBlocking { outcome.complete() }
    }
    return ListedScan(controller, search, answer[0], library[0])
}

/** The whole-device listing, streamed as the launch streams it. */
internal fun scanTheDevice(): ListedScan = scanListing { onBatch ->
    MediaStoreSource.query(ApplicationProvider.getApplicationContext<Application>().contentResolver, onBatch)
}

/** The chosen folder listed from the media index and handed on whole, as the launch and the folder pick do. */
internal fun scanTheIndexedFolder(): ListedScan = scanListing { onBatch ->
    val listed: List<Track> =
        FolderIndexSource.query(ApplicationProvider.getApplicationContext<Application>(), listedTree())!!
    onBatch(listed)
    listed
}
