// Tests of what is done when Android's volume service interrupts the app before the volume is announced as leaving.

package dev.monochromatic.musicplayer

import android.content.Context
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.storage.StorageManager
import androidx.test.core.app.ApplicationProvider
import java.io.File
import java.time.Duration
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.shadows.StorageVolumeBuilder

/** Mount folder of the card. */
private const val CARD: String = "/storage/CEAD-B0B7"

/** Longest wait for the thread of the watch, far above what it takes. */
private const val THREAD_WAIT_SECONDS: Long = 10L

/** Past the last time a volume that is still mounted is looked for. */
private val PAST_EVERY_LOOK: Duration = Duration.ofSeconds(11)

@RunWith(RobolectricTestRunner::class)
class VolumeServiceInterruptTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    private val storage: StorageManager = context.getSystemService(StorageManager::class.java)

    /** What was done, in order. */
    private val done: MutableList<String> = mutableListOf()

    @Before
    fun listen() {
        LeavingVolumes.resetForTests()
        LeavingVolumes.closeFiles = { folder ->
            done.add("closed $folder")
            0
        }
        LeavingVolumes.add(
            object : LeavingVolumeListener {
                override fun leaving(folder: String) {
                    done.add("leaving $folder")
                }

                override fun returned(folder: String, ejected: Boolean) {
                    done.add("returned $folder ejected=$ejected")
                }
            },
        )
    }

    @After
    fun forget() {
        LeavingVolumes.resetForTests()
    }

    /** Puts a volume into the system's list, in [state]. */
    private fun addVolume(name: String, state: String, primary: Boolean = false) {
        shadowOf(storage).addStorageVolume(
            StorageVolumeBuilder(name, File("/storage/$name"), name, Process.myUserHandle(), state)
                .setFsUuid(name)
                .setIsRemovable(!primary)
                .setIsPrimary(primary)
                .build(),
        )
    }

    /** Runs the interrupt on the main looper, standing in for the watch's thread. */
    private fun interrupt() {
        interrupted(Handler(Looper.getMainLooper()), storage)
    }

    @Test
    fun anInterruptBeforeTheAnnouncementPausesThenClosesTheCardsFiles() {
        addVolume("CEAD-B0B7", Environment.MEDIA_EJECTING)
        interrupt()
        assertEquals(listOf("leaving $CARD", "closed $CARD"), done)
        assertTrue("nothing on the card is opened", LeavingVolumes.isLeaving(CARD))
    }

    @Test
    fun aVolumeThatIsStillThereAfterwardsGoesOn() {
        addVolume("CEAD-B0B7", Environment.MEDIA_MOUNTED)
        interrupt()
        shadowOf(Looper.getMainLooper()).idleFor(PAST_EVERY_LOOK)
        assertEquals("returned $CARD ejected=false", done.last())
        assertFalse(LeavingVolumes.isLeaving(CARD))
    }

    @Test
    fun aVolumeMountedForReadingAloneGoesOnToo() {
        addVolume("CEAD-B0B7", Environment.MEDIA_MOUNTED_READ_ONLY)
        interrupt()
        assertTrue(LeavingVolumes.isLeaving(CARD))
        shadowOf(Looper.getMainLooper()).idleFor(PAST_EVERY_LOOK)
        assertFalse(LeavingVolumes.isLeaving(CARD))
    }

    @Test
    fun thePhonesOwnStorageAndAVolumeThatHasLeftAreNotTaken() {
        addVolume("emulated", Environment.MEDIA_MOUNTED, primary = true)
        addVolume("1234-5678", Environment.MEDIA_UNMOUNTED)
        interrupt()
        assertEquals(emptyList<String>(), done)
    }

    @Test(timeout = 60_000L)
    fun everyInterruptIsHeardUntilNoneWillBeToldAnyMore() {
        val heard = AtomicInteger()
        val asked = AtomicInteger()
        val over = CountDownLatch(1)
        startInterruptWatch(
            heard = { heard.incrementAndGet() },
            take = { true },
            next = {
                val another = asked.incrementAndGet() <= 2
                if (!another) {
                    over.countDown()
                }
                another
            },
        )
        assertTrue(over.await(THREAD_WAIT_SECONDS, TimeUnit.SECONDS))
        assertEquals(2, heard.get())
    }

    @Test
    fun nothingIsAwaitedWhereTheSignalCannotBeTaken() {
        var asked = false
        startInterruptWatch(heard = {}, take = { false }, next = { asked = true; false })
        assertFalse(asked)
    }
}
