// Cases of the library load and the analysis ledger when the cache is locked: the saved selection and the stored
// ledger are neither forgotten nor overwritten, and a locked cache is told apart from a missing one.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`, `SessionForLoad` and the
//           ledger store, which it drives.
// Why:      `SessionStore` and the ledger file use Android's private storage, which Robolectric provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.SweepLedger
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows
import org.robolectric.shadows.ShadowLog

/** Gain the invented saved track is known to have. */
private const val SAVED_TRACK_GAIN: Float = 0.625f

/** Verifies the locked-cache answers for the library load's selection and for the sweep ledger. */
@RunWith(RobolectricTestRunner::class)
class LockedCacheLoadTest {
    /** Application context whose private storage the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** URI of the saved track the sealed selection carries. */
    private val savedUri: String = "content://invented/beta/3"

    /** Display path the sealed selection carries beside [savedUri]. */
    private val savedDisplay: String = "Beta/Three.mp3"

    /** Plaintext bytes the sealed selection opens to. */
    private val openedBytes: ByteArray = "$savedUri\n$savedDisplay".toByteArray(Charsets.UTF_8)

    /** Plain session values whose selection still waits behind the sealed bytes. */
    private val plainSession: Session = Session(positionSecs = 7.25, volume = 0.8f)

