// The Android side of the Licenses page (D132): reads the notices packed into the APK as
// assets/THIRD-PARTY-LICENSES.txt off the main thread, cuts them into the blocks the shared page lists through the
// shared license-notice-blocks crate, and wraps the generated page in the frame that keeps the status bar, the
// navigation bar, the start inset and the pane title.

package dev.monochromatic.musicplayer

import android.content.Context
import android.os.SystemClock
import android.util.Log
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.LICENSES_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.LICENSES_FAILED_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_LOADING_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_TITLE
import dev.monochromatic.musicplayer.generated.E_LicenseBlockKind
import dev.monochromatic.musicplayer.generated.LicensesPage
import dev.monochromatic.musicplayer.generated.LicensesPageState
import dev.monochromatic.musicplayer.generated.S_LicenseBlock
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow
import dev.monochromatic.musicplayer.notices.splitLicenseNoticeTexts
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// What:     `private const val LICENSE_NOTICES_ASSET: String = "THIRD-PARTY-LICENSES.txt"` names the packed asset.
// Why:      The build task `thirdPartyLicensesAsset` writes this file name into the APK's assets.
//
// In TS you'd write (pseudocode):
// ```ts
// const LICENSE_NOTICES_ASSET = "THIRD-PARTY-LICENSES.txt";
// ```
/** File name of the notices inside the APK's assets. */
private const val LICENSE_NOTICES_ASSET: String = "THIRD-PARTY-LICENSES.txt"

// What:     `private const val LICENSES_LOG_TAG: String = "LicensesPage"` names the log source of the page.
// Why:      The load time and the first frame are read from logcat under one tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const LICENSES_LOG_TAG = "LicensesPage";
// ```
/** Log tag of the Licenses page. */
private const val LICENSES_LOG_TAG: String = "LicensesPage"

// What:     `internal sealed interface LicensesLoad` is the three states of the page's content.
// Why:      The page shows the loading words, the notices or the failure message, and one closed type makes `when`
//           total.
//
// In TS you'd write (pseudocode):
// ```ts
// type LicensesLoad = { kind: "loading" } | { kind: "loaded"; blocks: S_LicenseBlock[] } | { kind: "failed" };
// ```
/** What the Licenses page shows: nothing yet, the notice blocks, or the failure. */
internal sealed interface LicensesLoad {
    /** The notices are being read. */
    data object Loading : LicensesLoad

    /** The notices were read and cut into [blocks]. */
    data class Loaded(
        /** The notice blocks, in file order. */
        val blocks: List<S_LicenseBlock>,
    ) : LicensesLoad

    /** The notices could not be read. */
    data object Failed : LicensesLoad
}

// What:     `private fun kindOf(code: Byte): E_LicenseBlockKind` maps one shared kind code to the generated enum.
// Why:      The compact shared reply carries one byte per block, and the generated page names its four looks as an
//           enum.
//
// In TS you'd write (pseudocode):
// ```ts
// function kindOf(code: number): E_LicenseBlockKind {
//   return code === 0 ? Section : code === 1 ? Subsection : code === 2 ? Prose : Lines;
// }
// ```
/** The look of a block whose kind the shared splitter answered as [code]. */
private fun kindOf(code: Byte): E_LicenseBlockKind = when (code.toInt()) {
    0 -> E_LicenseBlockKind.Section
    1 -> E_LicenseBlockKind.Subsection
    2 -> E_LicenseBlockKind.Prose
    else -> E_LicenseBlockKind.Lines
}

// What:     `internal fun licenseNoticeBlocks(notices: String): List<S_LicenseBlock>` cuts the notice text through
//           the shared crate and wraps the parallel lists in a lazy list of page records.
// Why:      The splitter lives once in Rust, and a lazy list makes a generated block record only when the list draws
//           its row, so opening the page allocates no record for the blocks off screen.
//
// In TS you'd write (pseudocode):
// ```ts
// function licenseNoticeBlocks(notices: string): S_LicenseBlock[] {
//   const batch = splitLicenseNoticeTexts(notices);
//   return Object.assign([], { length: batch.texts.length, [Symbol.iterator]: ... });
// }
// ```
/** Cuts [notices] into the blocks of the page; a record is made only for a row that is drawn. */
internal fun licenseNoticeBlocks(notices: String): List<S_LicenseBlock> {
    /** The shared splitter's kind bytes and block texts in file order. */
    val batch = splitLicenseNoticeTexts(notices)
    return object : AbstractList<S_LicenseBlock>() {
        /** Number of blocks. */
        override val size: Int
            get() = batch.texts.size

        /** The record of the block at [index]. */
        override fun get(index: Int): S_LicenseBlock =
            S_LicenseBlock(kind = kindOf(batch.kinds[index]), text = batch.texts[index])
    }
}

// What:     `suspend fun readLicenseNoticesAsset(context: Context): String` reads the packed notice file.
// Why:      The file is about 1.7 MB in a release build, so it is read on the IO dispatcher and never on the main
//           thread.
//
// In TS you'd write (pseudocode):
// ```ts
// async function readLicenseNoticesAsset(): Promise<string> {
//   return await fetch("asset:THIRD-PARTY-LICENSES.txt").then((r) => r.text());
// }
// ```
/** Reads the APK asset `THIRD-PARTY-LICENSES.txt` as UTF-8 text on the IO dispatcher. */
suspend fun readLicenseNoticesAsset(context: Context): String = withContext(Dispatchers.IO) {
    context.assets.open(LICENSE_NOTICES_ASSET).use { stream -> stream.readBytes().decodeToString() }
}

// What:     `internal suspend fun loadLicenses(readNotices)` reads the notices and cuts them into blocks.
// Why:      The page needs one call that never throws: a failure becomes the `Failed` state and is logged with its
//           cause.
//
// In TS you'd write (pseudocode):
// ```ts
// async function loadLicenses(read: () => Promise<string>): Promise<LicensesLoad> {
//   try { ... } catch (e) { console.error(e); return failed; }
// }
// ```
/** Reads the notice text with [readNotices] and splits it on the default dispatcher; logs the sizes and the time. */
internal suspend fun loadLicenses(readNotices: suspend () -> String): LicensesLoad {
    /** Clock reading when loading started. */
    val started: Long = SystemClock.elapsedRealtime()
    try {
        /** The whole notice text. */
        val text: String = readNotices()
        /** Clock reading when the text was in memory. */
        val read: Long = SystemClock.elapsedRealtime()
        /** The notice blocks, mapped for the generated page. */
        val blocks: List<S_LicenseBlock> = withContext(Dispatchers.Default) { licenseNoticeBlocks(text) }
        Log.i(
            LICENSES_LOG_TAG,
            "licenses loaded chars=${text.length} blocks=${blocks.size} " +
                "readMs=${read - started} splitMs=${SystemClock.elapsedRealtime() - read}",
        )
        return LicensesLoad.Loaded(blocks)
    } catch (error: CancellationException) {
        throw error
    } catch (expectedFailure: Exception) {
        Log.e(LICENSES_LOG_TAG, "licenses could not be read", expectedFailure)
        return LicensesLoad.Failed
    }
}
