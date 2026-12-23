// Case of the process-start worker creating the cache service off the main thread, so nothing on the main thread
// waits for the service to exist or for its unlock to begin.

// What:     `package dev.monochromatic.musicplayer` places this test beside `MusicPlayerApplication`, which it drives.
// Why:      the application starts its worker in `onCreate`, which Robolectric provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.content.Context
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Bounded seconds the case waits for the application's worker to reach the cache start. */
private const val START_LIMIT_SECONDS: Long = 5L

// What:     `private class RecordingApplication` overrides the cache start to record the thread it runs on.
// Why:      the real start would load the native cache service on the host JVM, which the test only observes.
//
// In TS you'd write (pseudocode):
// ```ts
// class RecordingApplication extends MusicPlayerApplication {
//   override startCacheService() { record(Thread.currentThread()); latch.countDown(); }
// }
// ```
private class RecordingApplication : MusicPlayerApplication() {
    /** Thread that ran the cache service start, or null before it ran. */
    val startThread: AtomicReference<Thread?> = AtomicReference(null)

    /** Latched when the cache service start runs. */
    val started: CountDownLatch = CountDownLatch(1)

    /** Skips loading the native library on the host JVM. */
    override fun loadNativeBridge() {
    }

    /** Records the thread on which the application asked the cache service to start. */
    override fun startCacheService() {
        startThread.set(Thread.currentThread())
        started.countDown()
    }

    /** Attaches [base] so the warm-up can reach the preference files. */
    fun attach(base: Context) {
        attachBaseContext(base)
    }
}

/** Verifies the process-start cache service creation runs on a worker thread, never on the main thread. */
@RunWith(RobolectricTestRunner::class)
class MusicPlayerApplicationCacheStartTest {
    /** Application context whose start-up files the warm-up reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Process start creates the cache service on the warm-up worker, not on the main thread. */
    @Test(timeout = 10_000L)
    fun creatingTheCacheServiceDoesNotRunOnTheMainThread() {
        /** Application under test with a recording cache start. */
        val app = RecordingApplication()
        app.attach(context)
        app.onCreate()
        assertTrue("the application asked the cache service to start", app.started.await(START_LIMIT_SECONDS, TimeUnit.SECONDS))
        /** Thread that ran the cache service start. */
        val observed: Thread? = app.startThread.get()
        assertNotNull("the cache service start ran", observed)
        assertNotEquals("the cache service start ran on the main thread", Looper.getMainLooper().thread, observed)
    }
}