    /** Starts every case from an empty session preference file and no ledger file. */
    @Before
    fun clearStoredFiles() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        File(context.filesDir, LEDGER_FILE).delete()
    }

    /** A sealed selection that waits and opens restores the saved track and its saved second. */
    @Test
    fun aLockedSelectionThatUnlocksRestoresTheSavedTrackInTheLibraryLoad() {
        /** Read with sealed bytes and no selection yet. */
        val read = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1))
        /** Result of the library load's selection resolution. */
        val resolved = runBlocking {
            sessionForLoad(
                read = read,
                openNow = { SelectionOpen.Locked },
                awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
            )
        }
        assertEquals(savedUri, resolved.session.selected)
        assertEquals(savedDisplay, resolved.session.selectedDisplay)
        assertEquals(7.25, resolved.session.positionSecs, 0.0)
        assertTrue("the opened selection is not reported locked", !resolved.selectionLocked)
    }

    /** A locked selection carries its saved gain only when the cache opens it. */
    @Test
    fun aLockedSelectionCarriesItsSavedGainOnlyWhenItOpens() {
        /** Plaintext bytes the sealed selection opens to, with the saved gain on a third line. */
        val openedWithGain: ByteArray =
            "$savedUri\n$savedDisplay\ngain=${SAVED_TRACK_GAIN.toRawBits()}".toByteArray(Charsets.UTF_8)
        /** Read with sealed bytes and no selection yet. */
        val read = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1))
        /** Session that ends locked, so the gain stays sealed. */
        val locked = runBlocking {
            sessionForLoad(
                read = read,
                openNow = { SelectionOpen.Locked },
                awaitOpen = { SelectionOpen.Locked },
            )
        }
        assertNull("a locked selection exposes no saved gain", locked.session.selectedGain)
        assertTrue("the load reports that the selection stayed locked", locked.selectionLocked)
        /** Session that opens later, so the gain arrives with the address. */
        val unlocked = runBlocking {
            sessionForLoad(
                read = read,
                openNow = { SelectionOpen.Locked },
                awaitOpen = { SelectionOpen.Opened(plaintext = openedWithGain) },
            )
        }
        assertEquals(savedUri, unlocked.session.selected)
        assertEquals(SAVED_TRACK_GAIN, unlocked.session.selectedGain ?: 0.0f, 0.0f)
    }

    /** A cache that stays locked leaves the stored selection unopened and flags that keeping it is required. */
    @Test
    fun aCacheThatStaysLockedLeavesTheSelectionUnopenedAndKeepsItStored() {
        /** Read with sealed bytes and no selection yet. */
        val read = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1))
        /** Result of the library load's selection resolution. */
        val resolved = runBlocking {
            sessionForLoad(
                read = read,
                openNow = { SelectionOpen.Locked },
                awaitOpen = { SelectionOpen.Locked },
            )
        }
        assertNull("the locked cache leaves the selection unopened", resolved.session.selected)
        assertEquals("the plain saved values still load", 7.25, resolved.session.positionSecs, 0.0)
        assertTrue("the load reports that the selection stayed locked", resolved.selectionLocked)
    }

    /** An unlocked cache with no secret for the selection reports unusable instead of locked. */
    @Test
    fun anUnusableSelectionIsNotReportedAsLocked() {
        /** Read with sealed bytes and no selection yet. */
        val read = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1))
        /** Result of the library load's selection resolution. */
        val resolved = runBlocking {
            sessionForLoad(
                read = read,
                openNow = { SelectionOpen.Unusable },
                awaitOpen = { SelectionOpen.Locked },
            )
        }
        assertNull(resolved.session.selected)
        assertTrue("the unusable selection is reported unusable", resolved.selectionUnusable)
        assertTrue("the unusable selection is not reported locked", !resolved.selectionLocked)
    }

    /** A store with no sealed selection resolves at once without asking the cache. */
    @Test
    fun aPlainSessionNeedsNoCacheOpening() {
        /** Number of cache open calls the case made. */
        var openCalls: Int = 0
        /** Read with a legacy selection and no sealed bytes. */
        val read = StoredSessionRead(session = Session(selected = savedUri), sealedSelection = null)
        /** Result of the library load's selection resolution. */
        val resolved = runBlocking {
            sessionForLoad(
                read = read,
                openNow = {
                    openCalls += 1
                    SelectionOpen.Locked
                },
                awaitOpen = {
                    openCalls += 1
                    SelectionOpen.Locked
                },
            )
        }
        assertEquals(savedUri, resolved.session.selected)
        assertEquals(0, openCalls)
        assertTrue(!resolved.selectionLocked)
    }

    /** Saving while the selection stayed locked keeps the stored sealed bytes and their saved second. */
    @Test
    fun aSaveWhileTheSelectionStayedLockedKeepsTheStoredSealedBytes() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY_SELECTED_SEALED, KEPT_SEALED_TEXT)
            .putLong("position_bits", 7.25.toRawBits())
            .commit()
        SessionStore.save(context, Session(selected = null, positionSecs = 0.0, volume = 0.5f), keepLockedSelection = true)
        SessionStore.awaitPendingSaves()
        /** Preferences after the save that kept the locked selection. */
        val preferences = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        assertEquals(KEPT_SEALED_TEXT, preferences.getString(KEY_SELECTED_SEALED, null))
        assertEquals(
            "the stored selection's saved second stays when the plain load saves no selection",
            7.25,
            Double.fromBits(preferences.getLong("position_bits", 0L)),
            0.0,
        )
        assertEquals(0.5f, preferences.getFloat("volume", 1.0f), 0.0f)
        SessionStore.save(context, Session(selected = null), keepLockedSelection = false)
        SessionStore.awaitPendingSaves()
        assertNull("a resolved empty selection clears the stored sealed bytes", preferences.getString(KEY_SELECTED_SEALED, null))
    }

    /** Saving while a legacy plain stored selection waits keeps its URI, name and saved second. */
    @Test
    fun aSaveWhileAPlainStoredSelectionWaitsKeepsItStored() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("selected", savedUri)
            .putString("selected_display", savedDisplay)
            .putLong("position_bits", 7.25.toRawBits())
            .commit()
        SessionStore.save(
            context,
            Session(selected = null, positionSecs = 0.0, volume = 0.5f),
            keepLockedSelection = true,
        )
        SessionStore.awaitPendingSaves()
        /** Preferences after the save that kept the waiting plain selection. */
        val preferences = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        assertEquals(savedUri, preferences.getString("selected", null))
        assertEquals(savedDisplay, preferences.getString("selected_display", null))
        assertEquals(
            "the stored plain selection's saved second stays when the library names nothing yet",
            7.25,
            Double.fromBits(preferences.getLong("position_bits", 0L)),
            0.0,
        )
    }

    /** A walk that found no saved track keeps the stored selection and position through the saves it triggers. */
    @Test
    fun aPendingSavedTrackKeepsTheStoredSelectionThroughTheWalkSaves() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY_SELECTED_SEALED, KEPT_SEALED_TEXT)
            .putLong("position_bits", 7.25.toRawBits())
            .commit()
        /** Controller whose walk reconcile triggers the service save callback. */
        val controller = PlayerController(ReportingAudioEngine())
        /** Whether the service's save gate has flipped after the library load. */
        var restored: Boolean = false
        controller.onPersist = {
            if (restored) {
                SessionStore.save(
                    context,
                    controller.currentSession(),
                    keepLockedSelection = controller.keepStoredSelectionWhenSaving(false),
                )
            }
        }
        controller.beginLoad()
        controller.finishLoad(
            listOf(Track("content://invented/beta/4", "Beta/Four.mp3")),
            Session(selected = savedUri, positionSecs = 7.25),
        )
        restored = true
        runBlocking {
            controller.reconcileFromScan(
                listOf(
                    Track("content://invented/beta/4", "Beta/Four.mp3"),
                    Track("content://invented/beta/5", "Beta/Five.mp3"),
                ),
                followCurrent = false,
            )
        }
        SessionStore.awaitPendingSaves()
        /** Preferences after the walk reconcile save while the saved track still waits. */
        val preferences = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        assertEquals(KEPT_SEALED_TEXT, preferences.getString(KEY_SELECTED_SEALED, null))
        assertEquals(
            "the stored saved second stays while the walk may still find the saved track",
            7.25,
            Double.fromBits(preferences.getLong("position_bits", 0L)),
            0.0,
        )
    }

    /** A failed sealing of a selected track keeps the stored sealed bytes rather than removing them. */
    @Test
    fun aFailedSealKeepsTheStoredSealedBytes() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY_SELECTED_SEALED, KEPT_SEALED_TEXT)
            .commit()
        SessionStore.sealBytes = { _, _ -> null }
        try {
            SessionStore.save(context, Session(selected = savedUri))
            SessionStore.awaitPendingSaves()
        } finally {
            SessionStore.sealBytes = previousSeal
        }
        assertEquals(
            KEPT_SEALED_TEXT,
            context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).getString(KEY_SELECTED_SEALED, null),
        )
    }

    /** A cache service that does not exist yet reports locked without creating one. */
    @Test
    fun anAbsentCacheServiceReportsLockedAtOnce() {
        assertEquals(SelectionOpen.Locked, openSelectionNow(context, byteArrayOf(1)))
    }

    /** A locked ledger read reports locked, leaves the file untouched, and plans nothing. */
    @Test
    fun aLockedLedgerReadKeepsTheStoredLedgerAndPlansNothing() {
        /** Sealed ledger bytes the ledger file holds before the case. */
        val storedBytes: ByteArray = byteArrayOf(1, 2, 3, 4)
        /** App-private ledger file the case writes. */
        val file = File(context.filesDir, LEDGER_FILE)
        file.writeBytes(storedBytes)
        /** Immediate-open hook before the case swapped it. */
        val previousNow = SelectionOpenCalls.now
        /** Waiting-open hook before the case swapped it. */
        val previousAwait = SelectionOpenCalls.awaitingUnlockBlocking
        SelectionOpenCalls.now = { _, _ -> SelectionOpen.Locked }
        SelectionOpenCalls.awaitingUnlockBlocking = { _, _ -> SelectionOpen.Locked }
        try {
            /** Ledger read while the cache stays locked. */
            val read = readSweepLedger(context)
            assertTrue(read is SweepLedgerRead.Locked)
            assertNull("a locked ledger plans nothing", read.ledgerOrNull())
            assertTrue("the stored ledger bytes stay untouched", storedBytes.contentEquals(file.readBytes()))
        } finally {
            SelectionOpenCalls.now = previousNow
            SelectionOpenCalls.awaitingUnlockBlocking = previousAwait
        }
    }

    /** A locked ledger keeps the sweep service from starting and leaves the stored ledger untouched. */
    @Test
    fun theSweepStartDoesNotRunAndLogsLockedWhenTheLedgerStaysLocked() {
        ShadowLog.clear()
        /** Sealed ledger bytes the ledger file holds before the case. */
        val storedBytes: ByteArray = byteArrayOf(5, 6, 7, 8)
        /** App-private ledger file the case writes. */
        val file = File(context.filesDir, LEDGER_FILE)
        file.writeBytes(storedBytes)
        /** Immediate-open hook before the case swapped it. */
        val previousNow = SelectionOpenCalls.now
        /** Waiting-open hook before the case swapped it. */
        val previousAwait = SelectionOpenCalls.awaitingUnlockBlocking
        SelectionOpenCalls.now = { _, _ -> SelectionOpen.Locked }
        SelectionOpenCalls.awaitingUnlockBlocking = { _, _ -> SelectionOpen.Locked }
        try {
            PeakSweepService.startIfNeeded(context, listOf(savedUri))
            /** Log messages written when the sweep start checked the ledger. */
            val logs: String = ShadowLog.getLogs().joinToString(separator = "\n") { line -> line.msg }
            assertTrue(logs, logs.contains("PeakSweepService not started; the cache stayed locked"))
            assertTrue("the stored ledger bytes stay untouched", storedBytes.contentEquals(file.readBytes()))
            assertNull(
                "a locked ledger starts no sweep service",
                Shadows.shadowOf(context as Application).nextStartedService,
            )
        } finally {
            SelectionOpenCalls.now = previousNow
            SelectionOpenCalls.awaitingUnlockBlocking = previousAwait
        }
    }

    /** A locked ledger read waits for the unlock, then returns the ledger from the opened bytes. */
    @Test
    fun aLockedLedgerReadWaitsThenLoadsTheStoredLedger() {
        /** Plain ledger bytes the sealed file opens to. */
        val plain: ByteArray = SweepLedger.EMPTY.toBytes()
        /** App-private ledger file the case writes. */
        val file = File(context.filesDir, LEDGER_FILE)
        file.writeBytes(byteArrayOf(6, 5, 4, 3))
        /** Immediate-open hook before the case swapped it. */
        val previousNow = SelectionOpenCalls.now
        /** Waiting-open hook before the case swapped it. */
        val previousAwait = SelectionOpenCalls.awaitingUnlockBlocking
        /** Number of waiting opens the read made. */
        var waits: Int = 0
        SelectionOpenCalls.now = { _, _ -> SelectionOpen.Locked }
        SelectionOpenCalls.awaitingUnlockBlocking = { _, _ ->
            waits += 1
            SelectionOpen.Opened(plaintext = plain)
        }
        try {
            /** Ledger read that starts locked and unlocks during the wait. */
            val read = readSweepLedger(context)
            assertEquals("the locked read waited once for unlock", 1, waits)
            assertTrue("the unlocked ledger loads", read.ledgerOrNull() is SweepLedger)
        } finally {
            SelectionOpenCalls.now = previousNow
            SelectionOpenCalls.awaitingUnlockBlocking = previousAwait
        }
    }

    /** An unlocked ledger read returns the ledger from the opened bytes. */
    @Test
    fun anUnlockedLedgerReadReturnsTheStoredLedger() {
        /** Plain ledger bytes the sealed file opens to. */
        val plain: ByteArray = SweepLedger.EMPTY.toBytes()
        /** App-private ledger file the case writes. */
        val file = File(context.filesDir, LEDGER_FILE)
        file.writeBytes(byteArrayOf(9, 8, 7))
        /** Immediate-open hook before the case swapped it. */
        val previousNow = SelectionOpenCalls.now
        SelectionOpenCalls.now = { _, _ -> SelectionOpen.Opened(plaintext = plain) }
        try {
            /** Ledger read while the cache is unlocked. */
            val read = readSweepLedger(context)
            assertNotNull("an unlocked ledger loads", read.ledgerOrNull())
            assertTrue(read.ledgerOrNull() is SweepLedger)
        } finally {
            SelectionOpenCalls.now = previousNow
        }
    }

    /** File and key names spelled out so a rename fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"

        /** Preference key of the sealed selected track. */
        const val KEY_SELECTED_SEALED: String = "selected_sealed"

        /** Stand-in sealed text the preference file holds in the keep cases. */
        const val KEPT_SEALED_TEXT: String = "invented-sealed-selection"

        /** File name of the sweep ledger under the private files directory. */
        const val LEDGER_FILE: String = "sweep-ledger.bin"
    }
}
