// Reads and writes the sealed sweep ledger, keeping "the cache is locked for now" apart from a missing or damaged
// ledger so the analysis never overwrites a ledger it could not open.

// What:     `package dev.monochromatic.musicplayer` places this store beside `PeakSweepService`, which uses it.
// Why:      the ledger file lives under the app's private files directory and opens through the shared cache secret.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` supplies the private files directory and the cache service context.
// Why:      the ledger file sits under `filesDir` and the seal and open calls need a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.util.Log` writes the warnings for a ledger read or write that failed.
// Why:      a damaged ledger or a failed write must leave a trace a reader of logcat can find.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import dev.monochromatic.musicplayer.core.SweepLedger` brings the pure ledger value and its bytes codec.
// Why:      the store only reads and writes the bytes the pure ledger serializes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLedger } from "./core/SweepLedger";
// ```
import dev.monochromatic.musicplayer.core.SweepLedger

// What:     `import java.io.File` is the app-private ledger file and its temporary sibling.
// Why:      the ledger is one file under `context.filesDir`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File

// What:     `import java.nio.file.Files` and `StandardCopyOption` perform the atomic ledger replacement.
// Why:      a crash during a save must leave the old ledger or the new one, never half of either.
//
// In TS you'd write (pseudocode):
// ```ts
// import { renameSync } from "node:fs";
// ```
import java.nio.file.Files
import java.nio.file.StandardCopyOption

// What:     `private const val TAG` is the logcat tag the sweep code already uses.
// Why:      ledger warnings stay on the same `PeakSweep` tag as the service's other lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const TAG = "PeakSweep";
// ```
/** Logcat tag shared with the sweep service. */
private const val TAG: String = "PeakSweep"

// What:     `private const val LEDGER_FILE` is the file name under the app's private files directory.
// Why:      the file name is part of the on-device state the analysis reads across launches.
//
// In TS you'd write (pseudocode):
// ```ts
// const LEDGER_FILE = "sweep-ledger.bin";
// ```
/** File in app storage that remembers the tracks the analysis has looked at. */
private const val LEDGER_FILE: String = "sweep-ledger.bin"

/**
 * What reading the sealed sweep ledger answered: the loaded ledger, or a cache that stayed locked for now.
 */
sealed interface SweepLedgerRead {
    /**
     * The ledger was read, or is absent or damaged and reads as empty.
     *
     * @param ledger ledger the analysis plans and records against
     */
    class Loaded(val ledger: SweepLedger) : SweepLedgerRead

    /** The cache stayed locked, so the stored ledger was not read and must not be overwritten. */
    data object Locked : SweepLedgerRead
}

/**
 * Returns the ledger of a loaded read, or null when the cache stayed locked and nothing may be overwritten.
 */
internal fun SweepLedgerRead.ledgerOrNull(): SweepLedger? = when (this) {
    is SweepLedgerRead.Loaded -> ledger
    SweepLedgerRead.Locked -> null
}

/**
 * Reads the sealed ledger, waiting off the main thread for the cache to unlock or settle; a locked cache returns
 * [SweepLedgerRead.Locked] and changes no file. Never call this on the main thread.
 *
 * @param context any context of this app
 */
internal fun readSweepLedger(context: Context): SweepLedgerRead {
    /** App-private file that holds the sealed sweep ledger. */
    val file = File(context.filesDir, LEDGER_FILE)
    if (!file.isFile) {
        return SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY)
    }
    return try {
        /** Sealed bytes read from the ledger file. */
        val raw: ByteArray = file.readBytes()
        // What:     `val first: SelectionOpen = openSelectionNow(context, raw)` asks the cache as it is now.
        // Why:      the common unlocked cache opens the ledger without waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = openSelectionNow(context, raw);
        // ```
        /** Three-way answer for the ledger bytes at this moment. */
        val first: SelectionOpen = openSelectionNow(context = context, sealed = raw)
        // What:     `val open: SelectionOpen = if (first is Locked) openSelectionAwaitingUnlockBlocking(context, raw)
        //           else first` waits for an unlock only when the cache reported locked.
        // Why:      the wait ends at unlock or at the keystore's final answer or retry window end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = first.kind === "locked" ? openSelectionAwaitingUnlockBlocking(context, raw) : first;
        // ```
        /** Opening answer after the possible wait. */
        val open: SelectionOpen = if (first is SelectionOpen.Locked) {
            openSelectionAwaitingUnlockBlocking(context = context, sealed = raw)
        } else {
            first
        }
        return when (open) {
            is SelectionOpen.Opened -> SweepLedgerRead.Loaded(ledger = SweepLedger.fromBytes(open.plaintext))
            SelectionOpen.Locked -> SweepLedgerRead.Locked
            SelectionOpen.Unusable -> SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY)
        }
    } catch (expectedFailure: java.io.IOException) {
        Log.w(TAG, "PeakSweepService could not read the sweep ledger", expectedFailure)
        SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY)
    }
}

/**
 * Writes the ledger sealed under the library secret through a temporary file.
 *
 * @param context any context of this app
 * @param ledger ledger to persist
 */
internal fun writeSweepLedger(context: Context, ledger: SweepLedger) {
    TruePeakGain.flush(context)
    /** Sealed ledger bytes, or null when no secret is available to seal them. */
    val sealed: ByteArray = TruePeakGain.sealSelected(context, ledger.toBytes()) ?: return
    /** App-private file that holds the sealed sweep ledger. */
    val file = File(context.filesDir, LEDGER_FILE)
    /** Temporary sibling written before the atomic move replaces the ledger. */
    val temporary = File(context.filesDir, "$LEDGER_FILE.tmp")
    try {
        temporary.writeBytes(sealed)
        Files.move(
            temporary.toPath(),
            file.toPath(),
            StandardCopyOption.REPLACE_EXISTING,
            StandardCopyOption.ATOMIC_MOVE,
        )
    } catch (expectedFailure: java.io.IOException) {
        Log.w(TAG, "PeakSweepService could not write the sweep ledger", expectedFailure)
    }
}
