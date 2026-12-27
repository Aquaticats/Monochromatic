// Which intents name songs, and which intents of other apps the manifest offers the player for (decision D171).
// The actions, types and address forms are those the emulator trial captured from Android's Files app.
// What:     `package` names the folder of code this file belongs to.
// Why:      The test sits beside the code it tests.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the running app.
// Why:      Its package manager reads the built manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// // the process
// ```
import android.app.Application

// What:     Addresses that travel with an intent.
// Why:      Some apps share there.
//
// In TS you'd write (pseudocode):
// ```ts
// string[]
// ```
import android.content.ClipData

// What:     Android's message to open something.
// Why:      The tests build the ones a file manager sends.
//
// In TS you'd write (pseudocode):
// ```ts
// { action, data, extras }
// ```
import android.content.Intent

// What:     What the manifest says of an activity.
// Why:      The launch mode is read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// { launchMode }
// ```
import android.content.pm.ActivityInfo

// What:     A parsed address.
// Why:      Songs are named by addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// URL
// ```
import android.net.Uri

// What:     A keyed record Android saves an activity's state in.
// Why:      A recreated activity is handed one.
//
// In TS you'd write (pseudocode):
// ```ts
// Record<string, unknown>
// ```
import android.os.Bundle


// What:     Gives a test the running app.
// Why:      The manifest is asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// getApp()
// ```
import androidx.test.core.app.ApplicationProvider

// What:     Fails when two values differ.
// Why:      Expected answers are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(a).toEqual(b);
// ```
import org.junit.Assert.assertEquals

// What:     Fails when a value is not null.
// Why:      For what must be absent.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull

// What:     Marks a test.
// Why:      The runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// it("...", () => {});
// ```
import org.junit.Test

// What:     Robolectric runs Android code on the computer that builds.
// Why:      It creates the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.Robolectric


// What:     Names the runner of a test class.
// Why:      Android classes need the Robolectric runner.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.junit.runner.RunWith

// What:     The Robolectric runner.
// Why:      Named in `@RunWith`.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.robolectric.RobolectricTestRunner

// What:     Gives the test a handle on a faked part of Android.
// Why:      The started service is read through it.
//
// In TS you'd write (pseudocode):
// ```ts
// vi.mocked(x)
// ```
import org.robolectric.Shadows


/**
 * What:     A one-song address of Android's storage provider, as captured.
 * Why:      The tests hand it over.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const ONE = "content://…/one.flac";
 * ```
 */
private const val ONE: String =
    "content://com.android.externalstorage.documents/document/primary%3AMusic%2Fprobe%2Fone.flac"

/**
 * What:     A second captured address.
 * Why:      For shares of several.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TWO = "content://…/seven.wav";
 * ```
 */
private const val TWO: String =
    "content://com.android.externalstorage.documents/document/primary%3AMusic%2Fprobe%2Fseven.wav"

/**
 * What:     The tests of intents and of the manifest.
 * Why:      Each rule has a test.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("intents from outside", () => {});
 * ```
 */
@RunWith(RobolectricTestRunner::class)
class OutsideIntentTest {
    /** The running app. */
    private val app: Application = ApplicationProvider.getApplicationContext()

    /** A view names one song. */
    @Test
    fun aViewNamesItsAddress() {
        val view: Intent = Intent(Intent.ACTION_VIEW).setDataAndType(Uri.parse(ONE), "audio/flac")
        assertEquals(listOf(Uri.parse(ONE)), outsideAddresses(view))
    }

    /** A share of several names them in the order given, and a share of one names it. */
    @Test
    fun aShareNamesItsStreams() {
        val several: Intent = Intent(Intent.ACTION_SEND_MULTIPLE).setType("audio/*")
            .putParcelableArrayListExtra(Intent.EXTRA_STREAM, arrayListOf(Uri.parse(TWO), Uri.parse(ONE)))
        assertEquals(listOf(Uri.parse(TWO), Uri.parse(ONE)), outsideAddresses(several))
        val single: Intent = Intent(Intent.ACTION_SEND).setType("audio/flac")
            .putExtra(Intent.EXTRA_STREAM, Uri.parse(ONE))
        assertEquals(listOf(Uri.parse(ONE)), outsideAddresses(single))
        val clipped: Intent = Intent(Intent.ACTION_SEND).setType("audio/flac")
        clipped.clipData = ClipData.newRawUri("songs", Uri.parse(TWO))
        assertEquals(listOf(Uri.parse(TWO)), outsideAddresses(clipped))
    }

