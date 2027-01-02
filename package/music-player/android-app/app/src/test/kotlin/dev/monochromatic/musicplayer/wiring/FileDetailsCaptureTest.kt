// Temporary pictures of the File details card over the dimmed song list, for the old and new drawings side by side.
// Skipped unless MUSIC_PLAYER_FILE_DETAILS_CAPTURE_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.graphics.Bitmap
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.OpenableColumns

import android.graphics.Canvas
import android.view.View
import android.view.ViewConfiguration
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.printToString
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PrivateCacheCalls
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.ByteArrayOutputStream
import java.io.File
import org.junit.After
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Authority of the invented provider that serves the one song. */
private const val CAPTURE_AUTHORITY: String = "invented.capture.file.details"

/** Folder name of the invented songs, drawn in the list and in the card. */
private const val CAPTURE_FOLDER: String = "Lantern Harbour"

/** File name of the invented song whose card is drawn. */
private const val CAPTURE_FILE: String = "Bright Tide.flac"

/** Displayed title of the invented song, the title the file's own comments name. */
private const val CAPTURE_TITLE: String = "Bright Tide"

/** Modification time the provider reports, in milliseconds. */
private const val CAPTURE_MODIFIED_MS: Long = 1_710_690_000_000L

/** Zero bytes of padding block that give the invented file a plain size. */
private const val CAPTURE_PADDING_BYTES: Int = 130_000

/** Other invented file names in the same folder, standing in the dimmed list. */
private val OTHER_FILES: List<String> = listOf(
    "Cold Water.flac",
    "Five Bells.flac",
    "Gull Cry.flac",
    "Harbour Lights.flac",
    "Low Tide.flac",
    "North Pier.flac",
)

/** Provider that answers size and modification queries in the projection's own column order, and opens the file. */
internal class CaptureProvider : ContentProvider() {
    /** File the open returns a descriptor of, when set. */
    var targetFile: File? = null

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val columns: List<String> = projection?.toList()
            ?: listOf(OpenableColumns.SIZE, DocumentsContract.Document.COLUMN_LAST_MODIFIED)
        val cursor = MatrixCursor(columns.toTypedArray())
        cursor.addRow(columns.map { column ->
            when (column) {
                OpenableColumns.SIZE -> targetFile?.length()
                DocumentsContract.Document.COLUMN_LAST_MODIFIED -> CAPTURE_MODIFIED_MS
                else -> null
            }
        })
        return cursor
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        val file: File = targetFile ?: return null
        return ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Writes one full-window picture of the song list with the File details card open over it. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FileDetailsCaptureTest {
    /** Activity rule that hosts the real player and its dialog window. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine; nothing is played. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Application context of the run. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Provider that opens the invented FLAC file for the inspected song. */
    private val provider: CaptureProvider = Robolectric.setupContentProvider(
        CaptureProvider::class.java,
        CAPTURE_AUTHORITY,
    )

    /** Invented songs of the one folder, the inspected song first. */
    private val songs: List<Track> = (listOf(CAPTURE_FILE) + OTHER_FILES).mapIndexed { index, name ->
        val encoded: String = name.replace(" ", "%20")
        Track(
            uri = "content://$CAPTURE_AUTHORITY/tree/Lantern%20Harbour/document/$index-$encoded",
            displayPath = "$CAPTURE_FOLDER/$name",
        )
    }

    /** Sets up the library loader and serves the invented FLAC bytes. */
    @Before
    fun setUp() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        RuntimeEnvironment.setFontScale(1f)
        NotificationQuestion.answered()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$tf(mi(len), m:ss)\$ \$mi(peak)\$")
        val file = File(context.cacheDir, "file-details-capture.bin")
        writeInventedFlac(file)
        provider.targetFile = file
        LimitedProviderCalls.limitMs = 30_000L
        PrivateCacheCalls.peekOne = { _, _ -> null }
        PrivateCacheCalls.peekPage = { _, request -> FloatArray(request.names.size * 3 + 1) { Float.NaN } }
        PrivateCacheCalls.warm = { _, _, _ -> 0f }
        PrivateCacheCalls.store = { _, _, _, _ -> }
        PrivateCacheCalls.giveWayOnThisThread = { }
    }

