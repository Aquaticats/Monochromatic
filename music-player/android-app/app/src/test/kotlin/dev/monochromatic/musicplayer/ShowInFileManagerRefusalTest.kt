// Show in file manager says why it cannot show a folder, by where the track comes from.
package dev.monochromatic.musicplayer

import android.app.Application
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackActionFailure
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class ShowInFileManagerRefusalTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private fun refusalFor(uri: String): TrackActionFailure = assertThrows(TrackActionException::class.java) {
        showInFileManager(context = app, track = Track(uri = uri, displayPath = "Alpha/Song.mp3"))
    }.failure

    @Test
    fun aTrackOfTheMediaLibraryIsToldToChooseItsFolder() {
        assertEquals(TrackActionFailure.FILE_MANAGER_NO_FOLDER, refusalFor("content://media/external/audio/media/1"))
    }

    @Test
    fun aTrackOfAnotherProviderIsToldItsFolderCannotBeShown() {
        assertEquals(
            TrackActionFailure.FILE_MANAGER_OTHER_PROVIDER,
            refusalFor("content://test.other.documents/tree/music/document/a"),
        )
    }
}
