// How songs from another app enter the app: which addresses an intent holds, and how they and their read grant
// reach the playback service (decision D171).
// What:     `package` names the folder of code this file belongs to.
// Why:      The app's other files see these names without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `ClipData` is a list of addresses or texts that travels with an intent.
// Why:      A grant covers the addresses in it, one or many.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent
// ```
import android.content.ClipData

// What:     `Context` is the app's handle to the system.
// Why:      The service is started through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent: a bag of platform services
// ```
import android.content.Context

// What:     `Intent` is Android's message that opens an activity or a service.
// Why:      A file manager asks the player to play with one.
//
// In TS you'd write (pseudocode):
// ```ts
// // like an event with a payload
// ```
import android.content.Intent

// What:     `PackageManager.PERMISSION_GRANTED` is the answer "yes" of a permission check.
// Why:      Only an address this app holds a grant for is passed on with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // const PERMISSION_GRANTED = 0
// ```
import android.content.pm.PackageManager

// What:     `Uri` is a parsed address.
// Why:      Songs are named by addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri

// What:     `Process` tells this process's numbers.
// Why:      The grant check is about this app itself.
//
// In TS you'd write (pseudocode):
// ```ts
// // process.pid
// ```
import android.os.Process

// What:     `Log` writes to the device log.
// Why:      A start the system refuses must be traceable.
//
// In TS you'd write (pseudocode):
// ```ts
// // console.warn
// ```
import android.util.Log

// What:     `IntentCompat` reads typed extras the same way on old and new Android.
// Why:      The addresses of a shared song are extras of the intent.
//
// In TS you'd write (pseudocode):
// ```ts
// // no TS equivalent
// ```
import androidx.core.content.IntentCompat

/**
 * What:     A tag for log lines.
 * Why:      Log lines of this file are found by it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TAG = "OutsideIntent";
 * ```
 */
private const val TAG: String = "OutsideIntent"

/**
 * What:     The songs waiting for the playback service of this process. `object` is a single instance.
 *           `@Volatile` is not needed: both sides run on the main thread.
 * Why:      The service is exported, so the addresses must not be read from the intent it receives: any app
 *           could send one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const outsideHandOff = { put(addresses: Uri[]), take(): Uri[] | null };
 * ```
 */
internal object OutsideHandOff {
    /** The addresses put down and not yet taken. */
    private var waiting: List<Uri>? = null

    /** Puts addresses down for the service. */
    fun put(addresses: List<Uri>) {
        waiting = addresses
    }

    /** Gives the waiting addresses, once. `also` runs a block and keeps the value. */
    fun take(): List<Uri>? = waiting.also { waiting = null }
}

/**
 * What:     The `content:` addresses of the songs an intent asks to open, in the order given. `when` is a
 *           `switch` that yields a value; `catch` takes what reading a stranger's extras can throw.
 * Why:      A view names one address, a share one or several. Anything else, an ordinary start among it, names
 *           none. A `file:` address is dropped here: it is never opened, and passing one on would end the app.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function outsideAddresses(intent: Intent): Uri[]
 * ```
 */
internal fun outsideAddresses(intent: Intent): List<Uri> {
    // An intent replayed from the list of recent apps has lost its grant, and the person did not ask again.
    if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) {
        return emptyList()
    }
    /** Every address the intent holds, of any scheme. */
    val named: List<Uri> = runCatching {
        when (intent.action) {
            Intent.ACTION_VIEW -> listOfNotNull(intent.data)
            Intent.ACTION_SEND -> listOfNotNull(
                IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java),
            ).ifEmpty { clipAddresses(intent) }
            Intent.ACTION_SEND_MULTIPLE ->
                IntentCompat.getParcelableArrayListExtra(intent, Intent.EXTRA_STREAM, Uri::class.java)
                    ?.filterNotNull()
                    .orEmpty()
                    .ifEmpty { clipAddresses(intent) }
            else -> emptyList()
        }
    }.getOrElse { malformed ->
        Log.w(TAG, "the intent's addresses could not be read", malformed)
        emptyList()
    }
    return named.filter { address -> address.scheme == "content" }.distinct()
}

/**
 * What:     The addresses in an intent's clip data. `0 until n` counts up to `n - 1`.
 * Why:      Some apps share addresses there and nowhere else.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function clipAddresses(intent: Intent): Uri[]
 * ```
 */
private fun clipAddresses(intent: Intent): List<Uri> {
    /** The addresses as clip data, which is what a grant covers. */
    val clip: ClipData = intent.clipData ?: return emptyList()
    return (0 until clip.itemCount).mapNotNull { at -> clip.getItemAt(at).uri }
}

/**
 * What:     Puts the addresses down and starts the playback service with their read grant. `partition` splits a
 *           list in two by a test.
 * Why:      The service goes on playing after the activity is gone only with a grant of its own. Android
 *           refuses a whole start that passes on an address without a grant, so only granted ones travel with
 *           it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function handToPlaybackService(context: Context, addresses: Uri[]): void
 * ```
 */
internal fun handToPlaybackService(context: Context, addresses: List<Uri>) {
    OutsideHandOff.put(addresses)
    /** The addresses this app holds a read grant for. */
    val granted: List<Uri> = addresses.filter { address ->
        context.checkUriPermission(address, Process.myPid(), Process.myUid(), Intent.FLAG_GRANT_READ_URI_PERMISSION) ==
            PackageManager.PERMISSION_GRANTED
    }
    /** The start of the service that carries the grant. */
    val start: Intent = Intent(context, PlaybackService::class.java).setAction(PlaybackService.ACTION_OPEN_OUTSIDE)
    if (granted.isNotEmpty()) {
        /** The addresses as clip data, which is what a grant covers. */
        val clip: ClipData = ClipData.newRawUri("songs", granted.first())
        for (address in granted.drop(1)) {
            clip.addItem(ClipData.Item(address))
        }
        start.clipData = clip
        start.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    try {
        context.startService(start)
    } catch (refused: SecurityException) {
        Log.w(TAG, "the read grant could not be passed to the playback service", refused)
        context.startService(Intent(start.action).setClass(context, PlaybackService::class.java))
    } catch (background: IllegalStateException) {
        Log.w(TAG, "the playback service may not be started now; the songs are not opened", background)
    }
}