    /** Releases the provider gate and the borrowed library loader. */
    @After
    fun tearDown() {
        provider.targetFile = null
        LimitedProviderCalls.resetForTests()
        PrivateCacheCalls.resetForTests()
        RuntimeEnvironment.setFontScale(1f)
    }

    /** Writes a minimal invented FLAC file whose comments name the song, its album and its singer. */
    private fun writeInventedFlac(target: File) {
        val out = ByteArrayOutputStream()
        out.write("fLaC".toByteArray(Charsets.US_ASCII))
        out.write(byteArrayOf(0x10, 0x00, 0x10, 0x00))
        val packed: Long = (48_000L shl 44) or (1L shl 41) or (15L shl 36) or 96_000L
        for (shift in 56 downTo 0 step 8) {
            out.write(((packed ushr shift) and 0xFFL).toInt())
        }
        out.write(ByteArray(16))
        val comments = listOf(
            "TITLE=Bright Tide",
            "ARTIST=Quiet Harbour Singers",
            "ALBUMARTIST=Quiet Harbour Singers",
            "ALBUM=Lantern Harbour",
            "DATE=2026",
            "TRACKNUMBER=01",
            "GENRE=Invented Sea Songs",
            "COMPOSER=Quiet Harbour Singers",
            "ENCODER=Invented encoder for this picture",
        )
        val payload = ByteArrayOutputStream()
        val vendor = "invented".toByteArray(Charsets.UTF_8)
        payload.writeLittleEndianInt(vendor.size)
        payload.write(vendor)
        payload.writeLittleEndianInt(comments.size)
        for (comment in comments) {
            val bytes = comment.toByteArray(Charsets.UTF_8)
            payload.writeLittleEndianInt(bytes.size)
            payload.write(bytes)
        }
        val payloadBytes: ByteArray = payload.toByteArray()
        out.writeBlockHeader(kind = 4, last = false, length = payloadBytes.size)
        out.write(payloadBytes)
        out.writeBlockHeader(kind = 1, last = true, length = CAPTURE_PADDING_BYTES)
        out.write(ByteArray(CAPTURE_PADDING_BYTES))
        val frame = byteArrayOf(0xFF.toByte(), 0xF8.toByte(), 0xCA.toByte(), 0x18, 0x00)
        var crc: Int = 0
        for (byte in frame) {
            crc = crc xor (byte.toInt() and 0xFF)
            repeat(times = 8) {
                crc = if ((crc and 0x80) != 0) ((crc shl 1) xor 0x07) and 0xFF else (crc shl 1) and 0xFF
            }
        }
        out.write(frame)
        out.write(crc)
        out.write(ByteArray(6))
        target.writeBytes(out.toByteArray())
    }

    /** Writes one metadata block header: kind with the last-block flag, then the 24-bit big-endian length. */
    private fun ByteArrayOutputStream.writeBlockHeader(kind: Int, last: Boolean, length: Int) {
        write(if (last) kind or 0x80 else kind)
        write((length ushr 16) and 0xFF)
        write((length ushr 8) and 0xFF)
        write(length and 0xFF)
    }

    /** Writes [value] as the little-endian length a Vorbis comment header carries. */
    private fun ByteArrayOutputStream.writeLittleEndianInt(value: Int) {
        write(value and 0xFF)
        write((value ushr 8) and 0xFF)
        write((value ushr 16) and 0xFF)
        write((value ushr 24) and 0xFF)
    }

