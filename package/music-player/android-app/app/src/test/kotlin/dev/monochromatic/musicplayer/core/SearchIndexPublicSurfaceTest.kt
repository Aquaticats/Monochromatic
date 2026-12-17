// The index exposes no heap estimate: an estimate that ignored its reference arrays,
// folder table and top cache reported a smaller footprint than the index held.

package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertFalse
import org.junit.Test

/** Guards that SearchIndex exposes no misleading heapBytes estimate. */
class SearchIndexPublicSurfaceTest {
    /** The index exposes no heapBytes method on the host JVM class. */
    @Test
    fun indexExposesNoHeapEstimate() {
        assertFalse(
            "SearchIndex must not expose heapBytes",
            SearchIndex::class.java.declaredMethods.any { method -> method.name == "heapBytes" },
        )
    }
}
