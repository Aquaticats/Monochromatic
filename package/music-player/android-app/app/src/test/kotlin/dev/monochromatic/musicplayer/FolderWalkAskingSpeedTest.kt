// Asking several folders at once walks a folder whose provider answers many calls at once faster than one asker.

package dev.monochromatic.musicplayer

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Folders in the timed tree. */
private const val SPEED_FOLDERS: Int = 400

/** Answer time of each folder query, in milliseconds. */
private const val SPEED_DELAY_MS: Long = 5L

/** Rounds old and new take in turns; the median ratio decides. */
private const val SPEED_ROUNDS: Int = 3

/** Most times one asker's time four askers may take on a provider that answers many calls at once. */
private const val MOST_TIME_RATIO: Double = 0.75

/** Pinches the folder walk's speed gain from asking four folders at once. */
@RunWith(RobolectricTestRunner::class)
class FolderWalkAskingSpeedTest {
    /** Application whose resolver reaches the invented provider. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Provider answering after a fixed delay, many calls at once. */
    private lateinit var provider: MeasurementWalkProvider

    /** Tree URI of the invented folder. */
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri(MEASURE_AUTHORITY, ROOT_ID)

    /** Registers the provider with a flat tree of many folders. */
    @Before
    fun setUp() {
        provider = Robolectric.setupContentProvider(MeasurementWalkProvider::class.java, MEASURE_AUTHORITY)
        provider.answers = answersOf(InventedTree(folders = SPEED_FOLDERS, deep = false))
        provider.delayMs = SPEED_DELAY_MS
        provider.service = ProviderService.CONCURRENT
        SongFilesOnTheDrive.isOpen = false
    }

    /** Times one whole walk with [askers] fixed and checks it found every folder's song. */
    private fun timedWalk(askers: Int): Long {
        provider.resetForWalk(emptySet())
        /** When the walk began. */
        val started: Long = System.nanoTime()
        /** Result of the walk. */
        val result: FolderWalkResult = runBlocking {
            SafTreeSource.queryWithAskers(
                resolver = context.contentResolver,
                treeUri = treeUri,
                askers = askers,
            )
        }
        /** How long the walk took, in nanoseconds. */
        val took: Long = System.nanoTime() - started
        assertEquals(SPEED_FOLDERS, result.tracks.size)
        return took
    }

    /** Four askers walk the invented folder faster than one asker when the provider serves many calls at once. */
    @Test(timeout = 120_000L)
    fun fourAskersWalkFasterThanOne() {
        /** One asker's times, one per round. */
        val oldNanos: MutableList<Long> = mutableListOf()
        /** Four askers' times, one per round. */
        val newNanos: MutableList<Long> = mutableListOf()
        for (round in 1..SPEED_ROUNDS) {
            if (round % 2 == 1) {
                oldNanos.add(timedWalk(askers = 1))
                newNanos.add(timedWalk(askers = 4))
            } else {
                newNanos.add(timedWalk(askers = 4))
                oldNanos.add(timedWalk(askers = 1))
            }
        }
        /** New to old time ratio in each round. */
        val ratios: List<Double> = oldNanos.indices.map { index -> newNanos[index].toDouble() / oldNanos[index] }
        /** Median of the round ratios. */
        val ratio: Double = ratios.sorted()[ratios.size / 2]
        println(
            "walk $SPEED_FOLDERS folders at ${SPEED_DELAY_MS}ms: one asker $oldNanos ns, four $newNanos ns, " +
                "median ratio $ratio, range ${ratios.minOrNull()} to ${ratios.maxOrNull()}",
        )
        assertTrue("four askers took $ratio times one asker's time: $ratios", ratio < MOST_TIME_RATIO)
    }
}
