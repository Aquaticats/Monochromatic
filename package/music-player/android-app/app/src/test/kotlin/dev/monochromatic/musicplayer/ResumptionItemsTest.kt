// Cases of `startPositionFor`: the one place a resumption answer becomes the media3 item list that a Play request
// plays, with media3's own sentinels for "nothing to resume" (D86 keeps resume always on).

// What:     `package dev.monochromatic.musicplayer` places this test beside `PlatformSessionCallback.kt`, which declares
//           the function.
// Why:      `MediaItem.fromUri` needs Android's `Uri`, so the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import dev.monochromatic.musicplayer.core.Resumption
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `class ResumptionItemsTest` groups the cases of the answer-to-items mapping.
// Why:      media3 plays exactly the list handed back here, so a wrong index or a missing sentinel would either play the
//           wrong entry or report a start position no item has.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("startPositionFor", () => { /* cases */ });
// ```
/** Verifies the item, start index and start position media3 receives for each resumption answer. */
@RunWith(RobolectricTestRunner::class)
@OptIn(UnstableApi::class)
class ResumptionItemsTest {
    /** URI of the saved track every case answers with. */
    private val savedUri: String = "content://invented/beta/3"

    /** A resumed saved track becomes one item at index zero, starting at the saved second in milliseconds. */
    @Test
    fun theSavedTrackBecomesOneItemAtItsSavedSecond() {
        val answer: MediaSession.MediaItemsWithStartPosition =
            startPositionFor(Resumption.Resume(uri = savedUri, positionSecs = 12.25))
        assertEquals(1, answer.mediaItems.size)
        assertEquals(savedUri, answer.mediaItems[0].localConfiguration?.uri?.toString())
        assertEquals(0, answer.startIndex)
        assertEquals(12250L, answer.startPositionMs)
    }

    /** A session that saved nothing answers with no item and media3's "unset" index and position. */
    @Test
    fun nothingSavedAnswersWithNoItem() {
        val answer: MediaSession.MediaItemsWithStartPosition = startPositionFor(Resumption.NothingSaved)
        assertEquals(0, answer.mediaItems.size)
        assertEquals(C.INDEX_UNSET, answer.startIndex)
        assertEquals(C.TIME_UNSET, answer.startPositionMs)
    }

    /** A saved track the library no longer lists answers the same way, so media3 changes nothing. */
    @Test
    fun aGoneSavedTrackAnswersWithNoItem() {
        val answer: MediaSession.MediaItemsWithStartPosition = startPositionFor(Resumption.SavedTrackGone(savedUri))
        assertEquals(0, answer.mediaItems.size)
        assertEquals(C.INDEX_UNSET, answer.startIndex)
        assertEquals(C.TIME_UNSET, answer.startPositionMs)
    }
}
