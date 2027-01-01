package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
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
        assumeTrue("the loaded files of a process are read on Linux", MAPPED_FILES.exists())
        loadPlayerLibrary()
        /** Copies this process holds after the first load in this class loader. */
        val afterFirst = loadedCopies()
        assertTrue("the first call loads a copy", afterFirst.isNotEmpty())
        repeat(10) { loadPlayerLibrary() }
        assertEquals("loadPlayerLibrary() must not load another library copy", afterFirst, loadedCopies())
    }

    /**
     * Paths of the loader's copies this process has loaded.
     * The folder of the copies is shared with the other test processes, which add their own at any moment,
     * so what this process holds is asked and not the folder.
     */
    private fun loadedCopies(): Set<String> = MAPPED_FILES.readLines()
        .map { line -> line.substringAfter('/', "") }
        .filter { path -> path.substringAfterLast('/').startsWith("heading-") }
        .toSet()

    private companion object {
        /** What the system says this process has loaded, one line for each part of a file. */
        val MAPPED_FILES: File = File("/proc/self/maps")
    }
}
