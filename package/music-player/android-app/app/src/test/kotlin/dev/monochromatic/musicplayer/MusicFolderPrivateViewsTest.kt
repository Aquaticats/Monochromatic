// Cases of the private views of a folder that does not take writing: its rows are read again once they stand.

// What:     `package` is the namespace of the app's own classes.
// Why:      the views are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives the grants and preferences.
// Why:      the chosen folder is read through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Intent` holds the permission flags.
// Why:      a folder counts only with a persisted grant.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the browser's permission flags
// ```
import android.content.Intent

// What:     `Uri` is a parsed address.
// Why:      the folder is named by one.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `ApplicationProvider` hands out the test's application.
// Why:      the case needs a context.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the test harness provides the app
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `After` marks what runs after each case.
// Why:      the process owner is put back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from "test";
// ```
import org.junit.After

// What:     `assertEquals` compares expected and actual.
// Why:      the case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `Test` marks a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `RunWith` picks what runs the class.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs cases on Android classes without a device.
// Why:      `Uri` and `Context` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** Pins what happens to the rows of a folder whose first write fails after they were listed. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderPrivateViewsTest {
    private val context: Context = ApplicationProvider.getApplicationContext()
    private val tree: Uri = Uri.parse("content://dev.probe.files.docs/tree/nocreate")
    private val track: Track = Track(uri = "content://dev.probe.files.docs/tree/nocreate/document/a", displayPath = "a.flac")
    private val registered: MutableList<List<Track>> = mutableListOf()
    private val original: suspend (Context, List<Track>) -> Unit = MusicFolderPrivateViews.registerViews

    @After
    fun putBack() {
        MusicFolderPrivateViews.registerViews = original
        MusicFolderProcessOwner.replaceForTests(null)
        LibraryRoot.clear(context)
        MeasureInvalidation.take()
    }

    /** After a restart the rows are read before the write is refused; the peaks are only there once registered. */
    @Test(timeout = 10_000L)
    fun rowsAreReadAgainOnceTheViewsOfARefusingFolderStand() {
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        // `later` runs callbacks at once, so the case needs no other thread.
        val known = MusicFolderKnownLevels(later = { action -> action() })
        val owner = MusicFolderOwner(
            facadeFor = { _ -> throw IllegalStateException("no folder is opened in this case") },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
            known = known,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderPrivateViews.registerViews = { app, tracks ->
            MusicFolderPrivateViews.unlessHeld(app, tracks) { registered.add(tracks) }
        }
        known.becamePrivate = { MusicFolderPrivateViews.register(context) }
        known.switched(tree.toString())
        MeasureInvalidation.take()
        // The launch's registration, held back while the folder's answer is out.
        MusicFolderPrivateViews.unlessHeld(context, listOf(track)) { registered.add(listOf(track)) }
        assertEquals(emptyList<List<Track>>(), registered)
        known.answered(tree.toString(), emptyMap(), emptyList(), looked = true, failed = true, worked = false)
        assertEquals(listOf(listOf(track)), registered)
        assertEquals(setOf(track.uri), MeasureInvalidation.take())
    }
}