    /** Draws every window view the app opened, in stacking order, onto one device-sized bitmap. */
    private fun wholeWindowBitmap(): Bitmap {
        val wmgClass = Class.forName("android.view.WindowManagerGlobal")
        val wmg = wmgClass.getMethod("getInstance").invoke(null)
        val viewsField = wmgClass.getDeclaredField("mViews").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val views = viewsField.get(wmg) as List<View>
        val metrics = context.resources.displayMetrics
        val widthPx = metrics.widthPixels.takeIf { it > 0 } ?: views.maxOf { it.width + it.left }
        val heightPx = metrics.heightPixels.takeIf { it > 0 } ?: views.maxOf { it.height + it.top }
        val bitmap = Bitmap.createBitmap(widthPx, heightPx, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val report = StringBuilder()
        for (view in views) {
            val params = view.layoutParams as? WindowManager.LayoutParams
            val x = params?.x ?: view.left
            val y = params?.y ?: view.top
            report.append("view ${view.javaClass.name} ${view.width}x${view.height} at $x,$y\n")
            if (view.width > 0 && view.height > 0) {
                canvas.save()
                canvas.translate(x.toFloat(), y.toFloat())
                view.draw(canvas)
                canvas.restore()
            }
        }
        println(report.toString())
        return bitmap
    }

    /** First candidate interaction that resolves to a node, trying each finder in turn. */
    private fun firstExisting(candidates: List<SemanticsNodeInteraction>): SemanticsNodeInteraction {
        for (candidate in candidates) {
            try {
                candidate.assertExists()
                return candidate
            } catch (error: AssertionError) {
                // This finder names no node in this drawing; the next one may.
                println("capture finder missed: ${error.message}")
            }
        }
        error("no candidate node exists")
    }

    /** Opens the inspected song's menu, chooses File details and waits for the card's Close. */
    private fun openCard() {
        controller.openLibrary(songs)
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        val row = firstExisting(
            listOf(
                composeTestRule.onNode(rowNamed(CAPTURE_TITLE) and hasClickAction()),
                composeTestRule.onNode(hasText(CAPTURE_TITLE, substring = true) and hasClickAction()),
                composeTestRule.onNodeWithText(CAPTURE_TITLE, substring = true, useUnmergedTree = true),
            ),
        )
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
        val detailsRow = firstExisting(
            listOf(
                composeTestRule.onNode(
                    hasContentDescription("File details", substring = true) and hasClickAction(),
                ),
                composeTestRule.onNode(hasText("File details", substring = true) and hasClickAction()),
                composeTestRule.onNodeWithText("File details", substring = true, useUnmergedTree = true),
            ),
        )
        detailsRow.performClick()
        composeTestRule.waitForIdle()
        Thread.sleep(300L)
        composeTestRule.waitForIdle()
        println("CAPTURE-TREE\n" + composeTestRule.onAllNodes(isRoot()).onLast().printToString())
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasText("Close") or hasContentDescription("Close file details"))
                .fetchSemanticsNodes(atLeastOneRootRequired = false).isNotEmpty() &&
                composeTestRule.onAllNodes(hasText("Quiet Harbour Singers", substring = true))
                    .fetchSemanticsNodes(atLeastOneRootRequired = false).isNotEmpty()
        }
        repeat(times = 5) {
            composeTestRule.mainClock.advanceTimeByFrame()
            Thread.sleep(20L)
            composeTestRule.waitForIdle()
        }
    }

    /** Opens the card and writes the whole window to `name.png` in the folder the environment names. */
    private fun shoot(name: String) {
        val folder: String = System.getenv("MUSIC_PLAYER_FILE_DETAILS_CAPTURE_SHOTS").orEmpty()
        assumeTrue("MUSIC_PLAYER_FILE_DETAILS_CAPTURE_SHOTS is not set", folder.isNotEmpty())
        openCard()
        val into = File(folder).apply { mkdirs() }
        val bitmap = wholeWindowBitmap()
        println("CAPTURE $name bitmap=${bitmap.width}x${bitmap.height}")
        File(into, "$name.png").outputStream().use { out ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Light picture at 100 percent text on the 411 dp cover at density two. */
    @Test
    @Config(qualifiers = "w411dp-h891dp-xhdpi")
    fun light100() = shoot("file-details-light-100")

    /** Dark picture at 100 percent text on the 411 dp cover at density two. */
    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun dark100() = shoot("file-details-dark-100")
}
