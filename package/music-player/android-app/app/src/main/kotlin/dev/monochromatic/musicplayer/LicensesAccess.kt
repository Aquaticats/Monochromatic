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

// What:     `@Composable internal fun licensesRoute(...)` draws the generated Licenses page over what Android has
//           read so far. `(() -> Unit)?` is a function without arguments, or null.
// Why:      The page itself stays free of Android calls; this wrapper owns the asset read and the frame.
//
// In TS you'd write (pseudocode):
// ```ts
// function LicensesRoute({ readNotices, onBack, fold }) {
//   const [load, setLoad] = useState({ kind: "loading" });
//   useEffect(() => { loadLicenses(readNotices).then(setLoad); }, []);
//   return <frame><LicensesPageRead state={...} /></frame>;
// }
// ```
/**
 * Draws the Licenses page over the notices read from [readNotices]; [onBack] is null in the two-pane form.
 *
 * @param readNotices reads the whole notice text; called once per visit, off the main thread.
 * @param onBack leaves the page for Settings; null when the page sits in the Settings right pane.
 * @param fold the window's fold report, read from the platform unless a test supplies one.
 */
@Composable
internal fun licensesRoute(
    readNotices: suspend () -> String,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
    fold: CreaseState = rememberCrease(),
) {
    /** Clock reading when the page entered the composition, which the first frame is measured from. */
    val opened: Long = remember { SystemClock.elapsedRealtime() }
    /** Latest reader, so a new lambda on recomposition does not restart the load. */
    val reader by rememberUpdatedState(readNotices)
    /** True when the page sits in the Settings right pane, so it has no Back target. */
    val isEmbedded: Boolean = onBack == null
    /** The generated page's state, kept across redraws so the keyboard and list keep their place. */
    val page: LicensesPageState = remember {
        LicensesPageState().apply {
            this.embedded.value = isEmbedded
            backSpokenName.value = LICENSES_BACK_DESCRIPTION
            // The Android detail pages keep their page text and embedded header title 16 dp in, as the old page did.
            header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
            textInset.value = DESTINATION_SIDE_INSET.value
            // Android holds no Slint, so the "Made with Slint" mark and its band are left out (D213).
            showsAboutSlint.value = false
            this.blocks.value = emptyList()
            this.loadingText.value = LICENSES_LOADING_TEXT
            this.failureText.value = ""
            back.f = { onBack?.invoke() }
        }
    }
    /** What the page shows now. */
    var load: LicensesLoad by remember { mutableStateOf(LicensesLoad.Loading) }
    LaunchedEffect(Unit) {
        /** The answer from this one read of the notices. */
        val result: LicensesLoad = loadLicenses(readNotices = { reader() })
        // Copy the answer into the page in the same snapshot as the load state so the list builds its rows once.
        when (result) {
            is LicensesLoad.Loaded -> {
                page.blocks.value = result.blocks
                page.loadingText.value = ""
            }
            is LicensesLoad.Failed -> {
                page.failureText.value = LICENSES_FAILED_TEXT
                page.loadingText.value = ""
            }
            LicensesLoad.Loading -> { }
        }
        load = result
    }
    LaunchedEffect(load) {
        /** The state this effect run saw, so the check below is about one value. */
        val seen: LicensesLoad = load
        if (seen is LicensesLoad.Loaded) {
            withFrameNanos { }
            Log.i(
                LICENSES_LOG_TAG,
                "licenses first frame blocks=${seen.blocks.size} afterOpenMs=${SystemClock.elapsedRealtime() - opened}",
            )
        }
    }
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (page.embedded.value != isEmbedded) page.embedded.value = isEmbedded
        page.back.f = { onBack?.invoke() }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme()))
            .semantics { paneTitle = LICENSES_TITLE },
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(modifier = Modifier.weight(1f).fillMaxWidth().windowInsetsPadding(WindowInsets.navigationBars)) {
            // The embedded wide page is an area beside the Settings list, while the narrow page is the whole window.
            CompositionLocalProvider(LocalSlintFocusWholeWindow provides !isEmbedded) {
                generatedScreenHost(fold = fold) {
                    LicensesPage(page, Modifier.fillMaxSize())
                }
            }
        }
    }
}
