package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import java.io.File

/**
 * Guards that repeated `loadPlayerLibrary()` calls keep one library copy per class loader.
 *
 * Each extra copy is loaded into the JVM, so a later native method can link into a copy whose generated
 * scaffolding was never initialized and fail with `Scaffolding not initialized`.
 */
@RunWith(RobolectricTestRunner::class)
class PlayerLibraryLoadsOneCopyTest {
    @Test(timeout = 30_000)
    fun repeatedCallsLoadNoExtraCopy() {
        /** Path of the host artifact Gradle built; set for the host test task. */
        val host = System.getProperty("musicplayer.test.headingLibrary")
        assertNotNull("musicplayer.test.headingLibrary must be set for host tests", host)
        /** Folder holding the host artifact and the loader's copies. */
        val folder = File(host!!).parentFile
        loadPlayerLibrary()
        /** Copies present after the first load in this class loader. */
        val afterFirst = copyCount(folder)
        for (attempt in 0 until 10) {
            loadPlayerLibrary()
        }
        assertEquals("loadPlayerLibrary() must not create another library copy", afterFirst, copyCount(folder))
    }

    /** Counts the loader's copies of the host library in a folder. */
    private fun copyCount(folder: File): Int {
        /** Names matching the loader's copy prefix. */
        val names = folder.list() ?: return 0
        return names.count { name -> name.startsWith("heading-") }
    }
}
