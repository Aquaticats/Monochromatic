package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** D112: a one-character cache entry advances when a library append adds no word to its bucket. */
class SearchIndexTopTest {
    /** An append outside a cached unit's bucket must still let the warm-up pass finish that unit. */
    @Test
    fun warmingAnUnchangedBucketAdvancesItsCoverageToTheCurrentTrackCount() {
        val index = SearchIndex()
        index.appendPaths(listOf("Alpha/afile.flac"), listOf("u1"))
        index.search("a")
        index.appendPaths(listOf("Zulu/zfile.flac"), listOf("u2"))
        assertTrue("the cached unit is behind after an append outside its bucket", 'a' in index.unitsBehind())
        index.warm('a')
        assertFalse("warming an unchanged bucket must advance through", 'a' in index.unitsBehind())
    }
}
