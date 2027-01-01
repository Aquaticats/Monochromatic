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
import dev.monochromatic.musicplayer.notices.LicenseBlock as SharedLicenseBlock
import dev.monochromatic.musicplayer.notices.LicenseBlockKind as SharedLicenseBlockKind
import dev.monochromatic.musicplayer.notices.splitLicenseNotices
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

// What:     `private fun pageBlock(block: SharedLicenseBlock): S_LicenseBlock` maps one shared crate block to the
//           generated page's record.
// Why:      The shared crate knows no Slint type, and the generated page takes its own generated block records.
//
// In TS you'd write (pseudocode):
// ```ts
// function pageBlock(block: { kind: string; text: string }): S_LicenseBlock {
//   return S_LicenseBlock({ kind: mapKind(block.kind), text: block.text });
// }
// ```
private fun pageBlock(block: SharedLicenseBlock): S_LicenseBlock {
    /** The generated page kind that draws this shared block kind. */
    val kind: E_LicenseBlockKind = when (block.kind) {
        SharedLicenseBlockKind.SECTION -> E_LicenseBlockKind.Section
        SharedLicenseBlockKind.SUBSECTION -> E_LicenseBlockKind.Subsection
        SharedLicenseBlockKind.PROSE -> E_LicenseBlockKind.Prose
        SharedLicenseBlockKind.LINES -> E_LicenseBlockKind.Lines
    }
    return S_LicenseBlock(kind = kind, text = block.text)
}

// What:     `internal fun licenseNoticeBlocks(notices: String): List<S_LicenseBlock>` cuts the notice text through
//           the shared crate and maps the blocks for the generated page.
// Why:      The splitter lives once in Rust, and this is the one place Android turns its answer into page records.
//
// In TS you'd write (pseudocode):
// ```ts
// function licenseNoticeBlocks(notices: string): S_LicenseBlock[] {
//   return splitLicenseNotices(notices).map(pageBlock);
// }
// ```
/** Cuts [notices] into bounded blocks with the shared crate and returns the generated page's records. */
internal fun licenseNoticeBlocks(notices: String): List<S_LicenseBlock> =
    splitLicenseNotices(notices).map { block -> pageBlock(block = block) }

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
    /** What the page shows now. */
    var load: LicensesLoad by remember { mutableStateOf(LicensesLoad.Loading) }
    LaunchedEffect(Unit) {
        load = loadLicenses(readNotices = { reader() })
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
    /** The load state of this composition, read once so the branches below see one value. */
    val shown: LicensesLoad = load
    /** True when the page sits in the Settings right pane, so it has no Back target. */
    val isEmbedded: Boolean = onBack == null
    /** The notice blocks this reading shows, empty until the text has arrived. */
    val blocksShown: List<S_LicenseBlock> = if (shown is LicensesLoad.Loaded) shown.blocks else emptyList()
    /** The loading words this reading shows, empty once the text has arrived or failed. */
    val loadingWords: String = if (shown is LicensesLoad.Loading) LICENSES_LOADING_TEXT else ""
    /** The failure words this reading shows, empty unless the notice file could not be read. */
    val failureWords: String = if (shown is LicensesLoad.Failed) LICENSES_FAILED_TEXT else ""
    /** The generated page's state, kept across redraws. */
    val page: LicensesPageState = remember {
        LicensesPageState().apply {
            this.embedded.value = isEmbedded
            backSpokenName.value = LICENSES_BACK_DESCRIPTION
            // The Android detail pages keep their page text and embedded header title 16 dp in, as the old page did.
            header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
            textInset.value = DESTINATION_SIDE_INSET.value
            // Android holds no Slint, so the "Made with Slint" mark and its band are left out (D213).
            showsAboutSlint.value = false
            this.blocks.value = blocksShown
            this.loadingText.value = loadingWords
            this.failureText.value = failureWords
            back.f = { onBack?.invoke() }
        }
    }
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (page.embedded.value != isEmbedded) page.embedded.value = isEmbedded
        if (page.blocks.value !== blocksShown) page.blocks.value = blocksShown
        if (page.loadingText.value != loadingWords) page.loadingText.value = loadingWords
        if (page.failureText.value != failureWords) page.failureText.value = failureWords
        page.back.f = { onBack?.invoke() }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme()))
            .semantics { paneTitle = LICENSES_TITLE },
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(modifier = Modifier.weight(1f).fillMaxWidth().windowInsetsPadding(WindowInsets.navigationBars)) {
            generatedScreenHost(fold = fold) {
                LicensesPage(page, Modifier.fillMaxSize())
            }
        }
    }
}