    /** A file address, a wrong extra, a replay from recent apps and an ordinary start name nothing. */
    @Test
    fun whatIsNoRequestForSongsNamesNothing() {
        val file: Intent = Intent(Intent.ACTION_VIEW).setData(Uri.parse("file:///data/data/x/files/one.flac"))
        assertEquals(emptyList<Uri>(), outsideAddresses(file))
        val wrong: Intent = Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, "not an address")
        assertEquals(emptyList<Uri>(), outsideAddresses(wrong))
        val replayed: Intent = Intent(Intent.ACTION_VIEW).setData(Uri.parse(ONE))
            .addFlags(Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY)
        assertEquals(emptyList<Uri>(), outsideAddresses(replayed))
        assertEquals(emptyList<Uri>(), outsideAddresses(Intent(Intent.ACTION_MAIN)))
    }

    /** The addresses put down for the service are taken once. */
    @Test
    fun handedAddressesAreTakenOnce() {
        OutsideHandOff.put(listOf(Uri.parse(ONE)))
        assertEquals(listOf(Uri.parse(ONE)), OutsideHandOff.take())
        assertNull(OutsideHandOff.take())
    }

    /** The manifest offers the player for songs, and for nothing else. */
    @Test
    fun thePlayerIsOfferedForSongsOnly() {
        assertEquals(true, offered(view(ONE, "audio/flac")))
        assertEquals(true, offered(view("content://media/external/audio/media/37", "audio/flac")))
        assertEquals(true, offered(view("content://dev.probe.files.docs/document/a%2F~62", "application/ogg")))
        assertEquals(true, offered(view("content://a.docs/document/primary%3AMusic%2Ft.wave", "application/octet-stream")))
        assertEquals(true, offered(view("content://a.docs/document/primary%3AMusic%2Ffilm.webm", "video/webm")))
        assertEquals(true, offered(view("content://a.docs/document/primary%3AMusic%2Ffilm.mkv", "video/x-matroska")))
        assertEquals(true, offered(share(Intent.ACTION_SEND, "video/webm")))
        assertEquals(true, offered(share(Intent.ACTION_SEND_MULTIPLE, "video/x-matroska")))
        assertEquals(true, offered(share(Intent.ACTION_SEND, "audio/x-wav")))
        assertEquals(true, offered(share(Intent.ACTION_SEND_MULTIPLE, "audio/*")))
        assertEquals(false, offered(view("content://a.docs/document/primary%3AMusic%2Fnoext", "application/octet-stream")))
        assertEquals(false, offered(view(ONE, "video/mp4")))
        assertEquals(false, offered(view("file:///sdcard/one.flac", "audio/flac")))
        // A share of songs of which one has no known type is sent as `*/*` (seen in the trial), which Android
        // matches against any filter with a type, so the player is offered for it.
        assertEquals(true, offered(share(Intent.ACTION_SEND_MULTIPLE, "*/*")))
    }

    /** A running player takes the songs: the activity is `singleTask`. */
    @Test
    fun thereIsOnePlayerActivity() {
        val info: ActivityInfo = app.packageManager.getActivityInfo(
            android.content.ComponentName(app, MainActivity::class.java),
            0,
        )
        assertEquals(ActivityInfo.LAUNCH_SINGLE_TASK, info.launchMode)
    }

    /** The activity hands songs on at a start and on a new intent, and not again after being recreated. */
    @Test
    fun theActivityHandsSongsOnOncePerRequest() {
        OutsideHandOff.take()
        val view: Intent = view(ONE, "audio/flac").setClass(app, MainActivity::class.java)
        val first = Robolectric.buildActivity(MainActivity::class.java, view).create()
        assertEquals(listOf(Uri.parse(ONE)), OutsideHandOff.take())
        assertEquals(PlaybackService.ACTION_OPEN_OUTSIDE, Shadows.shadowOf(app).nextStartedService.action)
        first.newIntent(view(TWO, "audio/x-wav"))
        assertEquals(listOf(Uri.parse(TWO)), OutsideHandOff.take())
        Robolectric.buildActivity(MainActivity::class.java, view).create(Bundle())
        assertNull(OutsideHandOff.take())
    }

    /** A view of an address and type. */
    private fun view(address: String, type: String): Intent =
        Intent(Intent.ACTION_VIEW).setDataAndType(Uri.parse(address), type)

    /** A share of a type. */
    private fun share(action: String, type: String): Intent = Intent(action).setType(type)

    /** Whether the manifest offers the main activity for an intent. */
    private fun offered(intent: Intent): Boolean = app.packageManager
        .queryIntentActivities(intent.addCategory(Intent.CATEGORY_DEFAULT).setPackage(app.packageName), 0)
        .any { answer -> answer.activityInfo.name == MainActivity::class.java.name }
}
